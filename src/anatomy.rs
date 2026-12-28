use macroquad::prelude::*;
use crate::{blueprint::Blueprint, genome::Genome};
use rapier2d::{
    na::{Point2, Vector2},
    prelude::{ColliderBuilder, ColliderSet, ImpulseJointHandle, ImpulseJointSet, RevoluteJointBuilder, RigidBodyBuilder, RigidBodyHandle, RigidBodySet},
};

#[derive(Clone, Debug)]
pub struct Bone3D {
    pub name: String,
    pub parent: Option<String>,
    pub region: String,
    pub start: Vec3,
    pub end: Vec3,
    pub(crate) rest_start: Vec3,
    pub(crate) rest_end: Vec3,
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
    /// Intensité de fermeture des paupières (0 ouvert, 1 fermé).
    pub blink: f32,
    pub blink_phase: f32,
    pub swimming: bool,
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
        let tail_length = p.tail_length * genome.tail_len.clamp(0.65, 1.45);
        for i in 0..tail_count {
            let t = (i + 1) as f32 / tail_count as f32;
            let next = vec3(x1 + tail_length * t, 0.91 - 0.34 * t, 0.0);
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
        Self {
            species: blueprint.species.clone(), bones, organs, position: Vec3::ZERO,
            time: 0.0, blink: 0.0, blink_phase: genome.eye_sensitivity * 2.7, swimming: false,
        }
    }

    pub fn update_with_traits(&mut self, dt: f32, eye_sensitivity: f32) {
        self.time += dt;
        let period = (5.8 - eye_sensitivity.clamp(0.0, 1.0) * 2.2).max(2.8);
        let phase = (self.time + self.blink_phase).rem_euclid(period);
        self.blink = if phase < 0.14 {
            (1.0 - (phase / 0.14 - 0.5).abs() * 2.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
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
        // Ratios d'après les mesures de référence du Pleurobot
        // (Pleurodeles waltl) : humérus 143 mm, avant-bras 100 mm.
        let fore_upper = (blueprint.limb_segments_mm.fore_upper_mm / 143.0).clamp(0.65, 1.35);
        let fore_lower = (blueprint.limb_segments_mm.fore_lower_mm / 100.0).clamp(0.65, 1.35);
        let elbow = shoulder + vec3(-0.14, -0.38 * fore_upper, side * 0.22);
        let wrist = elbow + vec3(-0.13, -0.34 * fore_lower, side * 0.13);
        add_bone(bones, blueprint, format!("Patte avant {side:+} Humerus"), "Omoplate", shoulder, elbow, 0.027);
        add_bone(bones, blueprint, format!("Patte avant {side:+} Radius"), "Humerus", elbow, wrist, 0.019);
        add_bone(bones, blueprint, format!("Patte avant {side:+} Ulna"), "Humerus", elbow + vec3(0.035, 0.0, 0.0), wrist + vec3(0.025, 0.0, 0.0), 0.014);
        for digit in 0..4 {
            let toe = wrist + vec3(-0.19, -0.035, side * (digit as f32 - 1.5) * spread);
            add_bone(bones, blueprint, format!("Doigt avant {side:+} {digit}"), "Radius", wrist, toe, 0.010);
        }
        let hip = vec3(0.72, 0.82, side * 0.28);
        // Fémur 118 mm et tibia 100 mm : proportions de référence.
        let femur_reference = (blueprint.limb_segments_mm.hind_femur_mm / 118.0).clamp(0.65, 1.35);
        let tibia_reference = (blueprint.limb_segments_mm.hind_shin_mm / 100.0).clamp(0.65, 1.35);
        let knee_pos = vec3(0.72 + phenotype.femur_len * femur_reference, 0.50 + knee * 0.2, side * 0.53);
        let ankle = vec3(
            knee_pos.x + 0.06,
            (knee_pos.y - phenotype.shin_len * tibia_reference).max(0.08),
            side * 0.65,
        );
        add_bone(bones, blueprint, format!("Patte arriere {side:+} Femur"), "Bassin", hip, knee_pos, 0.032 * phenotype.muscle_force.max(0.35));
        add_bone(bones, blueprint, format!("Patte arriere {side:+} Tibia"), "Femur", knee_pos, ankle, 0.022);
        add_bone(bones, blueprint, format!("Patte arriere {side:+} Fibula"), "Femur", knee_pos + vec3(0.02, 0.0, side * 0.035), ankle + vec3(0.02, 0.0, side * 0.035), 0.014);
        for digit in 0..5 {
            let toe = ankle + vec3(0.22, -0.025, side * (digit as f32 - 2.0) * spread * 0.72);
            add_bone(bones, blueprint, format!("Doigt arriere {side:+} {digit}"), "Phalange", ankle, toe, 0.009);
        }
    }
}

/// Ensemble de corps Rapier2D d'un individu ; le plan physique X/Y est rendu
/// dans le monde 3D comme X/Z. Chaque patte et chaque segment axial est articulé.
pub struct PhysicsRig {
    pub torso: RigidBodyHandle,
    pub head: RigidBodyHandle,
    pub tail: [RigidBodyHandle; 2],
    pub limbs: [RigidBodyHandle; 4],
    pub joints: Vec<ImpulseJointHandle>,
}

impl PhysicsRig {
    pub fn create(
        bodies: &mut RigidBodySet,
        colliders: &mut ColliderSet,
        joints: &mut ImpulseJointSet,
        origin: Vector2<f32>,
        genome: &Genome,
        blueprint: &Blueprint,
    ) -> Self {
        let density = (blueprint.bone_density * genome.body_size).clamp(0.45, 2.4);
        let torso = add_physics_part(
            bodies, colliders, origin, Vector2::new(0.57 * genome.body_size, 0.22 * genome.body_size), density,
        );
        let head_pos = origin + Vector2::new(0.72 * genome.body_size, 0.0);
        let head = add_physics_part(bodies, colliders, head_pos, Vector2::new(0.23, 0.18), density * 0.85);
        let tail1_pos = origin + Vector2::new(-0.78 * genome.body_size, 0.0);
        let tail1 = add_physics_part(bodies, colliders, tail1_pos, Vector2::new(0.37 * genome.tail_len, 0.12), density * 0.65);
        let tail2_pos = tail1_pos + Vector2::new(-0.55 * genome.tail_len, 0.0);
        let tail2 = add_physics_part(bodies, colliders, tail2_pos, Vector2::new(0.30 * genome.tail_len, 0.075), density * 0.45);

        let fore_len = 0.44 * (blueprint.limb_segments_mm.fore_upper_mm / 143.0).clamp(0.65, 1.35);
        let hind_len = 0.47
            * (genome.femur_len / 0.43)
            * (blueprint.limb_segments_mm.hind_femur_mm / 118.0).clamp(0.65, 1.35);
        let fore_l = add_physics_part(bodies, colliders, origin + Vector2::new(0.34, -0.29), Vector2::new(fore_len * 0.5, 0.065), density * 0.55);
        let fore_r = add_physics_part(bodies, colliders, origin + Vector2::new(0.34, 0.29), Vector2::new(fore_len * 0.5, 0.065), density * 0.55);
        let hind_l = add_physics_part(bodies, colliders, origin + Vector2::new(-0.43, -0.30), Vector2::new(hind_len * 0.5, 0.075), density * 0.7);
        let hind_r = add_physics_part(bodies, colliders, origin + Vector2::new(-0.43, 0.30), Vector2::new(hind_len * 0.5, 0.075), density * 0.7);

        let mut handles = Vec::with_capacity(7);
        handles.push(add_hinge(joints, torso, head, Point2::new(0.50, 0.0), Point2::new(-0.20, 0.0), [-0.28, 0.28], 12.0));
        handles.push(add_hinge(joints, torso, tail1, Point2::new(-0.50, 0.0), Point2::new(0.32 * genome.tail_len, 0.0), [-0.48, 0.48], 22.0));
        handles.push(add_hinge(joints, tail1, tail2, Point2::new(-0.32 * genome.tail_len, 0.0), Point2::new(0.25 * genome.tail_len, 0.0), [-0.60, 0.60], 16.0));
        handles.push(add_hinge(joints, torso, fore_l, Point2::new(0.34, -0.18), Point2::new(-0.20, 0.0), [-0.80, 0.65], 10.0));
        handles.push(add_hinge(joints, torso, fore_r, Point2::new(0.34, 0.18), Point2::new(-0.20, 0.0), [-0.80, 0.65], 10.0));
        handles.push(add_hinge(joints, torso, hind_l, Point2::new(-0.43, -0.18), Point2::new(-0.20, 0.0), [-0.95, 0.75], 13.0));
        handles.push(add_hinge(joints, torso, hind_r, Point2::new(-0.43, 0.18), Point2::new(-0.20, 0.0), [-0.95, 0.75], 13.0));

        // Coussinets/phalanges simplifiés : petits colliders attachés aux quatre membres.
        for limb in [fore_l, fore_r, hind_l, hind_r] {
            colliders.insert_with_parent(
                ColliderBuilder::ball(0.095).density(density * 0.18).friction(1.05)
                    .translation(Vector2::new(0.22, 0.0)).build(),
                limb,
                bodies,
            );
        }

        Self { torso, head, tail: [tail1, tail2], limbs: [fore_l, fore_r, hind_l, hind_r], joints: handles }
    }

    /// Générateur central de pattern : alternance des pattes et onde axiale tête-queue.
    pub fn drive_cpg(&self, joints: &mut ImpulseJointSet, time: f32, swimming: bool, muscle_force: f32) {
        let tail_amplitude = if swimming { 0.62 } else { 0.085 };
        let limb_amplitude = if swimming { 0.11 } else { 0.24 };
        let frequency = if swimming { 2.25 } else { 3.0 };
        let phase = time * frequency;
        let targets = [
            0.035 * (phase * 0.5).sin(),
            tail_amplitude * (phase - 0.25).sin(),
            tail_amplitude * (phase - 0.95).sin(),
            limb_amplitude * phase.sin(),
            -limb_amplitude * phase.sin(),
            limb_amplitude * (phase + std::f32::consts::PI).sin(),
            -limb_amplitude * (phase + std::f32::consts::PI).sin(),
        ];
        for (index, handle) in self.joints.iter().enumerate() {
            if let Some(joint) = joints.get_mut(*handle) {
                joint.data.set_motor_position(
                    rapier2d::dynamics::JointAxis::AngX,
                    targets[index],
                    18.0 + muscle_force * 20.0,
                    2.5 + muscle_force * 2.0,
                );
                joint.data.set_motor_max_force(
                    rapier2d::dynamics::JointAxis::AngX,
                    4.0 + muscle_force * 15.0,
                );
            }
        }
    }

    pub fn all_bodies(&self) -> [RigidBodyHandle; 8] {
        [self.torso, self.head, self.tail[0], self.tail[1], self.limbs[0], self.limbs[1], self.limbs[2], self.limbs[3]]
    }
}

fn add_physics_part(
    bodies: &mut RigidBodySet,
    colliders: &mut ColliderSet,
    position: Vector2<f32>,
    half_extents: Vector2<f32>,
    density: f32,
) -> RigidBodyHandle {
    let body = bodies.insert(
        RigidBodyBuilder::dynamic()
            .translation(position)
            .linear_damping(2.2)
            .angular_damping(3.5)
            .can_sleep(false)
            .build(),
    );
    colliders.insert_with_parent(
        ColliderBuilder::cuboid(half_extents.x, half_extents.y)
            .density(density)
            .friction(0.9)
            .restitution(0.02)
            .build(),
        body,
        bodies,
    );
    body
}

fn add_hinge(
    joints: &mut ImpulseJointSet,
    parent: RigidBodyHandle,
    child: RigidBodyHandle,
    anchor_parent: Point2<f32>,
    anchor_child: Point2<f32>,
    limits: [f32; 2],
    max_force: f32,
) -> ImpulseJointHandle {
    let joint = RevoluteJointBuilder::new()
        .local_anchor1(anchor_parent)
        .local_anchor2(anchor_child)
        .limits(limits)
        .motor_position(0.0, 18.0, 3.0)
        .motor_max_force(max_force)
        .build();
    joints.insert(parent, child, joint, true)
}
