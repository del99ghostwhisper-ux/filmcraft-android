//! GPU compositor (wgpu) for FilmCraft.
//!
//! Off-screen execution of simple [`filmcraft_render::plan::FramePlan`]s: `FramePlan::Layers`
//! whose layers draw their source frames directly (no standard-effect stage, no colour-managed
//! input) with [`Blend::Normal`]. The canvas is a premultiplied linear-light f32 image, exactly
//! like the CPU reference (`filmcraft_render::plan::execute_cpu`), which is what the tests
//! compare against. Anything outside that subset returns `None` and the caller keeps the CPU
//! path; preview, thumbnails and export are unchanged until the Android app opts in.

use std::borrow::Cow;

use filmcraft_render::plan::{FramePlan, PlanLayer};
use filmcraft_render::{Blend, Image};

const SHADER: &str = include_str!("compositor.wgsl");

/// Whether the device exposes at least one graphics adapter (Vulkan / GLES / Metal / DX12).
pub fn available() -> bool {
    !backends().is_empty()
}

/// One entry per graphics adapter wgpu can see, as `Backend: name`
/// (e.g. `Vulkan: Adreno 740`). Empty on headless CI runners without a GPU driver.
pub fn backends() -> Vec<String> {
    let instance = wgpu::Instance::default();
    instance
        .enumerate_adapters(wgpu::Backends::all())
        .into_iter()
        .map(|a| {
            let info = a.get_info();
            format!("{:?}: {}", info.backend, info.name)
        })
        .collect()
}

/// Off-screen GPU compositor for simple frame plans.
pub struct GpuCompositor {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
}

impl GpuCompositor {
    /// Create the compositor on the best available adapter, or `None` when there is no GPU
    /// (headless CI): callers fall back to the CPU reference path.
    pub fn new() -> Option<Self> {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        }))
        .ok()?;
        let descriptor = wgpu::DeviceDescriptor {
            label: Some("filmcraft-gpu"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::default(),
            trace: wgpu::Trace::Off,
        };
        let (device, queue) = pollster::block_on(adapter.request_device(&descriptor)).ok()?;

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("filmcraft-gpu"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADER)),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("filmcraft-gpu"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("filmcraft-gpu"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("filmcraft-gpu"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba32Float,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        Some(Self { device, queue, pipeline, layout })
    }

    /// Execute `plan` on the GPU and read the canvas back as a linear-light premultiplied f32
    /// image. `None` when the plan uses features the GPU compositor does not handle yet
    /// (composite steps, standard-effect stages, colour-managed input, non-Normal blends):
    /// callers keep the CPU reference.
    pub fn render(&self, plan: &FramePlan) -> Option<Image> {
        match plan {
            FramePlan::Image(img) => Some(img.clone()),
            FramePlan::Layers { width, height, layers } => {
                if layers
                    .iter()
                    .any(|l| l.fx.is_some() || l.input.is_some() || l.blend != Blend::Normal)
                {
                    return None;
                }
                self.render_layers(*width as u32, *height as u32, layers)
            }
            FramePlan::Composite { .. } => None,
        }
    }

    fn render_layers(&self, width: u32, height: u32, layers: &[PlanLayer]) -> Option<Image> {
        if width == 0 || height == 0 {
            return None;
        }

        struct Prepared {
            bind_group: wgpu::BindGroup,
            _uniform: wgpu::Buffer,
            _texture: wgpu::Texture,
            _view: wgpu::TextureView,
        }

        let mut prepared: Vec<Prepared> = Vec::with_capacity(layers.len());
        for layer in layers {
            let (fw, fh, px) = layer.frame.to_linear_f32_decimated_with(1, None);
            if fw == 0 || fh == 0 {
                continue;
            }
            let (fw, fh) = (fw as u32, fh as u32);

            let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("filmcraft-gpu-source"),
                size: wgpu::Extent3d { width: fw, height: fh, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba32Float,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });

            let mut pixels = Vec::with_capacity(px.len() * 4);
            for v in &px {
                pixels.extend_from_slice(&v.to_le_bytes());
            }
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &pixels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(fw * 16),
                    rows_per_image: Some(fh),
                },
                wgpu::Extent3d { width: fw, height: fh, depth_or_array_layers: 1 },
            );
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

            let m = &layer.matrix;
            let mut data = Vec::with_capacity(48);
            for v in [
                m.a as f32, m.b as f32, m.c as f32, m.d as f32,
                m.e as f32, m.f as f32, width as f32, height as f32,
                layer.opacity, fw as f32, fh as f32, 0.0,
            ] {
                data.extend_from_slice(&v.to_le_bytes());
            }
            let uniform = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("filmcraft-gpu-uniforms"),
                size: 48,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.queue.write_buffer(&uniform, 0, &data);

            let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("filmcraft-gpu-bindings"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                ],
            });
            prepared.push(Prepared {
                bind_group,
                _uniform: uniform,
                _texture: texture,
                _view: view,
            });
        }

        let target = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("filmcraft-gpu-canvas"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());

        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_row = (width * 16).div_ceil(align) * align;
        let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("filmcraft-gpu-readback"),
            size: u64::from(padded_row) * u64::from(height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("filmcraft-gpu") });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("filmcraft-gpu"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.pipeline);
            for p in &prepared {
                pass.set_bind_group(0, &p.bind_group, &[]);
                pass.draw(0..6, 0..1);
            }
        }
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        self.queue.submit(Some(encoder.finish()));

        let slice = readback.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        wgpu::util::DownloadBuffer::read_buffer(
            &self.device,
            &self.queue,
            &slice,
            move |result| {
                let _ = tx.send(result);
            },
        );
        self.device.poll(wgpu::Maintain::Wait);
        let bytes = rx.recv().ok()?.ok()?;

        let mut px = Vec::with_capacity(width as usize * height as usize * 4);
        for row in 0..height as usize {
            let start = row * padded_row as usize;
            for ch in 0..width as usize * 4 {
                let o = start + ch * 4;
                px.push(f32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]));
            }
        }
        Some(Image { w: width as usize, h: height as usize, px })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use filmcraft_frame::VideoFrame;
    use filmcraft_geom::Affine;
    use filmcraft_render::plan::{execute_cpu, FramePlan, PlanLayer};

    #[test]
    fn enumeration_does_not_panic() {
        let _ = available();
        let _ = backends();
    }

    #[test]
    fn normal_layer_matches_cpu_reference() {
        let Some(gpu) = GpuCompositor::new() else {
            return;
        };
        let frame = Arc::new(VideoFrame::rgba_f32(
            2,
            2,
            vec![
                0.25, 0.0, 0.0, 1.0, 0.0, 0.5, 0.0, 1.0, 0.0, 0.0, 0.75, 1.0, 0.1, 0.2, 0.3, 0.5,
            ],
        ));
        let plan = FramePlan::Layers {
            width: 2,
            height: 2,
            layers: vec![PlanLayer::new(frame, Affine::IDENTITY, 1.0, Blend::Normal)],
        };
        let cpu = execute_cpu(&plan);
        let gpu_img = gpu.render(&plan).expect("GPU render");
        assert_eq!((gpu_img.w, gpu_img.h), (cpu.w, cpu.h));
        assert_eq!(gpu_img.px.len(), cpu.px.len());
        for (a, b) in gpu_img.px.iter().zip(cpu.px.iter()) {
            assert!((a - b).abs() <= 1e-5, "GPU {a} vs CPU {b}");
        }
    }
}
