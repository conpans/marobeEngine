use image::{DynamicImage, GenericImageView};

// Material types for different surfaces
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MaterialType {
    Grass,
    Wood,
    Stone,
    Metal,
    Concrete,
    Skin,
}

// Texture data ready for GPU upload
pub struct TextureData {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

pub struct TextureManager {
    pub grass: TextureData,
    pub wood: TextureData,
    pub stone: TextureData,
    pub metal: TextureData,
    pub concrete: TextureData,
    pub skin: TextureData,
}

impl TextureManager {
    pub fn new() -> Self {
        println!("🎨 Loading textures...");
        
        Self {
            grass: Self::load_or_generate("textures/grass.png", MaterialType::Grass),
            wood: Self::load_or_generate("textures/wood.png", MaterialType::Wood),
            stone: Self::load_or_generate("textures/stone.png", MaterialType::Stone),
            metal: Self::load_or_generate("textures/metal.png", MaterialType::Metal),
            concrete: Self::load_or_generate("textures/concrete.png", MaterialType::Concrete),
            skin: Self::load_or_generate("textures/skin.png", MaterialType::Skin),
        }
    }
    
    // Try to load from file, fallback to procedural generation
    fn load_or_generate(path: &str, material_type: MaterialType) -> TextureData {
        // Try to load from file first
        if let Ok(img) = image::open(path) {
            println!("   ✅ Loaded {}", path);
            Self::image_to_texture_data(img)
        } else {
            // Fallback to procedural generation
            println!("   ⚠️  {} not found, using procedural texture", path);
            Self::generate_texture(material_type, 512)
        }
    }
    
    fn image_to_texture_data(img: DynamicImage) -> TextureData {
        let rgba = img.to_rgba8();
        let (width, height) = img.dimensions();
        
        TextureData {
            rgba: rgba.into_raw(),
            width,
            height,
        }
    }
    
    // Generate procedural textures (FIXED - no overflow!)
    fn generate_texture(material_type: MaterialType, size: u32) -> TextureData {
        let mut rgba = Vec::with_capacity((size * size * 4) as usize);
        
        match material_type {
            MaterialType::Grass => {
                // Better grass with more variation
                for y in 0..size {
                    for x in 0..size {
                        let noise = ((x.wrapping_mul(17).wrapping_add(y.wrapping_mul(31))) % 256) as i32;
                        let grass_var = ((x.wrapping_mul(7).wrapping_add(y.wrapping_mul(13))) % 128) as i32;
                        
                        let r = (30 + noise / 8).clamp(0, 255) as u8;
                        let g = (100 + grass_var / 2).clamp(0, 255) as u8;
                        let b = (20 + noise / 12).clamp(0, 255) as u8;
                        
                        rgba.push(r);
                        rgba.push(g);
                        rgba.push(b);
                        rgba.push(255);
                    }
                }
            }
            MaterialType::Wood => {
                // Wood grain pattern
                for y in 0..size {
                    for x in 0..size {
                        let grain = (((x as f32 / size as f32) * 15.0).sin() * 25.0) as i32;
                        let noise = ((x.wrapping_mul(13).wrapping_add(y.wrapping_mul(23))) % 40) as i32;
                        
                        let brown = (110 + grain + noise).clamp(0, 255) as u8;
                        
                        rgba.push(brown);
                        rgba.push(brown.saturating_sub(35));
                        rgba.push(brown.saturating_sub(65));
                        rgba.push(255);
                    }
                }
            }
            MaterialType::Stone => {
                // Rocky stone texture
                for y in 0..size {
                    for x in 0..size {
                        let noise = ((x.wrapping_mul(19).wrapping_add(y.wrapping_mul(37))) % 256) as i32;
                        let cracks = if (x.wrapping_mul(41).wrapping_add(y.wrapping_mul(73))) % 113 < 5 { 40 } else { 0 };
                        let base = (130 + noise / 4) as u8;
                        
                        rgba.push(base.saturating_sub(cracks as u8));
                        rgba.push(base.saturating_sub(cracks as u8));
                        rgba.push(base.saturating_sub(cracks as u8).saturating_add(10));
                        rgba.push(255);
                    }
                }
            }
            MaterialType::Metal => {
                // Metallic surface
                for y in 0..size {
                    for x in 0..size {
                        let noise = ((x.wrapping_mul(23).wrapping_add(y.wrapping_mul(29))) % 80) as u8;
                        let scratches = if (x.wrapping_mul(31).wrapping_add(y.wrapping_mul(47))) % 97 < 3 { 30 } else { 0 };
                        let base = 150u8.saturating_add(noise);
                        
                        rgba.push(base.saturating_sub(scratches));
                        rgba.push(base.saturating_sub(scratches));
                        rgba.push(base.saturating_sub(scratches).saturating_add(10));
                        rgba.push(255);
                    }
                }
            }
            MaterialType::Concrete => {
                // Concrete texture
                for y in 0..size {
                    for x in 0..size {
                        let noise = ((x.wrapping_mul(11).wrapping_add(y.wrapping_mul(13))) % 256) as u8;
                        let base = 140u8.saturating_add(noise / 6);
                        
                        rgba.push(base);
                        rgba.push(base);
                        rgba.push(base);
                        rgba.push(255);
                    }
                }
            }
            MaterialType::Skin => {
                // Skin tone
                for y in 0..size {
                    for x in 0..size {
                        let noise = ((x.wrapping_mul(7).wrapping_add(y.wrapping_mul(11))) % 40) as u8;
                        
                        rgba.push(230u8.saturating_add(noise / 4));
                        rgba.push(195u8.saturating_add(noise / 3));
                        rgba.push(170u8.saturating_add(noise / 5));
                        rgba.push(255);
                    }
                }
            }
        }
        
        TextureData {
            rgba,
            width: size,
            height: size,
        }
    }
    
    pub fn get(&self, material: MaterialType) -> &TextureData {
        match material {
            MaterialType::Grass => &self.grass,
            MaterialType::Wood => &self.wood,
            MaterialType::Stone => &self.stone,
            MaterialType::Metal => &self.metal,
            MaterialType::Concrete => &self.concrete,
            MaterialType::Skin => &self.skin,
        }
    }
}