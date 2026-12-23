# COCOMO II.2000 & COCOMO 81 Engineering Report — `IQ City Complex`

- **Repository:** https://github.com/cyberia-org/iq-city-complex
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/iq-city-complex/cocomo.html
- **Reference: [Google Maps listing](https://maps.app.goo.gl/BLaq26YQjjsT4BE87?g_st=ac).**************
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Rust (`crates/*`) | 4 | 216 | 22 | 3 | **191** |
| Web Frontend (`web/`) | 3 | 181 | 10 | 2 | **169** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 66 | 15 | 0 | **51** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **420** |
| **All Tracked Text Total** | **17** | — | — | — | **492** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 0.420$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.420 | 0.97 | 146.7 | 2.47 | 0.39 | **$10,866** | **9,23,575** |
| Basic COCOMO 81 — Semi-Detached | 0.420 | 1.14 | 172.6 | 2.61 | 0.43 | **$12,782** | **10,86,450** |
| COCOMO II.2000 — Nominal | 0.420 | 1.13 | 172.1 | 3.82 | 0.30 | **$12,749** | **10,83,637** |
| COCOMO II.2000 — Classical Calibrated | 0.420 | 0.56 | 85.2 | 3.08 | 0.18 | **$6,309** | **5,36,300** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.420 | 0.26 | 39.9 | 2.49 | 0.11 | **$2,952** | **2,50,952** |

### B. All Tracked Text ($K = 0.492$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.492 | 1.14 | 173.2 | 2.63 | 0.43 | **$12,829** | **10,90,496** |
| Basic COCOMO 81 — Semi-Detached | 0.492 | 1.36 | 206.0 | 2.78 | 0.49 | **$15,260** | **12,97,094** |
| COCOMO II.2000 — Nominal | 0.492 | 1.35 | 204.9 | 4.04 | 0.33 | **$15,172** | **12,89,587** |
| COCOMO II.2000 — Classical Calibrated | 0.492 | 0.66 | 100.2 | 3.23 | 0.20 | **$7,421** | **6,30,787** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.492 | 0.31 | 46.4 | 2.60 | 0.12 | **$3,438** | **2,92,219** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **420 SLOC** (`10` files) | **492 SLOC** (`17` files) |
| **COCOMO II.2000 — Nominal** | **1.13 PM** · 3.82 mo · **$12,749** (`10,83,637 INR`) | 1.35 PM · 4.04 mo · **$15,172** (`12,89,587 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **0.56 PM** · 3.08 mo · **$6,309** (`5,36,300 INR`) | 0.66 PM · 3.23 mo · **$7,421** (`6,30,787 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.26 PM** · 2.49 mo · **$2,952** (`2,50,952 INR`) | 0.31 PM · 2.60 mo · **$3,438** (`2,92,219 INR`) |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **5** attributed AI session(s) and enriched via `gh` for `cyberia-org/iq-city-complex`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/iq-city-complex`](https://github.com/cyberia-org/iq-city-complex) (Public, `272 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **5** |
| **Deduplicated Brain Data** | **0.19 MB** (`193.6 KB`) |
| **Raw Brain On-Disk Footprint** | 0.44 MB (`445.7 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **8,619** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.46 KB/SLOC` (`20.5 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `0.71x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$2,952** (`2,50,952 INR`, `0.26 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.22% share)** | **$1** (`67 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 71.2 KB | 0.07 MB | 36.8% |
| Steps, Tasks & Messages | 26.8 KB | 0.03 MB | 13.9% |
| Scratch Scripts (`scratch/`) | 31.9 KB | 0.03 MB | 16.5% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 63.6 KB | 0.06 MB | 32.9% |

<!-- END_BRAIN_DATA_ADDENDUM -->
