# SimForge

SimForge generates procedural assets from versioned JSON recipes. Native Rust generation produces portable meshes; an optional isolated Blender worker adds linked resources, ordered modifiers, materials and CPU texture baking.

The Rust API defines a bounded recipe/graph contract. It is not a drop-in replacement for the earlier Python package.

## Quick start

Use the pinned Rust toolchain and a sibling BLR checkout at `../blr`; workspace resolution requires that local dependency even for native commands. From the repository root:

```sh
cargo run --locked -p simforge -- validate simforge/examples/cube.json
cargo run --locked -p simforge -- generate simforge/examples/cube.json --out output --seed 7 --count 2 --format glb
cargo run --locked -p simforge -- inspect simforge/examples/cube.json
```

The CLI defaults to GLB and seed `0`. Each returned variant has an output directory and `manifest.json`; use returned paths rather than constructing cache paths. [Cube](simforge/examples/cube.json), [terrain](simforge/examples/terrain.json) and the [native graph episode](simforge/examples/graph_episode.rs) are working examples.

## Interfaces

| Crate | Public role |
| --- | --- |
| `simforge` | CLI and Rust facade for validation, inspection, examples and generation. |
| `simforge_graph`, `simforge_core` | Portable graph operations and shared recipe, mesh, generator and limit contracts. |
| `simforge_format`, `simforge_native`, `simforge_engine`, `simforge_agent` | Export, native evaluation, bounded cache/publication, and proposal/evaluator interfaces. |
| `simforge_blender` | Optional Blender backend; the CLI runs it through a child worker. |
| `simforge_py` | Separate native-only Python extension with its own Cargo workspace and lockfile. |

Native generation does not invoke Python or Blender. The direct Rust Blender adapter stays on its owning thread.

The standalone Python package exposes native recipe validation, capabilities, graph evaluation and generation. Build it with `python3 -m pip install .`. It has its own Cargo workspace and lockfile.

```python
import json
from pathlib import Path
import simforge

recipe = json.loads(Path("simforge/examples/cube.json").read_text())
simforge.validate_recipe(recipe)
results = simforge.generate(recipe, "output", seed=7, count=2, formats=["glb"])
```

Native delivery formats: OBJ/MTL, STL, PLY, glTF, GLB and static SDF bundles. Blender adds its native project format, Alembic, FBX and USD variants.

## License

Dual licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
