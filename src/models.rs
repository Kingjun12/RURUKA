#[derive(Debug, Clone)]
pub struct ActionEntry {
    pub id: String,
    pub animation: String,
    pub voice_folder: String,
    pub voice_files: Vec<String>,
    pub voice_cooldown_ms: u64,
}

#[derive(Debug, Clone)]
pub struct CharacterScale {
    pub default: f32,
    pub min: f32,
    pub max: f32,
}

#[derive(Debug, Clone)]
pub struct CharacterFile {
    pub character_id: String,
    pub display_name: String,
    pub avatar_type: String,
    pub avatar_path: String,
    pub default_action: String,
    pub scale: CharacterScale,
}

#[derive(Debug, Clone)]
pub struct AvatarScale {
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub step: f32,
}

#[derive(Debug, Clone)]
pub struct ChzzkConfig {
    pub enabled: bool,
    pub domain: String,
    pub required_keyword: String,
    pub fallback_window_title_scan: bool,
}

#[derive(Debug, Clone)]
pub struct AppFile {
    pub app_name: String,
    pub avatar_scale: AvatarScale,
    pub chzzk: ChzzkConfig,
}

#[derive(Debug, Clone)]
pub struct LoadedConfig {
    pub app: AppFile,
    pub character: CharacterFile,
    pub actions: Vec<ActionEntry>,
}

#[derive(Debug, Clone)]
pub struct RuntimeEvent {
    pub action_id: String,
    pub animation: String,
    pub selected_voice: Option<String>,
    pub reason: String,
}
