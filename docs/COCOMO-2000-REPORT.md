# COCOMO II (2000) Report: IQ City Complex

**Model:** COCOMO II.2000 Post-Architecture, nominal scale factors. Reference: [Google Maps listing](https://maps.app.goo.gl/BLaq26YQjjsT4BE87?g_st=ac).

## 1. Size (non-blank lines, measured)
| Module | Language | SLOC |
|---|---|---:|
| `crates/complex-core` (6 unit tests) | Rust | 157 |
| `crates/complex-wasm` | Rust | 17 |
| `web/` (`index.html`, `styles.css`, `app.js`) | HTML/CSS/JS | 156 |
| Cargo manifests and CI/CD workflows | TOML/YAML | 80 |
| **Total** | | **410 (0.410 KSLOC)** |

## 2. Scale Factors
Sum of SF = 18.97, so E = 0.91 + 0.01 x 18.97 = **1.0997**.

## 3. Effort & Schedule
- A = 2.94, C = 3.67, EAF = 0.92 (strong tooling, no runtime dependencies).
- Effort = 2.94 x 0.410^1.0997 x 0.92 = **1.01 person-months**.
- SE = 0.28 + 0.2 x (E - 0.91) = 0.3179. Schedule = 3.67 x 1.01^0.3179 = **3.69 months** (nominal).
- Average staffing = 0.28 FTE.

## 4. Summary
0.410 KSLOC, about 1.01 PM and 3.7 months nominal. Delivered in one AI-assisted sprint. COCOMO calibrates for far larger systems, so the figures are indicative only.
