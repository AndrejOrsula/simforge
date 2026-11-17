//! Versioned catalog contracts for parameterized asset recipes.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{AssetKind, AssetRecipe, Error, GenerationLimits, MAX_CATALOG_JSON_BYTES, Result};

/// Supported types for catalog parameters.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParameterType {
    /// JSON boolean.
    Boolean,
    /// Signed 64-bit JSON integer.
    Integer,
    /// Finite JSON number.
    Number,
    /// Three finite coordinates.
    Vector3,
    /// Four finite color channels in `[0, 1]`.
    Color,
    /// JSON string.
    String,
}

/// One validated parameter declaration for a catalog asset.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogParameter {
    /// Declared parameter type (`type` in JSON).
    #[serde(rename = "type")]
    pub r#type: ParameterType,
    /// Value used when instantiation does not supply this parameter.
    pub default: Value,
    /// Inclusive lower bound, applied to every numeric component.
    #[serde(default)]
    pub minimum: Option<f64>,
    /// Inclusive upper bound, applied to every numeric component.
    #[serde(default)]
    pub maximum: Option<f64>,
    /// Exclusive lower threshold, if present.
    #[serde(default)]
    pub exclusive_minimum: Option<f64>,
    /// Exclusive upper threshold, if present.
    #[serde(default)]
    pub exclusive_maximum: Option<f64>,
    /// Optional nonempty set of allowed values.
    #[serde(default)]
    pub values: Option<Vec<Value>>,
    /// Optional human-readable parameter description.
    #[serde(default)]
    pub description: Option<String>,
}

/// Parameterized recipe and its catalog-facing metadata.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogAsset {
    /// Declared recipe asset kind.
    pub kind: AssetKind,
    /// Optional human-readable asset description.
    pub description: Option<String>,
    /// Whether callers should vary this asset's parameters.
    pub randomizable: bool,
    /// Unique nonempty tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Parameter declarations keyed by lowercase parameter ID.
    #[serde(default)]
    pub parameters: BTreeMap<String, CatalogParameter>,
    /// JSON recipe template. `$param` and `$path` markers are resolved during instantiation.
    pub recipe: Value,
}

/// Version 1 catalog of named, parameterized asset recipes.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetCatalog {
    /// Catalog schema version; currently 1.
    pub schema_version: u32,
    /// Lowercase catalog ID.
    pub name: String,
    /// Nonempty catalog version string.
    pub version: String,
    /// Optional license identifier or text.
    pub license: Option<String>,
    /// Optional human-readable catalog description.
    pub description: Option<String>,
    /// Catalog metadata.
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
    /// Assets keyed by lowercase asset ID.
    pub assets: BTreeMap<String, CatalogAsset>,
}

impl AssetCatalog {
    /// Current catalog schema version.
    pub const SCHEMA_VERSION: u32 = 1;

    /// Parse a bounded JSON catalog and validate all declarations and templates.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] for oversized or invalid catalogs and
    /// [`Error::Json`] when the input is not valid JSON for this schema.
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_CATALOG_JSON_BYTES {
            return Err(Error::InvalidRecipe(format!(
                "catalog JSON exceeds {MAX_CATALOG_JSON_BYTES} bytes"
            )));
        }
        let catalog: Self = serde_json::from_slice(bytes)?;
        catalog.validate()?;
        Ok(catalog)
    }

    /// Validate catalog identity, parameters, placeholders, and default recipes.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] when the schema, declarations, placeholders,
    /// or any default recipe is invalid.
    pub fn validate(&self) -> Result<()> {
        validate_catalog_header(self)?;
        for (asset_id, asset) in &self.assets {
            validate_catalog_asset(asset_id, asset)?;
        }
        Ok(())
    }

    /// Instantiate one asset with supplied values and resolve relative paths against `base_dir`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] for unknown assets or parameters, invalid values,
    /// invalid templates, or an invalid instantiated recipe.
    pub fn instantiate(
        &self,
        asset: &str,
        params: &BTreeMap<String, Value>,
        base_dir: &Path,
    ) -> Result<AssetRecipe> {
        self.validate()?;
        let definition = self
            .assets
            .get(asset)
            .ok_or_else(|| Error::InvalidRecipe(format!("unknown catalog asset {asset:?}")))?;
        validate_supplied_parameter_names(asset, definition, params)?;
        let values = resolve_parameter_values(definition, params)?;
        let mut recipe = definition.recipe.clone();
        let mut referenced = BTreeSet::new();
        resolve_template(
            &mut recipe,
            &values,
            base_dir,
            &definition.parameters,
            &mut referenced,
        )?;
        let mut recipe = parse_instantiated_recipe(recipe)?;
        check_reserved_metadata(&recipe, asset)?;
        add_catalog_metadata(&mut recipe, self, asset);
        validate_instantiated_recipe(&recipe, definition, asset)?;
        Ok(recipe)
    }
}

fn validate_catalog_header(catalog: &AssetCatalog) -> Result<()> {
    if catalog.schema_version != AssetCatalog::SCHEMA_VERSION {
        return invalid(format!(
            "unsupported catalog schema version {}",
            catalog.schema_version
        ));
    }
    if !valid_catalog_name(&catalog.name) {
        return invalid("catalog name must use lowercase ASCII letters, digits, `_`, `-`, or `.`");
    }
    if catalog.version.is_empty() {
        return invalid("catalog version must not be empty");
    }
    if catalog.assets.is_empty() {
        return invalid("catalog must contain at least one asset");
    }
    Ok(())
}

fn validate_catalog_asset(asset_id: &str, asset: &CatalogAsset) -> Result<()> {
    validate_asset_id(asset_id)?;
    validate_asset_tags(asset_id, asset)?;
    validate_asset_parameters(asset_id, asset)?;
    validate_asset_template(asset_id, asset)
}

fn validate_asset_id(asset_id: &str) -> Result<()> {
    if !valid_id(asset_id) {
        return invalid(format!("invalid catalog asset ID {asset_id:?}"));
    }
    Ok(())
}

fn validate_asset_tags(asset_id: &str, asset: &CatalogAsset) -> Result<()> {
    let mut tags = BTreeSet::new();
    for tag in &asset.tags {
        if tag.is_empty() || !tags.insert(tag) {
            return invalid(format!(
                "asset {asset_id:?} tags must be nonempty and unique"
            ));
        }
    }
    Ok(())
}

fn validate_asset_parameters(asset_id: &str, asset: &CatalogAsset) -> Result<()> {
    for (name, parameter) in &asset.parameters {
        if !valid_id(name) {
            return invalid(format!(
                "invalid parameter ID {name:?} in asset {asset_id:?}"
            ));
        }
        parameter.validate(name)?;
    }
    Ok(())
}

fn validate_asset_template(asset_id: &str, asset: &CatalogAsset) -> Result<()> {
    let defaults = asset
        .parameters
        .iter()
        .map(|(name, parameter)| (name.clone(), parameter.default.clone()))
        .collect();
    let mut recipe = asset.recipe.clone();
    let mut referenced = BTreeSet::new();
    resolve_template(
        &mut recipe,
        &defaults,
        Path::new("."),
        &asset.parameters,
        &mut referenced,
    )?;
    for declared in asset.parameters.keys() {
        if !referenced.contains(declared) {
            return invalid(format!(
                "parameter {declared:?} is never referenced in asset {asset_id:?}"
            ));
        }
    }
    let recipe: AssetRecipe = serde_json::from_value(recipe)
        .map_err(|error| Error::InvalidRecipe(format!("invalid default recipe: {error}")))?;
    check_reserved_metadata(&recipe, asset_id)?;
    recipe.validate(&GenerationLimits::default())?;
    if recipe.kind != asset.kind {
        return invalid(format!("asset {asset_id:?} kind does not match its recipe"));
    }
    Ok(())
}

fn validate_supplied_parameter_names(
    asset: &str,
    definition: &CatalogAsset,
    params: &BTreeMap<String, Value>,
) -> Result<()> {
    for name in params.keys() {
        if !definition.parameters.contains_key(name) {
            return invalid(format!("unknown parameter {name:?} for asset {asset:?}"));
        }
    }
    Ok(())
}

fn resolve_parameter_values(
    definition: &CatalogAsset,
    params: &BTreeMap<String, Value>,
) -> Result<BTreeMap<String, Value>> {
    let mut values = BTreeMap::new();
    for (name, declaration) in &definition.parameters {
        let value = params.get(name).unwrap_or(&declaration.default);
        declaration.validate_value(name, value)?;
        values.insert(name.clone(), value.clone());
    }
    Ok(values)
}

fn parse_instantiated_recipe(value: Value) -> Result<AssetRecipe> {
    serde_json::from_value(value)
        .map_err(|error| Error::InvalidRecipe(format!("invalid instantiated recipe: {error}")))
}

fn add_catalog_metadata(recipe: &mut AssetRecipe, catalog: &AssetCatalog, asset: &str) {
    recipe
        .metadata
        .insert("simforge_catalog".into(), catalog.name.clone());
    recipe
        .metadata
        .insert("simforge_catalog_version".into(), catalog.version.clone());
    recipe
        .metadata
        .insert("simforge_catalog_asset".into(), asset.into());
}

fn validate_instantiated_recipe(
    recipe: &AssetRecipe,
    definition: &CatalogAsset,
    asset: &str,
) -> Result<()> {
    recipe.validate(&GenerationLimits::default())?;
    if recipe.kind != definition.kind {
        return invalid(format!("asset {asset:?} kind does not match its recipe"));
    }
    Ok(())
}

impl CatalogParameter {
    fn validate(&self, name: &str) -> Result<()> {
        self.validate_supported_bounds(name)?;
        self.validate_finite_bounds(name)?;
        self.validate_consistent_bounds(name)?;
        self.validate_allowed_values(name)?;
        self.validate_value(name, &self.default)
    }

    fn validate_supported_bounds(&self, name: &str) -> Result<()> {
        let bounded = matches!(
            self.r#type,
            ParameterType::Integer
                | ParameterType::Number
                | ParameterType::Vector3
                | ParameterType::Color
        );
        if !bounded
            && (self.minimum.is_some()
                || self.maximum.is_some()
                || self.exclusive_minimum.is_some()
                || self.exclusive_maximum.is_some())
        {
            return invalid(format!(
                "bounds are not supported for {name:?} ({:?})",
                self.r#type
            ));
        }
        Ok(())
    }

    fn validate_finite_bounds(&self, name: &str) -> Result<()> {
        if let Some(minimum) = self.minimum
            && !minimum.is_finite()
        {
            return invalid(format!("minimum for {name:?} must be finite"));
        }
        if let Some(maximum) = self.maximum
            && !maximum.is_finite()
        {
            return invalid(format!("maximum for {name:?} must be finite"));
        }
        if let Some(minimum) = self.exclusive_minimum
            && !minimum.is_finite()
        {
            return invalid(format!("exclusive minimum for {name:?} must be finite"));
        }
        if let Some(maximum) = self.exclusive_maximum
            && !maximum.is_finite()
        {
            return invalid(format!("exclusive maximum for {name:?} must be finite"));
        }
        Ok(())
    }

    fn validate_consistent_bounds(&self, name: &str) -> Result<()> {
        let lower = match (self.minimum, self.exclusive_minimum) {
            (Some(inclusive), Some(exclusive)) => Some(inclusive.max(exclusive)),
            (inclusive, exclusive) => inclusive.or(exclusive),
        };
        let upper = match (self.maximum, self.exclusive_maximum) {
            (Some(inclusive), Some(exclusive)) => Some(inclusive.min(exclusive)),
            (inclusive, exclusive) => inclusive.or(exclusive),
        };
        if let (Some(lower), Some(upper)) = (lower, upper)
            && (lower > upper
                || (lower.partial_cmp(&upper) == Some(Ordering::Equal)
                    && (self.exclusive_minimum == Some(lower)
                        || self.exclusive_maximum == Some(upper))))
        {
            return invalid(format!("inconsistent bounds for {name:?}"));
        }
        Ok(())
    }

    fn validate_allowed_values(&self, name: &str) -> Result<()> {
        if let Some(values) = &self.values {
            if values.is_empty() {
                return invalid(format!("values for {name:?} must not be empty"));
            }
            for value in values {
                self.validate_type_and_bounds(name, value)?;
            }
            if !values
                .iter()
                .any(|value| same_parameter_value(self.r#type, value, &self.default))
            {
                return invalid(format!("default for {name:?} is not in its values"));
            }
        }
        Ok(())
    }

    fn validate_value(&self, name: &str, value: &Value) -> Result<()> {
        self.validate_type_and_bounds(name, value)?;
        if let Some(values) = &self.values
            && !values
                .iter()
                .any(|candidate| same_parameter_value(self.r#type, candidate, value))
        {
            return invalid(format!("value for {name:?} is not in its allowed values"));
        }
        Ok(())
    }

    fn validate_type_and_bounds(&self, name: &str, value: &Value) -> Result<()> {
        let components = self.value_components(name, value)?;
        for component in components {
            self.validate_component_bounds(name, component)?;
        }
        Ok(())
    }

    fn value_components(&self, name: &str, value: &Value) -> Result<Vec<Bounded>> {
        match self.r#type {
            ParameterType::Boolean if value.is_boolean() => Ok(Vec::new()),
            ParameterType::Integer => integer_component(name, value),
            ParameterType::Number => number_component(name, value),
            ParameterType::Vector3 => numeric_components(name, value, 3),
            ParameterType::Color => color_components(name, value),
            ParameterType::String if value.is_string() => Ok(Vec::new()),
            _ => invalid(format!(
                "value for {name:?} does not match {:?}",
                self.r#type
            )),
        }
    }

    fn validate_component_bounds(&self, name: &str, component: Bounded) -> Result<()> {
        // Each bound, the orderings of value against bound that satisfy it, and its error.
        let bounds = [
            (
                self.minimum,
                [Ordering::Equal, Ordering::Greater].as_slice(),
                "is below its minimum",
            ),
            (
                self.exclusive_minimum,
                [Ordering::Greater].as_slice(),
                "is not above its exclusive minimum",
            ),
            (
                self.maximum,
                [Ordering::Less, Ordering::Equal].as_slice(),
                "is above its maximum",
            ),
            (
                self.exclusive_maximum,
                [Ordering::Less].as_slice(),
                "is not below its exclusive maximum",
            ),
        ];
        for (bound, satisfied, problem) in bounds {
            if bound.is_some_and(|bound| !satisfied.contains(&component.cmp_bound(bound))) {
                return invalid(format!("value for {name:?} {problem}"));
            }
        }
        Ok(())
    }
}

fn integer_component(name: &str, value: &Value) -> Result<Vec<Bounded>> {
    let integer = value
        .as_i64()
        .ok_or_else(|| Error::InvalidRecipe(format!("{name:?} must be an i64 integer")))?;
    Ok(vec![Bounded::Integer(integer)])
}

fn number_component(name: &str, value: &Value) -> Result<Vec<Bounded>> {
    let number = value
        .as_f64()
        .filter(|number| number.is_finite())
        .ok_or_else(|| Error::InvalidRecipe(format!("{name:?} must be a finite number")))?;
    Ok(vec![Bounded::Number(number)])
}

fn numeric_components(name: &str, value: &Value, length: usize) -> Result<Vec<Bounded>> {
    Ok(numeric_array(name, value, length)?
        .into_iter()
        .map(Bounded::Number)
        .collect())
}

fn color_components(name: &str, value: &Value) -> Result<Vec<Bounded>> {
    let values = numeric_array(name, value, 4)?;
    if values
        .iter()
        .any(|component| !(0.0..=1.0).contains(component))
    {
        return invalid(format!(
            "color parameter {name:?} components must be in [0, 1]"
        ));
    }
    Ok(values.into_iter().map(Bounded::Number).collect())
}

/// A numeric parameter component compared against finite `f64` bounds without rounding.
#[derive(Clone, Copy)]
enum Bounded {
    Integer(i64),
    Number(f64),
}

impl Bounded {
    /// Order this component relative to a finite bound.
    fn cmp_bound(self, bound: f64) -> Ordering {
        match self {
            Self::Number(value) => value.partial_cmp(&bound).unwrap_or(Ordering::Equal),
            Self::Integer(value) => {
                // 2^63 is exactly representable; every i64 lies in [-2^63, 2^63).
                const TWO_POW_63: f64 = 9_223_372_036_854_775_808.0;
                if bound >= TWO_POW_63 {
                    return Ordering::Less;
                }
                if bound < -TWO_POW_63 {
                    return Ordering::Greater;
                }
                let floor = bound.floor();
                // `floor` is integral and in [-2^63, 2^63), so the conversion is exact.
                #[allow(clippy::cast_possible_truncation)]
                let floor_integer = floor as i64;
                match value.cmp(&floor_integer) {
                    Ordering::Equal if bound > floor => Ordering::Less,
                    ordering => ordering,
                }
            }
        }
    }
}

/// Compare two JSON numbers exactly, including integers beyond `f64` precision.
fn same_json_number(left: &Value, right: &Value) -> bool {
    match (exact_json_integer(left), exact_json_integer(right)) {
        (Some(a), Some(b)) => a == b,
        (Some(integer), None) => right
            .as_f64()
            .is_some_and(|float| float_matches_integer(float, integer)),
        (None, Some(integer)) => left
            .as_f64()
            .is_some_and(|float| float_matches_integer(float, integer)),
        (None, None) => match (left.as_f64(), right.as_f64()) {
            (Some(a), Some(b)) => a.partial_cmp(&b) == Some(Ordering::Equal),
            _ => false,
        },
    }
}

fn exact_json_integer(value: &Value) -> Option<i128> {
    value
        .as_i64()
        .map(i128::from)
        .or_else(|| value.as_u64().map(i128::from))
}

fn float_matches_integer(float: f64, integer: i128) -> bool {
    // Below 2^127 an integral f64 converts to i128 exactly.
    float.is_finite()
        && float.trunc().partial_cmp(&float) == Some(Ordering::Equal)
        && float.abs() < 1.7e38
        && {
            #[allow(clippy::cast_possible_truncation)]
            let converted = float as i128;
            converted == integer
        }
}

fn numeric_array(name: &str, value: &Value, length: usize) -> Result<Vec<f64>> {
    let array = value
        .as_array()
        .filter(|array| array.len() == length)
        .ok_or_else(|| {
            Error::InvalidRecipe(format!("{name:?} must be an array of {length} numbers"))
        })?;
    array
        .iter()
        .map(|item| {
            item.as_f64()
                .filter(|number| number.is_finite())
                .ok_or_else(|| {
                    Error::InvalidRecipe(format!("{name:?} components must be finite numbers"))
                })
        })
        .collect()
}

fn same_parameter_value(kind: ParameterType, left: &Value, right: &Value) -> bool {
    match kind {
        ParameterType::Integer => left.as_i64() == right.as_i64(),
        ParameterType::Number => same_json_number(left, right),
        ParameterType::Vector3 | ParameterType::Color => {
            match (left.as_array(), right.as_array()) {
                (Some(a), Some(b)) if a.len() == b.len() => {
                    a.iter().zip(b).all(|(x, y)| same_json_number(x, y))
                }
                _ => false,
            }
        }
        ParameterType::Boolean | ParameterType::String => left == right,
    }
}

fn resolve_template(
    value: &mut Value,
    params: &BTreeMap<String, Value>,
    base_dir: &Path,
    declarations: &BTreeMap<String, CatalogParameter>,
    referenced: &mut BTreeSet<String>,
) -> Result<()> {
    match value {
        Value::Array(items) => {
            resolve_template_array(items, params, base_dir, declarations, referenced)?;
        }
        Value::Object(_) => {
            if let Some(resolved) =
                resolve_template_object(value, params, base_dir, declarations, referenced)?
            {
                *value = resolved;
            }
        }
        _ => {}
    }
    Ok(())
}

fn resolve_template_array(
    items: &mut [Value],
    params: &BTreeMap<String, Value>,
    base_dir: &Path,
    declarations: &BTreeMap<String, CatalogParameter>,
    referenced: &mut BTreeSet<String>,
) -> Result<()> {
    for item in items {
        resolve_template(item, params, base_dir, declarations, referenced)?;
    }
    Ok(())
}

fn resolve_template_object(
    value: &mut Value,
    params: &BTreeMap<String, Value>,
    base_dir: &Path,
    declarations: &BTreeMap<String, CatalogParameter>,
    referenced: &mut BTreeSet<String>,
) -> Result<Option<Value>> {
    let Value::Object(object) = value else {
        unreachable!("resolve_template_object receives an object")
    };
    if object.keys().any(|key| key.starts_with('$')) {
        if object.len() != 1 {
            return invalid("placeholder object cannot contain sibling keys");
        }
        return resolve_placeholder(object, params, base_dir, declarations, referenced).map(Some);
    }
    for (key, child) in object.iter_mut() {
        if key.starts_with('$') {
            return invalid(format!("unknown reserved key {key:?}"));
        }
        resolve_template(child, params, base_dir, declarations, referenced)?;
    }
    Ok(None)
}

fn resolve_placeholder(
    object: &mut serde_json::Map<String, Value>,
    params: &BTreeMap<String, Value>,
    base_dir: &Path,
    declarations: &BTreeMap<String, CatalogParameter>,
    referenced: &mut BTreeSet<String>,
) -> Result<Value> {
    if let Some(marker) = object.get("$param") {
        return resolve_parameter_placeholder(marker, params, declarations, referenced);
    }
    if let Some(marker) = object.get("$path") {
        return resolve_path_placeholder(marker, base_dir);
    }
    invalid("unknown reserved placeholder key")
}

fn resolve_parameter_placeholder(
    marker: &Value,
    params: &BTreeMap<String, Value>,
    declarations: &BTreeMap<String, CatalogParameter>,
    referenced: &mut BTreeSet<String>,
) -> Result<Value> {
    let name = marker
        .as_str()
        .ok_or_else(|| Error::InvalidRecipe("$param must name a string parameter".into()))?;
    if !declarations.contains_key(name) {
        return invalid(format!("reference to undeclared parameter {name:?}"));
    }
    referenced.insert(name.into());
    let value = params
        .get(name)
        .ok_or_else(|| Error::InvalidRecipe(format!("missing parameter {name:?}")))?
        .clone();
    Ok(value)
}

fn resolve_path_placeholder(marker: &Value, base_dir: &Path) -> Result<Value> {
    let relative = marker
        .as_str()
        .ok_or_else(|| Error::InvalidRecipe("$path must be a string".into()))?;
    let relative_path = validate_relative_path(relative)?;
    let resolved = base_dir.join(relative_path);
    let resolved = resolved.to_str().ok_or_else(|| {
        Error::InvalidRecipe(format!(
            "catalog-relative path {relative:?} resolves to a non-UTF-8 path"
        ))
    })?;
    Ok(Value::String(resolved.to_owned()))
}

fn validate_relative_path(value: &str) -> Result<PathBuf> {
    if value.is_empty()
        || value.split(['/', '\\']).any(str::is_empty)
        || value.starts_with('/')
        || value.starts_with('\\')
    {
        return invalid("$path must be a nonempty relative path without empty components");
    }
    if value.as_bytes().get(1) == Some(&b':') && value.as_bytes()[0].is_ascii_alphabetic() {
        return invalid("$path must not contain a path prefix");
    }
    let normalized = value.replace('\\', "/");
    let path = Path::new(&normalized);
    if path.is_absolute()
        || path.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return invalid("$path must not be absolute or contain root, prefix, or `..` components");
    }
    Ok(path.to_path_buf())
}

fn check_reserved_metadata(recipe: &AssetRecipe, asset: &str) -> Result<()> {
    for key in [
        "simforge_catalog",
        "simforge_catalog_version",
        "simforge_catalog_asset",
    ] {
        if recipe.metadata.contains_key(key) {
            return invalid(format!(
                "asset {asset:?} recipe metadata uses reserved key {key:?}"
            ));
        }
    }
    Ok(())
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

fn valid_catalog_name(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-' | b'.')
        })
}

fn invalid<T>(message: impl Into<String>) -> Result<T> {
    Err(Error::InvalidRecipe(message.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn parameter(kind: ParameterType, default: Value) -> CatalogParameter {
        CatalogParameter {
            r#type: kind,
            default,
            minimum: None,
            maximum: None,
            exclusive_minimum: None,
            exclusive_maximum: None,
            values: None,
            description: None,
        }
    }

    fn asset(recipe: Value) -> CatalogAsset {
        CatalogAsset {
            kind: AssetKind::Model,
            description: None,
            randomizable: true,
            tags: vec![],
            parameters: BTreeMap::new(),
            recipe,
        }
    }

    fn catalog(asset: CatalogAsset) -> AssetCatalog {
        AssetCatalog {
            schema_version: AssetCatalog::SCHEMA_VERSION,
            name: "sample-catalog".into(),
            version: "1.0".into(),
            license: Some("CC0-1.0".into()),
            description: Some("test catalog".into()),
            metadata: BTreeMap::new(),
            assets: BTreeMap::from([("box".into(), asset)]),
        }
    }

    fn cube_template(size: Value) -> Value {
        let mut recipe = serde_json::to_value(AssetRecipe::cube("box", [1.0; 3]))
            .expect("serialize test recipe");
        recipe["objects"][0]["geometry"]["graph"]["nodes"]["cube"]["size"] = size;
        recipe
    }

    #[test]
    fn accepts_valid_catalog_and_instantiates_defaults_and_metadata() {
        let mut definition = asset(cube_template(json!([{"$param":"size"}, 2.0, 3.0])));
        definition
            .parameters
            .insert("size".into(), parameter(ParameterType::Number, json!(4)));
        // This recipe's parameter appears in only one cube dimension.
        let valid_catalog = catalog(definition);
        assert!(valid_catalog.validate().is_ok());
        let recipe = valid_catalog
            .instantiate("box", &BTreeMap::new(), Path::new("assets"))
            .expect("instantiate valid test catalog");
        assert_eq!(recipe.metadata["simforge_catalog"], "sample-catalog");
        assert_eq!(recipe.metadata["simforge_catalog_version"], "1.0");
        assert_eq!(recipe.metadata["simforge_catalog_asset"], "box");
        assert!(matches!(
            recipe.validate(&GenerationLimits::default()),
            Ok(())
        ));
    }

    #[test]
    fn parameter_overrides_are_typed_bounded_and_reject_unknown_names() {
        let mut definition = asset(cube_template(json!([{"$param":"size"}, 1.0, 1.0])));
        let mut size = parameter(ParameterType::Number, json!(2));
        size.minimum = Some(1.0);
        size.maximum = Some(3.0);
        size.exclusive_minimum = Some(1.5);
        definition.parameters.insert("size".into(), size);
        let catalog = catalog(definition);
        let values = BTreeMap::from([("size".into(), json!(2.5))]);
        assert!(catalog.instantiate("box", &values, Path::new(".")).is_ok());
        assert!(
            catalog
                .instantiate(
                    "box",
                    &BTreeMap::from([("size".into(), json!(1))]),
                    Path::new(".")
                )
                .is_err()
        );
        assert!(
            catalog
                .instantiate(
                    "box",
                    &BTreeMap::from([("size".into(), json!(4))]),
                    Path::new(".")
                )
                .is_err()
        );
        assert!(
            catalog
                .instantiate(
                    "box",
                    &BTreeMap::from([("other".into(), json!(2))]),
                    Path::new(".")
                )
                .is_err()
        );
    }

    #[test]
    fn validates_all_parameter_shapes_and_color_ranges() {
        let mut asset = asset(cube_template(json!([1.0, 1.0, 1.0])));
        asset.parameters.insert(
            "bool".into(),
            parameter(ParameterType::Boolean, json!(true)),
        );
        asset.parameters.insert(
            "int".into(),
            parameter(ParameterType::Integer, json!(i64::MAX)),
        );
        asset
            .parameters
            .insert("number".into(), parameter(ParameterType::Number, json!(1)));
        asset.parameters.insert(
            "vector".into(),
            parameter(ParameterType::Vector3, json!([1, 2.5, 3])),
        );
        asset.parameters.insert(
            "color".into(),
            parameter(ParameterType::Color, json!([0, 0.5, 1, 1])),
        );
        asset
            .parameters
            .insert("text".into(), parameter(ParameterType::String, json!("ok")));
        // Every declaration must be referenced, so add a marker for each shape.
        asset.recipe["extensions"] = json!({"test:types": {
            "bool": {"$param":"bool"}, "int": {"$param":"int"},
            "number": {"$param":"number"}, "vector": {"$param":"vector"},
            "color": {"$param":"color"}, "text": {"$param":"text"}
        }});
        assert!(catalog(asset.clone()).validate().is_ok());

        for (kind, value) in [
            (ParameterType::Boolean, json!(1)),
            (ParameterType::Integer, json!(1.5)),
            (ParameterType::Number, json!("1")),
            (ParameterType::Vector3, json!([1, 2])),
            (ParameterType::Vector3, json!([1, "x", 3])),
            (ParameterType::Color, json!([0, 0, 0, 2])),
            (ParameterType::String, json!(false)),
        ] {
            let mut invalid_asset = asset.clone();
            let declaration = invalid_asset
                .parameters
                .values_mut()
                .next()
                .expect("test asset has a parameter");
            declaration.r#type = kind;
            declaration.default = value;
            assert!(catalog(invalid_asset).validate().is_err());
        }
    }

    #[test]
    fn validates_bounds_enums_and_parameter_id_grammar() {
        let mut definition = asset(cube_template(json!([{"$param":"x"}, 1, 1])));
        let mut x = parameter(ParameterType::Integer, json!(2));
        x.minimum = Some(1.0);
        x.maximum = Some(3.0);
        x.values = Some(vec![json!(1), json!(2), json!(3)]);
        definition.parameters.insert("x".into(), x);
        assert!(catalog(definition.clone()).validate().is_ok());

        let mut bad = definition.clone();
        bad.parameters
            .get_mut("x")
            .expect("test parameter exists")
            .values = Some(vec![]);
        assert!(catalog(bad).validate().is_err());
        let mut bad = definition.clone();
        bad.parameters
            .get_mut("x")
            .expect("test parameter exists")
            .maximum = Some(0.0);
        assert!(catalog(bad).validate().is_err());
        let mut bad = definition.clone();
        bad.parameters
            .get_mut("x")
            .expect("test parameter exists")
            .minimum = Some(f64::NAN);
        assert!(catalog(bad).validate().is_err());
        let mut bad = definition.clone();
        bad.parameters
            .get_mut("x")
            .expect("test parameter exists")
            .exclusive_maximum = Some(3.0);
        assert!(catalog(bad).validate().is_err());
        let mut bad = definition;
        bad.parameters
            .get_mut("x")
            .expect("test parameter exists")
            .default = json!(4);
        assert!(catalog(bad).validate().is_err());

        let mut large_integer = asset(cube_template(json!([{"$param":"x"}, 1, 1])));
        let mut integer = parameter(ParameterType::Integer, json!(9_007_199_254_740_993_i64));
        integer.values = Some(vec![json!(9_007_199_254_740_992_i64)]);
        large_integer.parameters.insert("x".into(), integer);
        assert!(catalog(large_integer).validate().is_err());

        let mut number = asset(cube_template(json!([{"$param":"x"}, 1, 1])));
        let mut declaration = parameter(ParameterType::Number, json!(1.0));
        declaration.values = Some(vec![json!(1)]);
        number.parameters.insert("x".into(), declaration);
        assert!(catalog(number).validate().is_ok());

        let mut unused = asset(cube_template(json!([1, 1, 1])));
        unused
            .parameters
            .insert("unused".into(), parameter(ParameterType::Integer, json!(1)));
        assert!(catalog(unused).validate().is_err());

        for (kind, default) in [
            (ParameterType::Boolean, json!(true)),
            (ParameterType::String, json!("value")),
        ] {
            let mut bounded = asset(cube_template(json!([1, 1, 1])));
            let mut declaration = parameter(kind, default);
            declaration.minimum = Some(0.0);
            bounded.parameters.insert("value".into(), declaration);
            bounded.recipe["extensions"] = json!({"vendor:test":{"$param":"value"}});
            assert!(catalog(bounded).validate().is_err());
        }

        let mut vector = asset(cube_template(json!({"$param":"point"})));
        let mut declaration = parameter(ParameterType::Vector3, json!([1, 2, 3]));
        declaration.minimum = Some(1.0);
        declaration.exclusive_minimum = Some(1.5);
        vector.parameters.insert("point".into(), declaration);
        assert!(catalog(vector.clone()).validate().is_err());
        vector
            .parameters
            .get_mut("point")
            .expect("vector parameter exists")
            .default = json!([2, 2, 3]);
        let vector_result = catalog(vector).validate();
        assert!(vector_result.is_ok(), "{vector_result:#?}");
    }

    #[test]
    fn rejects_invalid_catalog_asset_ids_tags_schema_and_unknown_fields() {
        let mut value = catalog(asset(cube_template(json!([1, 1, 1]))));
        value.name = "Bad".into();
        assert!(value.validate().is_err());
        let mut value = catalog(asset(cube_template(json!([1, 1, 1]))));
        value.name = "catalog.v1-name".into();
        assert!(value.validate().is_ok());
        let mut value = catalog(asset(cube_template(json!([1, 1, 1]))));
        value.version.clear();
        assert!(value.validate().is_err());
        let mut value = catalog(asset(cube_template(json!([1, 1, 1]))));
        value.schema_version = 2;
        assert!(value.validate().is_err());
        let mut value = catalog(asset(cube_template(json!([1, 1, 1]))));
        value
            .assets
            .insert("Bad".into(), asset(cube_template(json!([1, 1, 1]))));
        assert!(value.validate().is_err());
        let mut definition = asset(cube_template(json!([1, 1, 1])));
        definition.tags = vec!["a".into(), "a".into()];
        assert!(catalog(definition).validate().is_err());
        let mut value = serde_json::to_value(catalog(asset(cube_template(json!([1, 1, 1])))))
            .expect("serialize test catalog");
        value["unexpected"] = json!(true);
        assert!(
            AssetCatalog::from_json_slice(
                &serde_json::to_vec(&value).expect("serialize test catalog JSON")
            )
            .is_err()
        );
    }

    #[test]
    fn recursively_resolves_placeholders_and_rejects_bad_references_and_paths() {
        let mut definition = asset(cube_template(json!([{"$param":"size"}, 1, 1])));
        definition
            .parameters
            .insert("size".into(), parameter(ParameterType::Number, json!(2)));
        definition.recipe["extensions"] = json!({"vendor:asset":{"nested":[{"$param":"size"}]}});
        let valid_catalog = catalog(definition);
        assert!(valid_catalog.validate().is_ok());
        assert!(
            valid_catalog
                .instantiate("box", &BTreeMap::new(), Path::new("/tmp/base"))
                .is_ok()
        );

        for marker in [
            json!({"$param":"missing"}),
            json!({"$unknown":"x"}),
            json!({"$param":"size", "extra":1}),
        ] {
            let mut bad = asset(cube_template(json!([marker, 1, 1])));
            bad.parameters
                .insert("size".into(), parameter(ParameterType::Number, json!(2)));
            assert!(catalog(bad).validate().is_err());
        }
        for path in [
            "",
            "/abs",
            "../escape",
            "a/../b",
            "a//b",
            "C:/drive",
            r"C:\drive",
            r"a\..\b",
            r"\rooted",
        ] {
            let mut bad = asset(cube_template(json!([1, 1, 1])));
            bad.recipe["objects"][0]["geometry"] = json!({"kind":"import", "path":{"$path":path}});
            assert!(catalog(bad).validate().is_err(), "accepted path {path:?}");
        }

        let path_recipe = asset(json!({
            "schema_version": 1,
            "name": "imported",
            "kind": "model",
            "generator": "native",
            "objects": [{
                "name": "object",
                "geometry": {"kind": "import", "path": {"$path": "models/item.obj"}}
            }]
        }));
        let resolved = catalog(path_recipe)
            .instantiate("box", &BTreeMap::new(), Path::new("/catalog/root"))
            .expect("instantiate valid test path catalog");
        assert_eq!(
            resolved.objects[0].geometry,
            crate::GeometrySource::Import {
                path: PathBuf::from("/catalog/root/models/item.obj")
            }
        );
    }

    #[test]
    fn validates_defaults_metadata_collisions_and_bounded_json() {
        for reserved in [
            "simforge_catalog",
            "simforge_catalog_version",
            "simforge_catalog_asset",
        ] {
            let mut bad = asset(cube_template(json!([1, 1, 1])));
            bad.recipe["metadata"][reserved] = json!("preexisting");
            assert!(catalog(bad).validate().is_err());
        }
        let mut bad = asset(cube_template(json!([1, 1, 1])));
        bad.kind = AssetKind::Scene;
        assert!(catalog(bad).validate().is_err());

        let valid = serde_json::to_vec(&catalog(asset(cube_template(json!([1, 1, 1])))))
            .expect("serialize test catalog");
        assert!(AssetCatalog::from_json_slice(&valid).is_ok());
        let oversized = vec![b' '; MAX_CATALOG_JSON_BYTES + 1];
        assert!(AssetCatalog::from_json_slice(&oversized).is_err());
    }
}

#[cfg(test)]
mod precision_tests {
    use super::*;
    use serde_json::json;

    fn integer(maximum: f64) -> CatalogParameter {
        CatalogParameter {
            r#type: ParameterType::Integer,
            default: json!(0),
            minimum: None,
            maximum: Some(maximum),
            exclusive_minimum: None,
            exclusive_maximum: None,
            values: None,
            description: None,
        }
    }

    #[test]
    fn integer_bounds_compare_without_rounding() {
        let bounded = integer(9_007_199_254_740_992.0);
        assert!(
            bounded
                .validate_value("n", &json!(9_007_199_254_740_992_i64))
                .is_ok()
        );
        // 2^53 + 1 rounds to 2^53 as f64 but must still exceed the bound.
        assert!(
            bounded
                .validate_value("n", &json!(9_007_199_254_740_993_i64))
                .is_err()
        );
        let fractional = integer(2.5);
        assert!(fractional.validate_value("n", &json!(2)).is_ok());
        assert!(fractional.validate_value("n", &json!(3)).is_err());
        let mut exclusive = integer(f64::MAX);
        exclusive.maximum = None;
        exclusive.exclusive_maximum = Some(3.0);
        exclusive.exclusive_minimum = Some(-1.5);
        assert!(exclusive.validate_value("n", &json!(2)).is_ok());
        assert!(exclusive.validate_value("n", &json!(3)).is_err());
        assert!(exclusive.validate_value("n", &json!(-1)).is_ok());
        assert!(exclusive.validate_value("n", &json!(-2)).is_err());
        assert!(integer(1e300).validate_value("n", &json!(i64::MAX)).is_ok());
        assert!(
            integer(-1e300)
                .validate_value("n", &json!(i64::MIN))
                .is_err()
        );
    }

    #[test]
    fn number_enumerations_distinguish_large_integers() {
        assert!(same_json_number(&json!(3), &json!(3.0)));
        assert!(!same_json_number(
            &json!(9_007_199_254_740_993_i64),
            &json!(9_007_199_254_740_992_i64)
        ));
        assert!(!same_json_number(
            &json!(9_007_199_254_740_993_i64),
            &json!(9_007_199_254_740_992.0)
        ));
        assert!(same_json_number(&json!(u64::MAX), &json!(u64::MAX)));
        assert!(!same_json_number(&json!(0.5), &json!(0)));
        assert!(
            !same_json_number(&Value::Null, &Value::Null),
            "non-number JSON values are not numeric enumeration matches"
        );
    }

    #[test]
    fn float_integer_comparison_rejects_nonfinite_and_fractional_values() {
        assert!(
            !float_matches_integer(f64::NAN, 0),
            "NaN cannot match an integer parameter"
        );
        assert!(
            !float_matches_integer(f64::INFINITY, 0),
            "infinity cannot match an integer parameter"
        );
        assert!(
            !float_matches_integer(0.5, 0),
            "fractional numbers cannot match an integer parameter"
        );
    }

    #[test]
    fn parameter_enumerations_use_type_specific_equality() {
        assert!(same_parameter_value(
            ParameterType::Integer,
            &json!(42),
            &json!(42)
        ));
        assert!(!same_parameter_value(
            ParameterType::Integer,
            &json!(42),
            &json!(42.0)
        ));
        assert!(same_parameter_value(
            ParameterType::Number,
            &json!(42),
            &json!(42.0)
        ));
        assert!(same_parameter_value(
            ParameterType::Vector3,
            &json!([1, 2, 3]),
            &json!([1.0, 2.0, 3.0])
        ));
        assert!(!same_parameter_value(
            ParameterType::Vector3,
            &json!([1, 2, 3]),
            &json!([1, 2])
        ));
        assert!(same_parameter_value(
            ParameterType::Color,
            &json!([0, 0.5, 1, 1]),
            &json!([0.0, 0.5, 1.0, 1.0])
        ));
        assert!(same_parameter_value(
            ParameterType::Boolean,
            &json!(true),
            &json!(true)
        ));
        assert!(!same_parameter_value(
            ParameterType::Boolean,
            &json!(true),
            &json!(1)
        ));
        assert!(same_parameter_value(
            ParameterType::String,
            &json!("value"),
            &json!("value")
        ));
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_catalog_directory_is_rejected_for_paths() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let mut recipe = AssetRecipe::cube("box", [1.0; 3]);
        recipe.objects[0].geometry = crate::GeometrySource::Import {
            path: PathBuf::from("placeholder.obj"),
        };
        let mut template = serde_json::to_value(&recipe).expect("serialize recipe");
        template["objects"][0]["geometry"]["path"] = json!({"$path": "models/item.obj"});
        let catalog = AssetCatalog {
            schema_version: AssetCatalog::SCHEMA_VERSION,
            name: "paths".into(),
            version: "1".into(),
            license: None,
            description: None,
            metadata: BTreeMap::new(),
            assets: BTreeMap::from([(
                "box".into(),
                CatalogAsset {
                    kind: recipe.kind,
                    description: None,
                    randomizable: false,
                    tags: vec![],
                    parameters: BTreeMap::new(),
                    recipe: template,
                },
            )]),
        };
        let base = Path::new(OsStr::from_bytes(b"/tmp/catalog-\xff"));
        let error = catalog
            .instantiate("box", &BTreeMap::new(), base)
            .expect_err("non-UTF-8 base directory must be rejected")
            .to_string();
        assert!(error.contains("non-UTF-8"), "{error}");
    }
}
