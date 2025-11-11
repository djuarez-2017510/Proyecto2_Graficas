// Sistema de controles y cámara
use crate::core::vectors::{Vector3D, RayLine};
use winit::event::{WindowEvent, ElementState, VirtualKeyCode, MouseButton};
use std::collections::HashSet;

const HALF_PI: f32 = std::f32::consts::FRAC_PI_2;
const GIMBAL_MARGIN: f32 = 0.1;

// Viewport representa el sistema de cámara
pub struct Viewport {
    pub eye_pos: Vector3D,
    pub look_at: Vector3D,
    pub world_up: Vector3D,
    pub field_of_view: f32,
    pub viewport_ratio: f32,
    
    // Controles orbitales
    rotation_h: f32,  // rotación horizontal
    rotation_v: f32,  // rotación vertical
    radius: f32,      // distancia del objetivo
    magnification: f32,
}

impl Viewport {
    // Inicializa el viewport con valores predeterminados
    pub fn init(ratio: f32) -> Self {
        let mut vp = Viewport {
            eye_pos: Vector3D::xyz(0.0, 5.0, 10.0),
            look_at: Vector3D::xyz(0.0, 0.0, 0.0),
            world_up: Vector3D::xyz(0.0, 1.0, 0.0),
            field_of_view: 45.0,
            viewport_ratio: ratio,
            rotation_h: 0.0,
            rotation_v: 0.3,
            radius: 15.0,
            magnification: 1.0,
        };
        vp.recalc_eye_position();
        vp
    }

    // Recalcula la posición del ojo basado en ángulos orbitales
    fn recalc_eye_position(&mut self) {
        let h_component = self.radius * self.rotation_v.cos() * self.rotation_h.sin();
        let v_component = self.radius * self.rotation_v.sin();
        let d_component = self.radius * self.rotation_v.cos() * self.rotation_h.cos();
        
        self.eye_pos = self.look_at + Vector3D::xyz(h_component, v_component, d_component);
    }

    // Genera un rayo para un píxel específico
    pub fn generate_ray(&self, px: f32, py: f32, img_w: f32, img_h: f32) -> RayLine {
        let ratio = img_w / img_h;
        let fov_rads = (self.field_of_view / self.magnification).to_radians();
        let view_height = (fov_rads / 2.0).tan();
        let view_width = ratio * view_height;

        let back = (self.eye_pos - self.look_at).unit();
        let right = self.world_up.cross_product(&back).unit();
        let actual_up = back.cross_product(&right);

        let corner = self.eye_pos - view_width * right - view_height * actual_up - back;
        let h_span = 2.0 * view_width * right;
        let v_span = 2.0 * view_height * actual_up;

        let u_coord = px / img_w;
        let v_coord = py / img_h;

        let ray_dir = corner + u_coord * h_span + v_coord * v_span - self.eye_pos;
        RayLine::create(self.eye_pos, ray_dir)
    }

    // Rota la cámara con sensibilidad ajustable
    pub fn rotate(&mut self, h_delta: f32, v_delta: f32, sens: f32) {
        self.rotation_h += h_delta * sens;
        self.rotation_v += v_delta * sens;
        self.rotation_v = self.rotation_v.clamp(-HALF_PI + GIMBAL_MARGIN, HALF_PI - GIMBAL_MARGIN);
        self.recalc_eye_position();
    }

    // Traslada la cámara en todas las direcciones
    pub fn translate(&mut self, fwd: bool, back: bool, lft: bool, rgt: bool, upw: bool, dwn: bool, vel: f32) {
        let back_dir = (self.eye_pos - self.look_at).unit();
        let right_dir = self.world_up.cross_product(&back_dir).unit();
        let up_dir = back_dir.cross_product(&right_dir);

        let mut delta = Vector3D::origin();
        
        if fwd { delta = delta - back_dir * vel; }
        if back { delta = delta + back_dir * vel; }
        if lft { delta = delta - right_dir * vel; }
        if rgt { delta = delta + right_dir * vel; }
        if upw { delta = delta + up_dir * vel; }
        if dwn { delta = delta - up_dir * vel; }

        self.eye_pos = self.eye_pos + delta;
        self.look_at = self.look_at + delta;
    }

    // Establece el punto de enfoque de la cámara
    pub fn set_focus(&mut self, target: Vector3D) {
        self.look_at = target;
        self.recalc_eye_position();
    }
}

// InteractionManager maneja las entradas del usuario
pub struct InteractionManager {
    active_keys: HashSet<VirtualKeyCode>,
    left_btn_down: bool,
    cursor_last: (f64, f64),
    cursor_ready: bool,
}

impl InteractionManager {
    // Crea un nuevo gestor de interacciones
    pub fn create() -> Self {
        InteractionManager {
            active_keys: HashSet::new(),
            left_btn_down: false,
            cursor_last: (0.0, 0.0),
            cursor_ready: false,
        }
    }
    
    // Procesa eventos de ventana
    pub fn process_event(&mut self, evt: &WindowEvent) {
        match evt {
            WindowEvent::KeyboardInput { input: key_evt, .. } => {
                if let Some(key) = key_evt.virtual_keycode {
                    match key_evt.state {
                        ElementState::Pressed => { self.active_keys.insert(key); }
                        ElementState::Released => { self.active_keys.remove(&key); }
                    }
                }
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                self.left_btn_down = *state == ElementState::Pressed;
            }
            WindowEvent::CursorMoved { position, .. } => {
                if !self.cursor_ready {
                    self.cursor_last = (position.x, position.y);
                    self.cursor_ready = true;
                }
                self.cursor_last = (position.x, position.y);
            }
            _ => {}
        }
    }
    
    // Actualiza la posición del viewport según teclas presionadas
    pub fn update_viewport_position(&mut self, vp: &mut Viewport, movement_speed: f32) {
        let is_w = self.active_keys.contains(&VirtualKeyCode::W);
        let is_s = self.active_keys.contains(&VirtualKeyCode::S);
        let is_a = self.active_keys.contains(&VirtualKeyCode::A);
        let is_d = self.active_keys.contains(&VirtualKeyCode::D);
        let is_up = self.active_keys.contains(&VirtualKeyCode::Up);
        let is_down = self.active_keys.contains(&VirtualKeyCode::Down);
        
        vp.translate(is_w, is_s, is_a, is_d, is_up, is_down, movement_speed);
    }
    
    // Actualiza la rotación del viewport según movimiento del mouse
    pub fn update_viewport_rotation(&mut self, vp: &mut Viewport, cursor_pos: (f64, f64)) {
        if !self.cursor_ready {
            self.cursor_last = cursor_pos;
            self.cursor_ready = true;
            return;
        }
        
        if self.left_btn_down {
            let dx = cursor_pos.0 - self.cursor_last.0;
            let dy = cursor_pos.1 - self.cursor_last.1;
            vp.rotate(dx as f32 * 0.002, -dy as f32 * 0.002, 1.0);
        }
        self.cursor_last = cursor_pos;
    }
}
