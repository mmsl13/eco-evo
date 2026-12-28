use macroquad::prelude::{Color, vec3};

/// Paramètres simplifiés du biotope : gravité, humidité et cycle lumineux.
pub struct Environment {
    pub gravity: f32,
    pub humidity: f32,
    pub ground_level: f32,
    pub day: bool,
    pub elapsed: f32,
}

impl Default for Environment {
    fn default() -> Self {
        Self { gravity: 9.81, humidity: 0.82, ground_level: -0.08, day: true, elapsed: 0.0 }
    }
}

impl Environment {
    pub fn update(&mut self, dt: f32) {
        self.elapsed += dt;
        self.humidity = (0.82 + (self.elapsed * 0.08).sin() * 0.04).clamp(0.65, 0.98);
    }

    pub fn toggle_day_night(&mut self) {
        self.day = !self.day;
    }

    pub fn reset_world(&mut self) {
        *self = Self::default();
    }

    pub fn sky_color(&self) -> Color {
        if self.day { Color::new(0.78, 0.82, 0.80, 1.0) } else { Color::new(0.035, 0.055, 0.11, 1.0) }
    }

    pub fn ground_color(&self) -> Color {
        if self.day {
            Color::new(0.14, 0.25, 0.12, 1.0)
        } else {
            Color::new(0.025, 0.065, 0.085, 1.0)
        }
    }

    pub fn ambient_factor(&self) -> f32 {
        if self.day { 1.0 } else { 0.48 }
    }

    pub fn detail_color(&self) -> Color {
        if self.day { Color::new(0.34, 0.39, 0.30, 1.0) } else { Color::new(0.09, 0.14, 0.20, 1.0) }
    }

    pub fn light_direction(&self) -> macroquad::prelude::Vec3 {
        if self.day { vec3(-0.45, -1.0, -0.25) } else { vec3(0.25, -0.7, 0.45) }
    }
}
