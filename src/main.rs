mod anatomy;
mod blueprint;
mod camera;
mod ecosystem;
mod genome;
mod render;
mod organs;
mod nervous;
mod scenery;
mod ui;
mod menu;

use anatomy::Salamander3D;
use blueprint::Blueprint;
use camera::{screen_to_ground, world_to_screen, OrbitCamera};
use ecosystem::Environment;
use genome::Genome;
use macroquad::prelude::*;
use ui::{InteractionMode, MenuFonts, MenuState, ViewMode};

fn window_conf() -> Conf {
    Conf {
        window_title: "ECO-EVO | Anatomie interactive".into(),
        window_width: 1440,
        window_height: 900,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let fonts = MenuFonts::load().expect("Les polices Inter intégrées doivent être valides");
    let blueprint = Blueprint::load();
    let mut genome = Genome::default_salamander();
    let mut generation = 0_u64;
    let mut model = Salamander3D::new(&genome, &blueprint);
    let mut camera = OrbitCamera::default();
    let mut environment = Environment::default();
    let scenery = scenery::Scenery::new();
    let mut view = ViewMode::Skin;
    let mut tool = InteractionMode::Camera;
    let mut selected = false;
    let mut drag_offset: Option<Vec3> = None;
    let mut menu_state = MenuState::default();

    loop {
        let dt = get_frame_time().min(0.05);
        if is_key_pressed(KeyCode::Home) { environment.reset_world(); }
        environment.update(dt); model.update(dt);

        let viewport = ui::scene_viewport();
        camera.update(ui::mouse_over_ui(), tool == InteractionMode::Camera, model.position);
        let camera3d = camera.to_camera(viewport);
        let (mx, my) = mouse_position();
        let mouse = vec2(mx, my);
        let pressed = is_mouse_button_pressed(MouseButton::Left);

        if tool == InteractionMode::Grab && viewport.contains(mouse) {
            if pressed {
                let center = world_to_screen(&camera3d, model.position + vec3(0.05, 0.82, 0.0), viewport);
                if (mouse - center).length() < 185.0 {
                    drag_offset = screen_to_ground(&camera3d, mouse, viewport, 0.08)
                        .map(|hit| model.position - hit);
                    selected = drag_offset.is_some();
                } else { drag_offset = None; }
            }
            if is_mouse_button_down(MouseButton::Left) {
                if let (Some(offset), Some(hit)) = (drag_offset, screen_to_ground(&camera3d, mouse, viewport, 0.08)) {
                    model.position = vec3((hit.x + offset.x).clamp(-14.0, 14.0), 0.0, (hit.z + offset.z).clamp(-14.0, 14.0));
                }
            }
        }
        if is_mouse_button_released(MouseButton::Left) { drag_offset = None; }
        if tool == InteractionMode::Inspect && pressed && viewport.contains(mouse) {
            let center = world_to_screen(&camera3d, model.position + vec3(0.05, 0.82, 0.0), viewport);
            selected = (mouse - center).length() < 185.0;
        }

        clear_background(ui::APP_BACKGROUND);
        draw_rectangle(viewport.x, viewport.y, viewport.w, viewport.h, environment.sky_color());
        set_camera(&camera3d);
        render::draw_scene(&model, &genome, view, &environment, &scenery, camera3d.position);
        set_default_camera();
        let dragging = drag_offset.is_some() && is_mouse_button_down(MouseButton::Left);
        let action = menu::draw_menu(
            &mut view, &mut tool, &genome, &model, &environment,
            generation, selected, dragging, &fonts, &mut menu_state,
        );

        if action.toggle_day { environment.toggle_day_night(); }
        if action.mutate {
            genome.mutate(0.03);
            generation += 1;
            let position = model.position;
            model = Salamander3D::new(&genome, &blueprint);
            model.position = position;
        }
        if action.crossover {
            genome = Genome::crossover(&genome, &Genome::default_salamander());
            generation += 1;
            let position = model.position;
            model = Salamander3D::new(&genome, &blueprint);
            model.position = position;
        }
        next_frame().await;
    }
}
