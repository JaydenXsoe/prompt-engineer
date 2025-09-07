use prompt_engineer::{types, templates, agent, critique, ocodex, crossref, preassess};

use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand, ValueEnum};
use std::fs;
use std::path::PathBuf;
use types::{AgentSpec, PromptArtifacts};
use prompt_engineer::{handoff as pe_handoff, api as api_mod};

#[derive(Parser)]
#[command(name = "prompt-engineer", version, about = "High-quality prompt engineering agent")] 
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Design {
        #[arg(short, long)]
        spec: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long, default_value = "strict")]
        style: TemplateStyle,
        #[arg(long)]
        emit_meta: bool,
        #[arg(long, default_value_t = true)]
        with_tools: bool,
    },
    Preassess {
        #[arg(long)]
        title: String,
        #[arg(short, long)]
        spec: Option<PathBuf>,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long)]
        interactive: bool,
        #[arg(long)]
        answers: Option<PathBuf>,
    },
    Critique {
        #[arg(long)]
        system: Option<PathBuf>,
        #[arg(long)]
        assistant: Option<PathBuf>,
        #[arg(long)]
        user: Option<PathBuf>,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long)]
        min_clarity: Option<u8>,
        #[arg(long)]
        min_coverage: Option<u8>,
        #[arg(long)]
        min_constraints: Option<u8>,
        #[arg(long)]
        min_safety: Option<u8>,
        #[arg(long)]
        min_verifiability: Option<u8>,
    },
    Crossref {
        #[arg(long)]
        prompt: PathBuf,
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        models: String, // comma-separated backend:model
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long)]
        interactive: bool,
    },
    Iterate {
        #[arg(short, long)]
        spec: PathBuf,
        #[arg(short = 'n', long, default_value_t = 2)]
        iterations: usize,
        #[arg(long)]
        run_cases: Option<PathBuf>,
        #[arg(long, default_value = "strict")]
        style: TemplateStyle,
        #[arg(long)]
        crossref_models: Option<String>,
    },
    Run {
        #[arg(long)]
        prompt: PathBuf,
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        backend: Option<String>,
        #[arg(short = 'm', long = "model")]
        model: Option<String>,
        #[arg(last = true)]
        args: Vec<String>,
    },
    Scaffold {
        #[arg(short, long)]
        out: PathBuf,
    },
    Print {
        #[arg(short, long)]
        path: PathBuf,
        #[arg(long, value_enum)]
        section: PrintSection,
    },
    /// JSON-in/JSON-out API mode for orchestrators (reads stdin, writes stdout)
    Api,
    Handoff {
        #[arg(short, long)]
        spec: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long, value_enum)]
        role: RoleType,
        #[arg(long)]
        project_id: Option<String>,
        #[arg(long)]
        task_id: Option<String>,
        #[arg(long)]
        focus: Option<String>,
        #[arg(long)]
        job_title: Option<String>,
        #[arg(long, default_value = "strict")]
        style: TemplateStyle,
        #[arg(long, default_value_t = true)]
        with_tools: bool,
        #[arg(long)]
        emit_meta: bool,
        #[arg(long)]
        stdout: bool,
    },
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum TemplateStyle { Strict, Collab, Terse, Verbose }

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum PrintSection { System, Assistant, User, All }

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum RoleType { Planner, Extractor, Classifier, Generator, Validator, Router, ToolCaller, Summarizer }

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Design { spec, out, style, emit_meta, with_tools } => {
            let spec: AgentSpec = read_spec(&spec)?;
            let strategy = map_style(style);
            let artifacts = agent::render(&spec, strategy, with_tools)?;
            write_artifacts(artifacts, out, emit_meta)?;
        }
        Commands::Preassess { title, spec, out, interactive, answers } => {
            let spec = if let Some(s) = spec { Some(read_spec(&s)?) } else { None };
            let mut report = preassess::run_preassessment(&title, spec.as_ref());
            if interactive {
                let extra = preassess::interactive_collect(&report)?;
                report.user_inputs = Some(extra);
            } else if let Some(ans) = answers { report.user_inputs = Some(preassess::read_answers(&ans)?); }
            let s = serde_json::to_string_pretty(&report)?;
            if let Some(dir) = out { std::fs::create_dir_all(&dir)?; std::fs::write(dir.join("preassessment.json"), s)?; } else { println!("{}", s); }
        }
        Commands::Critique { system, assistant, user, out, min_clarity, min_coverage, min_constraints, min_safety, min_verifiability } => {
            let artifacts = read_artifacts(system, assistant, user)?;
            let report = critique::critique(&artifacts);
            if let Some(path) = out { fs::write(path, serde_json::to_string_pretty(&report)?)?; }
            println!("{}", serde_json::to_string_pretty(&report)?);
            // Threshold enforcement
            let mut failed = false;
            if let Some(t) = min_clarity { if report.scores.clarity < t { eprintln!("[critique] clarity {} < {}", report.scores.clarity, t); failed = true; } }
            if let Some(t) = min_coverage { if report.scores.coverage < t { eprintln!("[critique] coverage {} < {}", report.scores.coverage, t); failed = true; } }
            if let Some(t) = min_constraints { if report.scores.constraints < t { eprintln!("[critique] constraints {} < {}", report.scores.constraints, t); failed = true; } }
            if let Some(t) = min_safety { if report.scores.safety < t { eprintln!("[critique] safety {} < {}", report.scores.safety, t); failed = true; } }
            if let Some(t) = min_verifiability { if report.scores.verifiability < t { eprintln!("[critique] verifiability {} < {}", report.scores.verifiability, t); failed = true; } }
            if failed { std::process::exit(2); }
        }
        Commands::Crossref { prompt, input, models, out, interactive } => {
            let prompt_text = std::fs::read_to_string(&prompt)?;
            let input_text = std::fs::read_to_string(&input)?;
            let targets = crossref::parse_targets(&models)?;
            let (results, summary) = crossref::run_crossref(&prompt_text, &input_text, &targets)?;
            let user_notes = if interactive { Some(read_stdin_line("Notes or adjustments (optional): ")?) } else { None };
            let payload = serde_json::json!({ "results": results, "summary": summary, "user_notes": user_notes });
            let s = serde_json::to_string_pretty(&payload)?;
            if let Some(dir) = out { std::fs::create_dir_all(&dir)?; std::fs::write(dir.join("crossref.json"), s)?; } else { println!("{}", s); }
        }
        Commands::Iterate { spec, iterations, run_cases, style, crossref_models } => {
            let spec: AgentSpec = read_spec(&spec)?;
            let strategy = map_style(style);
            let mut artifacts = agent::render(&spec, strategy, true)?;
            for round in 0..iterations {
                eprintln!("[iterate] round {}", round + 1);
                let report = critique::critique(&artifacts);
                // Persist per-round reports
                let round_dir = PathBuf::from("iterate_reports").join(format!("round-{}", round + 1));
                let _ = std::fs::create_dir_all(&round_dir);
                let _ = std::fs::write(round_dir.join("critique.json"), serde_json::to_string_pretty(&report)?);
                if let Some(suggestions) = critique::apply_suggestions(&artifacts, &report) {
                    artifacts = suggestions;
                }
                if let Some(cases_dir) = &run_cases {
                    let results = ocodex::run_cases(cases_dir, &artifacts)?;
                    eprintln!("[iterate] ocodex cases run: {}", results.len());
                }
                if let Some(models) = &crossref_models {
                    if let Some(case_file) = pick_first_case(run_cases.as_ref())? {
                        let input_text = std::fs::read_to_string(&case_file)?;
                        let prompt_text = &artifacts.system_prompt;
                        let targets = crossref::parse_targets(models)?;
                        let (results, summary) = crossref::run_crossref(prompt_text, &input_text, &targets)?;
                        eprintln!("[iterate] crossref models_run={} failures={} hint={}", summary.models_run, summary.failures, summary.consensus_hint);
                        let payload = serde_json::json!({"results": results, "summary": summary});
                        let _ = std::fs::write(round_dir.join("crossref.json"), serde_json::to_string_pretty(&payload)?);
                    } else {
                        eprintln!("[iterate] crossref requested but no cases found; skipping");
                    }
                }
            }
            write_artifacts(artifacts, None, true)?;
        }
        Commands::Run { prompt, input, backend, model, args } => {
            let out = ocodex::run_prompt_with_backend(&prompt, &input, backend.as_deref(), model.as_deref(), &args)?;
            print!("{}", out.stdout);
            eprintln!("{}", out.stderr);
        }
        Commands::Scaffold { out } => {
            let content = include_str!("../templates/spec_example.yaml");
            fs::write(out, content)?;
        }
        Commands::Print { path, section } => {
            let artifacts = read_artifacts(
                Some(path.join("system.txt")),
                Some(path.join("assistant.txt")),
                Some(path.join("user.txt")),
            )?;
            match section {
                PrintSection::System => println!("{}", artifacts.system_prompt),
                PrintSection::Assistant => println!("{}", artifacts.assistant_policy),
                PrintSection::User => println!("{}", artifacts.user_template),
                PrintSection::All => {
                    println!("=== system ===\n{}", artifacts.system_prompt);
                    println!("\n=== assistant ===\n{}", artifacts.assistant_policy);
                    println!("\n=== user ===\n{}", artifacts.user_template);
                }
            }
        }
        Commands::Handoff { spec, out, role, project_id, task_id, focus, job_title, style, with_tools, emit_meta, stdout } => {
            let spec: AgentSpec = read_spec(&spec)?;
            let strategy = map_style(style);
            let artifacts = agent::render(&spec, strategy, with_tools)?;
            // Ensure out dir and write artifacts first
            fs::create_dir_all(&out)?;
            fs::write(out.join("system.txt"), &artifacts.system_prompt)?;
            fs::write(out.join("assistant.txt"), &artifacts.assistant_policy)?;
            fs::write(out.join("user.txt"), &artifacts.user_template)?;
            if emit_meta { fs::write(out.join("meta.json"), serde_json::to_string_pretty(&artifacts.metadata)?)?; }

            let title = job_title.unwrap_or_else(|| pe_handoff::make_job_title(map_role(role), &spec.name, focus.as_deref()));
            let role_json = pe_handoff::build_role_assignment_value(
                &spec,
                &artifacts,
                &out,
                map_role(role),
                &title,
                project_id.as_deref(),
                task_id.as_deref(),
                strategy,
                with_tools,
            );
            let s = serde_json::to_string_pretty(&role_json)?;
            fs::write(out.join("role.json"), &s)?;
            if stdout { println!("{}", s); }
        }
        Commands::Api => {
            let req_s = {
                use std::io::Read;
                let mut buf = String::new();
                std::io::stdin().read_to_string(&mut buf)?;
                buf
            };
            let res = api_mod::handle_api_request(&req_s);
            println!("{}", serde_json::to_string_pretty(&res)?);
        }
    }
    Ok(())
}

fn read_spec(path: &PathBuf) -> Result<AgentSpec> {
    let s = fs::read_to_string(path)?;
    if path.extension().and_then(|e| e.to_str()) == Some("json") {
        Ok(serde_json::from_str(&s)?)
    } else {
        Ok(serde_yaml::from_str(&s)?)
    }
}

fn write_artifacts(artifacts: PromptArtifacts, out: Option<PathBuf>, emit_meta: bool) -> Result<()> {
    if let Some(dir) = out {
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("system.txt"), artifacts.system_prompt)?;
        fs::write(dir.join("assistant.txt"), artifacts.assistant_policy)?;
        fs::write(dir.join("user.txt"), artifacts.user_template)?;
        if emit_meta { fs::write(dir.join("meta.json"), serde_json::to_string_pretty(&artifacts.metadata)?)?; }
    } else {
        println!("{}", artifacts.system_prompt);
        println!("\n=== assistant ===\n{}", artifacts.assistant_policy);
        println!("\n=== user ===\n{}", artifacts.user_template);
        if emit_meta { eprintln!("meta: {}", serde_json::to_string(&artifacts.metadata)?); }
    }
    Ok(())
}

fn read_artifacts(system: Option<PathBuf>, assistant: Option<PathBuf>, user: Option<PathBuf>) -> Result<PromptArtifacts> {
    let sys = match system { Some(p) => fs::read_to_string(p)?, None => return Err(anyhow!("missing --system")) };
    let asst = match assistant { Some(p) => fs::read_to_string(p)?, None => return Err(anyhow!("missing --assistant")) };
    let usr = match user { Some(p) => fs::read_to_string(p)?, None => return Err(anyhow!("missing --user")) };
    Ok(PromptArtifacts { system_prompt: sys, assistant_policy: asst, user_template: usr, metadata: serde_json::json!({"source":"files"}) })
}

fn map_style(s: TemplateStyle) -> templates::Strategy {
    match s {
        TemplateStyle::Strict => templates::Strategy::Strict,
        TemplateStyle::Collab => templates::Strategy::Collab,
        TemplateStyle::Terse => templates::Strategy::Terse,
        TemplateStyle::Verbose => templates::Strategy::Verbose,
    }
}

fn read_stdin_line(prompt: &str) -> Result<String> {
    use std::io::{self, Write};
    print!("{}", prompt);
    io::stdout().flush()?;
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    Ok(buf.trim().to_string())
}

fn map_role(r: RoleType) -> pe_handoff::RoleType {
    match r {
        RoleType::Planner => pe_handoff::RoleType::Planner,
        RoleType::Extractor => pe_handoff::RoleType::Extractor,
        RoleType::Classifier => pe_handoff::RoleType::Classifier,
        RoleType::Generator => pe_handoff::RoleType::Generator,
        RoleType::Validator => pe_handoff::RoleType::Validator,
        RoleType::Router => pe_handoff::RoleType::Router,
        RoleType::ToolCaller => pe_handoff::RoleType::ToolCaller,
        RoleType::Summarizer => pe_handoff::RoleType::Summarizer,
    }
}

fn pick_first_case(cases_dir: Option<&PathBuf>) -> Result<Option<PathBuf>> {
    let Some(dir) = cases_dir else { return Ok(None) };
    if !dir.exists() { return Ok(None); }
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|de| de.path()))
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("json"))
        .collect();
    files.sort();
    Ok(files.into_iter().next())
}
