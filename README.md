# SimForge

SimForge generates procedural assets from versioned JSON recipes. Native Rust generation produces portable meshes; an optional isolated Blender worker adds linked resources, ordered modifiers, materials and CPU texture baking.

The Rust API defines a bounded recipe/graph contract. It is not a drop-in replacement for the earlier Python package. Build, test and packaging commands are under [Development](#development).

All ten Rust packages live under `crates/`, with each crate's source, tests and any examples kept together. Root workspace configuration, Python packaging metadata, scripts, CI and documentation stay at the repository root. The standalone Python extension and browser WASM adapter live outside the root Cargo workspace, each with its own Cargo manifest; Python sources live in `crates/simforge_py/`.

## Quick start

Install Rust through rustup; `rust-toolchain.toml` selects the pinned toolchain (1.99.1; the crates' minimum supported Rust is 1.92). The root workspace builds on its own. Only the optional Blender backend in `crates/simforge_blender` needs [BLR](#blender-backend) at `../blr`. From the repository root:

```sh
cargo run --locked -p simforge -- validate crates/simforge/examples/cube.json
cargo run --locked -p simforge -- generate crates/simforge/examples/cube.json --out output --seed 7 --count 2 --format glb
cargo run --locked -p simforge -- inspect crates/simforge/examples/cube.json
```

The CLI defaults to GLB and seed `0`. Each returned variant has an output directory and `manifest.json`; use returned paths rather than constructing cache paths. [Cube](crates/simforge/examples/cube.json), [terrain](crates/simforge/examples/terrain.json) and the [native graph episode](crates/simforge/examples/graph_episode.rs) are working examples.

## Verify and analyze

`verify` checks a generated directory or its `manifest.json` against the manifest's artifact paths, lengths and BLAKE3 digests. Pass the directory reported by `generate`; a regular manifest file also works:

```sh
cargo run --locked -p simforge -- verify path/to/returned/directory --format glb
cargo run --locked -p simforge -- verify path/to/returned/directory/manifest.json
```

Repeated `--format` options require exact format coverage. Without them, verification checks only formats listed in the manifest against the generator's advertised capabilities. `--max-bytes` sets the aggregate artifact-size bound (default 4 GiB). The JSON report describes integrity relative to manifest claims; it does not authenticate the producer, validate format semantics, or provide a filesystem snapshot. Keep artifacts stable while verification runs.

`analyze` evaluates native recipe geometry and reports its canonical recipe hash, generator, seed and geometry metrics without exporting files. It uses the native backend and rejects recipes requiring another generator or unsupported extensions:

```sh
cargo run --locked -p simforge -- analyze crates/simforge/examples/cube.json --seed 7
```

`quality` returns the same analysis identity and geometry metrics plus topology and surface diagnostics for each object. `mesh-quality` accepts a raw mesh JSON document, so it can diagnose structurally valid meshes that native recipe generation would reject for degenerate geometry:

```sh
cargo run --locked -p simforge -- quality crates/simforge/examples/primitives.json --seed 7
cargo run --locked -p simforge -- mesh-quality mesh.json
```

Quality topology follows vertex indices; coincident positions are not welded. Boundary, nonmanifold, winding and degenerate-face counts are diagnostics. Signed volume is algebraic and is present only for a nonempty closed, consistently oriented edge-manifold mesh without degenerate triangles. Surface area and volume are `null` when the result cannot be represented as a finite `f64`.

## Primitive and batch workflows

Graph v1 includes `Cylinder` and `Cone` operations. Both take positive finite `radius` and `depth` plus `segments >= 3`; they are closed and centered on the right-handed Z-up axis. A cone has a bottom rim with the requested radius and an apex at the top. Graph validation accepts finite positive `f64` dimensions, but extremely small or large values can still cause a backend error when intermediate geometry is not representable. Generation is not guaranteed for every positive finite `f64` dimension.

The [primitive recipe](crates/simforge/examples/primitives.json) combines an offset cylinder and cone. Generate or inspect its native geometry with:

```sh
cargo run --locked -p simforge -- validate crates/simforge/examples/primitives.json
cargo run --locked -p simforge -- generate crates/simforge/examples/primitives.json --out primitive-output --format glb
```

`batch` reads schema-versioned JSON containing an ordered list of embedded recipe/seed jobs. [The batch example](crates/simforge/examples/batch.json) runs the same recipe at explicit seeds, including a repeated job that can reuse the cache:

```sh
cargo run --locked -p simforge -- batch crates/simforge/examples/batch.json --out batch-output --format glb
```

The CLI accepts batch documents up to 8 MiB; recipe and raw-mesh files remain capped at 1 MiB. Jobs run sequentially and return results in input order. A failure or cancellation in a later job can leave earlier job outputs published.

## Asset catalogs

An asset catalog (schema 1) names recipe templates with typed, bounded parameters. The [foundry pack](catalogs/foundry/catalog.json) carries the 19 simforge-foundry 0.3.1 assets (CC0-1.0) under their legacy names, parameters and defaults, with node groups in BLAKE3-pinned blends. Listing, showing and instantiating work in any build:

```sh
cargo run --locked -p simforge -- catalog list catalogs/foundry/catalog.json
cargo run --locked -p simforge -- catalog show catalogs/foundry/catalog.json moon_rock
cargo run --locked -p simforge -- catalog recipe catalogs/foundry/catalog.json moon_rock --set 'scale=[0.2,0.2,0.1]' --set base_color_resolution=1024
```

`--params FILE` supplies a JSON object of values, and each `--set NAME=JSON` overrides one of them; unknown, mistyped or out-of-range values are rejected. Foundry recipes use the Blender generator, so `catalog generate` (which takes the `generate` options) needs the Blender-enabled build running inside the pinned Blender runtime (see [Blender backend](#blender-backend)):

```sh
cargo run --locked --manifest-path crates/simforge_blender/Cargo.toml --bin simforge -- catalog generate catalogs/foundry/catalog.json moon_rock --out output --seed 7 --count 8 --format usdz
```

Foundry models bake their textures on the CPU; the `<map>_resolution` parameters set each map's size, and `--max-artifact-bytes` (default 4 GiB) bounds both the artifacts and the bake buffer estimate. Each Blender worker request (the generator's descriptor lookup, one dependency discovery or one variant; worker startup counts against the first) must produce its response within `--worker-timeout` seconds (default 1200), counted from the moment the request is handed to the worker; an 8192-pixel bake on a few CPUs takes longer, so raise it for full-resolution maps. Generated assets reproduce the legacy parameter values and, for most assets, legacy's geometry for the same seed. The pack restores the Blender 4.5.8 node behaviors that legacy relied on and 5.2.2 changed. The Voronoi-based assets (asteroid, rocks, surfaces) still differ per sample and match legacy only in distribution, because 5.x changed the Voronoi hash.

`simforge clean <out>` lists the engine-owned entries of an output root with their sizes, and `--yes` removes them; other files and symlinks stay. `simforge hash FILE...` prints BLAKE3 digests for pinning `blender:operations` resources.

## Interfaces

| Crate | Public role |
| --- | --- |
| `crates/simforge` | CLI and Rust facade for validation, inspection, examples, generation, delivered-artifact verification, native recipe analysis, quality reports, generation batches, asset catalogs and output-root cleanup. |
| `crates/simforge_graph`, `crates/simforge_core` | Portable graph operations and shared recipe, mesh, generator and limit contracts. |
| `crates/simforge_format`, `crates/simforge_native`, `crates/simforge_engine`, `crates/simforge_agent` | Export, native evaluation, bounded cache/publication, and proposal/evaluator interfaces. |
| `crates/simforge_blender` | Optional Blender backend with its own Cargo workspace and lockfile; it builds the Blender-capable `simforge` binary, which runs Blender in a child worker. Needs [BLR](#blender-backend) at `../blr`; not published to crates.io. |
| `crates/simforge_py` | Separate native-only Python extension with its own Cargo workspace and lockfile; Python sources are under `crates/simforge_py/python/`. |
| `crates/simforge_web`, `web/` | Unpublished WebAssembly adapter and the static browser demo. |

Native generation does not invoke Python or Blender. The direct Rust Blender adapter stays on its owning thread.

Rust callers can parse canonical lowercase format names with `FromStr`. `OutputFormat` also provides `ALL`, `as_str()` and `Display`; unsupported names return `ParseOutputFormatError`:

```rust
use simforge::OutputFormat;

fn parse_format(name: &str) -> Result<OutputFormat, simforge::ParseOutputFormatError> {
    name.parse()
}
```

Extensible public enums and records use `#[non_exhaustive]`. Existing enum variants remain constructible, but downstream exhaustive matches need a fallback arm. For records, external struct literals—including `..Default::default()`—are no longer available; use the type's constructor, then assign public fields when needed. Option structs such as `GenerateOptions`, `BatchOptions` and `VerifyOptions` retain `Default` and struct-update syntax. These annotations do not change JSON fields or schema versions. They do affect downstream Rust source that uses exhaustive matches or record literals.

For example, build a recipe with constructors and customize its public metadata afterward:

```rust
use simforge::graph::Graph;
use simforge::{AssetKind, AssetRecipe, GeometrySource, ObjectSpec};

let mut recipe = AssetRecipe::new(
    "box",
    AssetKind::Model,
    "native",
    vec![ObjectSpec::new(
        "body",
        GeometrySource::Graph {
            graph: Graph::cube([1.0; 3]),
        },
    )],
);
recipe.metadata.insert("purpose".into(), "example".into());
```

Fallible Blender setup is available as `BlenderGenerator::try_new()`. The existing `BlenderGenerator::new()` remains as a compatibility alias and returns the same `Result`.

The standalone Python package exposes native recipe validation, capabilities, graph evaluation, generation, artifact verification, recipe analysis and the quality/batch workflows. `verify_artifacts(path, formats=None, max_bytes=4294967296)` accepts an output directory or manifest; a supplied `formats` list requires exact coverage. `analyze_recipe(recipe, seed=0)` reports native geometry metrics without writing artifacts. `mesh_quality(mesh)` and `analyze_recipe_quality(recipe, seed=0)` return typed index-based diagnostics. `generate_batch(batch, output_dir, formats=None, use_cache=True)` accepts the schema used by the CLI. These functions return typed dictionaries and use the package's existing error subclasses. Long-running calls accept an optional keyword-only `CancellationToken`; it is cloneable and shared, and `cancel()` requests cooperative cancellation. Build and install it into a virtual environment with `python -m pip install .` from the repository root (Python 3.10 or newer and the Rust toolchain are required); it has its own Cargo workspace and lockfile.

```python
import json
from pathlib import Path
import simforge

recipe = json.loads(Path("crates/simforge/examples/cube.json").read_text())
simforge.validate_recipe(recipe)
results = simforge.generate(recipe, "output", seed=7, count=2, formats=["glb"])
verification = simforge.verify_artifacts(results[0]["directory"], formats=["glb"])
analysis = simforge.analyze_recipe(recipe, seed=7)
quality = simforge.analyze_recipe_quality(recipe, seed=7)
batch = json.loads(Path("crates/simforge/examples/batch.json").read_text())
token = simforge.CancellationToken()
batch_results = simforge.generate_batch(
    batch, "batch-output", formats=["glb"], cancellation=token
)
```

`load_catalog(path)`, `catalog_assets(path)` and `catalog_recipe(path, asset, params=None)` read catalogs and instantiate recipes natively. The stdlib-only `simforge.blender` module drives a Blender-capable CLI (an explicit `executable`, then `SIMFORGE_EXECUTABLE`, then `PATH`): `generate` and `generate_catalog_asset` return the CLI's JSON records, and `without_bake` (or `bake=False`) skips texture baking.

```python
from simforge import blender

records = blender.generate_catalog_asset(
    "catalogs/foundry/catalog.json", "moon_rock", {"scale": [0.2, 0.2, 0.1]},
    "output", seed=7, count=8, formats=["usdz"],
)
```

## Browser demo

Open the [live SimForge demo](https://andrejorsula.github.io/simforge-demo/).

The standalone web demo ([build and test commands](#web-demo)) runs the native Rust recipe evaluator and GLB encoder as WebAssembly in a worker. It offers seven presets (weathered rock, asteroid, boulder field, a multi-material planetary rover, terrain, signal tower and primitives), recipe editing, a diagram of the recipe's operation graph, seed and geometry/material controls with live regeneration and timing, thumbnails of the next six seeds to pick from, an environment-lit preview with shadows and turntable spin, topology reports, and recipe/GLB downloads. Generation runs in the browser, with no API, server-side generation or Blender/BLR service. Input is capped at 256 KiB, graphs at 128 nodes, 1,024 edges and depth 32, output at 16 objects, 32,000 vertices, 64,000 triangles and a 16 MiB GLB.

The canvas supports arrow keys to orbit, `+`/`-` to zoom and `Home` to fit. Recipe downloads match the most recent successful GLB; editing the recipe or controls leaves that result available until another generation succeeds. Selecting a preset returns to its generated recipe. Share links preserve preset controls; download custom recipe JSON to share it, since it is not embedded in a URL.

Reuse a downloaded recipe with the CLI's `validate` and `generate` commands using the same seed. Runs are deterministic within a build and platform; compare floating-point results across platforms with tolerances, not byte equality. Topology diagnostics use triangle vertex indices and do not weld coincident positions. Degenerate triangles are excluded from topology and area; signed volume requires a closed, consistently oriented manifold without degenerate faces.

The built `web/dist/` directory is a static artifact that can be served at a nested URL path. Serve its scripts, worker and WASM files from the same origin, with `.wasm` served as `application/wasm`; cross-origin isolation headers are not required. The demo vendors byte-identical `theme.js` and `tokens.css` from portfolio demo kit v1. Keep them with the app and same-origin for the embedded theme contract. The app selects a separate font face using relative `./fonts/Inter4.woff2`. Deploy the complete directory, including `THIRD-PARTY-NOTICES.txt` for SimForge and its Rust dependencies, `THIRD-PARTY-NOTICES-npm.md` for bundled JavaScript dependencies, and `fonts/OFL-Inter.txt` for Inter.

Native delivery formats: OBJ/MTL, STL, PLY, glTF, GLB and static SDF bundles. Blender adds its native project format, Alembic, FBX and USD variants. Formats keep different information: STL holds triangles and face normals, PLY positions and faces, OBJ/MTL color, opacity and roughness-derived shininess without metallic PBR, glTF/GLB optional normals, UVs and basic PBR, and the SDF bundle is static, with its PBR materials only in the bundled GLB.

## Blender backend

`crates/simforge_blender` adds the `blender` generator: linked node-group resources, ordered modifiers, materials, CPU texture baking and the Blender export formats. It depends on [BLR](https://github.com/AndrejOrsula/blr), a Rust interface for Blender, through a path dependency on `../blr`. BLR's source is not yet published, so this backend cannot be built from this repository alone; the portable crates, the CLI, the Python package and the web demo do not need it. With BLR checked out next to this repository and its Blender 5.2.2 runtime available:

```sh
cargo build --locked --manifest-path crates/simforge_blender/Cargo.toml --bin simforge
```

The resulting `simforge` binary accepts every portable command and runs Blender in an isolated child worker per generator.

## Development

`cargo test --workspace --locked` runs the portable test suite. `scripts/check.sh` is the full portable gate: formatting, the advisory-exception guard and its tests, the foundry catalog tests, Rust tests, doctests, docs, Clippy with `-D warnings`, and `cargo deny` on the root and Python locks. It needs Python 3 (with `tomli` on Python 3.10) and [cargo-deny](https://github.com/EmbarkStudios/cargo-deny). `cargo deny` alone cannot bound the one advisory exception to its exact dependency path, so run `python3 -B scripts/check_dependency_exceptions.py` before any `cargo deny` audit.

```sh
bash scripts/check.sh
cargo package --workspace --locked
```

Python package, from the repository root:

```sh
python3 -m venv .venv
.venv/bin/python -m pip install '.[test]'
.venv/bin/python -m pytest crates/simforge_py/tests
```

To check the Python release archives, run the following in the same checkout. The default build creates an sdist and builds the wheel from that sdist. Maturin checks the wheel's platform tag for PyPI compatibility. On Linux, the resulting manylinux or musllinux tag records the libc baseline. Public CI also installs the inspected wheel in a fresh environment and runs the package tests from outside the checkout.

```sh
.venv/bin/python -m pip install build
MATURIN_PEP517_ARGS='--locked --compatibility pypi' .venv/bin/python -m build
.venv/bin/python scripts/check_python_package.py dist/*.whl dist/*.tar.gz
```

### Web demo

The demo needs the `wasm32-unknown-unknown` target, the exact `wasm-bindgen` CLI 0.2.126 on `PATH`, and Node.js 22.12 or newer. From `web/`:

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked --version 0.2.126 wasm-bindgen-cli
npm ci --ignore-scripts
npm run build
npm run test:unit
CHROME_BIN=/path/to/chrome npm run test:browser
npm run dev
```

`npm run build` compiles the release WASM adapter, type-checks and writes the static site to `web/dist/`. The browser test drives headless Chrome or Chromium on software rendering against the built site. Adapter tests and lint run from the repository root with `cargo test --manifest-path crates/simforge_web/Cargo.toml --locked` and the matching `cargo clippy`.

## License

Dual licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
