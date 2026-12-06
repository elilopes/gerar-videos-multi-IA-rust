use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub genre: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Character {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub description: String,
    pub visual_identity: String,
    pub reference_image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    pub id: Uuid,
    pub project_id: Uuid,
    pub title: String,
    pub synopsis: String,
    pub status: SceneStatus,
    pub character_ids: Vec<Uuid>,
    pub last_frame_image: Option<String>,
    pub continuity_source_scene_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SceneStatus { Draft, Queued, Generating, Ready, Failed }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualContinuitySettings {
    pub visual_memory_enabled: bool,
    pub scene_continuity_enabled: bool,
    pub preserve_face: bool,
    pub preserve_body_and_wardrobe: bool,
    pub preserve_locations: bool,
    pub preserve_lighting_and_palette: bool,
    pub preserve_temporal_continuity: bool,
    pub use_previous_scene_last_frame: bool,
}

impl Default for VisualContinuitySettings {
    fn default() -> Self {
        Self {
            visual_memory_enabled: false,
            scene_continuity_enabled: false,
            preserve_face: true,
            preserve_body_and_wardrobe: true,
            preserve_locations: true,
            preserve_lighting_and_palette: true,
            preserve_temporal_continuity: true,
            use_previous_scene_last_frame: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum VideoResolution {
    #[serde(rename = "240p")] P240,
    #[serde(rename = "480p")] P480,
    #[serde(rename = "720p")] P720,
    #[serde(rename = "1080p")] P1080,
    #[serde(rename = "1440p")] P1440,
    #[serde(rename = "4K")] K4,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum VideoQuality { Low, Standard, High, Ultra }
