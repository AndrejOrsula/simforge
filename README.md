# SimForge

SimForge generates 3D assets from JSON recipes. [Try the browser demo](https://andrejorsula.github.io/simforge-demo/) to pick a preset, adjust it, and download a model. Generation runs in your browser.

## Quick start

With Rust installed through rustup, run this command from the repository root. It builds the CLI and generates one cube.

```sh
cargo run --locked -p simforge -- generate crates/simforge/examples/cube.json
```

Open **`cube.glb`** in the `directory` printed by the command. That directory is under `simforge-output/` and also contains `manifest.json`, with artifact paths, sizes, and BLAKE3 digests. The CLI defaults to one GLB at seed `0`.

## Common tasks

### Generate and check assets

To generate two terrain variants, choose an output root and a starting seed.

```sh
cargo run --locked -p simforge -- generate crates/simforge/examples/terrain.json --out terrain-output --seed 7 --count 2
```

To verify a variant, replace `DIRECTORY` below with its printed `directory` value. You can also pass the path to its `manifest.json`.

```sh
cargo run --locked -p simforge -- verify DIRECTORY --format glb
```

`verify` checks paths, sizes, digests, and formats against the manifest. Repeated `--format` options require exact coverage. `--max-bytes` bounds total artifact size (default 4 GiB). Keep files stable during verification. Producer authenticity and format semantics require separate checks.

Useful built-in recipes: [cube](crates/simforge/examples/cube.json), [terrain](crates/simforge/examples/terrain.json), and [primitives](crates/simforge/examples/primitives.json). The primitive example uses closed, centered Z-axis cylinders and cones. Their radius and depth must be finite and positive, with at least 3 segments. Extreme finite dimensions can still fail in a backend.

### Verify and analyze

```sh
cargo run --locked -p simforge -- validate crates/simforge/examples/cube.json
cargo run --locked -p simforge -- analyze crates/simforge/examples/cube.json --seed 7
cargo run --locked -p simforge -- quality crates/simforge/examples/primitives.json
cargo run --locked -p simforge -- mesh-quality mesh.json
```

`inspect` prints normalized recipe or manifest JSON. `analyze` evaluates native geometry without exporting. `quality` adds per-object topology and surface diagnostics. `mesh-quality` accepts a raw mesh. Topology uses vertex indices and skips degenerate triangles, as does surface area. Signed volume requires a nonempty, closed, consistently oriented edge-manifold mesh with no degenerate triangles. Unrepresentable area or volume is `null`.

### Primitive and batch workflows

Run the [example batch](crates/simforge/examples/batch.json) to generate assets at explicit seeds.

```sh
cargo run --locked -p simforge -- batch crates/simforge/examples/batch.json --out batch-output --format glb
```

Jobs run sequentially and return in input order. A later failure can leave earlier outputs published. The input limit is 8 MiB for a batch and 1 MiB for a recipe or mesh.

### Output formats

| Native format | Data it carries |
| --- | --- |
| GLB or glTF | Meshes, optional normals and UVs, and basic PBR materials |
| OBJ + MTL | Meshes, color, opacity, and roughness-derived shininess |
| STL | Triangles and face normals |
| PLY | Positions and faces |
| SDF bundle | Static model plus a GLB carrying the PBR materials |

Pass `--format` for each desired format. Keep sidecar files together. The Blender backend also supports `.blend`, Alembic, FBX, and USD variants.

## Asset catalogs

Catalogs (schema 1) hold recipe templates with typed, bounded parameters. The [Foundry catalog](catalogs/foundry/catalog.json) contains 19 CC0-1.0 assets from simforge-foundry 0.3.1, with their legacy names, defaults, and BLAKE3-pinned node groups.

```sh
cargo run --locked -p simforge -- catalog list catalogs/foundry/catalog.json
cargo run --locked -p simforge -- catalog recipe catalogs/foundry/catalog.json moon_rock --set 'scale=[0.2,0.2,0.1]'
```

Use `catalog show` to inspect an asset. `--params FILE` reads parameter JSON. Each `--set NAME=JSON` overrides a value. Unknown, mistyped, or out-of-range values fail validation. Listing and instantiation work with the native CLI. To generate Foundry assets, see [Blender backend](#blender-backend). The pack restores Blender 4.5.8 node behavior and retains legacy parameter values. Most assets match legacy geometry. Blender 5.x changed the Voronoi hash, so Voronoi assets match in distribution across seeds.

`simforge hash FILE...` prints BLAKE3 hashes for resource pinning. `simforge clean <out>` lists engine-owned outputs. Adding `--yes` removes the listed entries.

## Browser demo

The demo runs the native Rust evaluator and GLB encoder as WebAssembly in a browser worker. Choose from seven presets, preview nearby seeds, edit geometry and materials, or open the recipe graph and topology reports. The same recipe and seed repeat within a build and platform. Use tolerances when comparing floating-point results across platforms.

Arrow keys orbit, `+` and `-` zoom, and `Home` fits the model. Recipe and GLB downloads always match the last successful generation. A share link preserves preset controls. Download the JSON to share a custom recipe.

Browser limits are 256 KiB of input, 128 nodes, 1,024 edges and graph depth 32. Output is capped at 16 objects, 32,000 vertices, 64,000 triangles and a 16 MiB GLB.

### Hosting a built demo

Serve the complete `web/dist/` directory from one origin, including its worker, `demo-kit/`, fonts and WASM. A nested path works. Set the `.wasm` content type to `application/wasm`. Standard same-origin hosting suffices. Include `THIRD-PARTY-NOTICES.txt`, `THIRD-PARTY-NOTICES-npm.md`, and `fonts/OFL-Inter.txt` in the deployment.

## Blender backend

The optional backend adds linked node resources, ordered modifiers, materials, CPU texture baking, and Blender formats. It requires access to the unpublished [BLR](https://github.com/AndrejOrsula/blr) source at `../blr` and the pinned Blender 5.2.2 runtime. Inside that runtime, this command builds the worker-enabled CLI and generates a Foundry asset.

```sh
cargo run --locked --manifest-path crates/simforge_blender/Cargo.toml --bin simforge -- catalog generate catalogs/foundry/catalog.json moon_rock --format usdz
```

The CLI runs Blender in an isolated worker. Each request has a 1200-second default timeout, with startup counted against the first request. Raise `--worker-timeout` for long CPU bakes. `--max-artifact-bytes` defaults to 4 GiB and also bounds the bake-buffer estimate. Blender's peak memory can be several times larger.

## Interfaces

`crates/simforge` is the Rust facade and CLI. The other portable crates own graphs, shared contracts, export, native evaluation, the generation engine, and agent APIs. Blender, Python, and WebAssembly each have a separate workspace and lockfile. The Python package lives in `crates/simforge_py/python/`.

### Python

Install from the repository root with Python 3.10 or newer and Rust. The `test` extra includes pytest for the development commands below.

```sh
python3 -m venv .venv
.venv/bin/python -m pip install '.[test]'
```

Generate and verify a GLB from the repository root.

```python
import json
from pathlib import Path
import simforge

recipe = json.loads(Path("crates/simforge/examples/cube.json").read_text())
records = simforge.generate(recipe, "output", formats=["glb"])
simforge.verify_artifacts(records[0]["directory"], formats=["glb"])
```

`validate_recipe` and `evaluate_graph` work on recipe and graph input. `analyze_recipe`, `mesh_quality`, and `analyze_recipe_quality` report geometry or topology. `generate_batch` accepts the CLI batch schema. Long-running calls accept a shared `CancellationToken`. `load_catalog`, `catalog_assets`, and `catalog_recipe` read catalogs and instantiate recipes. For Blender, `simforge.blender` finds the CLI through `executable`, `SIMFORGE_EXECUTABLE`, or `PATH`, in that order. Use `generate_catalog_asset(..., bake=False)` to skip texture baking.

### Rust

The Rust API uses versioned recipes. Migrating from the legacy Python package requires adapting existing code. Use constructors for extensible records. For example, the native cube can also be described in Rust.

```rust
use simforge::AssetRecipe;

let recipe = AssetRecipe::cube("cube", [1.0; 3]);
```

`OutputFormat` provides `FromStr`, `Display`, `as_str()` and `ALL`. Invalid names return `ParseOutputFormatError`. Extensible enums use `#[non_exhaustive]` and require a fallback in external matches. `GenerateOptions`, `BatchOptions`, and `VerifyOptions` support `..Default::default()`. Blender setup offers `BlenderGenerator::try_new()` and its compatibility alias `new()`. The [graph episode example](crates/simforge/examples/graph_episode.rs) shows the agent API.

## Development

`rust-toolchain.toml` pins Rust 1.99.1. The minimum supported Rust version is 1.92. From the repository root, run the portable checks and verify packaging.

```sh
bash scripts/check.sh
cargo package --workspace --locked
```

The full gate covers formatting, dependency policy, Rust tests and docs, Clippy, catalog checks, and dependency audits. It needs Python 3 (plus `tomli` on Python 3.10) and [cargo-deny](https://github.com/EmbarkStudios/cargo-deny). For just the Rust tests, run `cargo test --workspace --locked`.

After installing the Python package, run its tests from the repository root.

```sh
.venv/bin/python -m pytest crates/simforge_py/tests
```

For a Python release, build the wheel from its source archive and inspect both. Maturin checks the platform tag for PyPI compatibility.

```sh
.venv/bin/python -m pip install build
MATURIN_PEP517_ARGS='--locked --compatibility pypi' .venv/bin/python -m build
.venv/bin/python scripts/check_python_package.py dist/*.whl dist/*.tar.gz
```

### Web demo

Run the adapter tests with `cargo test --locked --manifest-path crates/simforge_web/Cargo.toml`. To build the demo, use Node.js 22.12 or newer and the pinned wasm-bindgen CLI.

```sh
cd web
rustup target add wasm32-unknown-unknown
cargo install --locked --version 0.2.126 wasm-bindgen-cli
npm ci --ignore-scripts
npm run build
npm run test:unit
npm run test:browser
npm run dev
```

The build writes the static site to `web/dist/`. Set `CHROME_BIN` to the Chrome or Chromium executable if the browser test cannot locate it.

## License

Dual licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
