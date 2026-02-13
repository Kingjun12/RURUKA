mod config;
mod engine;
mod models;
mod watcher;

use std::path::Path;

use crate::{engine::Engine, watcher::should_trigger_chzzk_alert};

fn arg_value(args: &[String], key: &str, default: &str) -> String {
    args.windows(2)
        .find(|w| w[0] == key)
        .map(|w| w[1].clone())
        .unwrap_or_else(|| default.to_string())
}

fn parse_u32(s: &str, default: u32) -> u32 {
    s.parse().unwrap_or(default)
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();

    let base_dir = arg_value(&args, "--base-dir", ".");
    let character = arg_value(&args, "--character", "ruruka");
    let ticks = parse_u32(&arg_value(&args, "--ticks", "5"), 5);
    let chzzk_title = arg_value(&args, "--chzzk-title", "치지직 - 다른방송");
    let chzzk_url = arg_value(&args, "--chzzk-url", "https://chzzk.naver.com/live/mock");

    let loaded = config::load_all(Path::new(&base_dir), &character)?;
    let chzzk_cfg = loaded.app.chzzk.clone();
    let mut engine = Engine::new(loaded);

    engine.validate()?;
    println!("[BOOT] {}", engine.summary_line());

    for idx in 0..ticks {
        let ev = engine.tick_next()?;
        println!(
            "[TICK:{}] action={} animation={} voice={:?} reason={}",
            idx + 1,
            ev.action_id,
            ev.animation,
            ev.selected_voice,
            ev.reason
        );
    }

    if should_trigger_chzzk_alert(&chzzk_cfg, &chzzk_title, &chzzk_url) {
        let alert = engine.chzzk_alert()?;
        println!(
            "[CHZZK_ALERT] action={} animation={} voice={:?} reason={}",
            alert.action_id, alert.animation, alert.selected_voice, alert.reason
        );
    } else {
        println!("[CHZZK_ALERT] skipped (keyword exists or not target domain)");
    }

    engine.change_scale(false);
    println!("[SCALE] down -> {:.2}", engine.current_scale());
    engine.change_scale(true);
    println!("[SCALE] up   -> {:.2}", engine.current_scale());

    Ok(())
}
