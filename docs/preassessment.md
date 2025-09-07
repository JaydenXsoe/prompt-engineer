# Pre‑Assessment

Purpose: research and structure the agent’s needs before prompt generation.

Outputs:
- Objectives and scope tied to the agent title
- Required datapoints (inputs, tools, schemas, constraints, safety)
- Stakeholders and success metrics
- Unknowns and clarifying questions
- Suggested tools/functions
- Optional user inputs captured interactively or from JSON answers

CLI:
- `prompt-engineer preassess --title "<Agent Title>" [--spec spec.yaml] [--interactive | --answers answers.json] [--out out/]`

Use the pre‑assessment results to enrich your spec before `design`.

