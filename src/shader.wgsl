// Vertex shader input - NOW WITH TANGENT AND BITANGENT!
struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec3<f32>,
    @location(4) tangent: vec3<f32>,     // NEW: For TBN matrix
    @location(5) bitangent: vec3<f32>,   // NEW: For TBN matrix
}

// Vertex shader output / Fragment shader input
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec3<f32>,
    @location(4) shadow_pos: vec4<f32>,
    @location(5) tangent: vec3<f32>,     // NEW: Pass tangent to fragment shader
    @location(6) bitangent: vec3<f32>,   // NEW: Pass bitangent to fragment shader
}

// Camera uniform (view-projection matrix + camera position)
struct CameraUniform {
    view_proj: mat4x4<f32>,
    camera_pos: vec3<f32>,
    _padding: f32,  // Alignment padding
}

// Light uniform - SPLIT BUFFER #1 (just light properties)
struct LightUniform {
    direction: vec4<f32>,       // 16 bytes
    color: vec4<f32>,           // 16 bytes
    ambient_strength: f32,      // 4 bytes
    _padding: vec3<f32>,        // 44 bytes padding = 64 total
}

// Shadow uniform - SPLIT BUFFER #2 (just shadow matrix)
struct ShadowUniform {
    light_space_matrix: mat4x4<f32>,  // 64 bytes
}

// Bind groups
@group(0) @binding(0) var<uniform> camera: CameraUniform;

@group(1) @binding(0) var<uniform> light: LightUniform;
@group(1) @binding(1) var shadow_map: texture_depth_2d;
@group(1) @binding(2) var shadow_sampler: sampler_comparison;
@group(1) @binding(3) var<uniform> shadow: ShadowUniform;

// NEW: Texture bindings - now with NORMAL MAPS!
@group(2) @binding(0) var base_texture: texture_2d<f32>;
@group(2) @binding(1) var base_sampler: sampler;
@group(2) @binding(2) var normal_map: texture_2d<f32>;  // NEW: Normal map!
@group(2) @binding(3) var normal_sampler: sampler;      // NEW: Normal map sampler!

// NEW: Material properties for specular lighting + reflections
struct MaterialProperties {
    specular_strength: f32,
    shininess: f32,
    metallic: f32,
    _padding: f32,
}

@group(3) @binding(0) var<uniform> material: MaterialProperties;

// NEW: Environment map for reflections (Group 1 with lighting)
@group(1) @binding(4) var environment_map: texture_cube<f32>;
@group(1) @binding(5) var environment_sampler: sampler;

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    
    let world_pos = vec4<f32>(in.position, 1.0);
    out.clip_position = camera.view_proj * world_pos;
    out.world_position = in.position;
    out.normal = in.normal;
    out.uv = in.uv;
    out.color = in.color;
    
    // Pass tangent and bitangent to fragment shader
    out.tangent = in.tangent;
    out.bitangent = in.bitangent;
    
    // Transform position to light space for shadow mapping
    out.shadow_pos = shadow.light_space_matrix * world_pos;
    
    return out;
}

// PCF (Percentage Closer Filtering) for soft shadows
fn sample_shadow(shadow_pos: vec4<f32>) -> f32 {
    // Perspective divide
    var proj_coords = shadow_pos.xyz / shadow_pos.w;
    
    // Map from [-1, 1] to [0, 1]
    proj_coords = proj_coords * 0.5 + 0.5;
    
    // Check if outside shadow map bounds
    if (proj_coords.x < 0.0 || proj_coords.x > 1.0 ||
        proj_coords.y < 0.0 || proj_coords.y > 1.0 ||
        proj_coords.z > 1.0) {
        return 1.0; // No shadow outside bounds
    }
    
    // Sample shadow map with PCF (3x3 kernel)
    let texel_size = 1.0 / 2048.0; // Shadow map resolution
    var shadow_sum = 0.0;
    var sample_count = 0.0;
    
    for (var x = -1; x <= 1; x++) {
        for (var y = -1; y <= 1; y++) {
            let offset = vec2<f32>(f32(x), f32(y)) * texel_size;
            let sample_pos = proj_coords.xy + offset;
            
            // Use comparison sampler for depth testing
            let shadow_depth = textureSampleCompare(
                shadow_map,
                shadow_sampler,
                sample_pos,
                proj_coords.z - 0.001  // Reduced bias for tighter shadows
            );
            
            shadow_sum += shadow_depth;
            sample_count += 1.0;
        }
    }
    
    return shadow_sum / sample_count;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Sample the base texture
    let texture_color = textureSample(base_texture, base_sampler, in.uv);
    
    // Mix texture with vertex color
    let surface_color = texture_color.rgb * 0.8 + in.color * 0.2;
    
    // ========================================
    // TBN NORMAL MAPPING - THE MAGIC HAPPENS HERE!
    // ========================================
    
    // Build TBN matrix (transforms from tangent space to world space)
    let T = normalize(in.tangent);
    let B = normalize(in.bitangent);
    let N = normalize(in.normal);
    
    // TBN matrix: columns are the tangent space basis vectors
    let TBN = mat3x3<f32>(T, B, N);
    
    // Sample the normal map
    // Normal map stores normals in tangent space as RGB colors (0-1 range)
    let normal_map_sample = textureSample(normal_map, normal_sampler, in.uv).rgb;
    
    // Convert from [0, 1] range to [-1, 1] range
    var tangent_normal = normal_map_sample * 2.0 - 1.0;
    
    // Transform normal from tangent space to world space using TBN matrix
    let world_normal = normalize(TBN * tangent_normal);
    
    // Use the perturbed world-space normal for lighting!
    let normal = world_normal;
    
    // ========================================
    // LIGHTING with SPECULAR HIGHLIGHTS!
    // ========================================
    
    // Light direction (negate because we want direction TO light, not FROM)
    let light_dir = normalize(-light.direction.xyz);
    
    // View direction (from surface to camera)
    let view_dir = normalize(camera.camera_pos - in.world_position);
    
    // Ambient lighting
    let ambient = light.ambient_strength * light.color.rgb;
    
    // Diffuse lighting (Lambertian) - NOW USING PERTURBED NORMAL!
    let diffuse_strength = max(dot(normal, light_dir), 0.0);
    let diffuse = diffuse_strength * light.color.rgb;
    
    // Specular lighting (Blinn-Phong)
    // Only calculate specular if surface is facing the light
    var specular = vec3<f32>(0.0);
    if (diffuse_strength > 0.0) {
        // Halfway vector between view and light directions
        let halfway_dir = normalize(light_dir + view_dir);
        
        // Calculate specular intensity
        let spec_angle = max(dot(normal, halfway_dir), 0.0);
        let spec_intensity = pow(spec_angle, material.shininess);
        
        // Apply material's specular properties
        specular = spec_intensity * material.specular_strength * light.color.rgb;
    }
    
    // Sample shadow map
    let shadow_factor = sample_shadow(in.shadow_pos);
    
    // Combine lighting (ambient always present, diffuse+specular only where not in shadow)
    let lighting = ambient + ((diffuse + specular) * shadow_factor);
    
    // Apply lighting to surface color
    var final_color = surface_color * lighting;
    
    // ========================================
    // ENVIRONMENT MAPPING (Reflections!)
    // ========================================
    if (material.metallic > 0.0) {
        // Calculate reflection vector
        // reflect() returns the reflection of view_dir around the normal
        let reflect_dir = reflect(-view_dir, normal);
        
        // Sample environment map
        let reflection_color = textureSample(environment_map, environment_sampler, reflect_dir).rgb;
        
        // Mix reflection with base color based on metallic value
        // metallic = 0.0: no reflection (use lit surface color)
        // metallic = 1.0: full reflection (mirror-like)
        final_color = mix(final_color, reflection_color, material.metallic);
    }
    
    return vec4<f32>(final_color, 1.0);
}
