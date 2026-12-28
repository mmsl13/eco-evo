use macroquad::prelude::*;
use crate::{anatomy::{Bone3D, Salamander3D}, ecosystem::Environment, genome::Genome, ui::ViewMode};

pub fn draw_scene(model: &Salamander3D, genome: &Genome, view: ViewMode, env: &Environment) {
    clear_background(env.sky_color());
    draw_terrain(env);
    draw_lake(env);
    draw_biotope(env);
    match view {
        ViewMode::Skin => draw_skin(model, genome, env),
        ViewMode::Skeleton => draw_skeleton(model, env),
        ViewMode::Blood => draw_blood(model, env),
        ViewMode::Organs => draw_organs(model, env),
    }
}

fn draw_terrain(env: &Environment) {
    // Grande clairiere : davantage de subdivisions, sans quadrillage superpose.
    let cells = 64usize;
    let extent = 24.0_f32;
    let mut vertices = Vec::with_capacity((cells + 1) * (cells + 1));
    let mut indices = Vec::with_capacity(cells * cells * 6);
    let ground = env.ground_color();
    let light = env.light_direction().normalize();
    let gravity_scale = (env.gravity / 9.81).clamp(0.7, 1.3);
    let light_factor = env.ambient_factor() * (0.90 + light.y.abs() * 0.10);

    for z in 0..=cells {
        for x in 0..=cells {
            let px = -extent + 2.0 * extent * x as f32 / cells as f32;
            let pz = -extent + 2.0 * extent * z as f32 / cells as f32;
            // Bruit continu à plusieurs échelles : évite les bandes diagonales répétées.
            let broad = (px * 0.18 + pz * 0.09).sin() * (pz * 0.21 - px * 0.06).cos();
            let fine = (px * 0.73 + 1.7).sin() * (pz * 0.61 - 0.8).cos();
            let relief = (broad * 0.022 + fine * 0.004) * gravity_scale;
            let tint = 1.0 + broad * 0.075 + fine * 0.025;
            let color = Color::new(
                (ground.r * tint + 0.006 * fine) * light_factor,
                (ground.g * tint + 0.012 * broad) * light_factor,
                (ground.b * tint + 0.004 * fine) * light_factor,
                1.0,
            );
            vertices.push(Vertex::new2(
                vec3(px, env.ground_level + relief, pz),
                vec2(x as f32 / cells as f32, z as f32 / cells as f32),
                color,
            ));
        }
    }

    for z in 0..cells {
        for x in 0..cells {
            let a = (z * (cells + 1) + x) as u16;
            let b = a + (cells + 1) as u16;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }

    draw_mesh(&Mesh { vertices, indices, texture: None });
}

fn draw_lake(env: &Environment) {
    // Berge minérale puis surface d'eau légèrement ondulée, placées à l'arrière-plan.
    let center = vec3(5.2, env.ground_level + 0.018, -5.2);
    let f = env.ambient_factor();
    let shore = shade(Color::new(0.48, 0.43, 0.29, 1.0), f);
    ellipsoid(center, vec3(6.2, 0.055, 3.65), shore);

    let rings = 7usize;
    let segments = 80usize;
    let water_center_y = env.ground_level + 0.048;
    let mut vertices = Vec::with_capacity((rings + 1) * (segments + 1));
    let mut indices = Vec::with_capacity(rings * segments * 6);
    for ring in 0..=rings {
        let radius = ring as f32 / rings as f32;
        for segment in 0..=segments {
            let angle = segment as f32 / segments as f32 * 2.0 * std::f32::consts::PI;
            let wave = (angle * 5.0 + radius * 24.0 + env.elapsed * 0.45).sin();
            let y = water_center_y + wave * 0.0025 * radius;
            let ripple = (wave * 0.025 + 1.0).clamp(0.94, 1.04);
            let color = shade(Color::new(
                0.075 * ripple,
                0.31 * ripple,
                0.43 * ripple + 0.025,
                1.0,
            ), f);
            let x = center.x + angle.cos() * 5.75 * radius;
            let z = center.z + angle.sin() * 3.18 * radius;
            vertices.push(Vertex::new2(
                vec3(x, y, z),
                vec2(angle / (2.0 * std::f32::consts::PI), radius),
                color,
            ));
        }
    }

    for ring in 0..rings {
        for segment in 0..segments {
            let a = (ring * (segments + 1) + segment) as u16;
            let b = a + (segments + 1) as u16;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });

    // Quelques reflets fins, mais sans lignes couvrant toute la scène.
    let reflection = shade(Color::new(0.42, 0.67, 0.72, 1.0), f);
    for i in 0..5 {
        let z = center.z - 1.8 + i as f32 * 0.72;
        let x = center.x - 1.7 + (i as f32 * 1.31).sin() * 0.35;
        tube(vec3(x, water_center_y + 0.008, z), vec3(x + 1.1, water_center_y + 0.008, z), 0.009, reflection);
    }
}

fn draw_biotope(env: &Environment) {
    let f = env.ambient_factor();
    let rock = shade(env.detail_color(), f);
    let leaf = shade(Color::new(0.10, 0.28 + env.humidity * 0.16, 0.16, 1.0), f);

    for (x, z, r) in [
        (-4.8, -2.8, 0.34), (4.0, 2.8, 0.30), (8.5, -1.5, 0.38),
        (-7.2, 4.0, 0.27), (10.0, -7.8, 0.32), (-9.0, -6.0, 0.29),
    ] {
        ellipsoid(vec3(x, env.ground_level + r * 0.55, z), vec3(r * 1.4, r, r), rock);
    }

    // Végétation basse et roseaux sur les berges du lac.
    for (x, z) in [(-3.8, 2.2), (3.3, 3.8), (9.3, -3.1), (10.4, -6.2), (1.0, -7.0), (-8.0, 1.5)] {
        for i in 0..4 {
            let h = 0.24 + i as f32 * 0.045;
            tube(
                vec3(x, env.ground_level, z),
                vec3(x + (i as f32 - 1.5) * 0.08, env.ground_level + h, z + 0.04),
                0.012,
                leaf,
            );
        }
    }
}

fn draw_skin(model: &Salamander3D, genome: &Genome, env: &Environment) {
    let p = genome.express();
    let f = env.ambient_factor();
    let wetness = (p.skin_perm * env.humidity).clamp(0.0, 1.0);
    let skin_tint = Color::new(
        (p.skin_color.r + 0.025 * wetness).min(1.0),
        (p.skin_color.g + 0.035 * wetness).min(1.0),
        (p.skin_color.b + 0.045 * wetness).min(1.0),
        1.0,
    );
    let skin = shade(skin_tint, f);
    let belly = shade(Color::new(0.40, 0.49, 0.26, 1.0), f);
    let spot = shade(Color::new(0.025, 0.075, 0.035, 1.0), f);
    ellipsoid(vec3(0.05, 0.91, 0.0), vec3(1.02, 0.36 * p.body_thickness, 0.39 * p.body_thickness), skin);
    ellipsoid(vec3(-0.72, 0.86, 0.0), vec3(0.55, 0.32 * p.body_thickness, 0.34 * p.body_thickness), skin);
    ellipsoid(vec3(-1.23, 0.93, 0.0), vec3(0.43, 0.27, 0.30), skin);
    ellipsoid(vec3(-1.42, 0.78, 0.0), vec3(0.28, 0.085, 0.23), belly);
    ellipsoid(vec3(0.10, 0.67, 0.0), vec3(0.72, 0.12, 0.31), belly);
    for i in 0..14 {
        let t = i as f32 / 14.0;
        let x = 0.86 + t * 1.66;
        let y = 0.88 - t * 0.32;
        let r = (0.23 * (1.0 - t) + 0.018) * p.body_thickness;
        let z = (model.time * 2.2 + t * 5.0).sin() * 0.055;
        ellipsoid(vec3(x, y, z), vec3(0.16 * (1.0 - t) + 0.035, r, r * 0.90), skin);
    }
    for bone in &model.bones {
        if bone.name.starts_with("Patte") || bone.name.starts_with("Doigt") {
            tube(bone.start, bone.end, (bone.radius * 3.8).max(0.035), skin);
            ellipsoid(bone.end, vec3(0.075, 0.07, 0.075), skin);
        }
    }
    for i in 0..p.spot_count {
        let t = if p.spot_count <= 1 { 0.5 } else { i as f32 / (p.spot_count - 1) as f32 };
        let x = -0.55 + t * 1.48;
        for side in [-1.0_f32, 1.0] {
            ellipsoid(vec3(x, 1.205, side * (0.17 + 0.025 * (t * 5.0).sin())), vec3(0.065, 0.024, 0.052), spot);
        }
    }
    for side in [-1.0_f32, 1.0] {
        ellipsoid(vec3(-1.24, 1.12, side * 0.235), vec3(0.085, 0.085, 0.045), shade(Color::new(0.42, 0.62, 0.30, 1.0), f));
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
    for b in &model.bones {
        let c = if b.region == "tronc" && b.parent.as_deref() == Some("Colonne") {
            shade(Color::new(0.76, 0.68, 0.52, 1.0), env.ambient_factor())
        } else {
            bone
        };
        draw_bone(b, c);
        ellipsoid(b.start, vec3(0.035, 0.035, 0.035), joint);
        ellipsoid(b.end, vec3(0.030, 0.030, 0.030), joint);
    }
}

fn draw_blood(model: &Salamander3D, env: &Environment) {
    let f = env.ambient_factor();
    let artery = shade(Color::new(0.80, 0.045, 0.055, 1.0), f);
    let vein = shade(Color::new(0.055, 0.20, 0.85, 1.0), f);
    let pulse = 1.0 + (model.time * 4.2).sin() * 0.075;
    ellipsoid(vec3(-0.08, 0.83, 0.0), vec3(0.12 * pulse, 0.17 * pulse, 0.13 * pulse), shade(Color::new(0.68, 0.055, 0.10, 1.0), f));
    for side in [-1.0_f32, 1.0] {
        ellipsoid(vec3(-0.16, 0.95, side * 0.075), vec3(0.075 * pulse, 0.085 * pulse, 0.07 * pulse), shade(Color::new(0.90, 0.12, 0.16, 1.0), f));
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
        for b in model.bones.iter().filter(|b| b.name.contains("Patte")) {
            if b.start.z.signum() == side {
                tube(b.start, b.end, 0.012, artery);
                tube(b.end, b.start + vec3(0.0, -0.04, side * 0.025), 0.008, vein);
            }
        }
    }
}

fn draw_organs(model: &Salamander3D, env: &Environment) {
    let f = env.ambient_factor();
    let breath = 1.0 + (model.time * 2.1).sin() * 0.055;
    let lung = shade(Color::new(0.88, 0.34, 0.42, 1.0), f);
    let pink = shade(Color::new(0.78, 0.22, 0.32, 1.0), f);
    tube(vec3(-1.04, 0.84, 0.0), vec3(-0.57, 0.88, 0.0), 0.035, pink);
    tube(vec3(-0.57, 0.88, 0.0), vec3(0.08, 0.94, 0.0), 0.027, pink);
    for side in [-1.0_f32, 1.0] {
        tube(vec3(0.08, 0.94, 0.0), vec3(0.25, 0.96, side * 0.15), 0.018, pink);
        ellipsoid(vec3(0.34, 0.93, side * 0.20), vec3(0.29 * breath, 0.13 * breath, 0.12), lung);
        for i in 0..5 {
            ellipsoid(vec3(0.20 + i as f32 * 0.055, 0.96 + (i as f32 * 0.3).sin() * 0.035, side * 0.23), vec3(0.035, 0.045, 0.025), shade(Color::new(0.97, 0.55, 0.60, 1.0), f));
        }
    }
    if let Some(o) = model.organs.iter().find(|o| o.name == "Estomac") {
        ellipsoid(o.position, vec3(o.radius * 1.45, o.radius, o.radius * 0.85), shade(Color::new(0.82, 0.42, 0.22, 1.0), f));
    }
    if let Some(o) = model.organs.iter().find(|o| o.name == "Foie") {
        ellipsoid(o.position, vec3(o.radius * 1.75, o.radius * 0.65, o.radius * 1.05), shade(Color::new(0.42, 0.12, 0.075, 1.0), f));
    }
    ellipsoid(vec3(0.48, 0.60, 0.0), vec3(0.15, 0.06, 0.12), shade(Color::new(0.88, 0.67, 0.22, 1.0), f));
    let mut previous = vec3(0.55, 0.57, 0.0);
    for i in 0..11 {
        let t = i as f32 / 10.0;
        let next = vec3(0.48 + t * 0.45, 0.56 + (t * 5.0 * std::f32::consts::PI).sin() * 0.075, (t * 4.0 * std::f32::consts::PI).cos() * 0.13);
        tube(previous, next, 0.035, shade(Color::new(0.88, 0.43, 0.39, 1.0), f));
        previous = next;
    }
}

fn draw_bone(b: &Bone3D, color: Color) {
    tube(b.start, b.end, b.radius.max(0.009), color);
}

fn ellipsoid(center: Vec3, radii: Vec3, color: Color) {
    let (rings, slices) = (9usize, 14usize);
    let mut vertices = Vec::with_capacity((rings + 1) * (slices + 1));
    let mut indices = Vec::with_capacity(rings * slices * 6);
    for ring in 0..=rings {
        let theta = std::f32::consts::PI * ring as f32 / rings as f32;
        for slice in 0..=slices {
            let phi = 2.0 * std::f32::consts::PI * slice as f32 / slices as f32;
            let pos = center + vec3(radii.x * theta.sin() * phi.cos(), radii.y * theta.cos(), radii.z * theta.sin() * phi.sin());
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
    if length < 0.0001 { return; }
    let dir = axis / length;
    let reference = if dir.y.abs() < 0.88 { vec3(0.0, 1.0, 0.0) } else { vec3(1.0, 0.0, 0.0) };
    let right = dir.cross(reference).normalize();
    let forward = dir.cross(right).normalize();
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

fn shade(c: Color, f: f32) -> Color {
    Color::new(c.r * f, c.g * f, c.b * f, c.a)
}
