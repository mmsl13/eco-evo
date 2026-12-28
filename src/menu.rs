use macroquad::prelude::*;

use crate::{
    anatomy::Salamander3D,
    ecosystem::Environment,
    genome::Genome,
    ui::{
        IndividualStatus, InteractionMode, MenuFonts, MenuState, UiAction, ViewMode,
        APP_MARGIN, TOP_BAR_HEIGHT, panel_rect, scene_viewport,
    },
};

const WHITE_CARD: Color = Color::new(1.0, 1.0, 1.0, 1.0);
const INK: Color = Color::new(0.114, 0.114, 0.122, 1.0); // #1D1D1F
const MUTED: Color = Color::new(0.431, 0.431, 0.455, 1.0); // #6E6E73
const ACCENT: Color = Color::new(0.788, 0.392, 0.259, 1.0); // #C96442
const BORDER: Color = Color::new(0.88, 0.88, 0.90, 1.0);
const SOFT: Color = Color::new(0.965, 0.965, 0.972, 1.0);
const PALE_ACCENT: Color = Color::new(0.992, 0.949, 0.929, 1.0);

const PANEL_INSET: f32 = 20.0;
const CONTENT_GAP: f32 = 16.0;
const FOOTER_HEIGHT: f32 = 104.0;

pub fn draw_menu(
    view: &mut ViewMode,
    tool: &mut InteractionMode,
    genome: &Genome,
    model: &Salamander3D,
    env: &Environment,
    generation: u64,
    selected: bool,
    dragging: bool,
    activity: &str,
    population: usize,
    average_energy: f32,
    generation_max: u64,
    births: u64,
    deaths: u64,
    status: IndividualStatus,
    fonts: &MenuFonts,
    state: &mut MenuState,
) -> UiAction {
    set_default_camera();
    let mut action = UiAction { mutate: false, crossover: false, toggle_day: false, time_scale: None };
    handle_shortcuts(view, tool, &mut action);

    let panel = panel_rect();
    let viewport = scene_viewport();
    draw_top_bar(fonts);
    draw_viewport_frame(viewport, fonts, model, dragging, *tool);

    let mouse = vec2(mouse_position().0, mouse_position().1);
    let panel_content = Rect::new(
        panel.x + PANEL_INSET,
        panel.y + 152.0,
        panel.w - PANEL_INSET * 2.0,
        (panel.h - 152.0 - FOOTER_HEIGHT).max(120.0),
    );
    let (_, wheel_y) = mouse_wheel();
    if panel_content.contains(mouse) && wheel_y.abs() > 0.0 {
        state.scroll_offset = (state.scroll_offset - wheel_y * 44.0).max(0.0);
    }

    let content_height = measure_content_height(fonts, panel_content.w, *view, model, genome, env, selected);
    let max_scroll = (content_height - panel_content.h).max(0.0);
    state.scroll_offset = state.scroll_offset.clamp(0.0, max_scroll);

    draw_panel(panel, 12.0, WHITE_CARD, BORDER);
    draw_panel_header(panel, fonts, model, activity, population, average_energy, generation_max, births, deaths);
    draw_scroll_content(
        panel_content, state.scroll_offset, view, tool, genome, model, env,
        generation, selected, status, fonts, mouse,
    );
    draw_panel_footer(panel, fonts, env, mouse, &mut action);
    draw_scroll_indicator(panel_content, content_height, panel_content.h, state.scroll_offset);

    set_default_camera();
    action
}

fn handle_shortcuts(view: &mut ViewMode, tool: &mut InteractionMode, action: &mut UiAction) {
    if is_key_pressed(KeyCode::V) { *tool = InteractionMode::Camera; }
    if is_key_pressed(KeyCode::G) { *tool = InteractionMode::Grab; }
    if is_key_pressed(KeyCode::I) { *tool = InteractionMode::Inspect; }
    if is_key_pressed(KeyCode::Key1) { *view = ViewMode::Skin; }
    if is_key_pressed(KeyCode::Key2) { *view = ViewMode::Skeleton; }
    if is_key_pressed(KeyCode::Key3) { *view = ViewMode::Blood; }
    if is_key_pressed(KeyCode::Key4) { *view = ViewMode::Respiratory; }
    if is_key_pressed(KeyCode::Key5) { *view = ViewMode::Digestive; }
    if is_key_pressed(KeyCode::Key6) { *view = ViewMode::Nervous; }
    if is_key_pressed(KeyCode::N) { action.toggle_day = true; }
    if is_key_pressed(KeyCode::M) { action.mutate = true; }
    if is_key_pressed(KeyCode::C) { action.crossover = true; }
    if is_key_pressed(KeyCode::F1) { action.time_scale = Some(1.0); }
    if is_key_pressed(KeyCode::F2) { action.time_scale = Some(2.0); }
    if is_key_pressed(KeyCode::F3) { action.time_scale = Some(5.0); }
}

fn draw_top_bar(fonts: &MenuFonts) {
    let width = screen_width();
    draw_rectangle(0.0, 0.0, width, TOP_BAR_HEIGHT, WHITE_CARD);
    draw_line(0.0, TOP_BAR_HEIGHT, width, TOP_BAR_HEIGHT, 1.0, BORDER);
    text("ECO-EVO", APP_MARGIN, 34.0, 22.0, INK, fonts, true);
    text("Simulation évolutive", APP_MARGIN + 112.0, 33.0, 16.0, MUTED, fonts, false);

    let label = "ZQSD / CLIC SOL · FLÈCHES : CAMÉRA OU SAISIR";
    let label_width = measure(label, fonts, 14.0, false).width;
    text(label, width - APP_MARGIN - label_width, 32.0, 14.0, MUTED, fonts, true);
}

fn draw_viewport_frame(
    viewport: Rect,
    fonts: &MenuFonts,
    model: &Salamander3D,
    dragging: bool,
    tool: InteractionMode,
) {
    // Contour seul : ne jamais peindre le fond du viewport après la scène 3D.
    draw_rounded_outline(viewport, 12.0, 1.5, Color::new(0.78, 0.78, 0.81, 1.0));

    let title = "Spécimen en direct";
    draw_rounded_rect(
        Rect::new(viewport.x + 16.0, viewport.y + 16.0, 196.0, 36.0),
        8.0,
        Color::new(1.0, 1.0, 1.0, 0.92),
    );
    text(title, viewport.x + 28.0, viewport.y + 39.0, 14.0, INK, fonts, true);

    let status = if dragging {
        "Déplacement en cours"
    } else if model.position.length() > 0.02 {
        "Spécimen repositionné"
    } else {
        "Environnement actif"
    };
    let width = measure(status, fonts, 14.0, false).width;
    let status_x = viewport.x + viewport.w - width - 44.0;
    draw_rounded_rect(
        Rect::new(status_x - 12.0, viewport.y + 16.0, width + 24.0, 36.0),
        8.0,
        Color::new(1.0, 1.0, 1.0, 0.92),
    );
    text(
        status,
        status_x,
        viewport.y + 39.0,
        14.0,
        if dragging { ACCENT } else { MUTED },
        fonts,
        false,
    );

    let hint = match tool {
        InteractionMode::Camera => "Caméra : glisser = orbite · flèches = déplacement · molette = zoom",
        InteractionMode::Grab => "Saisir : clic salamandre = choisir · clic sol = destination · ZQSD / flèches",
        InteractionMode::Inspect => "Infos : cliquer une salamandre pour afficher sa fiche",
    };
    let hint_width = (measure(hint, fonts, 14.0, false).width + 24.0)
        .min((viewport.w - 32.0).max(80.0));
    let hint_rect = Rect::new(
        viewport.x + 16.0,
        viewport.y + viewport.h - 48.0,
        hint_width,
        32.0,
    );
    draw_panel(hint_rect, 8.0, WHITE_CARD, BORDER);
    text(
        hint,
        hint_rect.x + 12.0,
        hint_rect.y + 21.0,
        14.0,
        MUTED,
        fonts,
        false,
    );
}

fn draw_panel_header(
    panel: Rect,
    fonts: &MenuFonts,
    model: &Salamander3D,
    activity: &str,
    population: usize,
    average_energy: f32,
    generation_max: u64,
    births: u64,
    deaths: u64,
) {
    text("Exploration", panel.x + PANEL_INSET, panel.y + 32.0, 22.0, INK, fonts, true);
    text(&model.species, panel.x + PANEL_INSET, panel.y + 55.0, 14.0, MUTED, fonts, false);
    text(
        &format!("{population} individus · énergie moyenne {average_energy:.0}%"),
        panel.x + PANEL_INSET,
        panel.y + 79.0,
        14.0,
        MUTED,
        fonts,
        false,
    );
    text(
        &format!("Activité : {activity}"),
        panel.x + PANEL_INSET,
        panel.y + 101.0,
        14.0,
        ACCENT,
        fonts,
        true,
    );
    text(
        &format!("Génération max. {generation_max} · Naissances {births} · Décès {deaths}"),
        panel.x + PANEL_INSET,
        panel.y + 124.0,
        14.0,
        MUTED,
        fonts,
        false,
    );
    let divider_y = panel.y + 140.0;
    draw_line(
        panel.x + PANEL_INSET,
        divider_y,
        panel.x + panel.w - PANEL_INSET,
        divider_y,
        1.0,
        BORDER,
    );
}

fn draw_scroll_content(
    clip: Rect,
    scroll: f32,
    view: &mut ViewMode,
    tool: &mut InteractionMode,
    genome: &Genome,
    model: &Salamander3D,
    env: &Environment,
    generation: u64,
    selected: bool,
    status: IndividualStatus,
    fonts: &MenuFonts,
    mouse: Vec2,
) {
    let x = clip.x;
    let width = clip.w;
    let mut y = clip.y - scroll;

    section_title("Interaction", x, y + 15.0, fonts);
    y += 28.0;
    let segment_gap = 6.0;
    let segment_width = (width - segment_gap * 2.0) / 3.0;
    let tools = [
        ("Caméra · V", InteractionMode::Camera),
        ("Saisir · G", InteractionMode::Grab),
        ("Infos · I", InteractionMode::Inspect),
    ];
    for (index, (label, mode)) in tools.iter().enumerate() {
        let rect = Rect::new(x + index as f32 * (segment_width + segment_gap), y, segment_width, 44.0);
        if is_visible(rect, clip) {
            draw_button(rect, label, *tool == *mode, ButtonKind::Segment, fonts, mouse);
            if is_mouse_button_pressed(MouseButton::Left) && rect.contains(mouse) {
                *tool = *mode;
            }
        }
    }
    y += 60.0;

    section_title("Systèmes anatomiques", x, y + 15.0, fonts);
    y += 28.0;
    let systems = [
        ("Peau", "Tégument humide et échanges cutanés", ViewMode::Skin, "1"),
        ("Squelette", "Crâne, colonne, côtes et membres", ViewMode::Skeleton, "2"),
        ("Sanguin", "Cœur, artères et veines", ViewMode::Blood, "3"),
        ("Respiratoire", "Trachée et poumons", ViewMode::Respiratory, "4"),
        ("Digestif", "Estomac, foie et intestin", ViewMode::Digestive, "5"),
        ("Nerveux", "Encéphale, moelle et nerfs périphériques", ViewMode::Nervous, "6"),
    ];
    for (label, description, mode, key) in systems {
        let rect = Rect::new(x, y, width, 42.0);
        if is_visible(rect, clip) {
            draw_system_row(rect, label, description, key, *view == mode, fonts, mouse);
            if is_mouse_button_pressed(MouseButton::Left) && rect.contains(mouse) {
                *view = mode;
            }
        }
        y += 46.0;
    }
    y += 6.0;

    let info = system_info(*view, genome, model, env, selected);
    let description_lines = wrap_lines(&info.description, &fonts.regular, 16.0, width - 36.0);
    let value_lines = wrap_lines(&info.value, &fonts.regular, 14.0, width - 36.0);
    let info_height = 102.0
        + description_lines.len() as f32 * 23.0
        + 34.0
        + value_lines.len() as f32 * 19.0;
    let info_rect = Rect::new(x, y, width, info_height);
    if is_visible(info_rect, clip) {
        draw_card(info_rect);
        text(&info.title, x + 18.0, y + 28.0, 16.0, ACCENT, fonts, true);
        let mut line_y = y + 57.0;
        for line in &description_lines {
            text(line, x + 18.0, line_y, 16.0, INK, fonts, false);
            line_y += 23.0;
        }
        text("MESURE / PARAMÈTRE", x + 18.0, line_y + 7.0, 14.0, MUTED, fonts, true);
        line_y += 30.0;
        for line in &value_lines {
            text(line, x + 18.0, line_y, 14.0, INK, fonts, false);
            line_y += 19.0;
        }
    }
    y += info_height + CONTENT_GAP;

    let biology_height = 150.0;
    let biology_rect = Rect::new(x, y, width, biology_height);
    if is_visible(biology_rect, clip) {
        draw_card(biology_rect);
        text("État biologique", x + 18.0, y + 28.0, 18.0, INK, fonts, true);
        draw_stat(
            x + 18.0, y + 62.0,
            "Énergie", &format!("{:.0}%", status.energy),
            "Faim", &format!("{:.0}%", status.hunger * 100.0),
            fonts,
        );
        draw_stat(
            x + 18.0, y + 86.0,
            "Hydrat.", &format!("{:.0}%", status.hydration * 100.0),
            "Âge", &format!("{:.0} s", status.age),
            fonts,
        );
        draw_stat(
            x + 18.0, y + 110.0,
            "Cœur", &format!("{:.0} bpm", status.heart_bpm),
            "Milieu", if status.swimming { "Eau" } else { "Terre" },
            fonts,
        );
        text(
            &format!("Génération {generation}"),
            x + 18.0,
            y + 137.0,
            14.0,
            MUTED,
            fonts,
            false,
        );
    }
    y += biology_height + CONTENT_GAP;

    let genome_height = 258.0;
    let genome_rect = Rect::new(x, y, width, genome_height);
    if is_visible(genome_rect, clip) {
        draw_card(genome_rect);
        text("Génome · 18 allèles", x + 18.0, y + 28.0, 18.0, INK, fonts, true);
        let rows = [
            ("Fémur", genome.femur_len, "Tibia", genome.shin_len),
            ("Corps", genome.body_size, "Queue", genome.tail_len),
            ("Vert", genome.skin_green, "Jaune", genome.skin_yellow),
            ("Perméabilité", genome.skin_perm, "Taches", genome.spots),
            ("Épaisseur", genome.body_thickness, "Force", genome.muscle_force),
            ("Métabolisme", genome.metabolic_rate, "Poumons", genome.lung_capacity),
            ("Venin", genome.venom_potency, "Yeux", genome.eye_sensitivity),
            ("Agressivité", genome.aggression, "Faim", genome.hunger_drive),
            ("Peur", genome.fear_predators, "Diurnalité", genome.activity_diurnal),
        ];
        for (index, (left_name, left_value, right_name, right_value)) in rows.into_iter().enumerate() {
            draw_stat(
                x + 18.0,
                y + 58.0 + index as f32 * 21.0,
                left_name,
                &format!("{left_value:.2}"),
                right_name,
                &format!("{right_value:.2}"),
                fonts,
            );
        }
    }
}

struct SystemInfo {
    title: &'static str,
    description: String,
    value: String,
}

fn selection_prefix(selected: bool) -> &'static str {
    if selected { "Spécimen sélectionné. " } else { "" }
}

fn system_info(view: ViewMode, genome: &Genome, model: &Salamander3D, env: &Environment, selected: bool) -> SystemInfo {
    match view {
        ViewMode::Skin => SystemInfo {
            title: "PEAU / TÉGUMENT",
            description: if model.swimming {
                format!("{}La peau humide protège l’animal et participe aux échanges gazeux. En nage, le pli cutané caudal dorsoventral se déploie ; la queue fournit l’essentiel de la propulsion par ondulation latérale.", selection_prefix(selected))
            } else {
                format!("{}La peau humide protège l’animal et participe aux échanges gazeux. Les taches et la pigmentation sont liées au génome. Le pli caudal se plaque au corps hors de l’eau.", selection_prefix(selected))
            },
            value: format!("Vert {:.2} · Jaune {:.2} · Perm. {:.2} · Taches {:.0}", genome.skin_green, genome.skin_yellow, genome.skin_perm, genome.spots),
        },
        ViewMode::Skeleton => SystemInfo {
            title: "SQUELETTE",
            description: format!("{}Le crâne porte les orbites et la mandibule. La colonne segmentée soutient les côtes, le bassin et les quatre membres.", selection_prefix(selected)),
            value: format!("{} os · Fémur {:.2} · Tibia {:.2} · Corps {:.2} · Queue {:.2}", model.bones.len(), genome.femur_len, genome.shin_len, genome.body_size, genome.tail_len),
        },
        ViewMode::Blood => SystemInfo {
            title: "SYSTÈME SANGUIN",
            description: format!("{}Le cœur amphibien est représenté avec deux oreillettes et un ventricule. Les réseaux artériel et veineux sont schématisés.", selection_prefix(selected)),
            value: format!("Pulsation visuelle · {:.0} bpm · Venin {:.2} · Métabolisme {:.2}", 72.0 + (model.time * 4.2).sin() * 5.0, genome.venom_potency, genome.metabolic_rate),
        },
        ViewMode::Respiratory => SystemInfo {
            title: "SYSTÈME RESPIRATOIRE",
            description: format!("{}L’air entre par les narines puis la cavité bucco-pharyngée. La pompe buccale force l’air via la glotte, la trachée et les deux bronches vers les poumons sacculaires cloisonnés. Les capillaires pulmonaires échangent O₂/CO₂ ; la peau humide et vascularisée complète les échanges.", selection_prefix(selected)),
            value: format!("Humidité {:.0} % · Capacité pulmonaire {:.2} · Clignement actif", env.humidity * 100.0, genome.lung_capacity),
        },
        ViewMode::Digestive => SystemInfo {
            title: "SYSTÈME DIGESTIF",
            description: format!("{}Le foie, l’estomac et l’intestin sont présentés dans leur position relative. Cette vue est pédagogique et simplifiée.", selection_prefix(selected)),
            value: format!("Trajet : œsophage → estomac → intestin · Agressivité {:.2} · Faim {:.2}", genome.aggression, genome.hunger_drive),
        },
        ViewMode::Nervous => SystemInfo {
            title: "SYSTÈME NERVEUX",
            description: format!("{}L’encéphale est relié à la moelle épinière, qui suit la colonne jusqu’à la queue. Les nerfs optiques et les plexus desservent les quatre membres.", selection_prefix(selected)),
            value: format!("{} segments · Sensibilité {:.2} · Peur {:.2} · Diurnalité {:.2} · Force {:.2}", model.bones.iter().filter(|bone| bone.name.starts_with("Vertebre") || bone.name.starts_with("Queue")).count(), genome.eye_sensitivity, genome.fear_predators, genome.activity_diurnal, genome.muscle_force),
        },
    }
}

fn draw_system_row(
    rect: Rect,
    label: &str,
    description: &str,
    key: &str,
    active: bool,
    fonts: &MenuFonts,
    mouse: Vec2,
) {
    let hovered = rect.contains(mouse);
    let pressed = hovered && is_mouse_button_down(MouseButton::Left);
    let (fill, stroke, title_color) = if active {
        (PALE_ACCENT, ACCENT, ACCENT)
    } else if pressed {
        (Color::new(0.92, 0.92, 0.94, 1.0), BORDER, INK)
    } else if hovered {
        (SOFT, BORDER, INK)
    } else {
        (WHITE_CARD, BORDER, INK)
    };
    draw_panel(rect, 8.0, fill, stroke);
    text(label, rect.x + 14.0, rect.y + 18.0, 16.0, title_color, fonts, true);
    text(description, rect.x + 14.0, rect.y + 35.0, 14.0, MUTED, fonts, false);
    let key_width = measure(key, fonts, 14.0, true).width;
    text(key, rect.x + rect.w - key_width - 12.0, rect.y + 26.0, 14.0, MUTED, fonts, true);
}

#[derive(Clone, Copy)]
enum ButtonKind {
    Segment,
    Secondary,
    Primary,
}

fn draw_button(rect: Rect, label: &str, active: bool, kind: ButtonKind, fonts: &MenuFonts, mouse: Vec2) {
    let hovered = rect.contains(mouse);
    let pressed = hovered && is_mouse_button_down(MouseButton::Left);
    let (fill, border, color, weight) = match kind {
        ButtonKind::Primary => {
            if pressed {
                (Color::new(0.68, 0.30, 0.19, 1.0), ACCENT, WHITE_CARD, true)
            } else if hovered {
                (Color::new(0.84, 0.43, 0.30, 1.0), ACCENT, WHITE_CARD, true)
            } else {
                (ACCENT, ACCENT, WHITE_CARD, true)
            }
        }
        ButtonKind::Secondary => {
            if pressed {
                (Color::new(0.91, 0.91, 0.93, 1.0), BORDER, INK, true)
            } else if hovered {
                (SOFT, BORDER, INK, true)
            } else {
                (WHITE_CARD, BORDER, INK, true)
            }
        }
        ButtonKind::Segment => {
            if active {
                (PALE_ACCENT, ACCENT, ACCENT, true)
            } else if pressed {
                (Color::new(0.91, 0.91, 0.93, 1.0), BORDER, INK, true)
            } else if hovered {
                (SOFT, BORDER, INK, true)
            } else {
                (WHITE_CARD, BORDER, INK, false)
            }
        }
    };
    draw_panel(rect, 8.0, fill, border);
    let dims = measure(label, fonts, 16.0, weight);
    text(
        label,
        rect.x + (rect.w - dims.width) * 0.5,
        rect.y + (rect.h + dims.height * 0.55) * 0.5,
        16.0,
        color,
        fonts,
        weight,
    );
}

fn draw_panel_footer(panel: Rect, fonts: &MenuFonts, env: &Environment, mouse: Vec2, action: &mut UiAction) {
    let x = panel.x + PANEL_INSET;
    let width = panel.w - PANEL_INSET * 2.0;
    let y = panel.y + panel.h - FOOTER_HEIGHT + 8.0;
    draw_line(x, y - 10.0, x + width, y - 10.0, 1.0, BORDER);

    let primary = Rect::new(x, y, width, 46.0);
    draw_button(primary, "Muter l’ADN  ·  M", false, ButtonKind::Primary, fonts, mouse);
    if is_mouse_button_pressed(MouseButton::Left) && primary.contains(mouse) {
        action.mutate = true;
    }

    let gap = 6.0;
    let button_width = (width - gap * 3.0) / 4.0;
    let speeds = [(1.0_f32, "x1"), (2.0, "x2"), (5.0, "x5")];
    for (index, (speed, label)) in speeds.iter().enumerate() {
        let rect = Rect::new(x + index as f32 * (button_width + gap), y + 54.0, button_width, 36.0);
        draw_button(rect, label, false, ButtonKind::Secondary, fonts, mouse);
        if is_mouse_button_pressed(MouseButton::Left) && rect.contains(mouse) {
            action.time_scale = Some(*speed);
        }
    }

    let day = Rect::new(x + 3.0 * (button_width + gap), y + 54.0, button_width, 36.0);
    draw_button(day, if env.day { "Jour" } else { "Nuit" }, false, ButtonKind::Secondary, fonts, mouse);
    if is_mouse_button_pressed(MouseButton::Left) && day.contains(mouse) {
        action.toggle_day = true;
    }
}

fn draw_scroll_indicator(clip: Rect, content_height: f32, view_height: f32, offset: f32) {
    if content_height <= view_height { return; }
    let track = Rect::new(clip.x + clip.w - 3.0, clip.y + 4.0, 3.0, clip.h - 8.0);
    let thumb_height = (track.h * view_height / content_height).max(28.0);
    let travel = (track.h - thumb_height).max(0.0);
    let max_offset = (content_height - view_height).max(1.0);
    let thumb_y = track.y + travel * (offset / max_offset);
    draw_rounded_rect(track, 2.0, Color::new(0.90, 0.90, 0.92, 1.0));
    draw_rounded_rect(Rect::new(track.x, thumb_y, track.w, thumb_height), 2.0, ACCENT);
}

fn draw_stat(x: f32, y: f32, left_label: &str, left_value: &str, right_label: &str, right_value: &str, fonts: &MenuFonts) {
    let left = format!("{left_label} {left_value}");
    let right = format!("{right_label} {right_value}");
    text(&left, x, y, 14.0, INK, fonts, false);
    text(&right, x + 142.0, y, 14.0, INK, fonts, false);
}

fn section_title(label: &str, x: f32, y: f32, fonts: &MenuFonts) {
    text(label, x, y, 16.0, MUTED, fonts, true);
}

fn draw_card(rect: Rect) {
    draw_panel(rect, 12.0, WHITE_CARD, BORDER);
}

fn draw_panel(rect: Rect, radius: f32, fill: Color, border: Color) {
    draw_rounded_rect(rect, radius, border);
    let inner = Rect::new(rect.x + 1.0, rect.y + 1.0, (rect.w - 2.0).max(0.0), (rect.h - 2.0).max(0.0));
    draw_rounded_rect(inner, (radius - 1.0).max(1.0), fill);
}

fn draw_rounded_outline(rect: Rect, radius: f32, thickness: f32, color: Color) {
    let r = radius.min(rect.w.min(rect.h) * 0.5);
    let left = rect.x;
    let top = rect.y;
    let right = rect.x + rect.w;
    let bottom = rect.y + rect.h;
    draw_line(left + r, top, right - r, top, thickness, color);
    draw_line(left + r, bottom, right - r, bottom, thickness, color);
    draw_line(left, top + r, left, bottom - r, thickness, color);
    draw_line(right, top + r, right, bottom - r, thickness, color);
    draw_circle_lines(left + r, top + r, r, thickness, color);
    draw_circle_lines(right - r, top + r, r, thickness, color);
    draw_circle_lines(left + r, bottom - r, r, thickness, color);
    draw_circle_lines(right - r, bottom - r, r, thickness, color);
}

fn draw_rounded_rect(rect: Rect, radius: f32, color: Color) {
    if rect.w <= 0.0 || rect.h <= 0.0 { return; }
    let r = radius.clamp(0.0, rect.w.min(rect.h) * 0.5);
    if r <= 0.1 {
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
        return;
    }
    draw_rectangle(rect.x + r, rect.y, rect.w - 2.0 * r, rect.h, color);
    draw_rectangle(rect.x, rect.y + r, rect.w, rect.h - 2.0 * r, color);
    draw_circle(rect.x + r, rect.y + r, r, color);
    draw_circle(rect.x + rect.w - r, rect.y + r, r, color);
    draw_circle(rect.x + r, rect.y + rect.h - r, r, color);
    draw_circle(rect.x + rect.w - r, rect.y + rect.h - r, r, color);
}

fn text(label: &str, x: f32, y: f32, size: f32, color: Color, fonts: &MenuFonts, semibold: bool) {
    let font = if semibold { &fonts.semibold } else { &fonts.regular };
    let dpi = screen_dpi_scale().max(1.0);
    let raster_size = (size.max(14.0) * dpi).round().clamp(14.0, u16::MAX as f32) as u16;
    draw_text_ex(
        label,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: raster_size,
            font_scale: 1.0 / dpi,
            font_scale_aspect: 1.0,
            color,
            ..Default::default()
        },
    );
}

fn measure(label: &str, fonts: &MenuFonts, size: f32, semibold: bool) -> TextDimensions {
    let font = if semibold { &fonts.semibold } else { &fonts.regular };
    let dpi = screen_dpi_scale().max(1.0);
    let raster_size = (size.max(14.0) * dpi).round().clamp(14.0, u16::MAX as f32) as u16;
    measure_text(label, Some(font), raster_size, 1.0 / dpi)
}

fn wrap_lines(label: &str, font: &Font, size: f32, max_width: f32) -> Vec<String> {
    let dpi = screen_dpi_scale().max(1.0);
    let raster_size = (size.max(14.0) * dpi).round().clamp(14.0, u16::MAX as f32) as u16;
    let scale = 1.0 / dpi;
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in label.split_whitespace() {
        let candidate = if current.is_empty() { word.to_owned() } else { format!("{current} {word}") };
        if !current.is_empty() && measure_text(&candidate, Some(font), raster_size, scale).width > max_width {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() { current.push(' '); }
        current.push_str(word);
    }
    if !current.is_empty() { lines.push(current); }
    lines
}

fn measure_content_height(fonts: &MenuFonts, width: f32, view: ViewMode, model: &Salamander3D, genome: &Genome, env: &Environment, selected: bool) -> f32 {
    let info = system_info(view, genome, model, env, selected);
    let lines = wrap_lines(&info.description, &fonts.regular, 16.0, width - 36.0).len() as f32;
    let values = wrap_lines(&info.value, &fonts.regular, 14.0, width - 36.0).len() as f32;
    28.0 + 44.0 + 60.0 + 28.0 + 6.0 * 46.0 + 6.0 + 102.0 + lines * 23.0 + 34.0 + values * 19.0
        + CONTENT_GAP + 150.0 + CONTENT_GAP + 258.0 + 16.0
}

fn is_visible(rect: Rect, clip: Rect) -> bool {
    rect.y >= clip.y - 1.0 && rect.y + rect.h <= clip.y + clip.h + 1.0
}
