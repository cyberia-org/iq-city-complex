# Software Design Document (SDD): IQ City Complex

## 1. Purpose and Scope
A single-page, mobile-first landing page and campus directory for **IQ City Complex**, located at H89M+9J7, Durgapur, West Bengal 713205.

## 2. Data Sources
| Data | Source |
|---|---|
| Name (IQ City Complex), category (Apartment complex), address (H89M+9J7, Durgapur, West Bengal 713205), plus code (H89M+9J7), rating (5.0), photo | Google Maps listing |
| Campus & nearby directory | Live `cyberia-org` GitHub Pages sites in IQ City & Mohunbagan Ave |

## 3. Architecture
```
web/ (HTML+CSS+JS) --imports--> web/pkg (wasm-bindgen) --calls--> complex-wasm --uses--> complex-core
```
- **complex-core**: pure Rust, zero dependencies. Holds listing constants, `PLACES`, `by_category`, `place_count`, `places_json`, and 6 unit tests.
- **complex-wasm**: thin `#[wasm_bindgen]` wrappers (`places_json`, `place_count`, `address`, `complex_name`) with `wasm-opt = false` for `wasm-pack` compatibility.
- **web/**: static page. `app.js` loads WASM and falls back to an embedded JS array if WASM is not built locally.
- **CI/CD**: `ci.yml` validates formatting, clippy, unit tests, and `wasm32-unknown-unknown`; `pages.yml` builds WASM via `wasm-pack` and deploys `./web` to `gh-pages`.

## 4. UI Design
Sections: hero (complex photo, rating, CTAs), campus & nearby directory (category tabs, 9 linked cards), about, location (address, plus code, Google Maps button), and project docs.

## 5. Quality Attributes
Mobile-friendly, golden-hour slate & amber theme, accessible tab roles, zero third-party runtime dependencies.
