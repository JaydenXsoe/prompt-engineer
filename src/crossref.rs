use anyhow::Result;
use regex::Regex;
use serde::Serialize;
use crate::ocodex;

#[derive(Debug, Clone, Serialize)]
pub struct CrossRefResult { pub backend: String, pub model: String, pub output: String }

#[derive(Debug, Clone, Serialize)]
pub struct CrossRefSummary { pub models_run: usize, pub failures: usize, pub consensus_hint: String }

pub fn parse_targets(spec: &str) -> Result<Vec<(String, String)>> {
    // spec like: "ollama:gpt-oss:20b,ollama:mistral,openai:gpt-5"
    let mut out = Vec::new();
    for part in spec.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let (backend, model) = part.split_once(':').ok_or_else(|| anyhow::anyhow!("invalid target '{}', expected backend:model", part))?;
        out.push((backend.to_string(), model.to_string()));
    }
    Ok(out)
}

pub fn run_crossref(prompt: &str, input: &str, targets: &[(String, String)]) -> Result<(Vec<CrossRefResult>, CrossRefSummary)> {
    let mut results = Vec::new();
    let mut failures = 0;
    for (backend, model) in targets {
        match ocodex::run_prompt_text_with_backend(prompt, input, backend, model) {
            Ok(out) => results.push(CrossRefResult { backend: backend.clone(), model: model.clone(), output: out.stdout }),
            Err(_) => failures += 1,
        }
    }
    let consensus_hint = build_consensus_hint(&results);
    let models_run = results.len();
    Ok((results, CrossRefSummary { models_run, failures, consensus_hint }))
}

fn build_consensus_hint(results: &[CrossRefResult]) -> String {
    if results.is_empty() { return "no results".into(); }
    // Heuristic: extract candidate JSON keys or bullet counts for a weak consensus signal.
    let json_key = Regex::new(r#""([a-zA-Z0-9_]+)"\s*:"#).ok();
    let mut freq = std::collections::HashMap::new();
    for r in results {
        if let Some(re) = &json_key {
            for cap in re.captures_iter(&r.output) { *freq.entry(cap[1].to_string()).or_insert(0usize) += 1; }
        }
    }
    if let Some((k, _)) = freq.iter().max_by_key(|(_, v)| **v) { format!("common key: {}", k) } else { "no clear consensus".into() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn consensus_on_json_key() {
        let results = vec![
            CrossRefResult { backend: "mock".into(), model: "m1".into(), output: "{\"a\":1,\"b\":2}".into() },
            CrossRefResult { backend: "mock".into(), model: "m2".into(), output: "{\"a\":3}".into() },
        ];
        let hint = build_consensus_hint(&results);
        assert!(hint.contains("a"));
    }
}
