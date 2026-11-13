//! Bounded adapter between browser recipe JSON and `SimForge`'s native evaluator.
//!
//! Protocol: pass a recipe JSON string (at most 256 KiB) and an exact base-10
//! `u64` seed string without leading zeros. The adapter applies demo limits (128 graph nodes, 1,024
//! graph edges, depth 32, 16 objects, 32,000 vertices, 64,000 triangles, and a
//! 16 MiB GLB), evaluates once, and returns a fixed schema-1 JSON report plus
//! the actual native GLB bytes. It accepts only the native generator and the
//! recipe forms supported by native evaluation. The WebAssembly `generate`
//! export is a thin string/error conversion over [`generate_asset`].

use serde::Serialize;
use simforge_core::{AssetRecipe, GenerationLimits, GeometryStats, Scene, Seed};
use simforge_format::{self, ExportOptions};
use simforge_native::{self, MeshQuality};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

const MAX_RECIPE_BYTES: usize = 256 * 1024;
const MAX_GLB_BYTES: u64 = 16 * 1024 * 1024;

/// Fixed JSON report contract returned with each generated asset.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Serialize)]
struct AssetReport {
    #[cfg_attr(test, ts(type = "1"))]
    schema_version: u32,
    recipe_hash: String,
    seed: String,
    scene: Scene,
    stats: GeometryStats,
    quality: Vec<ObjectQualityReport>,
}

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Serialize)]
struct ObjectQualityReport {
    object_name: String,
    metrics: MeshQuality,
}

/// Generated report and encoded GLB held by the host or transferred to JS.
#[wasm_bindgen]
#[derive(Debug)]
#[must_use]
pub struct GeneratedAsset {
    report_json: String,
    glb_bytes: Vec<u8>,
}

impl GeneratedAsset {
    /// Return the fixed schema-1 report as JSON.
    #[must_use]
    pub fn report_json(&self) -> String {
        self.report_json.clone()
    }

    /// Return a copy of the encoded GLB bytes.
    #[must_use]
    pub fn glb_bytes(&self) -> Vec<u8> {
        self.glb_bytes.clone()
    }
}

#[wasm_bindgen]
impl GeneratedAsset {
    /// Return the fixed schema-1 report as JSON.
    #[wasm_bindgen(js_name = report_json)]
    #[must_use]
    pub fn wasm_report_json(&self) -> String {
        self.report_json()
    }

    /// Copy the encoded GLB bytes into a JavaScript `Uint8Array`.
    #[wasm_bindgen(js_name = glb_bytes)]
    #[must_use]
    pub fn wasm_glb_bytes(&self) -> Vec<u8> {
        self.glb_bytes()
    }
}

/// Evaluate one bounded native recipe and produce its report and actual GLB.
///
/// The seed must contain only ASCII decimal digits, have no leading zero unless
/// it is `0`, and fit in `u64`, matching the browser's `^(0|[1-9][0-9]*)$`
/// grammar; parsing never passes through a JavaScript number. Input and geometry limits apply
/// before or during native evaluation. Errors retain the native diagnostic.
///
/// # Errors
///
/// Returns an error when the input or seed is malformed, the recipe requires
/// unsupported behavior, native validation or evaluation fails, quality
/// analysis fails, or report/GLB encoding exceeds its bounds.
pub fn generate_asset(recipe_json: &str, seed: &str) -> Result<GeneratedAsset, String> {
    if recipe_json.len() > MAX_RECIPE_BYTES {
        return Err(format!(
            "recipe JSON is {} bytes; limit is {MAX_RECIPE_BYTES}",
            recipe_json.len()
        ));
    }
    let seed = parse_seed(seed)?;
    let recipe: AssetRecipe = serde_json::from_str(recipe_json)
        .map_err(|error| format!("invalid recipe JSON: {error}"))?;
    let report = build_report(&recipe, seed).map_err(|error| error.to_string())?;
    let glb_bytes = simforge_format::encode_glb(
        &report.scene,
        &ExportOptions {
            max_bytes: MAX_GLB_BYTES,
            ..ExportOptions::default()
        },
    )
    .map_err(|error| error.to_string())?;
    let report_json = serde_json::to_string(&report)
        .map_err(|error| format!("could not serialize generation report: {error}"))?;
    Ok(GeneratedAsset {
        report_json,
        glb_bytes,
    })
}

/// Evaluates the recipe once under the demo limits, so the report and the GLB share a
/// scene. Native evaluation validates backend, extensions, imports, graph and all
/// recipe and scene limits.
fn build_report(recipe: &AssetRecipe, seed: u64) -> simforge_core::Result<AssetReport> {
    let limits = demo_limits();
    let scene = simforge_native::evaluate(recipe, Seed(seed), &limits)?;
    let stats = scene.validate()?;
    let quality = scene
        .objects
        .iter()
        .map(|object| {
            Ok(ObjectQualityReport {
                object_name: object.name.clone(),
                metrics: simforge_native::mesh_quality(&object.mesh, &limits)?,
            })
        })
        .collect::<simforge_core::Result<Vec<_>>>()?;
    Ok(AssetReport {
        schema_version: 1,
        recipe_hash: recipe.canonical_hash()?,
        seed: seed.to_string(),
        scene,
        stats,
        quality,
    })
}

/// WebAssembly entry point; maps native error strings to JavaScript errors.
///
/// # Errors
///
/// Returns a JavaScript error containing the native diagnostic when
/// [`generate_asset`] rejects the input or cannot produce the report and GLB.
#[wasm_bindgen]
pub fn generate(recipe_json: &str, seed: &str) -> Result<GeneratedAsset, JsValue> {
    generate_asset(recipe_json, seed).map_err(|error| JsValue::from_str(&error))
}

fn parse_seed(seed: &str) -> Result<u64, String> {
    if seed.len() > 20 {
        return Err("seed is outside the u64 range".into());
    }
    if seed.is_empty()
        || !seed.bytes().all(|byte| byte.is_ascii_digit())
        || (seed.len() > 1 && seed.starts_with('0'))
    {
        return Err("seed must be an unsigned decimal string".into());
    }
    seed.parse::<u64>()
        .map_err(|_| "seed is outside the u64 range".into())
}

fn demo_limits() -> GenerationLimits {
    let mut limits = GenerationLimits::default();
    limits.graph.max_nodes = 128;
    limits.graph.max_edges = 1_024;
    limits.graph.max_depth = 32;
    limits.graph.max_vertices = 32_000;
    limits.graph.max_triangles = 64_000;
    limits.max_objects = 16;
    limits.max_vertices = 32_000;
    limits.max_triangles = 64_000;
    limits.max_artifact_bytes = MAX_GLB_BYTES;
    limits
}

#[cfg(test)]
mod tests {
    use std::{env, fs};

    use serde_json::Value;

    use super::generate_asset;

    const CUBE: &str = include_str!("../../simforge/examples/cube.json");

    fn expect_error(result: Result<super::GeneratedAsset, String>) -> String {
        assert!(result.is_err(), "expected generation to fail");
        if let Err(error) = result {
            error
        } else {
            String::new()
        }
    }

    /// TypeScript module that `typescript_limits_match_the_adapter` generates for the web demo.
    const LIMITS_TS: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../web/src/limits.generated.ts"
    );

    /// TypeScript module that `typescript_reports_match_the_adapter` generates for the web demo.
    const REPORT_TS: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../web/src/report.generated.ts"
    );

    /// Command that rewrites every generated TypeScript module from the adapter.
    const REGENERATE: &str = "SIMFORGE_WEB_UPDATE_TS=1 cargo test --manifest-path crates/simforge_web/Cargo.toml --locked";

    /// Fails unless `path` holds `expected`, after rewriting it when `SIMFORGE_WEB_UPDATE_TS` is set.
    fn assert_generated(path: &str, expected: &str) {
        if env::var_os("SIMFORGE_WEB_UPDATE_TS").is_some() {
            fs::write(path, expected).expect("generated TypeScript is writable");
        }
        let actual = fs::read_to_string(path).unwrap_or_default();
        assert!(
            actual == expected,
            "{path} differs from the adapter; regenerate it with {REGENERATE}"
        );
    }

    /// Renders the report types `generate` returns, from the Rust types that serialize them.
    fn typescript_reports() -> String {
        use simforge_core::{Bounds, GeometryStats, Material, Mesh, MeshObject, Scene};
        use simforge_native::MeshQuality;
        use ts_rs::{Config, TS};

        let declarations: [fn(&Config) -> String; 9] = [
            Bounds::decl,
            GeometryStats::decl,
            Mesh::decl,
            Material::decl,
            MeshObject::decl,
            Scene::decl,
            MeshQuality::decl,
            super::ObjectQualityReport::decl,
            super::AssetReport::decl,
        ];
        let config = Config::new();
        let mut module = format!(
            "// Generated from the Rust report types by crates/simforge_web/src/lib.rs; do not edit.\n\
             // Regenerate: {REGENERATE}\n"
        );
        module.extend(
            declarations
                .iter()
                .map(|declaration| format!("\nexport {}\n", declaration(&config))),
        );
        module
    }

    /// Renders the demo limits the browser enforces before and after calling the adapter.
    fn typescript_limits() -> String {
        let limits = super::demo_limits();
        let constants = [
            ("MAX_RECIPE_BYTES", super::MAX_RECIPE_BYTES.to_string()),
            ("MAX_GRAPH_NODES", limits.graph.max_nodes.to_string()),
            ("MAX_GRAPH_EDGES", limits.graph.max_edges.to_string()),
            ("MAX_GRAPH_DEPTH", limits.graph.max_depth.to_string()),
            ("MAX_OBJECTS", limits.max_objects.to_string()),
            ("MAX_VERTICES", limits.max_vertices.to_string()),
            ("MAX_TRIANGLES", limits.max_triangles.to_string()),
            ("MAX_GLB_BYTES", limits.max_artifact_bytes.to_string()),
        ];
        let mut module = format!(
            "// Generated from crates/simforge_web/src/lib.rs (`demo_limits`, `MAX_RECIPE_BYTES`); do not edit.\n\
             // Regenerate: {REGENERATE}\n"
        );
        module.extend(
            constants
                .iter()
                .map(|(name, value)| format!("export const {name} = {value};\n")),
        );
        module
    }

    #[test]
    fn typescript_limits_match_the_adapter() {
        assert_generated(LIMITS_TS, &typescript_limits());
    }

    #[test]
    fn typescript_reports_match_the_adapter() {
        assert_generated(REPORT_TS, &typescript_reports());
    }

    #[test]
    fn valid_fixture_returns_fixed_report_and_glb() {
        let generated = generate_asset(CUBE, "7").expect("cube fixture generates");
        let report: Value =
            serde_json::from_str(&generated.report_json()).expect("report is valid JSON");
        assert_eq!(report["schema_version"], 1);
        assert_eq!(report["seed"], "7");
        assert_eq!(report["stats"]["objects"], 1);
        assert_eq!(report["quality"][0]["object_name"], "cube");
        assert_eq!(report["quality"][0]["metrics"]["triangles"], 12);
        let glb = generated.glb_bytes();
        assert_eq!(&glb[..4], b"glTF");
        assert!(glb.len() <= 16 * 1024 * 1024);
    }

    #[test]
    fn same_recipe_and_seed_are_deterministic() {
        let first = generate_asset(CUBE, "18446744073709551615").expect("max u64 seed works");
        let second = generate_asset(CUBE, "18446744073709551615").expect("same seed works");
        assert_eq!(first.report_json(), second.report_json());
        assert_eq!(first.glb_bytes(), second.glb_bytes());
        assert!(expect_error(generate_asset(CUBE, "18446744073709551616")).contains("u64"));
        assert_eq!(
            expect_error(generate_asset(CUBE, &"x".repeat(21))),
            "seed is outside the u64 range"
        );
        assert!(expect_error(generate_asset(CUBE, "-1")).contains("decimal string"));
        assert!(generate_asset(CUBE, "0").is_ok());
        for leading_zero in ["00", "07", "0018446744073709551"] {
            assert!(
                expect_error(generate_asset(CUBE, leading_zero)).contains("decimal string"),
                "{leading_zero} must be rejected like the browser grammar"
            );
        }
    }

    #[test]
    fn malformed_and_unsupported_inputs_preserve_diagnostics() {
        assert!(expect_error(generate_asset("{", "0")).contains("invalid recipe JSON"));
        assert!(expect_error(generate_asset(CUBE, " 1")).contains("decimal string"));
        let mut import: Value = serde_json::from_str(CUBE).expect("fixture parses");
        import["objects"][0]["geometry"] =
            serde_json::json!({"kind":"import", "path":"missing.obj"});
        let import = import.to_string();
        let error = expect_error(generate_asset(&import, "0"));
        assert!(
            error.contains("does not import"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn enforces_input_and_object_limits() {
        let oversized = format!("{}{}", CUBE, " ".repeat(256 * 1024));
        assert!(expect_error(generate_asset(&oversized, "0")).contains("bytes; limit"));

        let mut recipe: Value = serde_json::from_str(CUBE).expect("fixture parses");
        let mut objects = Vec::new();
        for index in 0..17 {
            let mut object = recipe["objects"][0].clone();
            object["name"] = Value::String(format!("object-{index}"));
            objects.push(object);
        }
        recipe["objects"] = Value::Array(objects);
        let error = expect_error(generate_asset(&recipe.to_string(), "0"));
        assert_eq!(
            error,
            "invalid recipe: object count exceeds generation limit"
        );
    }

    #[test]
    fn enforces_graph_depth_limit() {
        let mut recipe: Value = serde_json::from_str(CUBE).expect("fixture parses");
        let graph = &mut recipe["objects"][0]["geometry"]["graph"];
        let nodes = graph["nodes"].as_object_mut().expect("nodes are an object");
        let previous = "n000".to_owned();
        nodes.clear();
        nodes.insert(
            previous.clone(),
            serde_json::json!({"op":"Cube","size":[1.0,1.0,1.0]}),
        );
        let mut prior = previous;
        for index in 1..33 {
            let name = format!("n{index:03}");
            nodes.insert(
                name.clone(),
                serde_json::json!({
                    "op":"Transform", "input":prior,
                    "translation":[0.0,0.0,0.0], "rotation_xyz":[0.0,0.0,0.0], "scale":[1.0,1.0,1.0]
                }),
            );
            prior = name;
        }
        graph["output"] = Value::String(prior);
        let error = expect_error(generate_asset(&recipe.to_string(), "0"));
        assert!(error.contains("graph depth "), "unexpected error: {error}");
    }

    #[test]
    fn enforces_graph_node_and_edge_limits() {
        let mut recipe: Value = serde_json::from_str(CUBE).expect("fixture parses");
        let graph = &mut recipe["objects"][0]["geometry"]["graph"];
        let mut nodes = serde_json::Map::new();
        for index in 0..129 {
            nodes.insert(
                format!("n{index:03}"),
                serde_json::json!({"op":"Cube","size":[1.0,1.0,1.0]}),
            );
        }
        graph["nodes"] = Value::Object(nodes);
        graph["output"] = Value::String("n128".into());
        let error = expect_error(generate_asset(&recipe.to_string(), "0"));
        assert!(
            error.contains("graph has 129 nodes; limit is 128"),
            "unexpected error: {error}"
        );

        let mut recipe: Value = serde_json::from_str(CUBE).expect("fixture parses");
        let graph = &mut recipe["objects"][0]["geometry"]["graph"];
        graph["nodes"] = serde_json::json!({
            "cube": {"op":"Cube","size":[1.0,1.0,1.0]},
            "join": {"op":"Join","inputs":vec!["cube"; 1_025]}
        });
        graph["output"] = Value::String("join".into());
        let error = expect_error(generate_asset(&recipe.to_string(), "0"));
        assert!(
            error.contains("graph has 1025 edges; limit is 1024"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn enforces_generated_geometry_limit() {
        let mut recipe: Value = serde_json::from_str(CUBE).expect("fixture parses");
        recipe["objects"][0]["geometry"]["graph"]["nodes"] = serde_json::json!({
            "grid": { "op":"Grid", "size":[1.0,1.0], "subdivisions":[180,180] }
        });
        recipe["objects"][0]["geometry"]["graph"]["output"] = Value::String("grid".into());
        let error = expect_error(generate_asset(&recipe.to_string(), "0"));
        assert!(
            error.contains("estimated vertex count "),
            "unexpected error: {error}"
        );
    }
}
