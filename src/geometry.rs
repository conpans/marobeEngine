use glam::Vec3;

// Vertex for 3D geometry with normal, UV coordinates, color, AND tangent/bitangent for normal mapping
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub color: [f32; 3],
    pub tangent: [f32; 3],    // NEW: For TBN matrix
    pub bitangent: [f32; 3],  // NEW: For TBN matrix
}

impl Vertex {
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                // Position
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                // Normal
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x3,
                },
                // UV
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; 3]>() * 2) as wgpu::BufferAddress,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32x2,
                },
                // Color
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; 3]>() * 2 + std::mem::size_of::<[f32; 2]>()) as wgpu::BufferAddress,
                    shader_location: 3,
                    format: wgpu::VertexFormat::Float32x3,
                },
                // NEW: Tangent
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; 3]>() * 3 + std::mem::size_of::<[f32; 2]>()) as wgpu::BufferAddress,
                    shader_location: 4,
                    format: wgpu::VertexFormat::Float32x3,
                },
                // NEW: Bitangent
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; 3]>() * 4 + std::mem::size_of::<[f32; 2]>()) as wgpu::BufferAddress,
                    shader_location: 5,
                    format: wgpu::VertexFormat::Float32x3,
                },
            ],
        }
    }
}

// NEW: Calculate tangent and bitangent for a triangle
// This is the foundation of TBN normal mapping!
fn calculate_tangent_bitangent(
    pos0: Vec3, pos1: Vec3, pos2: Vec3,
    uv0: [f32; 2], uv1: [f32; 2], uv2: [f32; 2],
) -> (Vec3, Vec3) {
    // Edge vectors
    let edge1 = pos1 - pos0;
    let edge2 = pos2 - pos0;
    
    // UV delta vectors
    let delta_uv1 = [uv1[0] - uv0[0], uv1[1] - uv0[1]];
    let delta_uv2 = [uv2[0] - uv0[0], uv2[1] - uv0[1]];
    
    // Calculate tangent and bitangent using the formula:
    // edge1 = delta_uv1.x * T + delta_uv1.y * B
    // edge2 = delta_uv2.x * T + delta_uv2.y * B
    // Solving for T and B gives us the tangent and bitangent
    
    let f = 1.0 / (delta_uv1[0] * delta_uv2[1] - delta_uv2[0] * delta_uv1[1]);
    
    let tangent = Vec3::new(
        f * (delta_uv2[1] * edge1.x - delta_uv1[1] * edge2.x),
        f * (delta_uv2[1] * edge1.y - delta_uv1[1] * edge2.y),
        f * (delta_uv2[1] * edge1.z - delta_uv1[1] * edge2.z),
    );
    
    let bitangent = Vec3::new(
        f * (-delta_uv2[0] * edge1.x + delta_uv1[0] * edge2.x),
        f * (-delta_uv2[0] * edge1.y + delta_uv1[0] * edge2.y),
        f * (-delta_uv2[0] * edge1.z + delta_uv1[0] * edge2.z),
    );
    
    // Normalize
    let tangent = tangent.normalize();
    let bitangent = bitangent.normalize();
    
    (tangent, bitangent)
}

// NEW: Material-based scene organization
pub struct SceneGeometry {
    pub grass: Vec<Vertex>,      // Ground
    pub wood: Vec<Vertex>,        // Tree trunks
    pub foliage: Vec<Vertex>,     // Tree leaves
    pub stone: Vec<Vertex>,       // Stone buildings
    pub concrete: Vec<Vertex>,    // Concrete buildings
    pub colored: Vec<Vertex>,     // Colored test cubes
}

impl SceneGeometry {
    pub fn new() -> Self {
        Self {
            grass: Vec::new(),
            wood: Vec::new(),
            foliage: Vec::new(),
            stone: Vec::new(),
            concrete: Vec::new(),
            colored: Vec::new(),
        }
    }
}

// Generate cube vertices with proper normals, UVs, AND tangent/bitangent for each face
pub fn create_cube(center: Vec3, size: f32, color: [f32; 3]) -> Vec<Vertex> {
    let half = size / 2.0;
    let mut vertices = Vec::new();
    
    // We'll build each face as two triangles (6 vertices each)
    // For each triangle, we calculate its tangent/bitangent
    
    // Helper to create a triangle with TBN
    let mut add_triangle = |v0: Vertex, v1: Vertex, v2: Vertex| {
        let pos0 = Vec3::from(v0.position);
        let pos1 = Vec3::from(v1.position);
        let pos2 = Vec3::from(v2.position);
        
        let (tangent, bitangent) = calculate_tangent_bitangent(
            pos0, pos1, pos2,
            v0.uv, v1.uv, v2.uv
        );
        
        let t = [tangent.x, tangent.y, tangent.z];
        let b = [bitangent.x, bitangent.y, bitangent.z];
        
        vertices.push(Vertex { tangent: t, bitangent: b, ..v0 });
        vertices.push(Vertex { tangent: t, bitangent: b, ..v1 });
        vertices.push(Vertex { tangent: t, bitangent: b, ..v2 });
    };
    
    // Front face (+Z) - two triangles
    add_triangle(
        Vertex { position: [center.x - half, center.y - half, center.z + half], normal: [0.0, 0.0, 1.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + half, center.y - half, center.z + half], normal: [0.0, 0.0, 1.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + half, center.y + half, center.z + half], normal: [0.0, 0.0, 1.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    add_triangle(
        Vertex { position: [center.x + half, center.y + half, center.z + half], normal: [0.0, 0.0, 1.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - half, center.y + half, center.z + half], normal: [0.0, 0.0, 1.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - half, center.y - half, center.z + half], normal: [0.0, 0.0, 1.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    
    // Back face (-Z)
    add_triangle(
        Vertex { position: [center.x - half, center.y - half, center.z - half], normal: [0.0, 0.0, -1.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - half, center.y + half, center.z - half], normal: [0.0, 0.0, -1.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + half, center.y + half, center.z - half], normal: [0.0, 0.0, -1.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    add_triangle(
        Vertex { position: [center.x + half, center.y + half, center.z - half], normal: [0.0, 0.0, -1.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + half, center.y - half, center.z - half], normal: [0.0, 0.0, -1.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - half, center.y - half, center.z - half], normal: [0.0, 0.0, -1.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    
    // Top face (+Y)
    add_triangle(
        Vertex { position: [center.x - half, center.y + half, center.z - half], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - half, center.y + half, center.z + half], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + half, center.y + half, center.z + half], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    add_triangle(
        Vertex { position: [center.x + half, center.y + half, center.z + half], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + half, center.y + half, center.z - half], normal: [0.0, 1.0, 0.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - half, center.y + half, center.z - half], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    
    // Bottom face (-Y)
    add_triangle(
        Vertex { position: [center.x - half, center.y - half, center.z - half], normal: [0.0, -1.0, 0.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + half, center.y - half, center.z - half], normal: [0.0, -1.0, 0.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + half, center.y - half, center.z + half], normal: [0.0, -1.0, 0.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    add_triangle(
        Vertex { position: [center.x + half, center.y - half, center.z + half], normal: [0.0, -1.0, 0.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - half, center.y - half, center.z + half], normal: [0.0, -1.0, 0.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - half, center.y - half, center.z - half], normal: [0.0, -1.0, 0.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    
    // Right face (+X)
    add_triangle(
        Vertex { position: [center.x + half, center.y - half, center.z - half], normal: [1.0, 0.0, 0.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + half, center.y + half, center.z - half], normal: [1.0, 0.0, 0.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + half, center.y + half, center.z + half], normal: [1.0, 0.0, 0.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    add_triangle(
        Vertex { position: [center.x + half, center.y + half, center.z + half], normal: [1.0, 0.0, 0.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + half, center.y - half, center.z + half], normal: [1.0, 0.0, 0.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + half, center.y - half, center.z - half], normal: [1.0, 0.0, 0.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    
    // Left face (-X)
    add_triangle(
        Vertex { position: [center.x - half, center.y - half, center.z - half], normal: [-1.0, 0.0, 0.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - half, center.y - half, center.z + half], normal: [-1.0, 0.0, 0.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - half, center.y + half, center.z + half], normal: [-1.0, 0.0, 0.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    add_triangle(
        Vertex { position: [center.x - half, center.y + half, center.z + half], normal: [-1.0, 0.0, 0.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - half, center.y + half, center.z - half], normal: [-1.0, 0.0, 0.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - half, center.y - half, center.z - half], normal: [-1.0, 0.0, 0.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    
    vertices
}

// Create a player character
pub fn create_player(position: Vec3) -> Vec<Vertex> {
    // Load character model (will use fallback humanoid if file not found)
    let model = crate::model_loader::Model::load_or_generate_character("models/character.obj");
    
    // Offset model to player position and add TBN data
    let mut vertices = Vec::new();
    
    // Process triangles in groups of 3 to calculate TBN
    for chunk in model.vertices.chunks(3) {
        if chunk.len() == 3 {
            let v0 = chunk[0];
            let v1 = chunk[1];
            let v2 = chunk[2];
            
            let pos0 = Vec3::from(v0.position) + Vec3::new(position.x, position.y - 0.85, position.z);
            let pos1 = Vec3::from(v1.position) + Vec3::new(position.x, position.y - 0.85, position.z);
            let pos2 = Vec3::from(v2.position) + Vec3::new(position.x, position.y - 0.85, position.z);
            
            let (tangent, bitangent) = calculate_tangent_bitangent(pos0, pos1, pos2, v0.uv, v1.uv, v2.uv);
            let t = [tangent.x, tangent.y, tangent.z];
            let b = [bitangent.x, bitangent.y, bitangent.z];
            
            vertices.push(Vertex {
                position: [pos0.x, pos0.y, pos0.z],
                tangent: t,
                bitangent: b,
                ..v0
            });
            vertices.push(Vertex {
                position: [pos1.x, pos1.y, pos1.z],
                tangent: t,
                bitangent: b,
                ..v1
            });
            vertices.push(Vertex {
                position: [pos2.x, pos2.y, pos2.z],
                tangent: t,
                bitangent: b,
                ..v2
            });
        }
    }
    
    vertices
}

// Create ground plane with tiling UVs
fn create_ground(size: f32) -> Vec<Vertex> {
    let half = size / 2.0;
    let color = [0.3, 0.5, 0.3];
    let normal = [0.0, 1.0, 0.0];
    let uv_scale = 10.0;
    
    let mut vertices = Vec::new();
    
    // First triangle (CCW when viewed from above)
    let v0 = Vertex { position: [-half, 0.0, -half], normal, uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] };
    let v1 = Vertex { position: [-half, 0.0, half], normal, uv: [0.0, uv_scale], color, tangent: [0.0; 3], bitangent: [0.0; 3] };
    let v2 = Vertex { position: [half, 0.0, half], normal, uv: [uv_scale, uv_scale], color, tangent: [0.0; 3], bitangent: [0.0; 3] };
    
    let (tangent, bitangent) = calculate_tangent_bitangent(
        Vec3::from(v0.position), Vec3::from(v1.position), Vec3::from(v2.position),
        v0.uv, v1.uv, v2.uv
    );
    let t = [tangent.x, tangent.y, tangent.z];
    let b = [bitangent.x, bitangent.y, bitangent.z];
    
    vertices.push(Vertex { tangent: t, bitangent: b, ..v0 });
    vertices.push(Vertex { tangent: t, bitangent: b, ..v1 });
    vertices.push(Vertex { tangent: t, bitangent: b, ..v2 });
    
    // Second triangle (CCW when viewed from above)
    let v0 = Vertex { position: [-half, 0.0, -half], normal, uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] };
    let v1 = Vertex { position: [half, 0.0, half], normal, uv: [uv_scale, uv_scale], color, tangent: [0.0; 3], bitangent: [0.0; 3] };
    let v2 = Vertex { position: [half, 0.0, -half], normal, uv: [uv_scale, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] };
    
    let (tangent, bitangent) = calculate_tangent_bitangent(
        Vec3::from(v0.position), Vec3::from(v1.position), Vec3::from(v2.position),
        v0.uv, v1.uv, v2.uv
    );
    let t = [tangent.x, tangent.y, tangent.z];
    let b = [bitangent.x, bitangent.y, bitangent.z];
    
    vertices.push(Vertex { tangent: t, bitangent: b, ..v0 });
    vertices.push(Vertex { tangent: t, bitangent: b, ..v1 });
    vertices.push(Vertex { tangent: t, bitangent: b, ..v2 });
    
    vertices
}

// Create tree trunk
fn create_trunk(position: Vec3, height: f32, width: f32) -> Vec<Vertex> {
    let mut vertices = Vec::new();
    let brown = [0.4, 0.25, 0.1];
    
    let segments = (height / 0.3).ceil() as i32;
    for i in 0..segments {
        let y = position.y + (i as f32 * height / segments as f32) + height / (segments as f32 * 2.0);
        vertices.extend(create_cube(
            Vec3::new(position.x, y, position.z),
            width,
            brown
        ));
    }
    
    vertices
}

// Create tree foliage
fn create_foliage(position: Vec3, radius: f32) -> Vec<Vertex> {
    let mut vertices = Vec::new();
    let dark_green = [0.1, 0.6, 0.1];
    let light_green = [0.2, 0.8, 0.2];
    
    let detail = 5;
    let cube_size = radius * 0.4;
    
    for x in -detail..=detail {
        for y in -detail..=detail {
            for z in -detail..=detail {
                let offset = Vec3::new(
                    x as f32 * cube_size * 0.5,
                    y as f32 * cube_size * 0.5,
                    z as f32 * cube_size * 0.5
                );
                
                if offset.length() <= radius {
                    let color = if (x + y + z) % 2 == 0 { dark_green } else { light_green };
                    vertices.extend(create_cube(
                        position + offset,
                        cube_size * 0.9,
                        color
                    ));
                }
            }
        }
    }
    
    vertices
}

// Build scene with materials separated
pub fn build_scene() -> SceneGeometry {
    let mut scene = SceneGeometry::new();
    
    // Ground (GRASS material)
    scene.grass.extend(create_ground(50.0));
    
    // Trees - separate trunks (WOOD) from leaves (FOLIAGE)
    let tree_positions = vec![
        (Vec3::new(5.0, 0.0, -8.0), 2.0, 1.5),
        (Vec3::new(-6.0, 0.0, -10.0), 2.5, 1.8),
        (Vec3::new(8.0, 0.0, -15.0), 1.8, 1.3),
        (Vec3::new(-3.0, 0.0, -6.0), 2.2, 1.6),
        (Vec3::new(2.0, 0.0, -12.0), 2.0, 1.4),
    ];
    
    for (pos, trunk_height, foliage_radius) in tree_positions {
        // Wood trunk
        scene.wood.extend(create_trunk(pos, trunk_height, 0.3));
        
        // Foliage
        let foliage_pos = Vec3::new(pos.x, pos.y + trunk_height + foliage_radius * 0.5, pos.z);
        scene.foliage.extend(create_foliage(foliage_pos, foliage_radius));
    }
    
    // Buildings
    scene.stone.extend(create_cube(Vec3::new(10.0, 1.5, -6.0), 3.0, [0.6, 0.6, 0.6])); // Gray - STONE
    scene.concrete.extend(create_cube(Vec3::new(-10.0, 1.0, -10.0), 2.0, [0.7, 0.5, 0.3])); // Brown - CONCRETE
    
    // Colored test cubes (keep colored for now)
    scene.colored.extend(create_cube(Vec3::new(0.0, 0.5, -5.0), 1.0, [1.0, 0.0, 0.0])); // Red
    scene.colored.extend(create_cube(Vec3::new(3.0, 0.5, -5.0), 1.0, [0.0, 0.5, 1.0])); // Blue
    scene.colored.extend(create_cube(Vec3::new(-3.0, 0.5, -5.0), 1.0, [1.0, 1.0, 0.0])); // Yellow
    
    scene
}