# VIctibard: VIctory on a Radeon RX 7800 XT with 32 GB of RAM

A fork of [trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA),
itself a fork of [Marvisak/VIctory](https://github.com/Marvisak/VIctory): a
compatibility layer that runs Grand Theft Auto VI (Xbox Series X|S build)
natively on Windows, from files the user supplies. The title's x86-64 code runs
unchanged; the layer supplies the Xbox platform under it (GDK runtime,
Direct3D 12.X on host Direct3D 12, console shaders recompiled to DXIL).

**This repository contains no game files, code, keys or assets, and links to
none.** You need your own dump of the title. It is not affiliated with or
endorsed by Rockstar Games, Take-Two or Microsoft.

## What this fork is for

One question: **how far does the furthest public tree get on a mid-range AMD
machine**, with a 16 GB card and 32 GB of RAM, where the trees it is built on
are developed on 24 GB cards, 64 GB of RAM, or GeForce cards with DLSS?

So this is the NVIDIA port, run on a Radeon. There is no DLSS here: the title
upscales with its own FidelityFX upscaler on the Series S profile, and the
only frame generation open to the card is AMD FSR 3 (not measured yet, and
not used in any figure below).

Everything is measured on one machine and one save:

| | |
|---|---|
| GPU | AMD Radeon RX 7800 XT, 16 GB |
| CPU | AMD Ryzen 7 7800X3D |
| RAM | 32 GB |
| System | Windows 11 |

## Where it stands (2026-11-29)

**`main` is the state that played best on this machine so far**: the base as
of the evening of 2026-11-28, AMD's FSR upscaler in the title's own's place
(base PR #1236), idle textures let go by the card's rule (base PR #2022),
and the settings of `scripts\play-radeon.ps1`. One session of about 11
minutes in the open world on it, Series S, 720 to 1080 by FSR 4.1.2
(before the two settings of the evening, see below):

| | |
|---|---|
| Frame rate in the world | median 19.1 fps; 12.6 to 29.7 fps between the 10th and 90th percentile of 129 five-second reports |
| Card memory | 11.1 to 11.4 GB of a 13.3 GB budget from world entry to the end; "no room" for new textures at 14 looks |
| Picture | textures much sharper than with the title's upscaler; interiors lit and dust in the air no longer blinding (light estimate at 1, air's cap at 1) |

Two settings added to `scripts\play-radeon.ps1` on the evening of 2026-11-29,
each measured from one save:

- `VICTORY_HOST_TEXTURE_SWEEP=0`: the rule that lets idle texture copies go
  after one second while the PC's memory is tight is off. With it a frame of
  about 200 ms came in 40 to 54 of every 58 seconds on the ground; without
  it in 0 to 2 (base issue #3512; base PR #3681 is the fix in progress).
- `VICTORY_RAYMISS_KEEP=1` with the FSR upscaler: reflections in mirrors,
  windows and bottles are right again (they were untextured in every run
  with the upscaler before), at the cost of slight grain on faces and eyes.
  Base PR #2764 fixes this without the grain; it is not in `main` yet.

With both, 25 minutes in the city: median 27 fps, 18 to
39 fps between the 10th and 90th percentile of 1,500 one-second reports, a
frame over 150 ms in 1.7 % of those seconds.

**Known faults on `main`:**

- **The card's device hung once (0x887A0006)** 23 minutes into a session with
  the texture queue's line raised to 92 %, at a car crash, the card at 12.2 GB
  of 13.3 GB. Not seen at 85 %, the setting here.
- **Groups of foliage flicker in about three launches of four.** It is
  decided at launch: the same save flickers in one launch and not in the
  next. Six unattended launches each way on 2026-11-29: four flickered
  without ray tracing, six with it.
- **Faces lose eyes or show grey patches** once the card has no room for new
  textures; rarer since the card stays under its budget.
- **Ray tracing (`VICTORY_BVH_BUILDER=1`) works and lights rooms properly,
  at 14 to 18 fps** in the world with stalls of minutes at 1 to 4 fps. Off.
- Before these changes, sessions over about 45 minutes ended with white
  (untextured) surroundings after a drive and then the card's device lost at
  16.9 GB in use. Not yet repeated at that length on `main`.

Other branches: `try/nvidia` is `main` without the upscaler and without
PR #2022; `try/next` is the base's main of 2026-11-29 (1,280 more commits)
merged, which had reflections right and textures after a drive but a lower
frame rate (median 13.8 fps in one short session) and does not compile with
the `diagnostics` feature (errors in the base's `copystat.rs` and `host.rs`).

The figures below are from 2026-11-28, before the upscaler and at 1440p
output.

**In the game, past the prologue, in the open world of Chapter I, at about
20 frames a second without frame generation. Not yet a comfortable way to
play; memory is the limit on this machine, not the picture.**

Latest session, 17 minutes, 14 of them in the open world, at the base's
commit `923e38cc` plus the changes listed under
[What this fork adds](#what-this-fork-adds):

| | |
|---|---|
| Profile | Series S, 1440p output, the title's own upscaler, DLSS off, no frame generation, diagnostics build |
| Frame rate in the world | median 20.7 fps; 16.5 to 25.7 fps between the 10th and 90th percentile of 175 five-second reports |
| Load | about 6,000 draws a frame |
| Card memory | 13.2 GB of a 13.6 GB budget at the end, never over it |
| Process memory | 27.6 GB private at the end, 28.2 GB at most; 1.2 GB of RAM left free |
| Draws left out | about 100 a frame without a host pipeline, and the ray-tracing passes (left out on purpose: the title's ray-tracing structures are not built) |

Other sessions on the same machine:

| Date | Scene | Frame rate | Memory |
|---|---|---|---|
| 2026-11-28 | 46 minutes in the open world, about 9,000 draws a frame, same profile | median 20.0 fps (14.9 to 24.5) | 29.4 GB private, 3.0 GB of RAM free |
| 2026-11-27 | 9 minutes near the islands and bridge at the start of Chapter I | steady 28.1 fps (25 to 30) | card 12.4 of 14.2 GB, 26.2 GB private |

What the picture looks like in play: characters, faces and skin are fully
textured (they were black at times on the earlier trees) and meshes no longer
stretch. Still wrong: groups of foliage flicker (less than before, but
there), and there are no ray-traced shadows or indirect light.

How this machine got here, each on the same PC:

| Tree | Result |
|---|---|
| Marvisak/VIctory `13f91ca` (2026-11-25) | 0.7 to 2 s a frame in the world; card and RAM full |
| An earlier AMD-focused base, with our memory changes | 25 fps in the opening scenes, 13 to 15 fps near land in Chapter I |
| trustno1-coder/VIctory-NVIDIA, this branch | 20 to 28 fps in the open world, as above |

## How the layer works, and each part on this machine

None of this is an emulator of the console's CPU: the title's executable is
loaded as it is and its calls into the console's system are answered by code
of ours. The parts, by crate (see [docs/architecture.md](docs/architecture.md)):

| Part | What it does | State |
|------|--------------|-------|
| PE loader (`victory-pe`, `victory-loader`) | Reads the title's PE32+ image, maps it, applies relocations, sets up TLS and binds its imports (the IAT) to our implementations | Works: the title starts and runs whole sessions |
| Console APIs (`victory-hle`) | HLE of the GDK modules the title imports, `xgameruntime` and the D3D12.X entry points of `d3d12_xs` among them: user, saves, packages, input, files | Works for sessions of 46 minutes; saves load and are written |
| GPU (`victory-gpu`) | The console's D3D12.X objects, command lists, descriptor heaps and GPU memory on host D3D12; pipelines made by worker threads and kept in a pipeline library on disk | Draws the open world at about 20 fps; the card stays within its 13.6 GB budget |
| Shaders (`victory-shader`) | The console's RDNA 2 shader code recompiled to DXIL, ahead of time or at first use, cached on disk | 19,133 shader containers and 4,094 translations in use in the latest session; about 100 draws a frame still without a host pipeline |
| Textures and formats (`victory-formats`) | The console GPU's texture layouts (tiling and detiling), BCPack, the XMA2 audio codec | Faces, skin and world textures arrive; host copies of textures take about 8 GB |
| Ray tracing | The title's ray-tracing structures are not built | Off: no ray-traced shadows or indirect light |
| Upscaling and frame generation | The title's own FidelityFX upscaler; DLSS and DLSS frame generation on GeForce; AMD FSR 3 frame generation elsewhere | Own upscaler in use; DLSS not available on this card; FSR 3 not measured |

The base's tests need no game data (`cargo test --workspace`); they have not
been run as part of this fork's sessions, which measure play only.

## What this fork adds

Small, and all about fitting in 16 GB and 32 GB:

- **Scratch buffers of batched indirect draws are pooled.** With
  `VICTORY_INDIRECT_BATCH=1` every host list kept the scratch buffers of its
  busiest recording for good: 12,719 buffers, 3.2 GB of the card, in eight
  minutes of play, which put a 16 GB card past its budget and the frame at
  200 ms. Lists now hand them back when they have run and the next list takes
  them. In 17 minutes of play the card never went over its budget, and about
  200 buffers a minute are made where 5,000 to 10,000 were.
  (`crates/victory-gpu/src/host.rs`, three commits on this branch.)
- **Card buffers sized by what the system counts for them.** On an RX 7800
  XT a committed buffer of 64 KiB to 256 KiB counts as 256 KiB of the card
  (measured by an ignored test in `pool.rs`). Batch scratch buffers hold 32
  batches instead of 8 for the same count, and the log has a census of card
  buffers by size.
- **A launcher with the settings measured here**, `scripts\play-radeon.ps1`
  (see [Running it on an AMD card](#running-it-on-an-amd-card)).
- **Measurements on this class of machine**, in the tables above, kept up to
  date as the base moves.
- From our work on an earlier base (not part of this branch): a texture
  budget that lets go of host copies whose title memory is unmapped when it
  is full (texture refusals down from 19,387 to 3,376 in nine minutes), and
  host lists that keep no spare list until reset (1.9 GB less private memory
  at the same frame rate). On the `vici` branch: `cargo xtask gaps`, which
  sums up a run log: frame rate, memory, untranslated shaders, dropped draws.

The base is merged in as it moves; `main` and `vici` follow Marvisak's tree,
the `try/*` branches are trial merges of other forks, each kept only if a
measured run on the same save showed it helped. (As of 2026-11-29 `main` is
the best of those trials instead; Marvisak's tree is the `upstream` it
started from.)

## Running it on an AMD card

Requirements are the base's: Windows 10/11 x64, a CPU with AVX2, a
Direct3D 12 GPU with shader model 6.6 and mesh shaders, Rust (pinned in
`rust-toolchain.toml`) and the MSVC C++ build tools. Nothing here was run
with less than 32 GB of RAM; let Windows manage the paging file or give it
room, since the process alone takes about 28 GB.

```powershell
cargo build --locked --profile diag -p victory --features diagnostics
Get-AMD-FSR.cmd
scripts\play-radeon.ps1 -Exe <your dump>\game_scarlett_master.exe -Build diag
```

`Get-AMD-FSR.cmd` fetches AMD's FSR files from AMD's GitHub once; without
them, or with `-NoUpscaler`, the title's own upscaler is used (and
reflections are right, see the known faults above).

- Use the **Series S profile**: without DLSS the title's own upscaler only
  takes the Series S sizes (see the base's manual). The Series X profile has
  not been tried here.
- The first run is slow for some minutes while pipelines are compiled; they
  are kept on disk for the next run.
- Close browsers and launchers first. At 28 GB private there is little RAM
  left on a 32 GB machine, and Windows error 1455 in `crashes.log` means the
  commit limit was reached.

The base's full manual (quick start, frame generation, the F1 menu, logs to
attach to a report, every switch) is kept unchanged in
[docs/README-VIctory-NVIDIA.md](docs/README-VIctory-NVIDIA.md). Problems
with the layer itself belong with the base project; problems that only show
on a 16 GB Radeon are welcome here.

## Credits

All of the layer is the work of [Marvisak](https://github.com/Marvisak/VIctory)
and of the forks built on it, here above all
[trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)
and the people credited in its manual. This fork adds measurements and a few
memory changes.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
