# SimForge

Generate 3D models from JSON recipes. [Browser demo](https://andrejorsula.github.io/simforge-demo/).

<p align="center">
  <a href="https://andrejorsula.github.io/projects/simforge/#live-demo" title="Gallery models generated with SimForge 0.4.0 and Blender 4.5 LTS">
    <img src="https://andrejorsula.github.io/projects/simforge/simforge-transparent.webp" width="512" alt="A CubeSat, Moon rock, asteroid, scoop, and samples of lunar and Martian terrain.">
    <br>
    Explore six Foundry models in 3D
  </a>
</p>

## Quick start

From the checkout root, with Rust 1.92+.

```sh
cargo install --locked --path crates/simforge
simforge example cube > cube.json
simforge generate cube.json
```

Open `cube.glb` in the printed directory.

## Common tasks

<details>
<summary>CLI options and cleanup</summary>

Generate variants with seeds 7 and 8.

```sh
simforge generate cube.json --seed 7 --count 2
```

- Repeat `--format` for glb (default), gltf, obj, stl, ply or sdf. GLB/glTF keep basic materials. Keep companion files together.
- `simforge verify DIR` checks an output. Failed batches keep completed outputs.
- `simforge clean DIR` previews cleanup. Wait for generation to finish before adding `--yes` to delete listed outputs.

See `simforge --help` for all commands.

</details>

<details>
<summary>Foundry catalog (19 CC0 assets)</summary>

The gallery uses Foundry 0.3.1, SimForge 0.4.0 and Blender 4.5 LTS.

```sh
simforge catalog recipe catalogs/foundry/catalog.json moon_rock --set 'scale=[0.2,0.2,0.1]'
```

</details>

<details>
<summary>Blender backend</summary>

Requires `bpy==5.2.2` and [BLR](https://github.com/AndrejOrsula/blr) 0.2.0. Tested on CPython 3.13.17 for Linux x86-64.

```sh
cargo run --manifest-path crates/simforge_blender/Cargo.toml --bin simforge -- \
  catalog generate catalogs/foundry/catalog.json moon_rock --format usdz
```

Blender adds modifiers, linked resources, CPU baking and blend, abc, fbx and USD exports. Large bakes may need higher `--worker-timeout` or `--max-artifact-bytes`. Peak memory can exceed the byte limit.

</details>

## Interfaces

<details>
<summary>Python API</summary>

Python 3.10+, Rust 1.92+. Install with `python -m pip install .`. Use the `cube.json` from the quick start.

```python
from pathlib import Path
import simforge

recipe = Path("cube.json").read_text(encoding="utf-8")
record = simforge.generate(recipe, "output", formats=["glb"])[0]
simforge.verify_artifacts(record["directory"], formats=["glb"])
```

`simforge.generate` defaults to OBJ. `simforge.blender` uses the Blender CLI.

</details>

<details>
<summary>Rust API</summary>

```rust
use simforge::AssetRecipe;

let cube = AssetRecipe::cube("cube", [1.0; 3]);
```

The optional `gymnasium` feature (Rust 1.95+) adds `simforge::agent`, which exposes graph-edit episodes as [Gymnasium](https://crates.io/crates/gymnasium) environments. Run `cargo run -p simforge --features gymnasium --example graph_episode` for an example.

</details>

<details>
<summary>Browser demo and hosting</summary>

Edit recipes, inspect meshes, share preset links and download GLB or JSON. For repeatable results, match the recipe, seed, build and platform.

Local setup requires Node.js 22.12+ and rustup.

```sh
cd web
rustup target add wasm32-unknown-unknown
cargo install --locked --version 0.2.130 wasm-bindgen-cli
npm ci --ignore-scripts
npm run dev
```

Install Chromium for browser tests or set `CHROME_BIN`.

```sh
npx playwright-core install chromium
```

Build and test commands are in `web/package.json`. Serve `web/dist/` from one origin with `.wasm` as `application/wasm`.

</details>

## Development

<details>
<summary>Checks</summary>

Run `bash scripts/check.sh` with [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and Python 3.10+. Package checks are in `.github/workflows/`.

</details>

## License

[MIT](https://opensource.org/license/mit) or [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0).
