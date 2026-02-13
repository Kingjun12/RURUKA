use std::collections::HashMap;

use crate::models::{ActionEntry, LoadedConfig, RuntimeEvent};

pub struct Engine {
    config: LoadedConfig,
    last_voice_by_action: HashMap<String, usize>,
    cooldown_until_tick: HashMap<String, u64>,
    tick: u64,
    current_scale: f32,
    round_robin_idx: usize,
}

impl Engine {
    pub fn new(config: LoadedConfig) -> Self {
        let min = config.app.avatar_scale.min.max(config.character.scale.min);
        let max = config.app.avatar_scale.max.min(config.character.scale.max);
        let current_scale = config.character.scale.default.max(min).min(max);

        Self {
            config,
            last_voice_by_action: HashMap::new(),
            cooldown_until_tick: HashMap::new(),
            tick: 0,
            current_scale,
            round_robin_idx: 0,
        }
    }

    pub fn current_scale(&self) -> f32 {
        self.current_scale
    }

    pub fn change_scale(&mut self, grow: bool) {
        let min = self.config.app.avatar_scale.min;
        let max = self.config.app.avatar_scale.max;
        let step = self.config.app.avatar_scale.step.max(0.01);
        if grow {
            self.current_scale = (self.current_scale + step).min(max);
        } else {
            self.current_scale = (self.current_scale - step).max(min);
        }
    }

    pub fn chzzk_alert(&mut self) -> Result<RuntimeEvent, String> {
        self.tick += 1;
        self.emit_action("chzzk_alert", "chzzk-rule")
    }

    pub fn tick_next(&mut self) -> Result<RuntimeEvent, String> {
        self.tick += 1;
        let picks = ["idle", "walk", "greet"];
        let action_id = picks[self.round_robin_idx % picks.len()];
        self.round_robin_idx += 1;
        self.emit_action(action_id, "tick")
    }

    fn emit_action(&mut self, action_id: &str, reason: &str) -> Result<RuntimeEvent, String> {
        let action = self
            .config
            .actions
            .iter()
            .find(|a| a.id == action_id)
            .ok_or_else(|| format!("action not found: {action_id}"))?
            .clone();

        if let Some(until) = self.cooldown_until_tick.get(action_id) {
            if *until > self.tick {
                return Ok(RuntimeEvent {
                    action_id: action.id,
                    animation: action.animation,
                    selected_voice: None,
                    reason: format!("{reason}:cooldown"),
                });
            }
        }

        let selected_voice = self.pick_voice(&action);

        if action.voice_cooldown_ms > 0 {
            let cooldown_ticks = (action.voice_cooldown_ms / 1000).max(1);
            self.cooldown_until_tick
                .insert(action.id.clone(), self.tick + cooldown_ticks);
        }

        Ok(RuntimeEvent {
            action_id: action.id,
            animation: action.animation,
            selected_voice,
            reason: reason.to_string(),
        })
    }

    fn pick_voice(&mut self, action: &ActionEntry) -> Option<String> {
        if action.voice_files.is_empty() || action.voice_folder.is_empty() {
            return None;
        }

        let last_idx = self
            .last_voice_by_action
            .get(&action.id)
            .copied()
            .unwrap_or(usize::MAX);
        let mut idx = if last_idx == usize::MAX {
            0
        } else {
            last_idx + 1
        };
        if !action.voice_files.is_empty() {
            idx %= action.voice_files.len();
        }

        self.last_voice_by_action.insert(action.id.clone(), idx);
        let picked = action.voice_files.get(idx)?.to_string();
        Some(format!("{}/{}", action.voice_folder, picked))
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.config.actions.is_empty() {
            return Err("actions is empty".into());
        }
        for required in ["idle", "walk", "chzzk_alert"] {
            if !self.config.actions.iter().any(|a| a.id == required) {
                return Err(format!("missing required action: {required}"));
            }
        }
        Ok(())
    }

    pub fn summary_line(&self) -> String {
        format!(
            "app={} character={} ({}) avatar_type={} avatar_path={} default_action={} scale={:.2}",
            self.config.app.app_name,
            self.config.character.display_name,
            self.config.character.character_id,
            self.config.character.avatar_type,
            self.config.character.avatar_path,
            self.config.character.default_action,
            self.current_scale
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::config;

    use super::*;

    #[test]
    fn load_and_validate() {
        let cfg = config::load_all(std::path::Path::new("."), "ruruka").expect("load config");
        let engine = Engine::new(cfg);
        engine.validate().expect("validate");
    }

    #[test]
    fn scale_changes() {
        let cfg = config::load_all(std::path::Path::new("."), "ruruka").expect("load config");
        let mut engine = Engine::new(cfg);
        let start = engine.current_scale();
        engine.change_scale(false);
        assert!(engine.current_scale() <= start);
        engine.change_scale(true);
    }
}
