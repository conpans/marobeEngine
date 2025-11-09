// Procedural texture generation
// For now, creates simple test patterns - will load real images later

pub fn create_checkerboard_texture(size: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    
    for y in 0..size {
        for x in 0..size {
            let checker_size = size / 8;
            let is_white = (x / checker_size + y / checker_size) % 2 == 0;
            
            if is_white {
                data.extend_from_slice(&[200, 200, 200, 255]); // Light gray
            } else {
                data.extend_from_slice(&[100, 100, 100, 255]); // Dark gray
            }
        }
    }
    
    data
}

pub fn create_grass_texture(size: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    
    // Simple pseudo-random grass pattern
    for y in 0..size {
        for x in 0..size {
            let noise = ((x * 17 + y * 31) % 256) as u8;
            let base_green = 80 + (noise / 3);
            let variation = noise / 10;
            
            data.push(20 + variation);      // R: Some brown/dirt
            data.push(base_green);          // G: Green
            data.push(20 + variation / 2);  // B: Less blue
            data.push(255);                 // A: Fully opaque
        }
    }
    
    data
}

pub fn create_wood_texture(size: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    
    // Wood grain pattern
    for y in 0..size {
        for x in 0..size {
            let grain = (((x as f32 / size as f32) * 20.0).sin() * 30.0) as i32;
            let noise = ((x * 13 + y * 23) % 50) as i32;
            
            let brown = (100 + grain + noise).clamp(0, 255) as u8;
            
            data.push(brown);                          // R
            data.push((brown as i32 - 30).max(0) as u8); // G: Slightly darker
            data.push((brown as i32 - 60).max(0) as u8); // B: Even darker
            data.push(255);                            // A
        }
    }
    
    data
}

pub fn create_stone_texture(size: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    
    // Rocky stone pattern
    for y in 0..size {
        for x in 0..size {
            let noise = ((x * 19 + y * 37 + (x * y) / 3) % 256) as u8;
            let base = 120 + (noise / 4);
            
            data.push(base);
            data.push(base);
            data.push(base + 10); // Slightly bluish tint
            data.push(255);
        }
    }
    
    data
}

pub fn create_test_texture(size: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    
    // Gradient test pattern
    for y in 0..size {
        for x in 0..size {
            let r = ((x as f32 / size as f32) * 255.0) as u8;
            let g = ((y as f32 / size as f32) * 255.0) as u8;
            let b = 128;
            
            data.push(r);
            data.push(g);
            data.push(b);
            data.push(255);
        }
    }
    
    data
}