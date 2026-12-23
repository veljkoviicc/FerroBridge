# FerroBridge Desktop — application guide

**FerroBridge.exe** is the native Windows desktop application for FerroBridge: a single window that
detects the hardware, evaluates CPU/GPU compatibility for the Rust *New Engine* (Ferrite), manages the
local offline dedicated server, launches the research client under Intel SDE, and edits reversible
in-engine cvar profiles.

> **Made by Vortex Systems.** Rust + egui/eframe, raw Win32, no installer required.

![FerroBridge Dashboard](../screenshots/desktop-app/01-dashboard.png)

- **Download:** [FerroBridge.exe — release `desktop-v0.1.0`](https://github.com/veljkoviicc/FerroBridge/releases/download/desktop-v0.1.0/FerroBridge.exe)
- **UI tour video (30 s):** [`screenshots/desktop-app/ui-tour.mp4`](../screenshots/desktop-app/ui-tour.mp4)
- **Screenshot gallery:** [`screenshots/desktop-app/`](../screenshots/desktop-app/) (all 12 pages)
- **Build instructions:** [`app/README.md`](../app/README.md)

---

## 1. Requirements

| Requirement | Details |
|---|---|
| OS | Windows 11 x64 with a Vulkan-capable GPU |
| Game install | Rust *RustStaging* branch containing `RustClient.exe` and `server\RustDedicated.exe` |
| CPU emulation | **Intel SDE 10.17.0** downloaded separately from Intel (not bundled/redistributed). Put `sde.exe` at `C:\sde\sde.exe`, or set the path in **Settings → sde.exe override** |
| Anti-cheat | **Easy Anti-Cheat must not be running.** The app refuses to launch the client while an EAC process is detected and never starts EAC itself |
| Network | Localhost only (`127.0.0.1`). No protected/online server is ever contacted |

No installation is needed: `FerroBridge.exe` is a single portable executable. Runtime data is stored
under `%LOCALAPPDATA%\FerroBridge` (`settings.json`, `logs\`, `backups\`, `server\`, `reports\`); nothing
is written into the game folder except the reversible `cfg\client.cfg` cvar edits, which always create
a timestamped backup first.

## 2. First run

1. Download `FerroBridge.exe` and run it (if SmartScreen shows a prompt for the downloaded file, choose
   *More info → Run anyway*).
2. The app auto-detects the CPU (CPUID/XSAVE), GPU (Vulkan), memory and the RustStaging install, then
   shows the verdict on the **Dashboard**.
   - Reference result on the 2× Xeon E5-2697 v2 + GTX 1080 Ti machine: **COMPATIBLE WITH EMULATION
     (Intel SDE)**.
   - If Intel SDE or RustStaging is not found, open **Settings** and set the paths (or put `sde.exe` in
     `C:\sde\`).
3. On the **Game Launcher** page confirm:
   - Command: `sde.exe -hsw -sync_avx512_state 0 -chip_check_disable 1 -- RustClient.exe`
   - Environment: `VK_LOADER_LAYERS_DISABLE=VK_LAYER_MEDAL_CAPTURE_V2`
   - Target: `127.0.0.1:28015 (localhost only)`
   - EAC guard: **EAC not running**
4. Check **Local Server Manager** settings (port 28015, seed 12345, world 1000, max 8 players) and
   press **START COMPLETE RESEARCH SESSION** on the Dashboard (or the individual buttons on the
   server/launcher pages).

## 3. What happens when a session starts

1. `RustDedicated.exe` starts hidden with `--no-online-backends --content-folder <RustStaging>
   -batchmode -nosteam -insecure` and `FERRITE_RUSTBOOT_OFFLINE=1`. Readiness is parsed from the
   server log (`Server startup complete`).
   - Measured on the reference machine: first run (world generation) **73.8 s**, later starts reusing
     `server\userdata` **23.2–23.4 s**.
   - If UDP 28015 is already bound, the app reports the conflict and does not spawn a second server.
2. `sde.exe` starts `RustClient.exe` from the RustStaging folder; the status moves
   `STOPPED → BOOTING → AT MENU` by parsing the `[Bootstrap]` stages of
   `local\logs\client-*.log` (measured **≈305 s** to menu on the reference machine; slow SDE stalls of
   60–100 s are normal).
3. In the game menu join the local server manually: **PLAY → SEARCH → `127.0.0.1:28015` → Enter**
   (automatic joining is not implemented yet; see §8).
4. **STOP CLIENT / STOP SESSION** terminates the whole process tree via a Win32 Job Object
   (`KILL_ON_JOB_CLOSE` + `TerminateJobObject`) — `sde.exe`, `RustClient.exe` and `RustDedicated.exe`
   are all cleaned up. EAC was never started at any point.

## 4. The 12 pages

| Group | Page | What it does |
|---|---|---|
| Overview | **Dashboard** | Compatibility verdict, live session status (server, client, EAC, SDE), one-click session start/stop, processor/graphics/system/RustStaging summary, quick actions |
| Analysis | **Hardware Detection** | Full `HardwareReport` (CPU CPUID/XSAVE flags, topology/NUMA/caches, memory, Vulkan device), JSON export to `reports\` |
| Analysis | **CPU Compatibility** | Compatibility decision for the detected CPU, evidence legend, supported CPU architecture table |
| Analysis | **GPU Analysis** | Vulkan device details (vendor, API, driver, VRAM, timeline semaphores), VRAM budget check, GPU support matrix |
| Analysis | **Dependencies** | Checks for OS, Vulkan runtime, GPU driver, Intel SDE, RustStaging client/server |
| Analysis | **RustStaging Installation** | Install folder inspection, client/server binaries, cfg and log locations |
| Run | **Local Server Manager** | World configuration (port, identity, hostname, seed, world size, players, timeout, level), start/stop, live server log tail |
| Run | **Game Launcher (Research Mode)** | Launch profile (validated SDE flags, env, target), EAC guard, client launch/stop, complete session, stage monitor |
| Tuning | **Performance Profiles** | Four candidate in-engine cvars (`shadowcaching.enabled`, `culling.toggle`, `indirect_instancing.enabled`, `graphics.reflexmode`) with target values, single-line diff, timestamped backup, per-backup **Restore** |
| Tuning | **Benchmark** | Reference baseline measured on the reference machine; automated benchmark runner is a later phase |
| Tools | **Diagnostics** | Runtime paths, SDE/game detection, application log viewer |
| Tools | **Settings** | Game folder / `sde.exe` overrides, *Keep server running* behaviour, data locations, **About FerroBridge** (Vortex Systems credits) |

## 5. Cvar profiles (reversible)

**Performance Profiles** edits only in-engine cvars in `cfg\client.cfg` — no visual quality preset is
reduced and no file is patched:

1. Tick a cvar, choose **Target value**, press **APPLY SELECTED**.
2. The app backs up `client.cfg` to `%LOCALAPPDATA%\FerroBridge\backups\client.cfg.<stamp>`, rewrites
   only the selected lines (CRLF line endings and quoting preserved), and logs the exact diff.
3. **Restore** writes a backup back byte-for-byte — verified: after apply + restore the file SHA-256 is
   identical to the original (`27d86eb5…f00fc8f2`).
4. **Restore Defaults** in the Backups card restores the newest backup.

All four cvars are *candidates*: A/B effect measurements on the reference machine are pending, so they
are offered as opt-in experiments, not guaranteed speed-ups.

## 6. Measured results on hardware without AVX2 (reference machine)

Everything below was **measured** on the reference machine (2× Xeon E5-2697 v2 — Ivy Bridge-EP,
x86-64-v2 + AVX1, **no AVX2/FMA3/BMI1/BMI2/F16C** — 192 GB DDR3 ECC, GTX 1080 Ti 11 GB, Windows 11
25H2, RustStaging build `1.0.0+c0d0cc729`). Raw data: `data/`, reports: `docs/`.

| Metric | Measured result | Source |
|---|---|---|
| Native launch without SDE | **Fails** — NativeAOT fail-fast `0xC0000602` (client is compiled for x86-64-v3) | `docs/PHASE2_RESEARCH.md` |
| Ivy-invalid static instructions | **0.13 %** (41,782 / 31,327,752), but hot-loop amplification is decisive at runtime | `data/rustclient-isas*.csv` |
| SDE emulation tax (synthetic loops) | **21.3×** slower on AVX1 loops; **116.5×** on AVX2 loops; 48-thread scaling 6.3× vs 23× native; flag tuning buys only 1–3 % | `docs/PHASE3_RESEARCH.md`, `data/PHASE3_PERFORMANCE_RESULTS.csv` |
| Client boot to main menu under SDE | **271–311 s** typical (measured 305 s via FerroBridge); menu FPS 97–155 focused | `docs/PHASE3_FOLLOWUP_RESULTS.md`, app run 2026-12-23 |
| Local server (native, no SDE) | **~20–74 s** to `Server startup complete` (first run generates world; restart 23 s with existing userdata) | `docs/PHASE3_FOLLOWUP_RESULTS.md`, app run 2026-12-23 |
| In-world FPS (2560×1440, no upscaling) | **27–41 FPS**, GPU 78–100 % (GPU-bound on the 1080 Ti, not by SDE); ~9.7 GB VRAM; client WS 12–13 GB | `data/PHASE4_INGAME_OSD_SAMPLES.csv`, `screenshots/04…08` |
| Stability | No crash during a ~40-minute in-world session with deaths and alt-tabs; known non-fatal `Missing vendor list` overlay | `docs/PHASE3_FOLLOWUP_RESULTS.md` |
| EAC | Never started, never bypassed; all runs offline on `127.0.0.1` | all reports |

Interpretation is kept explicit: the numbers above are **measurements on one machine**; support for
other CPU/GPU families in `docs/HARDWARE_SUPPORT.md` is marked *expected* or *unverified*, not measured.

## 7. Screenshots

| | |
|---|---|
| ![Dashboard](../screenshots/desktop-app/01-dashboard.png) **01 Dashboard** | ![Hardware](../screenshots/desktop-app/02-hardware.png) **02 Hardware Detection** |
| ![CPU](../screenshots/desktop-app/03-cpu-compatibility.png) **03 CPU Compatibility** | ![GPU](../screenshots/desktop-app/04-gpu-analysis.png) **04 GPU Analysis** |
| ![Dependencies](../screenshots/desktop-app/05-dependencies.png) **05 Dependencies** | ![RustStaging](../screenshots/desktop-app/06-ruststaging.png) **06 RustStaging** |
| ![Server](../screenshots/desktop-app/07-local-server.png) **07 Local Server Manager** | ![Launcher](../screenshots/desktop-app/08-game-launcher.png) **08 Game Launcher** |
| ![Profiles](../screenshots/desktop-app/09-performance-profiles.png) **09 Performance Profiles** | ![Benchmark](../screenshots/desktop-app/10-benchmark.png) **10 Benchmark** |
| ![Diagnostics](../screenshots/desktop-app/11-diagnostics.png) **11 Diagnostics** | ![Settings](../screenshots/desktop-app/12-settings.png) **12 Settings / About** |

Video tour of the navigation and page transitions: [`screenshots/desktop-app/ui-tour.mp4`](../screenshots/desktop-app/ui-tour.mp4).

## 8. Current status and known gaps

The application implements the Phase 3–4 core and the reversible profiles (Phase 10). Still pending
from [`docs/MASTER_IMPLEMENTATION_PLAN.md`](MASTER_IMPLEMENTATION_PLAN.md):

- Dependency setup wizard with consented official-source downloads (Phase 5).
- Adopt an already-running server; automatic join of `127.0.0.1:28015` and automatic `KeepServer`
  wiring on client exit (Phases 6–7).
- Community hardware report export/import for the compatibility DB (Phase 8).
- Performance monitoring / PresentMon integration (Phase 9) and the automated benchmark runner
  (Phase 11) — the Benchmark page currently shows only the measured reference baseline.
- Installer + shortcuts + uninstall (Phase 12).

Pages that describe a later phase say so explicitly and never show fabricated results.

## 9. Safety boundaries

- Easy Anti-Cheat is **never started, modified or bypassed**; the launcher blocks the client if EAC is
  running.
- Research client only connects to `127.0.0.1`; no protected server is contacted.
- Original Rust and EAC files are never modified: no DLL injection, no binary patches, no game-file
  edits. Only launch flags, environment variables and reversible `client.cfg` cvars (with backup,
  diff and restore) are used.
- Intel SDE and Rust are never downloaded, bundled or redistributed by the app.
- No quality presets are silently reduced, no overclock/BIOS/registry/security changes.

## 10. Build from source

```sh
cd app
cargo test            # 9/9 unit tests
cargo build --release # -> target/release/FerroBridge.exe
```

Toolchain requirements (Rust stable, GNU binutils `dlltool.exe`/`as.exe`) are listed in
[`app/README.md`](../app/README.md). Architecture: [`docs/MASTER_ARCHITECTURE.md`](MASTER_ARCHITECTURE.md).

## Credit & license

**Made by Vortex Systems.** Found, researched and documented by Vortex Systems.
MIT — see [`LICENSE`](../LICENSE). Not affiliated with Facepunch Studios, Easy Anti-Cheat or Intel.
