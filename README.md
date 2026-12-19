# IQ City Complex

Landing page and campus directory for **IQ City Complex** – H89M+9J7, Durgapur, West Bengal 713205.
[Google Maps](https://maps.app.goo.gl/BLaq26YQjjsT4BE87?g_st=ac)

Stack: Rust workspace (`complex-core` logic + tests, `complex-wasm` bindings) + static `web/`, deployed to `gh-pages` by GitHub Actions.

> Name, category, address, plus code, rating, and photo come from the Google Maps listing. The directory links to live `cyberia-org` pages across IQ City and Mohunbagan Ave.

```bash
cargo test --workspace
wasm-pack build crates/complex-wasm --release --target web --out-dir ../../web/pkg
python3 -m http.server -d web
```

Docs: [SDD](docs/SDD.md) · [GDD](docs/GDD.md) · [SDLC](docs/SDLC.md) · [Agile Sprints](docs/AGILE-SPRINTS.md) · [COCOMO II](docs/COCOMO-2000-REPORT.md)
