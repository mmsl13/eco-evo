use macroquad::prelude::*;

use crate::{anatomy::Salamander3D, ecosystem::Environment, genome::Genome};

const LIGHT: Vec3 = Vec3::new(-0.45, 0.82, 0.36);

/// Dessine les organes thoraciques en relief, avec trois cavités cardiaques.
pub fn draw_heart(model: &Salamander3D, env: &Environment) {
    let light = LIGHT.normalize();
    let pulse = 1.0 + (model.time * 4.2).sin() * 0.055;
    let (right_atrium, atrium_radius) = organ(model, "Oreillette droite", vec3(-0.39, 0.82, -0.09), 0.12);
    let (left_atrium, _) = organ(model, "Oreillette gauche", vec3(-0.39, 0.82, 0.09), atrium_radius);
    let (ventricle_center, ventricle_radius) = organ(model, "Ventricule", vec3(-0.25, 0.67, 0.0), 0.17);
    let atrium_l = Color::new(0.88, 0.20, 0.24, 1.0);
    let atrium_r = Color::new(0.72, 0.10, 0.19, 1.0);
    let ventricle = Color::new(0.58, 0.035, 0.10, 1.0);

    ellipsoid(right_atrium, vec3(atrium_radius * pulse, atrium_radius * 1.08 * pulse, atrium_radius * 0.88), atrium_l, light);
    ellipsoid(left_atrium, vec3(atrium_radius * pulse, atrium_radius * 1.08 * pulse, atrium_radius * 0.88), atrium_r, light);
    ellipsoid(ventricle_center, vec3(ventricle_radius * pulse, ventricle_radius * 1.18 * pulse, ventricle_radius * 0.85 * pulse), ventricle, light);
    ellipsoid((right_atrium + left_atrium) * 0.5 + vec3(0.05, -0.075, 0.0), vec3(0.115, 0.075, 0.12), Color::new(0.77, 0.09, 0.14, 1.0), light);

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

/// Ventilation pulmonaire amphibienne : pompe buccale, trachée, bronches,
/// sacs appariés compartimentés et vascularisation représentée de façon pédagogique.
pub fn draw_lungs(model: &Salamander3D, genome: &Genome, env: &Environment) {
    let light = LIGHT.normalize();
    let phenotype = genome.express();
    let breath_phase = model.time * 2.0;
    let inhale = breath_phase.sin().max(0.0);
    let exhale = (-breath_phase.sin()).max(0.0);
    let capacity = model.organs.iter().find(|o| o.name == "Poumon gauche")
        .map(|o| o.radius * (0.78 + phenotype.lung_capacity * 0.36)).unwrap_or(0.24);
    let breath = 1.0 + inhale * 0.10 + exhale * 0.025;
    let airway = Color::new(0.76, 0.30, 0.34, 1.0);
    let lung = Color::new(0.78, 0.31, 0.40, 1.0);
    let septum = Color::new(0.98, 0.61, 0.66, 1.0);
    let artery = Color::new(0.78, 0.06, 0.12, 1.0);
    let vein = Color::new(0.10, 0.24, 0.78, 1.0);

    // Cavité bucco-pharyngée et pompe : expansion/relâchement alternés.
    ellipsoid(
        vec3(-0.98, 0.82 + inhale * 0.025, 0.0),
        vec3(0.28, 0.105 + inhale * 0.035, 0.19),
        Color::new(0.88, 0.43, 0.46, 1.0),
        light,
    );
    tube_path(
        &[
            vec3(-1.20, 0.89, 0.0),
            vec3(-0.98, 0.91 + inhale * 0.02, 0.0),
            vec3(-0.80, 0.86, 0.0),
        ],
        0.024,
        Color::new(0.94, 0.61, 0.60, 1.0),
        light,
    );
    // Glotte, trachée puis bifurcation en bronches droite et gauche.
    tube_path(
        &[
            vec3(-0.80, 0.86, 0.0),
            vec3(-0.60, 0.90, 0.0),
            vec3(-0.35, 0.92, 0.0),
            vec3(-0.13, 0.91, 0.0),
        ],
        0.032,
        airway,
        light,
    );
    for side in [-1.0_f32, 1.0] {
        tube_path(
            &[
                vec3(-0.13, 0.91, 0.0),
                vec3(-0.01, 0.90, side * 0.10),
                vec3(0.12, 0.86, side * 0.17),
            ],
            0.022,
            septum,
            light,
        );
        let center = vec3(0.30, 0.82, side * 0.205);
        let radius = capacity * if side < 0.0 { 1.0 } else { 0.98 };
        ellipsoid(
            center,
            vec3(radius * 1.10 * breath, radius * 0.72 * breath, radius * 0.54 * breath),
            lung,
            light,
        );
        // Internal trabeculae/septa: folds that increase the exchange surface.
        for row in 0..4 {
            let t = row as f32 / 3.0;
            let x = center.x - radius * 0.72 + t * radius * 1.42;
            let z = center.z + side * (0.01 + 0.035 * (t * std::f32::consts::PI).sin());
            tube_path(
                &[
                    vec3(x, center.y - 0.065, z - side * 0.025),
                    vec3(x - 0.04, center.y + 0.015, z),
                    vec3(x + 0.025, center.y + 0.065, z + side * 0.025),
                ],
                0.008,
                septum,
                light,
            );
        }
        // Réseau capillaire schématique sur chaque sac pulmonaire.
        for branch in 0..4 {
            let t = branch as f32 / 3.0;
            let x = center.x - 0.17 + t * 0.32;
            tube_path(
                &[
                    vec3(x, center.y + 0.02, center.z + side * 0.06),
                    vec3(x + 0.035, center.y + 0.05, center.z + side * 0.10),
                    vec3(x + 0.065, center.y - 0.025, center.z + side * 0.11),
                ],
                0.006,
                artery,
                light,
            );
            tube_path(
                &[
                    vec3(x + 0.02, center.y - 0.03, center.z - side * 0.06),
                    vec3(x - 0.02, center.y - 0.055, center.z - side * 0.11),
                    vec3(x + 0.045, center.y + 0.015, center.z - side * 0.10),
                ],
                0.0055,
                vein,
                light,
            );
        }
    }

    // Respiration cutanée : réseau superficiel stylisé sur la paroi corporelle.
    for side in [-1.0_f32, 1.0] {
        for branch in 0..7 {
            let t = branch as f32 / 6.0;
            let x = -0.55 + t * 1.35;
            let z = side * (0.30 + 0.015 * (t * 8.0).sin());
            tube_path(
                &[
                    vec3(x, 1.16, z),
                    vec3(x + 0.08, 1.18, z + side * 0.025),
                    vec3(x + 0.16, 1.13, z),
                ],
                0.0045,
                if branch % 2 == 0 { artery } else { vein },
                light,
            );
        }
    }
    let _ = exhale;
    let _ = env;
}

/// Foie lobé, estomac en poche courbe, intestin continu, reins et vésicule.
pub fn draw_digestive(model: &Salamander3D, env: &Environment) {
    let light = LIGHT.normalize();

    // Foie : deux lobes principaux asymétriques.
    let (liver, liver_radius) = organ(model, "Foie", vec3(0.15, 0.66, -0.075), 0.27);
    ellipsoid(liver, vec3(liver_radius, liver_radius * 0.56, liver_radius * 0.70), Color::new(0.43, 0.16, 0.10, 1.0), light);
    ellipsoid(liver + vec3(-0.165, 0.02, 0.195), vec3(liver_radius * 0.70, liver_radius * 0.44, liver_radius * 0.52), Color::new(0.54, 0.22, 0.12, 1.0), light);
    ellipsoid(liver + vec3(0.17, -0.02, 0.15), vec3(liver_radius * 0.60, liver_radius * 0.43, liver_radius * 0.50), Color::new(0.36, 0.12, 0.085, 1.0), light);

    // Vésicule biliaire verte, attachée à la face viscérale du foie.
    let (gallbladder, gall_radius) = organ(model, "Vésicule biliaire", vec3(0.20, 0.52, -0.205), 0.105);
    ellipsoid(gallbladder, vec3(gall_radius * 0.62, gall_radius, gall_radius * 0.50), Color::new(0.30, 0.56, 0.18, 1.0), light);
    tube_path(
        &[
            gallbladder + vec3(0.0, gall_radius * 0.55, 0.015),
            liver + vec3(0.09, -0.04, -0.08),
            liver + vec3(0.17, -0.02, -0.045),
        ],
        0.012,
        Color::new(0.42, 0.62, 0.22, 1.0),
        light,
    );

    // Estomac : poche en J incurvée, avec une sortie pylorique plus étroite.
    let (stomach, stomach_radius) = organ(model, "Estomac", vec3(0.18, 0.59, 0.18), 0.20);
    tube_path(
        &[
            stomach + vec3(-stomach_radius * 1.7, stomach_radius * 0.55, -0.01),
            stomach + vec3(-stomach_radius * 0.8, stomach_radius * 0.40, 0.01),
            stomach + vec3(-stomach_radius * 0.5, -stomach_radius * 0.10, 0.02),
            stomach + vec3(0.10, -stomach_radius * 0.30, 0.0),
            stomach + vec3(stomach_radius * 0.85, -stomach_radius * 0.08, -0.02),
            stomach + vec3(stomach_radius * 1.05, stomach_radius * 0.35, -0.05),
        ],
        stomach_radius * 0.43,
        Color::new(0.87, 0.43, 0.24, 1.0),
        light,
    );
    ellipsoid(vec3(0.31, 0.57, 0.15), vec3(0.105, 0.075, 0.09), Color::new(0.96, 0.58, 0.31, 1.0), light);

    // Intestin : une seule surface tubulaire lisse, balayée le long d'une spline.
    let (intestine, intestine_radius) = organ(model, "Intestin", vec3(0.68, 0.50, 0.0), 0.035);
    let intestinal_path = [
        intestine + vec3(-0.30, 0.03, 0.04),
        intestine + vec3(-0.13, 0.02, 0.15),
        intestine + vec3(0.04, 0.04, 0.14),
        intestine + vec3(0.16, 0.02, 0.02),
        intestine + vec3(0.08, -0.01, -0.12),
        intestine + vec3(-0.09, 0.00, -0.16),
        intestine + vec3(-0.20, -0.02, -0.04),
        intestine + vec3(-0.07, -0.04, 0.08),
        intestine + vec3(0.11, -0.05, 0.10),
        intestine + vec3(0.23, -0.04, 0.0),
    ];
    tube_path(&intestinal_path, intestine_radius, Color::new(0.86, 0.38, 0.36, 1.0), light);

    // Deux reins dorsaux, de forme ovoïde légèrement aplatie.
    for (side, name) in [(-1.0_f32, "Rein droit"), (1.0_f32, "Rein gauche")] {
        let fallback = vec3(0.55, 0.78, side * 0.255);
        let (center, kidney_radius) = organ(model, name, fallback, 0.145);
        ellipsoid(center, vec3(kidney_radius, kidney_radius * 0.45, kidney_radius * 0.52), Color::new(0.48, 0.20, 0.27, 1.0), light);
        ellipsoid(
            center + vec3(-0.025, -0.006, -side * 0.045),
            vec3(kidney_radius * 0.38, kidney_radius * 0.17, kidney_radius * 0.17),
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

fn organ(model: &Salamander3D, name: &str, fallback: Vec3, radius: f32) -> (Vec3, f32) {
    model.organs.iter()
        .find(|organ| organ.name == name)
        .map(|organ| (organ.position, organ.radius))
        .unwrap_or((fallback, radius))
}

fn ellipsoid(center: Vec3, radii: Vec3, base: Color, light: Vec3) {
    const RINGS: usize = 14;
    const SLICES: usize = 20;
    let mut vertices = Vec::with_capacity((RINGS + 1) * (SLICES + 1));
    let mut indices = Vec::with_capacity(RINGS * SLICES * 6);
    for ring in 0..=RINGS {
        let theta = std::f32::consts::PI * ring as f32 / RINGS as f32;
        for slice in 0..=SLICES {
            let phi = std::f32::consts::TAU * slice as f32 / SLICES as f32;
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
