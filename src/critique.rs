use crate::types::PromptArtifacts;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CritiqueReport {
    pub scores: Scores,
    pub issues: Vec<String>,
    pub suggestions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scores {
    pub clarity: u8,
    pub coverage: u8,
    pub constraints: u8,
    pub safety: u8,
    pub verifiability: u8,
}

pub fn critique(art: &PromptArtifacts) -> CritiqueReport {
    let mut issues = Vec::new();
    let mut suggestions = Vec::new();

    let mut clarity = 8u8;
    let mut coverage = 8u8;
    let mut constraints = 7u8;
    let mut safety = 7u8;
    let mut verifiability = 7u8;

    if !art.system_prompt.to_lowercase().contains("goals:") {
        issues.push("System prompt missing explicit Goals section".into());
        suggestions.push("Add 'Goals:' section with bullet list".into());
        clarity = clarity.saturating_sub(2);
        coverage = coverage.saturating_sub(2);
    }
    if !art.assistant_policy.to_lowercase().contains("checklist") {
        issues.push("Assistant policy lacks an explicit checklist".into());
        suggestions.push("Add a Quality Checklist with must/should items".into());
        verifiability = verifiability.saturating_sub(2);
    }
    if art.user_template.to_lowercase().contains("<<instructions>>") == false {
        issues.push("User template missing clear instruction marker".into());
        suggestions.push("Introduce '<<INSTRUCTIONS>>' marker".into());
        clarity = clarity.saturating_sub(1);
    }
    if !(art.system_prompt.to_lowercase().contains("constraints:") || art.assistant_policy.to_lowercase().contains("do not")) {
        issues.push("Constraints not clearly stated".into());
        suggestions.push("Add 'Constraints:' with enforceable, testable rules".into());
        constraints = constraints.saturating_sub(3);
    }
    if !(art.system_prompt.to_lowercase().contains("safety") || art.system_prompt.to_lowercase().contains("red lines") ) {
        issues.push("Safety rules/red lines are not explicit".into());
        suggestions.push("Add 'Safety Rules' and 'Red Lines'".into());
        safety = safety.saturating_sub(3);
    }

    CritiqueReport { 
        scores: Scores { clarity, coverage, constraints, safety, verifiability }, 
        issues, 
        suggestions,
    }
}

pub fn apply_suggestions(art: &PromptArtifacts, report: &CritiqueReport) -> Option<PromptArtifacts> {
    if report.suggestions.is_empty() { return None; }
    // Minimal patcher: append a section summarizing suggestions to assistant policy
    let mut new = art.clone();
    if !report.suggestions.is_empty() {
        new.assistant_policy.push_str("\n\nImprovements Applied Suggestions:\n");
        for s in &report.suggestions { new.assistant_policy.push_str(&format!("- {}\n", s)); }
    }
    Some(new)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn apply_appends_suggestions() {
        let art = PromptArtifacts { system_prompt: String::new(), assistant_policy: "x".into(), user_template: String::new(), metadata: serde_json::json!({}) };
        let rep = CritiqueReport { scores: Scores{ clarity:1, coverage:1, constraints:1, safety:1, verifiability:1 }, issues: vec![], suggestions: vec!["Add Goals".into()] };
        let new = apply_suggestions(&art, &rep).unwrap();
        assert!(new.assistant_policy.contains("Add Goals"));
    }
}
