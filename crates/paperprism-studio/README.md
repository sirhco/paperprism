# paperprism-studio

Web UI + Axum API. Server-rendered HTML; SSE event streaming. Single
binary on `127.0.0.1:8721` by default.

Pages: `/`, `/diagram`, `/plot`, `/batch`, `/runs`, `/runs/:id`, `/settings`.

API: `POST /api/run`, `POST /api/batch`, `GET /api/runs`, `GET
/api/runs/:id/events` (SSE), `POST /api/runs/:id/continue`, `GET|POST
/api/config`, `GET /api/iteration/:run/:item/:round`.

Full Leptos hydration deferred to M3.5; routing structured for swap-in.

See [main README](../../README.md).
