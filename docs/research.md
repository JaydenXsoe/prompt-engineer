# Project Research: High-Quality Prompt Engineering Agent (Rust)

## Purpose
- Create an AI agent specialized in high-quality prompt engineering.
- Enable the agent to design prompts for other AI agents (system/assistant/user messages, tools specs, and output schemas).
- Integrate with the `ocodex` CLI at `/usr/local/bin/ocodex` to execute/evaluate prompts and support iterative refinement.

## Core Needs
- Prompt design primitives: goals, constraints, context, tool specs, examples, output schema, safety/guardrails, evaluation criteria.
- Role-specific prompt generation: system directives for tools, assistant style, user task wrappers.
- Prompt critique and iterative improvement: heuristics, checklists, and optionally empirical evaluation via `ocodex`.
- Reusable templates and configurable frameworks for different agent roles.
- CLI to design, critique, iterate, and (optionally) run prompts via `ocodex`.
- Parse agent specs from YAML/JSON for reproducible prompt generation.
- Deterministic, documented outputs suitable for check-in.

## Users and Workflows
- Prompt engineers: design/iterate prompts locally, store prompts in VCS.
- Developers: generate prompts for internal tools/agents (API backends, CLIs, RAG bots).
- QA/ops: run quick evaluations of prompts on sample tasks with `ocodex`.

## Functional Requirements
1. Input/Spec
   - Accept agent specification file (YAML/JSON) defining: name, goals, inputs, tools, constraints, style, safety, eval criteria, examples, output schema.
   - Allow inline overrides via CLI flags.
2. Prompt Generation
   - Produce structured prompts: system, assistant policy, user templates.
   - Support tool/function-call descriptions (names, args, schemas) embedded in prompt or as metadata block.
   - Provide multiple template styles (strict, collaborative, terse, verbose).
3. Critique & Improve
   - Heuristic checklist (clarity, constraints, coverage, conflicts, verifiability, safety).
   - Automated red-team checks (e.g., warning flags for ambiguous instructions).
   - Iterative improvement loop; optional `ocodex`-backed evaluations between iterations.
4. Evaluation (via ocodex)
   - Detect ocodex binary; run test cases; capture outputs.
   - Score with simple heuristics (string match, JSON schema validation) and aggregate.
5. CLI
   - `design` (generate prompt from spec), `critique` (review prompt), `iterate` (refine N rounds), `run` (execute via `ocodex`), `scaffold` (create example spec), `print` (render prompt parts).
6. Outputs
   - Write prompts to files and stdout; include versioned headers and provenance.
   - Optionally emit a machine-readable metadata JSON (includes inputs and generation params).

## Non-Functional Requirements
- Usability: concise CLI, clear help, safe defaults.
- Determinism: stable prompt rendering for same inputs.
- Extensibility: pluggable templates, scoring strategies.
- Observability: logs and dry-run mode.
- Portability: standard Rust, minimal runtime dependencies.

## Constraints & Assumptions
- `ocodex` is available at `/usr/local/bin/ocodex` when evaluation is requested.
- No network is required by this tool; `ocodex` manages its own network behavior.
- The agent does not itself call external LLMs; it produces text prompts and can orchestrate ocodex runs.

## Risks
- Ambiguity in target agent/tooling APIs ⇒ mitigate with explicit tool specs and schemas.
- Overfitting to heuristic scores ⇒ enable mixed evaluation strategies and human review.
- Model-specific features differ ⇒ keep templates model-agnostic, allow per-model variants.

## Success Criteria
- Can generate high-quality, complete prompts from a spec consistently.
- Can detect common issues and suggest improvements.
- Can run quick `ocodex` evaluations and guide iteration.

