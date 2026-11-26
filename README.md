# SimForge

Generate 3D models from JSON recipes. [Browser demo](https://andrejorsula.github.io/simforge-demo/).

<p align="center">
  <a href="https://andrejorsula.github.io/projects/simforge/#live-demo" title="Foundry models generated with SimForge">
    <img src="https://raw.githubusercontent.com/AndrejOrsula/simforge/main/.github/media/simforge.svg" width="720" alt="Six Foundry catalog models cycling through seeds 0 to 2: cubesat, moon_rock, asteroid, scoop_random, moon_surface and mars_surface.">
  </a>
</p>

## Quick start

```sh
cargo install --locked --path crates/simforge
simforge example cube > cube.json
simforge generate cube.json
```

`simforge --help` lists the other commands. `python -m pip install .` installs the Python bindings.

## Foundry

`catalogs/foundry` has 19 CC0 assets, including the models above. They need the Blender backend, with `bpy==5.3.0` and [BLR](https://github.com/AndrejOrsula/blr) 0.2.0:

```sh
cargo run --locked --manifest-path crates/simforge_blender/Cargo.toml --bin simforge -- catalog generate catalogs/foundry/catalog.json moon_rock --format usdz
```

`moon_surface` and `mars_surface` can outlast the default 20-minute worker timeout; raise it with `--worker-timeout <seconds>`.
