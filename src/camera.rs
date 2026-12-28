use macroquad::prelude::*;

/// Caméra orbitale autour du centre anatomique de la salamandre.
pub struct OrbitCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub target: Vec3,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self { yaw: 0.72, pitch: 0.30, distance: 9.8, target: vec3(0.15, 0.72, -0.15) }
    }
}

impl OrbitCamera {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Souris gauche : orbite 360° en azimut ; molette : zoom ; R / clic droit : reset.
    pub fn update(&mut self, pointer_over_ui: bool) {
        if is_key_pressed(KeyCode::R) || is_mouse_button_pressed(MouseButton::Right) {
            self.reset();
        }
        if !pointer_over_ui && is_mouse_button_down(MouseButton::Left) {
            let delta = mouse_delta_position();
            self.yaw -= delta.x * std::f32::consts::PI;
            self.pitch = (self.pitch + delta.y * std::f32::consts::PI * 0.7)
                .clamp(-1.52, 1.52);
        }
        if !pointer_over_ui {
            let (_, wheel_y) = mouse_wheel();
            self.distance = (self.distance * (1.0 - wheel_y * 0.09)).clamp(4.0, 22.0);
        }
    }

    pub fn to_camera(&self) -> Camera3D {
        let cp = self.pitch.cos();
        let position = self.target + vec3(
            self.distance * cp * self.yaw.sin(),
            self.distance * self.pitch.sin(),
            self.distance * cp * self.yaw.cos(),
        );
        Camera3D { position, target: self.target, up: vec3(0.0, 1.0, 0.0), ..Default::default() }
    }
}
