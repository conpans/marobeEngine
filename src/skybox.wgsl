// Skybox Shader - Renders environment cube around the camera

struct CameraUniform {
    view_proj: mat4x4<f32>,
    camera_pos: vec3<f32>,
    _padding: f32,
}

@group(0) @binding(0) var<uniform> camera: CameraUniform;
@group(1) @binding(0) var skybox_texture: texture_cube<f32>;
@group(1) @binding(1) var skybox_sampler: sampler;

struct VertexInput {
    @location(0) position: vec3<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) tex_coords: vec3<f32>,
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    
    // Transform the skybox position
    // We use only the rotation part of the view-proj matrix (no translation)
    // This makes the skybox follow the camera
    var view_proj = camera.view_proj;
    
    // Remove translation from view matrix by zeroing out the last column's xyz
    // This keeps the skybox centered on the camera
    view_proj[3][0] = 0.0;
    view_proj[3][1] = 0.0;
    view_proj[3][2] = 0.0;
    
    // Transform position
    let pos = view_proj * vec4<f32>(in.position, 1.0);
    
    // Output position with z = w to ensure skybox is at maximum depth
    out.clip_position = vec4<f32>(pos.xy, pos.w, pos.w);
    
    // Use the vertex position as texture coordinates for the cubemap
    out.tex_coords = in.position;
    
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Sample the cubemap using the direction vector
    let color = textureSample(skybox_texture, skybox_sampler, in.tex_coords);
    return color;
}
