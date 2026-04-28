---
name: polish-diagram
description: Improve an existing diagram against the NeurIPS 2025 style guide. Routes through PaperPrism MCP `polish_diagram` tool. Returns a revised description; pair with `/generate-diagram` to re-render.
---

# /polish-diagram

Use this skill when the user has an existing figure and wants it improved
without changing semantics. Routes through `polish_diagram` MCP tool.

## When to invoke

- User asks to "polish", "improve", "clean up", or "restyle" a figure.
- User mentions NeurIPS / ICML / ICLR styling requirements.
- User has a draft diagram from another tool and wants the Stylist agent to
  refine it.

## Inputs

1. **image_path** *(required)* — local path to the figure (PNG/JPEG).
2. **method_text** *(optional)* — methodology context, improves
   semantic-preservation guarantees.
3. **caption** *(optional)* — figure caption.

## Calling the tool

```jsonc
{
  "name": "polish_diagram",
  "arguments": {
    "image_path": "/path/to/draft.png",
    "method_text": "...",
    "caption": "..."
  }
}
```

Response:

```jsonc
{
  "run_id": "01K...",
  "run_dir": "/Users/.../.paperprism/runs/01K...",
  "styled_description": "..."
}
```

## Reporting back

- Show the styled description verbatim.
- Suggest re-rendering: pass `styled_description` as the `caption` to
  `/generate-diagram` (or call `generate_diagram` directly) to produce a
  refreshed image.
