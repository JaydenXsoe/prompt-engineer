# TODO — Prompt Engineer (Gigafactory Foreman)

This document captures what the project already does and what it should add next to fully embody a “gigafactory foreman” that assigns precise jobs to agentic workers with high attention to detail.

## Current Functionality (Implemented)
- CLI subcommands
  - `design` — Parse YAML/JSON spec; render `system.txt`, `assistant.txt`, `user.txt`; styles: strict/collab/terse/verbose; `--with-tools`; optional `--emit-meta` and `--out` directory.
  - `critique` — Heuristic checks over rendered artifacts; outputs JSON report with scores (clarity, coverage, constraints, safety, verifiability) + issues/suggestions.
  - `iterate` — Loop: render → critique → apply minimal suggestions; optional `--run-cases` executes ocodex cases; writes final artifacts.
  - `preassess` — Generate pre‑assessment report; optional interactive Q&A or import `--answers`; can write JSON to `--out`.
  - `crossref` — Run prompt via ocodex across multiple `backend:model` targets; aggregate outputs; produce a simple consensus hint; optional interactive notes; can write JSON to `--out`.
  - `run` — Thin wrapper around ocodex `run` with optional `--backend`/`--model` and passthrough args.
  - `scaffold` — Copy example spec to a path.
  - `print` — Print system/assistant/user/all from an artifacts directory.
- Templates & rendering
  - Rendered system prompt includes: Goals, Constraints, Style, Safety (rules + red lines), Tools (optional), and a strategy note.
  - Assistant policy emits a Quality Checklist (coverage, inputs, schema, assumptions, safety, determinism).
  - User template provides: Instructions marker, Inputs placeholders, Output Format (bullets or JSON schema), Quality Gates, Examples.
- Types & spec
  - `AgentSpec` with goals, inputs, tools (args), constraints, style, safety, eval, output schema (bullets or JSON schema), examples.
  - `PromptArtifacts` with text sections + metadata.
- ocodex adapter
  - Resolve ocodex path; run prompt+input; capture stdout/stderr/status; helper to batch run cases.
- Cross-reference
  - Parse targets; run via ocodex; basic consensus hint via common JSON keys.
- Pre‑assessment
  - Produces structured report and optional interactive answers capture.
- Tests
  - Spec parsing, template sections, critique detection, pre‑assessment structure, crossref target parsing.
- Docs
  - Architecture, functionality, model/ocodex integration, research, handbook, roadmap, examples.

## Should‑Have Functionality (Gaps and Next Steps)

## Next Steps (Shortlist)
- Validation: add contradiction detection, strict/fail-on-error mode, and surface warnings/errors prominently in CLI and API.
- Evaluation: validate outputs against JSON Schemas; add exact/regex/key‑presence matchers; compute per‑case scores and aggregates.
- Iterate: smarter patch application; early‑stop criteria; persist per‑round artifacts alongside reports.
- Cross‑ref: stronger consensus + divergence summaries; configurable input selection for cross‑ref in iterate (not only first case).
- RoleAssignment: publish JSON Schema, bump versioning, include `roleId/correlationId/source`, add tests; read env defaults (project/task ids).
- JSON API: add `version` and error codes; unify envelope across actions; add tests for all actions and edge cases.
- Pre‑assessment: emit spec drafts (`--emit-spec-draft`) and a merge tool; map required datapoints to concrete spec fields.
- Docs/Examples: add `docs/schemas/role_assignment.schema.json`; more API examples; expand ocodex cases.
- Orchestrator: open PR with patch; wire library helper in assign path; add orchestrator tests.

### Spec Intake & Validation
- [x] Validate minimal completeness (name, ≥1 goal) and duplicates (tools, tool args, constraints); flag missing descriptions for inputs/tool args.
- [ ] Detect contradictions (style/constraints/examples), deeper input/tool consistency.
- [ ] Normalize defaults and emit explicit warnings/errors with actionable remediation and strict/fail-on-error mode.

### Templates & Rendering
- [ ] Expand strategies (strict/collab/terse/verbose) into clearer behavioral deltas (e.g., collab adds ask‑confirm loop; terse enforces length caps).
- [ ] Post‑processing policies: stable headers/markers, deterministic section order, optional response header to ease parsing.
- [ ] Tools usage policy: include when/how to invoke, preconditions, and brief examples per tool (from spec `examples`).
- [ ] Role Cards: emit a compact “role card” block in system prompt with role, mission, inputs, tools, constraints, success criteria, and safety.
- [ ] Job Titles: generate a deterministic job title from role + project (see Purpose; `{Role} — {Project} / {Focus?}`), expose in `meta.json` and optional `role.json`.

### Critique & Red‑Team Heuristics
- [ ] Add contradiction detection across sections (e.g., style vs constraints, examples vs schema).
- [ ] Coverage checks by goal/input/tool; score weighting and thresholds.
- [ ] Safety coverage checklist: explicit red lines mapped to tasks/tools.
- [ ] Report severity levels and remediation steps; optional minimum score gates.
- [x] CLI: `critique` supports `--out report.json` and non‑zero exit on threshold failure (e.g., `--min-clarity 8`).

### Iteration Orchestration
- [x] Use `--crossref-models` in `iterate`: run crossref each round (uses first case in `--run-cases`), write `iterate_reports/round-N/crossref.json`.
- [ ] Smarter patch application: insert missing sections, fix headings, fill placeholders; not just append suggestions.
- [x] Persist per-round critique report `iterate_reports/round-N/critique.json`.
- [ ] Persist per-round artifacts (system/assistant/user) and optionally diffs.
- [ ] Optional convergence criteria (stop early if scores plateau or thresholds met).

### Evaluation & Scoring (via ocodex outputs)
- [ ] Matchers: exact/regex/JSON key presence; JSON schema validation for `OutputSchema::JsonSchema`.
- [ ] Per-case scoring and aggregate metrics (mean, stdev, failure counts) with exports (JSON/CSV).
- [ ] Timeouts, parallel execution, and redacted logging for large outputs.
- [ ] CLI: `run`/`iterate` accept `--timeout`, `--parallel`, `--score` options.

### Runner Abstraction
- [ ] Introduce `Runner` trait (backend/model identity, run API); implement `OcodexRunner` and a `NullRunner` for tests/dry-runs.
- [ ] Pluggable runner factory from CLI flags while keeping ocodex the default/base agent.

### Pre‑assessment Enhancements
- [ ] Emit a spec draft/patch (`--emit-spec-draft`) based on report + answers; optionally merge with an existing spec.
- [ ] Persist interactive transcript and provenance.
- [ ] Map “required datapoints” to concrete spec fields (inputs, tools, schema, safety) for easy actioning.
- [ ] Derive initial Role Cards + Job Titles directly from pre‑assessment (Planner, Extractor, Validator, etc.).

### Cross‑Reference Improvements
- [ ] Stronger consensus computation (JSON field intersection/union, Jaccard similarity, field‑level majority voting).
- [ ] Divergence report with per-model deltas and recommendations.
- [ ] CLI: `--out` writes `crossref.json` plus a human‑readable summary.

- [ ] Allow explicit input selection for per‑round cross‑ref (override first‑case behavior).

### CLI/UX & Observability
- [ ] Global `--verbose/--quiet` and `--dry-run` flags; colorized output where appropriate.
- [x] Consistent exit codes for CI (via critique thresholds).
- [ ] Read spec from stdin when `-s -` and print to stdout by default for easy piping.
- [x] Add `handoff` command to emit `role.json` for orchestrator assignment and allow `--project-id/--task-id/--role/--focus/--job-title`.
- [x] Add JSON stdin→stdout `api` subcommand with actions `handoff|design|critique|preassess`.

### JSON API
- [ ] Add `version` and numeric error `code` to the envelope across all actions; document and test.
- [ ] Surface spec validation warnings/errors channel in responses.
- [ ] Add table‑driven tests for all API actions and edge cases (invalid role, malformed spec, missing fields).

### Documentation & Examples
- [ ] Add “Purpose” and “Role Taxonomy” docs (foreman analogy, worker categories, labeling scheme) with examples.
- [ ] Provide template library for common worker roles (planner, extractor, classifier, generator, validator, router, tool‑caller, summarizer).
- [ ] Expand examples and ocodex cases, including schema‑validated outputs.
- [ ] Add `gigafactory_integration.md` explaining orchestrator handoff and message envelopes.
 - [ ] Add `docs/schemas/role_assignment.schema.json` and validate role.json/API outputs in tests.
 - [ ] Add more API examples for `design|critique|preassess` and a full end‑to‑end Iterate + Cross‑ref demo.

### Testing
- [ ] Unit tests for spec validation and contradiction checks.
- [ ] Tests for critique thresholds and `--out` report emission.
- [ ] Tests for iterate crossref integration and per‑round persistence.
- [ ] Tests for ocodex path resolution and error handling.

## Worker Categories (Labeling Targets for Delegation)
- Planner — decomposes tasks and proposes sequences.
- Extractor — pulls structured fields from text/JSON.
- Classifier — assigns categories/labels using definitions.
- Generator — produces text/code/images with constraints.
- Validator — checks outputs against schemas/rules.
- Router — chooses tools/models/agents given inputs.
- Tool‑caller — executes function calls with schema‑conformant args.
- Summarizer — condenses content with fidelity.

Each category should have a tailored system prompt skeleton and checklist to ensure predictable behavior and quality.

## Phase Recommendations
- Phase 1.5: Spec validation, critique `--out`, iterate crossref usage, basic matchers/schema validation.
- Phase 2: Runner trait, smarter patching, per‑round persistence, improved consensus.
- Phase 3: Parallel runs/timeouts, convergence logic, template library for role categories, richer docs and examples.

## Orchestrator Integration (ocodex‑labs)
- [x] Define a Role Assignment payload JSON (`role.json`) with the required fields and artifact paths.
- [x] Add a `handoff` command to emit `role.json` alongside artifacts and optional stdout mode.
- [x] Document message envelope and handoff in `docs/gigafactory_integration.md`.
- [x] Support file‑drop and stdout JSON modes for CI/IPC.
- [x] Library-first helper: `handoff::handoff_in_memory` returning `(artifacts, role_json)` for in-process integrations.
- [x] Provide orchestrator integration examples (`examples/orch_inproc.rs`, `examples/orch_ipc.rs`).
- [x] Add ready-to-apply patch for ocodex-orchestrator: `docs/patches/ocodex_orchestrator_pe_integration.diff`.
- [ ] Open PR in `ocodex-labs/ocodex/codex-rs/ocodex-orchestrator` to add dependency and `integrations::prompt_engineer` module (use patch file).
- [ ] Wire Library integration into the orchestrator’s assign path: use `handoff_in_memory` to create role cards before worker spawn.
- [ ] Add orchestrator tests exercising assign with role_json + artifacts from Prompt Engineer.
