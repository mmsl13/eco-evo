use macroquad::prelude::Color;
use rand::Rng;

/// Allèles continus utilisés par le modèle phénotypique.
#[derive(Clone, Debug)]
pub struct Genome {
    pub femur_len: f32,
    pub shin_len: f32,
    pub muscle_force: f32,
    pub skin_green: f32,
    pub skin_perm: f32,
    pub spots: f32,
    pub body_thickness: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Phenotype {
    pub femur_len: f32,
    pub shin_len: f32,
    pub muscle_force: f32,
    pub skin_perm: f32,
    pub spot_count: usize,
    pub body_thickness: f32,
    pub skin_color: Color,
}

impl Genome {
    pub fn default_salamander() -> Self {
        Self {
            femur_len: 0.43,
            shin_len: 0.39,
            muscle_force: 0.68,
            skin_green: 0.72,
            skin_perm: 0.62,
            spots: 7.0,
            body_thickness: 1.0,
        }
    }

    /// Traduit les allèles en paramètres anatomiques et colorimétriques.
    pub fn express(&self) -> Phenotype {
        let g = self.skin_green.clamp(0.0, 1.0);
        Phenotype {
            femur_len: self.femur_len,
            shin_len: self.shin_len,
            muscle_force: self.muscle_force,
            skin_perm: self.skin_perm,
            spot_count: self.spots.round().clamp(1.0, 14.0) as usize,
            body_thickness: self.body_thickness,
            skin_color: Color::new(0.055 + 0.10 * (1.0 - g), 0.22 + 0.43 * g, 0.10 + 0.08 * g, 1.0),
        }
    }

    /// Micro-mutations sur tous les allèles ; une macro-mutation survient avec 10 % de probabilité.
    pub fn mutate(&mut self) {
        let mut rng = rand::thread_rng();
        self.femur_len += rng.gen_range(-0.012..0.012);
        self.shin_len += rng.gen_range(-0.012..0.012);
        self.muscle_force += rng.gen_range(-0.018..0.018);
        self.skin_green += rng.gen_range(-0.018..0.018);
        self.skin_perm += rng.gen_range(-0.018..0.018);
        self.spots += rng.gen_range(-0.25..0.25);
        self.body_thickness += rng.gen_range(-0.018..0.018);

        if rng.gen_bool(0.10) {
            let jump = rng.gen_range(-0.16..0.16);
            match rng.gen_range(0..7) {
                0 => self.femur_len += jump,
                1 => self.shin_len += jump,
                2 => self.muscle_force += jump,
                3 => self.skin_green += jump,
                4 => self.skin_perm += jump,
                5 => self.spots += jump * 8.0,
                _ => self.body_thickness += jump,
            }
        }
        self.femur_len = self.femur_len.clamp(0.25, 0.70);
        self.shin_len = self.shin_len.clamp(0.22, 0.65);
        self.muscle_force = self.muscle_force.clamp(0.1, 1.0);
        self.skin_green = self.skin_green.clamp(0.0, 1.0);
        self.skin_perm = self.skin_perm.clamp(0.1, 1.0);
        self.spots = self.spots.clamp(1.0, 14.0);
        self.body_thickness = self.body_thickness.clamp(0.7, 1.35);
    }

    /// Recombine les allèles indépendamment, avec une probabilité de 50/50 par locus.
    pub fn crossover(parent_a: &Self, parent_b: &Self) -> Self {
        let mut rng = rand::thread_rng();
        let pick = |a: f32, b: f32, rng: &mut rand::rngs::ThreadRng| {
            if rng.gen_bool(0.5) { a } else { b }
        };
        Self {
            femur_len: pick(parent_a.femur_len, parent_b.femur_len, &mut rng),
            shin_len: pick(parent_a.shin_len, parent_b.shin_len, &mut rng),
            muscle_force: pick(parent_a.muscle_force, parent_b.muscle_force, &mut rng),
            skin_green: pick(parent_a.skin_green, parent_b.skin_green, &mut rng),
            skin_perm: pick(parent_a.skin_perm, parent_b.skin_perm, &mut rng),
            spots: pick(parent_a.spots, parent_b.spots, &mut rng),
            body_thickness: pick(parent_a.body_thickness, parent_b.body_thickness, &mut rng),
        }
    }
}

impl Default for Genome {
    fn default() -> Self { Self::default_salamander() }
}
