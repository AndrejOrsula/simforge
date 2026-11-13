//! Catalog parameter, template and instantiation rules at their boundaries.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use simforge_core::{AssetCatalog, AssetRecipe};

fn catalog_value() -> Value {
    let recipe = serde_json::to_value(AssetRecipe::cube("box", [1.0; 3]))
        .expect("serialize valid catalog recipe");
    json!({
        "schema_version": 1,
        "name": "catalog",
        "version": "1",
        "assets": {
            "box": {
                "kind": "model",
                "randomizable": false,
                "recipe": recipe
            }
        }
    })
}

fn parameter(kind: &str, default: Value) -> Value {
    let mut parameter = json!({"type": kind});
    parameter
        .as_object_mut()
        .expect("parameter fixture is an object")
        .insert("default".into(), default);
    parameter
}

fn parse_catalog(value: &Value) -> Result<AssetCatalog, String> {
    let bytes = serde_json::to_vec(value).expect("serialize catalog fixture");
    AssetCatalog::from_json_slice(&bytes).map_err(|error| error.to_string())
}

#[test]
fn catalog_validation_enforces_header_ids_tags_and_parameter_ids() {
    let mut value = catalog_value();
    value["assets"]["box"]["tags"] = json!(["single"]);
    assert!(
        parse_catalog(&value).is_ok(),
        "a nonempty unique tag must be accepted"
    );

    let mut value = catalog_value();
    value["assets"]["bad-id"] = value["assets"]["box"].clone();
    assert!(
        parse_catalog(&value).is_err(),
        "asset IDs must reject hyphens"
    );

    let mut value = catalog_value();
    value["assets"]["box"]["tags"] = json!(["same", "same"]);
    assert!(parse_catalog(&value).is_err(), "tags must be unique");

    let mut value = catalog_value();
    value["assets"]["box"]["parameters"]["bad-id"] = parameter("integer", json!(1));
    assert!(
        parse_catalog(&value).is_err(),
        "parameter IDs must reject hyphens"
    );

    let mut value = catalog_value();
    value["assets"]["box"]["parameters"]["size_key"] = parameter("integer", json!(1));
    value["assets"]["box"]["recipe"]["extensions"] = json!({
        "test:fixture": {"$param": "size_key"}
    });
    assert!(
        parse_catalog(&value).is_ok(),
        "parameter IDs may contain underscores"
    );

    let mut value = catalog_value();
    value["name"] = json!("Bad");
    assert!(
        parse_catalog(&value).is_err(),
        "catalog names must be lowercase"
    );
}

#[test]
fn catalog_validation_enforces_supported_and_finite_bounds() {
    for bound in [
        "minimum",
        "maximum",
        "exclusive_minimum",
        "exclusive_maximum",
    ] {
        let mut value = catalog_value();
        value["assets"]["box"]["parameters"]["flag"] = parameter("boolean", json!(true));
        value["assets"]["box"]["parameters"]["flag"][bound] = json!(1.0);
        value["assets"]["box"]["recipe"]["extensions"] = json!({
            "test:fixture": {"$param": "flag"}
        });
        assert!(
            parse_catalog(&value).is_err(),
            "boolean parameter must reject {bound}"
        );
    }

    let mut value = catalog_value();
    value["assets"]["box"]["parameters"]["number"] = parameter("number", json!(1));
    value["assets"]["box"]["parameters"]["number"]["exclusive_maximum"] = json!("NaN");
    value["assets"]["box"]["recipe"]["extensions"] = json!({
        "test:fixture": {"$param": "number"}
    });
    assert!(
        parse_catalog(&value).is_err(),
        "non-numeric exclusive maximum must be rejected"
    );

    let mut value = catalog_value();
    value["assets"]["box"]["parameters"]["number"] = parameter("number", json!(1));
    value["assets"]["box"]["parameters"]["number"]["exclusive_maximum"] = json!(2);
    value["assets"]["box"]["recipe"]["extensions"] = json!({
        "test:fixture": {"$param": "number"}
    });
    assert!(
        parse_catalog(&value).is_ok(),
        "finite exclusive maximum must be accepted"
    );
}

#[test]
fn catalog_validation_accepts_closed_inclusive_bounds_and_rejects_empty_interval() {
    let mut value = catalog_value();
    value["assets"]["box"]["parameters"]["size"] = parameter("number", json!(2));
    value["assets"]["box"]["parameters"]["size"]["minimum"] = json!(2);
    value["assets"]["box"]["parameters"]["size"]["maximum"] = json!(2);
    value["assets"]["box"]["recipe"]["extensions"] = json!({
        "test:fixture": {"$param": "size"}
    });
    assert!(
        parse_catalog(&value).is_ok(),
        "equal inclusive bounds must allow their shared endpoint"
    );

    let mut value = catalog_value();
    value["assets"]["box"]["parameters"]["size"] = parameter("number", json!(2));
    value["assets"]["box"]["parameters"]["size"]["exclusive_minimum"] = json!(2);
    value["assets"]["box"]["parameters"]["size"]["maximum"] = json!(2);
    value["assets"]["box"]["recipe"]["extensions"] = json!({
        "test:fixture": {"$param": "size"}
    });
    let error = parse_catalog(&value)
        .expect_err("an exclusive lower endpoint equal to the upper endpoint is inconsistent");
    assert!(
        error.contains("inconsistent bounds"),
        "inconsistent interval should report its bound error, got {error}"
    );
}

#[test]
fn integer_bounds_compare_exactly_at_i64_extremes() {
    let mut value = catalog_value();
    value["assets"]["box"]["parameters"]["limit"] = parameter("integer", json!(i64::MAX));
    value["assets"]["box"]["parameters"]["limit"]["exclusive_maximum"] =
        json!(9_223_372_036_854_775_808_u64);
    value["assets"]["box"]["recipe"]["extensions"] = json!({
        "test:fixture": {"$param": "limit"}
    });
    assert!(
        parse_catalog(&value).is_ok(),
        "i64::MAX is below the exactly represented exclusive 2^63 upper bound"
    );

    let mut value = catalog_value();
    value["assets"]["box"]["parameters"]["limit"] = parameter("integer", json!(i64::MIN));
    value["assets"]["box"]["parameters"]["limit"]["minimum"] =
        json!(-9_223_372_036_854_775_808_i64);
    value["assets"]["box"]["recipe"]["extensions"] = json!({
        "test:fixture": {"$param": "limit"}
    });
    assert!(
        parse_catalog(&value).is_ok(),
        "i64::MIN equals the exactly represented -2^63 lower bound"
    );

    let mut value = catalog_value();
    value["assets"]["box"]["parameters"]["limit"] = parameter("integer", json!(i64::MIN));
    value["assets"]["box"]["parameters"]["limit"]["exclusive_minimum"] =
        json!(-9_223_372_036_854_775_808_i64);
    value["assets"]["box"]["recipe"]["extensions"] = json!({
        "test:fixture": {"$param": "limit"}
    });
    assert!(
        parse_catalog(&value).is_err(),
        "i64::MIN must not equal an exclusive -2^63 lower bound"
    );
}

#[test]
fn catalog_paths_reject_absolute_and_rooted_paths_and_accept_relative_paths() {
    for path in ["/absolute/item.obj", r"\rooted\item.obj"] {
        let mut value = catalog_value();
        value["assets"]["box"]["recipe"]["objects"][0]["geometry"] = json!({
            "kind": "import",
            "path": {"$path": path}
        });
        assert!(
            parse_catalog(&value).is_err(),
            "catalog path must reject rooted path {path:?}"
        );
    }

    let mut value = catalog_value();
    value["assets"]["box"]["recipe"]["objects"][0]["geometry"] = json!({
        "kind": "import",
        "path": {"$path": "models/item.obj"}
    });
    let catalog = parse_catalog(&value).expect("relative catalog path should validate");
    let recipe = catalog
        .instantiate("box", &BTreeMap::new(), Path::new("/base"))
        .expect("relative catalog path should instantiate");
    assert_eq!(
        recipe.objects[0].geometry,
        simforge_core::GeometrySource::Import {
            path: PathBuf::from("/base/models/item.obj")
        },
        "relative catalog path should resolve under base directory"
    );
}

#[test]
fn catalog_json_size_limit_accepts_the_exact_limit() {
    let mut bytes = serde_json::to_vec(&catalog_value()).expect("serialize catalog fixture");
    bytes.resize(simforge_core::MAX_CATALOG_JSON_BYTES, b' ');
    assert!(
        AssetCatalog::from_json_slice(&bytes).is_ok(),
        "catalog JSON at the byte limit must be accepted"
    );
    bytes.push(b' ');
    assert!(
        AssetCatalog::from_json_slice(&bytes).is_err(),
        "catalog JSON above the byte limit must be rejected"
    );
}

#[test]
fn asset_and_parameter_ids_allow_no_hyphen() {
    let mut hyphenated_asset = catalog_value();
    let asset = hyphenated_asset["assets"]["box"].take();
    hyphenated_asset["assets"] = json!({ "my-box": asset });
    let error = parse_catalog(&hyphenated_asset).expect_err("asset IDs take no hyphen");
    assert!(error.contains("my-box"), "the asset ID is named: {error}");

    let mut hyphenated_parameter = catalog_value();
    hyphenated_parameter["assets"]["box"]["parameters"] =
        json!({ "edge-size": parameter("number", json!(1.0)) });
    let error = parse_catalog(&hyphenated_parameter).expect_err("parameter IDs take no hyphen");
    assert!(
        error.contains("invalid parameter ID \"edge-size\" in asset \"box\""),
        "the parameter ID is named: {error}"
    );
}
