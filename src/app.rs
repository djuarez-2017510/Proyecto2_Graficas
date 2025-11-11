// Capa principal de la aplicación
use crate::{
    core::vectors::Vector3D,
    controls::{Viewport, InteractionManager},
    world::{nether_biome::NetherWorld, atmosphere::AtmosphericRenderer},
    graphics::tracer::PathTracer,
};
use std::time::Instant;
use winit::event::{WindowEvent, ElementState, VirtualKeyCode};
use winit::event_loop::ControlFlow;

// Dimensiones del render interno
const DISPLAY_W: usize = 200;
const DISPLAY_H: usize = 150;

// Estructura principal de la aplicación
pub struct Application {
    nether_realm: NetherWorld,
    sky_system: AtmosphericRenderer,
    viewport: Viewport,
    previous_instant: Instant,
    path_tracer: PathTracer,
    interaction: InteractionManager,
    
    // Métricas de rendimiento
    frame_counter: u32,
    fps_clock: Instant,
    active_fps: f32,
}

impl Application {
    // Inicializa la aplicación con todos sus componentes
    pub fn initialize() -> Self {
        let ratio = DISPLAY_W as f32 / DISPLAY_H as f32;
        let mut view = Viewport::init(ratio);
        view.set_focus(Vector3D::xyz(0.0, 0.0, 0.0));
        
        Application {
            nether_realm: NetherWorld::generate(),
            sky_system: AtmosphericRenderer::initialize(),
            viewport: view,
            previous_instant: Instant::now(),
            path_tracer: PathTracer::create(),
            interaction: InteractionManager::create(),
            frame_counter: 0,
            fps_clock: Instant::now(),
            active_fps: 0.0,
        }
    }
    
    // Actualiza el estado del mundo cada frame
    pub fn tick(&mut self, time_delta: f32) {
        // Avanza el reloj del mundo
        self.nether_realm.clock += time_delta;
        
        // Avanza el ciclo día/noche
        self.sky_system.advance_time(time_delta);
        
        // Actualiza la posición del sol según la atmósfera
        let temporal_offset = self.sky_system.get_temporal_offset();
        self.nether_realm.update_sun_position(temporal_offset);
        
        // Procesa movimientos del usuario
        let movement_velocity = 5.0 * time_delta;
        self.interaction.update_viewport_position(&mut self.viewport, movement_velocity);
        
        // Calcula los FPS
        self.frame_counter += 1;
        if self.fps_clock.elapsed().as_secs_f32() >= 1.0 {
            self.active_fps = self.frame_counter as f32 / self.fps_clock.elapsed().as_secs_f32();
            self.frame_counter = 0;
            self.fps_clock = Instant::now();
        }
    }
    
    // Renderiza el frame actual
    pub fn draw(&self, framebuffer: &mut [u8]) {
        self.path_tracer.compute_frame(
            framebuffer,
            &self.nether_realm,
            &self.viewport,
            &self.sky_system,
            self.active_fps,
        );
    }
    
    // Procesa eventos de entrada del usuario
    pub fn process_input(&mut self, evt: &WindowEvent, flow: &mut ControlFlow) {
        // Maneja la tecla ESC para salir
        if let WindowEvent::KeyboardInput { input: key_evt, .. } = evt {
            if let Some(VirtualKeyCode::Escape) = key_evt.virtual_keycode {
                if key_evt.state == ElementState::Pressed {
                    println!("Application terminated by user");
                    *flow = ControlFlow::Exit;
                    return;
                }
            }
        }
        
        // Maneja la rotación con el mouse
        if let WindowEvent::CursorMoved { position, .. } = evt {
            self.interaction.update_viewport_rotation(&mut self.viewport, (position.x, position.y));
        }
        
        // Procesa todos los demás eventos
        self.interaction.process_event(evt);
    }
    
    // Calcula el tiempo transcurrido entre frames
    pub fn calculate_frame_time(&mut self) -> f32 {
        let current_instant = Instant::now();
        let delta = current_instant.duration_since(self.previous_instant).as_secs_f32();
        self.previous_instant = current_instant;
        delta
    }
}