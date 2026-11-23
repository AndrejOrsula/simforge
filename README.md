# SimForge

[Make a 3D asset in your browser](https://andrejorsula.github.io/simforge-demo/). SimForge turns JSON recipes into 3D models.

## Quick start

With Rust installed through rustup, run this from the repository root.

```sh
cargo run --locked -p simforge -- generate crates/simforge/examples/cube.json
```

Open `cube.glb` in the printed output directory. Its `manifest.json` lists file sizes and BLAKE3 digests.

## Common tasks

After `cargo run --locked -p simforge --`, use a command below or `--help`.

| Task | Command |
| --- | --- |
| Generate two terrain variants | `generate crates/simforge/examples/terrain.json --seed 7 --count 2` |
| Verify a GLB | `verify DIRECTORY --format glb` |
| Check a recipe | `validate RECIPE` for validity, `analyze RECIPE` for geometry, `quality RECIPE` for topology |
| Inspect a recipe, manifest or mesh | `inspect FILE` for recipes or manifests, `mesh-quality MESH.json` for meshes |
| Run recipe jobs | `batch crates/simforge/examples/batch.json --out batch-output` |

Verification checks integrity against the supplied manifest. Batches keep completed outputs if a later job fails. `clean DIRECTORY` previews engine-owned outputs. Adding `--yes` deletes them.

### Output formats

GLB and glTF carry PBR materials. OBJ includes an MTL file. STL stores triangles and face normals. PLY stores vertices and faces. SDF bundles a static model with a GLB. Repeat `--format` for multiple formats and keep sidecars together. [Primitive recipe](crates/simforge/examples/primitives.json)

## Asset catalogs

Run `catalog list catalogs/foundry/catalog.json` to browse [19 CC0 assets](catalogs/foundry/catalog.json). Customize one with `--set` or `--params FILE`.

```text
catalog recipe catalogs/foundry/catalog.json moon_rock --set 'scale=[0.2,0.2,0.1]'
```

Generate Foundry models with the [Blender backend](#blender-backend).

## Browser demo

Edit recipes, explore graphs and check mesh quality. Use **Share setup** for presets or download **Recipe JSON** for custom models. Downloads use the last successful generation. The same recipe and seed reproduce it within one build and platform.

### Hosting a built demo

Serve the entire `web/dist/` directory from one origin, with `application/wasm` for `.wasm` files.

## Blender backend

Blender adds linked resources, modifiers, CPU texture baking, and blend, Alembic, FBX and USD exports. Place the unpublished [BLR source](https://github.com/AndrejOrsula/blr) at `../blr`. Run inside the pinned Blender 5.2.2 runtime.

```sh
cargo run --locked --manifest-path crates/simforge_blender/Cargo.toml --bin simforge -- catalog generate catalogs/foundry/catalog.json moon_rock --format usdz
```

Long bakes may need a higher `--worker-timeout` (1200 seconds) or `--max-artifact-bytes` (4 GiB). Peak memory can exceed the buffer estimate.

## Interfaces

### Python

Install from the repository root with Python 3.10+ and Rust.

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

The [Python API](crates/simforge_py/python/simforge/__init__.pyi) supports analysis, catalogs, batches and cancellation. The [Blender helper](crates/simforge_py/python/simforge/blender.py) calls the CLI.

### Rust

Create a cube with `simforge::AssetRecipe::cube("cube", [1.0; 3])`. The [graph episode example](crates/simforge/examples/graph_episode.rs) edits a graph and evaluates each step.

## Development

The portable crates support Rust 1.92+. Run checks from the repository root with Python 3 and [cargo-deny](https://github.com/EmbarkStudios/cargo-deny).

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

Use Node.js 22.12+ with the pinned WASM tools.

```sh
cd web
rustup target add wasm32-unknown-unknown
cargo install --locked --version 0.2.130 wasm-bindgen-cli
npm ci --ignore-scripts
npm run dev
```

After `npm run build` writes `dist/`, run `npm run test:unit` and `npm run test:browser`. Set `CHROME_BIN` if Chromium is outside the test's search path.

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
