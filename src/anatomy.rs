use macroquad::prelude::*;
use crate::{blueprint::Blueprint, genome::Genome};

#[derive(Clone, Debug)]
pub struct Bone3D {
    pub name: String,
    pub parent: Option<String>,
    pub region: String,
    pub start: Vec3,
    pub end: Vec3,
    rest_start: Vec3,
    rest_end: Vec3,
    pub radius: f32,
}

#[derive(Clone, Debug)]
pub struct Organ3D {
    pub name: String,
    pub position: Vec3,
    pub radius: f32,
}

#[derive(Clone, Debug)]
pub struct Salamander3D {
    pub species: String,
    pub bones: Vec<Bone3D>,
    pub organs: Vec<Organ3D>,
    pub position: Vec3,
    pub time: f32,
}

impl Salamander3D {
    pub fn new(genome: &Genome, blueprint: &Blueprint) -> Self {
        let p = &blueprint.proportions;
        let mut bones = Vec::new();
        let count = p.spine_segments.max(2);
        let x0 = -p.trunk_length * 0.43;
        let x1 = p.trunk_length * 0.43;
        let spine: Vec<Vec3> = (0..count)
            .map(|i| vec3(x0 + (x1 - x0) * i as f32 / (count - 1) as f32, 0.91, 0.0))
            .collect();

        for i in 0..spine.len() - 1 {
            add_bone(&mut bones, blueprint, format!("Vertebre {i}"), "Colonne", spine[i], spine[i + 1], 0.035);
        }
        let mut previous = *spine.last().unwrap();
        let tail_count = p.tail_segments.max(3);
        for i in 0..tail_count {
            let t = (i + 1) as f32 / tail_count as f32;
            let next = vec3(x1 + p.tail_length * t, 0.91 - 0.34 * t, 0.0);
            add_bone(&mut bones, blueprint, format!("Queue {i}"), "Colonne", previous, next, 0.027 * (1.0 - t * 0.82));
            previous = next;
        }
        let ribs = p.rib_pairs.max(2);
        for i in 0..ribs {
            let t = i as f32 / (ribs - 1) as f32;
            let x = x0 + 0.16 + (x1 - x0 - 0.28) * t;
            let anchor = vec3(x, 0.91, 0.0);
            for side in [-1.0_f32, 1.0] {
                let mid = vec3(x - 0.045, 0.72, side * p.trunk_radius * 0.58);
                let end = vec3(x - 0.12, 0.68, side * p.trunk_radius * 0.92);
                add_bone(&mut bones, blueprint, format!("Cote {i} {side:+} a"), "Vertebre", anchor, mid, 0.018);
                add_bone(&mut bones, blueprint, format!("Cote {i} {side:+} b"), "Cote", mid, end, 0.016);
            }
        }

        let skull = vec3(-p.trunk_length * 0.58 - p.head_length * 0.25, 0.96, 0.0);
        add_bone(&mut bones, blueprint, "Crane principal".into(), "Crane", skull + vec3(-0.31, 0.06, 0.0), skull + vec3(0.27, 0.04, 0.0), 0.045);
        add_bone(&mut bones, blueprint, "Mandibule".into(), "Crane", skull + vec3(-0.27, -0.10, 0.0), skull + vec3(0.25, -0.12, 0.0), 0.025);
        for side in [-1.0_f32, 1.0] {
            let z = side * p.head_radius * 0.62;
            add_bone(&mut bones, blueprint, format!("Arcade orbitaire {side:+}"), "Crane", skull + vec3(-0.04, 0.10, z), skull + vec3(0.20, 0.08, z), p.head_radius * 0.10);
            add_bone(&mut bones, blueprint, format!("Omoplate {side:+}"), "Colonne", vec3(-0.58, 0.96, side * 0.24), vec3(-0.43, 0.79, side * 0.39), 0.026);
            add_bone(&mut bones, blueprint, format!("Bassin {side:+}"), "Colonne", vec3(0.72, 0.84, 0.0), vec3(0.88, 0.78, side * 0.29), 0.045);
        }
        add_bone(&mut bones, blueprint, "Arc pubien".into(), "Bassin", vec3(0.88, 0.78, -0.29), vec3(0.88, 0.78, 0.29), 0.032);
        build_limbs(&mut bones, blueprint, genome, p.foot_spread);

        let organs = vec![
            Organ3D { name: "Oreillette droite".into(), position: vec3(-0.39, 0.82, -0.09), radius: 0.12 },
            Organ3D { name: "Oreillette gauche".into(), position: vec3(-0.39, 0.82, 0.09), radius: 0.12 },
            Organ3D { name: "Ventricule".into(), position: vec3(-0.25, 0.67, 0.0), radius: 0.17 },
            Organ3D { name: "Poumon gauche".into(), position: vec3(0.03, 0.82, 0.205), radius: 0.24 },
            Organ3D { name: "Poumon droit".into(), position: vec3(0.03, 0.82, -0.205), radius: 0.24 },
            Organ3D { name: "Estomac".into(), position: vec3(0.18, 0.59, 0.18), radius: 0.20 },
            Organ3D { name: "Foie".into(), position: vec3(0.15, 0.66, -0.075), radius: 0.27 },
            Organ3D { name: "Intestin".into(), position: vec3(0.68, 0.50, 0.0), radius: 0.035 },
            Organ3D { name: "Rein droit".into(), position: vec3(0.55, 0.78, -0.255), radius: 0.145 },
            Organ3D { name: "Rein gauche".into(), position: vec3(0.55, 0.78, 0.255), radius: 0.145 },
            Organ3D { name: "Vésicule biliaire".into(), position: vec3(0.20, 0.52, -0.205), radius: 0.105 },
        ];
        Self { species: blueprint.species.clone(), bones, organs, position: Vec3::ZERO, time: 0.0 }
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        for (i, bone) in self.bones.iter_mut().enumerate() {
            bone.start = bone.rest_start;
            bone.end = bone.rest_end;
            if bone.name.starts_with("Queue") {
                let phase = self.time * 2.2 + i as f32 * 0.17;
                let sway = phase.sin() * 0.055;
                bone.start.z += sway * 0.55;
                bone.end.z += sway;
                bone.end.y += phase.cos() * 0.018;
            } else if bone.name.starts_with("Patte") || bone.name.starts_with("Doigt") {
                bone.end.y += (self.time * 2.8 + i as f32 * 0.31).sin() * 0.018;
            }
        }
    }
}

fn add_bone(bones: &mut Vec<Bone3D>, blueprint: &Blueprint, name: String, fallback: &str, start: Vec3, end: Vec3, radius: f32) {
    let parent = blueprint.parent_of(&name).unwrap_or(fallback).to_owned();
    let region = blueprint.region_of(&name).or_else(|| blueprint.region_of(fallback)).unwrap_or("anatomie").to_owned();
    bones.push(Bone3D { name, parent: Some(parent), region, start, end, rest_start: start, rest_end: end, radius });
}

fn build_limbs(bones: &mut Vec<Bone3D>, blueprint: &Blueprint, genome: &Genome, spread: f32) {
    let phenotype = genome.express();
    let knee = blueprint.joint_limit("knee").map(|(_, max)| (max.to_radians().sin() * 0.10).clamp(0.04, 0.10)).unwrap_or(0.08);
    for side in [-1.0_f32, 1.0] {
        let shoulder = vec3(-0.55, 0.86, side * 0.28);
        let elbow = vec3(-0.69, 0.48, side * 0.50);
        let wrist = vec3(-0.82, 0.14, side * 0.63);
        add_bone(bones, blueprint, format!("Patte avant {side:+} Humerus"), "Omoplate", shoulder, elbow, 0.027);
        add_bone(bones, blueprint, format!("Patte avant {side:+} Radius"), "Humerus", elbow, wrist, 0.019);
        add_bone(bones, blueprint, format!("Patte avant {side:+} Ulna"), "Humerus", elbow + vec3(0.035, 0.0, 0.0), wrist + vec3(0.025, 0.0, 0.0), 0.014);
        for digit in 0..4 {
            let toe = wrist + vec3(-0.19, -0.035, side * (digit as f32 - 1.5) * spread);
            add_bone(bones, blueprint, format!("Doigt avant {side:+} {digit}"), "Radius", wrist, toe, 0.010);
        }
        let hip = vec3(0.72, 0.82, side * 0.28);
        let knee_pos = vec3(0.72 + phenotype.femur_len, 0.50 + knee * 0.2, side * 0.53);
        let ankle = vec3(knee_pos.x + 0.06, 0.14 + phenotype.shin_len * 0.05, side * 0.65);
        add_bone(bones, blueprint, format!("Patte arriere {side:+} Femur"), "Bassin", hip, knee_pos, 0.032 * phenotype.muscle_force.max(0.35));
        add_bone(bones, blueprint, format!("Patte arriere {side:+} Tibia"), "Femur", knee_pos, ankle, 0.022);
        add_bone(bones, blueprint, format!("Patte arriere {side:+} Fibula"), "Femur", knee_pos + vec3(0.02, 0.0, side * 0.035), ankle + vec3(0.02, 0.0, side * 0.035), 0.014);
        for digit in 0..5 {
            let toe = ankle + vec3(0.22, -0.025, side * (digit as f32 - 2.0) * spread * 0.72);
            add_bone(bones, blueprint, format!("Doigt arriere {side:+} {digit}"), "Phalange", ankle, toe, 0.009);
        }
    }
}
