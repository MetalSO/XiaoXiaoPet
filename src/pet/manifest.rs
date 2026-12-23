use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub struct Clip {
    pub frames: Vec<String>,
    pub fps: f32,
    #[serde(rename = "loop", default)]
    pub looping: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub default_scale: Option<f64>,
    pub image: String,
    pub bubble_lines: Vec<String>,
    pub idle_actions: Vec<String>,
    #[serde(default)]
    pub actions: BTreeMap<String, Clip>,
    #[serde(default)]
    pub on: BTreeMap<String, String>,
}

impl Manifest {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let manifest: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        for (event, name) in &manifest.on {
            if !matches!(event.as_str(), "click" | "drag") {
                return Err(format!("unknown event {event}"));
            }
            if !manifest.actions.contains_key(name) {
                return Err(format!("unknown action {name} for {event}"));
            }
        }
        for (name, clip) in &manifest.actions {
            if clip.frames.is_empty() || !clip.fps.is_finite() || clip.fps <= 0. {
                return Err(format!("invalid frames or fps for {name}"));
            }
        }
        Ok(manifest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_bindings_and_clips() {
        for field in [
            r#""on":{"drag":"missing"}"#,
            r#""on":{"typo":"wave"},"actions":{"wave":{"frames":["a"],"fps":1}}"#,
            r#""actions":{"wave":{"frames":[],"fps":1}}"#,
            r#""actions":{"wave":{"frames":["a"],"fps":0}}"#,
        ] {
            let json = format!(r#"{{"image":"a","bubbleLines":[],"idleActions":[],{field}}}"#);
            assert!(Manifest::parse(json.as_bytes()).is_err(), "{field}");
        }
    }
}
