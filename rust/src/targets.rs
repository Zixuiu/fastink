use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use reqwest::Url;
use scraper::Selector;
use serde::{Deserialize, Deserializer, Serialize};

use crate::service::Sample;

pub type Targets = BTreeMap<String, Target>;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_env: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub click: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait_selector: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
    /// Type `type_text` through the engine's human behavior layer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_text: Option<String>,
    /// Scroll this many pixels through the inertial wheel plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scroll: Option<i64>,
    /// Route click/fill/type/scroll through the built-in human behavior layer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub humanize: Option<bool>,
    /// Deterministic seed for the behavior layer (defaults to action index).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub humanize_seed: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    #[serde(deserialize_with = "parse_url")]
    pub url: Url,
    #[serde(default = "default_selector")]
    pub main_selector: String,
    pub approved: Option<Sample>,
    pub transform: Option<String>,
    pub actions: Option<Vec<Action>>,
    #[serde(default)]
    pub allow_images: bool,
    /// Per-target L0 cache TTL in seconds; 0 disables caching for this target.
    pub ttl_seconds: Option<u64>,
}

fn parse_url<'de, D: Deserializer<'de>>(input: D) -> Result<Url, D::Error> {
    let url = String::deserialize(input)?;
    Url::parse(&url).map_err(|_| serde::de::Error::custom("Invalid target URL"))
}

fn default_selector() -> String {
    "main".into()
}

pub fn load(path: &Path) -> Result<Targets, Box<dyn std::error::Error>> {
    let targets: Targets = serde_json::from_slice(&fs::read(path)?)?;
    for (name, target) in &targets {
        if name.is_empty()
            || name.len() > 64
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return Err(
                "Target names must use 1–64 ASCII letters, digits, dashes or underscores".into(),
            );
        }
        let url = &target.url;
        if !matches!(url.scheme(), "http" | "https")
            || url.host().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
            || url.as_str().len() > 2048
        {
            return Err(format!("Invalid HTTP(S) URL for target {name}").into());
        }
        if target.main_selector.len() > 512 || Selector::parse(&target.main_selector).is_err() {
            return Err(format!("Invalid main selector for target {name}").into());
        }
        if target
            .approved
            .as_ref()
            .is_some_and(|sample| !sample.valid())
            || target
                .transform
                .as_ref()
                .is_some_and(|source| source.is_empty() || source.len() > 32768)
        {
            return Err(format!("Invalid approved output or transform for target {name}").into());
        }
        if target.ttl_seconds.is_some_and(|ttl| ttl > 86_400) {
            return Err(format!("Target {name} ttl_seconds must be 0 to 86400").into());
        }
        if let Some(actions) = &target.actions {
            if actions.is_empty() || actions.len() > 20 {
                return Err(format!("Target {name} supports 1 to 20 actions").into());
            }
            for action in actions {
                if let Some(selector) = &action.fill {
                    if selector.len() > 512 || Selector::parse(selector).is_err() {
                        return Err(format!("Invalid fill selector for target {name}").into());
                    }
                    if action.value.is_none() && action.value_env.is_none() {
                        return Err(format!(
                            "Fill action for target {name} needs value or value_env"
                        )
                        .into());
                    }
                    if action
                        .value_env
                        .as_ref()
                        .is_some_and(|name| name.is_empty() || name.len() > 128)
                    {
                        return Err(format!("Invalid value_env for target {name}").into());
                    }
                } else if let Some(selector) = &action.click {
                    if selector.len() > 512 || Selector::parse(selector).is_err() {
                        return Err(format!("Invalid click selector for target {name}").into());
                    }
                } else if let Some(selector) = &action.wait_selector {
                    if selector.len() > 512 || Selector::parse(selector).is_err() {
                        return Err(format!("Invalid wait selector for target {name}").into());
                    }
                } else if let Some(text) = &action.type_text {
                    if text.is_empty() || text.chars().count() > 512 {
                        return Err(format!("Invalid type_text for target {name}").into());
                    }
                } else if let Some(delta) = action.scroll {
                    if delta == 0 || delta.unsigned_abs() > 20_000 {
                        return Err(format!("Invalid scroll delta for target {name}").into());
                    }
                } else if action.wait_ms.is_none() {
                    return Err(format!("Action for target {name} needs fill, click, type_text, scroll, wait_selector or wait_ms").into());
                }
                if action.wait_ms.is_some_and(|ms| ms > 30_000)
                    || action.timeout_ms.is_some_and(|ms| ms > 30_000)
                {
                    return Err(format!("Action timeout for target {name} is too long").into());
                }
            }
        }
    }
    Ok(targets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_rejects_invalid_actions() {
        let directory =
            std::env::temp_dir().join(format!("fastink-targets-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("targets.json");
        fs::write(
            &path,
            r#"{"ok":{"url":"https://example.com","main_selector":"body","actions":[{"fill":"input","value_env":"EMAIL"},{"click":"button"},{"wait_ms":100}]}}"#,
        )
        .unwrap();
        let targets = load(&path).unwrap();
        assert_eq!(targets["ok"].actions.as_ref().unwrap().len(), 3);
        fs::write(
            &path,
            r#"{"bad":{"url":"https://example.com","actions":[{"fill":"input"}]}}"#,
        )
        .unwrap();
        assert!(load(&path).is_err());
        fs::write(
            &path,
            r#"{"cached":{"url":"https://example.com","ttl_seconds":0},"slow":{"url":"https://example.com","ttl_seconds":86400}}"#,
        )
        .unwrap();
        let targets = load(&path).unwrap();
        assert_eq!(targets["cached"].ttl_seconds, Some(0));
        assert_eq!(targets["slow"].ttl_seconds, Some(86400));
        fs::write(
            &path,
            r#"{"bad":{"url":"https://example.com","ttl_seconds":86401}}"#,
        )
        .unwrap();
        assert!(load(&path).is_err());
        fs::write(
            &path,
            r#"{"human":{"url":"https://example.com","actions":[{"click":"button","humanize":true,"humanize_seed":7},{"type_text":"hello"},{"scroll":600}]}}"#,
        )
        .unwrap();
        let targets = load(&path).unwrap();
        let actions = targets["human"].actions.as_ref().unwrap();
        assert_eq!(actions.len(), 3);
        assert_eq!(actions[0].humanize, Some(true));
        assert_eq!(actions[0].humanize_seed, Some(7));
        assert_eq!(actions[1].type_text.as_deref(), Some("hello"));
        assert_eq!(actions[2].scroll, Some(600));
        fs::write(
            &path,
            r#"{"bad":{"url":"https://example.com","actions":[{"scroll":0}]}}"#,
        )
        .unwrap();
        assert!(load(&path).is_err());
        fs::remove_dir_all(&directory).ok();
    }
}
