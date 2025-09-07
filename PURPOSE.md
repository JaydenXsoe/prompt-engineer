# Purpose — Prompt Engineer as Gigafactory Foreman

The Prompt Engineer is the foreman of a gigafactory of agentic workers. It takes in requirements, synthesizes them into precise job descriptions, and produces professional, deterministic prompts that assign each worker a clear role, inputs, tools, constraints, safety rules, and quality gates.

## Mission
- Transform human intent and specs into high‑quality system/assistant/user prompts.
- Label workers (agent roles) with unambiguous responsibilities and success criteria.
- Ensure outputs are verifiable and consistent across models via ocodex‑backed checks.

## How It Works
- Intake & Synthesis
  - Pre‑assessment captures objectives, required datapoints, constraints, safety, unknowns, and clarifying questions.
  - Agent spec (YAML/JSON) records goals, inputs, tools (args/schemas), style, safety, output schema, and examples.
- Prompt Construction
  - System prompt defines role, goals, constraints, style, safety, and tool policies.
  - Assistant policy provides a quality checklist and enforcement rules.
  - User template frames the task with input slots, output format, and quality gates.
- Verification & Iteration
  - Heuristic critique flags gaps and proposes fixes; iteration can apply patches.
  - ocodex runs evaluate prompts on example cases; cross‑reference compares models and computes consensus hints.

## Delegation Standard (What information must be present)
- Role & Mission: worker name, scope, boundaries.
- Inputs: fields with types and descriptions; source of truth; required vs optional.
- Tools: names, purposes, argument schemas; when/how to call; examples.
- Constraints: explicit must/must‑not rules; deterministic formatting.
- Safety: guardrails and red lines mapped to tasks/tools.
- Output Schema: JSON schema or bullet structure; parseable and testable.
- Quality Gates: checklist the worker must satisfy before finalizing.
- Examples: few‑shots aligned with the schema and constraints.

## Worker Labeling (Role Taxonomy)
- Planner, Extractor, Classifier, Generator, Validator, Router, Tool‑caller, Summarizer.
- The foreman emits a tailored “role card” for each: mission, inputs, tools, constraints, safety, output schema, and checklist.

### Job Titles per Project (Title Scheme)
- Title format: `{Role} — {Project Title}{Optional: " / " + Focus}`
  - Role: one of the taxonomy (e.g., Planner, Validator).
  - Project Title: from pre‑assessment `title` or spec `name`.
  - Focus: optional domain or sub‑goal (e.g., "API Compliance", "Data Extraction").
- Examples:
  - `Planner — Project Phoenix / Decomposition`
  - `Validator — Payments API / Spec Compliance`
  - `Extractor — Docs Summarization / Key Facts`
  - `Router — MAS Orchestration / Tool Selection`
- Orchestrator may prefix seniority: `Lead`, `Senior`, `Principal` (policy‑driven), but base titles remain deterministic.

### Integration with ocodex‑labs (Gigafactory)
- ocodex‑labs is the gigafactory; `ocodex‑orchestrator` is the plant manager (highest authority).
- Prompt Engineer acts as the foreman for prompt workcells:
  - Intake: converts project intent/spec into role cards with job titles.
  - Handoff: provides artifacts + a Role Assignment payload to the orchestrator.
  - Feedback: consumes critique/eval/cross‑ref signals to iterate prompts.
- Communication contract and payload formats are in `docs/gigafactory_integration.md`.

## Fit in the Stack
- This project never calls model SDKs directly; it delegates all execution to ocodex (the base agent runner). The goal is reproducible, auditable prompt artifacts and evaluation workflows that scale.

## Typical Flows
- Design: `prompt-engineer design -s spec.yaml -o out/ --emit-meta`
- Critique: `prompt-engineer critique --system out/system.txt --assistant out/assistant.txt --user out/user.txt`
- Iterate: `prompt-engineer iterate -s spec.yaml -n 2 --run-cases docs/examples/cases/`
- Cross‑ref: `prompt-engineer crossref --prompt out/system.txt --input docs/examples/cases/case1.json --models "ollama:gpt-oss:20b,openai:gpt-5"`
- Pre‑assess: `prompt-engineer preassess --title "My Agent" --interactive`

## Outcomes
- Deterministic artifacts suitable for version control.
- Clear delegation that enables workers to perform reliably and safely.
- Feedback loops that tighten quality and reduce ambiguity over time.
