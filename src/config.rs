use std::{fs, path::Path};

use crate::models::{
    ActionEntry, AppFile, AvatarScale, CharacterFile, CharacterScale, ChzzkConfig, LoadedConfig,
};

pub fn load_all(base: &Path, character_id: &str) -> Result<LoadedConfig, String> {
    let app = parse_app(&read(base.join("config/app.toml"))?)?;
    let character = parse_character(&read(
        base.join(format!("config/characters/{character_id}/character.toml")),
    )?)?;
    let actions = parse_actions(&read(
        base.join(format!("config/characters/{character_id}/actions.toml")),
    )?)?;

    Ok(LoadedConfig {
        app,
        character,
        actions,
    })
}

fn read(path: impl AsRef<Path>) -> Result<String, String> {
    fs::read_to_string(path.as_ref()).map_err(|e| format!("read {}: {e}", path.as_ref().display()))
}

fn parse_key_value(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('[') {
        return None;
    }
    let mut split = trimmed.splitn(2, '=');
    let key = split.next()?.trim();
    let val = split.next()?.trim();
    Some((key, val))
}

fn unquote(v: &str) -> String {
    v.trim().trim_matches('"').to_string()
}

fn parse_bool(v: &str) -> bool {
    v.trim() == "true"
}

fn parse_f32(v: &str) -> f32 {
    v.trim().parse().unwrap_or(0.0)
}

fn parse_u64(v: &str) -> u64 {
    v.trim().parse().unwrap_or(0)
}

fn parse_string_list(v: &str) -> Vec<String> {
    v.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(unquote)
        .collect()
}

fn parse_app(text: &str) -> Result<AppFile, String> {
    let mut app_name = String::new();
    let mut scale = AvatarScale {
        min: 0.1,
        max: 2.5,
        default: 0.45,
        step: 0.05,
    };
    let mut chzzk = ChzzkConfig {
        enabled: true,
        domain: "chzzk.naver.com".into(),
        required_keyword: "루루카".into(),
        fallback_window_title_scan: true,
    };

    let mut section = String::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            section = t.trim_matches(&['[', ']'][..]).to_string();
            continue;
        }

        if let Some((k, v)) = parse_key_value(t) {
            match (section.as_str(), k) {
                ("", "app_name") => app_name = unquote(v),
                ("avatar_scale", "min") => scale.min = parse_f32(v),
                ("avatar_scale", "max") => scale.max = parse_f32(v),
                ("avatar_scale", "default") => scale.default = parse_f32(v),
                ("avatar_scale", "step") => scale.step = parse_f32(v),
                ("chzzk", "enabled") => chzzk.enabled = parse_bool(v),
                ("chzzk", "domain") => chzzk.domain = unquote(v),
                ("chzzk", "required_keyword") => chzzk.required_keyword = unquote(v),
                ("chzzk", "fallback_window_title_scan") => {
                    chzzk.fallback_window_title_scan = parse_bool(v)
                }
                _ => {}
            }
        }
    }

    if app_name.is_empty() {
        return Err("app_name missing".into());
    }

    Ok(AppFile {
        app_name,
        avatar_scale: scale,
        chzzk,
    })
}

fn parse_character(text: &str) -> Result<CharacterFile, String> {
    let mut character_id = String::new();
    let mut display_name = String::new();
    let mut avatar_type = String::new();
    let mut avatar_path = String::new();
    let mut default_action = String::new();
    let mut scale = CharacterScale {
        default: 0.45,
        min: 0.1,
        max: 2.5,
    };

    let mut section = String::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            section = t.trim_matches(&['[', ']'][..]).to_string();
            continue;
        }

        if let Some((k, v)) = parse_key_value(t) {
            match (section.as_str(), k) {
                ("", "character_id") => character_id = unquote(v),
                ("", "display_name") => display_name = unquote(v),
                ("", "avatar_type") => avatar_type = unquote(v.split('#').next().unwrap_or(v)),
                ("", "avatar_path") => avatar_path = unquote(v),
                ("", "default_action") => default_action = unquote(v),
                ("scale", "default") => scale.default = parse_f32(v),
                ("scale", "min") => scale.min = parse_f32(v),
                ("scale", "max") => scale.max = parse_f32(v),
                _ => {}
            }
        }
    }

    if character_id.is_empty() {
        return Err("character_id missing".into());
    }

    Ok(CharacterFile {
        character_id,
        display_name,
        avatar_type,
        avatar_path,
        default_action,
        scale,
    })
}

fn parse_actions(text: &str) -> Result<Vec<ActionEntry>, String> {
    let mut out = Vec::<ActionEntry>::new();
    let mut cur: Option<ActionEntry> = None;

    for line in text.lines() {
        let t = line.trim();
        if t == "[[actions]]" {
            if let Some(item) = cur.take() {
                out.push(item);
            }
            cur = Some(ActionEntry {
                id: String::new(),
                animation: String::new(),
                voice_folder: String::new(),
                voice_files: Vec::new(),
                voice_cooldown_ms: 0,
            });
            continue;
        }

        if let Some((k, v)) = parse_key_value(t) {
            if let Some(item) = &mut cur {
                match k {
                    "id" => item.id = unquote(v),
                    "animation" => item.animation = unquote(v),
                    "voice_folder" => item.voice_folder = unquote(v),
                    "voice_files" => item.voice_files = parse_string_list(v),
                    "voice_cooldown_ms" => item.voice_cooldown_ms = parse_u64(v),
                    _ => {}
                }
            }
        }
    }

    if let Some(item) = cur.take() {
        out.push(item);
    }
    if out.is_empty() {
        return Err("actions empty".into());
    }

    Ok(out)
}
