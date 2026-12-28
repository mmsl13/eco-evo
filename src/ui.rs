use macroquad::prelude::*;

/// Systemes anatomiques accessibles depuis le menu permanent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Skin,
    Skeleton,
    Blood,
    Respiratory,
    Digestive,
}

/// Outil actif dans le viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteractionMode {
    Camera,
    Grab,
    Inspect,
}

/// Actions renvoyees au moteur principal par le menu.
pub struct UiAction {
    pub mutate: bool,
    pub crossover: bool,
    pub toggle_day: bool,
}

/// Zone de simulation : le menu est reserve a droite et en haut.
pub fn scene_viewport() -> Rect {
    let width = (screen_width() - 382.0).max(520.0);
    let height = (screen_height() - 132.0).max(420.0);
    Rect::new(24.0, 88.0, width, height)
}

pub fn mouse_over_ui() -> bool {
    let (x, y) = mouse_position();
    !scene_viewport().contains(vec2(x, y))
}
