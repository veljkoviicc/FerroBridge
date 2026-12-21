# Phase 3 — follow-up: client stability, per-LP profile, and entering the game via a local offline server

_Date: 2026-12-21 (Phase 3 continuation after an interrupted session)_

Everything in this document is **measured** on the same machine (2× Xeon E5-2697 v2, GTX 1080 Ti, Windows 11, 48 logical processors), except where explicitly marked as an **assumption**. The original Rust and EAC files were not modified; EAC was never started (the EAC service remained `STOPPED`, there is no EAC process); the client was launched directly through Intel SDE 10.17.0 (`-hsw -sync_avx512_state 0 -chip_check_disable 1`), without the Steam launch wrapper.

## 1. Offline client boot: `-hsw` + Medal Vulkan layer disabled

The new ship build arrived at 20:05 (`1.0.0+c0d0cc729`, Rust `133092-6812d5`, Engine `16547-c0d0cc729`). Two new runs:

| Run | Total to menu | Bootstrap (Startup→Done) | `completed in` | Peak WS | Theme at menu | Average system CPU % |
|---|---:|---:|---:|---:|---:|---:|
| `hsw_opt_nomedal_full` (21:03:25 start) | 271.3 s | 157.14 s | 158.95 s | 6373.9 MB | 150 | 13.15 % |
| `hsw_opt_nomedal_perlp` (21:08:23.748 start) | 311.1 s | 203.32 s | 203.32 s | 5884.3 MB | 143 | 11.95 % |
| `hsw_opt_nomedal_partial` (19:03:47 start, interrupted on timeout) | did not reach | — | — | 5725.0 MB | 130 | 8.90 % |
| Phase 2 baseline `-future` + Medal layer (17:40, build 133090) | 273.6 s | 157.74 s | 159 s | 7192 MB | 159 | — |

Phases of the successful `full` run (log `client-2026-12-21_21-03-50.log`):

| Phase | Duration |
|---|---:|
| Launch → `Bootstrap Startup` | 114.2 s |
| Initializing Steam | 8.59 s |
| Loading Game Manifest | 9.12 s |
| Bootstrap Tier0 | 65.13 s |
| Bootstrap Config | ~6.3 s |
| Loading Items | ~6.7 s |
| Loading Menu UI | 2.53 s |
| Loading Menu Background | 4.59 s |
| Waiting For Background Video | 4.93 s |

**Conclusion (measured):** disabling `VK_LAYER_MEDAL_CAPTURE_V2` and switching from `-future` to `-hsw` **did not yield a measurable boot speedup** (271.3 s vs 273.6 s; bootstrap 157.14 s vs 157.74 s — within noise). The phases are the same within variation (Tier0 65.13 s vs 65.81 s; Menu Background 4.59 s vs 5.52 s). Note: the Phase 2 baseline is from build 133090 and the new runs are from 133092, so the comparison is not clean (the build difference is real, but was not measured separately). The expected gain from turning off the Medal layer lies in **in-game Vulkan dispatch** (where every call is intercepted under SDE/Pin), not in the loading phases — that still has to be measured (§5).

## 2. Per-logical-processor profile during boot

`hsw_opt_nomedal_perlp` sampled `\Processor(*)\% Processor Time` for all 48 LPs every ~5 s (44 samples × 48 = 2112 rows; `PHASE3_CLIENT_PERLP_CPU_hsw_opt_nomedal_perlp.csv`).

- This run was an **outlier**: `Loading Menu Background` 97.23 s (instead of 4.59 s), `Bootstrap Tier0` 30.71 s.
- During the stall (212–311 s): the per-LP sum averaged **567.1 %** (≈ 5.7 busy logical processors), maximum 717.2 %; the most loaded were LP37 (average 87 %), LP26 35 %, LP2 33 %.
- Before the stall (0–200 s): the per-LP sum averaged ~514 %, with a peak of 827.8 % at 156.1 s (Tier0 phase).
- The process was CPU-busy the whole time (WS stable at ~5.8 GB), so **the stall is neither a deadlock nor swap** — it is a slow path through SDE emulation (most likely AVX2/FMA emulation on a single dependency chain).

**Conclusion:** the "hang" at the menu is a **flaky slow path**, not a dead end; among the more recent launches, 2 had a pronounced stall (19:03 `Loading Menu UI` >52 s; 21:08 `Loading Menu Background` 97 s); 21:08 still reached the menu, while 19:03 was cut off by the script timeout before it got there. One older run (19:12, build 133090) lost its process during `Loading Game Manifest` — that remains unexplained (there is no crash dump in the sample).

Charts: `PHASE3_CHARTS/client_full_boot_timeline.svg`, `client_perlp_boot_heatmap.svg`, `client_perlp_boot_profile.svg`; CSVs: `PHASE3_FOLLOWUP_CLIENT_RESULTS.csv`, `PHASE3_CLIENT_PERLP_SUMMARY.csv`.

## 3. Local offline Ferrite dedicated server

The client installation (`I:\SteamLibrary\steamapps\common\RustStaging\server\`) also ships a **Ferrite dedicated server** (`RustDedicated.exe`, .NET 11 CoreCLR, same build/changeset as the client, runs natively on Ivy Bridge — without SDE).

- First attempt with `--no-online-backends`: the world was generated (seed 12345, size 1000, 399 entities), but it crashed in `ServerMgr.StartSteamServer()` → `SteamPlatform.Initialize` → `SteamInventory.GetDefinitions()` NRE, because `steam_api64` is not permitted.
- From the server's own message we found the correct way: **`-nosteam -insecure`** ("A server without them runs with -nosteam for Steam and -insecure for EAC").
- With `--no-online-backends -batchmode -nosteam -insecure`: the server runs **fully offline** (it does not load the Steam/Epic/EAC libraries), the world is generated and saved, **UDP port 28015 is listening**, the log records `Server startup complete` (21:19:45). All runtime files are in `phase4-local-server/` (`userdata/`, `work/server/compat_local/`, `server-local.log`); nothing was written into the game installation.

Script: `phase4-local-server/start-server.ps1` (as of Phase 4 it also sets `FERRITE_RUSTBOOT_OFFLINE=1`, without which the client cannot get through auth — see §4.3).

## 4. Client at the menu, connecting, and entering the game

### 4.1 Client at the menu (Phase 4 run)

- Launch: `run-phase4-client-stay.ps1` (SDE 10.17.0, `-hsw -sync_avx512_state 0 -chip_check_disable 1`, `VK_LOADER_LAYERS_DISABLE=VK_LAYER_MEDAL_CAPTURE_V2`), `RustClient.exe` pid 19652, start 21:22:34.078, log `client-2026-12-21_21-22-59.log` (build 133092).
- Loaded Vulkan implicit layers (21:23:43.523): `VK_LAYER_NV_optimus, VK_LAYER_NV_present` — the Medal capture layer is disabled.
- Menu reached at 21:28:12.215 (`[Bootstrap] Done`, `MENU_REACHED elapsed=339.4s`; `completed in 222.58s`). The client stayed at the menu without a crash for more than 12 minutes (until the first connection attempt at 21:38).
- The server browser in the menu works while the client is running: Favourites 4, Friends 1, History 35, Internet 141 servers (21:28:17–22), Community 90. EAC was not started, and the browser shows only servers without EAC ("Easy Anti-Cheat isn't running, so only servers without it are listed").
- Menu FPS (Medal desktop OSD, 2560×1440): focused 97–155 (readings: 121, 124, 143, 151, 134, 155, 145, 104, 101, 97); in the background 23 and 64–69.

### 4.2 Accidental connection attempts to public (unprotected) servers

Because of the SDL fullscreen cursor under SDE and concurrent work on the computer, several clicks missed the UI and started connecting to servers from the list (all without EAC; no protected server was touched, EAC was never started). Outcome, from the client log:

| Time | Address | Outcome |
|---|---|---|
| 21:32:10.495 | 46.174.49.142:28015 | rejected: `Disconnect Reason: Wrong Client Branch: Staging clients can't join release servers!` |
| 21:32:19.629 | 217.60.245.134:28025 (favourite `builds.medio.cloud`) | rejected: same (`Wrong Client Branch`) |
| 21:33:36.773 | 157.85.86.199:20565 ("A Shockbyte Rust Server", 1/30) | entered LOADING (map URL downloaded), 21:33:57.052 `ferrite-client: the render thread is stuck … 10.4 s`, CANCEL clicked, 21:34:09.269 `Disconnected (disconnect) - returning to main menu`; the process survived |

After that the clicking on server rows stopped; the connection was made only to 127.0.0.1:28015.

### 4.3 Connecting to the local offline server

The server is the native `RustDedicated.exe` (PID 9284 in the first attempt), `--no-online-backends --user-data … --content-folder … --log … -batchmode -nosteam -insecure +server.port 28015 +server.identity compat_local +server.hostname CompatLocal +server.seed 12345 +server.worldsize 1000 +server.maxplayers 8 +server.saveinterval 120 +server.level "Procedural Map"`. In the server log, `-nosteam`/`-insecure`/`-batchmode` also appear as `Command '…' not found` (the Unity console does not recognise them; harmless). `-nosteam -insecure` are necessary: without them the earlier attempt (missing `-nosteam`) crashed in `ServerMgr.StartSteamServer → SteamPlatform.Initialize → SteamInventory.GetDefinitions` NRE. The server reached "Server startup complete" at 21:19:45 (18.66 s bootstrap), listens on UDP 0.0.0.0:28015, autosave every 120 s ("Saved 1,007 ents … Saving complete").

**Entering the local server from the UI:** in PLAY → server browser, click the SEARCH field, type `127.0.0.1:28015` and press Enter to start a direct connection (`Connecting: 127.0.0.1:28015 (Raknet)`). (Searching by name does not find the local server because it does not advertise.)

**First attempt (21:38:02.874) — unsuccessful:** the client connected, the server sent the map (`Loading custom map from https://files.facepunch.com/rust/maps/…/proceduralmap.1000…map`), the client entered `Downloading World`, but the server threw at 21:38:03.002:

```
System.NullReferenceException
   at Steamworks.SteamServer.BeginAuthSession(Byte[] data, SteamId steamid)
   at Rust.Platform.Steam.SteamPlatform.BeginPlayerSession(UInt64 userId, Byte[] authToken) …SteamPlatform.Server.cs:line 94
   at Auth_Steam.Run(Connection connection)+MoveNext() …Auth_Steam.cs:line 48
```

The client waited 60 s, then at 21:39:03.264 `Disconnect Reason: Authentication Timed Out` → menu (DISCONNECTED toast, REJOIN).

**Cause (decompiled `server/bin/Rust.ServerHost.dll`, ilspycmd):** `RustServerHost.DevelopmentBypass.Install()` installs the Harmony prefix `OfflineSteamAuth` on `Auth_Steam.Run` **only if `FERRITE_RUSTBOOT_OFFLINE=1`**; in that case `Auth_Steam` lets every connection through (`connection.authStatusSteam = "ok"`, "Auth_Steam passes every connection: Steam is off on an offline boot…"). Without that variable the patch is not installed and offline Steam auth crashes.

**Fix and second attempt:** `$env:FERRITE_RUSTBOOT_OFFLINE = '1'` added to `phase4-local-server/start-server.ps1`; the server was restarted (PID 29356, `Server startup complete` 21:41:48.224). Click REJOIN (or again `127.0.0.1:28015` in SEARCH):

| Time | Event |
|---|---|
| 21:42:11.917 | `Connecting: 127.0.0.1:28015 (Raknet)` |
| 21:42:13.350 | `Loading custom map from https://files.facepunch.com/rust/maps/64b399…/proceduralmap.1000.…map` |
| 21:42:16.497 | `[3.0s] Loading World` |
| 21:42:21.318 | `[4.8s] Spawning World` |
| 21:42:23.042 | `[1.7s] Processing World` |
| 21:42:24.239 | `[1.2s] Finalizing World` |
| 21:42:24.947 | `[0.7s] Cleaning Up` |
| 21:42:25.119 | `Destroyed 4 map networkables` |
| 21:43:26.976 | `[61.8s] prefab_warmup` |
| 21:43:48.310 | `You died: killed by Bear` (the character died right after spawn; Bears on the beach) |
| 21:44:01.006 | `Missing vendor list` (client ERRORS overlay; the game continues) |

Screens: "CompatLocal — LOADING (WORLD / OPENING SCENE / WARMING PREFABS 1615/5241)" at 21:42:14–21:42:46, "YOU'RE SLEEPING (press any key to wake up)" at 21:44:09, and after pressing space (21:44:32) the character is in the world on the beach (HUD, hotbar, WET 26 %, TOO COLD −4 °C). Further deaths by bears: 21:46:32 and 21:49:49.

**Notes on "offline":** the Steam/Epic/EAC libraries are not loaded in the server (`--no-online-backends`), but during map generation the server uploaded the map and an image to the Facepunch map cache (`files.facepunch.com/rust/maps/64b399…`) and the client downloaded them from that address — so the internet was used to transfer the map. Whether the connection would succeed without the internet (directly through the server) was not measured.

## 5. In-game performance

**Method:** Medal desktop overlay in the screenshot (FPS, GPU %, CPU %, LAT) + watchdog samples (5 s) + `ferrite-client:` records in the client log. The samples are individual readings roughly ~20 s apart (not a frame-time benchmark). Raw samples: `phase4-local-server/PHASE4_INGAME_OSD_SAMPLES.csv`, screenshots in `phase4-local-server/shots/`. All measurements are at 2560×1440 fullscreen, VSYNC OFF, MAX FRAMERATE 240, DYNAMIC UPSCALING OFF, UPSCALING OFF (settings screen, `shot-214541.png`), client under SDE 10.17.0, 1 player on the local server (seed 12345, world 1000).

| State | FPS (Medal OSD) | GPU % | CPU % (OSD) | LAT |
|---|---:|---:|---:|---:|
| In the world, game focused (running, beach, outpost, sky) | 27–41 (28, 41, 27, 34, 35, 30, 40, 40, 39, 40, 40, 41, 32, 35) | 78–100 | 7–24 | 0 ms |
| Death / dark screen (after death by bear) | 39–82 (48, 79, 76, 82) | 20–65 | 11–15 | 0 ms |
| Playing in the background (Discord focused) | 85–87 | 25–30 | 13–14 | 0 ms |
| Sleeping screen (character asleep after death) | 28 | 100 | 24 | 0 ms |

- When the game is focused, the GPU is typically at 100 % (78–100) while OSD CPU is 7–24 % — according to the OSD, in the world it is a **GPU limit**, not CPU. (Assumption, not verified: GTX 1080 Ti at 1440p without upscaling + the new engine's renderer; the SDE load is on the CPU side and is not the bottleneck there.)
- Client `ferrite-client:` records on GPU frames: `21:46:36.181 device frame 92074's GPU work took 187.6 ms` and `21:49:53.508 device frame 102658's GPU work took 159.1 ms` — both ~3.5 s after death (transition to the death/respawn screen), single hitches, with no interruption of operation.
- In-game resources: client WS 12.0–13.2 GB, 137–218 threads, CPU (watchdog) 4–29 %; server ~1.2 GB WS, 90–107 threads, CPU 0.1–1.4 %; system CPU 9–34 %; free RAM ~154–155 GB.
- **There were no crashes:** `system-monitor.log` (samples every 5 s) from the start of Phase 4 until 21:52 contains no Application-log Error/Warning event; `p4-client-console.txt` has no `PROCESS_EXITED`; the client survived the character's deaths, the "Missing vendor list" error, and focus changes.
- Open/next (not done): whether a lower resolution or enabled upscaling / lower graphics presets raise in-world FPS (possible from in-game Settings, without modifying game files); measuring the frame-time distribution; a test without the internet for the map.
