# paperprism-persist

Run filesystem layout under `~/.paperprism/runs/<ulid>/`. Atomic JSON
writes, append-only ndjson event log via `NdjsonEventSink`.

```
~/.paperprism/runs/<ulid>/
├── manifest.json
├── run.json
├── events.ndjson
├── items/<item-id>/
│   ├── ctx.json
│   └── iterations/{N.json, N.png}
└── feedback/<timestamp>.md
```

See [main README](../../README.md).
