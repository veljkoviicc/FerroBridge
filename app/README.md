# FerroBridge desktop app (Rust + egui)

Native Windows x64 application (`FerroBridge.exe`). See `docs/MASTER_ARCHITECTURE.md` for the
design and `docs/MASTER_IMPLEMENTATION_PLAN.md` for phase status.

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

## Runtime data

`%LOCALAPPDATA%\FerroBridge`: `settings.json`, `logs\app-YYYYMMDD.log`, `backups\`,
`server\` (`work`, `userdata`, `server.log`), `reports\`.

## Safety boundaries

- Easy Anti-Cheat is never started, modified or bypassed; the launcher refuses to start if an
  EAC process is running.
- Research client only connects to `127.0.0.1`.
- Intel SDE and Rust are never downloaded, bundled or redistributed by this app.
- No game files are patched, no DLL injection; only in-engine cvars in `cfg\client.cfg` with
  timestamped backups.
