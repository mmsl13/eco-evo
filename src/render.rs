use macroquad::prelude::*;
use crate::{
    anatomy::{Bone3D, Salamander3D},
    ecosystem::Environment,
    genome::Genome,
    ui::ViewMode,
};

pub fn draw_scene(model: &Salamander3D, genome: &Genome, view: ViewMode, env: &Environment) {
    draw_terrain(env);
    draw_lake(env);
    draw_biotope(env);

    // Toutes les pièces de l'animal partagent le même transform : le mode Saisir
    // déplace réellement le spécimen sans déplacer son habitat.
    unsafe {
        get_internal_gl().quad_gl.push_model_matrix(Mat4::from_translation(model.position));
    }
    match view {
        ViewMode::Skin => draw_skin(model, genome, env),
        ViewMode::Skeleton => draw_skeleton(model, env),
        ViewMode::Blood => draw_blood(model, env),
        ViewMode::Respiratory => draw_respiratory(model, env),
        ViewMode::Digestive => draw_digestive(model, env),
    }
    unsafe {
        get_internal_gl().quad_gl.pop_model_matrix();
    }
}

fn draw_terrain(env: &Environment) {
    let light = env.light_direction().normalize();
    let gravity_factor = (env.gravity / 9.81).clamp(0.7, 1.3);
    let light_factor = env.ambient_factor() * (0.90 + light.y.abs() * 0.10);
    let ground = env.ground_color();
    let color = Color::new(
        ground.r * light_factor * gravity_factor.min(1.0),
        ground.g * light_factor,
        ground.b * light_factor,
        1.0,
    );
    // Un seul plan continu : supprime les triangles et bandes du maillage précédent.
    draw_plane(
        vec3(0.0, env.ground_level - 0.025, 0.0),
        vec2(52.0, 52.0),
        None,
        color,
    );

    let moss = shade(Color::new(0.18, 0.29, 0.13, 1.0), env.ambient_factor());
    for (x, z, sx, sz) in [
        (-7.0, -4.0, 2.8, 1.4), (-3.5, 6.0, 2.2, 1.0),
        (4.0, 5.2, 2.5, 1.4), (9.0, 0.8, 2.0, 1.1),
        (-9.0, 5.0, 2.2, 1.2), (1.0, -8.0, 2.4, 1.1),
    ] {
        ellipsoid(vec3(x, env.ground_level - 0.005, z), vec3(sx, 0.018, sz), moss);
    }
}

fn draw_lake(env: &Environment) {
    let center = vec3(5.3, env.ground_level + 0.012, -5.0);
    let factor = env.ambient_factor();
    let shore = shade(Color::new(0.55, 0.48, 0.32, 1.0), factor);
    let water = shade(Color::new(0.055, 0.27, 0.40, 1.0), factor);

    ellipsoid(center, vec3(5.9, 0.045, 3.8), shore);
    ellipsoid(
        center + vec3(0.0, 0.035, 0.0),
        vec3(5.45, 0.018, 3.34),
        water,
    );

    let reflection = shade(Color::new(0.42, 0.69, 0.75, 1.0), factor);
    for i in 0..7 {
        let t = i as f32;
        let x = center.x - 2.6 + t * 0.67;
        let z = center.z - 1.8 + (t * 1.7 + env.elapsed * 0.25).sin() * 0.35;
        tube(
            vec3(x, center.y + 0.057, z),
            vec3(x + 0.48, center.y + 0.057, z),
            0.009,
            reflection,
        );
    }
}

fn draw_biotope(env: &Environment) {
    let factor = env.ambient_factor();
    let rock = shade(env.detail_color(), factor);
    let reed = shade(Color::new(0.19, 0.36, 0.16, 1.0), factor);

    for (x, z, radius) in [
        (-5.8, -2.7, 0.22), (3.3, 3.2, 0.18), (8.5, -1.5, 0.24),
        (-7.2, 4.0, 0.17), (10.0, -7.8, 0.20), (-9.0, -6.0, 0.18),
    ] {
        ellipsoid(
            vec3(x, env.ground_level + radius * 0.34, z),
            vec3(radius * 1.7, radius * 0.34, radius),
            rock,
        );
    }

    for (x, z) in [(1.0, -7.4), (2.1, -8.1), (8.7, -3.2), (9.4, -5.6), (-8.0, 1.5)] {
        for i in 0..3 {
            let lean = (i as f32 - 1.0) * 0.055;
            let height = 0.18 + i as f32 * 0.055;
            tube(
                vec3(x, env.ground_level, z),
                vec3(x + lean, env.ground_level + height, z + lean * 0.4),
                0.010,
                reed,
            );
        }
    }
}

fn draw_skin(model: &Salamander3D, genome: &Genome, env: &Environment) {
    let phenotype = genome.express();
    let factor = env.ambient_factor();
    let wetness = (phenotype.skin_perm * env.humidity).clamp(0.0, 1.0);
    let skin_tint = Color::new(
        (phenotype.skin_color.r + 0.025 * wetness).min(1.0),
        (phenotype.skin_color.g + 0.035 * wetness).min(1.0),
        (phenotype.skin_color.b + 0.045 * wetness).min(1.0),
        1.0,
    );
    let skin = shade(skin_tint, factor);
    let belly = shade(Color::new(0.47, 0.51, 0.31, 1.0), factor);
    let spots = shade(Color::new(0.025, 0.075, 0.035, 1.0), factor);

    ellipsoid(vec3(0.05, 0.91, 0.0), vec3(1.02, 0.36 * phenotype.body_thickness, 0.39 * phenotype.body_thickness), skin);
    ellipsoid(vec3(-0.72, 0.86, 0.0), vec3(0.55, 0.32 * phenotype.body_thickness, 0.34 * phenotype.body_thickness), skin);
    ellipsoid(vec3(-1.23, 0.93, 0.0), vec3(0.43, 0.27, 0.30), skin);
    ellipsoid(vec3(-1.42, 0.78, 0.0), vec3(0.28, 0.085, 0.23), belly);
    ellipsoid(vec3(0.10, 0.67, 0.0), vec3(0.72, 0.12, 0.31), belly);

    for i in 0..14 {
        let t = i as f32 / 14.0;
        let x = 0.86 + t * 1.66;
        let y = 0.88 - t * 0.32;
        let radius = (0.23 * (1.0 - t) + 0.018) * phenotype.body_thickness;
        let sway = (model.time * 2.2 + t * 5.0).sin() * 0.055;
        ellipsoid(vec3(x, y, sway), vec3(0.16 * (1.0 - t) + 0.075, radius, radius * 0.90), skin);
    }

    for bone in &model.bones {
        if bone.name.starts_with("Patte") || bone.name.starts_with("Doigt") {
            tube(bone.start, bone.end, (bone.radius * 3.8).max(0.035), skin);
            ellipsoid(bone.end, vec3(0.075, 0.07, 0.075), skin);
        }
    }

    let k = phenotype.body_thickness;
    for i in 0..phenotype.spot_count {
        let t = if phenotype.spot_count <= 1 { 0.5 } else { i as f32 / (phenotype.spot_count - 1) as f32 };
        let x = -0.55 + t * 1.48;
        for side in [-1.0_f32, 1.0] {
            let z = side * (0.17 + 0.025 * (t * 5.0).sin());
            let u = (x - 0.05) / 1.02;
            let w = z / (0.39 * k);
            let y = 0.91 + 0.36 * k * (1.0 - u * u - w * w).max(0.0).sqrt();
            ellipsoid(vec3(x, y, z), vec3(0.065, 0.024, 0.052), spots);
        }
    }

    for side in [-1.0_f32, 1.0] {
        ellipsoid(vec3(-1.24, 1.12, side * 0.235), vec3(0.085, 0.085, 0.045), shade(Color::new(0.42, 0.62, 0.30, 1.0), factor));
        ellipsoid(vec3(-1.24, 1.12, side * 0.272), vec3(0.052, 0.052, 0.025), Color::new(0.02, 0.025, 0.018, 1.0));
    }
}

fn draw_skeleton(model: &Salamander3D, env: &Environment) {
    let bone = shade(Color::new(0.86, 0.80, 0.63, 1.0), env.ambient_factor());
    let joint = shade(Color::new(0.96, 0.89, 0.72, 1.0), env.ambient_factor());
    ellipsoid(vec3(-1.10, 0.96, 0.0), vec3(0.39, 0.24, 0.28), bone);
    for side in [-1.0_f32, 1.0] {
        ellipsoid(vec3(-1.22, 1.04, side * 0.235), vec3(0.10, 0.09, 0.05), shade(Color::new(0.22, 0.20, 0.16, 1.0), env.ambient_factor()));
    }
    for segment in &model.bones {
        let color = if segment.region == "tronc" && segment.parent.as_deref() == Some("Colonne") {
            shade(Color::new(0.76, 0.68, 0.52, 1.0), env.ambient_factor())
        } else {
            bone
        };
        draw_bone(segment, color);
        ellipsoid(segment.start, vec3(0.035, 0.035, 0.035), joint);
        ellipsoid(segment.end, vec3(0.030, 0.030, 0.030), joint);
    }
}

fn draw_blood(model: &Salamander3D, env: &Environment) {
    let factor = env.ambient_factor();
    let artery = shade(Color::new(0.80, 0.045, 0.055, 1.0), factor);
    let vein = shade(Color::new(0.055, 0.20, 0.85, 1.0), factor);
    let pulse = 1.0 + (model.time * 4.2).sin() * 0.075;

    // Cœur amphibien stylisé et réseau artériel / veineux.
    ellipsoid(vec3(-0.08, 0.83, 0.0), vec3(0.12 * pulse, 0.17 * pulse, 0.13 * pulse), shade(Color::new(0.68, 0.055, 0.10, 1.0), factor));
    for side in [-1.0_f32, 1.0] {
        ellipsoid(vec3(-0.16, 0.95, side * 0.075), vec3(0.075 * pulse, 0.085 * pulse, 0.07 * pulse), shade(Color::new(0.90, 0.12, 0.16, 1.0), factor));
    }
    tube(vec3(-0.05, 0.98, 0.0), vec3(0.10, 1.16, 0.0), 0.035, artery);
    tube(vec3(0.10, 1.16, 0.0), vec3(0.92, 0.98, 0.0), 0.025, artery);
    tube(vec3(0.92, 0.98, 0.0), vec3(1.90, 0.64, 0.0), 0.012, artery);
    tube(vec3(-0.72, 0.98, 0.0), vec3(-0.12, 0.82, 0.0), 0.035, vein);
    tube(vec3(-0.12, 0.82, 0.0), vec3(0.88, 0.89, 0.0), 0.023, vein);
    tube(vec3(0.88, 0.89, 0.0), vec3(1.85, 0.59, 0.0), 0.012, vein);

    for side in [-1.0_f32, 1.0] {
        tube(vec3(-0.03, 0.89, 0.0), vec3(0.22, 0.95, side * 0.22), 0.022, artery);
        tube(vec3(0.22, 0.95, side * 0.22), vec3(0.48, 0.96, side * 0.28), 0.012, artery);
        tube(vec3(0.46, 0.88, side * 0.28), vec3(-0.08, 0.81, 0.0), 0.018, vein);
        for bone in model.bones.iter().filter(|bone| bone.name.contains("Patte")) {
            if bone.start.z.signum() == side {
                tube(bone.start, bone.end, 0.012, artery);
                tube(bone.end, bone.start + vec3(0.0, -0.04, side * 0.025), 0.008, vein);
            }
        }
    }
}

fn draw_respiratory(model: &Salamander3D, env: &Environment) {
    let factor = env.ambient_factor();
    let breath = 1.0 + (model.time * 2.1).sin() * 0.055;
    let airway = shade(Color::new(0.78, 0.22, 0.32, 1.0), factor);
    let lung = shade(Color::new(0.88, 0.34, 0.42, 1.0), factor);

    tube(vec3(-1.04, 0.84, 0.0), vec3(-0.57, 0.88, 0.0), 0.035, airway);
    tube(vec3(-0.57, 0.88, 0.0), vec3(0.08, 0.94, 0.0), 0.027, airway);
    for side in [-1.0_f32, 1.0] {
        tube(vec3(0.08, 0.94, 0.0), vec3(0.25, 0.96, side * 0.15), 0.018, airway);
        ellipsoid(vec3(0.34, 0.93, side * 0.20), vec3(0.29 * breath, 0.13 * breath, 0.12), lung);
        for i in 0..5 {
            ellipsoid(
                vec3(0.20 + i as f32 * 0.055, 0.96 + (i as f32 * 0.3).sin() * 0.035, side * 0.23),
                vec3(0.035, 0.045, 0.025),
                shade(Color::new(0.97, 0.55, 0.60, 1.0), factor),
            );
        }
    }
}

fn draw_digestive(model: &Salamander3D, env: &Environment) {
    let factor = env.ambient_factor();
    if let Some(organ) = model.organs.iter().find(|organ| organ.name == "Estomac") {
        ellipsoid(organ.position, vec3(organ.radius * 1.45, organ.radius, organ.radius * 0.85), shade(Color::new(0.82, 0.42, 0.22, 1.0), factor));
    }
    if let Some(organ) = model.organs.iter().find(|organ| organ.name == "Foie") {
        ellipsoid(organ.position, vec3(organ.radius * 1.75, organ.radius * 0.65, organ.radius * 1.05), shade(Color::new(0.42, 0.12, 0.075, 1.0), factor));
    }
    ellipsoid(vec3(0.48, 0.60, 0.0), vec3(0.15, 0.06, 0.12), shade(Color::new(0.88, 0.67, 0.22, 1.0), factor));
    let mut previous = vec3(0.55, 0.57, 0.0);
    for i in 0..11 {
        let t = i as f32 / 10.0;
        let next = vec3(
            0.48 + t * 0.45,
            0.56 + (t * 5.0 * std::f32::consts::PI).sin() * 0.075,
            (t * 4.0 * std::f32::consts::PI).cos() * 0.13,
        );
        tube(previous, next, 0.035, shade(Color::new(0.88, 0.43, 0.39, 1.0), factor));
        previous = next;
    }
}

fn draw_bone(bone: &Bone3D, color: Color) {
    tube(bone.start, bone.end, bone.radius.max(0.009), color);
}

fn ellipsoid(center: Vec3, radii: Vec3, color: Color) {
    let (rings, slices) = (9usize, 14usize);
    let mut vertices = Vec::with_capacity((rings + 1) * (slices + 1));
    let mut indices = Vec::with_capacity(rings * slices * 6);
    for ring in 0..=rings {
        let theta = std::f32::consts::PI * ring as f32 / rings as f32;
        for slice in 0..=slices {
            let phi = 2.0 * std::f32::consts::PI * slice as f32 / slices as f32;
            let pos = center + vec3(
                radii.x * theta.sin() * phi.cos(),
                radii.y * theta.cos(),
                radii.z * theta.sin() * phi.sin(),
            );
            vertices.push(Vertex::new2(pos, vec2(slice as f32 / slices as f32, ring as f32 / rings as f32), color));
        }
    }
    for ring in 0..rings {
        for slice in 0..slices {
            let a = (ring * (slices + 1) + slice) as u16;
            let b = a + (slices + 1) as u16;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

fn tube(start: Vec3, end: Vec3, radius: f32, color: Color) {
    let axis = end - start;
    let length = axis.length();
    if length < 0.0001 {
        return;
    }
    let direction = axis / length;
    let reference = if direction.y.abs() < 0.88 { vec3(0.0, 1.0, 0.0) } else { vec3(1.0, 0.0, 0.0) };
    let right = direction.cross(reference).normalize();
    let forward = direction.cross(right).normalize();
    let sides = 8usize;
    let mut vertices = Vec::with_capacity((sides + 1) * 2);
    let mut indices = Vec::with_capacity(sides * 6);
    for ring in 0..=1 {
        let center = if ring == 0 { start } else { end };
        for side in 0..=sides {
            let angle = side as f32 / sides as f32 * 2.0 * std::f32::consts::PI;
            let radial = right * angle.cos() + forward * angle.sin();
            vertices.push(Vertex::new2(center + radial * radius, vec2(side as f32 / sides as f32, ring as f32), color));
        }
    }
    for side in 0..sides {
        let a = side as u16;
        let b = a + (sides + 1) as u16;
        indices.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

fn shade(color: Color, factor: f32) -> Color {
    Color::new(color.r * factor, color.g * factor, color.b * factor, color.a)
}
