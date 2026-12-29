use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ModelConfig {
    #[serde(default)]
    pub provider: Option<String>,
    pub name: String,
    #[serde(default = "default_temperature")]
    pub temperature: f32,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
    #[serde(default = "default_response_format")]
    pub response_format: String,
}

fn default_temperature() -> f32 {
    0.7
}

fn default_max_tokens() -> u32 {
    1000
}

fn default_response_format() -> String {
    "json_object".to_string()
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ProgramConfig {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default = "default_version")]
    pub version: String,
    pub model: ModelConfig,
    pub system_prompt: String,
    pub input_schema: serde_json::Value,
    pub output_schema: serde_json::Value,
    pub template: String,
    #[serde(default)]
    pub database: DatabaseConfig,
}

fn default_version() -> String {
    "1.0.0".to_string()
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct DatabaseConfig {
    #[serde(default)]
    pub path: Option<String>,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        DatabaseConfig { path: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimal_yaml_without_description_or_provider_parses() {
        let yaml = r#"name: minimal
model:
  name: gpt-4.1-mini
system_prompt: "Answer in JSON."
input_schema:
  type: object
output_schema:
  type: object
template: "Say hi"
"#;
        let cfg: ProgramConfig = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(cfg.name, "minimal");
        assert!(cfg.description.is_none());
        assert!(cfg.model.provider.is_none());
    }

    #[test]
    fn existing_examples_still_parse() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
        let mut parsed = 0;
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "yaml" || e == "yml") {
                let text = std::fs::read_to_string(&path).unwrap();
                let _: ProgramConfig = serde_yaml::from_str(&text)
                    .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                parsed += 1;
            }
        }
        assert!(parsed > 0);
    }
}
