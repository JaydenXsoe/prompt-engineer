use crate::types::{AgentSpec};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct SpecValidation {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn validate_spec(spec: &AgentSpec) -> SpecValidation {
    let mut v = SpecValidation::default();
    if spec.name.trim().is_empty() { v.errors.push("spec.name must not be empty".into()); }
    if spec.goals.is_empty() { v.errors.push("spec.goals must contain at least one goal".into()); }

    // Duplicate tool names
    use std::collections::HashSet;
    let mut seen_tools = HashSet::new();
    for t in &spec.tools {
        if !seen_tools.insert(t.name.clone()) {
            v.warnings.push(format!("duplicate tool name: {}", t.name));
        }
        // Duplicate arg names per tool
        let mut seen_args = HashSet::new();
        for a in &t.args {
            if !seen_args.insert(a.name.clone()) {
                v.warnings.push(format!("duplicate arg '{}' in tool {}", a.name, t.name));
            }
            if a.description.is_none() {
                v.warnings.push(format!("arg '{}' in tool {} is missing description", a.name, t.name));
            }
        }
    }

    for inp in &spec.inputs {
        if inp.description.is_none() {
            v.warnings.push(format!("input '{}' is missing description", inp.name));
        }
    }

    // Duplicate constraints
    let mut seen_constraints = HashSet::new();
    for c in &spec.constraints {
        let lc = c.trim().to_lowercase();
        if !seen_constraints.insert(lc.clone()) {
            v.warnings.push(format!("duplicate constraint: {}", c));
        }
    }

    v
}

