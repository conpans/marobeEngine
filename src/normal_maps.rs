// Generate normal maps for different materials
// Normal maps store perturbed surface normals to simulate micro-geometry detail

use image::{RgbImage, Rgb};
use std::path::Path;

pub struct NormalMapData {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl NormalMapData {
    // Load from file or generate procedurally
    pub fn load_or_generate(path: &str, generator: impl Fn(u32, u32) -> Self) -> Self {
        if Path::new(path).exists() {
            println!("   ✅ Loading normal map: {}", path);
            Self::load_from_file(path)
        } else {
            println!("   ⚠️  {} not found, using procedural normal map", path);
            let size = 512;
            generator(size, size)
        }
    }

    fn load_from_file(path: &str) -> Self {
        let img = image::open(path).expect("Failed to load normal map").to_rgb8();
        let (width, height) = img.dimensions();
        Self {
            width,
            height,
            data: img.into_raw(),
        }
    }

    // Helper: Create flat normal map (pointing straight up in tangent space)
    pub fn flat(width: u32, height: u32) -> Self {
        let mut data = vec![0u8; (width * height * 3) as usize];
        for y in 0..height {
            for x in 0..width {
                let idx = ((y * width + x) * 3) as usize;
                // Normal pointing up in tangent space: (0, 0, 1)
                // In 0-255 range: (128, 128, 255)
                data[idx] = 128;     // X = 0 (no tilt left/right)
                data[idx + 1] = 128; // Y = 0 (no tilt forward/back)
                data[idx + 2] = 255; // Z = 1 (pointing up)
            }
        }
        Self { width, height, data }
    }

    // Generate grass normal map (subtle bumps and blades)
    pub fn grass(width: u32, height: u32) -> Self {
        let mut data = vec![0u8; (width * height * 3) as usize];
        
        for y in 0..height {
            for x in 0..width {
                let idx = ((y * width + x) * 3) as usize;
                
                // Create grass blade patterns
                let fx = x as f32;
                let fy = y as f32;
                
                // Vertical grass blade ridges
                let blade_pattern = ((fx * 0.3).sin() * (fy * 0.5).cos() * 0.3).clamp(-1.0, 1.0);
                
                // Small random bumps
                let noise = ((fx * 0.8 + fy * 0.6).sin() * (fx * 0.5).cos() * 0.2).clamp(-1.0, 1.0);
                
                let nx = blade_pattern + noise * 0.3;
                let ny = noise * 0.5;
                let nz = 1.0;
                
                // Normalize
                let len = (nx * nx + ny * ny + nz * nz).sqrt();
                let nx = nx / len;
                let ny = ny / len;
                let nz = nz / len;
                
                // Convert to 0-255 range
                data[idx] = ((nx * 0.5 + 0.5) * 255.0) as u8;
                data[idx + 1] = ((ny * 0.5 + 0.5) * 255.0) as u8;
                data[idx + 2] = ((nz * 0.5 + 0.5) * 255.0) as u8;
            }
        }
        
        Self { width, height, data }
    }

    // Generate wood normal map (wood grain with depth)
    pub fn wood(width: u32, height: u32) -> Self {
        let mut data = vec![0u8; (width * height * 3) as usize];
        
        for y in 0..height {
            for x in 0..width {
                let idx = ((y * width + x) * 3) as usize;
                
                let fx = x as f32;
                let fy = y as f32;
                
                // Vertical wood grain pattern
                let grain = ((fx * 0.15).sin() * 5.0 + (fx * 0.4 + fy * 0.1).sin()).sin() * 0.4;
                
                // Small wood texture detail
                let detail = ((fx * 1.2 + fy * 0.8).cos() * (fy * 0.9).sin() * 0.15).clamp(-1.0, 1.0);
                
                let nx = grain;
                let ny = detail;
                let nz = 1.0;
                
                // Normalize
                let len = (nx * nx + ny * ny + nz * nz).sqrt();
                let nx = nx / len;
                let ny = ny / len;
                let nz = nz / len;
                
                // Convert to 0-255 range
                data[idx] = ((nx * 0.5 + 0.5) * 255.0) as u8;
                data[idx + 1] = ((ny * 0.5 + 0.5) * 255.0) as u8;
                data[idx + 2] = ((nz * 0.5 + 0.5) * 255.0) as u8;
            }
        }
        
        Self { width, height, data }
    }

    // Generate foliage normal map (leaf texture)
    pub fn foliage(width: u32, height: u32) -> Self {
        let mut data = vec![0u8; (width * height * 3) as usize];
        
        for y in 0..height {
            for x in 0..width {
                let idx = ((y * width + x) * 3) as usize;
                
                let fx = x as f32;
                let fy = y as f32;
                
                // Leaf vein pattern
                let vein = ((fx * 0.3 + fy * 0.2).sin() * (fy * 0.4).cos() * 0.35).clamp(-1.0, 1.0);
                
                // Surface bumps
                let bumps = ((fx * 0.9).cos() * (fy * 0.8).sin() * 0.2).clamp(-1.0, 1.0);
                
                let nx = vein;
                let ny = bumps;
                let nz = 1.0;
                
                // Normalize
                let len = (nx * nx + ny * ny + nz * nz).sqrt();
                let nx = nx / len;
                let ny = ny / len;
                let nz = nz / len;
                
                // Convert to 0-255 range
                data[idx] = ((nx * 0.5 + 0.5) * 255.0) as u8;
                data[idx + 1] = ((ny * 0.5 + 0.5) * 255.0) as u8;
                data[idx + 2] = ((nz * 0.5 + 0.5) * 255.0) as u8;
            }
        }
        
        Self { width, height, data }
    }

    // Generate stone normal map (rocky surface with cracks)
    pub fn stone(width: u32, height: u32) -> Self {
        let mut data = vec![0u8; (width * height * 3) as usize];
        
        for y in 0..height {
            for x in 0..width {
                let idx = ((y * width + x) * 3) as usize;
                
                let fx = x as f32;
                let fy = y as f32;
                
                // Rocky bumps at multiple scales
                let large_bumps = ((fx * 0.05).sin() * (fy * 0.05).cos() * 0.5).clamp(-1.0, 1.0);
                let medium_bumps = ((fx * 0.2 + fy * 0.15).sin() * 0.3).clamp(-1.0, 1.0);
                let small_detail = ((fx * 0.8).cos() * (fy * 0.7).sin() * 0.15).clamp(-1.0, 1.0);
                
                // Cracks
                let crack_x = ((fx * 0.1).sin() * 10.0).abs();
                let crack_y = ((fy * 0.12).sin() * 10.0).abs();
                let crack = if crack_x < 0.3 || crack_y < 0.3 { -0.3 } else { 0.0 };
                
                let nx = large_bumps * 0.5 + medium_bumps * 0.3;
                let ny = medium_bumps * 0.4 + small_detail + crack;
                let nz = 1.0;
                
                // Normalize
                let len = (nx * nx + ny * ny + nz * nz).sqrt();
                let nx = nx / len;
                let ny = ny / len;
                let nz = nz / len;
                
                // Convert to 0-255 range
                data[idx] = ((nx * 0.5 + 0.5) * 255.0) as u8;
                data[idx + 1] = ((ny * 0.5 + 0.5) * 255.0) as u8;
                data[idx + 2] = ((nz * 0.5 + 0.5) * 255.0) as u8;
            }
        }
        
        Self { width, height, data }
    }

    // Generate concrete normal map (rough with pores)
    pub fn concrete(width: u32, height: u32) -> Self {
        let mut data = vec![0u8; (width * height * 3) as usize];
        
        for y in 0..height {
            for x in 0..width {
                let idx = ((y * width + x) * 3) as usize;
                
                let fx = x as f32;
                let fy = y as f32;
                
                // Rough concrete surface
                let roughness = ((fx * 0.4 + fy * 0.3).sin() * (fx * 0.5).cos() * 0.25).clamp(-1.0, 1.0);
                
                // Pores and aggregate
                let pores = ((fx * 1.5).cos() * (fy * 1.3).sin() * 0.2).clamp(-1.0, 1.0);
                
                // Fine grain texture
                let grain = ((fx * 2.0 + fy * 1.8).sin() * 0.1).clamp(-1.0, 1.0);
                
                let nx = roughness + pores * 0.5;
                let ny = pores * 0.7 + grain;
                let nz = 1.0;
                
                // Normalize
                let len = (nx * nx + ny * ny + nz * nz).sqrt();
                let nx = nx / len;
                let ny = ny / len;
                let nz = nz / len;
                
                // Convert to 0-255 range
                data[idx] = ((nx * 0.5 + 0.5) * 255.0) as u8;
                data[idx + 1] = ((ny * 0.5 + 0.5) * 255.0) as u8;
                data[idx + 2] = ((nz * 0.5 + 0.5) * 255.0) as u8;
            }
        }
        
        Self { width, height, data }
    }

    // Generate skin normal map (subtle skin pores and wrinkles)
    pub fn skin(width: u32, height: u32) -> Self {
        let mut data = vec![0u8; (width * height * 3) as usize];
        
        for y in 0..height {
            for x in 0..width {
                let idx = ((y * width + x) * 3) as usize;
                
                let fx = x as f32;
                let fy = y as f32;
                
                // Very subtle skin pores
                let pores = ((fx * 2.0).sin() * (fy * 2.1).cos() * 0.08).clamp(-1.0, 1.0);
                
                // Slight texture variation
                let texture = ((fx * 1.2 + fy * 1.0).cos() * 0.05).clamp(-1.0, 1.0);
                
                let nx = pores;
                let ny = texture;
                let nz = 1.0;
                
                // Normalize
                let len = (nx * nx + ny * ny + nz * nz).sqrt();
                let nx = nx / len;
                let ny = ny / len;
                let nz = nz / len;
                
                // Convert to 0-255 range (very close to flat)
                data[idx] = ((nx * 0.5 + 0.5) * 255.0) as u8;
                data[idx + 1] = ((ny * 0.5 + 0.5) * 255.0) as u8;
                data[idx + 2] = ((nz * 0.5 + 0.5) * 255.0) as u8;
            }
        }
        
        Self { width, height, data }
    }
}