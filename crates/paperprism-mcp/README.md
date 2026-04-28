# paperprism-mcp

Stdio MCP server (`rmcp`). 6 tools: `generate_diagram`, `generate_plot`,
`evaluate_diagram`, `batch_generate`, `get_run`, `continue_run`.

Wire into Claude Code:

```json
{ "mcpServers": { "paperprism": { "command": "paperprism-mcp" } } }
```

Image returns are file paths (not base64) to save IDE token budget.

See [main README](../../README.md).
