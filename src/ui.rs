use macroquad::prelude::*;

/// Largeur unique du panneau : le viewport 3D et le menu la partagent.
pub const APP_BACKGROUND: Color = Color::new(0.961, 0.961, 0.969, 1.0); // #F5F5F7
pub const SIDE_PANEL_WIDTH: f32 = 360.0;
pub const APP_MARGIN: f32 = 20.0;
pub const VIEW_GAP: f32 = 16.0;
pub const TOP_BAR_HEIGHT: f32 = 72.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Skin,
    Skeleton,
    Blood,
    Respiratory,
    Digestive,
    Nervous,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteractionMode {
    Camera,
    Grab,
    Inspect,
}

#[derive(Clone, Copy, Debug)]
pub struct IndividualStatus {
    pub energy: f32,
    pub hunger: f32,
    pub hydration: f32,
    pub age: f32,
    pub heart_bpm: f32,
    pub swimming: bool,
}

pub struct UiAction {
    pub mutate: bool,
    pub crossover: bool,
    pub toggle_day: bool,
    pub time_scale: Option<f32>,
}

/// Polices intégrées dans l'exécutable ; chargées une seule fois au démarrage.
pub struct MenuFonts {
    pub regular: Font,
    pub semibold: Font,
}

impl MenuFonts {
    pub fn load() -> Result<Self, String> {
        let regular = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/Inter-Regular.ttf"))
            .map_err(|error| format!("Chargement Inter Regular impossible : {error:?}"))?;
        let semibold = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/Inter-SemiBold.ttf"))
            .map_err(|error| format!("Chargement Inter SemiBold impossible : {error:?}"))?;
        Ok(Self { regular, semibold })
    }
}

/// État non métier du menu : position de défilement uniquement.
#[derive(Default)]
pub struct MenuState {
    pub scroll_offset: f32,
}

pub fn panel_rect() -> Rect {
    let width = SIDE_PANEL_WIDTH.min((screen_width() - APP_MARGIN * 2.0).max(280.0));
    Rect::new(screen_width() - APP_MARGIN - width, 88.0, width, (screen_height() - 104.0).max(320.0))
}

pub fn scene_viewport() -> Rect {
    let panel = panel_rect();
    let x = APP_MARGIN;
    let y = 88.0;
    let right = panel.x - VIEW_GAP;
    let bottom = screen_height() - 24.0;
    Rect::new(x, y, (right - x).max(1.0), (bottom - y).max(1.0))
}

pub fn mouse_over_ui() -> bool {
    let (x, y) = mouse_position();
    !scene_viewport().contains(vec2(x, y))
}
