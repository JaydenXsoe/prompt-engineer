# Functionality

## CLI Commands
- `design -s spec.yaml -o out/` 
  - Renders system, assistant policy, and user template prompts.
  - Options: `--style strict|collab|terse|verbose`, `--with-tools`, `--emit-meta`.

- `critique -p out/system.txt --user out/user.txt`
  - Runs heuristic checks and prints a report (scores and suggestions).
  - Options: `--out report.json`, thresholds `--min-clarity N --min-coverage N --min-constraints N --min-safety N --min-verifiability N` (non-zero exit if unmet).

- `iterate -s spec.yaml -n 3 --run-cases cases/`
  - Generates, critiques, optionally evaluates via `ocodex`, and applies improvements for N rounds.
  - Options: `--crossref-models "ollama:gpt-oss:20b,openai:gpt-5"` to run cross‑ref per round (uses first case in `--run-cases`), writes reports under `iterate_reports/round-N/`.

- `preassess --title "Image Analysis Agent" [--spec spec.yaml] [--interactive | --answers answers.json]`
  - Produces a pre‑assessment report: objectives, datapoints needed, constraints, safety, unknowns, clarifying questions; optional interactive Q&A or answers file.

- `crossref --prompt out/system.txt --input cases/case1.json --models "ollama:gpt-oss:20b,ollama:mistral,openai:gpt-5"`
  - Executes via ocodex as the base agent across multiple backends/models; aggregates outputs and emits a consensus hint.

- `run --prompt out/system.txt --input cases/case1.json`
  - Invokes `/usr/local/bin/ocodex` to execute the prompt on an input; supports `--backend <name> --model <id>` to route through ocodex.

- `scaffold -o spec.yaml`
  - Creates a starter spec file with placeholders and guidance.

- `print -p out/ --section system|assistant|user|all`
  - Prints specific prompt artifacts for quick inspection.

- `handoff --spec spec.yaml --out out/ --role <Planner|Extractor|...> [--project-id ID] [--task-id ID] [--focus TEXT] [--job-title TEXT] [--style strict|collab|terse|verbose] [--with-tools] [--emit-meta] [--stdout]`
  - Renders artifacts and emits a machine-readable `role.json` for the orchestrator with role_type, job_title, purpose, spec fragments, artifact paths, and provenance; optionally prints the JSON to stdout.

- `api` (stdin→stdout JSON)
  - Reads a JSON request on stdin and writes a JSON response to stdout.
  - Actions:
    - `handoff` — `{ "spec": {AgentSpec}, "role": "Validator", "projectId?": "...", "taskId?": "...", "focus?": "...", "jobTitle?": "...", "style?": "strict|collab|terse|verbose", "withTools?": true }` ➜ `{ ok, role, artifacts }`.
    - `design` — `{ "spec": {AgentSpec}, "style?": "...", "withTools?": true }` ➜ `{ ok, artifacts }`.
    - `critique` — `{ "spec": { "system": "...", "assistant": "...", "user": "..." } }` ➜ `{ ok, report }`.
    - `preassess` — `{ "spec": {AgentSpec?}, "specText?": "Title or YAML", "specPath?": "..." }` ➜ `{ ok, report }`.

## Prompt Design Primitives
- Goals & Success Criteria
- Inputs & Context windows (what to include, how to format)
- Tools/Functions (names, args, schemas, usage rules)
- Constraints/Policies (what to avoid, response rules)
- Style/Voice (tone, verbosity, formatting)
- Output Schema (JSON schema or structured bullet expectations)
- Examples (few-shot inputs/outputs)

## Critique Dimensions (Heuristics)
- Clarity: unambiguous tasks and definitions.
- Coverage: all goals, inputs, tools included.
- Constraints: explicit and enforceable rules.
- Consistency: no conflicting guidance across sections.
- Safety: guardrails and boundaries present.
- Verifiability: outputs testable against criteria/schema.

## Evaluation Hooks
- Runner: ocodex subprocess wrapper.
- Matchers: exact/regex/semantic (where available), schema validation.
- Aggregation: per-case scoring, summary statistics, failure detail.

## Outputs
- Artifacts directory with: `system.txt`, `assistant.txt`, `user.txt`, `meta.json`.
- Critique report printed to stdout; optional `report.json`.
 - Handoff payload: `role.json` next to artifacts for ocodex-orchestrator assignment.
