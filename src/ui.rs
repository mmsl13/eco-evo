use macroquad::prelude::*;
use crate::genome::Genome;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode { Skin, Skeleton, Blood, Organs }

pub struct UiAction {
    pub mutate: bool,
    pub crossover: bool,
    pub toggle_day: bool,
}

pub fn mouse_over_ui() -> bool {
    let (x, y) = mouse_position();
    let guide_area = x <= 326.0 && y >= screen_height() - 214.0 && y <= screen_height() - 58.0;
    let camera_hint = x <= 530.0 && y >= screen_height() - 54.0;
    x >= screen_width() - 270.0 || (y <= 52.0 && x <= 660.0) || guide_area || camera_hint
}

pub fn draw_ui(view: &mut ViewMode, genome: &Genome, generation: u64, species: &str, clock: f32, is_day: bool) -> UiAction {
    set_default_camera();
    let mut action = UiAction { mutate: false, crossover: false, toggle_day: false };
    if is_key_pressed(KeyCode::Key1) { *view = ViewMode::Skin; }
    if is_key_pressed(KeyCode::Key2) { *view = ViewMode::Skeleton; }
    if is_key_pressed(KeyCode::Key3) { *view = ViewMode::Blood; }
    if is_key_pressed(KeyCode::Key4) { *view = ViewMode::Organs; }
    if is_key_pressed(KeyCode::N) { action.toggle_day = true; }
    if is_key_pressed(KeyCode::M) { action.mutate = true; }
    if is_key_pressed(KeyCode::C) { action.crossover = true; }

    let (mx, my) = mouse_position();
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let buttons = [
        ("1  PEAU", ViewMode::Skin),
        ("2  SQUELETTE", ViewMode::Skeleton),
        ("3  SANG", ViewMode::Blood),
        ("4  ORGANES", ViewMode::Organs),
    ];
    for (i, (label, mode)) in buttons.iter().enumerate() {
        let rect = Rect::new(14.0 + i as f32 * 128.0, 12.0, 118.0, 31.0);
        draw_button(rect, label, *view == *mode, mx, my);
        if clicked && rect.contains(vec2(mx, my)) { *view = *mode; }
    }
    let night = Rect::new(530.0, 12.0, 112.0, 31.0);
    draw_button(night, if is_day { "N  JOUR" } else { "N  NUIT" }, false, mx, my);
    if clicked && night.contains(vec2(mx, my)) { action.toggle_day = true; }

    let panel_x = screen_width() - 258.0;
    draw_rectangle(panel_x, 58.0, 246.0, 438.0, Color::new(0.035, 0.075, 0.075, 0.94));
    draw_rectangle_lines(panel_x, 58.0, 246.0, 438.0, 1.5, Color::new(0.28, 0.62, 0.48, 1.0));
    draw_text("ADN & GENOME", panel_x + 14.0, 83.0, 22.0, Color::new(0.65, 0.93, 0.79, 1.0));
    draw_text(species, panel_x + 14.0, 102.0, 14.0, LIGHTGRAY);
    draw_dna_helix(panel_x + 20.0, 116.0, clock);
    draw_line(panel_x + 12.0, 222.0, panel_x + 234.0, 222.0, 1.0, Color::new(0.22, 0.40, 0.36, 1.0));

    let rows = [
        format!("Femur          {:.3}", genome.femur_len),
        format!("Tibia          {:.3}", genome.shin_len),
        format!("Force          {:.3}", genome.muscle_force),
        format!("Pigment vert   {:.3}", genome.skin_green),
        format!("Permeabilite   {:.3}", genome.skin_perm),
        format!("Taches         {:.1}", genome.spots),
        format!("Epaisseur      {:.3}", genome.body_thickness),
    ];
    for (i, line) in rows.iter().enumerate() {
        draw_text(line, panel_x + 15.0, 245.0 + i as f32 * 21.0, 16.0, Color::new(0.88, 0.91, 0.85, 1.0));
    }
    let mutate = Rect::new(panel_x + 13.0, 394.0, 220.0, 36.0);
    draw_button(mutate, "M  MUTER ADN", false, mx, my);
    if clicked && mutate.contains(vec2(mx, my)) { action.mutate = true; }
    let cross = Rect::new(panel_x + 13.0, 438.0, 220.0, 32.0);
    draw_button(cross, "C  CROISER AVEC ADN BASAL", false, mx, my);
    if clicked && cross.contains(vec2(mx, my)) { action.crossover = true; }
    draw_text(&format!("Generation : {generation}"), panel_x + 14.0, 494.0, 17.0, YELLOW);

    draw_rectangle(12.0, screen_height() - 52.0, 510.0, 38.0, Color::new(0.035, 0.055, 0.06, 0.78));
    draw_text("CAMERA  Clic gauche : orbite 360°  |  Molette : zoom  |  Clic droit / R : recentrer", 22.0, screen_height() - 28.0, 15.0, WHITE);
    draw_text("N : jour/nuit   M : mutation   C : croisement   1-4 : couches", 22.0, screen_height() - 9.0, 13.0, Color::new(0.74, 0.83, 0.78, 1.0));

    // Guide fixe, redessiné à chaque frame : une mutation ne le masque jamais.
    draw_quick_guide();
    action
}

fn draw_button(rect: Rect, label: &str, active: bool, mouse_x: f32, mouse_y: f32) {
    let hovered = rect.contains(vec2(mouse_x, mouse_y));
    let color = if active { Color::new(0.12, 0.39, 0.28, 1.0) }
        else if hovered { Color::new(0.18, 0.28, 0.27, 1.0) }
        else { Color::new(0.075, 0.13, 0.14, 0.96) };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, Color::new(0.42, 0.67, 0.55, 1.0));
    let size = measure_text(label, None, 15, 1.0);
    draw_text(label, rect.x + (rect.w - size.width) * 0.5, rect.y + 21.0, 15.0, WHITE);
}

fn draw_dna_helix(x: f32, y: f32, time: f32) {
    let left = Color::new(0.28, 0.79, 0.72, 1.0);
    let right = Color::new(0.78, 0.57, 0.30, 1.0);
    let mut previous_a: Option<Vec2> = None;
    let mut previous_b: Option<Vec2> = None;
    for i in 0..22 {
        let t = i as f32 * 0.28 + time * 1.8;
        let py = y + i as f32 * 4.2;
        let a = vec2(x + 24.0 + t.sin() * 17.0, py);
        let b = vec2(x + 68.0 - t.sin() * 17.0, py);
        if let Some(prev) = previous_a { draw_line(prev.x, prev.y, a.x, a.y, 2.2, left); }
        if let Some(prev) = previous_b { draw_line(prev.x, prev.y, b.x, b.y, 2.2, right); }
        if i % 2 == 0 { draw_line(a.x, a.y, b.x, b.y, 1.1, Color::new(0.75, 0.80, 0.70, 0.75)); }
        draw_circle(a.x, a.y, 2.5, left);
        draw_circle(b.x, b.y, 2.5, right);
        previous_a = Some(a);
        previous_b = Some(b);
    }
}

fn draw_quick_guide() {
    let x = 12.0;
    let y = screen_height() - 210.0;
    let width = 300.0;
    let height = 140.0;
    let panel = Color::new(0.025, 0.055, 0.055, 0.92);
    let border = Color::new(0.28, 0.62, 0.48, 0.95);
    draw_rectangle(x, y, width, height, panel);
    draw_rectangle_lines(x, y, width, height, 1.4, border);
    draw_text("GUIDE RAPIDE", x + 13.0, y + 23.0, 18.0, Color::new(0.65, 0.93, 0.79, 1.0));
    draw_text("1-4  Anatomie : peau, squelette, sang, organes", x + 13.0, y + 46.0, 13.0, WHITE);
    draw_text("N    Basculer entre le jour et la nuit", x + 13.0, y + 65.0, 13.0, WHITE);
    draw_text("M    Muter l'ADN et creer une generation", x + 13.0, y + 84.0, 13.0, WHITE);
    draw_text("C    Croiser avec le genome basal", x + 13.0, y + 103.0, 13.0, WHITE);
    draw_text("Souris : orbite / zoom    R : recentrer", x + 13.0, y + 124.0, 13.0, LIGHTGRAY);
}
