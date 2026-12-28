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

use blueprint::Blueprint;
use camera::{screen_to_ground, OrbitCamera};
use ecosystem::Ecosystem;
use macroquad::prelude::*;
use ui::{IndividualStatus, InteractionMode, MenuFonts, MenuState, ViewMode};

fn window_conf() -> Conf {
    Conf {
        window_title: "ECO-EVO | Écosystème de salamandres".into(),
        window_width: 1600,
        window_height: 960,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let fonts = MenuFonts::load().expect("Les polices Inter intégrées doivent être valides");
    let blueprint = Blueprint::load();
    let mut world = Ecosystem::new(&blueprint);
    let mut camera = OrbitCamera::default();
    let scenery = scenery::Scenery::new();
    let mut view = ViewMode::Skin;
    let mut tool = InteractionMode::Camera;
    let mut menu_state = MenuState::default();

    loop {
        let dt = get_frame_time().min(0.05);
        if is_key_pressed(KeyCode::Home) {
            camera.reset();
            world.environment.reset_world();
        }

        let viewport = ui::scene_viewport();
        let pointer_over_ui = ui::mouse_over_ui();
        let selected_position = world.agent_position(world.selected_id).unwrap_or(Vec3::ZERO);
        camera.update(pointer_over_ui, tool == InteractionMode::Camera, selected_position + vec3(0.0, 0.72, 0.0));

        let camera3d = camera.to_camera(viewport);
        let (mx, my) = mouse_position();
        let mouse = vec2(mx, my);
        let mut manual_target = None;

        // Caméra : le clic gauche reste réservé à l'orbite.
        // Saisir : cliquer une salamandre la sélectionne, cliquer le sol lui donne une cible.
        // Infos : cliquer une salamandre change uniquement la sélection.
        if tool != InteractionMode::Camera
            && is_mouse_button_pressed(MouseButton::Left)
            && viewport.contains(mouse)
        {
            if let Some(hit) = screen_to_ground(&camera3d, mouse, viewport, 0.0) {
                let found = world.select_at(vec2(hit.x, hit.z), 1.75);
                if found.is_none() && tool == InteractionMode::Grab {
                    manual_target = Some(vec2(hit.x, hit.z));
                }
            }
        }

        // En mode Caméra, les flèches déplacent la vue ; en mode Saisir,
        // elles deviennent un second jeu de commandes pour la salamandre.
        if tool == InteractionMode::Camera && !pointer_over_ui {
            let pan_speed = 7.0 * dt * world.time_scale.sqrt();
            if is_key_down(KeyCode::Left) { camera.target.x -= pan_speed; }
            if is_key_down(KeyCode::Right) { camera.target.x += pan_speed; }
            if is_key_down(KeyCode::Up) { camera.target.z -= pan_speed; }
            if is_key_down(KeyCode::Down) { camera.target.z += pan_speed; }
        }
        let arrows_move_specimen = tool == InteractionMode::Grab;
        let mut input = vec2(
            ((is_key_down(KeyCode::D)
                || (arrows_move_specimen && is_key_down(KeyCode::Right))) as i32
                - (is_key_down(KeyCode::Q)
                    || (arrows_move_specimen && is_key_down(KeyCode::Left))) as i32) as f32,
            ((is_key_down(KeyCode::S)
                || (arrows_move_specimen && is_key_down(KeyCode::Down))) as i32
                - (is_key_down(KeyCode::Z)
                    || (arrows_move_specimen && is_key_down(KeyCode::Up))) as i32) as f32,
        );
        if input.length_squared() > 0.0 {
            input = input.normalize();
        } else {
            // Do not suppress the autonomous target-follow mode unless input
            // is actually held.
            input = Vec2::ZERO;
        }
        let manual_input = if input.length_squared() > 0.0 { Some(input) } else { None };

        world.update(dt, &blueprint, manual_input, manual_target);

        clear_background(ui::APP_BACKGROUND);
        draw_rectangle(viewport.x, viewport.y, viewport.w, viewport.h, world.environment.sky_color());
        set_camera(&camera3d);
        render::draw_population(&world, view, &scenery, camera3d.position);
        set_default_camera();
        render::draw_population_indicators(&world, &camera3d, viewport);

        let selected = world.selected().expect("La population conserve toujours un individu");
        let selected_generation = selected.generation;
        let action = menu::draw_menu(
            &mut view,
            &mut tool,
            &selected.genome,
            &selected.model,
            &world.environment,
            selected_generation,
            true,
            false,
            selected.status_label(),
            world.agent_count(),
            world.average_energy(),
            world.generation_max(),
            world.total_births,
            world.total_deaths,
            IndividualStatus {
                energy: selected.energy,
                hunger: selected.hunger,
                hydration: selected.hydration,
                age: selected.age,
                heart_bpm: selected.heart_bpm,
                swimming: selected.swimming,
            },
            &fonts,
            &mut menu_state,
        );

        if action.toggle_day {
            world.environment.toggle_day_night();
        }
        if let Some(speed) = action.time_scale {
            world.set_time_scale(speed);
        }
        if action.mutate {
            world.mutate_generation(&blueprint);
        }
        if action.crossover {
            // A deliberate cross on the chosen individual with its nearest
            // neighbour, preserving the rest of the living population.
            let selected_id = world.selected_id;
            let selected_index = world.agents.iter().position(|a| a.id == selected_id).unwrap_or(0);
            let parent_a = world.agents[selected_index].genome.clone();
            let nearest = world.agents.iter().enumerate()
                .filter(|(index, _)| *index != selected_index)
                .min_by(|(_, a), (_, b)| {
                    (a.model.position - world.agents[selected_index].model.position).length_squared()
                        .total_cmp(&(b.model.position - world.agents[selected_index].model.position).length_squared())
                })
                .map(|(_, agent)| agent.genome.clone())
                .unwrap_or_else(crate::genome::Genome::default_salamander);
            let mut child = crate::genome::Genome::crossover(&parent_a, &nearest);
            child.mutate(0.02);
            // The crossover button produces an offspring at the selected
            // animal's current habitat location by reusing the reproduction route.
            world.spawn_manual_offspring(child, &blueprint);
        }

        next_frame().await;
    }
}
