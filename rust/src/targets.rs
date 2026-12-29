use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use reqwest::Url;
use scraper::Selector;
use serde::{Deserialize, Deserializer};

use crate::service::Sample;

pub type Targets = BTreeMap<String, Target>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    #[serde(deserialize_with = "parse_url")]
    pub url: Url,
    #[serde(default = "default_selector")]
    pub main_selector: String,
    pub approved: Option<Sample>,
    pub transform: Option<String>,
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
    }
    Ok(targets)
}
