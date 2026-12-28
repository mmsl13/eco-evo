use macroquad::prelude::Color;
use rand::Rng;

/// Allèles continus : morphologie, physiologie et comportement.
#[derive(Clone, Debug)]
pub struct Genome {
    // Morphologie
    pub femur_len: f32,
    pub shin_len: f32,
    pub body_size: f32,
    pub tail_len: f32,
    pub skin_green: f32,
    pub skin_yellow: f32,
    pub skin_perm: f32,
    pub spots: f32,
    pub body_thickness: f32,
    // Physiologie
    pub muscle_force: f32,
    pub metabolic_rate: f32,
    pub lung_capacity: f32,
    pub venom_potency: f32,
    pub eye_sensitivity: f32,
    // Comportement
    pub aggression: f32,
    pub hunger_drive: f32,
    pub fear_predators: f32,
    pub activity_diurnal: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Phenotype {
    pub femur_len: f32,
    pub shin_len: f32,
    pub muscle_force: f32,
    pub skin_perm: f32,
    pub spot_count: usize,
    pub body_thickness: f32,
    pub body_size: f32,
    pub tail_len: f32,
    pub lung_capacity: f32,
    pub skin_color: Color,
}

impl Genome {
    pub fn default_salamander() -> Self {
        Self {
            femur_len: 0.43,
            shin_len: 0.39,
            body_size: 1.0,
            tail_len: 1.0,
            skin_green: 0.72,
            skin_yellow: 0.22,
            skin_perm: 0.62,
            spots: 7.0,
            body_thickness: 1.0,
            muscle_force: 0.68,
            metabolic_rate: 0.55,
            lung_capacity: 0.72,
            venom_potency: 0.08,
            eye_sensitivity: 0.68,
            aggression: 0.28,
            hunger_drive: 0.62,
            fear_predators: 0.72,
            activity_diurnal: 0.18,
        }
    }

    /// Traduit les allèles en paramètres anatomiques et colorimétriques.
    pub fn express(&self) -> Phenotype {
        let green = self.skin_green.clamp(0.0, 1.0);
        let yellow = self.skin_yellow.clamp(0.0, 1.0);
        Phenotype {
            femur_len: self.femur_len,
            shin_len: self.shin_len,
            muscle_force: self.muscle_force,
            skin_perm: self.skin_perm,
            spot_count: self.spots.round().clamp(1.0, 18.0) as usize,
            body_thickness: self.body_thickness * self.body_size,
            body_size: self.body_size,
            tail_len: self.tail_len,
            lung_capacity: self.lung_capacity,
            skin_color: Color::new(
                0.055 + 0.40 * yellow + 0.10 * (1.0 - green),
                0.20 + 0.42 * green + 0.24 * yellow,
                0.08 + 0.08 * green,
                1.0,
            ),
        }
    }

    /// Mutation proportionnelle au taux demandé ; valeurs bornées par locus.
    pub fn mutate(&mut self, mutation_rate: f32) {
        let mut rng = rand::thread_rng();
        let rate = mutation_rate.clamp(0.0001, 0.5);
        vary(&mut rng, &mut self.femur_len, 0.12, 0.22, 0.72, rate);
        vary(&mut rng, &mut self.shin_len, 0.12, 0.20, 0.68, rate);
        vary(&mut rng, &mut self.body_size, 0.16, 0.65, 1.45, rate);
        vary(&mut rng, &mut self.tail_len, 0.18, 0.65, 1.45, rate);
        vary(&mut rng, &mut self.skin_green, 0.22, 0.0, 1.0, rate);
        vary(&mut rng, &mut self.skin_yellow, 0.22, 0.0, 1.0, rate);
        vary(&mut rng, &mut self.skin_perm, 0.22, 0.10, 1.0, rate);
        vary(&mut rng, &mut self.spots, 3.0, 1.0, 18.0, rate);
        vary(&mut rng, &mut self.body_thickness, 0.16, 0.7, 1.4, rate);
        vary(&mut rng, &mut self.muscle_force, 0.24, 0.15, 1.0, rate);
        vary(&mut rng, &mut self.metabolic_rate, 0.22, 0.15, 1.2, rate);
        vary(&mut rng, &mut self.lung_capacity, 0.22, 0.15, 1.0, rate);
        vary(&mut rng, &mut self.venom_potency, 0.25, 0.0, 1.0, rate);
        vary(&mut rng, &mut self.eye_sensitivity, 0.22, 0.1, 1.0, rate);
        vary(&mut rng, &mut self.aggression, 0.24, 0.0, 1.0, rate);
        vary(&mut rng, &mut self.hunger_drive, 0.22, 0.0, 1.0, rate);
        vary(&mut rng, &mut self.fear_predators, 0.22, 0.0, 1.0, rate);
        vary(&mut rng, &mut self.activity_diurnal, 0.22, 0.0, 1.0, rate);

        // Rare sauts adaptatifs, distincts des variations fines.
        if rng.gen_bool((rate * 0.35).clamp(0.002, 0.10) as f64) {
            match rng.gen_range(0..18) {
                0 => vary(&mut rng, &mut self.femur_len, 0.22, 0.22, 0.72, rate),
                1 => vary(&mut rng, &mut self.shin_len, 0.22, 0.20, 0.68, rate),
                2 => vary(&mut rng, &mut self.body_size, 0.32, 0.65, 1.45, rate),
                3 => vary(&mut rng, &mut self.tail_len, 0.35, 0.65, 1.45, rate),
                4 => vary(&mut rng, &mut self.skin_green, 0.45, 0.0, 1.0, rate),
                5 => vary(&mut rng, &mut self.skin_yellow, 0.45, 0.0, 1.0, rate),
                6 => vary(&mut rng, &mut self.skin_perm, 0.4, 0.10, 1.0, rate),
                7 => vary(&mut rng, &mut self.spots, 5.0, 1.0, 18.0, rate),
                8 => vary(&mut rng, &mut self.body_thickness, 0.3, 0.7, 1.4, rate),
                9 => vary(&mut rng, &mut self.muscle_force, 0.4, 0.15, 1.0, rate),
                10 => vary(&mut rng, &mut self.metabolic_rate, 0.4, 0.15, 1.2, rate),
                11 => vary(&mut rng, &mut self.lung_capacity, 0.4, 0.15, 1.0, rate),
                12 => vary(&mut rng, &mut self.venom_potency, 0.5, 0.0, 1.0, rate),
                13 => vary(&mut rng, &mut self.eye_sensitivity, 0.4, 0.1, 1.0, rate),
                14 => vary(&mut rng, &mut self.aggression, 0.4, 0.0, 1.0, rate),
                15 => vary(&mut rng, &mut self.hunger_drive, 0.4, 0.0, 1.0, rate),
                16 => vary(&mut rng, &mut self.fear_predators, 0.4, 0.0, 1.0, rate),
                _ => vary(&mut rng, &mut self.activity_diurnal, 0.4, 0.0, 1.0, rate),
            }
        }
    }

    /// Recombina les allèles indépendamment, puis ajoute une petite variation.
    pub fn crossover(parent_a: &Self, parent_b: &Self) -> Self {
        let mut rng = rand::thread_rng();
        let pick = |a: f32, b: f32, rng: &mut rand::rngs::ThreadRng| {
            if rng.gen_bool(0.5) { a } else { b }
        };
        Self {
            femur_len: pick(parent_a.femur_len, parent_b.femur_len, &mut rng),
            shin_len: pick(parent_a.shin_len, parent_b.shin_len, &mut rng),
            body_size: pick(parent_a.body_size, parent_b.body_size, &mut rng),
            tail_len: pick(parent_a.tail_len, parent_b.tail_len, &mut rng),
            skin_green: pick(parent_a.skin_green, parent_b.skin_green, &mut rng),
            skin_yellow: pick(parent_a.skin_yellow, parent_b.skin_yellow, &mut rng),
            skin_perm: pick(parent_a.skin_perm, parent_b.skin_perm, &mut rng),
            spots: pick(parent_a.spots, parent_b.spots, &mut rng),
            body_thickness: pick(parent_a.body_thickness, parent_b.body_thickness, &mut rng),
            muscle_force: pick(parent_a.muscle_force, parent_b.muscle_force, &mut rng),
            metabolic_rate: pick(parent_a.metabolic_rate, parent_b.metabolic_rate, &mut rng),
            lung_capacity: pick(parent_a.lung_capacity, parent_b.lung_capacity, &mut rng),
            venom_potency: pick(parent_a.venom_potency, parent_b.venom_potency, &mut rng),
            eye_sensitivity: pick(parent_a.eye_sensitivity, parent_b.eye_sensitivity, &mut rng),
            aggression: pick(parent_a.aggression, parent_b.aggression, &mut rng),
            hunger_drive: pick(parent_a.hunger_drive, parent_b.hunger_drive, &mut rng),
            fear_predators: pick(parent_a.fear_predators, parent_b.fear_predators, &mut rng),
            activity_diurnal: pick(parent_a.activity_diurnal, parent_b.activity_diurnal, &mut rng),
        }
    }
}

impl Default for Genome {
    fn default() -> Self { Self::default_salamander() }
}

fn vary<R: Rng + ?Sized>(
    rng: &mut R,
    value: &mut f32,
    scale: f32,
    minimum: f32,
    maximum: f32,
    rate: f32,
) {
    *value = (*value + rng.gen_range(-scale..scale) * rate.sqrt()).clamp(minimum, maximum);
}
