struct MeshUniform {
    albedo: vec4<f32>,
    metallic: f32,
    roughness: f32,
    ior: f32,
    flags: u32,
}

struct ObjectUniform {
    mvp: mat4x4<f32>,
}

struct Vertex {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tangent: vec3<f32>,
    @location(3) uv: vec2<f32>,
}

struct Fragment {
    @builtin(position) position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) tangent: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

@group(0) @binding(0)
var<uniform> object_uniform: ObjectUniform;

@group(1) @binding(0)
var<uniform> mesh_uniform: MeshUniform;
@group(1) @binding(1)
var color_texture: texture_2d<f32>;

@vertex
fn vs_main(in: Vertex) -> Fragment {
    var out: Fragment;
    out.position = object_uniform.mvp * vec4<f32>(in.position, 1.0);
    out.normal = in.normal;
    out.tangent = in.tangent;
    out.uv = in.uv;
    return out;
}

@fragment
fn fs_main(in: Fragment) -> @location(0) vec4<f32> {
    // return vec4<f32>((in.normal + 1.0) / 2, 1.0);
    let dims = textureDimensions(color_texture);
    let uv = vec2<i32>(in.uv * vec2<f32>(dims));
    return textureLoad(color_texture, uv, 0);
}
