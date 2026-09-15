//! Validated asset proposals and bounded graph-edit episodes.
//!
//! Proposal JSON is treated as untrusted data. This crate does not load model
//! providers or execute scripts; callers decide when a validated recipe is used.

use std::{collections::BTreeMap, fmt, path::PathBuf};

use serde::{Deserialize, Serialize};
use simforge_core::{AssetRecipe, Error as CoreError, GenerationLimits, Seed};
use simforge_graph::{Graph, GraphEdit, GraphLimits};

/// Current version of the proposal envelope.
pub const PROPOSAL_SCHEMA_VERSION: u32 = 1;

/// Provenance describes where a proposal came from. Metadata must contain
/// descriptive values only; credential-like metadata keys are rejected.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposalProvenance {
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

/// A versioned recipe plus optional non-secret provenance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proposal {
    pub schema_version: u32,
    pub recipe: AssetRecipe,
    #[serde(default)]
    pub provenance: Option<ProposalProvenance>,
}

/// Trust and resource bounds applied before a proposal can be accepted.
///
/// The defaults accept only the `native` generator, deny imports, and allow no
/// extensions. Callers choose the generator and extension allowlists; accepting
/// an extension grants the selected generator/backend authority to interpret
/// it. In particular, an approved Blender resource extension is not confined
/// by `allowed_import_roots`. These checks validate a proposal and its declared
/// policy bounds; they do not sandbox trusted generator code or freeze input
/// files after validation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposalPolicy {
    pub max_json_bytes: usize,
    pub generation_limits: GenerationLimits,
    pub allowed_generator_ids: Vec<String>,
    pub allowed_extensions: Vec<String>,
    /// Imports remain denied unless explicitly enabled and confined to roots.
    pub allow_imports: bool,
    pub allowed_import_roots: Vec<PathBuf>,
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
            if let simforge_core::GeometrySource::Import { path } =
                &mut proposal.recipe.objects[index].geometry
            {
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
    for value in provenance
        .provider
        .iter()
        .chain(provenance.model.iter())
        .chain(
            provenance
                .metadata
                .iter()
                .flat_map(|(key, value)| [key, value]),
        )
    {
        bytes = bytes
            .checked_add(value.len())
            .ok_or(ProposalError::ProvenanceTooLarge)?;
        if bytes > max_bytes {
            return Err(ProposalError::ProvenanceTooLarge);
        }
    }
    for key in provenance.metadata.keys() {
        let normalized = key.to_ascii_lowercase().replace(['-', '.'], "_");
        if ["secret", "token", "password", "credential", "api_key"]
            .iter()
            .any(|sensitive| normalized.contains(sensitive))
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
        if let simforge_core::GeometrySource::Import { path } = &object.geometry {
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

#[derive(Debug)]
pub enum ProposalError {
    JsonTooLarge { actual: usize, limit: usize },
    Json(serde_json::Error),
    UnsupportedVersion(u32),
    DisallowedGenerator(String),
    ImportsDenied(PathBuf),
    ImportOutsideRoots(PathBuf),
    ProvenanceTooLarge,
    CredentialMetadataKey(String),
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

impl std::error::Error for ProposalError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::Recipe(error) => Some(error),
            _ => None,
        }
    }
}

/// One bounded batch of edits to the current graph.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphAction {
    pub edits: Vec<GraphEdit>,
}

/// Evaluator result for one candidate graph.
#[derive(Clone, Debug, PartialEq)]
pub struct Evaluation<O> {
    pub observation: O,
    pub reward: f64,
    /// Set when the task has reached a natural terminal condition.
    pub terminated: bool,
}

/// Caller-owned graph evaluator used by a [`GraphEnvironment`].
///
/// The environment owns one mutable evaluator instance and reuses it for every
/// reset and step. A step evaluates the candidate graph before committing the
/// environment's graph, step count, or status. An evaluator error or non-finite
/// reward therefore leaves those environment fields unchanged, but cannot undo
/// evaluator state changes or external side effects. Panics are not caught and
/// have no rollback guarantee. The seed is stable for a given episode step.
pub trait GraphEvaluator {
    type Observation;
    type Error;

    /// Evaluate one graph using the seed assigned to this episode operation.
    ///
    /// # Errors
    ///
    /// Returns the evaluator's error when the graph cannot be evaluated.
    fn evaluate(
        &mut self,
        graph: &Graph,
        seed: Seed,
    ) -> Result<Evaluation<Self::Observation>, Self::Error>;
}

/// Distinguishes natural completion from a step-budget cutoff.
///
/// `Terminated` is reported when the evaluator marks an evaluation as naturally
/// complete. `Truncated` is reported when a successful step reaches the
/// environment's step limit without natural termination.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EpisodeStatus {
    Running,
    Terminated,
    Truncated,
}

/// Observation and finite reward returned by a successful reset or step.
#[derive(Clone, Debug, PartialEq)]
pub struct StepOutcome<O> {
    pub observation: O,
    pub reward: f64,
    pub status: EpisodeStatus,
    pub step: usize,
}

/// A bounded graph-edit episode that commits environment state after evaluation.
///
/// Construction validates the initial graph and requires a nonzero step limit.
/// Each step applies the whole edit batch to a candidate graph, checks graph
/// limits and the per-action edit limit, and evaluates that candidate before
/// updating the graph, step count, or status. Validation failures, evaluator
/// errors, and non-finite rewards leave those fields unchanged. The evaluator
/// itself may have changed state or caused external effects before an error;
/// panics are not caught. A finished episode rejects further steps. Reset
/// evaluates the original graph before restoring episode state, so a failed
/// evaluation leaves the current environment state in place; a successful
/// reset may itself report `Terminated`. Reset and step reuse the same evaluator
/// instance.
pub struct GraphEnvironment<E: GraphEvaluator> {
    initial_graph: Graph,
    graph: Graph,
    seed: Seed,
    max_steps: usize,
    max_edits_per_step: usize,
    graph_limits: GraphLimits,
    step: usize,
    status: EpisodeStatus,
    evaluator: E,
}

impl<E: GraphEvaluator + fmt::Debug> fmt::Debug for GraphEnvironment<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GraphEnvironment")
            .field("initial_graph", &self.initial_graph)
            .field("graph", &self.graph)
            .field("seed", &self.seed)
            .field("max_steps", &self.max_steps)
            .field("max_edits_per_step", &self.max_edits_per_step)
            .field("graph_limits", &self.graph_limits)
            .field("step", &self.step)
            .field("status", &self.status)
            .field("evaluator", &self.evaluator)
            .finish()
    }
}

impl<E: GraphEvaluator> GraphEnvironment<E> {
    /// Create an episode after validating its initial graph and step limit.
    ///
    /// `max_edits_per_step` may be zero, which permits only empty actions.
    ///
    /// # Errors
    ///
    /// Returns an error when `max_steps` is zero or the initial graph violates
    /// `graph_limits`.
    pub fn new(
        graph: Graph,
        seed: Seed,
        max_steps: usize,
        max_edits_per_step: usize,
        graph_limits: GraphLimits,
        evaluator: E,
    ) -> Result<Self, EnvironmentError<E::Error>> {
        if max_steps == 0 {
            return Err(EnvironmentError::InvalidLimit("max_steps must be nonzero"));
        }
        graph.validate(&graph_limits)?;
        Ok(Self {
            initial_graph: graph.clone(),
            graph,
            seed,
            max_steps,
            max_edits_per_step,
            graph_limits,
            step: 0,
            status: EpisodeStatus::Running,
            evaluator,
        })
    }

    pub fn graph(&self) -> &Graph {
        &self.graph
    }

    pub fn status(&self) -> EpisodeStatus {
        self.status
    }

    pub fn step_count(&self) -> usize {
        self.step
    }

    /// Evaluate the original graph, then reset graph, step count, and status.
    ///
    /// Evaluation errors and non-finite rewards leave environment state
    /// unchanged. Effects inside the evaluator cannot be rolled back.
    ///
    /// # Errors
    ///
    /// Returns an error when evaluation fails or produces a non-finite reward.
    pub fn reset(&mut self) -> Result<StepOutcome<E::Observation>, EnvironmentError<E::Error>> {
        let seed = self.seed.derive("simforge_agent.reset", 0);
        let evaluation = self
            .evaluator
            .evaluate(&self.initial_graph, seed)
            .map_err(EnvironmentError::Evaluation)?;
        validate_reward(evaluation.reward)?;
        let status = if evaluation.terminated {
            EpisodeStatus::Terminated
        } else {
            EpisodeStatus::Running
        };
        self.graph = self.initial_graph.clone();
        self.step = 0;
        self.status = status;
        Ok(StepOutcome {
            observation: evaluation.observation,
            reward: evaluation.reward,
            status,
            step: 0,
        })
    }

    /// Validate and evaluate a candidate before committing graph or step state.
    ///
    /// Returns an error if the episode has finished, the edit batch exceeds its
    /// limit, graph validation fails, the step counter overflows, evaluation
    /// fails, or the evaluator returns a non-finite reward. On these errors the
    /// graph, step count, and status remain unchanged. Evaluator mutations and
    /// external side effects are outside that rollback guarantee.
    ///
    /// # Errors
    ///
    /// Returns an error when the episode has finished, the action exceeds its
    /// edit bound, graph validation fails, the step counter overflows,
    /// evaluation fails, or the reward is non-finite.
    pub fn step(
        &mut self,
        action: &GraphAction,
    ) -> Result<StepOutcome<E::Observation>, EnvironmentError<E::Error>> {
        if self.status != EpisodeStatus::Running {
            return Err(EnvironmentError::EpisodeFinished(self.status));
        }
        if action.edits.len() > self.max_edits_per_step {
            return Err(EnvironmentError::TooManyEdits {
                actual: action.edits.len(),
                limit: self.max_edits_per_step,
            });
        }
        let candidate = self.graph.apply(&action.edits, &self.graph_limits)?;
        let next_step = self
            .step
            .checked_add(1)
            .ok_or(EnvironmentError::StepOverflow)?;
        let seed = self.seed.derive(
            "simforge_agent.step",
            u64::try_from(self.step).unwrap_or(u64::MAX),
        );
        let evaluation = self
            .evaluator
            .evaluate(&candidate, seed)
            .map_err(EnvironmentError::Evaluation)?;
        validate_reward(evaluation.reward)?;
        let status = if evaluation.terminated {
            EpisodeStatus::Terminated
        } else if next_step >= self.max_steps {
            EpisodeStatus::Truncated
        } else {
            EpisodeStatus::Running
        };
        self.graph = candidate;
        self.step = next_step;
        self.status = status;
        Ok(StepOutcome {
            observation: evaluation.observation,
            reward: evaluation.reward,
            status,
            step: next_step,
        })
    }
}

fn validate_reward<E>(reward: f64) -> Result<(), EnvironmentError<E>> {
    if reward.is_finite() {
        Ok(())
    } else {
        Err(EnvironmentError::NonFiniteReward)
    }
}

#[derive(Debug)]
pub enum EnvironmentError<E> {
    InvalidLimit(&'static str),
    TooManyEdits { actual: usize, limit: usize },
    EpisodeFinished(EpisodeStatus),
    StepOverflow,
    NonFiniteReward,
    Graph(simforge_graph::GraphError),
    Evaluation(E),
}

impl<E: fmt::Display> fmt::Display for EnvironmentError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLimit(message) => {
                write!(formatter, "invalid environment limit: {message}")
            }
            Self::TooManyEdits { actual, limit } => {
                write!(formatter, "action has {actual} edits; limit is {limit}")
            }
            Self::EpisodeFinished(status) => {
                write!(formatter, "episode has finished with status {status:?}")
            }
            Self::StepOverflow => formatter.write_str("episode step counter overflow"),
            Self::NonFiniteReward => formatter.write_str("evaluator returned a non-finite reward"),
            Self::Graph(error) => write!(formatter, "graph edit failed: {error}"),
            Self::Evaluation(error) => write!(formatter, "evaluation failed: {error}"),
        }
    }
}

impl<E: fmt::Debug + fmt::Display> std::error::Error for EnvironmentError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Graph(error) => Some(error),
            _ => None,
        }
    }
}

impl<E> From<simforge_graph::GraphError> for EnvironmentError<E> {
    fn from(error: simforge_graph::GraphError) -> Self {
        Self::Graph(error)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, convert::Infallible};

    use super::*;
    use simforge_graph::Operation;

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
        let proposal = Proposal {
            schema_version: PROPOSAL_SCHEMA_VERSION,
            recipe: recipe(),
            provenance: None,
        };
        let json = successful(serde_json::to_vec(&proposal));
        assert_eq!(
            successful(Proposal::parse_json(&json, &ProposalPolicy::default())),
            proposal
        );

        let mut unknown = successful(serde_json::to_value(proposal));
        unknown["surprise"] = serde_json::json!(true);
        assert!(matches!(
            Proposal::parse_json(
                &successful(serde_json::to_vec(&unknown)),
                &ProposalPolicy::default()
            ),
            Err(ProposalError::Json(_))
        ));
    }

    #[test]
    fn proposal_json_byte_limit_is_checked_before_deserialization() {
        let policy = ProposalPolicy {
            max_json_bytes: 2,
            ..ProposalPolicy::default()
        };
        assert!(matches!(
            Proposal::parse_json(b"{} ", &policy),
            Err(ProposalError::JsonTooLarge {
                actual: 3,
                limit: 2
            })
        ));
    }

    #[test]
    fn proposal_policy_rejects_versions_generators_imports_and_extensions() {
        let mut proposal = Proposal {
            schema_version: 2,
            recipe: recipe(),
            provenance: None,
        };
        assert!(matches!(
            proposal.validate(&ProposalPolicy::default()),
            Err(ProposalError::UnsupportedVersion(2))
        ));
        proposal.schema_version = PROPOSAL_SCHEMA_VERSION;
        proposal.recipe.generator = "unregistered".into();
        assert!(matches!(
            proposal.validate(&ProposalPolicy::default()),
            Err(ProposalError::DisallowedGenerator(_))
        ));
        proposal.recipe.generator = "native".into();
        proposal
            .recipe
            .extensions
            .insert("vendor:feature".into(), serde_json::json!({}));
        assert!(matches!(
            proposal.validate(&ProposalPolicy::default()),
            Err(ProposalError::Recipe(_))
        ));
    }

    #[test]
    fn proposal_rejects_external_imports_and_credential_metadata() {
        let mut proposal = Proposal {
            schema_version: PROPOSAL_SCHEMA_VERSION,
            recipe: recipe(),
            provenance: Some(ProposalProvenance {
                metadata: BTreeMap::from([("api_key_hint".into(), "redacted".into())]),
                ..ProposalProvenance::default()
            }),
        };
        assert!(matches!(
            proposal.validate(&ProposalPolicy::default()),
            Err(ProposalError::CredentialMetadataKey(_))
        ));
        proposal.provenance = None;
        proposal.recipe.objects[0].geometry = simforge_core::GeometrySource::Import {
            path: PathBuf::from("/etc/passwd"),
        };
        assert!(matches!(
            proposal.validate(&ProposalPolicy::default()),
            Err(ProposalError::ImportsDenied(_))
        ));
    }

    #[test]
    fn proposal_imports_require_an_existing_file_inside_an_allowed_root() {
        let root = successful(tempfile::tempdir());
        let input = root.path().join("mesh.obj");
        successful(std::fs::write(&input, b"mesh data"));
        let mut proposal = Proposal {
            schema_version: PROPOSAL_SCHEMA_VERSION,
            recipe: recipe(),
            provenance: None,
        };
        proposal.recipe.objects[0].geometry = simforge_core::GeometrySource::Import {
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
            simforge_core::GeometrySource::Import { path } if path == &input
        ));

        let outside = successful(tempfile::tempdir());
        let outside_input = outside.path().join("other.obj");
        successful(std::fs::write(&outside_input, b"other mesh"));
        proposal.recipe.objects[0].geometry = simforge_core::GeometrySource::Import {
            path: outside_input,
        };
        assert!(matches!(
            proposal.validate(&policy),
            Err(ProposalError::ImportOutsideRoots(_))
        ));
    }

    #[test]
    fn proposal_validation_checks_imports_before_provenance() {
        let mut proposal = Proposal {
            schema_version: PROPOSAL_SCHEMA_VERSION,
            recipe: recipe(),
            provenance: Some(ProposalProvenance {
                metadata: BTreeMap::from([("api_key_hint".into(), "redacted".into())]),
                ..ProposalProvenance::default()
            }),
        };
        proposal.recipe.objects[0].geometry = simforge_core::GeometrySource::Import {
            path: PathBuf::from("missing.obj"),
        };
        assert!(matches!(
            proposal.validate(&ProposalPolicy::default()),
            Err(ProposalError::ImportsDenied(_))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn parsing_snapshots_the_canonical_import_before_a_symlink_can_be_retargeted() {
        use std::os::unix::fs::symlink;

        let root = successful(tempfile::tempdir());
        let outside = successful(tempfile::tempdir());
        let allowed_file = root.path().join("allowed.obj");
        let outside_file = outside.path().join("outside.obj");
        let import_link = root.path().join("import.obj");
        successful(std::fs::write(&allowed_file, b"allowed mesh"));
        successful(std::fs::write(&outside_file, b"outside mesh"));
        successful(symlink(&allowed_file, &import_link));

        let mut proposal = Proposal {
            schema_version: PROPOSAL_SCHEMA_VERSION,
            recipe: recipe(),
            provenance: None,
        };
        proposal.recipe.objects[0].geometry = simforge_core::GeometrySource::Import {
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
            simforge_core::GeometrySource::Import { path } if path == &import_link
        ));
        let parsed = successful(Proposal::parse_json(&json, &policy));
        let simforge_core::GeometrySource::Import { path } = &parsed.recipe.objects[0].geometry
        else {
            panic!("import geometry was not preserved");
        };
        assert_eq!(path, &successful(allowed_file.canonicalize()));

        successful(std::fs::remove_file(&import_link));
        successful(symlink(&outside_file, &import_link));
        successful(parsed.validate(&policy));
        assert!(matches!(
            Proposal::parse_json(&json, &policy),
            Err(ProposalError::ImportOutsideRoots(_))
        ));
    }

    struct TestEvaluator {
        fail: Cell<bool>,
    }

    impl GraphEvaluator for TestEvaluator {
        type Observation = usize;
        type Error = &'static str;

        fn evaluate(
            &mut self,
            graph: &Graph,
            seed: Seed,
        ) -> Result<Evaluation<usize>, Self::Error> {
            if self.fail.get() {
                return Err("deliberate failure");
            }
            Ok(Evaluation {
                observation: graph.nodes.len() ^ usize::try_from(seed.0).unwrap_or(usize::MAX),
                reward: f64::from(u32::try_from(graph.nodes.len()).unwrap_or(u32::MAX)),
                terminated: false,
            })
        }
    }

    fn environment(max_steps: usize) -> GraphEnvironment<TestEvaluator> {
        successful(GraphEnvironment::new(
            Graph::cube([1.0; 3]),
            Seed(42),
            max_steps,
            2,
            GraphLimits::default(),
            TestEvaluator {
                fail: Cell::new(false),
            },
        ))
    }

    fn add_cube_action() -> GraphAction {
        GraphAction {
            edits: vec![GraphEdit::Add {
                id: "other".into(),
                operation: Operation::Cube { size: [0.5; 3] },
            }],
        }
    }

    #[test]
    fn graph_action_commits_only_after_validation_and_evaluation() {
        let mut env = environment(3);
        let original = env.graph().clone();
        let invalid = GraphAction {
            edits: vec![GraphEdit::Remove { id: "cube".into() }],
        };
        assert!(matches!(
            env.step(&invalid),
            Err(EnvironmentError::Graph(_))
        ));
        assert_eq!(env.graph(), &original);
        assert_eq!(env.step_count(), 0);

        env.evaluator.fail.set(true);
        assert!(matches!(
            env.step(&add_cube_action()),
            Err(EnvironmentError::Evaluation(_))
        ));
        assert_eq!(env.graph(), &original);
        assert_eq!(env.step_count(), 0);
    }

    #[test]
    fn graph_action_limits_episode_status_and_reset_are_reproducible() {
        let mut env = environment(1);
        let over_limit = GraphAction {
            edits: vec![add_cube_action().edits[0].clone(); 3],
        };
        assert!(matches!(
            env.step(&over_limit),
            Err(EnvironmentError::TooManyEdits { .. })
        ));
        let first = successful(env.step(&add_cube_action()));
        assert_eq!(first.status, EpisodeStatus::Truncated);
        assert_eq!(first.step, 1);
        assert!(matches!(
            env.step(&GraphAction { edits: vec![] }),
            Err(EnvironmentError::EpisodeFinished(EpisodeStatus::Truncated))
        ));
        let reset = successful(env.reset());
        assert_eq!(reset.status, EpisodeStatus::Running);
        assert_eq!(reset.step, 0);
        assert_eq!(env.graph(), &Graph::cube([1.0; 3]));
        let replay = successful(env.step(&add_cube_action()));
        assert_eq!(replay.observation, first.observation);
    }

    #[test]
    fn natural_termination_is_distinct_from_step_budget_truncation() {
        struct TerminatingEvaluator;
        impl GraphEvaluator for TerminatingEvaluator {
            type Observation = usize;
            type Error = Infallible;

            fn evaluate(
                &mut self,
                graph: &Graph,
                _: Seed,
            ) -> Result<Evaluation<usize>, Infallible> {
                Ok(Evaluation {
                    observation: graph.nodes.len(),
                    reward: 1.0,
                    terminated: true,
                })
            }
        }
        let mut env = successful(GraphEnvironment::new(
            Graph::cube([1.0; 3]),
            Seed(0),
            10,
            1,
            GraphLimits::default(),
            TerminatingEvaluator,
        ));
        let outcome = successful(env.step(&GraphAction { edits: vec![] }));
        assert_eq!(outcome.status, EpisodeStatus::Terminated);
        assert_ne!(outcome.status, EpisodeStatus::Truncated);
    }

    #[test]
    fn environment_rejects_non_finite_rewards_and_zero_step_budget() {
        struct BadReward;
        impl GraphEvaluator for BadReward {
            type Observation = ();
            type Error = Infallible;
            fn evaluate(&mut self, _: &Graph, _: Seed) -> Result<Evaluation<()>, Infallible> {
                Ok(Evaluation {
                    observation: (),
                    reward: f64::NAN,
                    terminated: false,
                })
            }
        }
        assert!(matches!(
            GraphEnvironment::new(
                Graph::cube([1.0; 3]),
                Seed(0),
                0,
                1,
                GraphLimits::default(),
                BadReward
            ),
            Err(EnvironmentError::InvalidLimit("max_steps must be nonzero"))
        ));
        let mut env = successful(GraphEnvironment::new(
            Graph::cube([1.0; 3]),
            Seed(0),
            1,
            1,
            GraphLimits::default(),
            BadReward,
        ));
        assert!(matches!(
            env.step(&GraphAction { edits: vec![] }),
            Err(EnvironmentError::NonFiniteReward)
        ));
        assert_eq!(env.step_count(), 0);
        assert_eq!(env.status(), EpisodeStatus::Running);
    }

    #[test]
    fn environment_error_exposes_only_graph_errors_as_sources_without_error_bound() {
        #[derive(Debug)]
        struct DisplayOnly;
        impl fmt::Display for DisplayOnly {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("display only")
            }
        }

        let graph_error = Graph::cube([1.0; 3])
            .apply(
                &[GraphEdit::Remove { id: "cube".into() }],
                &GraphLimits::default(),
            )
            .expect_err("removing the output node must fail");
        let graph_error = EnvironmentError::<DisplayOnly>::Graph(graph_error);
        let source = std::error::Error::source(&graph_error).expect("graph source is exposed");
        assert!(
            source
                .downcast_ref::<simforge_graph::GraphError>()
                .is_some()
        );

        let evaluator_error = EnvironmentError::Evaluation(DisplayOnly);
        assert!(std::error::Error::source(&evaluator_error).is_none());
    }
}
