# SimForge

SimForge builds 3D models from JSON recipes. [Try it in your browser](https://andrejorsula.github.io/simforge-demo/).

## Quick start

With Rust installed via rustup, run this from the repository root.

```sh
cargo run --locked -p simforge -- generate crates/simforge/examples/cube.json
```

Open `cube.glb` in the printed directory. `manifest.json` lists file sizes and BLAKE3 digests.

## Common tasks

Append a command or `--help` to `cargo run --locked -p simforge --`.

| Task | Command |
| --- | --- |
| Generate two terrains | `generate crates/simforge/examples/terrain.json --seed 7 --count 2` |
| Verify a GLB against its manifest | `verify DIRECTORY --format glb` |
| Validate, analyze or check topology | `validate RECIPE`, `analyze RECIPE`, `quality RECIPE` |
| Inspect a recipe, manifest or mesh | `inspect FILE`, `mesh-quality MESH.json` |
| Run a batch | `batch crates/simforge/examples/batch.json --out batch-output` |

Batches keep completed jobs if a later job fails. `clean DIRECTORY` previews engine-owned outputs. Wait for generation in that directory to finish before deleting them with `--yes`.

### Output formats

GLB and glTF keep PBR materials. OBJ uses an MTL sidecar. STL stores triangles and face normals, PLY vertices and faces. SDF bundles a static model with a GLB. Repeat `--format` for multiple formats. Keep sidecars together. [Primitive recipe](crates/simforge/examples/primitives.json)

## Asset catalogs

Browse the [19 CC0 assets](catalogs/foundry/catalog.json) with `catalog list catalogs/foundry/catalog.json`. Set parameters with `--set` or `--params FILE`.

```text
catalog recipe catalogs/foundry/catalog.json moon_rock --set 'scale=[0.2,0.2,0.1]'
```

Foundry generation requires the [Blender backend](#blender-backend).

## Browser demo

Edit recipes, view graphs and check meshes. Use **Share setup** for preset links. GLB and **Recipe JSON** downloads use the last successful generation. Reuse the recipe and seed on the same build and platform to reproduce it.

Host `web/dist/` on one origin. Serve `.wasm` as `application/wasm`.

## Blender backend

Blender adds linked resources, modifiers, CPU texture baking, and blend, Alembic, FBX and USD exports.

<details>
<summary>Generate a Foundry rock</summary>

Use the pinned Blender 5.2.2 runtime with the unpublished [BLR source](https://github.com/AndrejOrsula/blr) at `../blr`.

```sh
cargo run --locked --manifest-path crates/simforge_blender/Cargo.toml --bin simforge -- catalog generate catalogs/foundry/catalog.json moon_rock --format usdz
```

Long bakes may exceed the default `--worker-timeout` (1200 seconds) or `--max-artifact-bytes` (4 GiB). Peak memory can exceed the buffer estimate.

</details>

## Interfaces

### Python

Python defaults to OBJ. The [Python API](crates/simforge_py/python/simforge/__init__.pyi) supports analysis, catalogs, batches and cancellation. The [Blender helper](crates/simforge_py/python/simforge/blender.py) calls the CLI.

<details>
<summary>Install and generate a GLB</summary>

Run from the root with Python 3.10+ and Rust.

```sh
python3 -m venv .venv
.venv/bin/python -m pip install '.[test]'
```

```python
from pathlib import Path
import simforge

recipe = Path("crates/simforge/examples/cube.json").read_text()
records = simforge.generate(recipe, "output", formats=["glb"])
simforge.verify_artifacts(records[0]["directory"], formats=["glb"])
```

</details>

### Rust

Create a cube with `simforge::AssetRecipe::cube("cube", [1.0; 3])` or edit a graph step by step. [Graph episode example](crates/simforge/examples/graph_episode.rs)

## Development

The portable crates support Rust 1.92+. Their checks use Python 3 and [cargo-deny](https://github.com/EmbarkStudios/cargo-deny).

| Check | Command |
| --- | --- |
| Portable Rust | `bash scripts/check.sh` |
| Rust packaging | `cargo package --workspace --locked` |
| Python | `.venv/bin/python -m pytest crates/simforge_py/tests` |
| Web adapter | `cargo test --locked --manifest-path crates/simforge_web/Cargo.toml` |

<details>
<summary>Build and check a Python release</summary>

```sh
.venv/bin/python -m pip install build
MATURIN_PEP517_ARGS='--locked --compatibility pypi' .venv/bin/python -m build
.venv/bin/python scripts/check_python_package.py dist/*.whl dist/*.tar.gz
```

</details>

### Web demo

<details>
<summary>Build and test with Node.js 22.12+</summary>

```sh
cd web
rustup target add wasm32-unknown-unknown
cargo install --locked --version 0.2.130 wasm-bindgen-cli
npm ci --ignore-scripts
npm run dev
```

After `npm run build`, run `npm run test:unit` and `npm run test:browser`. Set `CHROME_BIN` if the test cannot find Chromium.

</details>

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
