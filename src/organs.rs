use macroquad::prelude::*;

use crate::{anatomy::Salamander3D, ecosystem::Environment};

const LIGHT: Vec3 = Vec3::new(-0.45, 0.82, 0.36);

/// Dessine les organes thoraciques en relief, avec trois cavités cardiaques.
pub fn draw_heart(model: &Salamander3D, env: &Environment) {
    let light = LIGHT.normalize();
    let pulse = 1.0 + (model.time * 4.2).sin() * 0.055;
    let atrium_l = Color::new(0.88, 0.20, 0.24, 1.0);
    let atrium_r = Color::new(0.72, 0.10, 0.19, 1.0);
    let ventricle = Color::new(0.58, 0.035, 0.10, 1.0);

    ellipsoid(vec3(-0.39, 0.82, -0.09), vec3(0.12 * pulse, 0.13 * pulse, 0.105), atrium_l, light);
    ellipsoid(vec3(-0.39, 0.82, 0.09), vec3(0.12 * pulse, 0.13 * pulse, 0.105), atrium_r, light);
    ellipsoid(vec3(-0.25, 0.67, 0.0), vec3(0.17 * pulse, 0.20 * pulse, 0.145 * pulse), ventricle, light);
    ellipsoid(vec3(-0.34, 0.745, 0.0), vec3(0.115, 0.075, 0.12), Color::new(0.77, 0.09, 0.14, 1.0), light);

    tube_path(
        &[
            vec3(-0.23, 0.82, 0.0),
            vec3(-0.13, 0.91, 0.0),
            vec3(-0.03, 0.96, 0.025),
            vec3(0.10, 0.94, 0.04),
        ],
        0.035,
        Color::new(0.83, 0.09, 0.13, 1.0),
        light,
    );

    let _ = env;
}

/// Deux sacs pulmonaires souples et spongieux, reliés à la trachée.
pub fn draw_lungs(model: &Salamander3D, env: &Environment) {
    let light = LIGHT.normalize();
    let breath = 1.0 + (model.time * 2.1).sin() * 0.045;
    let lung = Color::new(0.88, 0.43, 0.48, 1.0);
    let lobe = Color::new(0.97, 0.61, 0.62, 1.0);
    tube_path(
        &[
            vec3(-0.72, 0.83, 0.0),
            vec3(-0.46, 0.87, 0.0),
            vec3(-0.20, 0.89, 0.0),
        ],
        0.027,
        Color::new(0.72, 0.23, 0.31, 1.0),
        light,
    );
    for side in [-1.0_f32, 1.0] {
        let center = vec3(0.03, 0.82, side * 0.205);
        ellipsoid(
            center,
            vec3(0.24 * breath, 0.17 * breath, 0.115 * breath),
            lung,
            light,
        );
        for i in 0..5 {
            let t = i as f32 / 4.0;
            ellipsoid(
                center + vec3(-0.12 + t * 0.22, (t * 6.0).sin() * 0.055, side * 0.018),
                vec3(0.065, 0.07, 0.052),
                lobe,
                light,
            );
        }
    }
    let _ = env;
}

/// Foie lobé, estomac en poche courbe, intestin continu, reins et vésicule.
pub fn draw_digestive(model: &Salamander3D, env: &Environment) {
    let light = LIGHT.normalize();

    // Foie : deux lobes principaux asymétriques.
    ellipsoid(vec3(0.15, 0.66, -0.075), vec3(0.27, 0.15, 0.19), Color::new(0.43, 0.16, 0.10, 1.0), light);
    ellipsoid(vec3(-0.015, 0.68, 0.12), vec3(0.19, 0.12, 0.14), Color::new(0.54, 0.22, 0.12, 1.0), light);
    ellipsoid(vec3(0.32, 0.64, 0.075), vec3(0.16, 0.115, 0.135), Color::new(0.36, 0.12, 0.085, 1.0), light);

    // Vésicule biliaire verte, attachée à la face viscérale du foie.
    ellipsoid(vec3(0.20, 0.52, -0.205), vec3(0.065, 0.105, 0.052), Color::new(0.30, 0.56, 0.18, 1.0), light);
    tube_path(
        &[
            vec3(0.20, 0.58, -0.19),
            vec3(0.27, 0.62, -0.16),
            vec3(0.32, 0.64, -0.12),
        ],
        0.012,
        Color::new(0.42, 0.62, 0.22, 1.0),
        light,
    );

    // Estomac : poche en J incurvée, avec une sortie pylorique plus étroite.
    tube_path(
        &[
            vec3(-0.16, 0.70, 0.17),
            vec3(-0.02, 0.67, 0.19),
            vec3(0.08, 0.57, 0.20),
            vec3(0.20, 0.53, 0.18),
            vec3(0.34, 0.57, 0.16),
            vec3(0.39, 0.64, 0.13),
        ],
        0.085,
        Color::new(0.87, 0.43, 0.24, 1.0),
        light,
    );
    ellipsoid(vec3(0.31, 0.57, 0.15), vec3(0.105, 0.075, 0.09), Color::new(0.96, 0.58, 0.31, 1.0), light);

    // Intestin : une seule surface tubulaire lisse, balayée le long d'une spline.
    let intestinal_path = [
        vec3(0.38, 0.53, 0.04),
        vec3(0.55, 0.52, 0.15),
        vec3(0.72, 0.54, 0.14),
        vec3(0.84, 0.52, 0.02),
        vec3(0.76, 0.49, -0.12),
        vec3(0.59, 0.50, -0.16),
        vec3(0.48, 0.48, -0.04),
        vec3(0.61, 0.46, 0.08),
        vec3(0.79, 0.45, 0.10),
        vec3(0.91, 0.46, 0.0),
    ];
    tube_path(&intestinal_path, 0.035, Color::new(0.86, 0.38, 0.36, 1.0), light);

    // Deux reins dorsaux, de forme ovoïde légèrement aplatie.
    for side in [-1.0_f32, 1.0] {
        let center = vec3(0.55, 0.78, side * 0.255);
        ellipsoid(center, vec3(0.145, 0.065, 0.075), Color::new(0.48, 0.20, 0.27, 1.0), light);
        ellipsoid(
            center + vec3(-0.025, -0.006, -side * 0.045),
            vec3(0.055, 0.025, 0.025),
            Color::new(0.74, 0.36, 0.34, 1.0),
            light,
        );
    }

    let _ = model;
    let _ = env;
}

/// Carcasse très atténuée : dessinée après les viscères pour ne pas les masquer.
pub fn draw_translucent_body(model: &Salamander3D, env: &Environment) {
    let tint = if env.day {
        Color::new(0.28, 0.58, 0.34, 0.16)
    } else {
        Color::new(0.12, 0.30, 0.24, 0.22)
    };
    let light = LIGHT.normalize();
    ellipsoid(
        vec3(0.05, 0.91, 0.0),
        vec3(1.02, 0.36, 0.39),
        tint,
        light,
    );
    ellipsoid(
        vec3(-0.72, 0.86, 0.0),
        vec3(0.55, 0.32, 0.34),
        tint,
        light,
    );
    ellipsoid(
        vec3(-1.23, 0.93, 0.0),
        vec3(0.43, 0.27, 0.30),
        tint,
        light,
    );
    for i in 0..14 {
        let t = (i + 1) as f32 / 14.0;
        let x = 0.86 + t * 1.66;
        let y = 0.88 - t * 0.32;
        let radius = 0.23 * (1.0 - t) + 0.018;
        let sway = (model.time * 2.2 + t * 5.0).sin() * 0.055;
        ellipsoid(
            vec3(x, y, sway),
            vec3(0.16 * (1.0 - t) + 0.075, radius, radius * 0.90),
            tint,
            light,
        );
    }
    // Transparence des pattes : tubes séparés, sans recouvrir les organes axiaux.
    for bone in model.bones.iter().filter(|bone| bone.name.starts_with("Patte") || bone.name.starts_with("Doigt")) {
        tube_path(&[bone.start, bone.end], (bone.radius * 3.8).max(0.035), tint, light);
    }
}

fn ellipsoid(center: Vec3, radii: Vec3, base: Color, light: Vec3) {
    const RINGS: usize = 14;
    const SLICES: usize = 20;
    let mut vertices = Vec::with_capacity((RINGS + 1) * (SLICES + 1));
    let mut indices = Vec::with_capacity(RINGS * SLICES * 6);
    for ring in 0..=RINGS {
        let theta = std::f32::consts::PI * ring as f32 / RINGS as f32;
        for slice in 0..=SLICES {
            let phi = 2.0 * std::f32::consts::TAU * slice as f32 / SLICES as f32;
            let unit = vec3(theta.sin() * phi.cos(), theta.cos(), theta.sin() * phi.sin());
            let normal = vec3(unit.x / radii.x.max(0.0001), unit.y / radii.y.max(0.0001), unit.z / radii.z.max(0.0001)).normalize();
            let brightness = (0.68 + 0.32 * normal.dot(light).max(0.0)).clamp(0.55, 1.0);
            let position = center + unit * radii;
            vertices.push(Vertex::new2(
                position,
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

/// Tube balayé sur une spline Catmull-Rom : chaque organe reste un maillage borné.
fn tube_path(points: &[Vec3], radius: f32, color: Color, light: Vec3) {
    if points.len() < 2 { return; }
    const SUBDIVISIONS: usize = 5;
    const SIDES: usize = 10;
    let segments = (points.len() - 1) * SUBDIVISIONS;
    let mut samples = Vec::with_capacity(segments + 1);
    for step in 0..=segments {
        let t_global = step as f32 / SUBDIVISIONS as f32;
        let segment = (t_global.floor() as usize).min(points.len() - 2);
        let t = (t_global - segment as f32).clamp(0.0, 1.0);
        let p0 = points[segment.saturating_sub(1)];
        let p1 = points[segment];
        let p2 = points[segment + 1];
        let p3 = points[(segment + 2).min(points.len() - 1)];
        let t2 = t * t;
        let t3 = t2 * t;
        let position = (p1 * 2.0
            + (p2 - p0) * t
            + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * t2
            + (-p0 + p1 * 3.0 - p2 * 3.0 + p3) * t3) * 0.5;
        samples.push(position);
    }

    let mut vertices = Vec::with_capacity((samples.len()) * (SIDES + 1));
    let mut indices = Vec::with_capacity((samples.len() - 1) * SIDES * 6);
    for i in 0..samples.len() {
        let previous = samples[i.saturating_sub(1)];
        let next = samples[(i + 1).min(samples.len() - 1)];
        let tangent = (next - previous).normalize_or_zero();
        let reference = if tangent.y.abs() < 0.88 { Vec3::Y } else { Vec3::X };
        let right = tangent.cross(reference).normalize_or_zero();
        let up = tangent.cross(right).normalize_or_zero();
        for side in 0..=SIDES {
            let angle = std::f32::consts::TAU * side as f32 / SIDES as f32;
            let radial = right * angle.cos() + up * angle.sin();
            let position = samples[i] + radial * radius;
            let brightness = (0.68 + 0.32 * radial.dot(light).max(0.0)).clamp(0.55, 1.0);
            vertices.push(Vertex::new2(
                position,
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
