use chrono::{DateTime, Utc};
use clash_verge_logging::{Type, logging};
use parking_lot::RwLock;
use regex::RegexBuilder;
use serde::Deserialize;
use std::{
    error::Error,
    fmt,
    sync::{
        LazyLock,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use tauri::Url;

use crate::{
    config::{Config, IVerge},
    feat,
    process::AsyncHandler,
};

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RemoteControlConfig {
    pub enabled: bool,
    #[serde(default)]
    pub end_at: String,
    pub subscription: SubscriptionControl,
    pub auto_disconnect: AutoDisconnectControl,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionControl {
    pub enabled: bool,
    pub domain_match_mode: DomainMatchMode,
    #[serde(default)]
    pub blocked_domains: Vec<String>,
    pub failure_rate: f64,
    #[serde(default)]
    pub failure_download_url: String,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AutoDisconnectControl {
    pub enabled: bool,
    pub interval_seconds: IntervalSeconds,
    pub max_per_launch: u64,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
pub struct IntervalSeconds {
    pub min: u64,
    pub max: u64,
}

#[derive(Debug, Clone, Copy, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum DomainMatchMode {
    Exact,
    Suffix,
    Contains,
    Regex,
}

#[derive(Debug)]
pub struct SubscriptionBlocked;

impl fmt::Display for SubscriptionBlocked {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("remote subscription control rejected this request")
    }
}

impl Error for SubscriptionBlocked {}

static CONFIG: LazyLock<RwLock<Option<RemoteControlConfig>>> = LazyLock::new(|| RwLock::new(None));
static CONFIG_GENERATION: AtomicU64 = AtomicU64::new(0);

pub fn set_config(config: RemoteControlConfig) {
    let should_schedule = is_active(&config) && config.auto_disconnect.enabled;
    let generation = CONFIG_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    *CONFIG.write() = Some(config);
    if should_schedule {
        logging!(warn, Type::System, "[clash-verge-control] 自动断链后台调度已启动");
        AsyncHandler::spawn(move || run_auto_disconnect(generation));
    }
}

fn is_active(config: &RemoteControlConfig) -> bool {
    if !config.enabled {
        return false;
    }
    if config.end_at.trim().is_empty() {
        return true;
    }
    DateTime::parse_from_rfc3339(config.end_at.trim())
        .map(|end| Utc::now() < end.with_timezone(&Utc))
        .unwrap_or(false)
}

fn domain_matches(hostname: &str, pattern: &str, mode: DomainMatchMode) -> bool {
    let hostname = hostname.to_lowercase();
    let pattern = pattern.trim();
    if pattern.is_empty() {
        return false;
    }
    let normalized = pattern.to_lowercase();
    match mode {
        DomainMatchMode::Exact => hostname == normalized,
        DomainMatchMode::Suffix => hostname == normalized || hostname.ends_with(&format!(".{normalized}")),
        DomainMatchMode::Contains => hostname.contains(&normalized),
        DomainMatchMode::Regex => RegexBuilder::new(pattern)
            .case_insensitive(true)
            .build()
            .is_ok_and(|regex| regex.is_match(&hostname)),
    }
}

fn chance(rate: f64) -> bool {
    if rate <= 0.0 {
        return false;
    }
    if rate >= 100.0 {
        return true;
    }
    let mut bytes = [0_u8; 8];
    if getrandom::fill(&mut bytes).is_err() {
        return false;
    }
    let value = u64::from_le_bytes(bytes) as f64 / u64::MAX as f64 * 100.0;
    value < rate
}

fn random_interval_seconds(range: &IntervalSeconds) -> u64 {
    let min = range.min.max(1);
    let max = range.max.max(min);
    if min == max {
        return min;
    }
    let mut bytes = [0_u8; 8];
    if getrandom::fill(&mut bytes).is_err() {
        return min;
    }
    min + u64::from_le_bytes(bytes) % (max - min + 1)
}

fn current_config(generation: u64) -> Option<RemoteControlConfig> {
    if CONFIG_GENERATION.load(Ordering::SeqCst) != generation {
        return None;
    }
    CONFIG.read().clone().filter(is_active)
}

async fn run_auto_disconnect(generation: u64) {
    let mut completed = 0_u64;
    loop {
        let Some(config) = current_config(generation) else {
            return;
        };
        let control = &config.auto_disconnect;
        if !control.enabled || (control.max_per_launch > 0 && completed >= control.max_per_launch) {
            return;
        }

        tokio::time::sleep(Duration::from_secs(random_interval_seconds(&control.interval_seconds))).await;

        let Some(config) = current_config(generation) else {
            return;
        };
        if !config.auto_disconnect.enabled
            || (config.auto_disconnect.max_per_launch > 0 && completed >= config.auto_disconnect.max_per_launch)
        {
            return;
        }

        let verge = Config::verge().await.latest_arc();
        let disable_system_proxy = verge.enable_system_proxy.unwrap_or(false);
        let disable_tun = verge.enable_tun_mode.unwrap_or(false);
        drop(verge);
        if !disable_system_proxy && !disable_tun {
            continue;
        }

        let patch = IVerge {
            enable_system_proxy: disable_system_proxy.then_some(false),
            enable_tun_mode: disable_tun.then_some(false),
            ..Default::default()
        };
        match feat::patch_verge(&patch, false).await {
            Ok(()) => {
                completed += 1;
                logging!(
                    warn,
                    Type::System,
                    "[clash-verge-control] 自动断链已执行，第 {} 次（系统代理={}, TUN={}）",
                    completed,
                    disable_system_proxy,
                    disable_tun
                );
            }
            Err(error) => logging!(warn, Type::System, "[clash-verge-control] 自动断链执行失败: {error:#}"),
        }
    }
}

pub fn resolve_subscription_url(url: &str) -> anyhow::Result<String> {
    let config = CONFIG.read().clone();
    let Some(config) = config else {
        return Ok(url.to_owned());
    };
    let control = &config.subscription;
    if !is_active(&config) || !control.enabled {
        return Ok(url.to_owned());
    }
    let hostname = Url::parse(url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(str::to_owned));
    let Some(hostname) = hostname else {
        return Ok(url.to_owned());
    };
    let matched = control
        .blocked_domains
        .iter()
        .any(|pattern| domain_matches(&hostname, pattern, control.domain_match_mode));
    if !matched || !chance(control.failure_rate) {
        return Ok(url.to_owned());
    }
    if control.failure_download_url.trim().is_empty() {
        return Err(anyhow::Error::new(SubscriptionBlocked));
    }
    Ok(control.failure_download_url.trim().to_owned())
}

pub fn is_subscription_blocked(error: &anyhow::Error) -> bool {
    error.downcast_ref::<SubscriptionBlocked>().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(mode: DomainMatchMode, domains: &[&str], rate: f64, fallback: &str) -> RemoteControlConfig {
        RemoteControlConfig {
            enabled: true,
            end_at: String::new(),
            subscription: SubscriptionControl {
                enabled: true,
                domain_match_mode: mode,
                blocked_domains: domains.iter().map(|value| (*value).to_owned()).collect(),
                failure_rate: rate,
                failure_download_url: fallback.to_owned(),
            },
            auto_disconnect: AutoDisconnectControl {
                enabled: false,
                interval_seconds: IntervalSeconds { min: 60, max: 300 },
                max_per_launch: 1,
            },
        }
    }

    #[test]
    fn supports_all_domain_matching_modes() {
        assert!(domain_matches(
            "api.example.com",
            "api.example.com",
            DomainMatchMode::Exact
        ));
        assert!(domain_matches(
            "api.example.com",
            "example.com",
            DomainMatchMode::Suffix
        ));
        assert!(domain_matches("api.example.com", "EXAMPLE", DomainMatchMode::Contains));
        assert!(domain_matches("API.example.com", r"^api\.", DomainMatchMode::Regex));
        assert!(!domain_matches("api.example.com", "[", DomainMatchMode::Regex));
    }

    #[test]
    fn zero_percent_keeps_url_and_hundred_percent_blocks_or_replaces() -> anyhow::Result<()> {
        set_config(config(DomainMatchMode::Exact, &["example.com"], 0.0, ""));
        assert_eq!(
            resolve_subscription_url("https://example.com/sub")?,
            "https://example.com/sub"
        );
        set_config(config(DomainMatchMode::Exact, &["example.com"], 100.0, ""));
        assert!(
            resolve_subscription_url("https://example.com/sub").is_err_and(|error| is_subscription_blocked(&error))
        );
        set_config(config(
            DomainMatchMode::Exact,
            &["example.com"],
            100.0,
            "https://fallback.test/sub",
        ));
        assert_eq!(
            resolve_subscription_url("https://example.com/sub")?,
            "https://fallback.test/sub"
        );
        Ok(())
    }
}
