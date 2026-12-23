# FerroBridge — Known Limitations

Honest register of what FerroBridge (application + research method) cannot do, with the reason and
the current workaround. Updated as findings change.

## Anti-cheat / online play
- **EAC is never started and cannot be used with this method.** An SDE-instrumented client must not
  be used with Easy Anti-Cheat or against EAC-protected servers (ban risk). The app only supports
  offline Research Mode on `127.0.0.1`. For normal online play on x86-64-v3 hardware use the
  regular Steam branch (app 252490); there is no online path on pre-Haswell CPUs.

## CPU / emulation
- **Intel SDE is an external Intel download** — not bundled, not redistributed. The app only detects
  an existing `sde.exe` and explains how to obtain it under Intel's terms.
- **SDE host requirement**: pre-Haswell Intel CPUs with at least AVX1 (Sandy/Ivy Bridge, Xeon E5
  v1/v2) — tested only on Xeon E5-2697 v2. 1st-gen Core i5/i7 (Nehalem/Westmere) lack AVX1, so AVX1
  is emulated too: expected to work but slower and **unverified**. AMD hosts (FX/Ryzen) are
  unverified with SDE. Below x86-64-v2 (Core 2/Pentium) and ARM64 are not supported.
- **Native execution on <v3 CPUs is impossible** without a vendor-provided x86-64-v2 build of the
  client (Facepunch would have to ship one); no binary patching is done or planned.
- **SDE overhead** is real: 21× slower on AVX1 loops, 116× on AVX2 loops; boot to menu takes
  4.5–9 min.

## Client / server behavior observed on the reference machine
- **Boot-time stalling under SDE** (menu-background/video stages can stall 60–100 s) is normal and
  flaky; the app never treats slow boot as a failure (timeouts are generous and configurable).
- **Newer client build (133096, 2026-12-21 22:01 update) booted slower** (531 s to menu vs 339 s on
  build 133092) in our single measurement; per-stage comparison not yet completed.
- **Client exits shortly after start in one relaunch** (68 s, exit code unknown, log stopped after
  the renderer line) — cause not yet determined (possibly closed by the user or launcher cleanup);
  to be investigated. Not reproduced as a crash in the logs.
- **Client/server build mismatch risk**: the local dedicated server is shipped with the same
  RustStaging install, so they normally match. A newer client did connect and load the world on an
  older running server once, but the game rejects mismatched clients on online servers; FerroBridge
  warns on mismatch and recommends restarting the server after a game update.
- **"Missing vendor list" overlay** and **bear deaths at spawn** on the default world are expected
  and harmless in Research Mode (documented in the launcher output).
- **Map transfer uses Facepunch's map cache** (`files.facepunch.com`): even the local offline server
  uploads/downloads the procedural map through the internet. Fully air-gapped operation is
  unverified.
- **In-menu FPS counter** can read 1–2 FPS right after menu load while Medal/other overlays show
  ~100; the in-game counter is authoritative only in-world (after wake-up).
- **Graphics quality vs FPS**: no quality-reducing defaults. In-engine performance knobs
  (shadow caching, culling, indirect instancing) are still being A/B measured; only measured,
  reversible settings are exposed as profiles.

## GPU / hardware
- **Vulkan is mandatory**; software renderers are unsupported. NVIDIA GTX 1080 Ti (driver 581.57,
  Vulkan 1.4.312) is the only tested GPU. Other NVIDIA/AMD/Intel GPUs are `[Expected]`/`[Unverified]`
  per `docs/HARDWARE_SUPPORT.md`.
- **VRAM**: in-world working set measured ~9.7 GB at 2560×1440; 8 GB is the practical floor,
  <8 GB unverified. Low-VRAM systems may need lower resolution/upscaling (quality trade-off, user
  choice only).
- **RAM**: client working set 12–14.6 GB in-world; 32 GB recommended, 16 GB tight.
- **Dual-socket NUMA** effects on FPS are not measured yet; the app exposes topology but does not
  force affinity.

## Measurement
- **PresentMon / WPT / GPUView / Nsight / RenderDoc are not bundled.** v1 monitors the game's own
  overlay + Windows performance counters; external tool integration is optional and user-provided.
- **FPS readings are sampled** (not per-frame) unless a PresentMon-like capture is configured;
  1% lows are only meaningful with that capture.
- Report numbers are machine-specific; the compatibility DB marks untested combinations as
  `Expected/Unverified` rather than claiming support.

## Packaging
- Installer targets Windows 11 x64 (Windows 10 x64 expected but untested).
- Signed binaries/installer: not yet (no code-signing certificate); SmartScreen may warn on
  downloaded files.
- The desktop app requires no Rust toolchain at runtime; the `x86_64-pc-windows-gnu` build is
  self-contained.
