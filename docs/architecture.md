# Architecture

## Overview
- `core`: domain types and prompt rendering.
- `critique`: heuristics and checks for prompt quality.
- `ocodex`: adapter to `/usr/local/bin/ocodex` for evaluation.
- `runners`: unified model runners proxied through ocodex (ocodex as the base agent).
- `crossref`: orchestrates multi-model runs and consensus hints.
- `preassess`: pre‑assessment report generation and interactive Q&A.
- `cli`: subcommands for design, critique, iterate, run, scaffold, print.

## Data Model (Core)
- AgentSpec
  - `name`, `description`, `goals` (list)
  - `inputs` (list of fields with name, type, description)
  - `tools` (name, purpose, args schema, examples)
  - `constraints` (list)
  - `style` (tone, verbosity, formatting)
  - `safety` (rules, red lines)
  - `eval` (acceptance criteria, metrics)
  - `output_schema` (JSON schema or bullet requirements)
  - `examples` (few-shot examples)

- PromptArtifacts
  - `system_prompt` (string)
  - `assistant_policy` (string)
  - `user_template` (string)
  - `metadata` (render parameters)

## Rendering Pipeline
1. Parse `AgentSpec` from YAML/JSON.
2. Normalize (fill defaults, validate minimal completeness).
3. Render via template strategy (strict/collaborative/terse/verbose).
4. Optionally post-process (wrap with formatting policies, include schemas).

## Critique Pipeline
1. Static checks (missing sections, contradictions, undefined tools).
2. Heuristic scoring (clarity, coverage, constraints, safety, testability).
3. Suggestions with ranked fixes.
4. Patch generator to apply improvements (when requested).

## Evaluation Pipeline (ocodex)
1. Detect binary at `/usr/local/bin/ocodex`.
2. Build a run plan: prompt + test inputs (cases).
3. Invoke ocodex as a subprocess; capture stdout/stderr/exit.
4. Parse outputs; compute scores (matchers, schema checks).
5. Aggregate results and feed back into critique/iterate.

## Cross-Reference Pipeline
1. Parse targets `backend:model` (e.g., `ollama:gpt-oss:20b`).
2. Create ocodex-backed runners via factory; ocodex performs all executions.
3. Aggregate outputs and compute a consensus hint.
4. Optional interactive notes captured and persisted.

## CLI Structure
- `design` → reads spec, renders artifacts, writes files/stdout.
- `critique` → reads artifacts/spec, prints report and score.
- `iterate` → loops design→critique→optional run, applies suggestions.
- `run` → executes ocodex with provided prompt and inputs.
- `scaffold` → creates example spec file.
- `print` → prints sections (system|assistant|user|all) for inspection.

## Orchestrator Integration (ocodex‑labs)
- Role Cards & Job Titles: emit role descriptions for Planner/Extractor/Classifier/Generator/Validator/Router/Tool‑caller/Summarizer; titles follow `{Role} — {Project} / {Focus?}`.
- Handoff Payload: alongside artifacts, emit `role.json` for orchestrator `assign` messages (see `docs/gigafactory_integration.md`).
- Communication: in‑process event bus or HTTP `/tasks` API handled by `ocodex‑orchestrator`; Prompt Engineer provides artifacts and payloads, not long‑running services.

## Extensibility
- TemplateStrategy trait: implement new rendering strategies.
- Scorer trait: add new scoring/critique strategies.
- Runner trait: adapt to different executors (ocodex or others).
