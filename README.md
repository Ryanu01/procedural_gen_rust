# Procedural Gen

A small interactive 2D procedural world generator built with Rust, Macroquad, and the `noise` crate.

Each seed deterministically generates a 64 x 32 tile map from layered Perlin noise. Elevation and moisture are combined into six biomes, baked into a texture, and displayed in a Macroquad window with pan and zoom controls.

## Screenshots

| Seed `42` (startup) | Seed `321722691` | Seed `30247692` |
| :---: | :---: | :---: |
| ![World generated with seed 42](example_img/Screenshot_20261229_233743.png) | ![World generated with seed 321722691](example_img/Screenshot_20261229_233819.png) | ![World generated with seed 30247692](example_img/Screenshot_20261229_233916.png) |

The first image shows the default startup world. The other two show regenerated worlds, where the same noise layers produce different landmasses from different seeds.

## Features

- Deterministic, seed-based terrain generation using fractal Brownian motion (fBm)
- Two independent noise fields: elevation and moisture
- Six biomes: water, sand, grass, forest, rock, and snow
- ASCII map printed to the terminal for each generated world
- Crisp nearest-neighbor tile rendering from a single texture
- Keyboard and mouse-drag panning
- Mouse-wheel zoom anchored at the cursor
- One-key regeneration with a new random seed
- Unit tests for generation determinism and view math

## Requirements

- Rust 1.85 or newer (the project uses the 2024 edition)
- A desktop environment supported by Macroquad (Linux, macOS, or Windows)

## Getting Started

From the project root:

```bash
cargo run
```

For an optimized build:

```bash
cargo run --release
```

The application starts with seed `42`. Each press of `R` generates a new random seed and prints the corresponding ASCII map to the terminal.

## Controls

| Input | Action |
| --- | --- |
| `R` | Generate a new random world and reset the view |
| `W` `A` `S` `D` or arrow keys | Pan the map |
| Left mouse drag | Pan the map |
| Mouse wheel | Zoom in or out, anchored at the cursor |
| `F` or `Home` | Reset the view to fit the whole map |

Zoom is limited to 3-96 screen pixels per tile. The map is clamped to the viewport so it cannot be panned out of sight. Panning and zooming never regenerate the world.

## ASCII Legend

The terminal output on startup and on every `R` press uses these glyphs:

| Glyph | Biome |
| --- | --- |
| `~` | Water |
| `.` | Sand |
| `,` | Grass |
| `T` | Forest |
| `#` | Rock |
| `*` | Snow |

## How It Works

1. **Noise sampling** (`src/terrain.rs`)
   - Elevation uses `Fbm<Perlin>` with 5 octaves, frequency `1 / 48`, persistence `0.5`, and lacunarity `2.0`.
   - Moisture uses a separately seeded `Fbm<Perlin>` with 4 octaves and frequency `1 / 64`.
   - Noise values are remapped from roughly `[-1, 1]` to `[0, 1]`.

2. **Biome classification** (`src/world.rs`)
   - Each tile reads elevation and moisture at its `(x, y)` coordinates.
   - Conditions are evaluated in this order:

   | Condition | Tile |
   | --- | --- |
   | `elevation < 0.32` | Water |
   | `elevation < 0.36` | Sand |
   | `elevation > 0.78` | Snow |
   | `elevation > 0.66` | Rock |
   | `moisture > 0.55` | Forest |
   | Otherwise | Grass |

3. **Rendering** (`src/render.rs`)
   - The world is converted once into an `Image` with one pixel per tile, then uploaded as a `Texture2D`.
   - `FilterMode::Nearest` keeps tiles sharp when zoomed.
   - The seed label and control hints are drawn in fixed screen coordinates.

4. **View transform** (`src/view.rs`)
   - `View` stores the tile coordinate at the center of the screen and the zoom level in screen pixels per tile.
   - Zoom multiplies by `1.1 ^ scroll` and adjusts the center so the world point under the cursor stays fixed.
   - The view is clamped so that a fitting world stays fully visible and a larger world always covers the viewport.

5. **Determinism**
   - Generation is a pure function of seed, width, and height. The same inputs always produce the same tiles.
   - Random seeds for `R` come from Macroquad's PRNG, which is seeded from the current time once at startup.

## Project Structure

```text
example_img/  Example renders for seeds 42, 321722691, and 30247692
src/
  main.rs     Window entry point, application state, regenerate/reset input
  terrain.rs  Seeded elevation and moisture noise fields
  world.rs    Tile and World types, biome rules, ASCII output, tests
  render.rs   Tile palette, texture generation, map and HUD drawing
  view.rs     Pan/zoom/fit view state, input handling, view tests
```

Dependencies are declared in `Cargo.toml`:

- `macroquad = "0.4.16"` for windowing, input, and 2D rendering
- `noise = "0.9.0"` for Perlin noise and fBm

## Tuning

| Setting | Location | Default |
| --- | --- | --- |
| World size | `WORLD_WIDTH`, `WORLD_HEIGHT` in `src/main.rs` | `64 x 32` tiles |
| Starting seed | `INITIAL_SEED` in `src/main.rs` | `42` |
| Noise scale and octaves | `TerrainNoise::new` in `src/terrain.rs` | 5 elevation octaves, 4 moisture octaves |
| Biome thresholds | `classify` in `src/world.rs` | See table above |
| Biome colors | `tile_color` in `src/render.rs` | Six-color palette |
| Zoom limits | `MIN_ZOOM`, `MAX_ZOOM` in `src/view.rs` | `3.0` to `96.0` px per tile |
| Zoom sensitivity | `ZOOM_BASE` in `src/view.rs` | `1.1` |
| Pan speed | `PAN_SPEED` in `src/view.rs` | `420.0` px per second |
| Fit margin | `FIT_MARGIN` in `src/view.rs` | `32.0` px |

## Testing

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The test suite covers deterministic generation, seed variation, row-major tile lookup, view fitting, cursor-anchored zooming, zoom limits, and viewport clamping.
