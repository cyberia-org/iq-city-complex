# SDLC: IQ City Complex

Model: Iterative Agile delivery within structured engineering phases.

| Phase | Activities | Output |
|---|---|---|
| Requirements | Extract Maps listing details, define Rust + WASM + campus directory scope | [SDD](SDD.md) |
| Design | Core/WASM/web split, 9-place directory, golden-hour UI | [SDD](SDD.md), [GDD](GDD.md) |
| Implementation | `complex-core` with TDD, `complex-wasm` bindings, static `web/` | `crates/`, `web/` |
| Testing | `cargo fmt`, `cargo clippy`, `cargo test`, `wasm32` check, headless Chromium verification | CI results |
| Deployment | GitHub Actions `wasm-pack` build + publish to `gh-pages` | Live site |
| Maintenance | Add new campus blocks or nearby pages to `PLACES` | [Agile Sprints](AGILE-SPRINTS.md) |
