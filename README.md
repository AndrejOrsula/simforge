# SimForge

Make 3D models from JSON recipes. [Browser demo](https://andrejorsula.github.io/simforge-demo/).

## Quick start

Run from this checkout with Rust 1.92+.

```sh
cargo install --locked --path crates/simforge
simforge example cube > cube.json
simforge generate cube.json
```

Open `cube.glb` in the printed directory. Check its files with `simforge verify DIRECTORY`.

## Common tasks

Generate seeds 7 and 8 with `simforge generate cube.json --seed 7 --count 2`. Use `simforge --help` for other commands.

Failed batches keep completed jobs. `simforge clean DIRECTORY` previews deletions. Wait for generation to finish before deleting with `--yes`.

### Output formats

Repeat `--format` for GLB, glTF, OBJ, STL, PLY or SDF. GLB/glTF preserve materials. Keep companion files together.

## Asset catalogs

Browse 19 CC0 assets. Use `--set` or `--params FILE` to customize one.

```sh
simforge catalog list catalogs/foundry/catalog.json
simforge catalog recipe catalogs/foundry/catalog.json moon_rock --set 'scale=[0.2,0.2,0.1]'
```

## Blender backend

<details>
<summary>Generate a Foundry rock</summary>

Generating Foundry assets needs Blender 5.2.2 and BLR at `../blr`. The backend adds modifiers, linked resources, CPU baking and blend, Alembic, FBX and USD export. [BLR source](https://github.com/AndrejOrsula/blr)

```sh
cargo run --locked --manifest-path crates/simforge_blender/Cargo.toml --bin simforge -- catalog generate catalogs/foundry/catalog.json moon_rock --format usdz
```

Large bakes may need higher `--worker-timeout` or `--max-artifact-bytes`. Peak memory can exceed the estimate.

</details>

## Browser demo

Edit recipes, inspect meshes and graphs, share presets or download GLBs. To reproduce a model, match its recipe, seed, build and platform.

Serve `web/dist/` from one origin with `.wasm` as `application/wasm`.

## Interfaces

### Python

<details>
<summary>Generate and verify a GLB</summary>

Python 3.10+ · `python -m pip install .`

```python
import simforge

cube = {"op": "Cube", "size": [1, 1, 1]}
graph = {"schema_version": 1, "nodes": {"cube": cube}, "output": "cube"}
recipe = {
    "schema_version": 1,
    "name": "cube",
    "kind": "model",
    "generator": "native",
    "objects": [{"name": "cube", "geometry": {"kind": "graph", "graph": graph}}],
}
record = simforge.generate(recipe, "output", formats=["glb"])[0]
simforge.verify_artifacts(record["directory"], formats=["glb"])
```

Python defaults to OBJ. `simforge.blender` uses the external CLI.

</details>

### Rust

Make a cube with `simforge::AssetRecipe::cube("cube", [1.0; 3])`. For graph edits, see `crates/simforge/examples/graph_episode.rs`.

## Development

<details>
<summary>Rust and Python checks</summary>

Requires Python 3 and [cargo-deny](https://github.com/EmbarkStudios/cargo-deny).

```sh
bash scripts/check.sh
cargo package --workspace --locked
cargo test --locked --manifest-path crates/simforge_web/Cargo.toml
```

Use a Python virtual environment.

```sh
python -m pip install '.[test]' build
python -m pytest crates/simforge_py/tests
python scripts/build_python_package.py
```

</details>

### Web demo

<details>
<summary>Run locally with Node.js 22.12+</summary>

```sh
cd web
rustup target add wasm32-unknown-unknown
cargo install --locked --version 0.2.130 wasm-bindgen-cli
npm ci --ignore-scripts
npm run dev
```

Check with `npm run build`, `npm run test:unit` and `npm run test:browser`. `CHROME_BIN` selects Chromium.

</details>

## License

[MIT](https://opensource.org/license/mit) or [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0).
