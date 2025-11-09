use glam::{Mat4, Vec3};

// Light data sent to GPU - ONLY light properties (no shadow matrix!)
// IMPORTANT: Padded to 64 bytes to match WGSL struct size
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct LightUniform {
    pub direction: [f32; 4],      // 16 bytes (vec4)
    pub color: [f32; 4],           // 16 bytes (vec4)
    pub ambient_strength: f32,     // 4 bytes
    pub _padding: [f32; 11],       // 44 bytes = 64 total (matches WGSL!)
}

// Shadow matrix sent to GPU - SEPARATE buffer for clean alignment
// IMPORTANT: This is exactly 64 bytes (one mat4x4) - no weird padding needed!
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ShadowUniform {
    pub light_space_matrix: [[f32; 4]; 4], // 64 bytes (mat4x4)
}

impl LightUniform {
    pub fn new() -> Self {
        Self {
            // Light coming from top-right (like afternoon sun)
            direction: [0.3, -0.8, 0.5, 0.0],
            // Warm sunlight color  
            color: [1.0, 0.95, 0.8, 0.0],
            // Ambient light strength (reduced for darker shadows)
            ambient_strength: 0.15,
            // Padding to reach 64 bytes
            _padding: [0.0; 11],
        }
    }

    pub fn update_direction(&mut self, direction: Vec3) {
        let normalized = direction.normalize();
        self.direction = [normalized.x, normalized.y, normalized.z, 0.0];
    }

    pub fn set_color(&mut self, r: f32, g: f32, b: f32) {
        self.color = [r, g, b, 0.0];
    }

    pub fn set_ambient(&mut self, strength: f32) {
        self.ambient_strength = strength;
    }
}

impl ShadowUniform {
    pub fn new() -> Self {
        Self {
            light_space_matrix: Mat4::IDENTITY.to_cols_array_2d(),
        }
    }

    // Compute the light space matrix (view-projection from light's perspective)
    pub fn update_light_space_matrix(&mut self, light_direction: Vec3, focus_point: Vec3, scene_radius: f32) {
        // Light position (move light back from focus point along light direction)
        let light_distance = scene_radius * 2.0; // Position light far enough back
        let light_pos = focus_point - light_direction.normalize() * light_distance;
        
        // View matrix from light's perspective
        let light_view = Mat4::look_at_rh(light_pos, focus_point, Vec3::Y);
        
        // Orthographic projection for directional light
        // Cover area around focus point
        let ortho_size = scene_radius;
        let light_proj = Mat4::orthographic_rh(
            -ortho_size, ortho_size,  // left, right
            -ortho_size, ortho_size,  // bottom, top
            0.1,                       // near
            light_distance * 2.5       // far (enough to cover scene)
        );
        
        // Combine into light space matrix
        let light_space = light_proj * light_view;
        self.light_space_matrix = light_space.to_cols_array_2d();
    }
}