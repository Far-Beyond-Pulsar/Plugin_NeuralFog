# Plugin_NeuralFog

Neural fog for [Pulsar](https://github.com/Far-Beyond-Pulsar/Pulsar-Native):
boxes of real fog whose **multiple scattering comes from a small frozen neural
network** (12 → 16 → 16 → 2, 2,096 bytes), evaluated in WGSL while the fog is
marched. No ML runtime, nothing trained or loaded from outside at run time.

| | |
|---|---|
| ![Plume](docs/images/preview_plume.png)<br>**Plume** | ![Shells](docs/images/preview_shells.png)<br>**Shells** |
| ![Nebula](docs/images/preview_nebula.png)<br>**Nebula** | ![Blocks](docs/images/preview_blocks.png)<br>**Blocks** |
| ![Clouds](docs/images/preview_clouds.png)<br>**Clouds** | ![Smoke](docs/images/preview_smoke.png)<br>**Smoke** |
| ![Sheets](docs/images/preview_sheets.png)<br>**Sheets** | ![Blobs](docs/images/preview_blobs.png)<br>**Blobs** |
| ![Cumulus](docs/images/preview_cumulus.png)<br>**Cumulus** | ![Stratus](docs/images/preview_stratus.png)<br>**Stratus** |
| ![Cirrus](docs/images/preview_cirrus.png)<br>**Cirrus** | ![Mist](docs/images/preview_mist.png)<br>**Mist** |
| ![Column](docs/images/preview_column.png)<br>**Column** | ![Ring](docs/images/preview_ring.png)<br>**Ring** |

> **About these pictures.** They are offline previews, not engine frames:
> [`readme_charts.rs`](feature/examples/readme_charts.rs) marches the shipped
> weights and preset shapes on the CPU, one 10 m box at density 1.4 over a
> made-up ground and sky. **The sky light and ground bounce on the fog are added
> by the preview only**; the plugin lights fog with the sun and lamps. No lamps,
> temporal filter or upsample here.

**Contents:** [Getting started](#getting-started) ·
[Component](#the-component) · [Settings](#settings) ·
[Your own volumes](#your-own-volumes-vol) · [How it works](#how-it-works) ·
[The network](#the-network) · [Cost](#cost) · [Limits](#limits) ·
[Troubleshooting](#troubleshooting) · [Developing](#developing)

## Getting started

The plugin builds only inside a Pulsar-Native checkout, at
`plugins/vendor/neural_fog`:

```bash
git clone --recursive https://github.com/Far-Beyond-Pulsar/Pulsar-Native
# or, in an existing checkout:
git submodule update --init plugins/vendor/neural_fog
```

It is enabled by default (id `pulsar.neural_fog`). To turn it off for a
project, in its `Pulsar.toml`:

```toml
[plugins]
"pulsar.neural_fog" = false
```

Then, in the level editor:

1. Add **Neural Fog Volume** from the environment entries.
2. Make sure the level has a **directional light** (the sun). Without one the
   fog only dims what is behind it, emits, and is lit by lamps.
3. Move, rotate and scale the object; set **size** on the component.
4. Pick a **preset** and **seed**, or point it at a [`.vol` file](#your-own-volumes-vol).

## The component

`NeuralFogVolumeComponent`, one box of fog.

| Property | Default | Range | What it does |
|---|---|---|---|
| `enabled` | on | | Draw this volume |
| `density` | 0.6 | 0 – 50 | Extinction per metre where the shape is densest |
| `albedo` | 0.9 grey | 0 – 1 per channel | Fraction of extinction that scatters; tints the fog |
| `emission` | black | | Light emitted per metre |
| `anisotropy` | 0.4 | −0.85 – 0.85 | Positive scatters forward (glow around the sun), negative back |
| `multiple_scattering` | 1.0 | 0 – 4 | Strength of the network's light. 1 is as trained, 0 turns it off |
| `light_intensity` | 1.0 | 0 – 20 | Multiplier on lights, for this volume |
| `density_source` | Preset | Preset, VolumeFile, Simulated | Where the density comes from |
| `preset` | Clouds | 14 families | Which family |
| `seed` | 1 | 0 – 100000 | Which member of the family |
| `volume_asset` | empty | path | `.vol` file, relative to the project |
| `volume_index` | 0 | 0 – 255 | Which volume of the file |
| `size` | 10, 6, 10 | metres | Full box extent before the object's scale |
| `edge_fade` | 0.1 | 0 – 1 | Softens the box's sides, as a fraction of its half extent |

`density` is per metre, so a larger box at the same density looks thicker.

### The preset shapes

Middle slice through each 128³ preset (seed 1). White is empty, dark is dense.

| Plume | Shells | Nebula | Blocks |
|---|---|---|---|
| ![](docs/images/slice_plume.png) | ![](docs/images/slice_shells.png) | ![](docs/images/slice_nebula.png) | ![](docs/images/slice_blocks.png) |
| **Clouds** | **Smoke** | **Sheets** | **Blobs** |
| ![](docs/images/slice_clouds.png) | ![](docs/images/slice_smoke.png) | ![](docs/images/slice_sheets.png) | ![](docs/images/slice_blobs.png) |
| **Cumulus** | **Stratus** | **Cirrus** | **Mist** |
| ![](docs/images/slice_cumulus.png) | ![](docs/images/slice_stratus.png) | ![](docs/images/slice_cirrus.png) | ![](docs/images/slice_mist.png) |
| **Column** | **Ring** | | |
| ![](docs/images/slice_column.png) | ![](docs/images/slice_ring.png) | | |

The first eight (Plume to Blobs) are the families the network was trained on,
ported from its data generator, so they are within what it has seen. Cumulus,
Stratus, Cirrus, Mist, Column and Ring were added for scene building: **the
network was not trained on them**, so its multiple scattering is less certain
there.

### Simulated fog and hard walls

`density_source = Simulated` replaces the shape with a **simulation**: a density
grid per volume that every frame advects along the wind plus curl-noise
turbulence, refills at its windward edge, dissipates, and is **displaced around
colliders with Affects Fluids on** (the physics plugin's Collider component) —
a voxel inside a collider's shape holds no density, so fog flows around the
wall and piles against its windward side. The wall follows the body: move or
rotate the object (or let a rigid body carry it) and the fog parts around it.

The cross-plugin seam is the frame's collision source contract
(`helio_frame_api::collision`): physics derives one source row per collider,
this plugin's row join places those flagged for fluids at their owners'
transforms on the GPU (`collision::table`), and the simulation tests voxels
against them with the contract's `placed_collider_sdf` — change-driven, nothing
scans per frame. Without physics nothing is placed. Mesh and convex-hull
colliders have no compact shape yet and displace nothing.

For a demo: add a Neural Fog Volume with **Simulated**, then a few objects with
**Collider → Affects Fluids** on (a rigid body between them if you want it to
move), and set the wind in the settings below.

## Settings

Project settings, group **Neural Fog**.

| Setting | Default | Options |
|---|---|---|
| Neural Fog | on | Off removes the work from the frame |
| Resolution | half | quarter, half, full |
| Steps | 64 | 32, 64, 96, 128 (as trained) |
| Network Rate | every 2nd step | every step, 2nd, 4th |
| Local Lights | on | Point and spot lights light the fog |
| Responsiveness | 0.1 | 0.03 – 0.5: lower is smoother, slower to follow changes |
| Simulation Resolution | 64 | 32, 64, 128: voxels along one side of a simulated volume's grid |
| Simulation Wind Speed | 1.0 | 0 – 10 m/s the fog is carried at |
| Simulation Wind Direction | 0° | around the world's up axis (0: along +X) |
| Simulation Turbulence | 0.8 | 0 – 4 m/s of curl-noise swirl |
| Simulation Dissipation | 0.05 | 0 – 1 per second the fog fades in place |

**Debug views** (viewport): *Neural Fog: Scatter* shows the light the fog adds,
on black; *Neural Fog: Transmittance* shows how much of the picture passes
through (white is all).

## Your own volumes (`.vol`)

A volume of any size is accepted and resampled to 128³ with trilinear
filtering. The file is re-read when it changes on disk, and the path is packaged
with the game.

`neural-volumetric-renderer` writes the format:

```bash
cargo run -p data-gen --release -- gen-assets --out-dir assets
```

To write it yourself (`NVVOL001`, little-endian):

| Part | Bytes | Fields |
|---|---|---|
| Header | 32 | magic `NVVOL001`, `u32` version = 1, `u32` count (1 – 256), 16 unused |
| Directory, one per volume | 64 | name (32, zero-padded), `u32` dx, dy, dz, `u64` offset, `u64` size, 4 unused |
| Data | dx·dy·dz each | one byte per voxel (0 empty, 255 densest), x fastest, then y, then z |

## How it works

```mermaid
flowchart LR
  C[NeuralFogVolumeComponent] --> S[source row]
  S -->|row join with<br/>the object's transform| R[neural_fog_volumes]
  C --> K[shape registry]
  K -->|made on a worker| A[density atlas<br/>up to 8 shapes]
  R --> M
  A --> M
  subgraph Pass [Neural fog pass, media slot]
    V[resolve<br/>sun + lamps per volume] --> M[march<br/>reduced resolution]
    M --> T[temporal<br/>reproject + clamp]
    T --> X[composite<br/>colour × T + S]
  end
  L[lights, and shadow maps<br/>or the meshes' rays] --> V
  L --> M
  X --> O[neural_fogged_hdr]
```

Along each camera ray, inside each box (nearest first, at most 4 per pixel):

```mermaid
flowchart TD
  P[step: read density] -->|empty| P
  P --> Q[sun: shadow map or ray, then 4 samples<br/>of the volume's own shadow]
  Q --> N{network due?}
  N -->|yes| E[8 probes + local values<br/>→ 12 inputs → MLP → w1, w2]
  N -->|no| U[reuse last w1, w2]
  E --> Sum[add single + multiple scattering,<br/>lamps, emission; reduce transmittance]
  U --> Sum
  Sum -->|until opaque or out of the box| P
```

## The network

`12 → 16 → 16 → 2`, LeakyReLU, softplus on the outputs: 514 parameters, 480
multiply-adds. It predicts only what single scattering misses, and colour is
applied outside it:

```
multiple = (w1 · albedo + w2 · albedo²) · sun_radiance
```

| Inputs | Meaning |
|---|---|
| 1 – 4 | Transmittance toward the sun at 0.05, 0.2, 0.8, 2.4 box sides |
| 5 – 6 | Ambient occlusion on two shells around the point |
| 7 | Local density |
| 8 | Albedo luminance |
| 9 | Extinction per box side |
| 10 | Anisotropy |
| 11 | Cosine between the sun and view directions |
| 12 | Near-field optical step |

### What it adds

The same scene with the fog lit **as the plugin lights it** (sun only). Left:
single scattering. Middle: with the network. Right: the network's light alone,
**brightened 4×**. Without the network the shadowed sides go nearly black.

![Blobs comparison](docs/images/compare_blobs.png)
![Clouds comparison](docs/images/compare_clouds.png)

![Network share of scattered light by preset](docs/images/network_share.svg)

Dense, solid shapes gain the most; thin wisps gain the least.

### How its outputs behave

Both charts evaluate the shipped weights on a simplified input: a uniform fog,
with the probes computed analytically. Real shapes move around these curves.

![Network outputs against extinction](docs/images/network_extinction.svg)

![Multiple scattering against view angle](docs/images/network_angle.svg)

### Accuracy

Measured in the training repository (`neural-volumetric-renderer`), not in this
plugin: against a 256-path Monte Carlo reference on two volumes, mean
multiple-scattering 0.00182 (network) vs 0.00209 (reference), mean relative
error 0.088. That check used that renderer's marcher and lighting.

## Cost

No GPU timings have been measured for this plugin yet. What can be stated from
the code:

![Worst-case density samples per ray](docs/images/cost_samples.svg)

These are upper bounds: empty steps cost one sample, and a ray stops once it is
opaque.

| Resource | Size |
|---|---|
| Density atlas, per shape (128³ with mips) | 2.4 MB |
| Density atlas, 8 shapes | 19.2 MB |
| Weights uniform | 2,064 bytes |
| Volumes per level / per pixel | 64 / 4 |
| Lamps per volume | 4 |

With no live volume, or before any shape is ready, the pass passes the scene
colour through without marching.

To spend less, in order: resolution `quarter`, steps `32`, network every `4th`
step, local lights off.

## Limits

- **Known bug, not yet fixed:** in the editor, on a large outdoor level, enabling
  fog volumes turned the sky black and the fog did not appear. With the volumes
  disabled or the plugin off, the same view rendered correctly. The cause is not
  known. The pictures in this file are offline previews, not engine frames.
- One sun; no sky or ambient light on the fog.
- Lamps give single scattering only (the network was trained for one distant light).
- Volumes do not shadow each other or the scene's surfaces.
- Where the frame is ray traced there are no shadow maps: the meshes' shadows in a volume are
  rays, at 8 places along each camera ray a light (the maps: every step), smoothed over frames.
- Transparent surfaces drawn after the media slot are not fogged.
- The network works in units of the box's largest side: a strongly non-cubic
  box is outside what it was trained on.
- At most 8 distinct shapes are drawn at once (a preset + seed, or a file + index).

## Troubleshooting

| You see | Check |
|---|---|
| No fog | The plugin is enabled, the *Neural Fog* setting is on, the volume is enabled, `density` > 0 |
| No fog for a moment after adding | The shape is still being made on a worker |
| No fog with a `.vol` file | The path (relative to the project) and `volume_index`; the log says `neural fog shape: …` |
| Fog is dark | The level has a directional light; `albedo` is not near 0 |
| Some volumes missing | More than 8 distinct shapes: the log warns |
| Grain or trails when moving | Raise *Responsiveness*, or raise *Steps* |

## Developing

```bash
cargo test -p helio-pass-neural-fog -p neural_fog_component -p neural_fog_plugin

# redraw every image in docs/images (about a minute, on the CPU)
cargo run --release -p helio-pass-neural-fog --example readme_charts
```

| Path | What |
|---|---|
| `src/` | The root plugin crate: every registration |
| `component/` | The component and its derived source row |
| `editor/` | The level editor entry |
| `feature/` | `helio-pass-neural-fog`: rows, shapes, pass, shaders, weights |

Read [`AGENTS.md`](AGENTS.md) before changing anything that renders.

**Retraining the network:** in `neural-volumetric-renderer`, run
`cargo run -p train --release` and copy `assets/weights.bin` to
`feature/assets/weights.bin`. The 12 inputs and the layer sizes must not change
without changing the shader and `weights.rs` with them.

## License

MPL-2.0, see [`LICENSE`](LICENSE).
