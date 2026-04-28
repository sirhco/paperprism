# paperprism-plot

Pure-Rust statistical plot rendering via `plotters`. No Python dep.

`PlotSpec` is the JSON schema VLMs emit. `render(&PlotSpec) -> PNG bytes`.

Supported chart types: `Line`, `Bar`, `GroupedBar`, `Scatter`, `Histogram`.
`Box` is unsupported; returns `PlotError::Unsupported`.

See [main README](../../README.md).
