// Declaración de módulos del proyecto
mod core;       // Vectores y matemáticas
mod world;      // Mundo del Nether y atmósfera
mod graphics;   // Motor de raytracing
mod controls;   // Cámara y controles
mod app;        // Aplicación principal

use app::Application;
use pixels::{Error, Pixels, SurfaceTexture};
use winit::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use rayon::ThreadPoolBuilder;

// Dimensiones de la ventana
const WINDOW_W: u32 = 800;
const WINDOW_H: u32 = 600;

fn main() -> Result<(), Error> {
    // Configurar renderizado paralelo con todos los núcleos disponibles
    let cpu_count = std::thread::available_parallelism().unwrap().get();
    ThreadPoolBuilder::new()
        .num_threads(cpu_count)
        .build_global()
        .expect("Error al inicializar pool de threads");
    
    // Mostrar información y controles
    println!("=== Nether Realm Raytracer ===");
    println!("Núcleos CPU utilizados: {}", cpu_count);
    println!("\nControles:");
    println!("  W/A/S/D     - Mover horizontalmente");
    println!("  Up/Down     - Subir/Bajar");
    println!("  Click Izq   - Mantener y arrastrar para rotar vista");
    println!("  ESC         - Salir");
    println!();
    
    // Crear loop de eventos y ventana
    let evt_loop = EventLoop::new();
    let display = {
        let dimensions = LogicalSize::new(WINDOW_W as f64, WINDOW_H as f64);
        WindowBuilder::new()
            .with_title("Nether Dimension - Raytracing Engine")
            .with_inner_size(dimensions)
            .with_min_inner_size(dimensions)
            .build(&evt_loop)
            .unwrap()
    };

    // Inicializar renderer de píxeles (200x150 interno, escalado a 800x600)
    let mut renderer = {
        let surface_dims = display.inner_size();
        let canvas = SurfaceTexture::new(surface_dims.width, surface_dims.height, &display);
        Pixels::new(200, 150, canvas)?
    };

    // Crear aplicación (mundo, cámara, skybox, etc.)
    let mut application = Application::initialize();
    
    // Loop principal del programa
    evt_loop.run(move |evt, _, flow_ctrl| {
        match evt {
            // Usuario cerró la ventana
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *flow_ctrl = ControlFlow::Exit;
            }
            // Procesar entrada de teclado/mouse
            Event::WindowEvent { event, .. } => {
                application.process_input(&event, flow_ctrl);
            }
            // Renderizar nuevo frame
            Event::RedrawRequested(_) => {
                let elapsed = application.calculate_frame_time();
                application.tick(elapsed);              // Actualizar estado
                application.draw(renderer.frame_mut()); // Dibujar frame
                
                if renderer.render().is_err() {
                    *flow_ctrl = ControlFlow::Exit;
                }
            }
            // Solicitar siguiente frame
            Event::MainEventsCleared => {
                display.request_redraw();
            }
            _ => {}
        }
    })
}
