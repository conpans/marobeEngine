// Shadow pass - renders depth from light's perspective

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
}

// Shadow uniform - just the light space matrix
struct ShadowUniform {
    light_space_matrix: mat4x4<f32>,
}

@group(0) @binding(0) var<uniform> shadow: ShadowUniform;

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    
    // Transform vertex to light space
    let world_pos = vec4<f32>(in.position, 1.0);
    out.clip_position = shadow.light_space_matrix * world_pos;
    
    return out;
}

// No fragment shader needed - we only care about depth!
