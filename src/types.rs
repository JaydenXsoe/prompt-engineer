use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSpec {
    pub name: String,
    pub description: Option<String>,
    pub goals: Vec<String>,
    #[serde(default)]
    pub inputs: Vec<InputField>,
    #[serde(default)]
    pub tools: Vec<ToolSpec>,
    #[serde(default)]
    pub constraints: Vec<String>,
    #[serde(default)]
    pub style: Option<Style>,
    #[serde(default)]
    pub safety: Option<Safety>,
    #[serde(default)]
    pub eval: Option<EvalCriteria>,
    #[serde(default)]
    pub output_schema: Option<OutputSchema>,
    #[serde(default)]
    pub examples: Vec<ExamplePair>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputField {
    pub name: String,
    pub r#type: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    pub purpose: String,
    #[serde(default)]
    pub args: Vec<ToolArg>,
    #[serde(default)]
    pub examples: Vec<ExamplePair>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolArg {
    pub name: String,
    pub r#type: String,
    pub description: Option<String>,
    #[serde(default)]
    pub required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Style {
    pub tone: Option<String>,
    pub verbosity: Option<String>,
    pub formatting: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Safety {
    #[serde(default)]
    pub rules: Vec<String>,
    #[serde(default)]
    pub red_lines: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalCriteria {
    #[serde(default)]
    pub acceptance: Vec<String>,
    #[serde(default)]
    pub metrics: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OutputSchema {
    JsonSchema { json_schema: String },
    Bullets { bullets: Vec<String> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamplePair {
    pub input: String,
    pub output: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptArtifacts {
    pub system_prompt: String,
    pub assistant_policy: String,
    pub user_template: String,
    pub metadata: serde_json::Value,
}

