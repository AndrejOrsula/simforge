# SimForge

Build 3D models from JSON recipes. [Try SimForge in your browser](https://andrejorsula.github.io/simforge-demo/).

## Quick start

Run from the project root with Rust installed via rustup.

```sh
cargo run --locked -p simforge -- generate crates/simforge/examples/cube.json
```

Open `cube.glb` in the printed directory. `manifest.json` lists sizes and BLAKE3 hashes.

## Common tasks

Append a command or `--help` to `cargo run --locked -p simforge --`.

| Task | Command |
| --- | --- |
| Generate two terrains | `generate crates/simforge/examples/terrain.json --seed 7 --count 2` |
| Verify a GLB | `verify DIRECTORY --format glb` |
| Check a recipe or mesh | `validate RECIPE`, `analyze RECIPE`, `quality RECIPE` |
| Inspect a recipe, manifest or mesh | `inspect FILE`, `mesh-quality MESH.json` |
| Batch generation | `batch crates/simforge/examples/batch.json --out batch-output` |

Failed batches keep finished jobs. `clean DIRECTORY` previews deletions. Wait for generation to finish there before adding `--yes`.

### Output formats

GLB/glTF keep PBR materials. OBJ uses MTL. STL stores triangles and face normals, PLY vertices and faces, SDF a static model with a GLB. Repeat `--format`. Keep companion files together. [Primitive recipe](crates/simforge/examples/primitives.json)

## Asset catalogs

`catalog list catalogs/foundry/catalog.json` lists [19 CC0 assets](catalogs/foundry/catalog.json). Use `--set` or `--params FILE` for overrides.

```text
catalog recipe catalogs/foundry/catalog.json moon_rock --set 'scale=[0.2,0.2,0.1]'
```

Foundry generation requires [Blender](#blender-backend).

## Browser demo

Edit recipes, view graphs and check meshes. **Share setup** links to presets. Download the GLB and **Recipe JSON** from the last successful run. Match its recipe, seed, build and platform to reproduce it.

Serve `web/dist/` from one origin, `.wasm` as `application/wasm`.

## Blender backend

<details>
<summary>Generate a Foundry rock</summary>

Blender adds linked resources, modifiers, CPU texture baking and blend, Alembic, FBX and USD exports.

Use Blender 5.2.2 and the unpublished [BLR source](https://github.com/AndrejOrsula/blr) at `../blr`.

```sh
cargo run --locked --manifest-path crates/simforge_blender/Cargo.toml --bin simforge -- catalog generate catalogs/foundry/catalog.json moon_rock --format usdz
```

Long bakes may exceed `--worker-timeout` (1200 s) or `--max-artifact-bytes` (4 GiB). Peak memory can exceed the estimate.

</details>

## Interfaces

### Python

The [Python API](crates/simforge_py/python/simforge/__init__.pyi) supports analysis, catalogs, batches and cancellation. Default output is OBJ. The [Blender helper](crates/simforge_py/python/simforge/blender.py) calls the CLI.

<details>
<summary>Generate a GLB with Python 3.10+ and Rust</summary>

Run from the repository root.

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

`simforge::AssetRecipe::cube("cube", [1.0; 3])` creates a cube. [Edit a graph](crates/simforge/examples/graph_episode.rs).

## Development

Portable checks require Rust 1.92+, Python 3 and [cargo-deny](https://github.com/EmbarkStudios/cargo-deny).

| Check | Command |
| --- | --- |
| Portable Rust | `bash scripts/check.sh` |
| Rust packaging | `cargo package --workspace --locked` |
| Python | `.venv/bin/python -m pytest crates/simforge_py/tests` |
| Web adapter | `cargo test --locked --manifest-path crates/simforge_web/Cargo.toml` |

<details>
<summary>Check a Python release build</summary>

```sh
.venv/bin/python -m pip install build
MATURIN_PEP517_ARGS='--locked --compatibility pypi' .venv/bin/python -m build
.venv/bin/python scripts/check_python_package.py dist/*.whl dist/*.tar.gz
```

</details>

### Web demo

<details>
<summary>Build with Node.js 22.12+</summary>

```sh
cd web
rustup target add wasm32-unknown-unknown
cargo install --locked --version 0.2.130 wasm-bindgen-cli
npm ci --ignore-scripts
npm run dev
```

Run `npm run build`, `npm run test:unit`, then `npm run test:browser`. If Chromium isn’t found, set `CHROME_BIN`.

</details>

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
