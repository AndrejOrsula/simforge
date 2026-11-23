//! Run native adapter parity checks with `cargo run --example generate -- RECIPE SEED REPORT_JSON [GLB]`.

use std::{env, error, fs, io, process};

use simforge_web::generate_asset;

fn main() {
    if let Err(error) = run() {
        eprintln!("simforge web adapter: {error}");
        process::exit(2);
    }
}

fn run() -> Result<(), Box<dyn error::Error>> {
    let args: Vec<String> = env::args().collect();
    if !(4..=5).contains(&args.len()) {
        return Err("usage: generate RECIPE_PATH SEED REPORT_JSON_PATH [GLB_PATH]".into());
    }
    let recipe = fs::read_to_string(&args[1])?;
    let asset = generate_asset(&recipe, &args[2]).map_err(io::Error::other)?;
    fs::write(&args[3], asset.report_json())?;
    if let Some(glb_path) = args.get(4) {
        fs::write(glb_path, asset.glb_bytes())?;
    }
    Ok(())
}
