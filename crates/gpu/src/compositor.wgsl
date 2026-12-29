struct Globals {
    mat: vec4<f32>,
    off: vec4<f32>,
    params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var tex: texture_2d<f32>;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 1.0),
    );
    let c = corners[vi];
    let px = vec2<f32>(c.x * g.params.y, c.y * g.params.z);
    let x = g.mat.x * px.x + g.mat.z * px.y + g.off.x;
    let y = g.mat.y * px.x + g.mat.w * px.y + g.off.y;
    var result: VsOut;
    result.pos = vec4<f32>(x / g.off.z * 2.0 - 1.0, 1.0 - y / g.off.w * 2.0, 0.0, 1.0);
    result.uv = c;
    return result;
}

@fragment
fn fs_main(input: VsOut) -> @location(0) vec4<f32> {
    let dims = textureDimensions(tex);
    let last = vec2<i32>(dims) - vec2<i32>(1);
    let coord = clamp(vec2<i32>(input.uv * vec2<f32>(dims)), vec2<i32>(0), last);
    let c = textureLoad(tex, coord, 0);
    return c * g.params.x;
}
