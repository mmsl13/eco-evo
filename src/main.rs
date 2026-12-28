use macroquad::prelude::*;
use rapier2d::prelude::*;

#[macroquad::main("Eco-Evo")]
async fn main() {
    // 1. Monde physique Rapier2D
    let gravity = vector![0.0, 9.81 * 40.0];
    let integration_parameters = IntegrationParameters::default();
    let mut physics_pipeline = PhysicsPipeline::new();
    let mut island_manager = IslandManager::new();
    let mut broad_phase = DefaultBroadPhase::new();
    let mut narrow_phase = NarrowPhase::new();
    let mut rigid_body_set = RigidBodySet::new();
    let mut collider_set = ColliderSet::new();
    let mut impulse_joint_set = ImpulseJointSet::new();
    let mut multibody_joint_set = MultibodyJointSet::new();
    let mut ccd_solver = CCDSolver::new();

    // 2. Le sol
    let ground = ColliderBuilder::cuboid(400.0, 20.0)
        .translation(vector![400.0, 500.0])
        .build();
    collider_set.insert(ground);

    // 3. Un premier "os" qui tombe
    let rigid_body = RigidBodyBuilder::dynamic()
        .translation(vector![400.0, 100.0])
        .build();
    let collider = ColliderBuilder::cuboid(25.0, 10.0).restitution(0.3).build();
    let body_handle = rigid_body_set.insert(rigid_body);
    collider_set.insert_with_parent(collider, body_handle, &mut rigid_body_set);

    // 4. Boucle principale
    loop {
        physics_pipeline.step(
            &gravity,
            &integration_parameters,
            &mut island_manager,
            &mut broad_phase,
            &mut narrow_phase,
            &mut rigid_body_set,
            &mut collider_set,
            &mut impulse_joint_set,
            &mut multibody_joint_set,
            &mut ccd_solver,
            None,
            &(),
            &(),
        );

        clear_background(Color::from_rgba(25, 28, 35, 255));

        // Dessin du sol
        draw_rectangle(0.0, 480.0, 800.0, 40.0, DARKGRAY);

        // Dessin de l'os
        let body = &rigid_body_set[body_handle];
        let pos = body.translation();
        draw_rectangle(pos.x - 25.0, pos.y - 10.0, 50.0, 20.0, GREEN);

        next_frame().await;
    }
}
