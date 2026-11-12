//! Recipe, mesh, transform, and material contracts.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use simforge_graph::{Graph, GraphLimits, Operation};
use thiserror::Error as ThisError;

use crate::{CancellationToken, Error, GenerationLimits, Result, seed};

/// Stable asset categories used in recipes and manifests.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetKind {
    /// A geometric asset without a stronger classification.
    Geometry,
    /// A model composed of one or more objects.
    Model,
    /// An asset classified as a scene.
    Scene,
    /// A material asset.
    Material,
    /// An image asset.
    Image,
    /// An articulated asset.
    Articulation,
}

/// Supported output encodings. Capability is determined by each generator.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputFormat {
    /// Wavefront OBJ, with a material sidecar when needed.
    Obj,
    /// Triangle-only STL.
    Stl,
    /// Polygon File Format mesh.
    Ply,
    /// Binary glTF.
    Glb,
    /// JSON glTF, which may reference sidecar files.
    Gltf,
    /// Static Simulation Description Format bundle.
    Sdf,
    /// Blender project.
    Blend,
    /// Alembic cache.
    Abc,
    /// Filmbox interchange file.
    Fbx,
    /// Universal Scene Description binary file.
    Usd,
    /// Universal Scene Description ASCII file.
    Usda,
    /// Universal Scene Description crate.
    Usdc,
    /// Universal Scene Description archive.
    Usdz,
}

impl OutputFormat {
    /// Every supported output format in the stable CLI order.
    pub const ALL: &'static [Self] = &[
        Self::Obj,
        Self::Stl,
        Self::Ply,
        Self::Glb,
        Self::Gltf,
        Self::Sdf,
        Self::Blend,
        Self::Abc,
        Self::Fbx,
        Self::Usd,
        Self::Usda,
        Self::Usdc,
        Self::Usdz,
    ];

    /// Return the canonical lowercase format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Obj => "obj",
            Self::Stl => "stl",
            Self::Ply => "ply",
            Self::Glb => "glb",
            Self::Gltf => "gltf",
            Self::Sdf => "sdf",
            Self::Blend => "blend",
            Self::Abc => "abc",
            Self::Fbx => "fbx",
            Self::Usd => "usd",
            Self::Usda => "usda",
            Self::Usdc => "usdc",
            Self::Usdz => "usdz",
        }
    }
}

impl fmt::Display for OutputFormat {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for OutputFormat {
    type Err = ParseOutputFormatError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|format| format.as_str() == input)
            .ok_or_else(|| ParseOutputFormatError {
                input: input.to_owned(),
            })
    }
}

/// Error returned when a string is not a canonical output format name.
#[must_use]
#[derive(Clone, Debug, Eq, PartialEq, ThisError)]
#[error("unknown output format {input:?}")]
pub struct ParseOutputFormatError {
    /// The unrecognized input, retained as owned text.
    input: String,
}

/// Translation, XYZ Euler rotation in radians, and nonzero scale applied to geometry.
///
/// This fixed value record intentionally supports struct update syntax with
/// [`Default`]. Call [`Transform::validate`] before using caller-supplied values.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transform {
    /// Translation in meters, in right-handed Z-up coordinates.
    pub translation: [f64; 3],
    /// XYZ Euler angles in radians.
    pub rotation_xyz: [f64; 3],
    /// Per-axis scale; every component must be finite and nonzero.
    pub scale: [f64; 3],
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            translation: [0.0; 3],
            rotation_xyz: [0.0; 3],
            scale: [1.0; 3],
        }
    }
}

impl Transform {
    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] when a component is non-finite or a
    /// scale component is zero.
    pub fn validate(&self) -> Result<()> {
        if self
            .translation
            .iter()
            .chain(&self.rotation_xyz)
            .chain(&self.scale)
            .any(|v| !v.is_finite())
        {
            return Err(Error::InvalidRecipe(
                "transform values must be finite".into(),
            ));
        }
        if self.scale.contains(&0.0) {
            return Err(Error::InvalidRecipe(
                "transform scale components must be nonzero".into(),
            ));
        }
        Ok(())
    }
}

/// Triangle mesh with optional per-position normals and texture coordinates.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mesh {
    /// Vertex positions in meters and right-handed Z-up coordinates.
    pub positions: Vec<[f64; 3]>,
    /// Triangle vertex indices into [`Mesh::positions`].
    pub triangles: Vec<[u32; 3]>,
    /// Optional normals, either empty or one per position.
    #[serde(default)]
    pub normals: Vec<[f64; 3]>,
    /// Optional UV coordinates, either empty or one per position.
    #[serde(default)]
    pub uvs: Vec<[f64; 2]>,
}

impl Mesh {
    /// Create a mesh without optional normals or texture coordinates.
    ///
    /// Assign [`Mesh::normals`] or [`Mesh::uvs`] afterward when needed. This
    /// constructor does not validate the data; call [`Mesh::validate`].
    #[must_use]
    pub fn new(positions: Vec<[f64; 3]>, triangles: Vec<[u32; 3]>) -> Self {
        Self {
            positions,
            triangles,
            normals: Vec::new(),
            uvs: Vec::new(),
        }
    }

    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] when values are non-finite, optional
    /// attributes have the wrong length, or a triangle index is out of range.
    pub fn validate(&self) -> Result<()> {
        self.validate_cancellable(&CancellationToken::new())
    }

    /// Validate the mesh while checking cooperative cancellation every 1,024
    /// values or triangles.
    ///
    /// # Errors
    ///
    /// Returns the same validation errors as [`Mesh::validate`], or
    /// [`Error::Cancelled`] when `cancellation` is cancelled.
    pub fn validate_cancellable(&self, cancellation: &CancellationToken) -> Result<()> {
        cancellation.check()?;
        validate_finite_values(self.positions.iter().flatten(), cancellation)?;
        validate_finite_values(self.normals.iter().flatten(), cancellation)?;
        validate_finite_values(self.uvs.iter().flatten(), cancellation)?;
        self.validate_attribute_lengths()?;
        self.validate_triangle_indices(cancellation)
    }

    fn validate_attribute_lengths(&self) -> Result<()> {
        if !self.normals.is_empty() && self.normals.len() != self.positions.len() {
            return Err(Error::InvalidRecipe(
                "mesh normals must be empty or match positions".into(),
            ));
        }
        if !self.uvs.is_empty() && self.uvs.len() != self.positions.len() {
            return Err(Error::InvalidRecipe(
                "mesh UVs must be empty or match positions".into(),
            ));
        }
        Ok(())
    }

    fn validate_triangle_indices(&self, cancellation: &CancellationToken) -> Result<()> {
        let vertex_count = u32::try_from(self.positions.len()).map_err(|_| {
            Error::InvalidRecipe("mesh has more positions than u32 indices can address".into())
        })?;
        for (triangle_index, triangle) in self.triangles.iter().enumerate() {
            check_periodically(cancellation, triangle_index)?;
            if let Some(index) = triangle.iter().find(|&&index| index >= vertex_count) {
                return Err(Error::InvalidRecipe(format!(
                    "mesh index {index} is out of bounds for {} positions",
                    self.positions.len()
                )));
            }
        }
        cancellation.check()
    }
}

const VALIDATION_CHECK_INTERVAL: usize = 1024;

fn validate_finite_values<'a>(
    values: impl Iterator<Item = &'a f64>,
    cancellation: &CancellationToken,
) -> Result<()> {
    for (index, value) in values.enumerate() {
        check_periodically(cancellation, index)?;
        if !value.is_finite() {
            return Err(Error::InvalidRecipe("mesh values must be finite".into()));
        }
    }
    Ok(())
}

fn check_periodically(cancellation: &CancellationToken, index: usize) -> Result<()> {
    if index.is_multiple_of(VALIDATION_CHECK_INTERVAL) {
        cancellation.check()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Mesh;
    use crate::{CancellationToken, Error};

    #[test]
    fn cancellable_validation_matches_regular_validation() {
        let mesh = Mesh::new(
            vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            vec![[0, 1, 2]],
        );
        assert!(mesh.validate().is_ok());
        assert!(mesh.validate_cancellable(&CancellationToken::new()).is_ok());

        let invalid = Mesh::new(vec![[0.0, 0.0, 0.0]], vec![[0, 0, 1]]);
        assert_eq!(
            invalid.validate().map_err(|error| error.to_string()),
            invalid
                .validate_cancellable(&CancellationToken::new())
                .map_err(|error| error.to_string())
        );
    }

    #[test]
    fn cancellable_validation_observes_cancelled_token() {
        let mesh = Mesh::new(vec![[0.0; 3]], Vec::new());
        let cancellation = CancellationToken::new();
        cancellation.cancel();
        assert!(matches!(
            mesh.validate_cancellable(&cancellation),
            Err(Error::Cancelled)
        ));
    }
}

/// Geometry supplied as a portable graph, inline mesh, or imported file.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum GeometrySource {
    /// A portable graph definition, validated by [`AssetRecipe::validate`].
    Graph {
        /// Graph definition evaluated by a compatible generator.
        graph: Graph,
    },
    /// Inline triangle mesh data.
    Mesh {
        /// Mesh positions, triangles, and optional attributes.
        mesh: Mesh,
    },
    /// A file path resolved by the selected generator.
    Import {
        /// Nonempty path, interpreted from the process working directory.
        path: PathBuf,
    },
}

/// Named recipe object with geometry and optional transform and material reference.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectSpec {
    /// Nonempty object name, unique within the recipe.
    pub name: String,
    /// Source geometry for this object.
    pub geometry: GeometrySource,
    /// Transform applied to the object's source geometry.
    #[serde(default)]
    pub transform: Transform,
    /// Key in the recipe's `materials` map, if present.
    #[serde(default)]
    pub material: Option<String>,
}

impl ObjectSpec {
    /// Create an object with the identity transform and no material reference.
    ///
    /// This constructor does not validate the data; call
    /// [`AssetRecipe::validate`] after assembling the recipe.
    #[must_use]
    pub fn new(name: impl Into<String>, geometry: GeometrySource) -> Self {
        Self {
            name: name.into(),
            geometry,
            transform: Transform::default(),
            material: None,
        }
    }
}

/// Bounded base color and metallic/roughness material parameters.
///
/// Defaults are opaque light gray (`[0.8, 0.8, 0.8, 1.0]`), nonmetallic
/// (`0.0`), and medium roughness (`0.5`).
///
/// This fixed value record intentionally supports struct update syntax with
/// [`Default`]. Call [`Material::validate`] before using caller-supplied values.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Material {
    /// RGBA base color; every component is in `[0, 1]`.
    pub base_color: [f64; 4],
    /// Metallic factor in `[0, 1]`.
    pub metallic: f64,
    /// Roughness factor in `[0, 1]`.
    pub roughness: f64,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            base_color: [0.8, 0.8, 0.8, 1.0],
            metallic: 0.0,
            roughness: 0.5,
        }
    }
}

impl Material {
    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] when a value is non-finite or outside
    /// the supported `[0, 1]` range.
    pub fn validate(&self) -> Result<()> {
        if self
            .base_color
            .iter()
            .chain([&self.metallic, &self.roughness])
            .any(|v| !v.is_finite())
        {
            return Err(Error::InvalidRecipe(
                "material values must be finite".into(),
            ));
        }
        if self.base_color.iter().any(|v| !(0.0..=1.0).contains(v))
            || !(0.0..=1.0).contains(&self.metallic)
            || !(0.0..=1.0).contains(&self.roughness)
        {
            return Err(Error::InvalidRecipe(
                "material color, metallic, and roughness must be in [0, 1]".into(),
            ));
        }
        Ok(())
    }
}

/// Versioned asset recipe with geometry, material references, and metadata.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetRecipe {
    /// Recipe schema version; currently [`AssetRecipe::SCHEMA_VERSION`].
    pub schema_version: u32,
    /// Nonempty recipe name without control characters.
    pub name: String,
    /// Broad asset classification.
    pub kind: AssetKind,
    /// Generator registry ID requested for this recipe.
    pub generator: String,
    /// Ordered objects that make up the recipe.
    pub objects: Vec<ObjectSpec>,
    /// Materials keyed by recipe-local material name.
    #[serde(default)]
    pub materials: BTreeMap<String, Material>,
    /// String metadata carried through generation where supported.
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
    /// Generator-specific values keyed as `namespace:name`. Each side must be
    /// nonempty and contain only lowercase ASCII letters, digits, `_`, `-`, or
    /// `.`.
    #[serde(default)]
    pub extensions: BTreeMap<String, serde_json::Value>,
}

impl AssetRecipe {
    /// Current recipe schema version.
    pub const SCHEMA_VERSION: u32 = 1;

    /// Create a schema-version 1 recipe with empty material, metadata, and
    /// extension maps.
    ///
    /// This constructor does not validate the data; call [`Self::validate`]
    /// before passing externally supplied parameters to a generator.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        kind: AssetKind,
        generator: impl Into<String>,
        objects: Vec<ObjectSpec>,
    ) -> Self {
        Self {
            schema_version: Self::SCHEMA_VERSION,
            name: name.into(),
            kind,
            generator: generator.into(),
            objects,
            materials: BTreeMap::new(),
            metadata: BTreeMap::new(),
            extensions: BTreeMap::new(),
        }
    }

    /// Create a schema-version 1 recipe containing one native cube graph.
    ///
    /// This constructs a recipe; call [`validate`](Self::validate) before
    /// passing externally supplied parameters to a generator.
    ///
    /// ```
    /// use simforge_core::{AssetRecipe, GenerationLimits};
    ///
    /// let recipe = AssetRecipe::cube("box", [1.0, 2.0, 3.0]);
    /// recipe
    ///     .validate(&GenerationLimits::default())
    ///     .expect("cube recipe is valid");
    /// ```
    #[must_use]
    pub fn cube(name: impl Into<String>, size: [f64; 3]) -> Self {
        let name = name.into();
        let mut nodes = BTreeMap::new();
        nodes.insert("cube".to_owned(), Operation::Cube { size });
        Self {
            schema_version: Self::SCHEMA_VERSION,
            name: name.clone(),
            kind: AssetKind::Model,
            generator: "native".into(),
            objects: vec![ObjectSpec {
                name,
                geometry: GeometrySource::Graph {
                    graph: Graph::new(nodes, "cube"),
                },
                transform: Transform::default(),
                material: None,
            }],
            materials: BTreeMap::new(),
            metadata: BTreeMap::new(),
            extensions: BTreeMap::new(),
        }
    }

    /// Validate the recipe and its declared graph or mesh geometry under `limits`.
    ///
    /// Import paths are checked for non-emptiness here. The engine resolves and
    /// reads declared files when generating.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] when the schema, names, material
    /// references, geometry, extensions, or configured limits are invalid, or
    /// [`Error::Graph`] when an embedded graph fails validation.
    pub fn validate(&self, limits: &GenerationLimits) -> Result<()> {
        validate_recipe_header(self, limits)?;
        let graph_limits = recipe_graph_limits(limits);
        validate_recipe_objects(self, limits, &graph_limits)?;
        validate_recipe_materials(self)?;
        validate_recipe_extensions(self)
    }
}

fn validate_recipe_header(recipe: &AssetRecipe, limits: &GenerationLimits) -> Result<()> {
    if recipe.schema_version != AssetRecipe::SCHEMA_VERSION {
        return Err(Error::InvalidRecipe(format!(
            "unsupported recipe schema version {}",
            recipe.schema_version
        )));
    }
    validate_name("recipe", &recipe.name)?;
    if recipe.generator.trim().is_empty() {
        return Err(Error::InvalidRecipe(
            "generator ID must not be empty".into(),
        ));
    }
    if recipe.objects.len() > limits.max_objects {
        return Err(Error::InvalidRecipe(
            "object count exceeds generation limit".into(),
        ));
    }
    Ok(())
}

fn recipe_graph_limits(limits: &GenerationLimits) -> GraphLimits {
    GraphLimits {
        max_nodes: limits.graph.max_nodes,
        max_edges: limits.graph.max_edges,
        max_depth: limits.graph.max_depth,
        max_vertices: limits.graph.max_vertices.min(limits.max_vertices),
        max_triangles: limits.graph.max_triangles.min(limits.max_triangles),
    }
}

fn validate_recipe_objects(
    recipe: &AssetRecipe,
    limits: &GenerationLimits,
    graph_limits: &GraphLimits,
) -> Result<()> {
    let mut object_names = BTreeSet::new();
    let (mut total_vertices, mut total_triangles) = (0usize, 0usize);
    for object in &recipe.objects {
        let counts = validate_recipe_object(recipe, object, &mut object_names, graph_limits)?;
        add_recipe_geometry_counts(&mut total_vertices, &mut total_triangles, counts, limits)?;
    }
    Ok(())
}

fn validate_recipe_object<'a>(
    recipe: &AssetRecipe,
    object: &'a ObjectSpec,
    object_names: &mut BTreeSet<&'a str>,
    graph_limits: &GraphLimits,
) -> Result<(usize, usize)> {
    validate_name("object", &object.name)?;
    if !object_names.insert(&object.name) {
        return Err(Error::InvalidRecipe(format!(
            "duplicate object name {:?}",
            object.name
        )));
    }
    object.transform.validate()?;
    validate_recipe_object_material(recipe, object)?;
    validate_recipe_object_geometry(object, graph_limits)
}

fn validate_recipe_object_geometry(
    object: &ObjectSpec,
    graph_limits: &GraphLimits,
) -> Result<(usize, usize)> {
    match &object.geometry {
        GeometrySource::Graph { graph } => {
            let analysis = graph.validate(graph_limits)?;
            Ok((analysis.estimated_vertices, analysis.estimated_triangles))
        }
        GeometrySource::Mesh { mesh } => {
            mesh.validate()?;
            Ok((mesh.positions.len(), mesh.triangles.len()))
        }
        GeometrySource::Import { path } if path.as_os_str().is_empty() => {
            Err(Error::InvalidRecipe("import path must not be empty".into()))
        }
        GeometrySource::Import { .. } => Ok((0, 0)),
    }
}

fn add_recipe_geometry_counts(
    total_vertices: &mut usize,
    total_triangles: &mut usize,
    (vertices, triangles): (usize, usize),
    limits: &GenerationLimits,
) -> Result<()> {
    *total_vertices = total_vertices
        .checked_add(vertices)
        .ok_or_else(|| Error::InvalidRecipe("recipe vertex count overflow".into()))?;
    *total_triangles = total_triangles
        .checked_add(triangles)
        .ok_or_else(|| Error::InvalidRecipe("recipe triangle count overflow".into()))?;
    if *total_vertices > limits.max_vertices {
        return Err(Error::InvalidRecipe(
            "recipe vertex count exceeds generation limit".into(),
        ));
    }
    if *total_triangles > limits.max_triangles {
        return Err(Error::InvalidRecipe(
            "recipe triangle count exceeds generation limit".into(),
        ));
    }
    Ok(())
}

fn validate_recipe_object_material(recipe: &AssetRecipe, object: &ObjectSpec) -> Result<()> {
    if let Some(material) = &object.material
        && !recipe.materials.contains_key(material)
    {
        return Err(Error::InvalidRecipe(format!(
            "object {:?} references missing material {material:?}",
            object.name
        )));
    }
    Ok(())
}

fn validate_recipe_materials(recipe: &AssetRecipe) -> Result<()> {
    for material in recipe.materials.values() {
        material.validate()?;
    }
    Ok(())
}

fn validate_recipe_extensions(recipe: &AssetRecipe) -> Result<()> {
    for key in recipe.extensions.keys() {
        let valid = key.split_once(':').is_some_and(|(namespace, name)| {
            !namespace.is_empty()
                && !name.is_empty()
                && namespace.bytes().chain(name.bytes()).all(|byte| {
                    byte.is_ascii_lowercase()
                        || byte.is_ascii_digit()
                        || matches!(byte, b'_' | b'-' | b'.')
                })
        });
        if !valid {
            return Err(Error::InvalidRecipe(format!(
                "invalid extension key {key:?}"
            )));
        }
    }
    Ok(())
}

impl AssetRecipe {
    /// Reject extension entries not explicitly claimed by the selected generator.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Unsupported`] when an extension is absent from
    /// `supported`.
    pub fn validate_extensions(&self, supported: &[String]) -> Result<()> {
        if let Some(key) = self
            .extensions
            .keys()
            .find(|key| !supported.iter().any(|s| s == *key))
        {
            return Err(Error::Unsupported(format!(
                "generator {:?} does not support extension {key:?}",
                self.generator
            )));
        }
        Ok(())
    }

    /// Return a versioned digest of this recipe's serialized JSON.
    ///
    /// The digest uses the recipe schema version and stable map key ordering.
    /// It does not include generator implementation files or imported file
    /// contents; the engine adds its own declared-input identity to cache keys.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Json`] if serializing the recipe fails.
    pub fn canonical_hash(&self) -> Result<String> {
        let bytes = serde_json::to_vec(self)?;
        Ok(seed::versioned_hash(
            b"simforge.asset-recipe",
            self.schema_version,
            &bytes,
        ))
    }
}

pub(crate) fn validate_name(kind: &str, name: &str) -> Result<()> {
    if name.trim().is_empty() || name.chars().any(char::is_control) {
        return Err(Error::InvalidRecipe(format!(
            "{kind} name must be nonempty and contain no control characters"
        )));
    }
    Ok(())
}
