# Addendum for ocodex‑labs CORE/GIGAFACTORY.md

> Suggested section to include in ocodex‑labs gigafactory docs to formalize the Prompt Engineer role and job titles.

## Prompt Engineer (Foreman of Prompt Workcells)
- Role: transforms product/research requirements into precise agent prompts and policies. Operates as a foreman over a workcell that fabricates “system/assistant/user” prompt artifacts and role cards.
- Inputs: project title, goals, constraints, safety policy, tools, output schema, examples.
- Outputs: role cards, job titles, and prompt artifacts; optional `role.json` for orchestrator assignment.

### Job Titles
- Deterministic scheme: `{Role} — {Project Title}{Optional: " / " + Focus}` (e.g., `Validator — Payments API / Spec Compliance`).
- Seniority (policy‑driven): `Lead|Senior|Principal` prefixes may be applied by the orchestrator.

### Handoff to Orchestrator
- Artifacts: `system.txt`, `assistant.txt`, `user.txt`, `meta.json`.
- Assignment payload: `role.json` containing `role_type`, `job_title`, `purpose`, `spec{inputs,tools,constraints,safety,output_schema}`, artifact paths, and provenance.
- Message: emit an `assign` event with `payload=role.json` via the event bus or API; the orchestrator spawns the worker bound to these artifacts.

### Quality & Iteration
- Critique: heuristic checks for clarity/coverage/constraints/safety/verifiability.
- Cross‑ref: run across multiple backends/models via ocodex; compute consensus hints.
- Iterate: apply suggestions, update artifacts, and re‑emit assignments.

See the Prompt Engineer repo `docs/gigafactory_integration.md` and `docs/role_cards.md` for schemas and examples.

