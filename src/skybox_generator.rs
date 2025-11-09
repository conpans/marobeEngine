// Skybox Image Loader
// Loads cubemap faces from PNG files

#[derive(Debug, Clone, Copy)]
pub enum CubeFace {
    PositiveX,  // Right
    NegativeX,  // Left
    PositiveY,  // Top
    NegativeY,  // Bottom
    PositiveZ,  // Front
    NegativeZ,  // Back
}

impl CubeFace {
    pub fn filename_suffix(&self) -> &str {
        match self {
            CubeFace::PositiveX => "px",
            CubeFace::NegativeX => "nx",
            CubeFace::PositiveY => "py",
            CubeFace::NegativeY => "ny",
            CubeFace::PositiveZ => "pz",
            CubeFace::NegativeZ => "nz",
        }
    }
    
    pub fn all_faces() -> [CubeFace; 6] {
        [
            CubeFace::PositiveX,
            CubeFace::NegativeX,
            CubeFace::PositiveY,
            CubeFace::NegativeY,
            CubeFace::PositiveZ,
            CubeFace::NegativeZ,
        ]
    }
}

/// Load a single cubemap face from a file
pub fn load_cubemap_face(base_path: &str, base_name: &str, face: CubeFace) -> Result<image::RgbaImage, String> {
    let filename = format!("{}\\{}_{}.png", base_path, base_name, face.filename_suffix());
    
    println!("Loading cubemap face: {}", filename);
    
    let img = image::open(&filename)
        .map_err(|e| format!("Failed to load {}: {}", filename, e))?
        .to_rgba8();
    
    Ok(img)
}

/// Load all 6 cubemap faces
pub fn load_full_cubemap(base_path: &str, base_name: &str) -> Result<[image::RgbaImage; 6], String> {
    let faces = CubeFace::all_faces();
    let mut images = Vec::new();
    
    for face in &faces {
        let img = load_cubemap_face(base_path, base_name, *face)?;
        images.push(img);
    }
    
    // Convert Vec to array
    Ok([
        images.remove(0),
        images.remove(0),
        images.remove(0),
        images.remove(0),
        images.remove(0),
        images.remove(0),
    ])
}

/// Generate procedural sky as fallback
pub fn generate_procedural_sky_face(face: CubeFace, resolution: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((resolution * resolution * 4) as usize);
    
    for y in 0..resolution {
        for x in 0..resolution {
            // Normalize coordinates to [-1, 1]
            let u = (x as f32 / resolution as f32) * 2.0 - 1.0;
            let v = (y as f32 / resolution as f32) * 2.0 - 1.0;
            
            // Get direction vector for this pixel on this cube face
            let dir = get_cube_direction(face, u, v);
            
            // Generate sky color based on direction
            let color = sky_color_from_direction(dir);
            
            data.push((color.0 * 255.0) as u8);  // R
            data.push((color.1 * 255.0) as u8);  // G
            data.push((color.2 * 255.0) as u8);  // B
            data.push(255);                        // A
        }
    }
    
    data
}

fn get_cube_direction(face: CubeFace, u: f32, v: f32) -> (f32, f32, f32) {
    match face {
        CubeFace::PositiveX => (1.0, -v, -u),
        CubeFace::NegativeX => (-1.0, -v, u),
        CubeFace::PositiveY => (u, 1.0, v),
        CubeFace::NegativeY => (u, -1.0, -v),
        CubeFace::PositiveZ => (u, -v, 1.0),
        CubeFace::NegativeZ => (-u, -v, -1.0),
    }
}

fn sky_color_from_direction(dir: (f32, f32, f32)) -> (f32, f32, f32) {
    let length = (dir.0 * dir.0 + dir.1 * dir.1 + dir.2 * dir.2).sqrt();
    let ny = dir.1 / length;
    
    let t = (ny + 1.0) * 0.5;
    
    let horizon_color = (0.95, 0.95, 0.90);
    let sky_color = (0.5, 0.7, 1.0);
    let ground_color = (0.3, 0.4, 0.5);
    
    if t > 0.5 {
        let blend = (t - 0.5) * 2.0;
        let r = horizon_color.0 + (sky_color.0 - horizon_color.0) * blend;
        let g = horizon_color.1 + (sky_color.1 - horizon_color.1) * blend;
        let b = horizon_color.2 + (sky_color.2 - horizon_color.2) * blend;
        (r, g, b)
    } else {
        let blend = t * 2.0;
        let r = ground_color.0 + (horizon_color.0 - ground_color.0) * blend;
        let g = ground_color.1 + (horizon_color.1 - ground_color.1) * blend;
        let b = ground_color.2 + (horizon_color.2 - ground_color.2) * blend;
        (r, g, b)
    }
}

pub fn generate_full_cubemap(resolution: u32) -> [Vec<u8>; 6] {
    [
        generate_procedural_sky_face(CubeFace::PositiveX, resolution),
        generate_procedural_sky_face(CubeFace::NegativeX, resolution),
        generate_procedural_sky_face(CubeFace::PositiveY, resolution),
        generate_procedural_sky_face(CubeFace::NegativeY, resolution),
        generate_procedural_sky_face(CubeFace::PositiveZ, resolution),
        generate_procedural_sky_face(CubeFace::NegativeZ, resolution),
    ]
}