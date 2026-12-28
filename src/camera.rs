use macroquad::prelude::*;

/// Caméra orbitale centrée sur la salamandre, limitée au viewport 3D.
pub struct OrbitCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub target: Vec3,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self { yaw: 0.72, pitch: 0.34, distance: 7.4, target: vec3(0.0, 0.72, 0.0) }
    }
}

impl OrbitCamera {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn update(&mut self, pointer_over_ui: bool, active: bool, specimen_position: Vec3) {
        if active && !pointer_over_ui {
            if is_key_pressed(KeyCode::R) || is_mouse_button_pressed(MouseButton::Right) {
                self.reset();
                self.target = specimen_position + vec3(0.0, 0.72, 0.0);
            }
            if is_mouse_button_down(MouseButton::Left) {
                let delta = mouse_delta_position();
                self.yaw -= delta.x * std::f32::consts::PI;
                self.pitch = (self.pitch + delta.y * std::f32::consts::PI * 0.7)
                    .clamp(-1.48, 1.48);
            }
            let (_, wheel_y) = mouse_wheel();
            self.distance = (self.distance * (1.0 - wheel_y * 0.09)).clamp(3.2, 18.0);
        }
    }

    pub fn to_camera(&self, viewport: Rect) -> Camera3D {
        let cp = self.pitch.cos();
        let position = self.target + vec3(
            self.distance * cp * self.yaw.sin(),
            self.distance * self.pitch.sin(),
            self.distance * cp * self.yaw.cos(),
        );
        Camera3D {
            position,
            target: self.target,
            up: vec3(0.0, 1.0, 0.0),
            fovy: 43.0_f32.to_radians(),
            aspect: Some(viewport.w / viewport.h.max(1.0)),
            // screen_width/mouse_position travaillent en unités logiques ;
            // le viewport Camera3D attend les pixels physiques du framebuffer.
            viewport: Some({
                let dpi = screen_dpi_scale();
                (
                    (viewport.x * dpi).round() as i32,
                    ((screen_height() - viewport.y - viewport.h) * dpi).round() as i32,
                    (viewport.w * dpi).round() as i32,
                    (viewport.h * dpi).round() as i32,
                )
            }),
            ..Default::default()
        }
    }
}

/// Projette un point 3D vers les coordonnées écran du viewport.
pub fn world_to_screen(camera: &Camera3D, world: Vec3, viewport: Rect) -> Vec2 {
    let forward = (camera.target - camera.position).normalize();
    let right = forward.cross(camera.up).normalize();
    let up = right.cross(forward).normalize();
    let relative = world - camera.position;
    let depth = relative.dot(forward).max(0.001);
    let tangent = (camera.fovy * 0.5).tan();
    let ndc_x = relative.dot(right) / (depth * tangent * camera.aspect.unwrap_or(1.0));
    let ndc_y = relative.dot(up) / (depth * tangent);
    vec2(
        viewport.x + (ndc_x + 1.0) * 0.5 * viewport.w,
        viewport.y + (1.0 - ndc_y) * 0.5 * viewport.h,
    )
}

/// Convertit la souris en intersection avec un plan horizontal.
pub fn screen_to_ground(camera: &Camera3D, mouse: Vec2, viewport: Rect, plane_y: f32) -> Option<Vec3> {
    if !viewport.contains(mouse) {
        return None;
    }
    let forward = (camera.target - camera.position).normalize();
    let right = forward.cross(camera.up).normalize();
    let up = right.cross(forward).normalize();
    let ndc_x = ((mouse.x - viewport.x) / viewport.w) * 2.0 - 1.0;
    let ndc_y = 1.0 - ((mouse.y - viewport.y) / viewport.h) * 2.0;
    let tangent = (camera.fovy * 0.5).tan();
    let direction = (forward
        + right * ndc_x * tangent * camera.aspect.unwrap_or(1.0)
        + up * ndc_y * tangent)
        .normalize();
    if direction.y.abs() < 0.0001 {
        return None;
    }
    let distance = (plane_y - camera.position.y) / direction.y;
    if distance < 0.0 {
        return None;
    }
    Some(camera.position + direction * distance)
}
