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

@group(0) @binding(0)
var<uniform> object_uniform: ObjectUniform;

@group(1) @binding(0)
var<uniform> mesh_uniform: MeshUniform;

@vertex
fn vs_main(in: Vertex) -> @builtin(position) vec4<f32> {
    let x = object_uniform.mvp * vec4<f32>(in.position, 1.0);
    return vec4<f32>(x.xyz, 1.0);
    // return vec4<f32>(in.position.xy * 0.5, in.position.z * 0.25 + 0.5, 1.0);
}

@fragment
fn fs_main() -> @location(0) vec4<f32> {
    return mesh_uniform.albedo;
}
