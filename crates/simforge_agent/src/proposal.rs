//! Validated asset proposals and policy checks.

use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use simforge_core::{AssetRecipe, Error as CoreError, GenerationLimits, GeometrySource};

/// Current version of the proposal envelope.
pub const PROPOSAL_SCHEMA_VERSION: u32 = 1;

/// Provenance describes where a proposal came from. Credential screening checks
/// metadata key names only; metadata values are not screened. Callers must not
/// put secrets in metadata values.
///
/// This is an extensible record. Use [`Default`] or functional record update
/// syntax when constructing it so future fields can retain their defaults.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposalProvenance {
    /// Provider that produced the proposal, when known.
    #[serde(default)]
    pub provider: Option<String>,
    /// Model that produced the proposal, when known.
    #[serde(default)]
    pub model: Option<String>,
    /// Provenance metadata. Credential screening checks key names only, not
    /// values; callers must not put secrets in values.
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

/// A versioned recipe plus optional provenance. Credential screening checks
/// metadata key names only, not values; callers must not put secrets in values.
///
/// This public record is non-exhaustive. Use [`Proposal::new`] to create a
/// proposal with the current schema version and no provenance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(deny_unknown_fields)]
pub struct Proposal {
    /// Version of the proposal envelope.
    pub schema_version: u32,
    /// Asset recipe described by this proposal.
    pub recipe: AssetRecipe,
    /// Optional provenance. Metadata key names are screened for credential-like
    /// terms, but values are not; callers must not put secrets in values.
    #[serde(default)]
    pub provenance: Option<ProposalProvenance>,
}

/// Trust and resource bounds applied before a proposal can be accepted.
///
/// The defaults accept only the `native` generator, deny imports, and allow no
/// extensions. Callers choose the generator and extension allowlists; accepting
/// an extension grants the selected generator/backend authority to interpret
/// it. `allowed_import_roots` confines direct imports only. Blender confines
/// discovered import dependencies to import directories by default, but approved
/// Blender resource extensions have no directory restriction in that backend.
/// Call `Engine::restrict_inputs_to_roots` with the same roots to confine the
/// complete generator-declared closure, including plugin and resource files.
/// Discovery can read files before reporting them; these checks do not sandbox
/// trusted generator code or freeze input files after validation.
///
/// This policy record intentionally supports [`Default`] and functional record
/// update syntax so callers can override selected bounds while retaining the
/// other defaults.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposalPolicy {
    /// Maximum encoded proposal JSON size in bytes.
    pub max_json_bytes: usize,
    /// Geometry and resource limits applied to the recipe.
    pub generation_limits: GenerationLimits,
    /// Generator identifiers accepted by this policy.
    pub allowed_generator_ids: Vec<String>,
    /// Extension namespaces and names accepted by this policy.
    pub allowed_extensions: Vec<String>,
    /// Imports remain denied unless explicitly enabled and confined to roots.
    pub allow_imports: bool,
    /// Roots that direct imported files must remain within after canonicalization.
    pub allowed_import_roots: Vec<PathBuf>,
    /// Maximum combined byte length of provenance strings and metadata.
    pub max_provenance_bytes: usize,
}

impl Default for ProposalPolicy {
    fn default() -> Self {
        Self {
            max_json_bytes: 1_048_576,
            generation_limits: GenerationLimits::default(),
            allowed_generator_ids: vec!["native".to_owned()],
            allowed_extensions: Vec::new(),
            allow_imports: false,
            allowed_import_roots: Vec::new(),
            max_provenance_bytes: 16_384,
        }
    }
}

impl Proposal {
    /// Create a proposal using the current schema version and no provenance.
    ///
    /// This constructor does not validate `recipe`; call [`Self::validate`]
    /// before accepting a proposal under a policy.
    #[must_use]
    pub fn new(recipe: AssetRecipe) -> Self {
        Self {
            schema_version: PROPOSAL_SCHEMA_VERSION,
            recipe,
            provenance: None,
        }
    }

    /// Parse an untrusted proposal, validate it against `policy`, and store
    /// permitted imports as checked canonical paths.
    ///
    /// Parsing rejects oversized or malformed JSON, unsupported schema
    /// versions, disallowed generators or extensions, invalid recipes,
    /// disallowed imports, and invalid or oversized provenance. An import must
    /// resolve to an existing file under a configured import root. It is stored
    /// by its canonical path, so later retargeting of the source symlink cannot
    /// redirect this parsed proposal. This does not snapshot the file contents;
    /// they may still change after parsing.
    ///
    /// # Errors
    ///
    /// Returns an error when the JSON exceeds the configured bound, cannot be
    /// parsed, or violates the schema, recipe, provenance, or import policy.
    pub fn parse_json(bytes: &[u8], policy: &ProposalPolicy) -> Result<Self, ProposalError> {
        if bytes.len() > policy.max_json_bytes {
            return Err(ProposalError::JsonTooLarge {
                actual: bytes.len(),
                limit: policy.max_json_bytes,
            });
        }
        let mut proposal: Self = serde_json::from_slice(bytes)?;
        let mut canonical_imports = Vec::new();
        proposal.validate_with_import_visitor(policy, |index, path| {
            canonical_imports.push((index, path));
        })?;
        for (index, canonical_path) in canonical_imports {
            if let GeometrySource::Import { path } = &mut proposal.recipe.objects[index].geometry {
                *path = canonical_path;
            }
        }
        Ok(proposal)
    }

    /// Apply policy to the proposal's current paths without changing the proposal.
    ///
    /// This is a read-only, point-in-time check: permitted imports are resolved
    /// and checked, but their paths are not rewritten. The filesystem, including
    /// import contents, may change after validation. [`Self::parse_json`] stores
    /// permitted imports as canonical paths so later source-symlink changes do
    /// not redirect an already parsed proposal.
    ///
    /// Roots check direct imports only; paths are literal filesystem paths,
    /// never percent-decoded. To confine the complete declared input closure,
    /// pass `policy.allowed_import_roots` to `Engine::restrict_inputs_to_roots`
    /// before generation. Blender additionally confines discovered import
    /// dependencies to import directories by default. Metadata-parsed and
    /// nested-library references are checked before Blender loads them; USD
    /// layers and importer-resolved files may be read during discovery but are
    /// rejected before generation, hashing, and output if outside those directories.
    ///
    /// # Errors
    ///
    /// Returns an error when the proposal violates its schema, recipe,
    /// provenance, generator, extension, or import policy.
    pub fn validate(&self, policy: &ProposalPolicy) -> Result<(), ProposalError> {
        self.validate_with_import_visitor(policy, |_, _| {})
    }

    fn validate_with_import_visitor(
        &self,
        policy: &ProposalPolicy,
        mut visit_import: impl FnMut(usize, PathBuf),
    ) -> Result<(), ProposalError> {
        if self.schema_version != PROPOSAL_SCHEMA_VERSION {
            return Err(ProposalError::UnsupportedVersion(self.schema_version));
        }
        if !policy
            .allowed_generator_ids
            .iter()
            .any(|id| id == &self.recipe.generator)
        {
            return Err(ProposalError::DisallowedGenerator(
                self.recipe.generator.clone(),
            ));
        }
        self.recipe.validate(&policy.generation_limits)?;
        self.recipe
            .validate_extensions(&policy.allowed_extensions)?;
        visit_import_paths(&self.recipe, policy, &mut visit_import)?;
        if let Some(provenance) = &self.provenance {
            validate_provenance(provenance, policy.max_provenance_bytes)?;
        }
        Ok(())
    }
}

fn validate_provenance(
    provenance: &ProposalProvenance,
    max_bytes: usize,
) -> Result<(), ProposalError> {
    let mut bytes = 0usize;
    let provenance_values = provenance
        .provider
        .iter()
        .chain(provenance.model.iter())
        .chain(
            provenance
                .metadata
                .iter()
                .flat_map(|(key, value)| [key, value]),
        );
    for value in provenance_values {
        bytes = bytes
            .checked_add(value.len())
            .ok_or(ProposalError::ProvenanceTooLarge)?;
        if bytes > max_bytes {
            return Err(ProposalError::ProvenanceTooLarge);
        }
    }
    // Keys and terms are compared without case or separators, so `apiKey`, `api key`
    // and `api-key` all match `api_key`.
    let alphanumeric = |text: &str| {
        text.chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|character| character.to_ascii_lowercase())
            .collect::<String>()
    };
    let sensitive_terms = [
        "secret",
        "token",
        "password",
        "credential",
        "api_key",
        "private_key",
        "access_key",
    ]
    .map(alphanumeric);
    for key in provenance.metadata.keys() {
        let normalized = alphanumeric(key);
        if sensitive_terms
            .iter()
            .any(|sensitive| normalized.contains(sensitive.as_str()))
        {
            return Err(ProposalError::CredentialMetadataKey(key.clone()));
        }
    }
    Ok(())
}

fn visit_import_paths(
    recipe: &AssetRecipe,
    policy: &ProposalPolicy,
    visit_import: &mut impl FnMut(usize, PathBuf),
) -> Result<(), ProposalError> {
    for (index, object) in recipe.objects.iter().enumerate() {
        if let GeometrySource::Import { path } = &object.geometry {
            if !policy.allow_imports {
                return Err(ProposalError::ImportsDenied(path.clone()));
            }
            let resolved = path
                .canonicalize()
                .map_err(|_| ProposalError::ImportOutsideRoots(path.clone()))?;
            if !resolved.is_file() {
                return Err(ProposalError::ImportOutsideRoots(path.clone()));
            }
            let allowed = policy.allowed_import_roots.iter().any(|root| {
                root.canonicalize().is_ok_and(|canonical_root| {
                    canonical_root.is_dir() && resolved.starts_with(canonical_root)
                })
            });
            if !allowed {
                return Err(ProposalError::ImportOutsideRoots(path.clone()));
            }
            visit_import(index, resolved);
        }
    }
    Ok(())
}

/// Failure to decode a proposal or validate it against a policy.
///
/// Errors include oversized or malformed JSON, unsupported versions, invalid
/// recipes, disallowed generators or imports, and invalid or oversized
/// provenance. Wrapped JSON and recipe errors are exposed as error sources.
#[must_use]
#[derive(Debug)]
#[non_exhaustive]
pub enum ProposalError {
    /// Encoded proposal exceeded the configured JSON byte limit.
    ///
    /// Contains the observed byte count and configured limit.
    JsonTooLarge {
        /// Number of encoded bytes received.
        actual: usize,
        /// Maximum encoded byte count allowed by policy.
        limit: usize,
    },
    /// JSON could not be decoded as a proposal.
    Json(serde_json::Error),
    /// Proposal uses a schema version unsupported by this implementation.
    UnsupportedVersion(u32),
    /// Proposal selects a generator absent from the policy allowlist.
    DisallowedGenerator(String),
    /// Proposal contains an import while imports are disabled.
    ImportsDenied(PathBuf),
    /// Import is missing, is not a file, or is outside every allowed root.
    ImportOutsideRoots(PathBuf),
    /// Provenance exceeds the configured byte limit.
    ProvenanceTooLarge,
    /// Provenance metadata contains a credential-like key.
    CredentialMetadataKey(String),
    /// Recipe failed core validation or extension policy checks.
    Recipe(CoreError),
}

impl From<serde_json::Error> for ProposalError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl From<CoreError> for ProposalError {
    fn from(error: CoreError) -> Self {
        Self::Recipe(error)
    }
}

impl fmt::Display for ProposalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::JsonTooLarge { actual, limit } => write!(
                formatter,
                "proposal JSON is {actual} bytes; limit is {limit}"
            ),
            Self::Json(error) => write!(formatter, "invalid proposal JSON: {error}"),
            Self::UnsupportedVersion(version) => {
                write!(formatter, "unsupported proposal schema version {version}")
            }
            Self::DisallowedGenerator(id) => write!(
                formatter,
                "generator `{id}` is not allowed by proposal policy"
            ),
            Self::ImportsDenied(path) => {
                write!(formatter, "external imports are denied: {}", path.display())
            }
            Self::ImportOutsideRoots(path) => write!(
                formatter,
                "import path is missing, not a file, or outside allowed roots: {}",
                path.display()
            ),
            Self::ProvenanceTooLarge => {
                formatter.write_str("proposal provenance exceeds its byte limit")
            }
            Self::CredentialMetadataKey(key) => write!(
                formatter,
                "provenance metadata key may contain credentials: {key}"
            ),
            Self::Recipe(error) => write!(formatter, "{error}"),
        }
    }
}

impl StdError for ProposalError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::Recipe(error) => Some(error),
            Self::JsonTooLarge { .. }
            | Self::UnsupportedVersion(_)
            | Self::DisallowedGenerator(_)
            | Self::ImportsDenied(_)
            | Self::ImportOutsideRoots(_)
            | Self::ProvenanceTooLarge
            | Self::CredentialMetadataKey(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    #[cfg(unix)]
    use std::os::unix::fs as unix_fs;
    use std::path::PathBuf;
    use std::{fmt, fs};

    use super::{
        PROPOSAL_SCHEMA_VERSION, Proposal, ProposalError, ProposalPolicy, ProposalProvenance,
    };
    use simforge_core::{AssetRecipe, GeometrySource};

    fn successful<T, E: fmt::Debug>(result: Result<T, E>) -> T {
        match result {
            Ok(value) => value,
            Err(error) => panic!("expected success, got {error:?}"),
        }
    }

    fn recipe() -> AssetRecipe {
        AssetRecipe::cube("proposal-cube", [1.0; 3])
    }

    #[test]
    fn proposal_accepts_bounded_native_recipe_and_rejects_unknown_fields() {
        let proposal = Proposal::new(recipe());
        let json = successful(serde_json::to_vec(&proposal));
        assert_eq!(
            successful(Proposal::parse_json(&json, &ProposalPolicy::default())),
            proposal
        );

        let mut unknown = successful(serde_json::to_value(proposal));
        unknown["surprise"] = serde_json::json!(true);
        assert!(
            matches!(
                Proposal::parse_json(
                    &successful(serde_json::to_vec(&unknown)),
                    &ProposalPolicy::default()
                ),
                Err(ProposalError::Json(_))
            ),
            "unknown proposal fields must be rejected during JSON parsing"
        );
    }

    #[test]
    fn proposal_json_byte_limit_is_checked_before_deserialization() {
        let policy = ProposalPolicy {
            max_json_bytes: 2,
            ..ProposalPolicy::default()
        };
        assert!(
            matches!(
                Proposal::parse_json(b"{} ", &policy),
                Err(ProposalError::JsonTooLarge {
                    actual: 3,
                    limit: 2
                })
            ),
            "the byte limit must be checked before attempting JSON decoding"
        );
    }

    #[test]
    fn json_and_provenance_limits_are_inclusive() {
        let mut proposal = Proposal::new(recipe());
        proposal.provenance = Some(ProposalProvenance {
            metadata: BTreeMap::from([("a".into(), "bcd".into())]),
            ..ProposalProvenance::default()
        });
        let json = successful(serde_json::to_vec(&proposal));
        let exact = ProposalPolicy {
            max_json_bytes: json.len(),
            max_provenance_bytes: 4,
            ..ProposalPolicy::default()
        };
        assert_eq!(
            successful(Proposal::parse_json(&json, &exact)),
            proposal,
            "a proposal exactly at both limits is accepted"
        );
        let short_provenance = ProposalPolicy {
            max_provenance_bytes: 3,
            ..exact.clone()
        };
        assert!(
            matches!(
                Proposal::parse_json(&json, &short_provenance),
                Err(ProposalError::ProvenanceTooLarge)
            ),
            "one provenance byte over the limit is rejected"
        );
        let short_json = ProposalPolicy {
            max_json_bytes: json.len() - 1,
            ..exact
        };
        assert!(
            matches!(
                Proposal::parse_json(&json, &short_json),
                Err(ProposalError::JsonTooLarge { .. })
            ),
            "one JSON byte over the limit is rejected"
        );
    }

    #[test]
    fn proposal_error_exposes_only_json_and_recipe_errors_as_sources() {
        use std::error::Error as _;

        let json = ProposalError::from(
            serde_json::from_slice::<serde_json::Value>(b"{")
                .expect_err("truncated JSON must fail to decode"),
        );
        let source = json.source().expect("JSON source is exposed");
        assert!(source.downcast_ref::<serde_json::Error>().is_some());

        let recipe = ProposalError::from(simforge_core::Error::InvalidRecipe("bad".into()));
        let source = recipe.source().expect("recipe source is exposed");
        assert!(source.downcast_ref::<simforge_core::Error>().is_some());

        for error in [
            ProposalError::UnsupportedVersion(2),
            ProposalError::ProvenanceTooLarge,
        ] {
            assert!(error.source().is_none(), "{error:?} has no source");
        }
    }

    #[test]
    fn proposal_policy_rejects_versions_generators_imports_and_extensions() {
        let mut proposal = Proposal::new(recipe());
        proposal.schema_version = 2;
        assert!(
            matches!(
                proposal.validate(&ProposalPolicy::default()),
                Err(ProposalError::UnsupportedVersion(2))
            ),
            "unsupported proposal schema versions must be rejected"
        );
        proposal.schema_version = PROPOSAL_SCHEMA_VERSION;
        proposal.recipe.generator = "unregistered".into();
        assert!(
            matches!(
                proposal.validate(&ProposalPolicy::default()),
                Err(ProposalError::DisallowedGenerator(_))
            ),
            "generators outside the policy allowlist must be rejected"
        );
        proposal.recipe.generator = "native".into();
        proposal
            .recipe
            .extensions
            .insert("vendor:feature".into(), serde_json::json!({}));
        assert!(
            matches!(
                proposal.validate(&ProposalPolicy::default()),
                Err(ProposalError::Recipe(_))
            ),
            "extensions outside the policy allowlist must be rejected"
        );
    }

    #[test]
    fn proposal_rejects_external_imports_and_credential_metadata() {
        let mut proposal = Proposal::new(recipe());
        proposal.provenance = Some(ProposalProvenance {
            metadata: BTreeMap::from([("api_key_hint".into(), "redacted".into())]),
            ..ProposalProvenance::default()
        });
        assert!(
            matches!(
                proposal.validate(&ProposalPolicy::default()),
                Err(ProposalError::CredentialMetadataKey(_))
            ),
            "credential-like provenance keys must be rejected"
        );
        proposal.provenance = None;
        proposal.recipe.objects[0].geometry = GeometrySource::Import {
            path: PathBuf::from("/etc/passwd"),
        };
        assert!(
            matches!(
                proposal.validate(&ProposalPolicy::default()),
                Err(ProposalError::ImportsDenied(_))
            ),
            "imports must remain denied under the default policy"
        );
    }

    #[test]
    fn credential_key_screening_ignores_case_and_separators() {
        let validate = |key: &str| {
            let mut proposal = Proposal::new(recipe());
            proposal.provenance = Some(ProposalProvenance {
                metadata: BTreeMap::from([(key.into(), "redacted".into())]),
                ..ProposalProvenance::default()
            });
            proposal.validate(&ProposalPolicy::default())
        };
        for key in ["apiKey", "ApiKey", "api key", "privateKey", "access_key"] {
            let result = validate(key);
            assert!(
                matches!(&result, Err(ProposalError::CredentialMetadataKey(rejected))
                    if rejected == key),
                "credential-like provenance key {key:?} must be rejected: {result:?}"
            );
        }
        for key in ["run_id", "model-version", "keyframe.count", "Author"] {
            assert!(
                validate(key).is_ok(),
                "harmless provenance key {key:?} must be accepted"
            );
        }
    }

    #[test]
    fn proposal_imports_require_an_existing_file_inside_an_allowed_root() {
        let root = successful(tempfile::tempdir());
        let input = root.path().join("mesh.obj");
        successful(fs::write(&input, b"mesh data"));
        let mut proposal = Proposal::new(recipe());
        proposal.recipe.objects[0].geometry = GeometrySource::Import {
            path: input.clone(),
        };
        let policy = ProposalPolicy {
            allow_imports: true,
            allowed_import_roots: vec![root.path().to_owned()],
            ..ProposalPolicy::default()
        };
        successful(proposal.validate(&policy));
        assert!(matches!(
            &proposal.recipe.objects[0].geometry,
            GeometrySource::Import { path } if path == &input
        ));

        let outside = successful(tempfile::tempdir());
        let outside_input = outside.path().join("other.obj");
        successful(fs::write(&outside_input, b"other mesh"));
        proposal.recipe.objects[0].geometry = GeometrySource::Import {
            path: outside_input,
        };
        assert!(
            matches!(
                proposal.validate(&policy),
                Err(ProposalError::ImportOutsideRoots(_))
            ),
            "imports outside configured roots must be rejected"
        );
    }

    #[test]
    fn proposal_import_paths_reject_escapes_and_do_not_decode_percent_segments() {
        let dir = successful(tempfile::tempdir());
        let root = dir.path().join("root");
        successful(fs::create_dir(&root));
        let outside = dir.path().join("outside.obj");
        successful(fs::write(&outside, b"outside mesh"));
        let policy = ProposalPolicy {
            allow_imports: true,
            allowed_import_roots: vec![root.clone()],
            ..ProposalPolicy::default()
        };
        // A decoded URI would point to an existing allowed file. Proposal paths
        // are literal and this percent-containing path does not exist.
        successful(fs::write(root.join("mesh.obj"), b"allowed mesh"));
        successful(fs::create_dir(root.join("sub")));
        for path in [
            root.join("../outside.obj"),
            outside,
            root.join("sub%2F..%2Fmesh.obj"),
        ] {
            let mut proposal = Proposal::new(recipe());
            proposal.recipe.objects[0].geometry = GeometrySource::Import { path: path.clone() };
            assert!(matches!(
                proposal.validate(&policy),
                Err(ProposalError::ImportOutsideRoots(ref rejected)) if rejected == &path
            ));
            let json = successful(serde_json::to_vec(&proposal));
            assert!(matches!(
                Proposal::parse_json(&json, &policy),
                Err(ProposalError::ImportOutsideRoots(ref rejected)) if rejected == &path
            ));
        }
    }

    #[test]
    fn proposal_validation_checks_imports_before_provenance() {
        let mut proposal = Proposal::new(recipe());
        proposal.provenance = Some(ProposalProvenance {
            metadata: BTreeMap::from([("api_key_hint".into(), "redacted".into())]),
            ..ProposalProvenance::default()
        });
        proposal.recipe.objects[0].geometry = GeometrySource::Import {
            path: PathBuf::from("missing.obj"),
        };
        assert!(
            matches!(
                proposal.validate(&ProposalPolicy::default()),
                Err(ProposalError::ImportsDenied(_))
            ),
            "import policy errors must precede provenance validation errors"
        );
    }

    #[cfg(unix)]
    #[test]
    fn parsing_snapshots_the_canonical_import_before_a_symlink_can_be_retargeted() {
        let root = successful(tempfile::tempdir());
        let outside = successful(tempfile::tempdir());
        let allowed_file = root.path().join("allowed.obj");
        let outside_file = outside.path().join("outside.obj");
        let import_link = root.path().join("import.obj");
        successful(fs::write(&allowed_file, b"allowed mesh"));
        successful(fs::write(&outside_file, b"outside mesh"));
        successful(unix_fs::symlink(&allowed_file, &import_link));

        let mut proposal = Proposal::new(recipe());
        proposal.recipe.objects[0].geometry = GeometrySource::Import {
            path: import_link.clone(),
        };
        let json = successful(serde_json::to_vec(&proposal));
        let policy = ProposalPolicy {
            allow_imports: true,
            allowed_import_roots: vec![root.path().to_owned()],
            ..ProposalPolicy::default()
        };

        successful(proposal.validate(&policy));
        assert!(matches!(
            &proposal.recipe.objects[0].geometry,
            GeometrySource::Import { path } if path == &import_link
        ));
        let parsed = successful(Proposal::parse_json(&json, &policy));
        let GeometrySource::Import { path } = &parsed.recipe.objects[0].geometry else {
            panic!("import geometry was not preserved");
        };
        assert_eq!(path, &successful(allowed_file.canonicalize()));

        successful(fs::remove_file(&import_link));
        successful(unix_fs::symlink(&outside_file, &import_link));
        successful(parsed.validate(&policy));
        assert!(
            matches!(
                Proposal::parse_json(&json, &policy),
                Err(ProposalError::ImportOutsideRoots(_))
            ),
            "parsing must reject a symlink retargeted outside allowed roots"
        );
    }

    #[test]
    fn every_error_states_what_failed() {
        let json = serde_json::from_slice::<serde_json::Value>(b"{")
            .expect_err("truncated JSON must fail to decode");
        let json_message = format!("invalid proposal JSON: {json}");
        let cases = [
            (
                ProposalError::JsonTooLarge {
                    actual: 9,
                    limit: 8,
                },
                "proposal JSON is 9 bytes; limit is 8",
            ),
            (ProposalError::Json(json), json_message.as_str()),
            (
                ProposalError::UnsupportedVersion(2),
                "unsupported proposal schema version 2",
            ),
            (
                ProposalError::DisallowedGenerator("blender".into()),
                "generator `blender` is not allowed by proposal policy",
            ),
            (
                ProposalError::ImportsDenied(PathBuf::from("mesh.obj")),
                "external imports are denied: mesh.obj",
            ),
            (
                ProposalError::ImportOutsideRoots(PathBuf::from("/tmp/mesh.obj")),
                "import path is missing, not a file, or outside allowed roots: /tmp/mesh.obj",
            ),
            (
                ProposalError::ProvenanceTooLarge,
                "proposal provenance exceeds its byte limit",
            ),
            (
                ProposalError::CredentialMetadataKey("api_key".into()),
                "provenance metadata key may contain credentials: api_key",
            ),
        ];
        for (error, message) in cases {
            assert_eq!(error.to_string(), message, "message of {error:?}");
        }
        let core = simforge_core::Error::InvalidRecipe("bad".into());
        let expected = core.to_string();
        assert_eq!(
            ProposalError::from(core).to_string(),
            expected,
            "a recipe error keeps its own message"
        );
    }
}
