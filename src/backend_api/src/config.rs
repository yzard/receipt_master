use serde::Deserialize;
use std::{
    io::Write,
    net::IpAddr,
    path::{Path, PathBuf},
};

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub general: General,
    pub inference: Inference,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct General {
    #[serde(default)]
    pub base_url: String,
    pub host: IpAddr,
    pub port: u16,
    pub jwt_secret: String,
    pub web_path: PathBuf,
    pub apk_path: PathBuf,
    pub timeout_seconds: u64,
    pub job_workers: usize,
    pub repair_attempts: usize,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inference {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub max_images: usize,
    pub image_pixel_budget: u64,
    pub receipt_output_tokens: u32,
    pub logo_output_tokens: u32,
    pub temperature: f64,
    pub seed: i64,
    pub thinking: Option<bool>,
}
fn normalize_base_url(value: &str) -> Result<&str, &'static str> {
    let path = value.strip_suffix('/').unwrap_or(value);
    if !path.is_empty()
        && (!path.starts_with('/')
            || path[1..].split('/').any(|part| {
                part.is_empty()
                    || !part
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            }))
    {
        return Err("general.base_url must be a path such as /receipts");
    }
    Ok(path)
}

impl Config {
    pub fn load(
        path: &Path,
        base_url: Option<&str>,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let text = std::fs::read_to_string(path)?;
        let Some(value) = base_url else {
            return Self::parse(&text);
        };
        let base = normalize_base_url(value)
            .map_err(|_| "Invalid BASE_URL: expected a path such as /receipts")?;
        let mut document = text
            .parse::<toml_edit::DocumentMut>()
            .map_err(|_| "Invalid TOML in config.toml")?;
        let general = document
            .get_mut("general")
            .and_then(toml_edit::Item::as_table_like_mut)
            .ok_or("Missing [general] in config.toml")?;
        if general.get("base_url").and_then(toml_edit::Item::as_str) == Some(base) {
            return Self::parse(&text);
        }
        let mut replacement = toml_edit::Value::from(base);
        if let Some(previous) = general.get("base_url").and_then(toml_edit::Item::as_value) {
            *replacement.decor_mut() = previous.decor().clone();
        }
        if let Some(item) = general.get_mut("base_url") {
            *item = toml_edit::Item::Value(replacement);
        } else {
            general.insert("base_url", toml_edit::Item::Value(replacement));
        }
        let updated = document.to_string();
        let config = Self::parse(&updated)?;
        // Same-directory rename keeps the previous configuration intact on failure.
        let mut pending =
            tempfile::NamedTempFile::new_in(path.parent().ok_or("Missing config directory")?)?;
        pending.write_all(updated.as_bytes())?;
        pending.as_file().sync_all()?;
        pending.persist(path)?;
        Ok(config)
    }

    pub fn parse(text: &str) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let mut c: Self = toml::from_str(text)?;
        c.general.base_url = normalize_base_url(&c.general.base_url)?.to_owned();
        let url = reqwest::Url::parse(&c.inference.base_url)?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || c.general.jwt_secret.trim().len() < 24
            || c.inference.api_key.trim().is_empty()
            || c.inference.api_key.trim() == c.general.jwt_secret.trim()
            || url.query().is_some()
            || url.fragment().is_some()
            || c.inference.api_key.contains(['\r', '\n'])
            || c.inference.model.trim().is_empty()
            || !(2..=256).contains(&c.inference.max_images)
            || c.inference.image_pixel_budget < c.inference.max_images as u64
            || c.inference.image_pixel_budget > 100_000_000
            || c.inference.receipt_output_tokens == 0
            || c.inference.logo_output_tokens == 0
            || !c.inference.temperature.is_finite()
            || !(0.0..=2.0).contains(&c.inference.temperature)
            || c.general.port == 0
            || !(1..=8).contains(&c.general.job_workers)
            || c.general.timeout_seconds == 0
            || c.general.repair_attempts > 2
        {
            return Err("Invalid backend API configuration".into());
        }
        Ok(c)
    }
}
