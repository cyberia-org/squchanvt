# COCOMO II.2000 & COCOMO 81 Engineering Report — `squchanvt` (`@SquChanVT`)

- **Repository:** https://github.com/cyberia-org/squchanvt
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/squchanvt/cocomo.html
- **Reference:** [YouTube `@squchanvt`](https://youtube.com/@squchanvt)
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `docs/COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets (`web/assets/avatar.jpg`)

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 3 | 873 | 106 | 0 | **767** |
| Rust (`crates/*`) | 2 | 360 | 31 | 10 | **319** |
| Manifests, CI & Scripts | 5 | 90 | 10 | 0 | **80** |
| Markdown Docs (`README.md`) | 1 | 27 | 7 | 0 | **20** |
| Other Config (`.gitignore`, `LICENSE`) | 2 | 23 | 4 | 0 | **19** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **1,166** |
| **All Tracked Text Total** | **13** | — | — | — | **1,205** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 1.166$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.166 | 2.82 | 428.6 | 3.71 | 0.76 | **$31,745** | **26,98,324** |
| Basic COCOMO 81 — Semi-Detached | 1.166 | 3.56 | 541.6 | 3.90 | 0.91 | **$40,110** | **34,09,361** |
| COCOMO II.2000 — Nominal | 1.166 | 3.48 | 529.1 | 5.46 | 0.64 | **$39,186** | **33,30,773** |
| COCOMO II.2000 — Classical Calibrated | 1.166 | 1.60 | 242.8 | 4.23 | 0.38 | **$17,980** | **15,28,303** |
| COCOMO II.2000 — AI-Tools Calibrated | 1.166 | 0.70 | 106.5 | 3.31 | 0.21 | **$7,886** | **6,70,312** |

### B. All Tracked Text ($K = 1.205$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.205 | 2.92 | 443.7 | 3.76 | 0.78 | **$32,861** | **27,93,167** |
| Basic COCOMO 81 — Semi-Detached | 1.205 | 3.70 | 561.9 | 3.95 | 0.94 | **$41,616** | **35,37,334** |
| COCOMO II.2000 — Nominal | 1.205 | 3.61 | 548.6 | 5.52 | 0.65 | **$40,629** | **34,53,489** |
| COCOMO II.2000 — Classical Calibrated | 1.205 | 1.65 | 251.1 | 4.27 | 0.39 | **$18,597** | **15,80,752** |
| COCOMO II.2000 — AI-Tools Calibrated | 1.205 | 0.72 | 109.9 | 3.34 | 0.22 | **$8,140** | **6,91,871** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **1,166 SLOC** (`10` files) | **1,205 SLOC** (`13` files) |
| **COCOMO II.2000 — Nominal** | **3.48 PM** · 5.46 mo · **$39,186** (`33,30,773 INR`) | 3.61 PM · 5.52 mo · **$40,629** (`34,53,489 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **1.60 PM** · 4.23 mo · **$17,980** (`15,28,303 INR`) | 1.65 PM · 4.27 mo · **$18,597** (`15,80,752 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.70 PM** · 3.31 mo · **$7,886** (`6,70,312 INR`) | 0.72 PM · 3.34 mo · **$8,140** (`6,91,871 INR`) |

---

## 4. Methodology & Calibration Equations

Post-Architecture equations (Boehm et al., 2000): `E = 2.94 · K^E_exp · EAF`, `T = 3.67 · E^F`, `P = E / T`, `Cost_USD = E · $11,257.20`, `Cost_INR = Cost_USD × 85`.

- **Nominal:** `ΣSF = 18.97`, `E_exp = 1.0997`, `F = 0.31794`, `EAF = 1.000000`
- **Classical Calibrated:** `ΣSF = 11.56`, `E_exp = 1.0256`, `F = 0.30312`, `EAF = 0.464095`
- **AI-Tools Calibrated:** `ΣSF = 5.22`, `E_exp = 0.9622`, `F = 0.29044`, `EAF = 0.205543` (`TOOL = Very High`)
