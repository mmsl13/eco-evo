use macroquad::prelude::*;
use crate::{
    anatomy::{Bone3D, Salamander3D},
    camera::world_to_screen,
    ecosystem::{Ecosystem, Environment},
    scenery::Scenery,
    organs,
    nervous,
    genome::Genome,
    ui::ViewMode,
};

/// Silhouette et ombre du prédateur aérien lors de ses passages.
fn draw_predator(position: Vec2, day: bool) {
    let bird = if day {
        Color::new(0.12, 0.16, 0.17, 0.95)
    } else {
        Color::new(0.06, 0.09, 0.14, 0.90)
    };
    let center = vec3(position.x, 5.4, position.y);
    ellipsoid(
        vec3(position.x, 0.035, position.y),
        vec3(1.05, 0.012, 0.72),
        Color::new(0.04, 0.06, 0.06, 0.22),
    );
    ellipsoid(center, vec3(0.28, 0.10, 0.18), bird);
    ellipsoid(center + vec3(-0.02, 0.015, -0.34), vec3(0.48, 0.055, 0.20), bird);
    ellipsoid(center + vec3(-0.02, 0.015, 0.34), vec3(0.48, 0.055, 0.20), bird);
    ellipsoid(center + vec3(0.27, -0.015, 0.0), vec3(0.18, 0.075, 0.085), bird);
}

/// Scène complète : un seul décor, puis les 20 individus dans le plan physique X/Z.
pub fn draw_population(world: &Ecosystem, view: ViewMode, scenery: &Scenery, camera_position: Vec3) {
    scenery.draw(&world.environment, camera_position);

    for agent in &world.agents {
        let selected = agent.id == world.selected_id;
        let model = &agent.model;
        let genome = &agent.genome;
        let yaw = std::f32::consts::PI - agent.heading;
        unsafe {
            get_internal_gl().quad_gl.push_model_matrix(
                Mat4::from_translation(model.position) * Mat4::from_rotation_y(yaw),
            );
        }

        if selected {
            match view {
                ViewMode::Skin => draw_skin(model, genome, &world.environment),
                ViewMode::Skeleton => draw_skeleton(model, &world.environment),
                ViewMode::Blood => draw_blood(model, &world.environment),
                ViewMode::Respiratory => {
                    organs::draw_lungs(model, genome, &world.environment);
                    organs::draw_translucent_body(model, &world.environment);
                }
                ViewMode::Digestive => {
                    organs::draw_digestive(model, &world.environment);
                    organs::draw_translucent_body(model, &world.environment);
                }
                ViewMode::Nervous => {
                    nervous::draw_system(model, &world.environment);
                    organs::draw_translucent_body(model, &world.environment);
                }
            }
        } else {
            draw_skin(model, genome, &world.environment);
        }
        unsafe {
            get_internal_gl().quad_gl.pop_model_matrix();
        }
    }

    if world.predator.active {
        draw_predator(world.predator.position, world.environment.day);
    }

    // Proies et œufs ont leur propre position dans le plan du sol.
    for prey in &world.prey {
        let radius = if prey.kind == crate::ecosystem::PreyKind::Worm { 0.10 } else { 0.075 };
        ellipsoid(vec3(prey.position.x, 0.13, prey.position.y), vec3(radius * 1.6, radius, radius), prey.kind.color());
    }
    for egg in &world.eggs {
        ellipsoid(vec3(egg.position.x, 0.16, egg.position.y), vec3(0.18, 0.12, 0.14), Color::new(0.93, 0.83, 0.55, 1.0));
    }
}

/// Indicateurs en coordonnées écran, dessinés après le retour à la caméra UI.
pub fn draw_population_indicators(world: &Ecosystem, camera: &Camera3D, viewport: Rect) {
    for agent in &world.agents {
        let anchor = agent.model.position + vec3(0.0, 1.58, 0.0);
        let point = world_to_screen(camera, anchor, viewport);
        if point.x < viewport.x + 12.0 || point.x > viewport.x + viewport.w - 12.0
            || point.y < viewport.y + 8.0 || point.y > viewport.y + viewport.h - 18.0
        {
            continue;
        }
        draw_rectangle(point.x - 18.0, point.y, 36.0, 5.0, Color::new(0.08, 0.10, 0.08, 0.82));
        let energy_color = if agent.energy > 55.0 {
            Color::new(0.24, 0.72, 0.38, 1.0)
        } else if agent.energy > 25.0 {
            Color::new(0.89, 0.65, 0.20, 1.0)
        } else {
            Color::new(0.80, 0.23, 0.20, 1.0)
        };
        draw_rectangle(point.x - 18.0, point.y, 36.0 * (agent.energy / 100.0), 5.0, energy_color);
        draw_text(
            &format!("{} G{}", agent.activity.symbol(), agent.generation),
            point.x - 19.0,
            point.y - 5.0,
            14.0,
            WHITE,
        );
        if agent.id == world.selected_id {
            draw_circle_lines(point.x, point.y + 14.0, 22.0, 1.5, Color::new(0.79, 0.39, 0.26, 1.0));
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

    // La peau caudale épouse maintenant les segments Rapier synchronisés ;
    // plus d'oscillation graphique indépendante du squelette physique.
    let tail_bones: Vec<_> = model.bones.iter()
        .filter(|bone| bone.name.starts_with("Queue "))
        .collect();
    let tail_count = tail_bones.len().max(1) as f32;
    for (index, bone) in tail_bones.iter().enumerate() {
        let axis = bone.end - bone.start;
        let length = axis.length();
        let angle = axis.y.atan2(axis.x);
        let center = (bone.start + bone.end) * 0.5;
        let progress = (index as f32 + 0.5) / tail_count;
        let radius = (bone.radius * 8.2).max(0.035)
            * phenotype.body_thickness;
        let half_length = (length * 0.72 + radius * 0.35).max(0.075);
        draw_oriented_ellipsoid(
            center,
            vec3(half_length, radius, radius * 0.90),
            angle,
            skin,
        );
        // Une petite superposition régulière masque les joints entre segments.
        let dorsal = center + vec3(0.0, radius * 0.20, 0.0);
        if index + 1 < tail_bones.len() {
            ellipsoid(
                dorsal,
                vec3(half_length * 0.52, radius * 0.78, radius * 0.72),
                skin,
            );
        }
        let _ = progress;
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
        let x = -0.55 + t * 1.48 * phenotype.body_size;
        for side in [-1.0_f32, 1.0] {
            let z = side * (0.17 + 0.025 * (t * 5.0).sin());
            let u = (x - 0.05) / 1.02;
            let w = z / (0.39 * k);
            let y = 0.91 + 0.36 * k * (1.0 - u * u - w * w).max(0.0).sqrt();
            ellipsoid(vec3(x, y, z), vec3(0.065, 0.024, 0.052), spots);
        }
    }

    for side in [-1.0_f32, 1.0] {
        let eye = vec3(-1.24, 1.12, side * 0.235);
        let eye_open = (1.0 - model.blink * 0.96).max(0.04);
        ellipsoid(eye, vec3(0.085, 0.085 * eye_open, 0.045), shade(Color::new(0.42, 0.62, 0.30, 1.0), factor));
        ellipsoid(vec3(-1.24, 1.12, side * 0.272), vec3(0.052, 0.052 * eye_open, 0.025), Color::new(0.02, 0.025, 0.018, 1.0));
        if model.blink > 0.08 {
            ellipsoid(vec3(-1.24, 1.135 - model.blink * 0.025, side * 0.245), vec3(0.092, 0.075 * model.blink, 0.052), skin);
        }
    }
    if model.swimming {
        draw_aquatic_tail_fold(phenotype.tail_len);
    }
}

fn draw_oriented_ellipsoid(center: Vec3, radii: Vec3, angle: f32, color: Color) {
    unsafe {
        get_internal_gl().quad_gl.push_model_matrix(
            Mat4::from_translation(center) * Mat4::from_rotation_z(angle),
        );
    }
    ellipsoid(Vec3::ZERO, radii, color);
    unsafe {
        get_internal_gl().quad_gl.pop_model_matrix();
    }
}

fn draw_aquatic_tail_fold(tail_len: f32) {
    let tail = tail_len.clamp(0.65, 1.45);
    let start = 1.02;
    let end = start + 1.62 * tail;
    // Une nageoire caudale est dorsale/ventrale et se rétrécit vers le bout :
    // la pointe est orientée dans le sens de la queue (+X local).
    let points = [
        vec3(start, 0.91, -0.012),
        vec3(start + 0.42 * tail, 1.015, -0.012),
        vec3(end, 0.91, -0.012),
        vec3(start + 0.42 * tail, 0.805, -0.012),
        vec3(start, 0.91, 0.012),
        vec3(start + 0.42 * tail, 1.015, 0.012),
        vec3(end, 0.91, 0.012),
        vec3(start + 0.42 * tail, 0.805, 0.012),
    ];
    let color = Color::new(0.28, 0.52, 0.34, 0.48);
    let mut vertices = Vec::with_capacity(points.len());
    for point in points {
        vertices.push(Vertex::new2(point, vec2(point.x / end, point.y), color));
    }
    let indices = vec![0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6];
    draw_mesh(&Mesh { vertices, indices, texture: None });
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

    // Le cœur à deux oreillettes et un ventricule est fourni par organs.rs.
    organs::draw_heart(model, env);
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
    organs::draw_translucent_body(model, env);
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
