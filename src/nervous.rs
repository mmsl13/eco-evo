use macroquad::prelude::*;

use crate::{anatomy::Salamander3D, ecosystem::Environment};

const NERVE: Color = Color::new(0.48, 0.78, 0.96, 1.0);
const NERVE_DARK: Color = Color::new(0.24, 0.48, 0.78, 1.0);
const PULSE: Color = Color::new(0.78, 0.96, 1.0, 1.0);

/// Système nerveux schématique : encéphale, moelle, nerfs spinaux et optiques.
pub fn draw_system(model: &Salamander3D, env: &Environment) {
    let light = vec3(-0.4, 0.8, 0.35).normalize();
    let dim = if env.day { 1.0 } else { 0.78 };

    // Encéphale différencié en deux hémisphères et une région postérieure.
    ellipsoid(vec3(-1.18, 1.04, -0.075), vec3(0.13, 0.095, 0.095), NERVE, light, dim);
    ellipsoid(vec3(-1.18, 1.04, 0.075), vec3(0.13, 0.095, 0.095), NERVE, light, dim);
    ellipsoid(vec3(-0.99, 0.99, 0.0), vec3(0.105, 0.065, 0.09), NERVE_DARK, light, dim);

    // Nerfs optiques : une branche de l'encéphale vers chaque orbite.
    for side in [-1.0_f32, 1.0] {
        let eye = vec3(-1.24, 1.12, side * 0.235);
        let optic = [
            vec3(-1.17, 1.055, side * 0.035),
            vec3(-1.24, 1.08, side * 0.12),
            eye,
        ];
        draw_nerve(&optic, 0.018, model.time, side * 0.17, light, dim);
    }

    // Moelle épinière : suit les centres des vertèbres, puis se prolonge dans la queue.
    let mut spinal = vec![vec3(-0.92, 0.99, 0.0), vec3(-0.72, 0.995, 0.0)];
    for bone in model.bones.iter().filter(|bone| bone.name.starts_with("Vertebre")) {
        spinal.push((bone.start + bone.end) * 0.5 + vec3(0.0, 0.075, 0.0));
    }
    for bone in model.bones.iter().filter(|bone| bone.name.starts_with("Queue")) {
        spinal.push((bone.start + bone.end) * 0.5 + vec3(0.0, 0.065, 0.0));
    }
    spinal.dedup_by(|a, b| (*a - *b).length() < 0.01);
    draw_nerve(&spinal, 0.032, model.time, 0.0, light, dim);

    // Plexus brachial et lombosacré : branches nerveuses vers les quatre membres.
    for side in [-1.0_f32, 1.0] {
        let front_root = vec3(-0.54, 0.99, side * 0.22);
        let rear_root = vec3(0.68, 0.94, side * 0.23);
        let front_path = [front_root, vec3(-0.58, 0.78, side * 0.35), vec3(-0.72, 0.47, side * 0.49)];
        let rear_path = [rear_root, vec3(0.79, 0.72, side * 0.39), vec3(0.73, 0.48, side * 0.52)];
        draw_nerve(&front_path, 0.019, model.time, side * 0.31, light, dim);
        draw_nerve(&rear_path, 0.022, model.time, 0.5 + side * 0.29, light, dim);

        // Nerfs périphériques le long des os des bras et des jambes.
        for bone in model.bones.iter().filter(|bone| {
            (bone.name.starts_with("Patte avant") || bone.name.starts_with("Patte arriere"))
                && bone.name.contains(if side < 0.0 { "-1" } else { "+1" })
        }) {
            let offset = vec3(0.018, 0.028, -side * 0.012);
            let path = [bone.start + offset, (bone.start + bone.end) * 0.5 + offset, bone.end + offset];
            draw_nerve(&path, 0.010, model.time, bone.start.x * 0.07 + side * 0.2, light, dim);
        }
    }
}

fn draw_nerve(points: &[Vec3], radius: f32, time: f32, phase: f32, light: Vec3, dim: f32) {
    if points.len() < 2 { return; }
    tube_path(points, radius, NERVE, light, dim);
    let pulse_t = (time * 0.62 + phase).rem_euclid(1.0);
    let position = point_on_path(points, pulse_t);
    ellipsoid(
        position,
        vec3(radius * 2.8, radius * 2.8, radius * 2.8),
        PULSE,
        light,
        dim,
    );
    ellipsoid(
        position,
        vec3(radius * 1.55, radius * 1.55, radius * 1.55),
        Color::new(0.42, 0.86, 1.0, 1.0),
        light,
        dim,
    );
}

fn point_on_path(points: &[Vec3], t: f32) -> Vec3 {
    let scaled = t.clamp(0.0, 1.0) * (points.len() - 1) as f32;
    let index = (scaled.floor() as usize).min(points.len() - 2);
    points[index].lerp(points[index + 1], scaled - index as f32)
}

fn ellipsoid(center: Vec3, radii: Vec3, base: Color, light: Vec3, dim: f32) {
    const RINGS: usize = 9;
    const SLICES: usize = 14;
    let mut vertices = Vec::with_capacity((RINGS + 1) * (SLICES + 1));
    let mut indices = Vec::with_capacity(RINGS * SLICES * 6);
    for ring in 0..=RINGS {
        let theta = std::f32::consts::PI * ring as f32 / RINGS as f32;
        for slice in 0..=SLICES {
            let phi = std::f32::consts::TAU * slice as f32 / SLICES as f32;
            let unit = vec3(theta.sin() * phi.cos(), theta.cos(), theta.sin() * phi.sin());
            let normal = vec3(unit.x / radii.x.max(0.0001), unit.y / radii.y.max(0.0001), unit.z / radii.z.max(0.0001)).normalize();
            let brightness = (0.72 + 0.28 * normal.dot(light).max(0.0)) * dim;
            vertices.push(Vertex::new2(
                center + unit * radii,
                vec2(slice as f32 / SLICES as f32, ring as f32 / RINGS as f32),
                Color::new(base.r * brightness, base.g * brightness, base.b * brightness, base.a),
            ));
        }
    }
    for ring in 0..RINGS {
        for slice in 0..SLICES {
            let a = (ring * (SLICES + 1) + slice) as u16;
            let b = a + (SLICES + 1) as u16;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// Balayage sur courbe Catmull-Rom. Les nerfs sont recalculés pour l'animation,
/// mais chaque maillage reste petit (moins de 1 500 sommets / 9 000 indices).
fn tube_path(points: &[Vec3], radius: f32, color: Color, light: Vec3, dim: f32) {
    const SUBDIVISIONS: usize = 4;
    const SIDES: usize = 8;
    let segments = (points.len() - 1) * SUBDIVISIONS;
    let mut samples = Vec::with_capacity(segments + 1);
    for step in 0..=segments {
        let global = step as f32 / SUBDIVISIONS as f32;
        let segment = (global.floor() as usize).min(points.len() - 2);
        let t = (global - segment as f32).clamp(0.0, 1.0);
        let p0 = points[segment.saturating_sub(1)];
        let p1 = points[segment];
        let p2 = points[segment + 1];
        let p3 = points[(segment + 2).min(points.len() - 1)];
        let t2 = t * t;
        let t3 = t2 * t;
        samples.push((p1 * 2.0 + (p2 - p0) * t
            + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * t2
            + (-p0 + p1 * 3.0 - p2 * 3.0 + p3) * t3) * 0.5);
    }
    let mut vertices = Vec::with_capacity(samples.len() * (SIDES + 1));
    let mut indices = Vec::with_capacity((samples.len() - 1) * SIDES * 6);
    for i in 0..samples.len() {
        let tangent = (samples[(i + 1).min(samples.len() - 1)] - samples[i.saturating_sub(1)]).normalize_or_zero();
        let reference = if tangent.y.abs() < 0.88 { Vec3::Y } else { Vec3::X };
        let right = tangent.cross(reference).normalize_or_zero();
        let up = tangent.cross(right).normalize_or_zero();
        for side in 0..=SIDES {
            let angle = std::f32::consts::TAU * side as f32 / SIDES as f32;
            let radial = right * angle.cos() + up * angle.sin();
            let brightness = (0.68 + 0.32 * radial.dot(light).max(0.0)) * dim;
            vertices.push(Vertex::new2(
                samples[i] + radial * radius,
                vec2(side as f32 / SIDES as f32, i as f32 / (samples.len() - 1) as f32),
                Color::new(color.r * brightness, color.g * brightness, color.b * brightness, color.a),
            ));
        }
    }
    for i in 0..samples.len() - 1 {
        for side in 0..SIDES {
            let a = (i * (SIDES + 1) + side) as u16;
            let b = a + (SIDES + 1) as u16;
            indices.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}
