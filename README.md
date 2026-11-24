# SimForge

Make 3D models from JSON recipes. [Browser demo](https://andrejorsula.github.io/simforge-demo/).

## Quick start

Run at the repository root with Rust 1.92+.

```sh
cargo install --locked --path crates/simforge
simforge example cube > cube.json
simforge generate cube.json
```

Open `cube.glb` in the printed directory.

## Common tasks

| Task | Command |
| --- | --- |
| Verify output | `simforge verify DIRECTORY` |
| Seeds 7 and 8 | `simforge generate cube.json --seed 7 --count 2` |
| Preview cleanup | `simforge clean DIRECTORY` |
| Help | `simforge --help` |

Failed batches keep completed files. After generation finishes, `clean --yes` deletes the listed outputs.

Repeat `--format` for GLB, glTF, OBJ, STL, PLY or SDF. GLB/glTF keep basic materials. Keep companion files together.

<details>
<summary>Foundry catalog · 19 CC0 assets</summary>

```sh
simforge catalog list catalogs/foundry/catalog.json
simforge catalog recipe catalogs/foundry/catalog.json moon_rock --set 'scale=[0.2,0.2,0.1]'
```

`--params FILE` reads JSON overrides.

</details>

<details>
<summary>Generate a Foundry rock with Blender</summary>

Blender 5.2.2 and [BLR](https://github.com/AndrejOrsula/blr) in `../blr` add modifiers, linked resources, CPU baking and blend/Alembic/FBX/USD export.

```sh
cargo run --locked --manifest-path crates/simforge_blender/Cargo.toml --bin simforge -- \
  catalog generate catalogs/foundry/catalog.json moon_rock --format usdz
```

Large bakes may need higher `--worker-timeout` or `--max-artifact-bytes`. Memory can exceed the estimate.

</details>

## Interfaces

<details>
<summary>Python · generate and verify</summary>

Python 3.10+ · `python -m pip install .` · reuse `cube.json`.

```python
from pathlib import Path
import simforge

recipe = Path("cube.json").read_text(encoding="utf-8")
record = simforge.generate(recipe, "output", formats=["glb"])[0]
simforge.verify_artifacts(record["directory"], formats=["glb"])
```

Python defaults to OBJ. `simforge.blender` needs the Blender CLI.

</details>

**Rust cube** · `simforge::AssetRecipe::cube("cube", [1.0; 3])`. For graph edits, see `crates/simforge/examples/graph_episode.rs`.

<details>
<summary>Browser demo and hosting</summary>

Edit recipes, inspect meshes and graphs, share presets, download GLBs. To repeat results, match recipe, seed, build and platform.

Requires Node.js 22.12+.

```sh
cd web
rustup target add wasm32-unknown-unknown
cargo install --locked --version 0.2.130 wasm-bindgen-cli
npm ci --ignore-scripts
npm run dev
```

Run `npm run build`, `npm run test:unit` and `npm run test:browser` (`CHROME_BIN` selects Chromium). Serve `web/dist/` from one origin with `.wasm` as `application/wasm`.

</details>

## Development

<details>
<summary>Rust and Python checks</summary>

Requires [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and Python 3.

```sh
bash scripts/check.sh
cargo package --workspace --locked
cargo test --locked --manifest-path crates/simforge_web/Cargo.toml
```

In a Python virtual environment

```sh
python -m pip install '.[test]' build
python -m pytest crates/simforge_py/tests
python scripts/build_python_package.py
```

</details>

## License

[MIT](https://opensource.org/license/mit) or [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0).
