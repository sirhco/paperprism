---
name: evaluate-diagram
description: Evaluate a generated diagram by running PaperPrism's Critic agent on it. Returns a 5-dimension quality score (faithfulness, conciseness, readability, aesthetics, overall).
---

# /evaluate-diagram

Use this skill when the user asks to **score**, **evaluate**, **review**, or **critique** a diagram. Routes through the PaperPrism MCP server's `evaluate_diagram` tool. Reuses the Critic agent — no ground truth required.

## When to invoke

- User has a rendered figure and wants quality feedback before submitting.
- User wants a diff between expectation (caption / methodology) and rendered output.
- User mentions NeurIPS reviewer-style critique.

## Inputs

1. **image_path** *(required)* — local path to the PNG/JPEG to evaluate.
2. **method_text** *(optional)* — methodology the diagram should depict. Improves faithfulness scoring.
3. **caption** *(optional)* — caption the diagram targets.

## Calling the tool

```jsonc
{
  "name": "evaluate_diagram",
  "arguments": {
    "image_path": "/path/to/figure.png",
    "method_text": "...",
    "caption": "..."
  }
}
```

Response shape:

```jsonc
{
  "overall": 4.2,
  "critic_notes": "Suggestions: enlarge attention head labels; the residual connection is..."
}
```

## Reporting back

Show:
- Overall score (1–5).
- Bulleted critic notes verbatim.
- Suggest invoking `/continue-run` if the score is low and the original `run_id` is known.
