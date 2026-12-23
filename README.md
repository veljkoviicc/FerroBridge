# FerroBridge

**Running Rust's "New Engine" (Ferrite) on Ivy Bridge — offline compatibility research, measurements and step-by-step guide.**

> **Found, researched and documented by Vortex Systems.**

[![Download FerroBridge v1.1.0](https://img.shields.io/badge/Download-FerroBridge%20v1.1.0%20(zip)-2ea44f?style=for-the-badge&logo=github&logoColor=white)](https://github.com/veljkoviicc/FerroBridge/releases/latest/download/FerroBridge-v1.1.0.zip)
[![Download FerroBridge Desktop](https://img.shields.io/badge/Download-FerroBridge.exe%20(Desktop%20v0.1.0)-ff7a34?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/veljkoviicc/FerroBridge/releases/download/desktop-v0.1.0/FerroBridge.exe)

**Two ways to run it:**
- **Desktop app — [FerroBridge.exe (desktop-v0.1.0)](https://github.com/veljkoviicc/FerroBridge/releases/download/desktop-v0.1.0/FerroBridge.exe)** — portable Windows app with hardware detection, server manager, launcher, profiles and diagnostics. Guide: [`docs/DESKTOP_APP.md`](docs/DESKTOP_APP.md).
- **One-click script launcher — [FerroBridge-v1.1.0.zip](https://github.com/veljkoviicc/FerroBridge/releases/latest/download/FerroBridge-v1.1.0.zip)** — extract, double-click `FerroBridge.cmd` (see [Quick start](#quick-start-double-click-ferrobridgecmd)). All downloads: [Releases](https://github.com/veljkoviicc/FerroBridge/releases).

FerroBridge is a bridge for running the Rust *New Engine* (Ferrite) client on CPUs that lack the instruction sets its `.NET 11 NativeAOT` build requires (AVX2, FMA3, BMI1, BMI2, F16C) — here an **Ivy Bridge-EP** platform (2× Xeon E5-2697 v2, 48 logical CPUs, GTX 1080 Ti, Windows 11).
The only method that boots the unmodified client is **Intel SDE 10.17.0**. On top of it, an offline dedicated-server setup using the shipped Ferrite server lets the SDE-emulated client **join a local server and enter the world**, reaching **27–41 FPS** in-world on the tested hardware.

> Detailed per-phase reports are in [`docs/`](docs/) (English). All raw data is in [`data/`](data/), charts in [`charts/`](charts/), curated screenshots in [`screenshots/`](screenshots/).

---

## Tested specifications

| Component | Specification |
|---|---|
| Machine | HP ProLiant ML350p Gen8 |
| CPU | 2× Intel Xeon E5-2697 v2 (Ivy Bridge-EP), 12 cores / 24 threads each = 24 cores / 48 logical CPUs, 2.7 GHz base / 3.5 GHz turbo |
| CPU ISA | SSE4.2, POPCNT, AVX1 — **no AVX2, no FMA3, no BMI1, no BMI2, no F16C** |
| RAM | 192 GB DDR3 ECC |
| GPU | NVIDIA GeForce GTX 1080 Ti, 11 GB, driver 581.57, Vulkan 1.4.312 |
| OS | Windows 11 25H2 (build 26200), x64 |
| Game install | Rust *RustStaging* branch: `I:\SteamLibrary\steamapps\common\RustStaging` |
| Client | `RustClient.exe` — build `1.0.0+c0d0cc729` (Rust `133092`, Engine `16547`, 2026-12-21); earlier phases measured build `27574074` |
| Dedicated server | `server\RustDedicated.exe` — shipped Ferrite server (.NET 11 CoreCLR), same build/changeset as the client |
| CPU emulation | Intel SDE 10.17.0 (external download from Intel, not included here) |
| Display (in-game measurements) | 2560×1440 fullscreen, VSYNC off, MAX FRAMERATE 240, DYNAMIC UPSCALING off, UPSCALING off |
| Server used for in-game test | local `RustDedicated.exe`, `-nosteam -insecure`, seed 12345, world size 1000, 1 player |
| Testing date | 2026-12-21 |

---

## Hardware support (CPUs and GPUs)

Full details, evidence levels and how to report new hardware: [`docs/HARDWARE_SUPPORT.md`](docs/HARDWARE_SUPPORT.md).
Short version — **nothing is patched and there is no whitelist**; `RustClient.exe` is `.NET 11` NativeAOT for **x86-64-v3**
(AVX2 + FMA3 + BMI1 + BMI2 + F16C), the server is ordinary `.NET 11` CoreCLR and runs natively on x86-64-v2.

**CPUs**

| CPU family | Runs the client | Status |
|---|---|---|
| Intel Core i5 / i7 4th gen (Haswell, 2013)+, Xeon E5 v3/v4+, AMD Ryzen (Zen 1+) / EPYC — i.e. x86-64-v3 | Native, no SDE needed | Expected (not tested here) |
| Intel Core i5 / i7 2nd–3rd gen (Sandy Bridge 2xxx, Ivy Bridge 3xxx), Xeon E5 v1/v2 — x86-64-v2 + AVX1 | **Intel SDE** via FerroBridge | **Tested** on Xeon E5-2697 v2 (same ISA); desktop i5/i7 expected |
| Intel Core i7 / i5 1st gen (Nehalem / Westmere: i7-9xx, i7-8xx, i5-7xx, i5-6xx, 2008–2010), AMD FX Bulldozer/Piledriver | Intel SDE (AVX1 also emulated; slower; AMD hosts unverified) | Unverified |
| Core 2 / Pentium (below x86-64-v2), ARM64, non-x86 | — | Not supported |

**GPUs** (Vulkan is required; the GPU is never emulated)

| GPU | Status |
|---|---|
| NVIDIA GTX 1080 Ti 11 GB, driver 581.57, Vulkan 1.4.312 | **Tested** (reference; in-world uses ~9.7 GB VRAM) |
| Other NVIDIA Pascal / Turing / Ampere / Ada / Blackwell (GTX 10xx, RTX 20–50, TITAN) | Expected |
| AMD Radeon GCN / RDNA, Intel Arc / Iris Xe (Vulkan 1.2+) | Unverified |
| Maxwell / Kepler, < 8 GB VRAM, no Vulkan | Unverified / not supported |

The launcher prints the detected CPU and GPU at start; the client prints a `CPU` / `GPU` block into
`local\logs\client-*.log` (model, Vulkan API + driver, VRAM, SM) — include it when reporting results for untested hardware.

---

## Quick results (measured)

| Question | Answer | Evidence |
|---|---|---|
| Can Ferrite run on Ivy Bridge without emulation? | **No.** `RustClient.exe` is NativeAOT compiled for x86-64-v3 and fail-fasts (`0xC0000602`) at launch. Only **0.13 %** of static instructions (41,782 / 31,327,752) are Ivy-invalid, but hot loops amplify them at runtime. | `docs/PHASE2_RESEARCH.md`, `data/rustclient-isas*.csv` |
| Does any faster no-patch Windows DBT exist? | **No.** Intel SDE 10.17.0 is the only verified option (Linux / ARM / AVX-512-only tools excluded). | `docs/COMPATIBILITY_MATRIX.md`, `docs/PHASE3_COMPATIBILITY_MATRIX.md` |
| How slow is SDE? | Host-supported AVX1 loop: **21.3× slower** (Pin/DBT tax). AVX2 loop: **116.5× slower** than native AVX1. 48-thread scaling 6.3× vs 23× native. SDE flag tuning buys only **1–3 %**. | `docs/PHASE3_RESEARCH.md`, `data/PERFORMANCE_RESULTS.csv`, `data/PHASE3_PERFORMANCE_RESULTS.csv` |
| Does the client boot offline? | **Yes.** `sde -hsw -sync_avx512_state 0 -chip_check_disable 1 -- RustClient.exe` reaches the main menu in **271–311 s** (bootstrap ~157–203 s), no crash. Server browser works (141 internet / 90 community servers listed, EAC off). Menu FPS 97–155 (focused) / 64–69 (background). | `docs/PHASE3_FOLLOWUP_RESULTS.md` §1, §4.1 |
| Can you join a server? | **Yes, locally.** The shipped `RustDedicated.exe` runs natively (no SDE) fully offline with `--no-online-backends -nosteam -insecure`, and with `FERRITE_RUSTBOOT_OFFLINE=1` the host's own `DevelopmentBypass` (`OfflineSteamAuth` Harmony prefix on `Auth_Steam.Run`) lets the client authenticate. Join via browser search: `127.0.0.1:28015`. | `docs/PHASE3_FOLLOWUP_RESULTS.md` §3, §4.3; `logs/server-local.log` |
| In-game performance? | **27–41 FPS** in-world at 2560×1440 (no upscaling), GPU 78–100 % — GPU-bound by the 1080 Ti, not by SDE. Client WS 12–13 GB. No crashes while playing; recurring bear deaths and a non-fatal `Missing vendor list` overlay. | `docs/PHASE3_FOLLOWUP_RESULTS.md` §5, `data/PHASE4_INGAME_OSD_SAMPLES.csv`, `screenshots/` |
| Playable on EAC-protected servers? | **No — and do not try.** An SDE-instrumented client must never be used with EAC or against protected servers (ban risk). Everything here was done with EAC stopped and never launched. | All docs |

---

## Desktop application — `FerroBridge.exe` (made by Vortex Systems)

![FerroBridge Desktop Dashboard](screenshots/desktop-app/01-dashboard.png)

**[Download FerroBridge.exe (desktop-v0.1.0)](https://github.com/veljkoviicc/FerroBridge/releases/download/desktop-v0.1.0/FerroBridge.exe)** — one portable executable (Rust + egui), no installer, UI tour video and all 12 page screenshots are in [`screenshots/desktop-app/`](screenshots/desktop-app/). Full guide: [`docs/DESKTOP_APP.md`](docs/DESKTOP_APP.md).

What it does:

- **Hardware Detection** — CPU CPUID/XSAVE flags, topology/NUMA/caches, memory, Vulkan device (via `ash`), JSON export to `%LOCALAPPDATA%\FerroBridge\reports\`.
- **CPU / GPU compatibility** — verdict for the detected machine (reference: *COMPATIBLE WITH EMULATION (Intel SDE)*), evidence legend and the CPU/GPU support matrices.
- **Local Server Manager** — starts `RustDedicated.exe` hidden with the validated offline flags, parses readiness (`Server startup complete`), detects UDP port conflicts, restarts reusing `server\userdata`, tails the server log.
- **Research Client Launcher** — EAC guard (refuses to start while EAC runs), `sde.exe -hsw -sync_avx512_state 0 -chip_check_disable 1`, `VK_LOADER_LAYERS_DISABLE=VK_LAYER_MEDAL_CAPTURE_V2`, `[Bootstrap]` stage monitor to the main menu, localhost-only target `127.0.0.1:28015`.
- **One-click session** — `START COMPLETE RESEARCH SESSION` starts the server, waits for readiness, then launches the client under SDE; `STOP SESSION` kills the whole process tree through a Win32 Job Object.
- **Performance Profiles** — reversible in-engine cvars in `cfg\client.cfg` with single-line diff, timestamped backup and byte-identical **Restore** (verified SHA-256).
- **Settings / About** — path overrides, *Keep server running*, runtime data locations and the Vortex Systems credits.

Quick run: download `FerroBridge.exe` → run it (SDE auto-detected from `C:\sde\sde.exe`, or set it in **Settings**) → confirm EAC is not running → Dashboard → `START COMPLETE RESEARCH SESSION` → in game **PLAY → SEARCH → `127.0.0.1:28015` → Enter**. Never use it with EAC or on protected servers.

---

## Safety & scope (read first)

- **No original Rust or EAC file was modified.** No DLL injection, no patching, no game-file edits. Only launch-time flags and environment variables are used.
- **EAC was never started, bypassed or tampered with.** The EAC service stayed `STOPPED`; the client was launched directly, not through the Steam launcher.
- **No protected server was contacted.** Only the local offline server (`127.0.0.1:28015`) was joined intentionally. A few accidental clicks on public *unprotected* (no-EAC) servers in the server browser were rejected (`Wrong Client Branch: Staging clients can't join release servers!`) or cancelled before spawn.
- This is an **offline research/tinkering method**, not a way to play on official/EAC servers. Using an SDE-instrumented client with Easy Anti-Cheat is unsupported by Facepunch and may get your account banned — do not do it.
- The "offline" server does not load Steam/Epic/EAC libraries, but the generated map is transferred through Facepunch's map cache (`files.facepunch.com`) — internet is used for the map transfer. Joining with no internet at all is untested.
- **For actually playing Rust on this hardware, use the regular Unity branch (Steam app 252490)**, which runs natively with EAC support.

---

## How to run — step by step

### Option A — desktop app: `FerroBridge.exe` (recommended)

1. Download **[FerroBridge.exe (desktop-v0.1.0)](https://github.com/veljkoviicc/FerroBridge/releases/download/desktop-v0.1.0/FerroBridge.exe)** and double-click it (no install; portable exe). If SmartScreen warns about a downloaded file: *More info → Run anyway*.
2. Make sure **Easy Anti-Cheat is not running** and that **Intel SDE 10.17.0** is available (put `sde.exe` at `C:\sde\sde.exe`, or set **Settings → sde.exe override**). RustStaging is auto-detected; override it in **Settings** if needed.
3. On the **Dashboard** press **START COMPLETE RESEARCH SESSION**. The app starts the local server, waits for `Server startup complete` (~24–74 s), then launches `RustClient.exe` under Intel SDE and tracks the `[Bootstrap]` stages until **AT MENU** (~5 min).
4. In the game: **PLAY → SEARCH → type `127.0.0.1:28015` → Enter**, wait for the world to load and press a key on the sleeping screen.
5. Press **STOP SESSION** (or close the app) to terminate the server, SDE and client together.

Optional: **Performance Profiles** applies reversible in-engine cvars to `cfg\client.cfg` (backup + diff + restore); **Diagnostics** shows logs. Details, screenshots and the measured no-AVX2 results: [`docs/DESKTOP_APP.md`](docs/DESKTOP_APP.md).

### Option B — script launcher: double-click `FerroBridge.cmd`

Download the launcher: **[FerroBridge-v1.1.0.zip](https://github.com/veljkoviicc/FerroBridge/releases/latest/download/FerroBridge-v1.1.0.zip)** (or use [`FerroBridge.cmd`](FerroBridge.cmd) + [`FerroBridge.ps1`](FerroBridge.ps1) from this repo). Extract the zip wherever you like and double-click `FerroBridge.cmd`; Intel SDE 10.17.0 must be available (put `sde.exe` at `C:\sde\sde.exe`, or pass `-SdeExe <path>` as shown below). If Windows shows a "protected your PC" prompt for the downloaded file, choose "More info" → "Run anyway" (or right-click the zip → Properties → Unblock before extracting).

[`FerroBridge.cmd`](FerroBridge.cmd) (calls [`FerroBridge.ps1`](FerroBridge.ps1)) does the whole launch for you:

1. Checks that the game install exists and that Easy Anti-Cheat is **not** running (it never starts EAC).
2. Starts `RustDedicated.exe` hidden with `FERRITE_RUSTBOOT_OFFLINE=1`, `--no-online-backends -nosteam -insecure`, on UDP 28015 (or reuses a server already listening on that port), and waits for `Server startup complete` (~20–50 s, first run generates the world).
3. Starts `RustClient.exe` under Intel SDE (`sde.exe -hsw -sync_avx512_state 0 -chip_check_disable 1 -- RustClient.exe`, Medal Vulkan layer disabled) and prints the `[Bootstrap]` stages live until the main menu appears.
4. Prints the join hint (`PLAY → SEARCH → 127.0.0.1:28015 → Enter`).
5. When the client exits, stops the server it started (the world and logs stay in `%LOCALAPPDATA%\FerroBridge`).

Configuration (edit variables at the top of the `.cmd`, or run the `.ps1` yourself):

```powershell
# defaults: -GameDir I:\SteamLibrary\steamapps\common\RustStaging, SDE auto-detected
powershell -NoProfile -ExecutionPolicy Bypass -File FerroBridge.ps1 `
  -GameDir 'I:\SteamLibrary\steamapps\common\RustStaging' `
  -SdeExe  'C:\sde\sde.exe' `
  -Port 28015 -Seed 12345 -WorldSize 1000 -MaxPlayers 8
```

- Intel SDE auto-detection: `-SdeExe`, `%FERROBRIDGE_SDE%`, `%SDE_EXE%`, `sde*\sde.exe` next to the script, `C:\sde\sde.exe`, `I:\sde\sde.exe`.
- Extra switches: `-NoServer` (only the client), `-NoClient` (only the server; leaves it running in the background), `-KeepServer` (keep the server after the client exits), `-DataDir <dir>` (default `%LOCALAPPDATA%\FerroBridge`).
- The `.cmd` pauses at the end so you can read any error; the manual steps below explain what the launcher does.

### 0. Prerequisites

1. Windows 11 x64 with a Vulkan-capable GPU.
2. The Rust *RustStaging* install containing the New Engine client `RustClient.exe` and the Ferrite dedicated server `server\RustDedicated.exe`.
3. **Intel SDE 10.17.0** unpacked somewhere (e.g. `C:\sde\sde.exe`). Download it from Intel; it is not redistributed in this repository.
4. Make sure **Easy Anti-Cheat is not running** (do not start the game through Steam; do not launch EAC).
5. The scripts in `scripts/` assume the research workspace root is `C:\compat-research` and the game is at `I:\SteamLibrary\steamapps\common\RustStaging`; either use those paths or edit the `-Base` / path variables at the top of each script.

### 1. Start the local offline server (native, ~20 s)

`RustDedicated.exe` runs **natively** on Ivy Bridge (it is .NET 11 CoreCLR code without the AVX2 client kernels). Start it with:

```powershell
$env:FERRITE_RUSTBOOT_OFFLINE = '1'      # REQUIRED for clients to pass Steam auth offline
$base = 'C:\compat-research'
& 'I:\SteamLibrary\steamapps\common\RustStaging\server\RustDedicated.exe' `
  --no-online-backends `
  --user-data "$base\userdata" `
  --content-folder 'I:\SteamLibrary\steamapps\common\RustStaging' `
  --log "$base\server-local.log" --log-level info `
  -batchmode -nosteam -insecure `
  +server.port 28015 +server.identity compat_local +server.hostname CompatLocal `
  +server.seed 12345 +server.worldsize 1000 +server.maxplayers 8 +server.saveinterval 120 `
  +server.level "Procedural Map"
```

Or simply run [`scripts/phase4/start-server.ps1`](scripts/phase4/start-server.ps1) (`-Base`, `-Port`, `-Seed`, `-WorldSize`, `-MaxPlayers` parameters available).

Wait for `Server startup complete` in the log (the server then listens on UDP 28015; `-nosteam`, `-insecure`, `-batchmode` may appear as `Command '…' not found` in the game console — harmless). The first run generates a small 1000×1000 world (399 entities) in ~19 s.

Why these flags matter:
- `--no-online-backends` — keeps Steam/Epic libraries (master server, EAC) from loading.
- `-nosteam -insecure` — required together with `--no-online-backends`; otherwise the server crashes in `SteamInventory.GetDefinitions` / `SteamPlatform.Initialize`. (`-insecure` only turns off EAC on the server side; EAC is already not loaded.)
- `--content-folder <RustStaging>` — content location; without it the server exits with code 66.
- `FERRITE_RUSTBOOT_OFFLINE=1` — makes the host install its own `OfflineSteamAuth` prefix on `Auth_Steam.Run` (DevelopmentBypass), accepting offline connections. Without it the server throws `NullReferenceException` in `Steamworks.SteamServer.BeginAuthSession` and the client disconnects with `Authentication Timed Out` after 60 s.

### 2. Launch the client under Intel SDE (~4.5–5 min to the menu)

```powershell
$env:VK_LOADER_LAYERS_DISABLE = 'VK_LAYER_MEDAL_CAPTURE_V2'   # optional: skip Medal's Vulkan capture layer
cd 'I:\SteamLibrary\steamapps\common\RustStaging'
& 'C:\sde\sde.exe' -hsw -sync_avx512_state 0 -chip_check_disable 1 -- 'I:\SteamLibrary\steamapps\common\RustStaging\RustClient.exe'
```

- Use `-hsw -sync_avx512_state 0 -chip_check_disable 1` (best measured config; do **not** add `-concurrent_callbacks 1` — measured −44 % on 48-thread workloads; do **not** use `-fma_style sloppy` — rejected by SDE 10.17.0 with exit 255).
- Leaving `VK_LOADER_LAYERS_DISABLE=VK_LAYER_MEDAL_CAPTURE_V2` set skips Medal's Vulkan capture layer if Medal is installed. It did not measurably change boot time; it only removes a Vulkan wrapper.
- Do not pin to one socket (`-affinity`): unrestricted 48-LP affinity was faster.
- [`scripts/phase3/run-phase4-client-stay.ps1`](scripts/phase3/run-phase4-client-stay.ps1) wraps this launch, picks the newest `local\logs\client-*.log` and tracks the `[Bootstrap]` stages.

Expected timeline (build 133092): Launch → `Bootstrap Startup` ~114 s, Initializing Steam ~9 s, Loading Game Manifest ~9 s, Bootstrap Tier0 ~65 s, Config ~6 s, Items ~7 s, Menu UI ~3 s, Menu Background ~5 s, Waiting For Background Video ~5 s → main menu in ~271–311 s total. Peak working set ~6 GB. Occasional slow menu load (e.g. 97 s in `Loading Menu Background`) is a slow SDE path, not a hang — wait for it.

### 3. Join the local server

1. In the main menu open **PLAY** → server browser.
2. Click the **SEARCH** field, type `127.0.0.1:28015` and press **Enter**. (This triggers a direct connect, `Connecting: 127.0.0.1:28015 (Raknet)`. Searching by server name does not find it — the local server is not advertised.)
3. Wait while the world loads (~1.5 min under SDE: Loading World, Spawning World, Processing World, Finalizing World, Cleaning Up, then `prefab_warmup` ~62 s).
4. The character spawns asleep on a beach: the **YOU'RE SLEEPING — press any key to wake up** screen appears; press a key (e.g. Space).
5. A red `ERRORS: Missing vendor list` overlay is shown — **non-fatal**, the game continues.
6. Be aware: hostile bears roam the beach — you will likely be killed shortly after spawning. That is the server's default world, not a crash. Restart the server with `+server.npcs false` if you want to disable NPCs.
7. If you get disconnected, the **DISCONNECTED** toast has a **REJOIN** button.

### 4. What you should see

- In-world **27–41 FPS** at 2560×1440, GPU 78–100 %, OSD CPU 7–24 % (GPU-bound on the GTX 1080 Ti).
- Client working set grows to 12–13 GB; server ~1.2 GB with 0.1–1.4 % CPU.
- Death screens 39–82 FPS; game in background 85–87 FPS; no crash during a full ~40-minute session with multiple deaths and alt-tabs.
- Known non-fatal log entries: `Missing vendor list` overlay, occasional `ferrite-client: the render thread is stuck …` bursts on map load, ~160–188 ms single GPU frame hitches ~3.5 s after a death (screen transition), a few `PhysX InvalidParameter` warnings.

### 5. Stop / clean up

- Close the client window (or kill `RustClient.exe`), then stop `RustDedicated.exe` (or let it exit via its console). Runtime files (world saves, logs) stay under `--user-data` and the working directory; nothing was written into the game install.

### Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| Client disconnects after 60 s: `Authentication Timed Out` | Server started without `FERRITE_RUSTBOOT_OFFLINE=1` → `NullReferenceException` in `Steamworks.SteamServer.BeginAuthSession` (`Auth_Steam.Run`) | Set `FERRITE_RUSTBOOT_OFFLINE=1` and restart the server |
| Server crashes at startup: `NullReferenceException` in `SteamInventory.GetDefinitions` / `SteamPlatform.Initialize` | Started with `--no-online-backends` but without `-nosteam -insecure` | Add `-nosteam -insecure` |
| Server exits with code 66 | Missing `--content-folder` | Pass `--content-folder <RustStaging root>` |
| Client fail-fasts `0xC0000602` "The current CPU is missing one or more of the required instruction sets" | Launched without SDE (NativeAOT x86-64-v3 check) | Launch through `sde.exe` as in step 2 |
| SDE error `Invalid FMA style selected model`, exit 255 | `-fma_style sloppy` is not supported by SDE 10.17.0 | Remove that flag |
| Server browser search by name finds nothing | Local server is not advertised | Type `127.0.0.1:28015` in the SEARCH field and press Enter |
| Menu takes ~5 min / occasionally longer | SDE emulation (Pin/DBT + AVX2 emulation) | Wait; see `docs/PHASE3_FOLLOWUP_RESULTS.md` §2 |
| Red `Missing vendor list` overlay in game | Offline server has no vendor list | Ignore — non-fatal |

---

## Why SDE is the ceiling

- NativeAOT binary → no runtime flag can lower the x86-64-v3 baseline.
- Measured Pin/DBT tax alone: 21.3× on AVX1-only code; AVX2 emulation adds 81.7 % on top in the loop test; worst-case AVX2 loop 116.5×.
- SDE flag spread across 7 valid configs: 1.8 %.
- The real fix is an official `x86-64-v2` (or runtime-dispatched AVX2) NativeAOT build from Facepunch, or a Haswell+ CPU — see `docs/NEXT_STEPS.md` and `docs/PHASE3_NEXT_STEPS.md`.

---

## Repository layout

```
README.md              this file
LICENSE                MIT (Vortex Systems)
FerroBridge.cmd        one-click launcher (double-click)
FerroBridge.ps1        launcher logic (server + SDE client + cleanup)
app/                   FerroBridge desktop app source (Rust + egui) + README (build/run)
docs/                  English research reports
  DESKTOP_APP.md                  <- desktop app guide, screenshots, measured no-AVX2 results
  HARDWARE_SUPPORT.md             <- CPU/GPU support matrix (tested / expected / unverified)
  MASTER_ARCHITECTURE.md, MASTER_IMPLEMENTATION_PLAN.md, KNOWN_LIMITATIONS.md
  PHASE2_RESEARCH.md, COMPATIBILITY_MATRIX.md, PERFORMANCE_COMPARISON.md, NEXT_STEPS.md
  PHASE3_RESEARCH.md, PHASE3_COMPATIBILITY_MATRIX.md, PHASE3_PERFORMANCE_COMPARISON.md,
  PHASE3_NEXT_STEPS.md
  PHASE3_FOLLOWUP_RESULTS.md      <- client stability, per-LP profile, local server, in-game FPS
  reference/                      <- Intel SDE --help and RustDedicated --help dumps
data/                  raw measured CSVs (Phase 2, Phase 3, Phase 4 OSD samples, XED ISA profile)
charts/                15 SVG charts (startup, MT scaling, SDE config matrix, boot timeline, per-LP heatmap, ...)
screenshots/           8 curated in-game JPEGs (2560x1440 originals downscaled to 1920x1080) with FPS/GPU/CPU OSD
  desktop-app/          12 PNG screenshots of the FerroBridge desktop app + ui-tour.mp4 (30 s)
scripts/phase2/        Phase 2 bench harness (bench-synthetic.ps1, bench-client.ps1, analyze-isas.js, mtbench, make-charts.js)
scripts/phase3/        Phase 3/4 harness (avx2mix/membench sources, synth + client runs, run-phase4-client-stay.ps1)
scripts/phase4/        local server + watchdog (start-server.ps1, monitor-system.ps1, crop-osd.ps1, ui*.ps1)
scripts/tools/         small helpers (bench.ps1, runproc.ps1, mkpe.js, docdump.js, pin-log.txt)
logs/                  sanitized logs: server-local.log, trial logs, system-monitor.log, client console
```

Path notes: scripts default to `C:\compat-research` (research workspace root) and `I:\SteamLibrary\steamapps\common\RustStaging` (game install). Personal data in logs (user paths, player name, SteamID, window titles) was replaced with placeholders.

---

## Not included in this repository

- **Intel SDE 10.17.0 binaries** — third-party (Intel), download separately from Intel.
- **Rust game files, world saves, userdata** — the game install is required locally; generated world data is machine-specific.
- Third-party AVX2-fix project files (evaluated in Phase 2, not redistributed).
- Compiled benchmark binaries (`.exe`, `.pdb`) — sources (`*.c`, `*.cs`, `*.js`, `*.ps1`) are included in `scripts/`.
- **`FerroBridge.exe`** — built binary is not committed (see `.gitignore`); download it from the [desktop-v0.1.0 release](https://github.com/veljkoviicc/FerroBridge/releases/download/desktop-v0.1.0/FerroBridge.exe) or build it from [`app/`](app/README.md).

## Credit

**Found, researched and documented by Vortex Systems.**
FerroBridge desktop application (`FerroBridge.exe`) **made by Vortex Systems**.

## License

MIT — see [LICENSE](LICENSE). Research data and documents are provided as-is, without warranty; measurements are specific to the hardware/software versions listed in "Tested specifications".
