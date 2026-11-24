# SimForge

Generate 3D models from JSON recipes. [Try it in your browser](https://andrejorsula.github.io/simforge-demo/).

<p align="center">
  <a href="https://andrejorsula.github.io/projects/simforge/#live-demo" title="Gallery models generated with SimForge 0.4.0 and Blender 4.5 LTS">
    <img src="https://andrejorsula.github.io/projects/simforge/simforge-transparent.webp" width="512" alt="A CubeSat, Moon rock, asteroid, scoop, and samples of lunar and Martian terrain.">
    <br>
    Explore six Foundry models in 3D
  </a>
</p>

## Quick start

Run at the repository root with Rust 1.92+.

```sh
cargo install --locked --path crates/simforge
simforge example cube > cube.json
simforge generate cube.json
```

Open `cube.glb` in the printed `directory`.

## Common tasks

Generate terrain with seeds 7 and 8.

```sh
simforge generate --seed 7 --count 2 crates/simforge/examples/terrain.json
```

- `simforge verify ASSET_DIR` checks the printed `directory`.
- `simforge clean simforge-output` previews cleanup. Use `--yes` to delete the listed outputs after generation finishes.
- `simforge --help` lists commands.

<details>
<summary>Formats and batch output</summary>

Repeat `--format` for glb (default), gltf, obj, stl, ply or sdf. GLB/glTF keep basic materials. Keep companion files together.

Failed batches keep completed outputs.

</details>

<details>
<summary>Foundry catalog (19 CC0 assets)</summary>

```sh
catalog=catalogs/foundry/catalog.json
simforge catalog list "$catalog"
simforge catalog recipe "$catalog" moon_rock --set 'scale=[0.2,0.2,0.1]'
```

`catalog recipe` prints JSON. `--params FILE` reads a JSON object.

The gallery uses Foundry 0.3.1, SimForge 0.4.0 and Blender 4.5 LTS.

</details>

<details>
<summary>Generate with Blender</summary>

Requires [BLR](https://github.com/AndrejOrsula/blr) 0.2.0 sources in `../blr` and `bpy==5.2.2`. Tested on CPython 3.13.17, Linux x86-64.

```sh
cargo run --locked --manifest-path crates/simforge_blender/Cargo.toml --bin simforge -- \
  catalog generate catalogs/foundry/catalog.json moon_rock --format usdz
```

Blender adds modifiers, linked resources, CPU baking and `blend`, `abc`, `fbx` and USD exports. Large bakes may need higher `--worker-timeout` or `--max-artifact-bytes`. Memory can exceed that byte limit.

</details>

## Interfaces

<details>
<summary>Python API</summary>

Install with `python -m pip install .` (Python 3.10+, Rust 1.92+).

```python
from pathlib import Path

import simforge

base = Path("crates/simforge/examples")
cube = base / "cube.json"
record = simforge.generate(cube.read_text(encoding="utf-8"), "output", formats=["glb"])[0]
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

See `crates/simforge/examples/graph_episode.rs` for graph edits.

</details>

<details>
<summary>Browser demo and hosting</summary>

Edit recipes, inspect meshes and graphs, share presets, download GLBs. To repeat results, match recipe, seed, build and platform.

Requires Node.js 22.12+ and rustup.

```sh
cd web
rustup target add wasm32-unknown-unknown
cargo install --locked --version 0.2.130 wasm-bindgen-cli
npm ci --ignore-scripts
npm run dev
```

Install Chromium with `npx playwright-core install chromium` or set `CHROME_BIN`.

```sh
npm run build
npm run test:unit
npm run test:browser
```

Serve `web/dist/` from one origin with `.wasm` as `application/wasm`.

</details>

## Development

<details>
<summary>Rust and Python checks</summary>

Use [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and a Python 3.10+ virtual environment.

```sh
bash scripts/check.sh
cargo package --workspace --locked
cargo test --locked --manifest-path crates/simforge_web/Cargo.toml

python -m pip install '.[test]' build
python -m pytest crates/simforge_py/tests
python scripts/build_python_package.py
```

</details>

## License

[MIT](https://opensource.org/license/mit) or [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0).
