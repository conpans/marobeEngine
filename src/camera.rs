use glam::{Mat4, Vec3};

// Camera uniform buffer - sent to GPU
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniform {
    view_proj: [[f32; 4]; 4],    // 64 bytes
    camera_pos: [f32; 3],         // 12 bytes
    _padding: f32,                // 4 bytes - total 80 bytes
}

impl CameraUniform {
    pub fn new() -> Self {
        Self {
            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            camera_pos: [0.0, 0.0, 0.0],
            _padding: 0.0,
        }
    }

    pub fn update_view_proj(&mut self, camera: &Camera) {
        self.view_proj = camera.build_view_projection_matrix().to_cols_array_2d();
        let cam_pos = camera.get_camera_position();
        self.camera_pos = [cam_pos.x, cam_pos.y, cam_pos.z];
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CameraMode {
    FirstPerson,
    ThirdPerson,
}

// Camera that supports both FPS and third-person modes
pub struct Camera {
    // Player position (where the player character is)
    pub player_position: Vec3,
    pub player_velocity: Vec3,
    pub on_ground: bool,
    
    // Camera rotation
    pub yaw: f32,   
    pub pitch: f32,
    
    // Camera mode
    pub mode: CameraMode,
    pub third_person_distance: f32,
    
    // Projection settings
    pub aspect: f32,
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
}

impl Camera {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            player_position: Vec3::new(0.0, 0.85, 0.0), // Player is 1.7m tall, center at 0.85
            player_velocity: Vec3::ZERO,
            on_ground: false,
            yaw: -90.0f32.to_radians(),
            pitch: 0.0,
            mode: CameraMode::FirstPerson,
            third_person_distance: 5.0,
            aspect: width as f32 / height as f32,
            fovy: 45.0f32.to_radians(),
            znear: 0.1,
            zfar: 100.0,
        }
    }

    // Get actual camera position (different from player position in third-person)
    pub fn get_camera_position(&self) -> Vec3 {
        match self.mode {
            CameraMode::FirstPerson => {
                // Camera at eye height
                self.player_position + Vec3::new(0.0, 0.85, 0.0)
            }
            CameraMode::ThirdPerson => {
                // Camera behind and above player
                let direction = Vec3::new(
                    self.yaw.cos() * self.pitch.cos(),
                    self.pitch.sin(),
                    self.yaw.sin() * self.pitch.cos(),
                ).normalize();
                
                // Position camera behind the player
                self.player_position + Vec3::new(0.0, 1.5, 0.0) - direction * self.third_person_distance
            }
        }
    }

    // Get look target (what camera is looking at)
    fn get_look_target(&self) -> Vec3 {
        match self.mode {
            CameraMode::FirstPerson => {
                // Look in the direction of yaw/pitch
                let direction = Vec3::new(
                    self.yaw.cos() * self.pitch.cos(),
                    self.pitch.sin(),
                    self.yaw.sin() * self.pitch.cos(),
                );
                self.get_camera_position() + direction
            }
            CameraMode::ThirdPerson => {
                // Look at player
                self.player_position + Vec3::new(0.0, 1.0, 0.0)
            }
        }
    }

    pub fn build_view_projection_matrix(&self) -> Mat4 {
        let view = self.build_view_matrix();
        let proj = self.build_projection_matrix();
        proj * view
    }

    fn build_view_matrix(&self) -> Mat4 {
        let camera_pos = self.get_camera_position();
        let look_target = self.get_look_target();
        Mat4::look_at_rh(camera_pos, look_target, Vec3::Y)
    }

    fn build_projection_matrix(&self) -> Mat4 {
        Mat4::perspective_rh(self.fovy, self.aspect, self.znear, self.zfar)
    }

    pub fn get_forward_xz(&self) -> Vec3 {
        // Forward on XZ plane only (for walking)
        Vec3::new(self.yaw.cos(), 0.0, self.yaw.sin()).normalize()
    }

    pub fn get_right(&self) -> Vec3 {
        self.get_forward_xz().cross(Vec3::Y).normalize()
    }

    pub fn apply_gravity(&mut self, dt: f32) {
        if !self.on_ground {
            self.player_velocity.y -= 9.8 * dt; // Gravity
        }
    }

    pub fn apply_collision(&mut self) {
        // Simple ground collision - player is 1.7m tall, so bottom is at y - 0.85
        let player_bottom = self.player_position.y - 0.85;
        if player_bottom < 0.0 {
            self.player_position.y = 0.85; // Put player back on ground
            self.player_velocity.y = 0.0;
            self.on_ground = true;
        } else {
            self.on_ground = false;
        }
    }

    pub fn toggle_mode(&mut self) {
        self.mode = match self.mode {
            CameraMode::FirstPerson => CameraMode::ThirdPerson,
            CameraMode::ThirdPerson => CameraMode::FirstPerson,
        };
    }
}