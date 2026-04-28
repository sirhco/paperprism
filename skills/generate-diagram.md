---
name: generate-diagram
description: Generate a publication-quality academic diagram from a methodology section + caption via the PaperPrism MCP server. Returns the path to the rendered PNG.
---

# /generate-diagram

Use this skill when the user asks to **draw**, **render**, **illustrate**, or **diagram** a method, system, or pipeline described in text. Routes through the PaperPrism MCP server's `generate_diagram` tool.

## When to invoke

- User pastes a methodology section and asks for a figure.
- User asks to visualize an architecture, pipeline, or system.
- User mentions NeurIPS / ICML / ICLR figure styling.

## Inputs

Collect these before calling `generate_diagram`:

1. **caption** *(required)* — short title describing what the figure should depict (e.g. *"Multi-head attention with relative position bias"*).
2. **method_text** *(optional)* — the methodology section. If absent, ask once; otherwise proceed with caption only.
3. **pdf_path** *(optional)* — local path to a paper PDF for richer context.
4. **exp_mode** *(default `dev_full`)* — `vanilla | dev_planner | dev_planner_stylist | dev_planner_critic | dev_full | demo_full | auto_refine`. Use `auto_refine` when the user wants iterative improvement until plateau.
5. **max_critic_rounds** *(default 2)* — how many critique-refine cycles to run.

## Calling the tool

```jsonc
{
  "name": "generate_diagram",
  "arguments": {
    "caption": "...",
    "method_text": "...",
    "exp_mode": "dev_full",
    "max_critic_rounds": 2
  }
}
```

The response is a JSON object: `{ run_id, image_path, iterations, run_dir }`.

## Reporting back

Show the user:
- Path to the rendered PNG (`image_path`).
- Number of iterations completed.
- Run directory for re-running with feedback (`run_dir`).

If the user asks for changes, invoke `/continue-run` (or call the `continue_run` MCP tool directly) with their feedback. Do **not** re-run from scratch — the critic loop will incorporate the feedback as a verdict.

## Configuration prerequisite

Add to the user's MCP client config (e.g. `~/.config/claude/mcp.json`):

```json
{ "mcpServers": { "paperprism": { "command": "paperprism-mcp" } } }
```
