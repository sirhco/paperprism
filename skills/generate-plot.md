---
name: generate-plot
description: Generate a publication-quality statistical plot via the PaperPrism MCP server's plotters backend. Returns the path to the rendered PNG.
---

# /generate-plot

Use this skill when the user wants to **plot**, **chart**, or **visualize numeric data**. Routes through the PaperPrism MCP server's `generate_plot` tool. Pure-Rust `plotters` backend — no Python dep.

## When to invoke

- User describes data + visual intent (e.g. *"grouped bar chart of accuracy across 3 datasets"*).
- User pastes CSV / JSON and asks for a chart.
- User asks for a statistical figure for a paper.

## Inputs

1. **visual_intent** *(required)* — describe the chart shape. Be specific: chart type (`line | bar | grouped_bar | scatter | histogram`), axes, series.
2. **data_inline** *(optional)* — paste data as JSON. Preferred when the dataset is small.
3. **csv_path** *(optional)* — path to a CSV file. Use when data is large or already on disk.
4. **exp_mode** *(default `dev_planner_stylist`)* — see `/generate-diagram` for options.
5. **max_critic_rounds** *(default 1)* — plot iterations are usually fewer than diagrams.

## Calling the tool

```jsonc
{
  "name": "generate_plot",
  "arguments": {
    "visual_intent": "grouped bar chart of method accuracy across 3 datasets",
    "data_inline": { "method": ["A","B","C"], "ds1": [0.8, 0.9, 0.85], "ds2": [...] },
    "exp_mode": "dev_planner_stylist"
  }
}
```

## Reporting back

Same as `/generate-diagram`: print `image_path`, iteration count, run dir.

## Note on supported chart types

The plotters backend currently supports `line`, `bar`, `grouped_bar`, `scatter`, `histogram`. `box` is not yet implemented and will return an error — fall back to a different chart type if requested.
