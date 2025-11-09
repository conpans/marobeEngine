use crate::geometry::Vertex;
use glam::Vec3;

pub struct Model {
    pub vertices: Vec<Vertex>,
}

impl Model {
    // Try to load .obj file, or generate fallback humanoid if it fails
    pub fn load_or_generate_character(path: &str) -> Self {
        match Self::load_obj(path) {
            Ok(model) => {
                println!("   ✅ Loaded character model: {}", path);
                model
            }
            Err(_) => {
                println!("   ⚠️  {} not found, using fallback humanoid", path);
                Self::generate_fallback_humanoid()
            }
        }
    }

    fn load_obj(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let (models, _materials) = tobj::load_obj(
            path,
            &tobj::LoadOptions {
                single_index: true,
                triangulate: true,
                ..Default::default()
            },
        )?;

        let mut vertices = Vec::new();

        for model in models {
            let mesh = &model.mesh;
            
            // Process triangles to calculate tangent/bitangent
            for face_idx in (0..mesh.indices.len()).step_by(3) {
                let idx0 = mesh.indices[face_idx] as usize;
                let idx1 = mesh.indices[face_idx + 1] as usize;
                let idx2 = mesh.indices[face_idx + 2] as usize;

                // Get positions
                let pos0 = Vec3::new(
                    mesh.positions[idx0 * 3],
                    mesh.positions[idx0 * 3 + 1],
                    mesh.positions[idx0 * 3 + 2],
                );
                let pos1 = Vec3::new(
                    mesh.positions[idx1 * 3],
                    mesh.positions[idx1 * 3 + 1],
                    mesh.positions[idx1 * 3 + 2],
                );
                let pos2 = Vec3::new(
                    mesh.positions[idx2 * 3],
                    mesh.positions[idx2 * 3 + 1],
                    mesh.positions[idx2 * 3 + 2],
                );

                // Get UVs (or default if not present)
                let uv0 = if !mesh.texcoords.is_empty() {
                    [mesh.texcoords[idx0 * 2], mesh.texcoords[idx0 * 2 + 1]]
                } else {
                    [0.0, 0.0]
                };
                let uv1 = if !mesh.texcoords.is_empty() {
                    [mesh.texcoords[idx1 * 2], mesh.texcoords[idx1 * 2 + 1]]
                } else {
                    [1.0, 0.0]
                };
                let uv2 = if !mesh.texcoords.is_empty() {
                    [mesh.texcoords[idx2 * 2], mesh.texcoords[idx2 * 2 + 1]]
                } else {
                    [0.0, 1.0]
                };

                // Calculate tangent and bitangent for this triangle
                let (tangent, bitangent) = calculate_tangent_bitangent(pos0, pos1, pos2, uv0, uv1, uv2);

                // Create vertices with calculated TBN
                for i in 0..3 {
                    let idx = match i {
                        0 => idx0,
                        1 => idx1,
                        _ => idx2,
                    };

                    let position = [
                        mesh.positions[idx * 3],
                        mesh.positions[idx * 3 + 1],
                        mesh.positions[idx * 3 + 2],
                    ];

                    let normal = if !mesh.normals.is_empty() {
                        [
                            mesh.normals[idx * 3],
                            mesh.normals[idx * 3 + 1],
                            mesh.normals[idx * 3 + 2],
                        ]
                    } else {
                        [0.0, 1.0, 0.0]
                    };

                    let uv = match i {
                        0 => uv0,
                        1 => uv1,
                        _ => uv2,
                    };

                    vertices.push(Vertex {
                        position,
                        normal,
                        uv,
                        color: [0.8, 0.7, 0.6], // Skin color
                        tangent: [tangent.x, tangent.y, tangent.z],
                        bitangent: [bitangent.x, bitangent.y, bitangent.z],
                    });
                }
            }
        }

        Ok(Self { vertices })
    }

    // Generate a simple humanoid fallback character (stick figure style)
    fn generate_fallback_humanoid() -> Self {
        let mut vertices = Vec::new();
        let skin_color = [0.8, 0.7, 0.6];

        // Head (cube at top)
        vertices.extend(create_cube_with_tbn(Vec3::new(0.0, 1.5, 0.0), 0.3, skin_color));

        // Body (tall cube)
        vertices.extend(create_cube_with_tbn_sized(Vec3::new(0.0, 0.9, 0.0), Vec3::new(0.25, 0.5, 0.15), skin_color));

        // Arms (thin cubes)
        vertices.extend(create_cube_with_tbn_sized(Vec3::new(-0.35, 0.9, 0.0), Vec3::new(0.1, 0.4, 0.1), skin_color));
        vertices.extend(create_cube_with_tbn_sized(Vec3::new(0.35, 0.9, 0.0), Vec3::new(0.1, 0.4, 0.1), skin_color));

        // Legs (thin cubes)
        vertices.extend(create_cube_with_tbn_sized(Vec3::new(-0.1, 0.25, 0.0), Vec3::new(0.1, 0.25, 0.1), skin_color));
        vertices.extend(create_cube_with_tbn_sized(Vec3::new(0.1, 0.25, 0.0), Vec3::new(0.1, 0.25, 0.1), skin_color));

        Self { vertices }
    }
}

// Helper: Calculate tangent and bitangent for a triangle
fn calculate_tangent_bitangent(
    pos0: Vec3, pos1: Vec3, pos2: Vec3,
    uv0: [f32; 2], uv1: [f32; 2], uv2: [f32; 2],
) -> (Vec3, Vec3) {
    let edge1 = pos1 - pos0;
    let edge2 = pos2 - pos0;
    
    let delta_uv1 = [uv1[0] - uv0[0], uv1[1] - uv0[1]];
    let delta_uv2 = [uv2[0] - uv0[0], uv2[1] - uv0[1]];
    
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
    
    let tangent = tangent.normalize();
    let bitangent = bitangent.normalize();
    
    (tangent, bitangent)
}

// Helper: Create a cube with proper tangent/bitangent (uniform size)
fn create_cube_with_tbn(center: Vec3, size: f32, color: [f32; 3]) -> Vec<Vertex> {
    create_cube_with_tbn_sized(center, Vec3::splat(size), color)
}

// Helper: Create a cube with proper tangent/bitangent (custom dimensions)
fn create_cube_with_tbn_sized(center: Vec3, size: Vec3, color: [f32; 3]) -> Vec<Vertex> {
    let hw = size.x / 2.0;
    let hh = size.y / 2.0;
    let hd = size.z / 2.0;

    let mut vertices = Vec::new();

    // Helper to add a triangle with calculated TBN
    let mut add_triangle = |v0: Vertex, v1: Vertex, v2: Vertex| {
        let pos0 = Vec3::from(v0.position);
        let pos1 = Vec3::from(v1.position);
        let pos2 = Vec3::from(v2.position);
        
        let (tangent, bitangent) = calculate_tangent_bitangent(pos0, pos1, pos2, v0.uv, v1.uv, v2.uv);
        let t = [tangent.x, tangent.y, tangent.z];
        let b = [bitangent.x, bitangent.y, bitangent.z];
        
        vertices.push(Vertex { tangent: t, bitangent: b, ..v0 });
        vertices.push(Vertex { tangent: t, bitangent: b, ..v1 });
        vertices.push(Vertex { tangent: t, bitangent: b, ..v2 });
    };

    // Front face (+Z)
    add_triangle(
        Vertex { position: [center.x - hw, center.y - hh, center.z + hd], normal: [0.0, 0.0, 1.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + hw, center.y - hh, center.z + hd], normal: [0.0, 0.0, 1.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + hw, center.y + hh, center.z + hd], normal: [0.0, 0.0, 1.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    add_triangle(
        Vertex { position: [center.x + hw, center.y + hh, center.z + hd], normal: [0.0, 0.0, 1.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - hw, center.y + hh, center.z + hd], normal: [0.0, 0.0, 1.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - hw, center.y - hh, center.z + hd], normal: [0.0, 0.0, 1.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );

    // Back face (-Z)
    add_triangle(
        Vertex { position: [center.x - hw, center.y - hh, center.z - hd], normal: [0.0, 0.0, -1.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - hw, center.y + hh, center.z - hd], normal: [0.0, 0.0, -1.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + hw, center.y + hh, center.z - hd], normal: [0.0, 0.0, -1.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    add_triangle(
        Vertex { position: [center.x + hw, center.y + hh, center.z - hd], normal: [0.0, 0.0, -1.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + hw, center.y - hh, center.z - hd], normal: [0.0, 0.0, -1.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - hw, center.y - hh, center.z - hd], normal: [0.0, 0.0, -1.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );

    // Top face (+Y)
    add_triangle(
        Vertex { position: [center.x - hw, center.y + hh, center.z - hd], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - hw, center.y + hh, center.z + hd], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + hw, center.y + hh, center.z + hd], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    add_triangle(
        Vertex { position: [center.x + hw, center.y + hh, center.z + hd], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + hw, center.y + hh, center.z - hd], normal: [0.0, 1.0, 0.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - hw, center.y + hh, center.z - hd], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );

    // Bottom face (-Y)
    add_triangle(
        Vertex { position: [center.x - hw, center.y - hh, center.z - hd], normal: [0.0, -1.0, 0.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + hw, center.y - hh, center.z - hd], normal: [0.0, -1.0, 0.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + hw, center.y - hh, center.z + hd], normal: [0.0, -1.0, 0.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    add_triangle(
        Vertex { position: [center.x + hw, center.y - hh, center.z + hd], normal: [0.0, -1.0, 0.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - hw, center.y - hh, center.z + hd], normal: [0.0, -1.0, 0.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - hw, center.y - hh, center.z - hd], normal: [0.0, -1.0, 0.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );

    // Right face (+X)
    add_triangle(
        Vertex { position: [center.x + hw, center.y - hh, center.z - hd], normal: [1.0, 0.0, 0.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + hw, center.y + hh, center.z - hd], normal: [1.0, 0.0, 0.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + hw, center.y + hh, center.z + hd], normal: [1.0, 0.0, 0.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    add_triangle(
        Vertex { position: [center.x + hw, center.y + hh, center.z + hd], normal: [1.0, 0.0, 0.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + hw, center.y - hh, center.z + hd], normal: [1.0, 0.0, 0.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x + hw, center.y - hh, center.z - hd], normal: [1.0, 0.0, 0.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );

    // Left face (-X)
    add_triangle(
        Vertex { position: [center.x - hw, center.y - hh, center.z - hd], normal: [-1.0, 0.0, 0.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - hw, center.y - hh, center.z + hd], normal: [-1.0, 0.0, 0.0], uv: [1.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - hw, center.y + hh, center.z + hd], normal: [-1.0, 0.0, 0.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );
    add_triangle(
        Vertex { position: [center.x - hw, center.y + hh, center.z + hd], normal: [-1.0, 0.0, 0.0], uv: [1.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - hw, center.y + hh, center.z - hd], normal: [-1.0, 0.0, 0.0], uv: [0.0, 0.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
        Vertex { position: [center.x - hw, center.y - hh, center.z - hd], normal: [-1.0, 0.0, 0.0], uv: [0.0, 1.0], color, tangent: [0.0; 3], bitangent: [0.0; 3] },
    );

    vertices
}