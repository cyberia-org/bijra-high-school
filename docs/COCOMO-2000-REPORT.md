# COCOMO II.2000 & COCOMO 81 Engineering Report — Bijra High School (`cyberia-org/bijra-high-school`)

- **Repository**: `https://github.com/cyberia-org/bijra-high-school`
- **Live Site**: `https://cyberia-org.github.io/bijra-high-school/`
- **Stack**: Pure Rust + WebAssembly (`wasm-bindgen`), Responsive HTML5/CSS3, Self-Hosted Multi-Resolution Campus Photography
- **Cost Rate**: `$11,250 / Person-Month` (`85 INR = 1 USD`, `152 Hours / PM`)

## Executive Summary

| Executive Metric | Code & Configs Only (`986 SLOC`) | All Tracked Text (`1,026 SLOC`) |
| :--- | ---: | ---: |
| **Codebase Size** | **986 SLOC** (10 files) | **1,026 SLOC** (13 files) |
| **COCOMO II.2000 — Nominal** | `2.89 PM` · `5.15 mo` · **$32,566** (`27,68,122 INR`) | `3.02 PM` · `5.22 mo` · **$34,022** (`28,91,862 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | `1.37 PM` · `4.05 mo` · **$15,381** (`13,07,425 INR`) | `1.43 PM` · `4.11 mo` · **$16,069** (`13,65,869 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | `0.61 PM` · `3.14 mo` · **$6,918** (`5,87,988 INR`) | `0.64 PM` · `3.19 mo` · **$7,227** (`6,14,272 INR`) |

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | SLOC |
| :--- | ---: | ---: |
| Web Frontend (`web/index.html`, `web/styles.css`, `web/app.js`) | 3 | **621** |
| Rust (`crates/school-core`, `crates/school-wasm`) | 2 | **281** |
| Manifests & CI/CD (`Cargo.toml`, `crates/*/Cargo.toml`, `.github/workflows/*`) | 5 | **84** |
| Markdown & Metadata (`README.md`, `.gitignore`, `LICENSE`) | 3 | **40** |
| **Code, Configs & Build Subtotal** | **10** | **986** |
| **All Tracked Text Total** | **13** | **1,026** |

## 2. COCOMO II.2000 & COCOMO 81 Estimates — Code & Configs (`K = 0.986 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.986 | 2.36 | 359.4 | 3.47 | 0.68 | **$26,603** | **22,61,275** |
| Basic COCOMO 81 — Semi-Detached | 0.986 | 2.95 | 448.9 | 3.65 | 0.81 | **$33,221** | **28,23,806** |
| COCOMO II.2000 — Nominal | 0.986 | 2.89 | 440.0 | 5.15 | 0.56 | **$32,566** | **27,68,122** |
| COCOMO II.2000 — Classical Calibrated | 0.986 | 1.37 | 207.8 | 4.05 | 0.34 | **$15,381** | **13,07,425** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.986** | **0.61** | **93.5** | **3.14** | **0.20** | **$6,918** | **5,87,988** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates — All Tracked Text (`K = 1.026 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.026 | 2.47 | 374.8 | 3.52 | 0.70 | **$27,738** | **23,57,694** |
| Basic COCOMO 81 — Semi-Detached | 1.026 | 3.09 | 469.3 | 3.71 | 0.83 | **$34,734** | **29,52,417** |
| COCOMO II.2000 — Nominal | 1.026 | 3.02 | 459.7 | 5.22 | 0.58 | **$34,022** | **28,91,862** |
| COCOMO II.2000 — Classical Calibrated | 1.026 | 1.43 | 217.1 | 4.11 | 0.35 | **$16,069** | **13,65,869** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **1.026** | **0.64** | **97.6** | **3.19** | **0.20** | **$7,227** | **6,14,272** |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **2** attributed AI session(s) and enriched via `gh` for `cyberia-org/bijra-high-school`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/bijra-high-school`](https://github.com/cyberia-org/bijra-high-school) (Public, `769 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **2** |
| **Deduplicated Brain Data** | **0.63 MB** (`647.5 KB`) |
| **Raw Brain On-Disk Footprint** | 0.82 MB (`835.2 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **9,083** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.74 KB/SLOC` (`10.3 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `0.84x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$6,002** (`5,10,187 INR`, `0.53 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.74% share)** | **$3** (`223 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 94.0 KB | 0.09 MB | 14.5% |
| Steps, Tasks & Messages | 50.5 KB | 0.05 MB | 7.8% |
| Scratch Scripts (`scratch/`) | 74.3 KB | 0.07 MB | 11.5% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 428.7 KB | 0.42 MB | 66.2% |

<!-- END_BRAIN_DATA_ADDENDUM -->
