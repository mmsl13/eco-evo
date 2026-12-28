use macroquad::prelude::*;

use crate::{
    anatomy::Salamander3D,
    ecosystem::Environment,
    genome::Genome,
    ui::{InteractionMode, UiAction, ViewMode},
};

/// Menu permanent dessine dans le repere ecran 2D standard, apres la scene 3D.
pub fn draw_menu(
    view: &mut ViewMode,
    tool: &mut InteractionMode,
    genome: &Genome,
    model: &Salamander3D,
    env: &Environment,
    generation: u64,
    clock: f32,
    selected: bool,
    dragging: bool,
) -> UiAction {
    // La camera 2D par defaut de Macroquad utilise les coordonnees ecran
    // (origine en haut a gauche). from_display_rect inversait le texte verticalement.
    set_default_camera();

    let mut action = UiAction {
        mutate: false,
        crossover: false,
        toggle_day: false,
    };

    handle_shortcuts(view, tool, &mut action);

    let viewport = crate::ui::scene_viewport();
    draw_workspace(viewport, model, dragging);
    draw_sidebar(
        view,
        tool,
        genome,
        model,
        env,
        generation,
        clock,
        selected,
        &mut action,
    );
    draw_footer(viewport, *tool, selected, dragging);

    // Laisse la suite de la boucle dans le repère écran normal.
    set_default_camera();
    action
}

fn handle_shortcuts(view: &mut ViewMode, tool: &mut InteractionMode, action: &mut UiAction) {
    if is_key_pressed(KeyCode::Q) { *tool = InteractionMode::Camera; }
    if is_key_pressed(KeyCode::G) { *tool = InteractionMode::Grab; }
    if is_key_pressed(KeyCode::I) { *tool = InteractionMode::Inspect; }
    if is_key_pressed(KeyCode::Key1) { *view = ViewMode::Skin; }
    if is_key_pressed(KeyCode::Key2) { *view = ViewMode::Skeleton; }
    if is_key_pressed(KeyCode::Key3) { *view = ViewMode::Blood; }
    if is_key_pressed(KeyCode::Key4) { *view = ViewMode::Respiratory; }
    if is_key_pressed(KeyCode::Key5) { *view = ViewMode::Digestive; }
    if is_key_pressed(KeyCode::N) { action.toggle_day = true; }
    if is_key_pressed(KeyCode::M) { action.mutate = true; }
    if is_key_pressed(KeyCode::C) { action.crossover = true; }
}

fn draw_workspace(viewport: Rect, model: &Salamander3D, dragging: bool) {
    draw_rectangle(0.0, 0.0, screen_width(), 70.0, Color::new(0.045, 0.075, 0.078, 1.0));
    draw_line(0.0, 70.0, screen_width(), 70.0, 1.0, Color::new(0.16, 0.31, 0.28, 1.0));
    draw_text("ECO-EVO", 26.0, 31.0, 25.0, Color::new(0.63, 0.91, 0.75, 1.0));
    draw_text("LABORATOIRE D'ANATOMIE / SALAMANDRE", 146.0, 29.0, 15.0, LIGHTGRAY);
    draw_text("EXPLORATION 3D", screen_width() - 170.0, 29.0, 14.0, Color::new(0.64, 0.79, 0.75, 1.0));

    draw_rectangle_lines(
        viewport.x - 3.0,
        viewport.y - 3.0,
        viewport.w + 6.0,
        viewport.h + 6.0,
        2.0,
        Color::new(0.36, 0.62, 0.51, 1.0),
    );
    draw_rectangle(
        viewport.x + 12.0,
        viewport.y + 12.0,
        172.0,
        28.0,
        Color::new(0.025, 0.06, 0.06, 0.82),
    );
    draw_text(
        "SPECIMEN EN DIRECT",
        viewport.x + 23.0,
        viewport.y + 31.0,
        13.0,
        Color::new(0.72, 0.89, 0.78, 1.0),
    );

    let status = if dragging {
        "DEPLACEMENT EN COURS"
    } else if model.position.length() > 0.02 {
        "SPECIMEN REPOSITIONNE"
    } else {
        "ENVIRONNEMENT ACTIF"
    };
    let status_color = if dragging {
        Color::new(1.0, 0.82, 0.45, 1.0)
    } else {
        Color::new(0.94, 0.97, 0.93, 1.0)
    };
    let status_width = measure_text(status, None, 13, 1.0).width;
    let status_x = viewport.x + viewport.w - status_width - 20.0;
    draw_rectangle(
        status_x - 7.0,
        viewport.y + 12.0,
        status_width + 14.0,
        26.0,
        Color::new(0.015, 0.035, 0.035, 0.86),
    );
    draw_text(status, status_x, viewport.y + 31.0, 13.0, status_color);
}

fn draw_sidebar(
    view: &mut ViewMode,
    tool: &mut InteractionMode,
    genome: &Genome,
    model: &Salamander3D,
    env: &Environment,
    generation: u64,
    clock: f32,
    selected: bool,
    action: &mut UiAction,
) {
    let x = screen_width() - 330.0;
    let y = 88.0;
    let width = 306.0;
    let height = (screen_height() - 112.0).max(620.0);

    draw_rectangle(x, y, width, height, Color::new(0.045, 0.075, 0.078, 0.98));
    draw_rectangle_lines(x, y, width, height, 1.5, Color::new(0.23, 0.43, 0.37, 1.0));
    draw_text("MENU / EXPLORATION", x + 17.0, y + 29.0, 18.0, Color::new(0.78, 0.91, 0.82, 1.0));
    draw_text(&model.species, x + 17.0, y + 49.0, 13.0, LIGHTGRAY);

    let (mx, my) = mouse_position();
    let mouse = vec2(mx, my);
    let clicked = is_mouse_button_pressed(MouseButton::Left);

    draw_text("INTERACTION", x + 17.0, y + 83.0, 13.0, Color::new(0.57, 0.80, 0.68, 1.0));
    let tools = [
        ("Q  CAMERA", InteractionMode::Camera),
        ("G  SAISIR", InteractionMode::Grab),
        ("I  INFOS", InteractionMode::Inspect),
    ];
    for (index, (label, mode)) in tools.iter().enumerate() {
        let rect = Rect::new(x + 14.0 + index as f32 * 94.0, y + 94.0, 86.0, 38.0);
        draw_button(rect, label, *tool == *mode, mouse);
        if clicked && rect.contains(mouse) { *tool = *mode; }
    }

    draw_text("SYSTEMES ANATOMIQUES", x + 17.0, y + 158.0, 13.0, Color::new(0.57, 0.80, 0.68, 1.0));
    let systems = [
        ("1 PEAU", ViewMode::Skin),
        ("2 OS", ViewMode::Skeleton),
        ("3 SANG", ViewMode::Blood),
        ("4 RESP.", ViewMode::Respiratory),
        ("5 DIGEST.", ViewMode::Digestive),
    ];
    for (index, (label, mode)) in systems.iter().enumerate() {
        let column = index % 3;
        let row = index / 3;
        let rect = Rect::new(
            x + 14.0 + column as f32 * 94.0,
            y + 170.0 + row as f32 * 37.0,
            86.0,
            30.0,
        );
        draw_button(rect, label, *view == *mode, mouse);
        if clicked && rect.contains(mouse) { *view = *mode; }
    }

    let card_y = y + 256.0;
    draw_panel(x + 12.0, card_y, width - 24.0, 190.0);
    draw_system_info(*view, x + 25.0, card_y + 25.0, genome, model, env);

    let genome_y = card_y + 204.0;
    draw_text("ADN / GENERATION", x + 17.0, genome_y + 18.0, 14.0, Color::new(0.57, 0.80, 0.68, 1.0));
    draw_text(
        &format!("Femur {:.2}   Tibia {:.2}", genome.femur_len, genome.shin_len),
        x + 17.0, genome_y + 42.0, 14.0, WHITE,
    );
    draw_text(
        &format!("Force {:.2}   Pigment {:.2}", genome.muscle_force, genome.skin_green),
        x + 17.0, genome_y + 62.0, 14.0, WHITE,
    );
    draw_text(
        &format!("Perm. {:.2}   Taches {:.0}", genome.skin_perm, genome.spots),
        x + 17.0, genome_y + 82.0, 14.0, WHITE,
    );
    draw_text(
        &format!("Generation {generation}   Humidite {:.0}%", env.humidity * 100.0),
        x + 17.0, genome_y + 104.0, 13.0, LIGHTGRAY,
    );
    draw_dna_motif(x + width - 55.0, genome_y + 33.0, clock);

    let action_y = screen_height() - 122.0;
    let mutate = Rect::new(x + 14.0, action_y, 132.0, 36.0);
    let crossover = Rect::new(x + 158.0, action_y, 132.0, 36.0);
    draw_button(mutate, "M  MUTER ADN", false, mouse);
    draw_button(crossover, "C  CROISER", false, mouse);
    if clicked && mutate.contains(mouse) { action.mutate = true; }
    if clicked && crossover.contains(mouse) { action.crossover = true; }

    let day = Rect::new(x + 14.0, action_y + 43.0, 276.0, 30.0);
    draw_button(day, if env.day { "N  MODE JOUR" } else { "N  MODE NUIT" }, false, mouse);
    if clicked && day.contains(mouse) { action.toggle_day = true; }

    if *tool == InteractionMode::Inspect {
        draw_text(
            if selected { "Specimen selectionne" } else { "Cliquez sur l'animal pour l'inspecter" },
            x + 17.0,
            screen_height() - 14.0,
            12.0,
            Color::new(0.77, 0.88, 0.80, 1.0),
        );
    }
}

fn draw_panel(x: f32, y: f32, width: f32, height: f32) {
    draw_rectangle(x, y, width, height, Color::new(0.025, 0.048, 0.052, 0.95));
    draw_rectangle_lines(x, y, width, height, 1.0, Color::new(0.17, 0.32, 0.29, 1.0));
}

fn draw_system_info(
    view: ViewMode,
    x: f32,
    y: f32,
    genome: &Genome,
    model: &Salamander3D,
    env: &Environment,
) {
    let (title, line1, line2, line3, value) = match view {
        ViewMode::Skin => (
            "PEAU / TEGUMENT",
            "Peau humide et permeable.",
            "Participe aux echanges gazeux.",
            "Les taches sont un trait genetique.",
            format!("Pigment {:.2} | Perm. {:.2} | {:.0} taches", genome.skin_green, genome.skin_perm, genome.spots),
        ),
        ViewMode::Skeleton => (
            "SQUELETTE",
            "Crane, orbites et mandibule.",
            "Colonne segmentee et cotes.",
            "Ceinture scapulaire, bassin, doigts.",
            format!("{} segments osseux | Femur {:.2} | Tibia {:.2}", model.bones.len(), genome.femur_len, genome.shin_len),
        ),
        ViewMode::Blood => (
            "SYSTEME SANGUIN",
            "Coeur amphibien a trois cavites.",
            "Reseaux arteriel rouge et veineux bleu.",
            "Animation pulsatile illustrative.",
            format!("Battement simule : {:.0} bpm", 72.0 + (model.time * 4.2).sin() * 5.0),
        ),
        ViewMode::Respiratory => (
            "SYSTEME RESPIRATOIRE",
            "Trachee et poumons spongieux.",
            "Le volume pulmonaire est anime.",
            "Echanges cutanes egalement possibles.",
            format!("Ventilation visuelle | Humidite {:.0}%", env.humidity * 100.0),
        ),
        ViewMode::Digestive => (
            "SYSTEME DIGESTIF",
            "Estomac et foie identifies.",
            "Intestin represente en segments.",
            "Vue pedagogique des organes internes.",
            "Oesophage > estomac > intestin".to_owned(),
        ),
    };

    draw_text(title, x, y, 16.0, Color::new(0.66, 0.91, 0.77, 1.0));
    draw_line(x, y + 12.0, x + 250.0, y + 12.0, 1.0, Color::new(0.18, 0.33, 0.29, 1.0));
    draw_text(line1, x, y + 40.0, 13.0, WHITE);
    draw_text(line2, x, y + 62.0, 13.0, WHITE);
    draw_text(line3, x, y + 84.0, 13.0, WHITE);
    draw_text("MESURE / PARAMETRE", x, y + 122.0, 11.0, Color::new(0.55, 0.75, 0.66, 1.0));
    draw_text(&value, x, y + 146.0, 12.0, Color::new(0.94, 0.84, 0.58, 1.0));
}

fn draw_footer(viewport: Rect, tool: InteractionMode, selected: bool, dragging: bool) {
    let text = match tool {
        InteractionMode::Camera => "CAMERA : clic-glisse pour orbiter | molette : zoom | R : recentrer",
        InteractionMode::Grab => "SAISIR : cliquez sur la salamandre puis glissez pour la deplacer",
        InteractionMode::Inspect if selected => "INSPECTER : choisissez un systeme dans le panneau a droite",
        InteractionMode::Inspect => "INSPECTER : cliquez sur la salamandre pour afficher sa fiche",
    };
    let label_width = measure_text(text, None, 12, 1.0).width.min((viewport.w - 24.0).max(1.0));
    let footer_y = screen_height() - 45.0;
    draw_rectangle(
        viewport.x + 2.0,
        footer_y,
        label_width + 16.0,
        25.0,
        Color::new(0.015, 0.035, 0.035, 0.88),
    );
    draw_text(
        text,
        viewport.x + 10.0,
        screen_height() - 28.0,
        12.0,
        if dragging { Color::new(1.0, 0.82, 0.45, 1.0) } else { Color::new(0.94, 0.97, 0.93, 1.0) },
    );
}

fn draw_button(rect: Rect, label: &str, active: bool, mouse: Vec2) {
    let hovered = rect.contains(mouse);
    let color = if active {
        Color::new(0.14, 0.39, 0.29, 1.0)
    } else if hovered {
        Color::new(0.13, 0.24, 0.22, 1.0)
    } else {
        Color::new(0.075, 0.13, 0.13, 1.0)
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, Color::new(0.25, 0.47, 0.39, 1.0));
    let size = measure_text(label, None, 13, 1.0);
    draw_text(label, rect.x + (rect.w - size.width) * 0.5, rect.y + rect.h * 0.65, 13.0, WHITE);
}

fn draw_dna_motif(x: f32, y: f32, time: f32) {
    for i in 0..7 {
        let phase = i as f32 * 0.58 + time * 1.4;
        let py = y + i as f32 * 8.0;
        let a = x + phase.sin() * 12.0;
        let b = x + 24.0 - phase.sin() * 12.0;
        draw_line(a, py, b, py, 1.0, Color::new(0.66, 0.78, 0.64, 0.7));
        draw_circle(a, py, 2.0, Color::new(0.30, 0.80, 0.68, 1.0));
        draw_circle(b, py, 2.0, Color::new(0.88, 0.62, 0.34, 1.0));
    }
}
