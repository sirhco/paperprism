# paperprism-providers

VLM + ImageGen provider implementations. Feature-gated:

- `ollama` (default)
- `openai_compat` — OpenAI / OpenRouter / Shimmy
- `anthropic` — Messages API
- `gemini_direct` — generativelanguage.googleapis.com
- `gemini_vertex` — Vertex AI (opt-in, pulls gcp_auth)
- `mflux` — Apple Silicon image gen via sidecar

`RetryProvider<P>` decorator wraps any provider with capped exponential
backoff. Blanket impls let `Arc<dyn Trait>` stack through decorators.

See [main README](../../README.md).
