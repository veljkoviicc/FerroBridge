# FerroBridge — Master Architecture

_Owner: Vortex Systems · Target: Windows 11 x64 · Status: initial architecture (Phase 2)_

This document describes how the existing FerroBridge research repository becomes a standalone
desktop application (`FerroBridge.exe`) while keeping every existing script, measurement and
document intact.

---

## 1. Principles

1. **Nothing original is touched.** No Rust, EAC or RustStaging file is modified; no DLL injection,
   no binary patching, no anti-cheat bypass. Launch-time flags and environment variables only.
2. **EAC is never started.** The application refuses to launch the client while an Easy Anti-Cheat
   process is running, and never invokes the Steam/EAC launcher path.
3. **Localhost only.** The Research Mode client is only ever pointed at `127.0.0.1:<port>` of the
   locally started Ferrite dedicated server. The UI never offers public/internet servers.
4. **Evidence levels are data, not marketing.** Every compatibility row carries
   `TestedWorking | TestedNotWorking | Expected | Unverified | Unsupported` plus a source reference.
5. **Reversible changes only.** Any game config change (`cfg/client.cfg`) is backed up first, logged,
   and restorable with one button. No registry, BIOS, driver or OS modifications.
6. **Measured or not claimed.** Benchmarks store raw samples; reports distinguish measured values
   from assumptions.

## 2. Technology selection

| Option | Verdict | Reason |
|---|---|---|
| **Rust core + egui/eframe** | **Chosen** | Single self-contained native `.exe` (no WebView2, no runtime installer, no Node), direct Win32/Vulkan FFI, small memory footprint, immediate-mode UI adequate for tooling pages, works with the `x86_64-pc-windows-gnu` toolchain (no Visual Studio needed to build). |
| Tauri (Rust core + WebView2 frontend) | Rejected for v1 | Adds WebView2 runtime dependency, a web toolchain and IPC layer without a capability the app needs; heavier installer for a local hardware tool. |
| C#/.NET WinUI | Rejected | Adds a .NET runtime dependency; the spec prefers Rust where beneficial. |

Key crates: `eframe`/`egui` (GUI), `windows` (Win32: CPU topology, memory, processes, job objects,
DXGI), `ash` (dynamic Vulkan loader, device enumeration — no link-time dependency on Vulkan),
`serde`/`serde_json` (settings, compatibility DB, reports), `raw-cpuid`-free manual CPUID via
`core::arch::x86_64::__cpuid_count` + `_xgetbv` (OS XSAVE verification).

## 3. Repository layout

```
ferrite-ivy-bridge/
├─ FerroBridge.cmd, FerroBridge.ps1    existing one-click launcher (kept, unchanged behavior)
├─ app/                                 NEW Rust desktop application (crate `ferrobridge`)
│  ├─ Cargo.toml
│  └─ src/
│     ├─ main.rs                       entry, DPI awareness, eframe boot
│     ├─ app.rs                        egui pages + state machine
│     ├─ theme.rs                      dark theme
│     ├─ paths.rs                      RustStaging/Steam discovery, %LOCALAPPDATA%\FerroBridge
│     ├─ logging.rs                    structured file logging
│     ├─ hw/{cpu,gpu,memory,report}.rs Hardware Detection Engine
│     ├─ compat.rs                     compatibility database + evaluation
│     ├─ server.rs                     Local Server Manager
│     ├─ launcher.rs                   Research Client Launcher (SDE)
│     ├─ config.rs                     settings, profiles, cfg backup/restore
│     └─ benchmark.rs                  benchmark runner + reports
├─ docs/                               research reports + MASTER_* documents
├─ data/ charts/ screenshots/ logs/    existing research artifacts (unchanged)
└─ scripts/                            existing research scripts (unchanged)
```

## 4. Runtime data — `%LOCALAPPDATA%\FerroBridge`

| Path | Content |
|---|---|
| `logs\app-YYYYMMDD.log` | structured application log |
| `settings.json` | user settings (GameDir, SdeExe, server options, KeepServer, profiles) |
| `backups\client.cfg.<timestamp>` | backups made before any config change |
| `server\userdata`, `server\work`, `server\server.log` | local research server world + logs |
| `benchmarks\<id>\` | raw samples, metadata JSON, report |
| `reports\hardware-<host>.json` | shareable hardware report for the compatibility DB |

Nothing is written inside the game installation except the game's own runtime files; the only
game-dir write is `cfg/client.cfg` when the user explicitly applies a profile (backed up first).

## 5. Components

### 5.1 Hardware Detection Engine (`hw/`)
- **CPU**: CPUID leaf 0 (vendor), leaf 1 (family/model/stepping, SSE4.2/POPCNT/OSXSAVE/AVX/F16C),
  leaf 7 subleaf 0 (AVX2, BMI1, BMI2, HLE/RTM etc.), extended leaf `0x80000001` (LZCNT, MOVBE,
  `LAHF_LM`), `XGETBV(0)` to confirm OS-enabled XMM/YMM state (AVX usable only if OSXSAVE &&
  XCR0[2:1]=11b; AVX-512 if XCR0[7:5]=111b). Marketing names are never used to infer features.
- **Topology**: `GetLogicalProcessorInformationEx(RelationProcessorCore | RelationCache |
  RelationNumaNode)` → physical cores, logical processors, cache levels, NUMA nodes per socket;
  processor groups (dual-socket >64 LPs note); nominal MHz from registry.
- **Memory**: `GlobalMemoryStatusEx` (total/available/load), commit via `GetPerformanceInfo`.
- **GPU**: DXGI (`IDXGIFactory1::EnumAdapters1`) for adapter name, vendor/device id, dedicated VRAM
  and driver version from the display class registry key; Vulkan via `ash::Entry::load()` —
  instance version, physical devices with `deviceName`, `deviceType`, `apiVersion`,
  `driverVersion`, device-local heap sizes, timeline-semaphore support, `VK_EXT_device_fault`.
  The app degrades gracefully when `vulkan-1.dll` is absent.
- Output: `HardwareReport` serializable struct (used by dashboard, compatibility engine, benchmark
  metadata and the shareable hardware report).

### 5.2 Compatibility Engine (`compat.rs`)
- Static database seeded from `docs/HARDWARE_SUPPORT.md`: Intel Nehalem, Westmere, Sandy Bridge,
  Ivy Bridge, Haswell, Broadwell; AMD Bulldozer, Piledriver, Steamroller/Excavator, Ryzen; ARM64
  unsupported; each with ISA profile and evidence level.
- Evaluation of a live CPU: ISA level from CPUID (`v1`/`v2`/`v3`/`v4`), then decision:
  - `v3+` → `Compatible (native)` — run `RustClient.exe` without SDE.
  - `v2 + AVX1` → `Compatible with emulation` — Intel SDE path (tested: Ivy Bridge-EP Xeon E5 v2).
  - `v2, no AVX1` (1st-gen i5/i7) → `Experimental (emulation, AVX1 emulated)` — unverified.
  - below `v2` / non-x86 → `Unsupported`.
- Also checks: OS x64, Vulkan availability, VRAM vs ~9.7 GB measured working set, RAM vs
  12–14.6 GB client working set (warnings, not hard blocks).

### 5.3 RustStaging & Dependency Discovery (`paths.rs`)
- Steam `libraryfolders.vdf` parse → candidate `steamapps\common\RustStaging`; plus user override.
- Validates `RustClient.exe` and `server\RustDedicated.exe`; reads client build from
  `local\logs\client-*.log` or file version for display and client/server match warning.
- Intel SDE discovery mirrors `FerroBridge.ps1`: `-SdeExe`, `FERROBRIDGE_SDE`, `SDE_EXE`, repo
  `sde*`, `C:\sde\sde.exe`, `I:\sde\sde.exe`. SDE is **never downloaded or bundled** by the app;
  the Dependencies page shows where to get it and validates a user-supplied path.
- Vulkan runtime check (`vulkan-1.dll` load), GPU driver version, Visual C++ runtime presence —
  informational; automatic installation only from official vendor URLs with explicit consent and
  signature/hash display.

### 5.4 Local Server Manager (`server.rs`)
Reuses the validated Phase 4 procedure verbatim:
- Exe: `<GameDir>\server\RustDedicated.exe`, cwd `%LOCALAPPDATA%\FerroBridge\server\work`.
- Args: `--no-online-backends --user-data <dir> --content-folder <GameDir> --log <logfile>
  --log-level info -batchmode -nosteam -insecure +server.port <p> +server.identity <id>
  +server.hostname <name> +server.seed <s> +server.worldsize <w> +server.maxplayers <n>
  +server.saveinterval 120 +server.level "Procedural Map"`.
- Env: `FERRITE_RUSTBOOT_OFFLINE=1` (required offline auth bypass in the server host).
- Readiness: log contains `Server startup complete`; timeout 180 s (first run generates the world).
- Port conflict: UDP port probe; if occupied by an existing server, offer "adopt existing" (status
  only) or pick another port. No firewall rules are created.
- Stop: graceful kill of the child process; verify exit; world stays in `userdata`.
- Status polling: process alive, log tail, PID, uptime, CPU/WS.

### 5.5 Research Client Launcher (`launcher.rs`)
Validated sequence:
1. Validate client exe, server exe, matching build (warn on mismatch).
2. Refuse if any `EasyAntiCheat*` process is running.
3. Ensure local server is ready (start if asked).
4. Launch `sde.exe -hsw -sync_avx512_state 0 -chip_check_disable 1 -- <RustClient.exe>` with cwd
   `<GameDir>` and env `VK_LOADER_LAYERS_DISABLE=VK_LAYER_MEDAL_CAPTURE_V2`.
5. Follow `<GameDir>\local\logs\client-*.log` (newest new file) for `[Bootstrap]` stages → menu
   detection (`[Bootstrap] Done`).
6. Connect to localhost: documented UI path `PLAY → SEARCH → 127.0.0.1:28015 → Enter`; input
   automation is only sent while the Rust window is the foreground window and only types the
   localhost address (hard-coded guard: address must equal `127.0.0.1:<port>`).
7. Session monitor: client exit code, log tail, crash markers; stop server on exit unless
   `KeepServer`.
- Start Server / Launch Client / Start Complete Session / Stop Session are separate buttons.

### 5.6 Performance Monitoring & Profiles (`config.rs`, `benchmark.rs`)
- FPS/frametime capture: PresentMon-style ETW is optional and external; v1 reads the game's own
  overlay readings from screenshots only when requested, and computes system GPU/CPU from
  per-process counters (`Get-Counter`-equivalent via PDH). Profile recommendations are derived
  from measured bottleneck data (GPU-bound vs CPU-bound flags).
- Profiles are named sets of cvar overrides for `cfg/client.cfg` (e.g. *Shadow caching on*,
  *Culling*, *Indirect instancing*, *Fullscreen exclusive*), each with:
  before-value capture, backup, diff log, apply/restore, and a link to its benchmark result.
  Profiles never reduce visual quality presets unless the user opts in explicitly.
- Benchmark runs: ≥3 runs, metadata (hardware, build, driver, cfg hash, scene), raw CSV, summary
  (avg FPS, 1% low, frame pacing), before/after comparison report.

### 5.7 Logging & reliability
- Structured log lines `ts level component message` in `logs\app-*.log`; ring buffer in UI
  (Diagnostics page).
- Panic hook writes a crash report with backtrace to `logs\crash-*.txt`.
- Process cleanup on exit (owned server stopped; client left to user unless session stop).
- Config validated on load, defaults on parse error, backup copy kept.

## 6. Threading model
- UI thread: egui repaint loop.
- Worker threads: hardware detection (a few 100 ms), server start/readiness wait, client session
  monitor, benchmark runner. Communication via `std::sync::mpsc` events drained each frame.

## 7. Safety boundaries (non-negotiable)
- No EAC start/bypass; abort when EAC process present.
- No modification of game binaries, DLL injection, or memory patching.
- No connecting the research client to anything but `127.0.0.1`.
- No automatic registry/BIOS/driver/security changes.
- Intel SDE and Rust are not redistributed; the installer only ships FerroBridge itself.
