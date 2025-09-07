use anyhow::{bail, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone)]
pub struct RunOutput { pub stdout: String, pub stderr: String, pub status: i32 }

fn ocodex_candidates() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        v.push(cwd.join("ocodex/codex-rs/target/release/ocodex"));
        v.push(cwd.join("ocodex/codex-rs/target/debug/ocodex"));
        v.push(cwd.join("ocodex/codex-rs/ocodex"));
    }
    if let Ok(p) = std::env::var("OCODEX_BIN") { v.push(PathBuf::from(p)); }
    v.push(PathBuf::from("/usr/local/bin/ocodex"));
    v
}

fn resolve_ocodex_path() -> Option<PathBuf> {
    for p in ocodex_candidates() { if p.exists() { return Some(p); } }
    // Last resort: rely on PATH; use plain command name
    Some(PathBuf::from("ocodex"))
}

pub fn run_prompt(prompt: &Path, input: &Path, passthrough_args: &[String]) -> Result<RunOutput> {
    run_prompt_with_backend(prompt, input, None, None, passthrough_args)
}

pub fn run_prompt_with_backend(
    prompt: &Path,
    input: &Path,
    backend: Option<&str>,
    model: Option<&str>,
    passthrough_args: &[String],
) -> Result<RunOutput> {
    if !prompt.exists() { bail!("prompt file not found: {}", prompt.display()); }
    if !input.exists() { bail!("input file not found: {}", input.display()); }

    let ocx = resolve_ocodex_path().ok_or_else(|| anyhow::anyhow!("ocodex binary not found"))?;
    let mut cmd = Command::new(ocx);
    cmd.arg("run").arg("--prompt").arg(prompt).arg("--input").arg(input);
    if let Some(b) = backend { cmd.arg("--backend").arg(b); }
    if let Some(m) = model { cmd.arg("--model").arg(m); }
    if !passthrough_args.is_empty() { cmd.args(passthrough_args); }
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let out = cmd.output().with_context(|| "failed to execute ocodex")?;
    Ok(RunOutput { stdout: String::from_utf8_lossy(&out.stdout).into_owned(), stderr: String::from_utf8_lossy(&out.stderr).into_owned(), status: out.status.code().unwrap_or(-1) })
}

pub fn run_prompt_text_with_backend(
    prompt_text: &str,
    input_text: &str,
    backend: &str,
    model: &str,
) -> Result<RunOutput> {
    let tmp = tempfile::tempdir()?;
    let p_path = tmp.path().join("prompt.txt");
    let i_path = tmp.path().join("input.json");
    fs::write(&p_path, prompt_text)?;
    fs::write(&i_path, input_text)?;
    run_prompt_with_backend(&p_path, &i_path, Some(backend), Some(model), &[])
}

pub fn run_cases(cases_dir: &Path, artifacts: &crate::types::PromptArtifacts) -> Result<Vec<RunOutput>> {
    // Write temp prompt to a temp file in cases_dir
    let prompt_path = cases_dir.join(".pe_system_tmp.txt");
    fs::write(&prompt_path, &artifacts.system_prompt)?;
    let mut outputs = Vec::new();
    for entry in fs::read_dir(cases_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("json") {
            let out = run_prompt(&prompt_path, &path, &[])?;
            outputs.push(out);
        }
    }
    let _ = fs::remove_file(prompt_path);
    Ok(outputs)
}
