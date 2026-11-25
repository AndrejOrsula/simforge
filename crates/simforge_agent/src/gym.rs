//! Gymnasium environment for graph-edit episodes.
//!
//! [`GraphEnv`] implements [`gymnasium::Env`] over a [`GraphEnvironment`]. Its action space is
//! `Discrete(n)` over a fixed table of [`GraphAction`]s, and its observation space is the `f32`
//! box declared by a [`GymGraphEvaluator`]. Failed resets and steps leave the episode unchanged,
//! except when a committed observation cannot be encoded: that error reports
//! [`MutationDisposition::PartiallyCommitted`] and the environment then needs a reset.

use std::fmt;

use gymnasium::space::{BoxSpace, DiscreteSpace, Space};
use gymnasium::{
    EnvConfig, EnvironmentOperation, GymnasiumError, GymnasiumResult, Info, MutationDisposition,
    RenderOutput, ResetReturn, StepReturn,
};
use ndarray::{ArrayD, IxDyn};
use simforge_core::Seed;
use simforge_graph::{Graph, GraphLimits};

use crate::environment::{
    EnvironmentError, EpisodeStatus, GraphAction, GraphEnvironment, GraphEvaluator, StepOutcome,
};

/// Info key holding the committed episode step.
pub const STEP_KEY: &str = "simforge_step";
/// Info key holding the number of nodes in the current graph.
pub const GRAPH_NODES_KEY: &str = "simforge_graph_nodes";

/// Graph evaluator whose observations are encoded as `f32` tensors for Gymnasium.
pub trait GymGraphEvaluator: GraphEvaluator {
    /// Space that contains every encoded observation. It is read once, at construction.
    ///
    /// # Errors
    ///
    /// Returns an error when the space cannot be built.
    fn observation_space(&self) -> GymnasiumResult<BoxSpace<f32>>;

    /// Encode one evaluator observation as a tensor inside [`Self::observation_space`].
    ///
    /// # Errors
    ///
    /// Returns an error when the observation cannot be encoded.
    fn encode(&self, observation: &Self::Observation) -> GymnasiumResult<ArrayD<f32>>;
}

/// Construction parameters for [`GraphEnv`].
#[non_exhaustive]
pub struct GraphEnvConfig<E> {
    /// Graph restored by every reset.
    pub graph: Graph,
    /// Episode seed; Gymnasium reports it through [`EnvConfig::seed`].
    pub seed: Seed,
    /// Steps before the episode is truncated; must be nonzero.
    pub max_steps: usize,
    /// Maximum edits in one action.
    pub max_edits_per_step: usize,
    /// Limits checked for the initial graph and every edit.
    pub graph_limits: GraphLimits,
    /// Action table; discrete action `i` applies `actions[i]`. Must not be empty.
    pub actions: Vec<GraphAction>,
    /// Evaluator reused for every reset and step.
    pub evaluator: E,
}

impl<E> GraphEnvConfig<E> {
    /// Create a configuration with default graph limits and one edit per action.
    #[must_use]
    pub fn new(
        graph: Graph,
        seed: Seed,
        max_steps: usize,
        actions: Vec<GraphAction>,
        evaluator: E,
    ) -> Self {
        Self {
            graph,
            seed,
            max_steps,
            max_edits_per_step: 1,
            graph_limits: GraphLimits::default(),
            actions,
            evaluator,
        }
    }
}

impl<E: fmt::Debug> fmt::Debug for GraphEnvConfig<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GraphEnvConfig")
            .field("graph", &self.graph)
            .field("seed", &self.seed)
            .field("max_steps", &self.max_steps)
            .field("max_edits_per_step", &self.max_edits_per_step)
            .field("graph_limits", &self.graph_limits)
            .field("actions", &self.actions)
            .field("evaluator", &self.evaluator)
            .finish()
    }
}

impl<E> EnvConfig for GraphEnvConfig<E> {
    fn seed(&self) -> Option<u64> {
        Some(self.seed.0)
    }
}

/// Lifecycle of a [`GraphEnv`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Lifecycle {
    /// Created or finished; the next step needs a reset.
    NeedsReset,
    /// Reset succeeded and the episode accepts steps.
    Running,
    /// Closed; every later operation fails.
    Closed,
}

/// Gymnasium environment that applies one tabled [`GraphAction`] per step.
///
/// Call [`gymnasium::Env::reset`] before the first step and after the episode terminates or
/// truncates. `terminated` reports evaluator completion and `truncated` the step budget.
pub struct GraphEnv<E: GymGraphEvaluator> {
    episode: GraphEnvironment<E>,
    actions: Vec<GraphAction>,
    action_space: DiscreteSpace,
    observation_space: BoxSpace<f32>,
    lifecycle: Lifecycle,
}

impl<E: GymGraphEvaluator + fmt::Debug> fmt::Debug for GraphEnv<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GraphEnv")
            .field("episode", &self.episode)
            .field("actions", &self.actions)
            .field("lifecycle", &self.lifecycle)
            .finish_non_exhaustive()
    }
}

impl<E: GymGraphEvaluator> GraphEnv<E> {
    /// Return the underlying graph-edit episode.
    #[must_use]
    pub fn episode(&self) -> &GraphEnvironment<E> {
        &self.episode
    }

    /// Return the action table indexed by the discrete action space.
    #[must_use]
    pub fn actions(&self) -> &[GraphAction] {
        &self.actions
    }

    /// Return the current graph.
    #[must_use]
    pub fn graph(&self) -> &Graph {
        self.episode.graph()
    }

    /// Step count and graph size for the current episode.
    fn info(&self) -> Info {
        let mut info = Info::new();
        info.insert(
            STEP_KEY,
            u64::try_from(self.episode.step_count()).unwrap_or(u64::MAX),
        );
        info.insert(
            GRAPH_NODES_KEY,
            u64::try_from(self.episode.graph().nodes.len()).unwrap_or(u64::MAX),
        );
        info
    }

    /// Encode a committed outcome. On failure the episode has already changed, so the
    /// environment requires a reset.
    fn observation(
        &mut self,
        operation: EnvironmentOperation,
        outcome: &StepOutcome<E::Observation>,
    ) -> GymnasiumResult<ArrayD<f32>> {
        let encoded = self
            .episode
            .evaluator()
            .encode(&outcome.observation)
            .and_then(
                |observation| match self.observation_space.check(&observation).issue() {
                    None => Ok(observation),
                    Some(issue) => Err(GymnasiumError::SpaceError(format!(
                        "encoded observation is outside the declared observation space: {issue}"
                    ))),
                },
            );
        encoded.map_err(|error| {
            self.lifecycle = Lifecycle::NeedsReset;
            GymnasiumError::environment_operation(
                operation,
                MutationDisposition::PartiallyCommitted,
                error,
            )
        })
    }

    /// Validate a discrete action against the action space and return its table index.
    fn action_index(&self, action: &ArrayD<usize>) -> GymnasiumResult<usize> {
        if let Some(issue) = self.action_space.check(action).issue() {
            return Err(GymnasiumError::ValueError(format!(
                "action is outside Discrete({}): {issue}",
                self.actions.len()
            )));
        }
        action
            .iter()
            .next()
            .copied()
            .ok_or_else(|| GymnasiumError::ValueError("empty action".into()))
    }
}

/// Wrap an operation failure that left the episode unchanged.
fn unchanged(operation: EnvironmentOperation, message: String) -> GymnasiumError {
    GymnasiumError::environment_operation(
        operation,
        MutationDisposition::Unchanged,
        GymnasiumError::ValueError(message),
    )
}

/// Report an episode failure as Gymnasium's unchanged-state operation error.
fn episode_error<D: fmt::Display>(
    operation: EnvironmentOperation,
    error: &EnvironmentError<D>,
) -> GymnasiumError {
    unchanged(operation, error.to_string())
}

impl<E> gymnasium::Env for GraphEnv<E>
where
    E: GymGraphEvaluator,
    E::Error: fmt::Display,
{
    type DType = f32;
    type TensorLike = ArrayD<f32>;
    type ActionDType = usize;
    type ActionTensorLike = ArrayD<usize>;
    type Config = GraphEnvConfig<E>;
    type ActionSpace = DiscreteSpace;
    type ObservationSpace = BoxSpace<f32>;
    type RewardType = f64;
    type InfoType = Info;

    fn action_space(&self) -> &Self::ActionSpace {
        &self.action_space
    }

    fn observation_space(&self) -> &Self::ObservationSpace {
        &self.observation_space
    }

    fn new(cfg: Self::Config) -> GymnasiumResult<Self> {
        if cfg.actions.is_empty() {
            return Err(GymnasiumError::InvalidConfigError(
                "the action table must not be empty".into(),
            ));
        }
        let observation_space = cfg.evaluator.observation_space()?;
        let action_space = DiscreteSpace::new(cfg.actions.len())?;
        let episode = GraphEnvironment::try_new(
            cfg.graph,
            cfg.seed,
            cfg.max_steps,
            cfg.max_edits_per_step,
            cfg.graph_limits,
            cfg.evaluator,
        )
        .map_err(|error| GymnasiumError::InvalidConfigError(error.to_string()))?;
        Ok(Self {
            episode,
            actions: cfg.actions,
            action_space,
            observation_space,
            lifecycle: Lifecycle::NeedsReset,
        })
    }

    fn step(&mut self, action: Self::ActionTensorLike) -> GymnasiumResult<StepReturn<Self>> {
        let operation = EnvironmentOperation::Step;
        match self.lifecycle {
            Lifecycle::Running => {}
            Lifecycle::NeedsReset => {
                return Err(GymnasiumError::EnvLifecycleError(
                    "call reset before stepping; the episode has not started or has ended".into(),
                ));
            }
            Lifecycle::Closed => {
                return Err(GymnasiumError::EnvLifecycleError(
                    "the environment is closed".into(),
                ));
            }
        }
        let index = self
            .action_index(&action)
            .map_err(|error| unchanged(operation, error.to_string()))?;
        let outcome = self
            .episode
            .step(&self.actions[index])
            .map_err(|error| episode_error(operation, &error))?;
        let observation = self.observation(operation, &outcome)?;
        let terminated = outcome.status == EpisodeStatus::Terminated;
        let truncated = outcome.status == EpisodeStatus::Truncated;
        if terminated || truncated {
            self.lifecycle = Lifecycle::NeedsReset;
        }
        Ok(StepReturn {
            observation,
            reward: outcome.reward,
            terminated,
            truncated,
            info: self.info(),
        })
    }

    fn reset(&mut self) -> GymnasiumResult<ResetReturn<Self>> {
        if self.lifecycle == Lifecycle::Closed {
            return Err(GymnasiumError::EnvLifecycleError(
                "the environment is closed".into(),
            ));
        }
        let outcome = self
            .episode
            .reset()
            .map_err(|error| episode_error(EnvironmentOperation::Reset, &error))?;
        let observation = self.observation(EnvironmentOperation::Reset, &outcome)?;
        self.lifecycle = if outcome.status == EpisodeStatus::Running {
            Lifecycle::Running
        } else {
            Lifecycle::NeedsReset
        };
        Ok(ResetReturn {
            observation,
            info: self.info(),
        })
    }

    /// Graph episodes have no frames; rendering returns [`RenderOutput::None`] until closed.
    fn render(&mut self) -> GymnasiumResult<RenderOutput> {
        if self.lifecycle == Lifecycle::Closed {
            return Err(GymnasiumError::EnvLifecycleError(
                "the environment is closed".into(),
            ));
        }
        Ok(RenderOutput::None)
    }

    fn close(&mut self) -> GymnasiumResult<()> {
        self.lifecycle = Lifecycle::Closed;
        Ok(())
    }
}

/// Build the shape-`[1]` action tensor for discrete action `index`.
#[must_use]
pub fn discrete_action(index: usize) -> ArrayD<usize> {
    ArrayD::from_elem(IxDyn(&[1]), index)
}
