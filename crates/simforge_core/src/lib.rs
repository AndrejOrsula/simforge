//! Portable contracts shared by `SimForge` generators and orchestration crates.
//!
//! Recipes and generated data are validated against [`GenerationLimits`]. A
//! [`Generator`] declares its formats and version through [`GeneratorDescriptor`]
//! and receives a [`GenerationRequest`] for each variant. The engine uses the
//! descriptor and declared input files when identifying cached output.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, io,
    path::{Path, PathBuf},
    str::FromStr,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use serde::{Deserialize, Serialize};
use simforge_graph::{Graph, GraphLimits};
use thiserror::Error as ThisError;

pub use simforge_graph;

/// Errors returned by portable validation and generation contracts.
#[derive(Debug, ThisError)]
pub enum Error {
    #[error("invalid recipe: {0}")]
    InvalidRecipe(String),
    #[error("unsupported: {0}")]
    Unsupported(String),
    #[error("backend error: {0}")]
    Backend(String),
    #[error("cache error: {0}")]
    Cache(String),
    #[error("operation cancelled")]
    Cancelled,
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("graph error: {0}")]
    Graph(#[from] simforge_graph::GraphError),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Stable asset categories used in recipes and manifests.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetKind {
    Geometry,
    Model,
    Scene,
    Material,
    Image,
    Articulation,
}

/// Supported output encodings. Capability is determined by each generator.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputFormat {
    Obj,
    Stl,
    Ply,
    Glb,
    Gltf,
    Sdf,
    Blend,
    Abc,
    Fbx,
    Usd,
    Usda,
    Usdc,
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
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseOutputFormatError {
    input: String,
}

impl fmt::Display for ParseOutputFormatError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "unknown output format {:?}", self.input)
    }
}

impl std::error::Error for ParseOutputFormatError {}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transform {
    pub translation: [f64; 3],
    pub rotation_xyz: [f64; 3],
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mesh {
    pub positions: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
    #[serde(default)]
    pub normals: Vec<[f64; 3]>,
    #[serde(default)]
    pub uvs: Vec<[f64; 2]>,
}

impl Mesh {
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum GeometrySource {
    Graph { graph: Graph },
    Mesh { mesh: Mesh },
    Import { path: PathBuf },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectSpec {
    pub name: String,
    pub geometry: GeometrySource,
    #[serde(default)]
    pub transform: Transform,
    #[serde(default)]
    pub material: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Material {
    pub base_color: [f64; 4],
    pub metallic: f64,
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetRecipe {
    pub schema_version: u32,
    pub name: String,
    pub kind: AssetKind,
    pub generator: String,
    pub objects: Vec<ObjectSpec>,
    #[serde(default)]
    pub materials: BTreeMap<String, Material>,
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
    #[serde(default)]
    pub extensions: BTreeMap<String, serde_json::Value>,
}

impl AssetRecipe {
    pub const SCHEMA_VERSION: u32 = 1;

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
    pub fn cube(name: impl Into<String>, size: [f64; 3]) -> Self {
        let name = name.into();
        let mut nodes = BTreeMap::new();
        nodes.insert("cube".to_owned(), simforge_graph::Operation::Cube { size });
        Self {
            schema_version: Self::SCHEMA_VERSION,
            name: name.clone(),
            kind: AssetKind::Model,
            generator: "native".into(),
            objects: vec![ObjectSpec {
                name,
                geometry: GeometrySource::Graph {
                    graph: Graph {
                        schema_version: 1,
                        nodes,
                        output: "cube".into(),
                    },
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
    /// Returns [`Error::InvalidRecipe`] when the schema, names, references,
    /// geometry, extensions, or configured limits are invalid.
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
            let (namespace, _) = key.split_once(':').ok_or_else(|| {
                Error::InvalidRecipe(format!(
                    "extension key {key:?} must be namespaced as 'namespace:name'"
                ))
            })?;
            if namespace.trim().is_empty() || key[namespace.len() + 1..].trim().is_empty() {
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

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Seed(pub u64);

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
pub struct Bounds {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeometryStats {
    pub objects: usize,
    pub vertices: usize,
    pub triangles: usize,
    pub bounds: Option<Bounds>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeshObject {
    pub name: String,
    pub mesh: Mesh,
    pub material: Option<Material>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GenerationLimits {
    pub graph: GraphLimits,
    pub max_objects: usize,
    pub max_vertices: usize,
    pub max_triangles: usize,
    pub max_artifact_bytes: u64,
    pub max_input_bytes: u64,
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
pub struct GeneratorDescriptor {
    pub id: String,
    pub version: String,
    pub formats: Vec<OutputFormat>,
    pub execution: ExecutionModel,
}

/// A requested file and its declared output format, relative to the staging directory.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProducedArtifact {
    pub path: PathBuf,
    pub format: OutputFormat,
}

/// Result returned by a generator after writing artifacts to its staging directory.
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

/// Borrowed inputs for one generator invocation.
///
/// The engine owns the request data and staging directory for the duration of
/// [`Generator::generate`]. A backend should check `cancellation` during long
/// work; the engine also checks it between its own stages.
#[derive(Debug)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    pub path: PathBuf,
    pub format: OutputFormat,
    pub bytes: u64,
    pub blake3: String,
}

/// Versioned record describing one published generation variant.
///
/// `key` is derived by the engine from the recipe, normalized generator
/// descriptor, variant seed, requested formats, limits, and declared input
/// paths and contents. The manifest also records artifact sizes and BLAKE3
/// digests, which are checked when a cache entry is reused.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetManifest {
    pub schema_version: u32,
    pub key: String,
    pub recipe_hash: String,
    pub generator: GeneratorDescriptor,
    pub seed: Seed,
    pub artifacts: Vec<Artifact>,
    pub metrics: GeometryStats,
    pub metadata: BTreeMap<String, String>,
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
