# Prompt Design Handbook (Practices Used)

## Principles
- State goals and success criteria upfront.
- Specify inputs and their formats explicitly.
- Declare tools/functions with names, args, schemas, and when to use them.
- Add constraints and safety rules that are verifiable.
- Provide output schemas or structured formatting instructions.
- Include few-shot examples when helpful and representative.
- Keep style concise and consistent; avoid conflicting directives.
- Prefer checklists for critical behaviors and validation.

## Structure of Generated Prompts
- System Prompt: role, scope, hard rules, safety, tool usage policy.
- Assistant Policy: checklist of quality and formatting requirements.
- User Template: task wrapper with slots for inputs/context.

## Heuristic Checklist (Used by Critique)
- Does it cover every goal and input?
- Are tools well-defined with schemas and usage rules?
- Are constraints testable and free of conflict?
- Is output schema precise and machine-checkable?
- Are examples aligned and non-contradictory?
- Are safety boundaries explicit?

## Tips
- Tie constraints to concrete actions ("must", "must not", "always").
- Include a response header or marker to ease parsing.
- For functions, include argument meaning and short examples.
- Prefer idempotent instructions and deterministic formatting.

