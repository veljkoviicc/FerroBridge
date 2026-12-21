# Hardware support — CPUs and GPUs

This page expands the hardware coverage of FerroBridge beyond the machine that was actually tested
(2× Xeon E5-2697 v2 + GTX 1080 Ti). It separates three evidence levels:

- **[Tested]** — measured on the reference machine described in the [README](../README.md#tested-specifications).
- **[Expected]** — follows from the documented architecture/requirements, but has **not** been run on that hardware.
- **[Unverified]** — plausible, but no evidence; treat as a guess and report back if you try it.
- **[Not supported]** — documented or architectural blocker.

Nothing in FerroBridge patches the client or the OS; the only compatibility layer is Intel SDE for CPUs that
lack the x86-64-v3 instruction set.

---

## 1. What the software actually requires

### Client (`RustClient.exe`) — the hard constraint is the CPU ISA

| Component | Requirement | Evidence |
|---|---|---|
| OS | Windows x64. Tested on Windows 11 25H2 (build 26200) | [Tested] |
| CPU (native) | **x86-64-v3**: AVX2, FMA3, BMI1, BMI2, F16C (+ AVX1, SSE4.2, POPCNT, LZCNT, MOVBE) | [Documented] binary is `.NET 11` NativeAOT compiled for x86-64-v3 |
| CPU (older) | Any Intel 64 CPU where **Intel SDE 10.17.0** can run, with `-hsw -sync_avx512_state 0 -chip_check_disable 1` | [Tested] Ivy Bridge-EP (x86-64-v2 + AVX1) |
| Instruction profile | Only **0.13 %** of static instructions (41,782 / 31,327,752) are Ivy-invalid: AVX2 33,505; BMI2 3,514; BMI1 2,955; FMA 1,726; F16C 82 | [Tested] XED static sweep, `data/rustclient-isas*.csv` |
| GPU API | **Vulkan**. Tested with NVIDIA 581.57 / Vulkan 1.4.312. Client sync logs use Vulkan timeline semaphores (Vulkan 1.2 core); `VK_EXT_device_fault` is enabled when the driver offers it | [Tested] / [Documented] |
| GPU memory | ~9.7 GB VRAM used in-world at 2560×1440 on an 11 GB card; 8 GB is the practical floor, 6 GB is untested | [Tested] (11 GB) / [Unverified] (<8 GB) |
| System RAM | Client working set grows to 12–14.6 GB in-world; local server ~1.2 GB; 32 GB recommended (16 GB tight) | [Tested] working set; recommendation is an inference |

The **dedicated server** (`server\RustDedicated.exe`) is `.NET 11` CoreCLR (JIT), not NativeAOT x86-64-v3, so it
runs natively on every x86-64-v2 CPU (SSE4.2 + POPCNT, i.e. Nehalem/Westmere 2008 and newer) — it ran natively on
Ivy Bridge without SDE. It is the client, not the server, that forces emulation on pre-Haswell systems.

### What Intel SDE can and cannot bridge

- SDE emulates the missing x86-64-v3 instructions (AVX2/FMA3/BMI1/BMI2/F16C) on a host that has at least AVX1 —
  it does **not** make a CPU below x86-64-v2 viable, and it does not help on non-x86 architectures.
- The launcher always passes `-chip_check_disable 1`, which disables SDE's CPUID chip check. That is what lets SDE
  10.17.0 run on Ivy Bridge (and is the flag that would matter on non-Intel hosts), but SDE is an Intel tool and
  **AMD hosts are unverified**.
- SDE is a pure DBT/JIT (Pin) layer: it works on unmodified `RustClient.exe`. It is also **not compatible with
  Easy Anti-Cheat** on any hardware — offline use only, as stated in the README.

---

## 2. CPU support matrix

x86-64 microarchitecture levels: **v1** = baseline x86-64; **v2** = SSE4.2, POPCNT, SSSE3, SSE4.1, CMPXCHG16B;
**v3** = v2 + AVX, AVX2, FMA3, BMI1, BMI2, F16C, LZCNT, MOVBE. The Ferrite client is a v3 binary.

| CPU family (examples) | Level | How the client runs | Status |
|---|---|---|---|
| Intel Core i5 / i7 4th gen and newer — Haswell (i5-4xxx, i7-4xxx, 2013)+: Broadwell, Skylake, Kaby/Coffee/Comet Lake, Alder/Raptor Lake, Core Ultra; Xeon E5 v3/v4, Scalable | v3 | **Native**, no SDE needed | [Expected] — not tested here (no such CPU present) |
| Intel Core i5 / i7 2nd–3rd gen — Sandy Bridge (i5-2xxx, i7-2xxx, 2011) and Ivy Bridge (i5-3xxx, i7-3xxx, 2012); Xeon E5 v1/v2 | v2 + AVX1 | **Intel SDE** (`FerroBridge.cmd` handles it) | [Tested] on 2× Xeon E5-2697 v2 (Ivy Bridge-EP, same ISA); desktop i5/i7 [Expected] — same path |
| Intel Core i7 / i5 1st gen — Nehalem / Westmere: i7-9xx (Bloomfield), i7-8xx / i5-7xx (Lynnfield), i7-7xx/6xx/5xx (Clarksfield/Arrandale), i5-6xx (Clarkdale), 2008–2010; Xeon 3400/5500/5600 | v2, **no AVX1** | Intel SDE — AVX1 is then also emulated (slower still) | [Expected] / [Unverified] — never run on 1st-gen i5/i7 |
| Intel Core 2 / Pentium / Celeron (pre-Nehalem) | v1 (no SSE4.2/POPCNT) | — | [Not supported] — below the `.NET 11` x86-64-v2 baseline |
| AMD FX Bulldozer / Piledriver (FX-4xxx/6xxx/8xxx, 2011–2014) | v2 + AVX1, no AVX2 | Intel SDE required; AMD host is not a supported SDE target | [Unverified] — try at your own risk |
| AMD Steamroller / Excavator APUs (2014–2015) | mix of v2/v3 features | Likely native if the core exposes full v3 | [Unverified] |
| AMD Ryzen (Zen 1, 2017+) and EPYC | v3 | **Native**, no SDE needed | [Expected] |
| Intel/AMD x86-64 server/workstation CPUs with v3 | v3 | **Native** | [Expected] |
| ARM64 (Snapdragon X, Apple Silicon VMs, etc.) | n/a | — | [Not supported] — Windows x64 binary only |

Practical rule: **if the CPU has AVX2 + FMA3 + BMI1 + BMI2 + F16C, run `RustClient.exe` directly without SDE**
(and without EAC, offline). If it has AVX1 but not AVX2, use FerroBridge (SDE). If it lacks SSE4.2/POPCNT, it is out.

### Older Intel Core i5 / i7 — which path for which part

The generation is all that matters (it decides the ISA level). Common desktop parts:

| Part (examples) | Generation | Level | Client path | Status |
|---|---|---|---|---|
| Core i7-920, 930, 940, 950, 960, 965, 975, 980, 980X, 990X (Bloomfield, 2008–2010) | 1st | v2, no AVX1 | Intel SDE (AVX1 also emulated) | [Unverified] |
| Core i7-860, 870, 875K, 880; Core i5-750, 760 (Lynnfield, 2009); Core i5-650, 655K, 660, 661, 670, 680 (Clarkdale, 2010) | 1st | v2, no AVX1 | Intel SDE (AVX1 also emulated) | [Unverified] |
| Core i7-2600, 2600K, 2700K, 2650, 2700, 3820, 3930K, 3960X, 3970X; Core i5-2300, 2320, 2400, 2500, 2500K, 2550K (Sandy Bridge, 2011) | 2nd | v2 + AVX1 | Intel SDE | [Expected] |
| Core i7-3770, 3770K, 3770T, 4820K, 4930K, 4960X; Core i5-3330, 3350P, 3450, 3470, 3550, 3570, 3570K (Ivy Bridge, 2012) | 3rd | v2 + AVX1 | Intel SDE | [Expected] — same ISA path as the tested Xeon E5-2697 v2 |
| Core i7-4770, 4770K, 4790, 4790K, 5820K, 5930K, 5960X; Core i5-4430, 4440, 4460, 4570, 4590, 4670, 4670K, 4690, 4690K (Haswell, 2013) | 4th | v3 | **Native** — run `RustClient.exe` without SDE | [Expected] |
| Core i7-6700K, 6700, 7700K, 8700K, 9700K, 10700K, 12700K, 13700K, 14700K; Core i5-6600K, 6500, 7600K, 8400, 9400F, 10400F, 12400F, 13400F, 14600K (Skylake → Raptor Lake, 2015–2023) | 6th–14th | v3 | **Native** — run `RustClient.exe` without SDE | [Expected] |

Notes for older i5/i7 systems:

- SDE is passed `-chip_check_disable 1` by the launcher, so it does not refuse to run on a non-Haswell (or non-Intel) CPU.
  The 1st-gen parts lack AVX1 as well, so SDE must emulate everything the client's v3 code does — expect it to be
  **slower than the Ivy Bridge measurement**, especially during boot. Not verified.
- The GPU rule is unchanged (see §3): these systems need a **Vulkan-capable discrete GPU with ~8 GB VRAM or more**
  (the 1st–3rd gen Intel integrated graphics do not meet this). The CPU only decides native vs SDE.

---

## 3. GPU support matrix

The GPU side is **not emulated** — SDE only translates the CPU instructions that build and submit Vulkan command
buffers. Rendering runs natively on the GPU, which is why the in-world frame rate on the test machine is GPU-bound
(GPU 78–100 % in-world, 27–41 FPS at 2560×1440). What matters is: a working Vulkan driver, enough VRAM, and enough
raw GPU power.

| GPU | Vulkan | Status / notes |
|---|---|---|
| NVIDIA GeForce GTX 1080 Ti (Pascal, 11 GB), driver 581.57, Vulkan 1.4.312 | 1.4 | **[Tested]** — the reference GPU. In-world 27–41 FPS at 2560×1440, max-ish settings; ~9.7 GB VRAM used |
| Other NVIDIA Pascal (GTX 1050–1080, TITAN X/Xp), 4–11 GB | 1.2–1.4 | [Expected] — same architecture and driver family. 4–6 GB cards [Unverified] on VRAM |
| NVIDIA Maxwell (GTX 750/9xx) / Kepler (GTX 6xx/7xx) | older Vulkan 1.x | [Unverified] — check your driver still ships Vulkan and VRAM use fits |
| NVIDIA Volta / Turing / Ampere / Ada / Blackwell (RTX 20/30/40/50, TITAN V) | 1.3–1.4 | [Expected] — RTX cards also support DLSS (the client has DLSS settings; not needed) |
| AMD Radeon GCN (R9/RX 4xx/5xx/Vega) and RDNA 1/2/3/4 (RX 5xxx/6xxx/7xxx/9xxx) | 1.2–1.4 | [Unverified] — standard Vulkan driver should work; the client ships its own FSR library (`bin\win-x64\ferrite_fsr.dll`) which may help lower-end AMD cards |
| Intel Arc (Alchemist/Battlemage), Iris Xe / UHD integrated (Vulkan 1.3) | 1.3 | [Unverified] — Arc is a full discrete GPU and should behave like AMD/NVIDIA; integrated GPUs share system RAM and will be very slow |
| Software renderers / "Microsoft Basic Render Driver" / no Vulkan | — | [Not supported] — the client refuses to initialize without a Vulkan device |

Driver notes:

- Updating to a current Vulkan-capable GPU driver is the only GPU-side requirement. On the test machine NVIDIA
  driver 581.57 reported Vulkan 1.4.312 and the client log shows:
  `NVIDIA GeForce GTX 1080 Ti (discrete, NVIDIA 581.57, Vulkan 1.4.312), the device made on the render thread, VK_EXT_device_fault on`.
- `VK_EXT_device_fault` is optional (it is only used to report GPU faults in logs).
- There is no GPU whitelist in FerroBridge — nothing reads the GPU model. The launcher only prints what Windows
  reports so users can include it in bug reports.

---

## 4. Tested reference configuration (for comparison)

| Component | Reference machine |
|---|---|
| Machine | HP ProLiant ML350p Gen8, 192 GB DDR3 ECC |
| CPU | 2× Intel Xeon E5-2697 v2 (Ivy Bridge-EP, 24C/48T) |
| GPU | NVIDIA GeForce GTX 1080 Ti 11 GB, driver 581.57, Vulkan 1.4.312 |
| OS | Windows 11 25H2 build 26200, x64 |
| Client | `RustClient.exe` build `1.0.0+c0d0cc729` (Rust 133092, Engine 16547) — earlier phases 27574074; 2026-12-21 update is `1.0.0+ceb9a187` (Rust 133096) |
| Result | Menu in ~4.5–6 min under SDE; in-world 27–41 FPS at 2560×1440 |

---

## 5. Help extend this list

If you run FerroBridge on hardware that is not marked **[Tested]**, please open an issue on
[GitHub](https://github.com/veljkoviicc/FerroBridge/issues) with:

1. The `System / CPU / GPU` block that the client prints into `local\logs\client-*.log` on every boot, e.g.:

   ```
   CPU
       Model:  Intel(R) Xeon(R) CPU E5-2697 v2 @ 2.70GHz
       Cores:  48
       Memory: 196573 MB
   GPU
       Model:  NVIDIA GeForce GTX 1080 Ti
       API:    Vulkan 1.4.312 [NVIDIA 581.57]
       Memory: 11106 MB
       SM:     30
   ```

2. The output of `FerroBridge.cmd` (it prints the detected CPU/GPU and the `[Bootstrap]` stages).
3. Whether you ran **native** (no SDE) or through **SDE**, and what worked: menu only, or menu → local server → in-world.

Results from other CPUs (Sandy Bridge, Nehalem, AMD FX) and other GPUs (AMD RDNA, Intel Arc, NVIDIA RTX) are
especially welcome — they are exactly the rows currently marked [Expected]/[Unverified].

---

## 6. Safety (unchanged)

- Offline only. **Easy Anti-Cheat is never started** by FerroBridge, and an SDE-instrumented or otherwise modified
  client must never be used with EAC or on EAC-protected servers (ban risk).
- No original Rust or EAC file is modified.
- For normal online play on any CPU that does not need SDE, use the regular Unity branch (Steam app 252490).
