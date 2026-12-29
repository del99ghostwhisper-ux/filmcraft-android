//! GPU compositor (wgpu) for FilmCraft.
//!
//! Step 1 skeleton: reports which graphics backends/adapters wgpu can see on this device.
//! The off-screen compositor that executes [`filmcraft_render::plan::FramePlan`] on the GPU
//! arrives next; until then preview, thumbnails and export stay on the CPU reference path
//! (`filmcraft_render`), which is also the oracle the GPU compositor is tested against.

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enumeration_does_not_panic() {
        let _ = available();
        let _ = backends();
    }
}
