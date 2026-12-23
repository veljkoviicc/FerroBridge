# FerroBridge desktop app (Rust + egui)

Native Windows x64 application (`FerroBridge.exe`), made by Vortex Systems. See
[`docs/DESKTOP_APP.md`](../docs/DESKTOP_APP.md) for the user guide, screenshots and measured results,
[`docs/MASTER_ARCHITECTURE.md`](../docs/MASTER_ARCHITECTURE.md) for the design and
[`docs/MASTER_IMPLEMENTATION_PLAN.md`](../docs/MASTER_IMPLEMENTATION_PLAN.md) for phase status.

## Run

- **Download:** [FerroBridge.exe — release `desktop-v0.1.0`](https://github.com/veljkoviicc/FerroBridge/releases/download/desktop-v0.1.0/FerroBridge.exe)
  (portable, no install; SmartScreen: *More info → Run anyway* if prompted).
- **From a local build:** run `target\release\FerroBridge.exe`.

First run:

1. Make sure **Easy Anti-Cheat is not running** — the app never starts EAC and refuses to launch the
   client if an EAC process is detected.
2. Intel SDE 10.17.0 must be available: put `sde.exe` at `C:\sde\sde.exe` (Intel's official download,
   not bundled) or set **Settings → sde.exe override**.
3. RustStaging (`RustClient.exe` + `server\RustDedicated.exe`) is auto-detected; override the folder in
   **Settings** if needed.
4. Dashboard → **START COMPLETE RESEARCH SESSION** → wait for server `RUNNING` and client `AT MENU`
   (~5 min under SDE) → in game **PLAY → SEARCH → `127.0.0.1:28015` → Enter**.
5. **STOP SESSION** (or close the app) terminates server, SDE and client together (Win32 Job Object).

Runtime data: `%LOCALAPPDATA%\FerroBridge` — `settings.json`, `logs\app-YYYYMMDD.log`, `backups\`,
`server\` (`work`, `userdata`, `server.log`), `reports\`.

## Build

Requirements: Rust stable (tested with 1.100.1, `x86_64-pc-windows-gnu`), plus GNU binutils
`dlltool.exe` and `as.exe` on `PATH` (needed for raw-dylib import libraries on the GNU target;
`rustup component add llvm-tools-preview` provides `llvm-dlltool.exe`, which is not sufficient,
so use a real GNU binutils build such as the MSYS2 `mingw-w64-ucrt-x86_64-binutils` package).

```sh
cargo test
cargo build --release
# -> target/release/FerroBridge.exe
```

Close any running `FerroBridge.exe` before rebuilding (Windows locks the binary).

## Screenshots & video

All 12 pages: [`screenshots/desktop-app/`](../screenshots/desktop-app/) — UI tour:
[`ui-tour.mp4`](../screenshots/desktop-app/ui-tour.mp4).

## Safety boundaries

- Easy Anti-Cheat is never started, modified or bypassed; the launcher refuses to start if an
  EAC process is running.
- Research client only connects to `127.0.0.1`.
- Intel SDE and Rust are never downloaded, bundled or redistributed by this app.
- No game files are patched, no DLL injection; only in-engine cvars in `cfg\client.cfg` with
  timestamped backups.
