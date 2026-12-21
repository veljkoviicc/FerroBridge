# PHASE 3 — Next Steps & Practical Recommendations

> **Safety reminder:** Never start the client with Easy Anti-Cheat (EAC) when testing SDE or any compatibility tool, never modify/patch original Rust or EAC files, and never attempt to join EAC-protected servers. If launching Ferrite offline for diagnostics, run `RustClient.exe` directly without EAC.

## 1. Practical Recommendations (Ordered by Real-World Value)

1. **For actual gameplay right now:** Stay on the **Unity public branch (App 252490)**, which runs natively on Ivy Bridge-EP + GTX 1080 Ti with full EAC/online support and zero emulation penalty.
2. **Low-effort cleanup before any future offline Ferrite SDE test:**
   - **Disable Medal's capture/overlay hook** so `VK_LAYER_MEDAL_CAPTURE_V2` stops wrapping every Vulkan API call inside Pin/SDE (confirmed present in both preserved logs). Zero game-file edits required.
   - **Use `-hsw -sync_avx512_state 0 -chip_check_disable 1`** with **unrestricted all-48-LP affinity** (best measured SDE config in both Phase 2 and Phase 3).
   - **Do NOT pass `-concurrent_callbacks 1`** (measured −44% regression at 48 threads) and **do NOT pass `-fma_style sloppy`** (rejected with exit 255).
3. **Request an official `x86-64-v2` NativeAOT build from Facepunch:**
   - `.NET 11` officially keeps **`x86-64-v2`** as the NativeAOT baseline floor (Ivy Bridge supports `x86-64-v2`). Publishing an optional `x86-64-v2` build target (`<IlcInstructionSet>x86-64-v2</IlcInstructionSet>`) is the **only software path** that would deliver near-native, EAC-compatible Ferrite execution on Ivy Bridge-EP.
4. **Long-term hardware upgrade:**
   - Move to an **`x86-64-v3`** platform (Haswell/Broadwell Xeon v3/v4 or modern consumer CPU + compatible motherboard; note HP ProLiant ML350p Gen8 LGA2011 does **not** accept v3/v4 CPUs). Note that NVIDIA driver **581.57** also marks the Pascal GTX 1080 Ti as legacy (security-only updates).

## 2. Optional Follow-Up Experiments (Offline, No EAC, No File Edits)

1. **Full offline `RustClient.exe` run with `-hsw -sync_avx512_state 0 -chip_check_disable 1` AND Medal capture disabled** (direct `RustClient.exe`, **no EAC**, no server join): measure whether removing `VK_LAYER_MEDAL_CAPTURE_V2` + switching `-future` → `-hsw` reduces the 116 s pre-Bootstrap / 157.74 s Bootstrap time and the 65.81 s `Bootstrap Tier0` stage.
2. **Per-logical CPU sampling of the real client boot** (1 s `Get-Counter` over full 5-minute boot) to confirm whether real-client boot is dominated by 1–3 serial threads during `Bootstrap Tier0` (65.81 s) as suggested by the 4.9% aggregate average.
3. **Dynamic `sde -mix` region profile** of an isolated synthetic workload or a short startup-only offline `RustClient.exe` window (using `-skip`/`-length` or `-early_out`) to measure real Ferrite dynamic `AVX2/FMA/BMI1/BMI2/F16C` frequency vs the 0.13% static count (warning: `-mix` adds extra overhead and creates large output files).
4. **Offline scene frame-time measurement** only if an official local offline benchmark mode can be entered without modifying files or contacting servers, instrumented externally (e.g., PresentMon/ETW) — never claim FPS without direct measurement.
5. **Memory-growth time series** during `Bootstrap Tier0` to separate Pin code-cache expansion vs Ferrite/asset allocations (note 192 GB RAM is not a bottleneck).

## 3. What NOT to Pursue

- **Do NOT chase further SDE micro-flags** (`-sync_avx512_state`, `-chip_check_disable`, `-fma_style`, `-concurrent_callbacks`, socket pinning) expecting playable speed: the entire valid knob spread is ~1–4% while Pin/AVX2 overhead is 5×–116×.
- **Do NOT use QEMU TCG, Bochs, DynamoRIO `drcpusim`, Dr.avx, AVXEmu, or ARM translators** for Windows 11 Ferrite on Ivy Bridge — verified incompatible.
- **Do NOT patch `RustClient.exe`, inject `avx2_fix.dll`, or launch SDE alongside EAC** — violates integrity rules and risks an EAC ban.

## 4. Open Limitations

- No gameplay frame time or FPS was measured (main menu only).
- `sde -mix` was measured on `avx2mix.exe`, **not** on `RustClient.exe`, so Ferrite's exact dynamic invalid-ISA percentage remains unverified.
- `RustStaging` `client-2026-12-21_17-40-30.log` showed a transient non-fatal `CChromaEditorLibrary64` error, `RenderPipelineGlobalSettings` warning, and `graphicsShaderLevel 30/35` warning; none were modified or suppressed.
