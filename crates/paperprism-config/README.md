# paperprism-config

Shared config + provider factory + secret resolution. Used by CLI, Studio,
MCP server.

- `CliConfig` — TOML-serialized, lives at `~/.paperprism/config.toml`.
- `build_vlm` / `build_image_gen` — factory wraps providers in
  `RetryProvider` and resolves keyring secrets.
- `resolve_secret` / `set_secret` / `unset_secret` / `list_secrets` —
  OS keyring backed, env var fallback.

See [main README](../../README.md).
