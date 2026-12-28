use macroquad::prelude::*;
use crate::ecosystem::Environment;

const GROUND_Y: f32 = -0.08;
const LAKE_CENTER: Vec3 = Vec3::new(6.0, GROUND_Y, -18.0);
const LIGHT: Vec3 = Vec3::new(-0.45, 0.82, 0.36);

/// Géométrie du biotope construite une seule fois puis réutilisée à chaque frame.
pub struct Scenery {
    sky_day: Mesh,
    sky_night: Mesh,
    ground_day: Mesh,
    ground_night: Mesh,
    shore_day: Mesh,
    shore_night: Mesh,
    water_day: Mesh,
    water_night: Mesh,
    plants_day: Mesh,
    plants_night: Mesh,
    forest_day: Mesh,
    forest_night: Mesh,
}

impl Scenery {
    pub fn new() -> Self {
        let light = LIGHT.normalize();
        let sky_day = build_sky(
            Color::new(0.91, 0.95, 0.94, 1.0),
            Color::new(0.32, 0.61, 0.82, 1.0),
        );
        let sky_night = build_sky(
            Color::new(0.13, 0.20, 0.29, 1.0),
            Color::new(0.025, 0.045, 0.095, 1.0),
        );
        let ground_day = build_ground(Color::new(0.22, 0.34, 0.19, 1.0), light);
        let ground_night = build_ground(Color::new(0.045, 0.085, 0.10, 1.0), light);
        let shore_day = build_shore(Color::new(0.62, 0.55, 0.37, 1.0), light);
        let shore_night = build_shore(Color::new(0.20, 0.24, 0.25, 1.0), light);
        let water_day = build_water(Color::new(0.055, 0.34, 0.50, 1.0), light);
        let water_night = build_water(Color::new(0.018, 0.095, 0.17, 1.0), light);
        let plants_day = build_lake_plants(
            Color::new(0.19, 0.40, 0.17, 1.0),
            Color::new(0.26, 0.53, 0.24, 1.0),
            light,
        );
        let plants_night = build_lake_plants(
            Color::new(0.055, 0.17, 0.11, 1.0),
            Color::new(0.09, 0.25, 0.14, 1.0),
            light,
        );
        let forest_day = build_forest(false, light);
        let forest_night = build_forest(true, light);

        Self {
            sky_day, sky_night, ground_day, ground_night, shore_day, shore_night,
            water_day, water_night, plants_day, plants_night, forest_day, forest_night,
        }
    }

    /// Dessine les maillages conservés. Seules les fines ondulations du lac sont animées.
    pub fn draw(&self, env: &Environment, camera_position: Vec3) {
        let day = env.day;
        unsafe {
            get_internal_gl().quad_gl.push_model_matrix(Mat4::from_translation(camera_position));
        }
        draw_mesh(if day { &self.sky_day } else { &self.sky_night });
        unsafe { get_internal_gl().quad_gl.pop_model_matrix(); }

        draw_mesh(if day { &self.ground_day } else { &self.ground_night });
        draw_mesh(if day { &self.shore_day } else { &self.shore_night });
        draw_mesh(if day { &self.water_day } else { &self.water_night });
        draw_ripples(env);
        draw_mesh(if day { &self.plants_day } else { &self.plants_night });
        draw_mesh(if day { &self.forest_day } else { &self.forest_night });
    }
}

fn build_sky(horizon: Color, zenith: Color) -> Mesh {
    const RINGS: usize = 18;
    const SLICES: usize = 36;
    const RADIUS: f32 = 120.0;
    let mut vertices = Vec::with_capacity((RINGS + 1) * (SLICES + 1));
    let mut indices = Vec::with_capacity(RINGS * SLICES * 6);
    for ring in 0..=RINGS {
        let theta = std::f32::consts::PI * ring as f32 / RINGS as f32;
        for slice in 0..=SLICES {
            let phi = std::f32::consts::TAU * slice as f32 / SLICES as f32;
            let unit = vec3(theta.sin() * phi.cos(), theta.cos(), theta.sin() * phi.sin());
            let t = ((unit.y + 0.08) / 0.92).clamp(0.0, 1.0).powf(0.72);
            vertices.push(Vertex::new2(
                unit * RADIUS,
                vec2(slice as f32 / SLICES as f32, ring as f32 / RINGS as f32),
                mix_color(horizon, zenith, t),
            ));
        }
    }
    for ring in 0..RINGS {
        for slice in 0..SLICES {
            let a = (ring * (SLICES + 1) + slice) as u16;
            let b = a + (SLICES + 1) as u16;
            indices.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    mesh(vertices, indices)
}

fn build_ground(color: Color, light: Vec3) -> Mesh {
    let half = 62.0;
    let corners = [
        vec3(-half, GROUND_Y - 0.03, -half),
        vec3(half, GROUND_Y - 0.03, -half),
        vec3(half, GROUND_Y - 0.03, half),
        vec3(-half, GROUND_Y - 0.03, half),
    ];
    let mut vertices = Vec::with_capacity(4);
    for (i, p) in corners.into_iter().enumerate() {
        let variation = if i % 2 == 0 { 0.98 } else { 1.0 };
        vertices.push(Vertex::new2(
            p,
            vec2((i == 1 || i == 2) as u8 as f32, (i >= 2) as u8 as f32),
            lit(color, light, Vec3::Y, variation),
        ));
    }
    mesh(vertices, vec![0, 2, 1, 0, 3, 2])
}

fn build_shore(color: Color, light: Vec3) -> Mesh {
    const SEGMENTS: usize = 112;
    let mut vertices = Vec::with_capacity(SEGMENTS * 2);
    let mut indices = Vec::with_capacity(SEGMENTS * 6);
    for i in 0..SEGMENTS {
        let angle = std::f32::consts::TAU * i as f32 / SEGMENTS as f32;
        let wobble = 1.0 + 0.025 * (angle * 5.0).sin() + 0.014 * (angle * 11.0 + 0.7).cos();
        for (rx, rz, v) in [(20.1, 12.4, 0.0), (18.0, 10.85, 1.0)] {
            let p = LAKE_CENTER + vec3(rx * wobble * angle.cos(), 0.008, rz * wobble * angle.sin());
            let variation = 0.90 + 0.10 * (angle * 3.0).sin().abs();
            vertices.push(Vertex::new2(p, vec2(i as f32 / SEGMENTS as f32, v), lit(color, light, Vec3::Y, variation)));
        }
    }
    for i in 0..SEGMENTS {
        let a = (i * 2) as u16;
        let b = ((i * 2 + 2) % (SEGMENTS * 2)) as u16;
        indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
    }
    mesh(vertices, indices)
}

fn build_water(color: Color, light: Vec3) -> Mesh {
    const RINGS: usize = 6;
    const SLICES: usize = 112;
    let mut vertices = Vec::with_capacity(1 + RINGS * SLICES);
    let mut indices = Vec::with_capacity((RINGS - 1) * SLICES * 6 + SLICES * 3);
    vertices.push(Vertex::new2(
        vec3(LAKE_CENTER.x, GROUND_Y + 0.019, LAKE_CENTER.z),
        vec2(0.5, 0.5),
        lit(color, light, Vec3::Y, 1.0),
    ));
    for ring in 1..=RINGS {
        let radius = ring as f32 / RINGS as f32;
        for slice in 0..SLICES {
            let angle = std::f32::consts::TAU * slice as f32 / SLICES as f32;
            let wobble = 1.0 + 0.012 * (angle * 7.0 + radius * 2.4).sin();
            let x = radius * 18.0 * wobble * angle.cos();
            let z = radius * 10.85 * wobble * angle.sin();
            let y = GROUND_Y + 0.019 + 0.0025 * (angle * 8.0 + radius * 9.0).sin();
            let highlight = 0.88 + 0.12 * (angle * 4.0 + radius * 12.0).cos().abs();
            vertices.push(Vertex::new2(
                vec3(LAKE_CENTER.x + x, y, LAKE_CENTER.z + z),
                vec2(0.5 + x / 36.0, 0.5 + z / 22.0),
                lit(color, light, Vec3::Y, highlight),
            ));
        }
    }
    for slice in 0..SLICES {
        let a = 1 + slice as u16;
        let b = 1 + ((slice + 1) % SLICES) as u16;
        indices.extend_from_slice(&[0, a, b]);
    }
    for ring in 0..RINGS - 1 {
        let start = 1 + ring * SLICES;
        let next = start + SLICES;
        for slice in 0..SLICES {
            let a = (start + slice) as u16;
            let b = (start + (slice + 1) % SLICES) as u16;
            let c = (next + slice) as u16;
            let d = (next + (slice + 1) % SLICES) as u16;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    mesh(vertices, indices)
}

fn build_lake_plants(reed_color: Color, leaf_color: Color, light: Vec3) -> Mesh {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for i in 0..40 {
        let angle = std::f32::consts::TAU * i as f32 / 40.0;
        let wobble = 1.0 + 0.025 * (angle * 5.0).sin() + 0.014 * (angle * 11.0 + 0.7).cos();
        let x = LAKE_CENTER.x + 19.45 * wobble * angle.cos();
        let z = LAKE_CENTER.z + 11.65 * wobble * angle.sin();
        for stalk in 0..3 {
            let spread = stalk as f32 - 1.0;
            let base = vec3(x + spread * 0.12, GROUND_Y + 0.01, z - spread * 0.10);
            let height = 0.75 + ((i * 7 + stalk * 5) % 12) as f32 * 0.075;
            let tip = base + vec3(spread * 0.16, height, -spread * 0.08);
            append_cylinder(&mut vertices, &mut indices, base, tip, 0.025, 0.014, reed_color, light);
            append_ellipsoid(&mut vertices, &mut indices, tip + vec3(0.0, 0.13, 0.0), vec3(0.035, 0.12, 0.035), shade(reed_color, 0.72), light);
        }
    }
    for (i, (dx, dz, radius)) in [
        (-8.0, -3.2, 0.72), (-4.2, 2.1, 0.55), (1.0, -5.8, 0.80),
        (5.8, 3.5, 0.62), (10.4, -1.5, 0.78), (-1.0, 6.1, 0.58),
        (13.0, 4.3, 0.50), (-12.0, 1.0, 0.62), (7.5, -6.5, 0.55),
    ].into_iter().enumerate() {
        append_leaf(
            &mut vertices,
            &mut indices,
            vec3(LAKE_CENTER.x + dx, GROUND_Y + 0.035 + i as f32 * 0.0004, LAKE_CENTER.z + dz),
            radius,
            leaf_color,
            light,
        );
    }
    mesh(vertices, indices)
}

fn build_forest(night: bool, light: Vec3) -> Mesh {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let rows = [(24.0, 22usize), (33.0, 26usize), (45.0, 32usize)];
    for (row, (radius, count)) in rows.into_iter().enumerate() {
        for i in 0..count {
            let angle = std::f32::consts::TAU * (i as f32 + row as f32 * 0.37) / count as f32;
            let x = radius * angle.cos();
            let z = radius * angle.sin();
            if x.abs() < 14.0 && z.abs() < 14.0 { continue; }
            let lake_dx = (x - LAKE_CENTER.x) / 20.8;
            let lake_dz = (z - LAKE_CENTER.z) / 13.0;
            if lake_dx * lake_dx + lake_dz * lake_dz < 1.20 { continue; }

            let height = 6.0 + ((i * 7 + row * 11) % 13) as f32 * 0.48;
            let base = vec3(x, GROUND_Y, z);
            let trunk_top = base + vec3(0.0, height * 0.42, 0.0);
            let leaf = if row == 2 {
                if night { Color::new(0.24, 0.34, 0.39, 1.0) } else { Color::new(0.64, 0.76, 0.67, 1.0) }
            } else if night {
                Color::new(0.055 + row as f32 * 0.018, 0.15 + row as f32 * 0.025, 0.095 + row as f32 * 0.025, 1.0)
            } else {
                Color::new(0.10 + row as f32 * 0.035, 0.30 + row as f32 * 0.035, 0.14 + row as f32 * 0.025, 1.0)
            };
            let bark = if night { Color::new(0.15, 0.12, 0.10, 1.0) } else { Color::new(0.39, 0.28, 0.18, 1.0) };
            append_cylinder(&mut vertices, &mut indices, base, trunk_top, 0.20, 0.12, bark, light);
            append_cone(&mut vertices, &mut indices, base + vec3(0.0, height * 0.30, 0.0), height * 0.42, height * 0.31, leaf, light);
            append_cone(&mut vertices, &mut indices, base + vec3(0.0, height * 0.49, 0.0), height * 0.37, height * 0.245, shade(leaf, 1.08), light);
            append_cone(&mut vertices, &mut indices, base + vec3(0.0, height * 0.66, 0.0), height * 0.34, height * 0.17, shade(leaf, 0.88), light);
        }
    }
    mesh(vertices, indices)
}

fn append_leaf(vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>, center: Vec3, radius: f32, color: Color, light: Vec3) {
    const SLICES: usize = 18;
    let start = vertices.len() as u16;
    vertices.push(Vertex::new2(center, vec2(0.5, 0.5), lit(color, light, Vec3::Y, 1.0)));
    for i in 0..=SLICES {
        let angle = std::f32::consts::TAU * i as f32 / SLICES as f32;
        let p = center + vec3(radius * angle.cos(), 0.0, radius * 0.58 * angle.sin());
        let variation = 0.82 + 0.18 * angle.sin().abs();
        vertices.push(Vertex::new2(p, vec2(0.5 + 0.5 * angle.cos(), 0.5 + 0.5 * angle.sin()), lit(color, light, Vec3::Y, variation)));
    }
    for i in 0..SLICES {
        indices.extend_from_slice(&[start, start + i as u16 + 1, start + i as u16 + 2]);
    }
    append_cylinder(vertices, indices, center, center + vec3(0.0, 0.11, 0.0), 0.018, 0.01, shade(color, 0.72), light);
}

fn append_cylinder(vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>, start: Vec3, end: Vec3, radius_start: f32, radius_end: f32, color: Color, light: Vec3) {
    const SIDES: usize = 8;
    let axis = end - start;
    let tangent = axis.normalize_or_zero();
    let reference = if tangent.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let right = tangent.cross(reference).normalize_or_zero();
    let forward = tangent.cross(right).normalize_or_zero();
    let base = vertices.len() as u16;
    for ring in 0..=1 {
        let center = if ring == 0 { start } else { end };
        let radius = if ring == 0 { radius_start } else { radius_end };
        for side in 0..=SIDES {
            let angle = std::f32::consts::TAU * side as f32 / SIDES as f32;
            let normal = right * angle.cos() + forward * angle.sin();
            vertices.push(Vertex::new2(
                center + normal * radius,
                vec2(side as f32 / SIDES as f32, ring as f32),
                lit(color, light, normal, 0.92 + 0.08 * ring as f32),
            ));
        }
    }
    for side in 0..SIDES {
        let a = base + side as u16;
        let b = a + (SIDES + 1) as u16;
        indices.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
    }
}

fn append_cone(vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>, base_center: Vec3, height: f32, radius: f32, color: Color, light: Vec3) {
    const SIDES: usize = 10;
    let start = vertices.len() as u16;
    let top = base_center + vec3(0.0, height, 0.0);
    for i in 0..SIDES {
        let angle = std::f32::consts::TAU * i as f32 / SIDES as f32;
        let p = base_center + vec3(radius * angle.cos(), 0.0, radius * angle.sin());
        let normal = vec3(angle.cos(), 0.55, angle.sin()).normalize();
        vertices.push(Vertex::new2(p, vec2(i as f32 / SIDES as f32, 1.0), lit(color, light, normal, 0.90)));
    }
    vertices.push(Vertex::new2(top, vec2(0.5, 0.0), lit(shade(color, 1.14), light, Vec3::Y, 1.0)));
    let apex = start + SIDES as u16;
    for i in 0..SIDES {
        indices.extend_from_slice(&[start + i as u16, start + ((i + 1) % SIDES) as u16, apex]);
    }
}

fn append_ellipsoid(vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>, center: Vec3, radii: Vec3, color: Color, light: Vec3) {
    const RINGS: usize = 6;
    const SLICES: usize = 9;
    let start = vertices.len() as u16;
    for ring in 0..=RINGS {
        let theta = std::f32::consts::PI * ring as f32 / RINGS as f32;
        for slice in 0..=SLICES {
            let phi = std::f32::consts::TAU * slice as f32 / SLICES as f32;
            let unit = vec3(theta.sin() * phi.cos(), theta.cos(), theta.sin() * phi.sin());
            vertices.push(Vertex::new2(center + unit * radii, vec2(slice as f32 / SLICES as f32, ring as f32 / RINGS as f32), lit(color, light, unit, 1.0)));
        }
    }
    for ring in 0..RINGS {
        for slice in 0..SLICES {
            let a = start + (ring * (SLICES + 1) + slice) as u16;
            let b = a + (SLICES + 1) as u16;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
}

fn draw_ripples(env: &Environment) {
    let base = if env.day {
        Color::new(0.55, 0.81, 0.87, 0.52)
    } else {
        Color::new(0.27, 0.49, 0.61, 0.62)
    };
    let ambient = mix_color(base, env.detail_color(), 0.06);
    let color = mix_color(ambient, env.ground_color(), 0.025);
    let gravity_speed = (env.gravity / 9.81).clamp(0.5, 1.5);
    let wave_speed = 0.35 * gravity_speed * (0.85 + env.humidity * 0.18);
    let y = env.ground_level + 0.027;
    let light = env.light_direction().normalize();
    let alpha = (0.35 + env.humidity * 0.30) * (0.85 + light.y.abs() * 0.15);
    let ripple_color = Color::new(color.r, color.g, color.b, alpha.clamp(0.0, 0.8));

    for ripple in 0..9 {
        let phase = env.elapsed * wave_speed + ripple as f32 * 0.73;
        let radius_x = 0.35 + phase.rem_euclid(1.0) * 1.1;
        let radius_z = radius_x * 0.52;
        let cx = LAKE_CENTER.x - 6.0 + (ripple % 3) as f32 * 5.2;
        let cz = LAKE_CENTER.z - 4.0 + (ripple / 3) as f32 * 3.4;
        for segment in 0..24 {
            let a0 = std::f32::consts::TAU * segment as f32 / 24.0;
            let a1 = std::f32::consts::TAU * (segment + 1) as f32 / 24.0;
            draw_line_3d(
                vec3(cx + radius_x * a0.cos(), y, cz + radius_z * a0.sin()),
                vec3(cx + radius_x * a1.cos(), y, cz + radius_z * a1.sin()),
                ripple_color,
            );
        }
    }
}

fn mesh(vertices: Vec<Vertex>, indices: Vec<u16>) -> Mesh {
    debug_assert!(vertices.len() <= u16::MAX as usize);
    debug_assert!(indices.iter().all(|index| (*index as usize) < vertices.len()));
    Mesh { vertices, indices, texture: None }
}

fn lit(base: Color, light: Vec3, normal: Vec3, variation: f32) -> Color {
    let brightness = (0.72 + 0.28 * normal.dot(light).max(0.0)) * variation;
    Color::new(
        (base.r * brightness).clamp(0.0, 1.0),
        (base.g * brightness).clamp(0.0, 1.0),
        (base.b * brightness).clamp(0.0, 1.0),
        base.a,
    )
}

fn shade(color: Color, factor: f32) -> Color {
    Color::new(color.r * factor, color.g * factor, color.b * factor, color.a)
}

fn mix_color(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        1.0,
    )
}
