use crate::models::ChzzkConfig;

pub fn should_trigger_chzzk_alert(chzzk: &ChzzkConfig, title: &str, url: &str) -> bool {
    if !chzzk.enabled {
        return false;
    }

    let on_target_domain = url.contains(&chzzk.domain)
        || (chzzk.fallback_window_title_scan && title.to_lowercase().contains("chzzk"));

    on_target_domain && !title.contains(&chzzk.required_keyword)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> ChzzkConfig {
        ChzzkConfig {
            enabled: true,
            domain: "chzzk.naver.com".to_string(),
            required_keyword: "루루카".to_string(),
            fallback_window_title_scan: true,
        }
    }

    #[test]
    fn triggers_when_domain_matches_and_keyword_missing() {
        let c = base();
        assert!(should_trigger_chzzk_alert(
            &c,
            "치지직 - 다른방송",
            "https://chzzk.naver.com/live/123"
        ));
    }

    #[test]
    fn does_not_trigger_when_keyword_present() {
        let c = base();
        assert!(!should_trigger_chzzk_alert(
            &c,
            "치지직 - 루루카 방송",
            "https://chzzk.naver.com/live/123"
        ));
    }
}
