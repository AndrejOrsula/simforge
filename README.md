# SimForge

SimForge generates procedural assets from versioned JSON recipes. Native Rust generation produces portable meshes; an optional isolated Blender worker adds linked resources, ordered modifiers, materials and CPU texture baking.

The Rust API defines a bounded recipe/graph contract. It is not a drop-in replacement for the earlier Python package.

All nine Rust packages live under `crates/`, with each crate's source, tests and examples kept together. Root workspace configuration, Python packaging metadata, scripts, CI and documentation stay at the repository root. The standalone Python extension and its Python sources live in `crates/simforge_py/`; it remains outside the root Cargo workspace with its own lockfile.

## Quick start

Use the pinned Rust toolchain and a sibling BLR checkout at `../blr`; workspace resolution requires that local dependency even for native commands. From the repository root:

```sh
cargo run --locked -p simforge -- validate crates/simforge/examples/cube.json
cargo run --locked -p simforge -- generate crates/simforge/examples/cube.json --out output --seed 7 --count 2 --format glb
cargo run --locked -p simforge -- inspect crates/simforge/examples/cube.json
```

The CLI defaults to GLB and seed `0`. Each returned variant has an output directory and `manifest.json`; use returned paths rather than constructing cache paths. [Cube](crates/simforge/examples/cube.json), [terrain](crates/simforge/examples/terrain.json) and the [native graph episode](crates/simforge/examples/graph_episode.rs) are working examples.

## Interfaces

| Crate | Public role |
| --- | --- |
| `crates/simforge` | CLI and Rust facade for validation, inspection, examples and generation. |
| `crates/simforge_graph`, `crates/simforge_core` | Portable graph operations and shared recipe, mesh, generator and limit contracts. |
| `crates/simforge_format`, `crates/simforge_native`, `crates/simforge_engine`, `crates/simforge_agent` | Export, native evaluation, bounded cache/publication, and proposal/evaluator interfaces. |
| `crates/simforge_blender` | Optional Blender backend; the CLI runs it through a child worker. |
| `crates/simforge_py` | Separate native-only Python extension with its own Cargo workspace and lockfile; Python sources are under `crates/simforge_py/python/`. |

Native generation does not invoke Python or Blender. The direct Rust Blender adapter stays on its owning thread.

The standalone Python package exposes native recipe validation, capabilities, graph evaluation and generation. Build it with `python3 -m pip install .`. It has its own Cargo workspace and lockfile.

```python
import json
from pathlib import Path
import simforge

recipe = json.loads(Path("crates/simforge/examples/cube.json").read_text())
simforge.validate_recipe(recipe)
results = simforge.generate(recipe, "output", seed=7, count=2, formats=["glb"])
```

Native delivery formats: OBJ/MTL, STL, PLY, glTF, GLB and static SDF bundles. Blender adds its native project format, Alembic, FBX and USD variants.

## License

Dual licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
