mod camera;
mod geometry;
mod lighting;
mod renderer;
mod textures;
mod texture_manager;  
mod model_loader;  
mod normal_maps;
mod skybox_generator;  // NEW: Skybox cubemap loading

use winit::{
    event_loop::EventLoop,
};

fn main() {
    env_logger::init();

    println!("GAME ENGINE - SKYBOX & ENVIRONMENT MAPPING!");
    println!("   Press C to toggle camera modes");
    println!("   WASD to move, SPACE to jump");
    println!("   Right-click + drag to look around");
    println!("   Beautiful sky with environment reflections!\n");

    let event_loop = EventLoop::new().unwrap();
    
    let mut app = renderer::App::new();
    
    event_loop.run_app(&mut app).unwrap();
}