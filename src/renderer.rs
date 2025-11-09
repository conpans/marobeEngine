use winit::{
    application::ApplicationHandler,
    event::*,
    event_loop::{ActiveEventLoop, ControlFlow},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};
use std::time::Instant;
use glam::Vec3;

use crate::camera::{Camera, CameraMode, CameraUniform};
use crate::geometry::{Vertex, SceneGeometry};
use crate::lighting::{LightUniform, ShadowUniform};

// Material properties for specular lighting
#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct MaterialProperties {
    specular_strength: f32,
    shininess: f32,
    _padding: [f32; 2],
}

impl MaterialProperties {
    fn new(specular_strength: f32, shininess: f32) -> Self {
        Self {
            specular_strength,
            shininess,
            _padding: [0.0; 2],
        }
    }
}

// Generate skybox cube vertices  
fn create_skybox_vertices() -> Vec<f32> {
    // Skybox is a cube from -1 to 1 in all directions
    vec![
        // Front face
        -1.0,  1.0, -1.0,
        -1.0, -1.0, -1.0,
         1.0, -1.0, -1.0,
         1.0, -1.0, -1.0,
         1.0,  1.0, -1.0,
        -1.0,  1.0, -1.0,
        // Left face
        -1.0, -1.0,  1.0,
        -1.0, -1.0, -1.0,
        -1.0,  1.0, -1.0,
        -1.0,  1.0, -1.0,
        -1.0,  1.0,  1.0,
        -1.0, -1.0,  1.0,
        // Right face
         1.0, -1.0, -1.0,
         1.0, -1.0,  1.0,
         1.0,  1.0,  1.0,
         1.0,  1.0,  1.0,
         1.0,  1.0, -1.0,
         1.0, -1.0, -1.0,
        // Back face
        -1.0, -1.0,  1.0,
        -1.0,  1.0,  1.0,
         1.0,  1.0,  1.0,
         1.0,  1.0,  1.0,
         1.0, -1.0,  1.0,
        -1.0, -1.0,  1.0,
        // Top face
        -1.0,  1.0, -1.0,
         1.0,  1.0, -1.0,
         1.0,  1.0,  1.0,
         1.0,  1.0,  1.0,
        -1.0,  1.0,  1.0,
        -1.0,  1.0, -1.0,
        // Bottom face
        -1.0, -1.0, -1.0,
        -1.0, -1.0,  1.0,
         1.0, -1.0, -1.0,
         1.0, -1.0, -1.0,
        -1.0, -1.0,  1.0,
         1.0, -1.0,  1.0
    ]
}

// Create cubemap texture from image files - FINAL WGPU 27 VERSION
fn create_cubemap_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> wgpu::Texture {
    use crate::skybox_generator;
    
    println!("Loading skybox cubemap from assets/skybox/...");
    
    // Try to load from files, fall back to procedural if files don't exist
    let face_images = match skybox_generator::load_full_cubemap("..\\..\\assets\\skybox", "horn_koppe") {
        Ok(images) => {
            println!("✓ Loaded cubemap from image files!");
            images
        }
        Err(e) => {
            println!("⚠ Failed to load cubemap images: {}", e);
            println!("⚠ Generating procedural sky as fallback...");
            let procedural_data = skybox_generator::generate_full_cubemap(512);
            return create_cubemap_from_raw_data(device, queue, &procedural_data, 512);
        }
    };
    
    // Get dimensions from first image
    let (width, height) = face_images[0].dimensions();
    println!("Cubemap resolution: {}x{}", width, height);
    
    // Create the cubemap texture
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Skybox Cubemap"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 6,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    
    // Upload each face
    for (i, face_img) in face_images.iter().enumerate() {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: i as u32,
                },
                aspect: wgpu::TextureAspect::All,
            },
            face_img,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * width),      // Wrapped in Some()
                rows_per_image: Some(height),        // Wrapped in Some()
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }
    
    println!("✓ Cubemap texture created successfully!");
    texture
}

// Helper for fallback procedural sky
fn create_cubemap_from_raw_data(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    face_data: &[Vec<u8>; 6],
    size: u32,
) -> wgpu::Texture {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Procedural Skybox"),
        size: wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 6,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    
    // Upload each face
    for (i, face) in face_data.iter().enumerate() {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: i as u32,
                },
                aspect: wgpu::TextureAspect::All,
            },
            face,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * size),       // Wrapped in Some()
                rows_per_image: Some(size),          // Wrapped in Some()
            },
            wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
        );
    }
    
    texture
}

pub struct State<'a> {
    surface: wgpu::Surface<'a>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: winit::dpi::PhysicalSize<u32>,
    window: &'a Window,
    
    // Pipelines
    render_pipeline: wgpu::RenderPipeline,
    shadow_pipeline: wgpu::RenderPipeline,
    
    // Material-specific vertex buffers
    grass_buffer: wgpu::Buffer,
    grass_count: u32,
    wood_buffer: wgpu::Buffer,
    wood_count: u32,
    foliage_buffer: wgpu::Buffer,
    foliage_count: u32,
    stone_buffer: wgpu::Buffer,
    stone_count: u32,
    concrete_buffer: wgpu::Buffer,
    concrete_count: u32,
    colored_buffer: wgpu::Buffer,
    colored_count: u32,
    
    // Player geometry (dynamic)
    player_vertex_buffer: wgpu::Buffer,
    player_num_vertices: u32,
    
    // Camera
    camera: Camera,
    camera_uniform: CameraUniform,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
    
    // Lighting - SPLIT BUFFERS
    light_uniform: LightUniform,
    light_buffer: wgpu::Buffer,
    shadow_uniform: ShadowUniform,
    shadow_buffer: wgpu::Buffer,
    light_bind_group: wgpu::BindGroup,
    shadow_bind_group: wgpu::BindGroup,
    
    // Depth textures
    depth_texture: wgpu::Texture,
    depth_view: wgpu::TextureView,
    
    // Shadow map
    shadow_texture: wgpu::Texture,
    shadow_view: wgpu::TextureView,
    shadow_sampler: wgpu::Sampler,
    
    // Material textures and bind groups
    base_sampler: wgpu::Sampler,
    grass_texture_bind_group: wgpu::BindGroup,
    wood_texture_bind_group: wgpu::BindGroup,
    foliage_texture_bind_group: wgpu::BindGroup,
    stone_texture_bind_group: wgpu::BindGroup,
    concrete_texture_bind_group: wgpu::BindGroup,
    skin_texture_bind_group: wgpu::BindGroup,
    
    // Material properties for specular lighting
    grass_material_bind_group: wgpu::BindGroup,
    wood_material_bind_group: wgpu::BindGroup,
    foliage_material_bind_group: wgpu::BindGroup,
    stone_material_bind_group: wgpu::BindGroup,
    concrete_material_bind_group: wgpu::BindGroup,
    skin_material_bind_group: wgpu::BindGroup,
    
    // Skybox & Environment Mapping
    skybox_pipeline: wgpu::RenderPipeline,
    skybox_vertex_buffer: wgpu::Buffer,
    skybox_bind_group: wgpu::BindGroup,
    
    // Input state
    keys_pressed: std::collections::HashSet<KeyCode>,
    mouse_pressed: bool,
    last_mouse_pos: Option<(f64, f64)>,
    last_frame: Instant,
}

impl<'a> State<'a> {
    pub async fn new(window: &'a Window) -> Self {
        let size = window.inner_size();

        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });

        let surface = instance.create_surface(window).unwrap();

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .unwrap();

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: None,
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                    memory_hints: wgpu::MemoryHints::default(),
                    experimental_features: Default::default(),
                    trace: Default::default(),
                },
            )
            .await
            .unwrap();

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        surface.configure(&device, &config);

        // Create main depth texture
        let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Texture"),
            size: wgpu::Extent3d {
                width: size.width,
                height: size.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let depth_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());

        // Create shadow map texture
        let shadow_size = 2048u32;
        let shadow_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Shadow Map"),
            size: wgpu::Extent3d {
                width: shadow_size,
                height: shadow_size,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let shadow_view = shadow_texture.create_view(&wgpu::TextureViewDescriptor::default());

        // Create shadow sampler
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Shadow Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });

        // ========================================
        // CREATE ALL MATERIAL TEXTURES
        // ========================================
        println!("🎨 Creating material textures...");
        let texture_manager = crate::texture_manager::TextureManager::new();
        
        use wgpu::util::DeviceExt;
        
        // Helper function to create GPU texture
        fn create_gpu_texture(
            device: &wgpu::Device,
            queue: &wgpu::Queue,
            data: &crate::texture_manager::TextureData,
            label: &str,
        ) -> wgpu::Texture {
            use wgpu::util::DeviceExt;
            device.create_texture_with_data(
                queue,
                &wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: data.width,
                        height: data.height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8UnormSrgb,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                wgpu::util::TextureDataOrder::default(),
                &data.rgba,
            )
        }
        
        let grass_texture = create_gpu_texture(&device, &queue, &texture_manager.grass, "Grass Texture");
        let wood_texture = create_gpu_texture(&device, &queue, &texture_manager.wood, "Wood Texture");
        let foliage_texture = create_gpu_texture(&device, &queue, &texture_manager.grass, "Foliage Texture");
        let stone_texture = create_gpu_texture(&device, &queue, &texture_manager.stone, "Stone Texture");
        let concrete_texture = create_gpu_texture(&device, &queue, &texture_manager.concrete, "Concrete Texture");
        let skin_texture = create_gpu_texture(&device, &queue, &texture_manager.skin, "Skin Texture");
        
        println!("✅ All material textures created!");

        // ========================================
        // CREATE NORMAL MAPS FOR EACH MATERIAL
        // ========================================
        println!("🗺️  Creating normal maps...");
        
        // Helper to create GPU normal map texture
        fn create_gpu_normal_map(
            device: &wgpu::Device,
            queue: &wgpu::Queue,
            data: &crate::normal_maps::NormalMapData,
            label: &str,
        ) -> wgpu::Texture {
            use wgpu::util::DeviceExt;
            
            // Convert RGB to RGBA by adding alpha channel
            let mut rgba_data = Vec::with_capacity((data.width * data.height * 4) as usize);
            for i in (0..data.data.len()).step_by(3) {
                rgba_data.push(data.data[i]);     // R
                rgba_data.push(data.data[i + 1]); // G
                rgba_data.push(data.data[i + 2]); // B
                rgba_data.push(255);               // A (fully opaque)
            }
            
            device.create_texture_with_data(
                queue,
                &wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: data.width,
                        height: data.height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                wgpu::util::TextureDataOrder::default(),
                &rgba_data,
            )
        }
        
        // Load or generate normal maps
        let grass_normal_data = crate::normal_maps::NormalMapData::load_or_generate(
            "textures/grass_normal.png",
            crate::normal_maps::NormalMapData::grass
        );
        let wood_normal_data = crate::normal_maps::NormalMapData::load_or_generate(
            "textures/wood_normal.png",
            crate::normal_maps::NormalMapData::wood
        );
        let foliage_normal_data = crate::normal_maps::NormalMapData::load_or_generate(
            "textures/foliage_normal.png",
            crate::normal_maps::NormalMapData::foliage
        );
        let stone_normal_data = crate::normal_maps::NormalMapData::load_or_generate(
            "textures/stone_normal.png",
            crate::normal_maps::NormalMapData::stone
        );
        let concrete_normal_data = crate::normal_maps::NormalMapData::load_or_generate(
            "textures/concrete_normal.png",
            crate::normal_maps::NormalMapData::concrete
        );
        let skin_normal_data = crate::normal_maps::NormalMapData::load_or_generate(
            "textures/skin_normal.png",
            crate::normal_maps::NormalMapData::skin
        );
        
        // Create GPU textures for normal maps
        let grass_normal = create_gpu_normal_map(&device, &queue, &grass_normal_data, "Grass Normal Map");
        let wood_normal = create_gpu_normal_map(&device, &queue, &wood_normal_data, "Wood Normal Map");
        let foliage_normal = create_gpu_normal_map(&device, &queue, &foliage_normal_data, "Foliage Normal Map");
        let stone_normal = create_gpu_normal_map(&device, &queue, &stone_normal_data, "Stone Normal Map");
        let concrete_normal = create_gpu_normal_map(&device, &queue, &concrete_normal_data, "Concrete Normal Map");
        let skin_normal = create_gpu_normal_map(&device, &queue, &skin_normal_data, "Skin Normal Map");
        
        println!("✅ All normal maps created!");
        // Create texture sampler
        let base_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Base Sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        // Create camera
        let camera = Camera::new(size.width, size.height);
        let mut camera_uniform = CameraUniform::new();
        camera_uniform.update_view_proj(&camera);

        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Camera Buffer"),
            contents: bytemuck::cast_slice(&[camera_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let camera_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT, // Need camera_pos in fragment shader for specular
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
            label: Some("camera_bind_group_layout"),
        });

        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &camera_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
            label: Some("camera_bind_group"),
        });

        // Create lighting buffers
        let light_uniform = LightUniform::new();
        let light_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Light Buffer"),
            contents: bytemuck::cast_slice(&[light_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let mut shadow_uniform = ShadowUniform::new();
        let light_direction = Vec3::new(light_uniform.direction[0], light_uniform.direction[1], light_uniform.direction[2]);
        shadow_uniform.update_light_space_matrix(light_direction, camera.player_position, 25.0);
        
        let shadow_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Shadow Buffer"),
            contents: bytemuck::cast_slice(&[shadow_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        println!("✅ Split buffer solution active!");

        // Shadow bind group
        let shadow_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
            label: Some("shadow_bind_group_layout"),
        });

        let shadow_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &shadow_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: shadow_buffer.as_entire_binding(),
                },
            ],
            label: Some("shadow_bind_group"),
        });

        // Light bind group (for main pass)
let light_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
wgpu::BindGroupLayoutEntry {
    binding: 3,
    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,  // MUST HAVE BOTH!
    ty: wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Uniform,
        has_dynamic_offset: false,
        min_binding_size: None,
    },
    count: None,
},
                // NEW: Environment map bindings
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::Cube,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
            label: Some("light_bind_group_layout"),
        });

// ========================================
        // CREATE TEXTURE BIND GROUP LAYOUT
        // ========================================
        let texture_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[
                // Base texture
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                // Base sampler
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                // Normal map texture
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                // Normal map sampler - FIXED!
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),  // Changed to Sampler!
                    count: None,
                },
            ],
            label: Some("texture_bind_group_layout"),
        });
        // Helper to create texture bind groups (NOW WITH NORMAL MAPS!)
fn create_texture_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    base_texture: &wgpu::Texture,        // Changed from TextureView to Texture
    normal_texture: &wgpu::Texture,      // Changed from TextureView to Texture
    sampler: &wgpu::Sampler,
    label: &str,
) -> wgpu::BindGroup {
    // Create views from the textures
    let base_view = base_texture.create_view(&wgpu::TextureViewDescriptor::default());
    let normal_view = normal_texture.create_view(&wgpu::TextureViewDescriptor::default());
    
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&base_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&normal_view),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
        label: Some(label),
    })
        }

        // Create bind groups for all materials (NOW WITH NORMAL MAPS!)
        let grass_texture_bind_group = create_texture_bind_group(&device, &texture_bind_group_layout, &grass_texture, &grass_normal, &base_sampler, "grass_bind_group");
        let wood_texture_bind_group = create_texture_bind_group(&device, &texture_bind_group_layout, &wood_texture, &wood_normal, &base_sampler, "wood_bind_group");
        let foliage_texture_bind_group = create_texture_bind_group(&device, &texture_bind_group_layout, &foliage_texture, &foliage_normal, &base_sampler, "foliage_bind_group");
        let stone_texture_bind_group = create_texture_bind_group(&device, &texture_bind_group_layout, &stone_texture, &stone_normal, &base_sampler, "stone_bind_group");
        let concrete_texture_bind_group = create_texture_bind_group(&device, &texture_bind_group_layout, &concrete_texture, &concrete_normal, &base_sampler, "concrete_bind_group");
        let skin_texture_bind_group = create_texture_bind_group(&device, &texture_bind_group_layout, &skin_texture, &skin_normal, &base_sampler, "skin_bind_group");
        
        // ========================================
        // MATERIAL PROPERTIES (Group 3) - For specular lighting!
        // ========================================
        
        // Create material bind group layout
        let material_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
            label: Some("material_bind_group_layout"),
        });
        
        // Helper function to create material bind group
        fn create_material_bind_group(
            device: &wgpu::Device,
            layout: &wgpu::BindGroupLayout,
            properties: MaterialProperties,
            label: &str,
        ) -> wgpu::BindGroup {
            let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&format!("{}_buffer", label)),
                contents: bytemuck::cast_slice(&[properties]),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            });
            
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
                label: Some(label),
            })
        }
        
        // Create material properties for each material type
        // Values: (specular_strength, shininess)
// More visible but still natural-looking
let grass_material_bind_group = create_material_bind_group(
    &device,
    &material_bind_group_layout,
    MaterialProperties::new(0.3, 32.0),  // Moderate shine (was 0.1, 8.0)
    "grass_material"
);

let wood_material_bind_group = create_material_bind_group(
    &device,
    &material_bind_group_layout,
    MaterialProperties::new(0.4, 32.0),  // Noticeable (was 0.2, 16.0)
    "wood_material"
);

let foliage_material_bind_group = create_material_bind_group(
    &device,
    &material_bind_group_layout,
    MaterialProperties::new(0.5, 64.0),  // Shiny leaves (was 0.3, 32.0)
    "foliage_material"
);

let stone_material_bind_group = create_material_bind_group(
    &device,
    &material_bind_group_layout,
    MaterialProperties::new(0.2, 16.0),  // Keep matte (was 0.15, 8.0)
    "stone_material"
);

let concrete_material_bind_group = create_material_bind_group(
    &device,
    &material_bind_group_layout,
    MaterialProperties::new(0.5, 64.0),  // Polished concrete (was 0.25, 16.0)
    "concrete_material"
);

let skin_material_bind_group = create_material_bind_group(
    &device,
    &material_bind_group_layout,
    MaterialProperties::new(0.7, 64.0),  // Oily skin (was 0.5, 32.0)
    "skin_material"
);

// ========================================
        // SKYBOX & ENVIRONMENT MAPPING SETUP
        // ========================================
        
        println!("\n🌅 Setting up skybox and environment mapping...");
        
        // Generate skybox geometry
        let skybox_vertices = create_skybox_vertices();
        let skybox_vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Skybox Vertex Buffer"),
            contents: bytemuck::cast_slice(&skybox_vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        
        // Create cubemap texture (loads from assets/skybox/)
        let cubemap_texture = create_cubemap_texture(&device, &queue);
        let cubemap_view = cubemap_texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("Skybox Cubemap View"),
            dimension: Some(wgpu::TextureViewDimension::Cube),
            ..Default::default()
        });
        
        // Create cubemap sampler
        let cubemap_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Skybox Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        
        // Create skybox bind group layout (for skybox shader)
        let skybox_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::Cube,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
            label: Some("skybox_bind_group_layout"),
        });
        
        // Create skybox bind group
        let skybox_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &skybox_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&cubemap_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&cubemap_sampler),
                },
            ],
            label: Some("skybox_bind_group"),
        });
        
        // Create environment bind group layout (for main shader - Group 4)
        let environment_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::Cube,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
            label: Some("environment_bind_group_layout"),
        });
        
        // Create environment bind group (same cubemap for reflections)
        let environment_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &environment_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&cubemap_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&cubemap_sampler),
                },
            ],
            label: Some("environment_bind_group"),
        });
        
        println!("✓ Skybox system initialized!");

        // Recreate light_bind_group with environment map included
        let light_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &light_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: light_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&shadow_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: shadow_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&cubemap_view),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(&cubemap_sampler),
                },
            ],
            label: Some("light_bind_group"),
        });
        
        // Load shaders
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Main Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let shadow_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shadow Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shadow.wgsl").into()),
        });

        let skybox_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Skybox Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("skybox.wgsl").into()),
        });

        // Create render pipeline
let render_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
       bind_group_layouts: &[
                &camera_bind_group_layout,
                &light_bind_group_layout,   // Now includes environment map
                &texture_bind_group_layout,
                &material_bind_group_layout,
            ],
            push_constant_ranges: &[],
        });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::desc()],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
            cache: None,
        });

        // Create shadow pipeline
        let shadow_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Shadow Pipeline Layout"),
            bind_group_layouts: &[&shadow_bind_group_layout],
            push_constant_ranges: &[],
        });

        let shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Shadow Pipeline"),
            layout: Some(&shadow_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shadow_shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::desc()],
                compilation_options: Default::default(),
            },
            fragment: None,
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 2.0,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
            cache: None,
        });

        // Create skybox pipeline
        let skybox_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Skybox Pipeline Layout"),
            bind_group_layouts: &[
                &camera_bind_group_layout,
                &skybox_bind_group_layout,
            ],
            push_constant_ranges: &[],
        });
        
        let skybox_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Skybox Pipeline"),
            layout: Some(&skybox_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &skybox_shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: 3 * 4,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            offset: 0,
                            shader_location: 0,
                            format: wgpu::VertexFormat::Float32x3,
                        },
                    ],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &skybox_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
            cache: None,
        });


        // ========================================
        // BUILD SCENE WITH MATERIALS SEPARATED
        // ========================================
        println!("🏗️  Building scene with material separation...");
        let scene = crate::geometry::build_scene();
        
        // Create vertex buffers for each material
        let grass_count = scene.grass.len() as u32;
        let grass_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Grass Vertex Buffer"),
            contents: bytemuck::cast_slice(&scene.grass),
            usage: wgpu::BufferUsages::VERTEX,
        });
        
        let wood_count = scene.wood.len() as u32;
        let wood_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Wood Vertex Buffer"),
            contents: bytemuck::cast_slice(&scene.wood),
            usage: wgpu::BufferUsages::VERTEX,
        });
        
        let foliage_count = scene.foliage.len() as u32;
        let foliage_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Foliage Vertex Buffer"),
            contents: bytemuck::cast_slice(&scene.foliage),
            usage: wgpu::BufferUsages::VERTEX,
        });
        
        let stone_count = scene.stone.len() as u32;
        let stone_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Stone Vertex Buffer"),
            contents: bytemuck::cast_slice(&scene.stone),
            usage: wgpu::BufferUsages::VERTEX,
        });
        
        let concrete_count = scene.concrete.len() as u32;
        let concrete_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Concrete Vertex Buffer"),
            contents: bytemuck::cast_slice(&scene.concrete),
            usage: wgpu::BufferUsages::VERTEX,
        });
        
        let colored_count = scene.colored.len() as u32;
        let colored_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Colored Vertex Buffer"),
            contents: bytemuck::cast_slice(&scene.colored),
            usage: wgpu::BufferUsages::VERTEX,
        });

        println!("✅ Scene built:");
        println!("   Grass: {} vertices", grass_count);
        println!("   Wood: {} vertices", wood_count);
        println!("   Foliage: {} vertices", foliage_count);
        println!("   Stone: {} vertices", stone_count);
        println!("   Concrete: {} vertices", concrete_count);
        println!("   Colored: {} vertices", colored_count);

        // Create player geometry
        let player_vertices = crate::geometry::create_player(camera.player_position);
        let player_num_vertices = player_vertices.len() as u32;
        let player_vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Player Vertex Buffer"),
            contents: bytemuck::cast_slice(&player_vertices),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });

        Self {
            surface,
            device,
            queue,
            config,
            size,
            window,
            render_pipeline,
            shadow_pipeline,
            grass_buffer,
            grass_count,
            wood_buffer,
            wood_count,
            foliage_buffer,
            foliage_count,
            stone_buffer,
            stone_count,
            concrete_buffer,
            concrete_count,
            colored_buffer,
            colored_count,
            player_vertex_buffer,
            player_num_vertices,
            camera,
            camera_uniform,
            camera_buffer,
            camera_bind_group,
            light_uniform,
            light_buffer,
            shadow_uniform,
            shadow_buffer,
            light_bind_group,
            shadow_bind_group,
            depth_texture,
            depth_view,
            shadow_texture,
            shadow_view,
            shadow_sampler,
            base_sampler,
            grass_texture_bind_group,
            wood_texture_bind_group,
            foliage_texture_bind_group,
            stone_texture_bind_group,
            concrete_texture_bind_group,
            skin_texture_bind_group,
            grass_material_bind_group,
            wood_material_bind_group,
            foliage_material_bind_group,
            stone_material_bind_group,
            concrete_material_bind_group,
            skin_material_bind_group,
            skybox_pipeline,
            skybox_vertex_buffer,
            skybox_bind_group,
            keys_pressed: std::collections::HashSet::new(),
            mouse_pressed: false,
            last_mouse_pos: None,
            last_frame: Instant::now(),
        }
    }

    pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);

            self.depth_texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Depth Texture"),
                size: wgpu::Extent3d {
                    width: new_size.width,
                    height: new_size.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });

            self.depth_view = self.depth_texture.create_view(&wgpu::TextureViewDescriptor::default());
            self.camera.aspect = new_size.width as f32 / new_size.height as f32;
        }
    }

    pub fn input(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::KeyboardInput {
                event: KeyEvent {
                    state,
                    physical_key: PhysicalKey::Code(key),
                    ..
                },
                ..
            } => {
                let is_pressed = *state == ElementState::Pressed;
                match key {
                    KeyCode::KeyW | KeyCode::KeyA | KeyCode::KeyS | KeyCode::KeyD | KeyCode::Space => {
                        if is_pressed {
                            self.keys_pressed.insert(*key);
                        } else {
                            self.keys_pressed.remove(key);
                        }
                        true
                    }
                    KeyCode::KeyC if is_pressed => {
                        self.camera.toggle_mode();
                        println!("Camera mode: {:?}", self.camera.mode);
                        true
                    }
                    _ => false,
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Right,
                ..
            } => {
                self.mouse_pressed = *state == ElementState::Pressed;
                if !self.mouse_pressed {
                    self.last_mouse_pos = None;
                }
                true
            }
            WindowEvent::CursorMoved { position, .. } => {
                if self.mouse_pressed {
                    if let Some(last_pos) = self.last_mouse_pos {
                        let dx = (position.x - last_pos.0) as f32;
                        let dy = (position.y - last_pos.1) as f32;

                        let sensitivity = 0.002;
                        self.camera.yaw += dx * sensitivity;
                        self.camera.pitch -= dy * sensitivity;
                        self.camera.pitch = self.camera.pitch.clamp(-1.5, 1.5);
                    }
                    self.last_mouse_pos = Some((position.x, position.y));
                }
                self.mouse_pressed
            }
            _ => false,
        }
    }

    pub fn update(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32();
        self.last_frame = now;

        let move_speed = 5.0;
        let mut movement = Vec3::ZERO;
        
        if self.keys_pressed.contains(&KeyCode::KeyW) {
            movement += self.camera.get_forward_xz();
        }
        if self.keys_pressed.contains(&KeyCode::KeyS) {
            movement -= self.camera.get_forward_xz();
        }
        if self.keys_pressed.contains(&KeyCode::KeyA) {
            movement -= self.camera.get_right();
        }
        if self.keys_pressed.contains(&KeyCode::KeyD) {
            movement += self.camera.get_right();
        }

        if movement.length() > 0.0 {
            movement = movement.normalize() * move_speed;
            self.camera.player_position += movement * dt;
        }

        if self.keys_pressed.contains(&KeyCode::Space) && self.camera.on_ground {
            self.camera.player_velocity.y = 5.0;
        }

        self.camera.apply_gravity(dt);
        self.camera.player_position += self.camera.player_velocity * dt;
        self.camera.apply_collision();

        // Update player vertex buffer
        let player_vertices = crate::geometry::create_player(self.camera.player_position);
        self.queue.write_buffer(&self.player_vertex_buffer, 0, bytemuck::cast_slice(&player_vertices));

        // Update camera uniform
        self.camera_uniform.update_view_proj(&self.camera);
        self.queue.write_buffer(&self.camera_buffer, 0, bytemuck::cast_slice(&[self.camera_uniform]));

        // Update shadow uniform
        let light_direction = Vec3::new(
            self.light_uniform.direction[0],
            self.light_uniform.direction[1],
            self.light_uniform.direction[2]
        );
        self.shadow_uniform.update_light_space_matrix(light_direction, self.camera.player_position, 25.0);
        self.queue.write_buffer(&self.shadow_buffer, 0, bytemuck::cast_slice(&[self.shadow_uniform]));

        // Update light uniform
        self.queue.write_buffer(&self.light_buffer, 0, bytemuck::cast_slice(&[self.light_uniform]));
    }

    pub fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        let output = self.surface.get_current_texture()?;
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

        // ========================================
        // PASS 1: SHADOW PASS
        // ========================================
        {
            let mut shadow_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Shadow Pass"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
            });

            shadow_pass.set_pipeline(&self.shadow_pipeline);
            shadow_pass.set_bind_group(0, &self.shadow_bind_group, &[]);
            
            // Render all scene materials
            shadow_pass.set_vertex_buffer(0, self.grass_buffer.slice(..));
            shadow_pass.draw(0..self.grass_count, 0..1);
            
            shadow_pass.set_vertex_buffer(0, self.wood_buffer.slice(..));
            shadow_pass.draw(0..self.wood_count, 0..1);
            
            shadow_pass.set_vertex_buffer(0, self.foliage_buffer.slice(..));
            shadow_pass.draw(0..self.foliage_count, 0..1);
            
            shadow_pass.set_vertex_buffer(0, self.stone_buffer.slice(..));
            shadow_pass.draw(0..self.stone_count, 0..1);
            
            shadow_pass.set_vertex_buffer(0, self.concrete_buffer.slice(..));
            shadow_pass.draw(0..self.concrete_count, 0..1);
            
            shadow_pass.set_vertex_buffer(0, self.colored_buffer.slice(..));
            shadow_pass.draw(0..self.colored_count, 0..1);
            
            // Render player
            shadow_pass.set_vertex_buffer(0, self.player_vertex_buffer.slice(..));
            shadow_pass.draw(0..self.player_num_vertices, 0..1);
        }

        // ========================================
        // PASS 2: MAIN PASS (with materials!)
        // ========================================
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Main Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.5,
                            g: 0.7,
                            b: 1.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
            });

            // ========================================
            // RENDER SKYBOX FIRST
            // ========================================
            render_pass.set_pipeline(&self.skybox_pipeline);
            render_pass.set_bind_group(0, &self.camera_bind_group, &[]);
            render_pass.set_bind_group(1, &self.skybox_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.skybox_vertex_buffer.slice(..));
            render_pass.draw(0..36, 0..1);
            
            // Switch back to main pipeline for scene geometry
            render_pass.set_pipeline(&self.render_pipeline);

            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_bind_group(0, &self.camera_bind_group, &[]);
            render_pass.set_bind_group(1, &self.light_bind_group, &[]);
            
            // Draw grass with grass texture
            render_pass.set_bind_group(2, &self.grass_texture_bind_group, &[]);
            render_pass.set_bind_group(3, &self.grass_material_bind_group, &[]);  // NEW: Material properties
            render_pass.set_vertex_buffer(0, self.grass_buffer.slice(..));
            render_pass.draw(0..self.grass_count, 0..1);
            
            // Draw wood with wood texture
            render_pass.set_bind_group(2, &self.wood_texture_bind_group, &[]);
            render_pass.set_bind_group(3, &self.wood_material_bind_group, &[]);  // NEW: Material properties
            render_pass.set_vertex_buffer(0, self.wood_buffer.slice(..));
            render_pass.draw(0..self.wood_count, 0..1);
            
            // Draw foliage with foliage texture
            render_pass.set_bind_group(2, &self.foliage_texture_bind_group, &[]);
            render_pass.set_bind_group(3, &self.foliage_material_bind_group, &[]);  // NEW: Material properties
            render_pass.set_vertex_buffer(0, self.foliage_buffer.slice(..));
            render_pass.draw(0..self.foliage_count, 0..1);
            
            // Draw stone with stone texture
            render_pass.set_bind_group(2, &self.stone_texture_bind_group, &[]);
            render_pass.set_bind_group(3, &self.stone_material_bind_group, &[]);  // NEW: Material properties
            render_pass.set_vertex_buffer(0, self.stone_buffer.slice(..));
            render_pass.draw(0..self.stone_count, 0..1);
            
            // Draw concrete with concrete texture
            render_pass.set_bind_group(2, &self.concrete_texture_bind_group, &[]);
            render_pass.set_bind_group(3, &self.concrete_material_bind_group, &[]);  // NEW: Material properties
            render_pass.set_vertex_buffer(0, self.concrete_buffer.slice(..));
            render_pass.draw(0..self.concrete_count, 0..1);
            
            // Draw colored cubes with grass texture (or any texture)
            render_pass.set_bind_group(2, &self.grass_texture_bind_group, &[]);
            render_pass.set_bind_group(3, &self.grass_material_bind_group, &[]);  // NEW: Material properties
            render_pass.set_vertex_buffer(0, self.colored_buffer.slice(..));
            render_pass.draw(0..self.colored_count, 0..1);
            
            // Draw player with skin texture (only in third-person)
            if self.camera.mode == CameraMode::ThirdPerson {
                render_pass.set_bind_group(2, &self.skin_texture_bind_group, &[]);
                render_pass.set_bind_group(3, &self.skin_material_bind_group, &[]);  // NEW: Material properties
                render_pass.set_vertex_buffer(0, self.player_vertex_buffer.slice(..));
                render_pass.draw(0..self.player_num_vertices, 0..1);
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }
}

pub struct App<'a> {
    state: Option<State<'a>>,
    window: Option<Window>,
}

impl<'a> App<'a> {
    pub fn new() -> Self {
        Self {
            state: None,
            window: None,
        }
    }
}

impl ApplicationHandler for App<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window_attributes = Window::default_attributes()
                .with_title("Game Engine - MULTI-MATERIAL TEXTURES!")
                .with_inner_size(winit::dpi::LogicalSize::new(1280, 720));

            event_loop.set_control_flow(ControlFlow::Poll);

            let window = event_loop.create_window(window_attributes).unwrap();
            
            let window_ref = unsafe { 
                std::mem::transmute::<&Window, &'static Window>(&window)
            };
            
            self.state = Some(pollster::block_on(State::new(window_ref)));
            self.window = Some(window);
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(state) = &mut self.state else {
            return;
        };

        if !state.input(&event) {
            match event {
                WindowEvent::CloseRequested
                | WindowEvent::KeyboardInput {
                    event:
                        KeyEvent {
                            physical_key: PhysicalKey::Code(KeyCode::Escape),
                            state: ElementState::Pressed,
                            ..
                        },
                    ..
                } => event_loop.exit(),
                WindowEvent::Resized(physical_size) => {
                    state.resize(physical_size);
                }
                WindowEvent::RedrawRequested => {
                    state.update();
                    match state.render() {
                        Ok(_) => {}
                        Err(wgpu::SurfaceError::Lost) => state.resize(state.size),
                        Err(wgpu::SurfaceError::OutOfMemory) => event_loop.exit(),
                        Err(e) => eprintln!("{:?}", e),
                    }
                }
                _ => {}
            }
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}