use serde::Deserialize;
use std::{fs, path::Path};

const EMBEDDED_BLUEPRINT: &str = include_str!("../species/amphibien_basal.json");

#[derive(Clone, Debug, Deserialize)]
pub struct Blueprint {
    pub species: String,
    pub proportions: Proportions,
    pub joint_limits: Vec<JointLimit>,
    pub hierarchy: Vec<BoneNode>,
    #[serde(default = "default_bone_density")]
    pub bone_density: f32,
    #[serde(default)]
    pub limb_segments_mm: LimbSegments,
}

fn default_bone_density() -> f32 { 1.05 }

#[derive(Clone, Debug, Deserialize)]
pub struct Proportions {
    pub trunk_length: f32,
    pub trunk_radius: f32,
    pub head_length: f32,
    pub head_radius: f32,
    pub tail_length: f32,
    pub tail_segments: usize,
    pub spine_segments: usize,
    pub rib_pairs: usize,
    pub foot_spread: f32,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct LimbSegments {
    pub fore_upper_mm: f32,
    pub fore_lower_mm: f32,
    pub hind_femur_mm: f32,
    pub hind_shin_mm: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct JointLimit {
    pub joint: String,
    pub min_deg: f32,
    pub max_deg: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BoneNode {
    pub name: String,
    pub parent: Option<String>,
    pub region: String,
}

impl Blueprint {
    /// Charge le JSON depuis le dossier du projet ; le JSON embarqué sert de secours.
    pub fn load() -> Self {
        let path = Path::new("species/amphibien_basal.json");
        let source = fs::read_to_string(path).unwrap_or_else(|_| EMBEDDED_BLUEPRINT.to_owned());
        serde_json::from_str(&source)
            .or_else(|_| serde_json::from_str(EMBEDDED_BLUEPRINT))
            .expect("Le blueprint amphibien_basal.json est invalide")
    }

    pub fn parent_of(&self, name: &str) -> Option<&str> {
        self.hierarchy.iter().find(|node| node.name == name)
            .and_then(|node| node.parent.as_deref())
    }

    pub fn region_of(&self, name: &str) -> Option<&str> {
        self.hierarchy.iter().find(|node| node.name == name)
            .map(|node| node.region.as_str())
    }

    pub fn joint_limit(&self, name: &str) -> Option<(f32, f32)> {
        self.joint_limits.iter().find(|limit| limit.joint == name)
            .map(|limit| (limit.min_deg, limit.max_deg))
    }
}
