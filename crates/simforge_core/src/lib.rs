//! Portable contracts shared by `SimForge` generators and orchestration crates.
//!
//! Recipes and generated data are validated against [`GenerationLimits`]. A
//! [`Generator`] declares its formats and version through [`GeneratorDescriptor`]
//! and receives a [`GenerationRequest`] for each variant. The engine uses the
//! descriptor and declared input files when identifying cached output.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fmt;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use serde::{Deserialize, Serialize};
use simforge_graph::{Graph, GraphLimits, Operation};
use thiserror::Error as ThisError;

/// Re-export of the portable graph contract types and validation API.
pub use simforge_graph;

/// Errors returned by portable validation and generation contracts.
#[must_use]
#[non_exhaustive]
#[derive(Debug, ThisError)]
pub enum Error {
    /// Recipe structure, values, or configured limits are invalid.
    #[error("invalid recipe: {0}")]
    InvalidRecipe(String),
    /// The requested operation is valid structurally but unsupported here.
    #[error("unsupported: {0}")]
    Unsupported(String),
    /// A backend could not complete its operation.
    #[error("backend error: {0}")]
    Backend(String),
    /// A cached result failed validation or cache I/O.
    #[error("cache error: {0}")]
    Cache(String),
    /// Cooperative cancellation was observed.
    #[error("operation cancelled")]
    Cancelled,
    /// An underlying filesystem operation failed.
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    /// JSON encoding or decoding failed.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    /// Portable graph validation failed.
    #[error("graph error: {0}")]
    Graph(#[from] simforge_graph::GraphError),
}

/// Result type used by the core contracts, defaulting to [`Error`].
pub type Result<T, E = Error> = std::result::Result<T, E>;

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
        if self.positions.iter().flatten().any(|v| !v.is_finite())
            || self.normals.iter().flatten().any(|v| !v.is_finite())
            || self.uvs.iter().flatten().any(|v| !v.is_finite())
        {
            return Err(Error::InvalidRecipe("mesh values must be finite".into()));
        }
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
        let vertex_count = u32::try_from(self.positions.len()).map_err(|_| {
            Error::InvalidRecipe("mesh has more positions than u32 indices can address".into())
        })?;
        if let Some(index) = self
            .triangles
            .iter()
            .flatten()
            .find(|&&i| i >= vertex_count)
        {
            return Err(Error::InvalidRecipe(format!(
                "mesh index {index} is out of bounds for {} positions",
                self.positions.len()
            )));
        }
        Ok(())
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
        if self.schema_version != Self::SCHEMA_VERSION {
            return Err(Error::InvalidRecipe(format!(
                "unsupported recipe schema version {}",
                self.schema_version
            )));
        }
        validate_name("recipe", &self.name)?;
        if self.generator.trim().is_empty() {
            return Err(Error::InvalidRecipe(
                "generator ID must not be empty".into(),
            ));
        }
        if self.objects.len() > limits.max_objects {
            return Err(Error::InvalidRecipe(
                "object count exceeds generation limit".into(),
            ));
        }
        let graph_limits = GraphLimits {
            max_nodes: limits.graph.max_nodes,
            max_edges: limits.graph.max_edges,
            max_depth: limits.graph.max_depth,
            max_vertices: limits.graph.max_vertices.min(limits.max_vertices),
            max_triangles: limits.graph.max_triangles.min(limits.max_triangles),
        };
        let mut object_names = BTreeSet::new();
        let (mut total_vertices, mut total_triangles) = (0usize, 0usize);
        for object in &self.objects {
            validate_name("object", &object.name)?;
            if !object_names.insert(&object.name) {
                return Err(Error::InvalidRecipe(format!(
                    "duplicate object name {:?}",
                    object.name
                )));
            }
            object.transform.validate()?;
            if let Some(material) = &object.material
                && !self.materials.contains_key(material)
            {
                return Err(Error::InvalidRecipe(format!(
                    "object {:?} references missing material {material:?}",
                    object.name
                )));
            }
            let (vertices, triangles) = match &object.geometry {
                GeometrySource::Graph { graph } => {
                    let analysis = graph.validate(&graph_limits)?;
                    (analysis.estimated_vertices, analysis.estimated_triangles)
                }
                GeometrySource::Mesh { mesh } => {
                    mesh.validate()?;
                    (mesh.positions.len(), mesh.triangles.len())
                }
                GeometrySource::Import { path } => {
                    if path.as_os_str().is_empty() {
                        return Err(Error::InvalidRecipe("import path must not be empty".into()));
                    }
                    (0, 0)
                }
            };
            total_vertices = total_vertices
                .checked_add(vertices)
                .ok_or_else(|| Error::InvalidRecipe("recipe vertex count overflow".into()))?;
            total_triangles = total_triangles
                .checked_add(triangles)
                .ok_or_else(|| Error::InvalidRecipe("recipe triangle count overflow".into()))?;
            if total_vertices > limits.max_vertices {
                return Err(Error::InvalidRecipe(
                    "recipe vertex count exceeds generation limit".into(),
                ));
            }
            if total_triangles > limits.max_triangles {
                return Err(Error::InvalidRecipe(
                    "recipe triangle count exceeds generation limit".into(),
                ));
            }
        }
        for material in self.materials.values() {
            material.validate()?;
        }
        for key in self.extensions.keys() {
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
        Ok(versioned_hash(
            b"simforge.asset-recipe",
            self.schema_version,
            &bytes,
        ))
    }
}

fn validate_name(kind: &str, name: &str) -> Result<()> {
    if name.trim().is_empty() || name.chars().any(char::is_control) {
        return Err(Error::InvalidRecipe(format!(
            "{kind} name must be nonempty and contain no control characters"
        )));
    }
    Ok(())
}

#[allow(clippy::cast_possible_truncation)] // Supported Rust targets have usize no wider than u64.
fn versioned_hash(domain: &[u8], version: u32, bytes: &[u8]) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"simforge\0");
    hasher.update(&(domain.len() as u64).to_le_bytes());
    hasher.update(domain);
    hasher.update(&version.to_le_bytes());
    hasher.update(&(bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
    hasher.finalize().to_hex().to_string()
}

/// Unsigned deterministic random seed.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Seed(
    /// Raw unsigned seed value.
    pub u64,
);

impl Seed {
    /// Derive a deterministic seed from this seed, a domain string, and an index.
    #[must_use]
    pub fn derive(self, domain: &str, index: u64) -> Self {
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"simforge.seed\0v1\0");
        hasher.update(&self.0.to_le_bytes());
        hasher.update(&(domain.len() as u64).to_le_bytes());
        hasher.update(domain.as_bytes());
        hasher.update(&index.to_le_bytes());
        let mut bytes = [0; 8];
        bytes.copy_from_slice(&hasher.finalize().as_bytes()[..8]);
        Self(u64::from_le_bytes(bytes))
    }

    /// Return a deterministic sample in `[0, 1)` with 53 bits of precision.
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // The shifted value has at most 53 significant bits.
    pub fn unit_f64(self, domain: &str, index: u64) -> f64 {
        let derived = self.derive(domain, index);
        ((derived.0 >> 11) as f64) * (1.0 / ((1_u64 << 53) as f64))
    }

    /// Add a variant offset, returning [`Error::InvalidRecipe`] on overflow.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] when the addition overflows `u64`.
    pub fn checked_add(self, offset: u64) -> Result<Self> {
        self.0
            .checked_add(offset)
            .map(Self)
            .ok_or_else(|| Error::InvalidRecipe("seed range overflows u64".into()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// Axis-aligned bounds in right-handed Z-up coordinates, in meters.
pub struct Bounds {
    /// Minimum coordinate on each axis.
    pub min: [f64; 3],
    /// Maximum coordinate on each axis.
    pub max: [f64; 3],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// Aggregate object and geometry counts with optional scene bounds.
///
/// This report record intentionally supports struct update syntax with
/// [`Default`].
pub struct GeometryStats {
    /// Number of mesh objects.
    pub objects: usize,
    /// Total number of mesh positions, including unused positions.
    pub vertices: usize,
    /// Total number of triangle entries.
    pub triangles: usize,
    /// Bounds over all mesh positions, absent when there are no positions.
    pub bounds: Option<Bounds>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// Mesh, name, and optional inline material for a scene object.
#[non_exhaustive]
pub struct MeshObject {
    /// Nonempty object name, unique within its scene.
    pub name: String,
    /// Geometry for this object.
    pub mesh: Mesh,
    /// Material values attached to this object, if present.
    pub material: Option<Material>,
}

impl MeshObject {
    /// Create a named mesh object without an inline material.
    ///
    /// Assign [`MeshObject::material`] afterward when needed. This constructor
    /// does not validate the data; call [`Scene::validate`].
    #[must_use]
    pub fn new(name: impl Into<String>, mesh: Mesh) -> Self {
        Self {
            name: name.into(),
            mesh,
            material: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// Collection of mesh objects used by generators and exporters.
///
/// This collection intentionally supports struct update syntax with
/// [`Default`]. Call [`Scene::validate`] before exporting caller-supplied data.
pub struct Scene {
    /// Scene objects in output order.
    pub objects: Vec<MeshObject>,
}

impl Scene {
    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] when an object, mesh, or material is
    /// invalid, or when geometry counts overflow.
    pub fn validate(&self) -> Result<GeometryStats> {
        let mut stats = GeometryStats::default();
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        let mut has_points = false;
        let mut names = BTreeSet::new();
        for object in &self.objects {
            validate_name("object", &object.name)?;
            if !names.insert(&object.name) {
                return Err(Error::InvalidRecipe(format!(
                    "duplicate scene object name {:?}",
                    object.name
                )));
            }
            object.mesh.validate()?;
            if let Some(m) = &object.material {
                m.validate()?;
            }
            stats.objects = stats
                .objects
                .checked_add(1)
                .ok_or_else(|| Error::InvalidRecipe("scene object count overflow".into()))?;
            stats.vertices = stats
                .vertices
                .checked_add(object.mesh.positions.len())
                .ok_or_else(|| Error::InvalidRecipe("scene vertex count overflow".into()))?;
            stats.triangles = stats
                .triangles
                .checked_add(object.mesh.triangles.len())
                .ok_or_else(|| Error::InvalidRecipe("scene triangle count overflow".into()))?;
            for p in &object.mesh.positions {
                has_points = true;
                for axis in 0..3 {
                    min[axis] = min[axis].min(p[axis]);
                    max[axis] = max[axis].max(p[axis]);
                }
            }
        }
        stats.bounds = has_points.then_some(Bounds { min, max });
        Ok(stats)
    }

    /// # Errors
    ///
    /// Returns the same validation errors as [`Scene::validate`].
    pub fn metrics(&self) -> Result<GeometryStats> {
        self.validate()
    }
}

/// Per-generation bounds applied by recipe validation and the engine.
///
/// The defaults cap graph size, geometry counts, artifacts, declared input bytes,
/// and batch variants. These checks bound accepted inputs and outputs; they are
/// not operating-system memory or disk quotas for backend work.
///
/// This options record intentionally supports struct update syntax with
/// [`Default`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GenerationLimits {
    /// Limits for each graph embedded in the recipe.
    pub graph: GraphLimits,
    /// Maximum recipe or scene object count.
    pub max_objects: usize,
    /// Maximum total vertices across recipe objects.
    pub max_vertices: usize,
    /// Maximum total triangles across recipe objects.
    pub max_triangles: usize,
    /// Maximum aggregate bytes of produced artifacts.
    pub max_artifact_bytes: u64,
    /// Maximum aggregate bytes of declared input files.
    pub max_input_bytes: u64,
    /// Maximum number of generated variants or batch jobs.
    pub max_variants: u32,
}

impl Default for GenerationLimits {
    fn default() -> Self {
        Self {
            graph: GraphLimits {
                max_nodes: 10_000,
                max_edges: 100_000,
                max_depth: 512,
                max_vertices: 10_000_000,
                max_triangles: 20_000_000,
            },
            max_objects: 10_000,
            max_vertices: 10_000_000,
            max_triangles: 20_000_000,
            max_artifact_bytes: 4 * 1024 * 1024 * 1024,
            max_input_bytes: 1024 * 1024 * 1024,
            max_variants: 10_000,
        }
    }
}

#[derive(Clone, Debug, Default)]
/// Cloneable shared signal for cooperative cancellation.
pub struct CancellationToken(Arc<AtomicBool>);

impl CancellationToken {
    /// Create a token that is not cancelled.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Mark this shared token as cancelled. Cancellation is cooperative.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }
    /// Return whether cancellation has been requested.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
    /// Return [`Error::Cancelled`] if cancellation has been requested.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Cancelled`] when cancellation has been requested.
    pub fn check(&self) -> Result<()> {
        if self.is_cancelled() {
            Err(Error::Cancelled)
        } else {
            Ok(())
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
/// Declared execution arrangement for a generator.
pub enum ExecutionModel {
    /// The generator runs in the caller's process.
    InProcess,
    /// The descriptor identifies an isolated-process execution model.
    ///
    /// This value alone does not create or manage a process.
    IsolatedProcess,
}

/// Stable identity and advertised capabilities of a generator.
///
/// Change `version` when output behavior changes. `formats` lists encodings the
/// generator accepts; it does not certify compatibility with every consumer.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct GeneratorDescriptor {
    /// Stable registry ID, matched against [`AssetRecipe::generator`].
    pub id: String,
    /// Version changed when output behavior changes.
    pub version: String,
    /// Formats accepted by this generator.
    pub formats: Vec<OutputFormat>,
    /// Declared execution arrangement; does not itself create a worker.
    pub execution: ExecutionModel,
}

impl GeneratorDescriptor {
    /// Create a generator identity and its advertised capabilities.
    ///
    /// This constructor does not validate the values. The engine checks the
    /// ID and version during registration and checks identity and formats when
    /// generating.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        version: impl Into<String>,
        formats: Vec<OutputFormat>,
        execution: ExecutionModel,
    ) -> Self {
        Self {
            id: id.into(),
            version: version.into(),
            formats,
            execution,
        }
    }
}

/// A requested file and its declared output format, relative to the staging directory.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct ProducedArtifact {
    /// Relative path inside the request's staging directory.
    pub path: PathBuf,
    /// Format declared for this file.
    pub format: OutputFormat,
}

impl ProducedArtifact {
    /// Create a produced file declaration relative to the staging directory.
    ///
    /// This constructor does not validate the path or format. The engine checks
    /// produced files and requested-format coverage before publication.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>, format: OutputFormat) -> Self {
        Self {
            path: path.into(),
            format,
        }
    }
}

/// Result returned by a generator after writing artifacts to its staging directory.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationOutput {
    /// Files produced inside the request's staging directory.
    pub artifacts: Vec<ProducedArtifact>,
    /// Backend-reported geometry counts and optional bounds.
    pub metrics: GeometryStats,
    /// String metadata copied into the published manifest.
    pub metadata: BTreeMap<String, String>,
}

impl GenerationOutput {
    /// Create a generation result with empty metadata.
    ///
    /// Assign [`GenerationOutput::metadata`] afterward when needed. This
    /// constructor does not validate the result; the engine checks metrics and
    /// artifacts before publication.
    #[must_use]
    pub fn new(artifacts: Vec<ProducedArtifact>, metrics: GeometryStats) -> Self {
        Self {
            artifacts,
            metrics,
            metadata: BTreeMap::new(),
        }
    }
}

/// Borrowed inputs for one generator invocation.
///
/// The engine owns the request data and staging directory for the duration of
/// [`Generator::generate`]. A backend should check `cancellation` during long
/// work; the engine also checks it between its own stages.
#[derive(Debug)]
#[non_exhaustive]
pub struct GenerationRequest<'a> {
    /// Validated recipe for this variant.
    pub recipe: &'a AssetRecipe,
    /// Fresh engine-owned directory in which to write artifacts.
    pub output_dir: &'a Path,
    /// Requested output formats, sorted by the engine.
    pub formats: &'a [OutputFormat],
    /// Seed for this variant.
    pub seed: Seed,
    /// Limits applied to this generation.
    pub limits: &'a GenerationLimits,
    /// Shared cooperative cancellation signal.
    pub cancellation: &'a CancellationToken,
}

impl<'a> GenerationRequest<'a> {
    /// Borrow the inputs and limits for one generator invocation.
    ///
    /// This constructor only groups borrowed values. The engine validates the
    /// recipe and limits before invoking a generator.
    #[must_use]
    pub fn new(
        recipe: &'a AssetRecipe,
        output_dir: &'a Path,
        formats: &'a [OutputFormat],
        seed: Seed,
        limits: &'a GenerationLimits,
        cancellation: &'a CancellationToken,
    ) -> Self {
        Self {
            recipe,
            output_dir,
            formats,
            seed,
            limits,
            cancellation,
        }
    }
}

/// Backend interface registered with the generation engine.
///
/// Implementations run on the caller thread. They receive a fresh staging
/// directory and must declare every external input that can affect output.
pub trait Generator {
    /// Return this generator's current identity and advertised formats.
    ///
    /// The engine normalizes duplicate format entries during registration and
    /// generation. The descriptor ID must match the recipe's `generator` field.
    fn descriptor(&self) -> GeneratorDescriptor;

    /// Generate one variant into the supplied fresh staging directory.
    ///
    /// Return every produced artifact as a relative path and declared format.
    /// The engine checks paths, requested formats, file sizes, metrics, and
    /// cancellation before publishing the result. Errors are propagated and
    /// the staging directory is discarded.
    ///
    /// # Errors
    ///
    /// Returns a backend-specific error when generation fails.
    fn generate(&self, request: &GenerationRequest<'_>) -> Result<GenerationOutput>;

    /// List every file that may affect this recipe's output.
    ///
    /// The default includes direct geometry imports. Backends that read sidecars,
    /// compound formats, or extension-referenced files must override this method
    /// and return the complete transitive dependency closure. Paths are resolved
    /// from the process working directory by the engine and must identify regular
    /// files. Omitted dependencies are absent from cache identity.
    ///
    /// # Errors
    ///
    /// Returns a backend error when input discovery fails.
    fn input_files(&self, recipe: &AssetRecipe) -> Result<Vec<PathBuf>> {
        Ok(recipe
            .objects
            .iter()
            .filter_map(|object| match &object.geometry {
                GeometrySource::Import { path } => Some(path.clone()),
                GeometrySource::Graph { .. } | GeometrySource::Mesh { .. } => None,
            })
            .collect())
    }

    /// List input files while allowing cancellation during backend discovery.
    ///
    /// The compatibility implementation checks cancellation before and after
    /// `input_files`. Backends with long-running discovery should override this
    /// method and check the token while doing that work.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Cancelled`] when cancellation is requested, or the
    /// error returned by [`Generator::input_files`].
    fn input_files_cancellable(
        &self,
        recipe: &AssetRecipe,
        cancellation: &CancellationToken,
    ) -> Result<Vec<PathBuf>> {
        cancellation.check()?;
        let files = self.input_files(recipe)?;
        cancellation.check()?;
        Ok(files)
    }
}

/// One generated file recorded in a manifest with its format, size, and digest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Artifact {
    /// Relative path within the published generation directory.
    pub path: PathBuf,
    /// Declared encoding of the artifact.
    pub format: OutputFormat,
    /// Artifact byte length.
    pub bytes: u64,
    /// Lowercase BLAKE3 digest of the artifact bytes.
    pub blake3: String,
}

impl Artifact {
    /// Create a manifest entry for one generated file.
    ///
    /// This constructor does not check the path, byte length, or digest. The
    /// engine derives these values from staged files and verifies them when
    /// reusing cached output.
    #[must_use]
    pub fn new(
        path: impl Into<PathBuf>,
        format: OutputFormat,
        bytes: u64,
        blake3: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            format,
            bytes,
            blake3: blake3.into(),
        }
    }
}

/// Versioned record describing one published generation variant.
///
/// `key` is derived by the engine from the recipe, normalized generator
/// descriptor, variant seed, requested formats, limits, and declared input
/// paths and contents. The manifest also records artifact sizes and BLAKE3
/// digests, which are checked when a cache entry is reused.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetManifest {
    /// Manifest schema version.
    pub schema_version: u32,
    /// Engine cache and output identity key.
    pub key: String,
    /// Versioned canonical recipe digest.
    pub recipe_hash: String,
    /// Generator identity and advertised capabilities.
    pub generator: GeneratorDescriptor,
    /// Seed used for this variant.
    pub seed: Seed,
    /// Files published for the requested formats.
    pub artifacts: Vec<Artifact>,
    /// Backend-reported geometry metrics.
    pub metrics: GeometryStats,
    /// String metadata returned by the generator.
    pub metadata: BTreeMap<String, String>,
}

impl AssetManifest {
    /// Create a schema-version 1 manifest with empty metadata.
    ///
    /// Assign [`AssetManifest::metadata`] afterward when needed. This
    /// constructor does not establish engine identity or validate its fields.
    #[must_use]
    pub fn new(
        key: impl Into<String>,
        recipe_hash: impl Into<String>,
        generator: GeneratorDescriptor,
        seed: Seed,
        artifacts: Vec<Artifact>,
        metrics: GeometryStats,
    ) -> Self {
        Self {
            schema_version: 1,
            key: key.into(),
            recipe_hash: recipe_hash.into(),
            generator,
            seed,
            artifacts,
            metrics,
            metadata: BTreeMap::new(),
        }
    }
}

/// Compute a canonical, domain-separated digest for versioned serialized data.
///
/// `domain` and `version` distinguish the contract from other serialized data.
/// Structs should use stable field ordering when their serialized representation
/// is used as an identity.
///
/// # Errors
///
/// Returns [`Error::Json`] if serializing `value` fails.
pub fn canonical_hash(domain: &str, version: u32, value: &impl Serialize) -> Result<String> {
    let bytes = serde_json::to_vec(value)?;
    Ok(versioned_hash(domain.as_bytes(), version, &bytes))
}

#[cfg(test)]
mod extension_key_tests {
    use super::{AssetRecipe, GenerationLimits};

    #[test]
    fn extension_keys_follow_namespace_grammar() {
        for key in ["a:b", "vendor_1:feature-x.v2", "blender:operations"] {
            let mut recipe = AssetRecipe::cube("cube", [1.0; 3]);
            recipe
                .extensions
                .insert(key.into(), serde_json::Value::Null);
            assert!(
                recipe.validate(&GenerationLimits::default()).is_ok(),
                "valid extension key {key:?} was rejected"
            );
        }

        for key in [
            "a:b:c", "a b:c", "a:b c", "a:\tb", ":b", "a:", ":", "A:b", "a:B", "a:b/c", "a:b@c",
        ] {
            let mut recipe = AssetRecipe::cube("cube", [1.0; 3]);
            recipe
                .extensions
                .insert(key.into(), serde_json::Value::Null);
            assert!(
                recipe.validate(&GenerationLimits::default()).is_err(),
                "invalid extension key {key:?} was accepted"
            );
        }
    }
}
