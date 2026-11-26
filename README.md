# SimForge

Generate 3D models from JSON recipes. [Browser demo](https://andrejorsula.github.io/simforge-demo/).

<p align="center">
  <a href="https://andrejorsula.github.io/projects/simforge/#live-demo" title="Foundry models generated with SimForge">
    <img src="https://raw.githubusercontent.com/AndrejOrsula/simforge/main/.github/media/simforge.svg" width="720" alt="Six Foundry catalog models cycling through seeds 0 to 2: cubesat, moon_rock, asteroid, scoop_random, moon_surface and mars_surface.">
  </a>
</p>

## Quick start

Requires Rust 1.92+.

```sh
cargo install --locked --path crates/simforge
simforge example cube > cube.json
simforge generate cube.json
```

See `simforge generate --help` for seeds and formats, and `simforge --help` for other commands.

## Foundry catalog

`catalogs/foundry` has 19 CC0 assets, including the models above.

```sh
simforge catalog recipe catalogs/foundry/catalog.json moon_rock --set 'scale=[0.2,0.2,0.1]'
```

## Blender backend

Requires `bpy==5.3.0` and [BLR](https://github.com/AndrejOrsula/blr) 0.2.0.

```sh
cargo run --locked --manifest-path crates/simforge_blender/Cargo.toml --bin simforge -- catalog generate catalogs/foundry/catalog.json moon_rock --format usdz
```

`moon_surface` and `mars_surface` can outlast the default 20-minute worker timeout; raise it with `--worker-timeout <seconds>`.

## Python

Requires Python 3.10+ and Rust 1.92+. Install with `python -m pip install .`.

```python
from pathlib import Path
import simforge

simforge.generate(Path("cube.json").read_text(), "output", formats=["glb"])
```

## Rust

```rust
use simforge::AssetRecipe;

let cube = AssetRecipe::cube("cube", [1.0; 3]);
```

The optional `gymnasium` feature (Rust 1.95+) exposes graph-edit episodes as [Gymnasium](https://crates.io/crates/gymnasium) environments.
