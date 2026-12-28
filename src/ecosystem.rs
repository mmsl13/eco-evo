use macroquad::prelude::{vec2, Color, Quat, Vec2, Vec3, vec3};
use rand::Rng;
use rapier2d::{
    na::Vector2,
    prelude::{
        BroadPhaseMultiSap, CCDSolver, ColliderBuilder, ColliderSet, DefaultBroadPhase,
        ImpulseJointSet, IntegrationParameters, IslandManager, MultibodyJointSet,
        NarrowPhase, PhysicsPipeline, RigidBodySet,
    },
};

use crate::{
    anatomy::{PhysicsRig, Salamander3D},
    blueprint::Blueprint,
    genome::Genome,
};

const POPULATION_SIZE: usize = 20;
const WORLD_HALF_SIZE: f32 = 26.0;
const FIXED_DT: f32 = 1.0 / 60.0;
const MAX_SUBSTEPS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    Exploring,
    Hunting,
    Feeding,
    Swimming,
    SeekingWater,
    Fleeing,
    Resting,
}

impl Activity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Exploring => "Exploration",
            Self::Hunting => "Chasse",
            Self::Feeding => "Alimentation",
            Self::Swimming => "Nage",
            Self::SeekingWater => "Recherche d’eau",
            Self::Fleeing => "Fuite",
            Self::Resting => "Repos",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Exploring => "•",
            Self::Hunting => "⌕",
            Self::Feeding => "+",
            Self::Swimming => "~",
            Self::SeekingWater => "≈",
            Self::Fleeing => "!",
            Self::Resting => "Z",
        }
    }
}

/// Climat du biotope : cycle lumineux, température et humidité.
pub struct Environment {
    pub gravity: f32,
    pub humidity: f32,
    pub temperature: f32,
    pub ground_level: f32,
    pub day: bool,
    pub elapsed: f32,
    pub manual_day: Option<bool>,
}

impl Default for Environment {
    fn default() -> Self {
        Self {
            gravity: 9.81,
            humidity: 0.82,
            temperature: 19.0,
            ground_level: -0.08,
            day: true,
            elapsed: 0.0,
            manual_day: None,
        }
    }
}

impl Environment {
    pub fn update(&mut self, dt: f32) {
        self.elapsed += dt;
        let cycle = (self.elapsed / 90.0).rem_euclid(2.0);
        self.day = self.manual_day.unwrap_or(cycle < 1.0);
        let daylight = if self.day { 1.0 } else { 0.0 };
        let night_factor = 1.0 - daylight;
        self.temperature = 20.0 + daylight * 3.0 - night_factor * 4.0
            + (self.elapsed * 0.035).sin() * 1.2;
        self.humidity = (0.70 + night_factor * 0.18
            + (self.elapsed * 0.045).sin() * 0.055).clamp(0.55, 0.99);
    }

    pub fn toggle_day_night(&mut self) {
        let next = !self.day;
        self.manual_day = Some(next);
        self.day = next;
    }

    pub fn reset_world(&mut self) {
        *self = Self::default();
    }

    pub fn sky_color(&self) -> Color {
        if self.day {
            Color::new(0.78, 0.87, 0.87, 1.0)
        } else {
            Color::new(0.035, 0.055, 0.11, 1.0)
        }
    }

    pub fn ground_color(&self) -> Color {
        if self.day {
            Color::new(0.14, 0.25, 0.12, 1.0)
        } else {
            Color::new(0.025, 0.065, 0.085, 1.0)
        }
    }

    pub fn ambient_factor(&self) -> f32 {
        if self.day { 1.0 } else { 0.48 }
    }

    pub fn detail_color(&self) -> Color {
        if self.day {
            Color::new(0.34, 0.39, 0.30, 1.0)
        } else {
            Color::new(0.09, 0.14, 0.20, 1.0)
        }
    }

    pub fn light_direction(&self) -> Vec3 {
        if self.day { vec3(-0.45, -1.0, -0.25) } else { vec3(0.25, -0.7, 0.45) }
    }

    /// Plan d'eau principal et flaques temporaires, dans le plan physique X/Z.
    pub fn is_wet(&self, x: f32, z: f32) -> bool {
        let lake = ((x - 6.0) / 18.0).powi(2) + ((z + 18.0) / 10.85).powi(2) <= 1.0;
        let pools = [
            (-8.5_f32, 4.0_f32, 2.0_f32),
            (-3.5, -5.0, 1.5),
            (11.0, -5.0, 1.7),
            (2.0, 8.5, 1.2),
        ];
        lake || pools.iter().any(|(px, pz, radius)| {
            (x - px).powi(2) + (z - pz).powi(2) <= radius.powi(2)
        })
    }

    pub fn nearest_wet_spot(&self, position: Vec2) -> Vec2 {
        let points = [
            vec2(6.0, -18.0),
            vec2(-8.5, 4.0),
            vec2(-3.5, -5.0),
            vec2(11.0, -5.0),
            vec2(2.0, 8.5),
        ];
        points.into_iter().min_by(|a, b| {
            (*a - position).length_squared().total_cmp(&(*b - position).length_squared())
        }).unwrap_or(vec2(6.0, -18.0))
    }
}


/// Menace aérienne cyclique : modèle pédagogique d'un prédateur survolant le biotope.
/// Le venin représente ici un effet dissuasif simplifié, pas une toxicité létale réelle.
#[derive(Clone, Copy, Debug)]
pub struct PredatorThreat {
    pub position: Vec2,
    pub active: bool,
    pub phase: f32,
}

impl Default for PredatorThreat {
    fn default() -> Self {
        Self {
            position: vec2(18.0, 0.0),
            active: false,
            phase: 0.0,
        }
    }
}

impl PredatorThreat {
    pub fn update(&mut self, dt: f32, day: bool) {
        self.phase += dt;
        let cycle = self.phase.rem_euclid(80.0);
        self.active = day && (22.0..42.0).contains(&cycle);
        let angle = self.phase * 0.19;
        self.position = vec2(17.0 * angle.cos(), 13.0 * angle.sin());
    }

    /// Détection plus précoce pour les individus ayant une forte peur des prédateurs.
    pub fn exposure_at(&self, position: Vec2, fear: f32) -> f32 {
        if !self.active {
            return 0.0;
        }
        let radius = 3.5 + fear.clamp(0.0, 1.0) * 5.5;
        let distance = (position - self.position).length();
        ((radius - distance) / radius).clamp(0.0, 1.0)
    }

    /// Le venin réduit le risque d'une attaque réussie par effet dissuasif.
    pub fn strike_risk(exposure: f32, venom: f32) -> f32 {
        exposure.clamp(0.0, 1.0) * (1.0 - venom.clamp(0.0, 1.0) * 0.72)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreyKind {
    Worm,
    Insect,
}

impl PreyKind {
    pub fn color(self) -> Color {
        match self {
            Self::Worm => Color::new(0.78, 0.38, 0.28, 1.0),
            Self::Insect => Color::new(0.88, 0.72, 0.24, 1.0),
        }
    }

    pub fn energy(self) -> f32 {
        match self {
            Self::Worm => 21.0,
            Self::Insect => 13.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Prey {
    pub kind: PreyKind,
    pub position: Vec2,
    pub age: f32,
}

#[derive(Clone, Debug)]
pub struct Egg {
    pub position: Vec2,
    pub genome: Genome,
    pub generation: u64,
    pub incubation: f32,
}

pub struct SalamanderAgent {
    pub id: u32,
    pub genome: Genome,
    pub model: Salamander3D,
    pub rig: PhysicsRig,
    pub energy: f32,
    pub hunger: f32,
    pub hydration: f32,
    pub age: f32,
    pub generation: u64,
    pub heart_bpm: f32,
    pub activity: Activity,
    pub heading: f32,
    pub swimming: bool,
    pub target: Vec2,
    pub reproduction_cooldown: f32,
    pub manual_target_time: f32,
}

impl SalamanderAgent {
    pub fn world_position(&self, bodies: &RigidBodySet) -> Vec2 {
        bodies.get(self.rig.torso)
            .map(|body| vec2(body.translation().x, body.translation().y))
            .unwrap_or(self.target)
    }

    pub fn display_position(&self, bodies: &RigidBodySet) -> Vec3 {
        let p = self.world_position(bodies);
        vec3(p.x, 0.0, p.y)
    }

    pub fn is_alive(&self) -> bool {
        self.energy > 0.0 && self.hydration > 0.025 && self.age < 720.0
    }

    pub fn status_label(&self) -> &'static str {
        self.activity.label()
    }
}

pub struct Ecosystem {
    pub environment: Environment,
    pub agents: Vec<SalamanderAgent>,
    pub prey: Vec<Prey>,
    pub eggs: Vec<Egg>,
    pub predator: PredatorThreat,
    pub selected_id: u32,
    pub time_scale: f32,
    pub elapsed: f32,
    pub total_births: u64,
    pub total_deaths: u64,
    next_id: u32,
    prey_spawn_timer: f32,
    reproduction_timer: f32,
    accumulator: f32,
    pipeline: PhysicsPipeline,
    integration: IntegrationParameters,
    islands: IslandManager,
    broad_phase: DefaultBroadPhase,
    narrow_phase: NarrowPhase,
    bodies: RigidBodySet,
    colliders: ColliderSet,
    joints: ImpulseJointSet,
    multibody_joints: MultibodyJointSet,
    ccd: CCDSolver,
}

impl Ecosystem {
    pub fn new(blueprint: &Blueprint) -> Self {
        let mut world = Self {
            environment: Environment::default(),
            agents: Vec::with_capacity(POPULATION_SIZE),
            prey: Vec::with_capacity(36),
            eggs: Vec::new(),
            predator: PredatorThreat::default(),
            selected_id: 0,
            time_scale: 1.0,
            elapsed: 0.0,
            total_births: 0,
            total_deaths: 0,
            next_id: 1,
            prey_spawn_timer: 0.0,
            reproduction_timer: 0.0,
            accumulator: 0.0,
            pipeline: PhysicsPipeline::new(),
            integration: IntegrationParameters::default(),
            islands: IslandManager::new(),
            broad_phase: BroadPhaseMultiSap::new(),
            narrow_phase: NarrowPhase::new(),
            bodies: RigidBodySet::new(),
            colliders: ColliderSet::new(),
            joints: ImpulseJointSet::new(),
            multibody_joints: MultibodyJointSet::new(),
            ccd: CCDSolver::new(),
        };
        world.integration.dt = FIXED_DT;
        world.integration.num_solver_iterations = std::num::NonZeroUsize::new(8).unwrap();
        world.create_boundaries();

        for i in 0..POPULATION_SIZE {
            let angle = i as f32 * std::f32::consts::TAU / POPULATION_SIZE as f32;
            let radius = 5.0 + (i % 3) as f32 * 1.35;
            let position = vec2(angle.cos() * radius, angle.sin() * radius);
            let mut genome = Genome::default_salamander();
            genome.mutate(0.045 + (i as f32 % 4.0) * 0.006);
            let id = world.allocate_agent_id();
            let agent = spawn_agent(
                id, genome, 0, position, blueprint,
                &mut world.bodies, &mut world.colliders, &mut world.joints,
            );
            world.agents.push(agent);
        }

        for _ in 0..36 {
            world.spawn_prey();
        }
        world.selected_id = world.agents.first().map(|a| a.id).unwrap_or(0);
        world
    }

    fn create_boundaries(&mut self) {
        let wall = 0.55;
        let h = WORLD_HALF_SIZE;
        for (center, half) in [
            (Vector2::new(-h, 0.0), Vector2::new(wall, h)),
            (Vector2::new(h, 0.0), Vector2::new(wall, h)),
            (Vector2::new(0.0, -h), Vector2::new(h, wall)),
            (Vector2::new(0.0, h), Vector2::new(h, wall)),
        ] {
            self.colliders.insert(
                ColliderBuilder::cuboid(half.x, half.y)
                    .translation(center)
                    .friction(0.65)
                    .build(),
            );
        }
    }

    fn allocate_agent_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn spawn_prey(&mut self) {
        let mut rng = rand::thread_rng();
        let kind = if rng.gen_bool(0.62) { PreyKind::Worm } else { PreyKind::Insect };
        let mut position = vec2(rng.gen_range(-18.0..18.0), rng.gen_range(-11.0..11.0));
        if self.environment.is_wet(position.x, position.y) {
            position.y += 3.5;
        }
        self.prey.push(Prey {
            kind,
            position,
            age: 0.0,
        });
    }

    pub fn set_time_scale(&mut self, speed: f32) {
        self.time_scale = if (speed - 1.0).abs() < 0.01 {
            1.0
        } else if (speed - 2.0).abs() < 0.01 {
            2.0
        } else {
            5.0
        };
    }

    pub fn selected(&self) -> Option<&SalamanderAgent> {
        self.agents.iter().find(|agent| agent.id == self.selected_id)
    }

    pub fn select_at(&mut self, position: Vec2, radius: f32) -> Option<u32> {
        let found = self.agents.iter()
            .map(|agent| (agent.id, agent.world_position(&self.bodies)))
            .filter(|(_, p)| (*p - position).length() <= radius)
            .min_by(|a, b| {
                (a.1 - position).length_squared().total_cmp(&(b.1 - position).length_squared())
            });
        if let Some((id, _)) = found {
            self.selected_id = id;
            Some(id)
        } else {
            None
        }
    }

    /// Avance la simulation avec un pas fixe, indépendamment du taux d'affichage.
    pub fn update(
        &mut self,
        frame_dt: f32,
        blueprint: &Blueprint,
        manual_input: Option<Vec2>,
        manual_target: Option<Vec2>,
    ) {
        let dt = frame_dt.clamp(0.0, 0.05) * self.time_scale;
        self.environment.update(dt);
        self.predator.update(dt, self.environment.day);
        self.elapsed += dt;
        self.accumulator = (self.accumulator + dt).min(FIXED_DT * MAX_SUBSTEPS as f32);

        if let Some(target) = manual_target {
            if let Some(agent) = self.agents.iter_mut().find(|a| a.id == self.selected_id) {
                agent.target = vec2(target.x.clamp(-WORLD_HALF_SIZE + 1.0, WORLD_HALF_SIZE - 1.0),
                                    target.y.clamp(-WORLD_HALF_SIZE + 1.0, WORLD_HALF_SIZE - 1.0));
                agent.manual_target_time = 8.0;
            }
        }

        while self.accumulator >= FIXED_DT {
            self.update_behaviour(FIXED_DT, manual_input);
            self.pipeline.step(
                &Vector2::new(0.0, 0.0),
                &self.integration,
                &mut self.islands,
                &mut self.broad_phase,
                &mut self.narrow_phase,
                &mut self.bodies,
                &mut self.colliders,
                &mut self.joints,
                &mut self.multibody_joints,
                &mut self.ccd,
                None,
                &(),
                &(),
            );
            self.resolve_food_and_hydration(FIXED_DT);
            self.accumulator -= FIXED_DT;
        }

        self.update_prey(dt);
        self.sync_models();
        self.update_eggs(dt, blueprint);
        self.reproduction_timer += dt;
        if self.prey.len() < 26 {
            self.prey_spawn_timer += dt;
            if self.prey_spawn_timer >= 3.8 {
                self.prey_spawn_timer = 0.0;
                self.spawn_prey();
            }
        }
        self.replace_dead(blueprint);
        self.try_reproduction(blueprint);
    }

    fn update_behaviour(&mut self, dt: f32, manual_input: Option<Vec2>) {
        let environment = &self.environment;
        let prey = &self.prey;
        let selected_id = self.selected_id;
        let predator = self.predator;

        for agent in &mut self.agents {
            agent.age += dt;
            agent.reproduction_cooldown = (agent.reproduction_cooldown - dt).max(0.0);
            let position = agent.world_position(&self.bodies);
            let wet = environment.is_wet(position.x, position.y);
            agent.swimming = wet;
            agent.model.update_with_traits(dt, agent.genome.eye_sensitivity);
            agent.manual_target_time = (agent.manual_target_time - dt).max(0.0);
            agent.model.position = vec3(position.x, 0.0, position.y);

            let mut desired = Vec2::ZERO;
            let mut manual_motion = false;
            if agent.id == selected_id {
                if let Some(input) = manual_input {
                    if input.length_squared() > 0.01 {
                        desired = input.normalize();
                        agent.target = position + desired * 5.0;
                        manual_motion = true;
                    }
                } else if agent.manual_target_time > 0.0 {
                    let delta = agent.target - position;
                    if delta.length_squared() > 0.12 {
                        desired = delta.normalize();
                        manual_motion = true;
                    } else {
                        agent.manual_target_time = 0.0;
                    }
                }
            }

            let predator_exposure = predator.exposure_at(position, agent.genome.fear_predators);
            let strike_risk = PredatorThreat::strike_risk(predator_exposure, agent.genome.venom_potency);

            if !manual_motion {
                if predator_exposure > 0.12 && agent.genome.fear_predators > 0.22 {
                    let escape = (position - predator.position).normalize_or_zero();
                    let escape_distance = 4.0 + agent.genome.fear_predators * 5.0;
                    agent.target = position + escape * escape_distance;
                    agent.activity = Activity::Fleeing;
                } else if agent.hydration < 0.42 && !wet {
                    agent.target = environment.nearest_wet_spot(position);
                    agent.activity = Activity::SeekingWater;
                } else if agent.energy < 18.0 && agent.hunger < 0.75 {
                    agent.activity = Activity::Resting;
                    agent.target = position;
                } else if agent.hunger > 0.28 || agent.energy < 62.0 {
                    let light_factor = if environment.day { 1.0 } else { 0.62 };
                    let vision_range = (4.0 + agent.genome.eye_sensitivity * 8.0)
                        * (0.65 + 0.35 * light_factor);
                    let vision_range_squared = vision_range * vision_range;
                    let nearest_prey = prey.iter()
                        .filter(|candidate| {
                            (candidate.position - position).length_squared() <= vision_range_squared
                        })
                        .min_by(|a, b| {
                            (a.position - position).length_squared()
                                .total_cmp(&(b.position - position).length_squared())
                        });
                    if let Some(target) = nearest_prey {
                        agent.target = target.position;
                        agent.activity = Activity::Hunting;
                    } else {
                        agent.activity = Activity::Exploring;
                        let wander = vec2(
                            (self.elapsed * 0.27 + agent.id as f32).sin(),
                            (self.elapsed * 0.21 + agent.id as f32 * 0.7).cos(),
                        );
                        agent.target = position + wander * 3.0;
                    }
                } else {
                    agent.activity = Activity::Exploring;
                    let wander = vec2((self.elapsed * 0.3 + agent.id as f32).sin(),
                                      (self.elapsed * 0.23 + agent.id as f32 * 0.7).cos());
                    agent.target = position + wander * 3.5;
                }
                let delta = agent.target - position;
                if delta.length_squared() > 0.01 {
                    desired = delta.normalize();
                }
            } else {
                agent.activity = if wet { Activity::Swimming } else { Activity::Exploring };
            }

            let base_speed = if wet { 2.3 } else { 1.45 };
            let hunt_drive = if agent.activity == Activity::Hunting {
                1.0 + agent.genome.aggression * 0.18
            } else {
                1.0
            };
            let speed = base_speed * hunt_drive;
            let resting = agent.activity == Activity::Resting;
            let current_activity = if desired.length_squared() > 0.01 {
                1.0
            } else if resting {
                0.05
            } else {
                0.28
            };
            let oxygen_efficiency = 0.72 + agent.genome.lung_capacity * 0.28;
            let cost = 0.016 * agent.genome.metabolic_rate
                * agent.genome.body_size.powi(2)
                * (0.62 + agent.genome.muscle_force * 0.55)
                * (1.0 + current_activity * 0.65)
                / oxygen_efficiency;
            let predation_cost = strike_risk * 0.42 * dt;
            let recovery = if resting { 0.42 * dt } else { 0.0 };
            agent.energy = (agent.energy - cost * dt - predation_cost + recovery).clamp(0.0, 100.0);
            agent.hunger = (agent.hunger + (0.005 + agent.genome.hunger_drive * 0.008) * dt).clamp(0.0, 1.0);
            if wet {
                agent.hydration = (agent.hydration + (0.20 + agent.genome.skin_perm * 0.17) * dt).clamp(0.0, 1.0);
                agent.activity = Activity::Swimming;
            } else {
                let dry_rate = (0.0015 + agent.genome.skin_perm * 0.006)
                    * (1.25 - environment.humidity)
                    * (1.0 + (environment.temperature - 20.0).max(0.0) * 0.045);
                agent.hydration = (agent.hydration - dry_rate * dt).clamp(0.0, 1.0);
            }

            if let Some(body) = self.bodies.get_mut(agent.rig.torso) {
                let velocity = *body.linvel();
                let desired_direction = if desired.length_squared() > 0.01 {
                    desired.normalize()
                } else {
                    Vec2::ZERO
                };
                let desired_velocity = Vector2::new(desired_direction.x * speed, desired_direction.y * speed);
                let propulsion = 5.0 + agent.genome.muscle_force * 6.0;
                let water_drag = if wet { 2.1 } else { 0.55 };
                let steering = (desired_velocity - velocity) * propulsion - velocity * water_drag;
                body.add_force(steering, true);
                if velocity.norm() > 0.04 {
                    agent.heading = velocity.y.atan2(velocity.x);
                    // Le rig Rapier pointe son axe +X vers la tête ; il tourne
                    // avec la direction de déplacement comme le modèle affiché.
                    body.set_rotation(rapier2d::na::UnitComplex::new(agent.heading), true);
                }
                agent.heart_bpm = 52.0 + velocity.norm() * 16.0 + agent.hunger * 20.0
                    + (1.0 - agent.hydration) * 12.0;
            }
            agent.model.swimming = wet;
            agent.rig.drive_cpg(&mut self.joints, self.elapsed, wet, agent.genome.muscle_force);
            let light_activity = if environment.day { agent.genome.activity_diurnal } else { 1.0 - agent.genome.activity_diurnal };
            agent.energy = (agent.energy - (1.0 - light_activity) * 0.0012 * dt).max(0.0);
        }
    }

    fn resolve_food_and_hydration(&mut self, dt: f32) {
        // Réservation immédiate : une proie ne peut nourrir qu'un seul individu
        // pendant cette étape de résolution, même si plusieurs colliders la touchent.
        let mut consumed = vec![false; self.prey.len()];
        for agent in &mut self.agents {
            let position = agent.world_position(&self.bodies);
            let nearest = self.prey.iter().enumerate()
                .filter(|(index, prey)| {
                    !consumed[*index] && (prey.position - position).length() < 0.62
                })
                .min_by(|(_, a), (_, b)| {
                    (a.position - position).length_squared()
                        .total_cmp(&(b.position - position).length_squared())
                })
                .map(|(index, prey)| (index, prey.kind.energy()));

            if let Some((index, energy)) = nearest {
                if agent.hunger > 0.08 || agent.energy < 88.0 {
                    consumed[index] = true;
                    agent.energy = (agent.energy + energy).min(100.0);
                    agent.hunger = (agent.hunger - 0.30).max(0.0);
                    agent.activity = Activity::Feeding;
                }
            }
            if self.environment.is_wet(position.x, position.y) {
                agent.hydration = (agent.hydration + 0.16 * dt).min(1.0);
            }
        }

        let mut index = 0;
        self.prey.retain(|_| {
            let keep = !consumed[index];
            index += 1;
            keep
        });
    }

    fn sync_models(&mut self) {
        for agent in &mut self.agents {
            let Some(torso) = self.bodies.get(agent.rig.torso) else {
                continue;
            };
            let torso_position = *torso.translation();
            let torso_angle = torso.rotation().angle();
            let velocity = *torso.linvel();
            if velocity.norm() > 0.05 {
                agent.heading = velocity.y.atan2(velocity.x);
            }
            agent.model.position = vec3(torso_position.x, 0.0, torso_position.y);
            agent.model.swimming = agent.swimming;

            // Convertit les positions du plan Rapier X/Y vers le repère local
            // du modèle 3D, dont la tête est orientée vers -X.
            let inverse_yaw = Quat::from_rotation_y(agent.heading - std::f32::consts::PI);
            let head_pose = local_rig_pose(
                &self.bodies, agent.rig.head, torso_position, torso_angle, inverse_yaw,
            );
            let tail_poses = [
                local_rig_pose(&self.bodies, agent.rig.tail[0], torso_position, torso_angle, inverse_yaw),
                local_rig_pose(&self.bodies, agent.rig.tail[1], torso_position, torso_angle, inverse_yaw),
            ];
            let limb_poses = [
                local_rig_pose(&self.bodies, agent.rig.limbs[0], torso_position, torso_angle, inverse_yaw),
                local_rig_pose(&self.bodies, agent.rig.limbs[1], torso_position, torso_angle, inverse_yaw),
                local_rig_pose(&self.bodies, agent.rig.limbs[2], torso_position, torso_angle, inverse_yaw),
                local_rig_pose(&self.bodies, agent.rig.limbs[3], torso_position, torso_angle, inverse_yaw),
            ];
            let tail_count = agent.model.bones.iter()
                .filter(|bone| bone.name.starts_with("Queue "))
                .count();

            for bone in &mut agent.model.bones {
                let articulation = if bone.name.starts_with("Crane")
                    || bone.name.starts_with("Mandibule")
                    || bone.name.starts_with("Arcade orbitaire")
                {
                    head_pose.map(|(center, angle)| (center, angle, vec3(-0.72, 0.0, 0.0)))
                } else if let Some(index) = bone.name.strip_prefix("Queue ")
                    .and_then(|value| value.parse::<usize>().ok())
                {
                    let tail_index = usize::from(index >= (tail_count + 1) / 2);
                    let pivot = if tail_index == 0 {
                        vec3(0.78, 0.0, 0.0)
                    } else {
                        vec3(1.33, 0.0, 0.0)
                    };
                    tail_poses[tail_index].map(|(center, angle)| (center, angle, pivot))
                } else if bone.name.starts_with("Patte avant")
                    || bone.name.starts_with("Doigt avant")
                    || bone.name.starts_with("Patte arriere")
                    || bone.name.starts_with("Doigt arriere")
                {
                    let side = if bone.name.contains("+1") { 1.0 } else { -1.0 };
                    let (limb_index, pivot) = if bone.name.starts_with("Patte avant")
                        || bone.name.starts_with("Doigt avant")
                    {
                        let index = if side > 0.0 { 0 } else { 1 };
                        (index, vec3(-0.34, 0.0, side * 0.29))
                    } else {
                        let index = if side > 0.0 { 2 } else { 3 };
                        (index, vec3(0.43, 0.0, side * 0.30))
                    };
                    limb_poses[limb_index].map(|(center, angle)| (center, angle, pivot))
                } else {
                    None
                };

                if let Some((center, angle, pivot)) = articulation {
                    let rotation = Quat::from_rotation_y(angle);
                    let displacement = center - pivot;
                    bone.start = pivot + displacement + rotation * (bone.rest_start - pivot);
                    bone.end = pivot + displacement + rotation * (bone.rest_end - pivot);
                }
            }
        }
    }

    fn update_prey(&mut self, dt: f32) {
        let mut rng = rand::thread_rng();
        for prey in &mut self.prey {
            prey.age += dt;
            if rng.gen_bool((dt * 0.45).clamp(0.0, 0.08) as f64) {
                prey.position += vec2(rng.gen_range(-0.25..0.25), rng.gen_range(-0.25..0.25));
            }
        }
        self.prey.retain(|prey| prey.age < 70.0
            && prey.position.x.abs() < WORLD_HALF_SIZE - 1.0
            && prey.position.y.abs() < WORLD_HALF_SIZE - 1.0);
    }

    fn try_reproduction(&mut self, _blueprint: &Blueprint) {
        if self.eggs.len() >= 5 || self.reproduction_timer < 2.0 {
            return;
        }
        let mut pair = None;
        'outer: for i in 0..self.agents.len() {
            if self.agents[i].energy < 78.0 || self.agents[i].age < 50.0
                || self.agents[i].reproduction_cooldown > 0.0 { continue; }
            let pos_i = self.agents[i].world_position(&self.bodies);
            for j in i + 1..self.agents.len() {
                if self.agents[j].energy < 70.0 || self.agents[j].age < 50.0
                    || self.agents[j].reproduction_cooldown > 0.0 { continue; }
                let pos_j = self.agents[j].world_position(&self.bodies);
                if (pos_i - pos_j).length() < 3.5 {
                    pair = Some((i, j, (pos_i + pos_j) * 0.5));
                    break 'outer;
                }
            }
        }
        if let Some((i, j, position)) = pair {
            let mut genome = Genome::crossover(&self.agents[i].genome, &self.agents[j].genome);
            genome.mutate(0.02);
            let generation = self.agents[i].generation.max(self.agents[j].generation) + 1;
            self.agents[i].energy -= 24.0;
            self.agents[j].energy -= 24.0;
            self.agents[i].reproduction_cooldown = 90.0;
            self.agents[j].reproduction_cooldown = 90.0;
            self.eggs.push(Egg {
                position,
                genome,
                generation,
                incubation: 18.0,
            });
            self.reproduction_timer = 0.0;
        }
    }

    fn update_eggs(&mut self, dt: f32, blueprint: &Blueprint) {
        for egg in &mut self.eggs {
            egg.incubation -= dt;
        }
        let ready: Vec<usize> = self.eggs.iter().enumerate()
            .filter_map(|(i, egg)| (egg.incubation <= 0.0).then_some(i))
            .collect();
        for index in ready.into_iter().rev() {
            let egg = self.eggs.remove(index);
            let replacement = self.agents.iter().enumerate()
                .min_by(|a, b| a.1.energy.total_cmp(&b.1.energy))
                .map(|(i, _)| i).unwrap_or(0);
            self.replace_agent(replacement, egg.genome, egg.generation, egg.position, blueprint);
            self.total_births += 1;
        }
    }

    fn replace_dead(&mut self, blueprint: &Blueprint) {
        let dead: Vec<usize> = self.agents.iter().enumerate()
            .filter_map(|(i, agent)| (!agent.is_alive()).then_some(i))
            .collect();
        for index in dead {
            let mut genome = self.agents[index].genome.clone();
            genome.mutate(0.045);
            let generation = self.agents[index].generation + 1;
            let position = vec2(
                ((self.next_id as f32) * 1.7).sin() * 9.0,
                ((self.next_id as f32) * 1.13).cos() * 9.0,
            );
            self.replace_agent(index, genome, generation, position, blueprint);
            self.total_deaths += 1;
            self.total_births += 1;
        }
    }

    fn replace_agent(&mut self, index: usize, genome: Genome, generation: u64, position: Vec2, blueprint: &Blueprint) {
        if index >= self.agents.len() { return; }
        let old_id = self.agents[index].id;
        let old_rig = &self.agents[index].rig;
        for handle in old_rig.all_bodies() {
            self.bodies.remove(
                handle, &mut self.islands, &mut self.colliders,
                &mut self.joints, &mut self.multibody_joints, true,
            );
        }
        let id = self.allocate_agent_id();
        let agent = spawn_agent(
            id, genome, generation, position, blueprint,
            &mut self.bodies, &mut self.colliders, &mut self.joints,
        );
        self.agents[index] = agent;
        if self.selected_id == old_id {
            self.selected_id = id;
        }
    }

    /// Crée un œuf issu d'un croisement demandé par l'utilisateur.
    /// L'éclosion remplace l'individu le moins énergique : la population reste constante.
    pub fn spawn_manual_offspring(&mut self, genome: Genome, _blueprint: &Blueprint) {
        let (position, generation) = self.agents
            .iter()
            .find(|agent| agent.id == self.selected_id)
            .map(|agent| {
                (
                    agent.world_position(&self.bodies) + vec2(0.8, 0.6),
                    agent.generation + 1,
                )
            })
            .unwrap_or((vec2(0.0, 0.0), self.generation_max() + 1));

        self.eggs.push(Egg {
            position,
            genome,
            generation,
            incubation: 2.5,
        });
    }

    pub fn mutate_generation(&mut self, blueprint: &Blueprint) {
        for index in 0..self.agents.len() {
            let genome = {
                let mut genome = self.agents[index].genome.clone();
                genome.mutate(0.10);
                genome
            };
            let generation = self.agents[index].generation + 1;
            let position = self.agents[index].world_position(&self.bodies);
            self.replace_agent(index, genome, generation, position, blueprint);
        }
    }

    pub fn agent_count(&self) -> usize {
        self.agents.len()
    }

    pub fn generation_max(&self) -> u64 {
        self.agents.iter().map(|a| a.generation).max().unwrap_or(0)
    }

    pub fn average_energy(&self) -> f32 {
        if self.agents.is_empty() { return 0.0; }
        self.agents.iter().map(|a| a.energy).sum::<f32>() / self.agents.len() as f32
    }

    pub fn agent_position(&self, id: u32) -> Option<Vec3> {
        self.agents.iter().find(|a| a.id == id).map(|a| a.display_position(&self.bodies))
    }
}

fn local_rig_pose(
    bodies: &RigidBodySet,
    handle: rapier2d::prelude::RigidBodyHandle,
    torso_position: Vector2<f32>,
    torso_angle: f32,
    inverse_yaw: Quat,
) -> Option<(Vec3, f32)> {
    let body = bodies.get(handle)?;
    let position = body.translation();
    let local_position = inverse_yaw
        * vec3(position.x - torso_position.x, 0.0, position.y - torso_position.y);
    let relative_angle = (body.rotation().angle() - torso_angle + std::f32::consts::PI)
        .rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    Some((local_position, relative_angle))
}

fn spawn_agent(
    id: u32,
    genome: Genome,
    generation: u64,
    position: Vec2,
    blueprint: &Blueprint,
    bodies: &mut RigidBodySet,
    colliders: &mut ColliderSet,
    joints: &mut ImpulseJointSet,
) -> SalamanderAgent {
    let rig = PhysicsRig::create(
        bodies, colliders, joints, Vector2::new(position.x, position.y),
        &genome, blueprint,
    );
    let mut model = Salamander3D::new(&genome, blueprint);
    let blink_phase = id as f32 * 0.91;
    model.blink_phase = blink_phase;
    SalamanderAgent {
        id,
        genome,
        model,
        rig,
        energy: 82.0,
        hunger: 0.12,
        hydration: 0.88,
        age: 0.0,
        generation,
        heart_bpm: 68.0,
        activity: Activity::Exploring,
        heading: 0.0,
        swimming: false,
        target: position,
        reproduction_cooldown: 0.0,
        manual_target_time: 0.0,
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn test_blueprint() -> Blueprint {
        Blueprint::load()
    }

    #[test]
    fn ecosystem_starts_with_exactly_twenty_agents() {
        let blueprint = test_blueprint();
        let world = Ecosystem::new(&blueprint);
        assert_eq!(world.agent_count(), POPULATION_SIZE);
        assert!(world.selected().is_some());
        assert_eq!(world.prey.len(), 36);
    }

    #[test]
    fn hatching_replaces_an_agent_without_changing_population_size() {
        let blueprint = test_blueprint();
        let mut world = Ecosystem::new(&blueprint);
        let population_before = world.agent_count();
        world.eggs.push(Egg {
            position: vec2(0.0, 0.0),
            genome: Genome::default_salamander(),
            generation: 1,
            incubation: 0.0,
        });

        world.update_eggs(0.0, &blueprint);

        assert_eq!(world.agent_count(), population_before);
        assert_eq!(world.total_births, 1);
    }

    #[test]
    fn dead_agent_is_replaced_to_preserve_population_size() {
        let blueprint = test_blueprint();
        let mut world = Ecosystem::new(&blueprint);
        let population_before = world.agent_count();
        world.agents[0].energy = 0.0;

        world.replace_dead(&blueprint);

        assert_eq!(world.agent_count(), population_before);
        assert_eq!(world.total_deaths, 1);
        assert_eq!(world.total_births, 1);
    }
}


#[cfg(test)]
mod predator_tests {
    use super::*;

    #[test]
    fn fear_increases_detection_range_of_an_active_predator() {
        let predator = PredatorThreat {
            position: vec2(0.0, 0.0),
            active: true,
            phase: 30.0,
        };
        let observed_at = vec2(7.5, 0.0);
        assert_eq!(predator.exposure_at(observed_at, 0.1), 0.0);
        assert!(predator.exposure_at(observed_at, 0.95) > 0.0);
    }

    #[test]
    fn venom_reduces_predation_risk() {
        let exposure = 0.85;
        let unprotected = PredatorThreat::strike_risk(exposure, 0.0);
        let high_venom = PredatorThreat::strike_risk(exposure, 0.95);
        assert!(high_venom < unprotected);
        assert!((0.0..=1.0).contains(&high_venom));
    }

    #[test]
    fn predator_is_active_only_during_daytime_pass_window() {
        let mut predator = PredatorThreat::default();
        predator.phase = 22.0;
        predator.update(0.1, true);
        assert!(predator.active);

        predator.update(0.1, false);
        assert!(!predator.active);
    }
}


#[cfg(test)]
mod feeding_tests {
    use super::*;

    #[test]
    fn one_prey_cannot_feed_two_salamanders_in_the_same_step() {
        let blueprint = Blueprint::load();
        let mut world = Ecosystem::new(&blueprint);
        world.prey.clear();
        world.prey.push(Prey {
            kind: PreyKind::Worm,
            position: vec2(0.0, 0.0),
            age: 0.0,
        });

        for index in 0..world.agents.len() {
            let handle = world.agents[index].rig.torso;
            let position = if index < 2 {
                Vector2::new(0.0, 0.0)
            } else {
                Vector2::new(12.0 + index as f32, 12.0)
            };
            world.bodies.get_mut(handle).unwrap().set_translation(position, true);
            world.agents[index].energy = 40.0;
            world.agents[index].hunger = 0.6;
        }

        let energy_before = world.agents[0].energy + world.agents[1].energy;
        world.resolve_food_and_hydration(0.0);
        let energy_after = world.agents[0].energy + world.agents[1].energy;

        assert_eq!(world.prey.len(), 0);
        assert!((energy_after - energy_before - PreyKind::Worm.energy()).abs() < 0.001);
        assert_eq!(
            [world.agents[0].activity, world.agents[1].activity]
                .iter()
                .filter(|activity| **activity == Activity::Feeding)
                .count(),
            1
        );
    }
}


#[cfg(test)]
mod resting_tests {
    use super::*;

    #[test]
    fn exhausted_but_hydrated_agent_enters_rest_and_recovers_energy() {
        let blueprint = Blueprint::load();
        let mut world = Ecosystem::new(&blueprint);
        let selected_id = world.selected_id;
        let selected_index = world.agents.iter().position(|agent| agent.id == selected_id).unwrap();
        world.agents[selected_index].energy = 8.0;
        world.agents[selected_index].hunger = 0.2;
        world.agents[selected_index].hydration = 0.95;

        world.update_behaviour(1.0, None);

        let agent = world.selected().unwrap();
        assert_eq!(agent.activity, Activity::Resting);
        assert!(agent.energy > 8.0);
    }
}


#[cfg(test)]
mod rig_orientation_tests {
    use super::*;

    #[test]
    fn physics_rig_places_head_and_forelimbs_ahead_of_hindlimbs_and_tail() {
        let blueprint = Blueprint::load();
        let world = Ecosystem::new(&blueprint);
        let agent = world.selected().unwrap();
        let torso = world.bodies.get(agent.rig.torso).unwrap().translation();
        let head = world.bodies.get(agent.rig.head).unwrap().translation();
        let tail_front = world.bodies.get(agent.rig.tail[0]).unwrap().translation();
        let tail_tip = world.bodies.get(agent.rig.tail[1]).unwrap().translation();
        let fore = world.bodies.get(agent.rig.limbs[0]).unwrap().translation();
        let hind = world.bodies.get(agent.rig.limbs[2]).unwrap().translation();

        assert!(head.x > torso.x, "la tête doit être du côté avant (+X)");
        assert!(fore.x > torso.x, "les membres avant doivent être près de la tête");
        assert!(hind.x < torso.x, "les membres arrière doivent être près du bassin");
        assert!(tail_front.x < torso.x, "la queue doit partir vers l'arrière (-X)");
        assert!(tail_tip.x < tail_front.x, "la pointe de la queue doit être derrière sa base");
    }
}


#[cfg(test)]
mod pose_sync_tests {
    use super::*;

    #[test]
    fn rapier_limb_translation_updates_visual_bone_pose() {
        let blueprint = Blueprint::load();
        let mut world = Ecosystem::new(&blueprint);
        let selected_index = world.agents.iter()
            .position(|agent| agent.id == world.selected_id)
            .unwrap();
        let torso_handle = world.agents[selected_index].rig.torso;
        let limb_handle = world.agents[selected_index].rig.limbs[0];
        let torso_position = *world.bodies.get(torso_handle).unwrap().translation();
        let bone_name = "Patte avant +1 Humerus";
        let initial_rest = world.agents[selected_index].model.bones.iter()
            .find(|bone| bone.name == bone_name)
            .unwrap()
            .rest_start;

        world.bodies.get_mut(limb_handle).unwrap().set_translation(
            torso_position + Vector2::new(1.2, 0.85),
            true,
        );
        world.sync_models();

        let updated = world.agents[selected_index].model.bones.iter()
            .find(|bone| bone.name == bone_name)
            .unwrap();
        assert_ne!(updated.start, initial_rest);
    }
}
