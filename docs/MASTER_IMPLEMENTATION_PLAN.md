# FerroBridge — Master Implementation Plan

Phases follow the project brief (§18). Each phase lists concrete deliverables and how it is
verified. Status is updated as work lands on the `feat/desktop-app` branch.

| # | Phase | Deliverables | Verification | Status |
|---|---|---|---|---|
| 1 | Repository audit | audit of scripts/docs/data; this plan; `KNOWN_LIMITATIONS.md`; `MASTER_ARCHITECTURE.md` | every existing script/doc referenced and preserved | done |
| 2 | Application architecture | technology choice (Rust + egui), module map, data locations, safety boundaries (`MASTER_ARCHITECTURE.md`) | review vs. brief constraints | done |
| 3 | Rust core + hardware detection | crate `app/`; CPU CPUID + OS XSAVE; topology/NUMA/cache; memory; Vulkan via `ash`; `HardwareReport` JSON; compatibility DB + decision; RustStaging/SDE discovery; 8 unit tests | `cargo test` (8/8); `FerroBridge.exe` on reference machine: Xeon E5-2697 v2, 24C/48T, x86-64-v2+AVX1, GTX 1080 Ti 11320 MB, Vulkan 1.4.312, driver 581.57, 196573 MB RAM; verdict COMPATIBLE WITH EMULATION (Intel SDE found) | done |
| 4 | GUI implementation | egui dark theme, sidebar with 12 pages (Dashboard, Hardware Detection, CPU Compatibility, GPU Analysis, Dependencies, RustStaging Installation, Local Server Manager, Game Launcher, Performance Profiles, Benchmark, Diagnostics, Settings); live status indicators; log pane | manual run on reference machine; all 12 pages visited and show real data; eframe/egui 0.38 API (`App::ui`, unified `Panel`) | done |
| 5 | Dependency setup wizard | first-run wizard; checks OS/deps/RustStaging/SDE/Vulkan/GPU driver; SDE locate-only (never bundled); official-source downloads with consent, progress, errors, logs, retry | run on clean profile; simulated missing paths | pending |
| 6 | Local Server Manager | start/stop/adopt, args from Phase 4, readiness parse, port conflict, world persistence, seed/size/players config, log viewer | start server from app, wait `Server startup complete`, stop, restart; confirm save kept | pending |
| 7 | Research Client Launcher | EAC guard, SDE launch with validated flags/env, bootstrap stage monitor, auto-connect 127.0.0.1 only, session buttons, KeepServer, cleanup | E2E: Compose Session on reference machine → menu → world; verify 27–41 FPS in-world; confirm EAC never starts | pending |
| 8 | Compatibility database | JSON DB seeded from `docs/HARDWARE_SUPPORT.md` (Nehalem…Broadwell, Bulldozer/Piledriver/Ryzen, Intel/AMD GPUs); evidence states; export/import community hardware reports | unit tests for classification; DB loads in app | pending |
| 9 | Performance monitoring | FPS/frametime via in-game overlay parsing and/or PresentMon ETW; CPU per-core, GPU util/clocks/VRAM (PDH/DXGI/NVML), RAM | compare with `data/PHASE4_INGAME_OSD_SAMPLES.csv` baseline | pending |
| 10 | Optimization profiles | reversible cvar profiles with backup/diff/restore; apply to `cfg/client.cfg` copy; Restore Defaults | apply → diff → restore byte-identical | pending |
| 11 | Automated benchmarking | runner ≥3 runs, metadata capture, raw CSV, avg/1% low/pacing, before/after report; chart export | run on reference machine; report reproducible | pending |
| 12 | Packaging & testing | release build, `FerroBridge.exe` + installer (`FerroBridge Setup.exe`), shortcuts, uninstall, verify installed files; docs update; tag/release | install → run → uninstall on reference machine; existing `FerroBridge.cmd` still works | pending |

## Working rules
- New branch `feat/desktop-app`; logical commits per phase; existing files unchanged unless a bug
  fix requires it (documented in the commit message).
- Every phase independently testable; run `cargo test` + `cargo build --release` after each phase.
- Blockers caused by undocumented Ferrite behavior are documented in `KNOWN_LIMITATIONS.md`, and
  work continues on independent components. No placeholder buttons in a release build.
