mod anatomy;
mod blueprint;
mod camera;
mod ecosystem;
mod genome;
mod render;
mod ui;

use macroquad::prelude::*;
use anatomy::Salamander3D;
use blueprint::Blueprint;
use camera::OrbitCamera;
use ecosystem::Environment;
use genome::Genome;
use ui::ViewMode;

fn window_conf() -> Conf {
    Conf { window_title: "ECO-EVO | Salamandre 3D".into(), window_width: 1280, window_height: 800, ..Default::default() }
}

#[macroquad::main(window_conf)]
async fn main() {
    let blueprint = Blueprint::load();
    let mut genome = Genome::default_salamander();
    let mut generation = 0_u64;
    let mut model = Salamander3D::new(&genome, &blueprint);
    let mut camera = OrbitCamera::default();
    let mut environment = Environment::default();
    let mut view = ViewMode::Skin;

    loop {
        let dt = get_frame_time().min(0.05);
        if is_key_pressed(KeyCode::Home) { environment.reset_world(); }
        environment.update(dt);
        model.update(dt);
        camera.update(ui::mouse_over_ui());
        set_camera(&camera.to_camera());
        render::draw_scene(&model, &genome, view, &environment);
        let action = ui::draw_ui(&mut view, &genome, generation, &model.species, get_time() as f32, environment.day);
        if action.toggle_day { environment.toggle_day_night(); }
        if action.mutate {
            genome.mutate();
            generation += 1;
            model = Salamander3D::new(&genome, &blueprint);
        }
        if action.crossover {
            genome = Genome::crossover(&genome, &Genome::default_salamander());
            generation += 1;
            model = Salamander3D::new(&genome, &blueprint);
        }
        next_frame().await;
    }
}
