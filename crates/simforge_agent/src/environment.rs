//! Bounded graph-edit episodes and caller-owned evaluators.

use std::error::Error as StdError;
use std::fmt;

use serde::{Deserialize, Serialize};
use simforge_core::{CancellationToken, Seed};
use simforge_graph::{Graph, GraphEdit, GraphError, GraphLimits};

/// One bounded batch of edits to the current graph.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct GraphAction {
    /// Ordered edits applied atomically to a candidate graph.
    pub edits: Vec<GraphEdit>,
}

impl GraphAction {
    /// Create an action from its ordered graph edits.
    ///
    /// This constructor does not validate edits; [`Graph::apply`] validates
    /// them against graph limits when the environment processes the action.
    #[must_use]
    pub fn new(edits: Vec<GraphEdit>) -> Self {
        Self { edits }
    }
}

/// Evaluator result for one candidate graph.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Evaluation<O> {
    /// Observation produced by evaluating the candidate graph.
    pub observation: O,
    /// Finite task reward for this evaluation.
    pub reward: f64,
    /// Set when the task has reached a natural terminal condition.
    pub terminated: bool,
}

impl<O> Evaluation<O> {
    /// Create an evaluation result.
    ///
    /// This constructor does not validate the reward; the environment rejects
    /// non-finite rewards before committing state.
    #[must_use]
    pub fn new(observation: O, reward: f64, terminated: bool) -> Self {
        Self {
            observation,
            reward,
            terminated,
        }
    }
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
    /// What one evaluation reports about the graph, returned with each reset and step.
    type Observation;
    /// Evaluation failure, wrapped in [`EnvironmentError::Evaluation`].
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

    /// Evaluate one graph with a cooperative cancellation token.
    ///
    /// The default preserves existing evaluator implementations and cannot
    /// interrupt their `evaluate` call. Implementations that can stop work
    /// early may override this method.
    ///
    /// # Errors
    ///
    /// Returns the evaluator's error when the graph cannot be evaluated.
    fn evaluate_cancellable(
        &mut self,
        graph: &Graph,
        seed: Seed,
        _cancellation: &CancellationToken,
    ) -> Result<Evaluation<Self::Observation>, Self::Error> {
        self.evaluate(graph, seed)
    }
}

/// Distinguishes natural completion from a step-budget cutoff.
///
/// `Terminated` is reported when the evaluator marks an evaluation as naturally
/// complete. `Truncated` is reported when a successful step reaches the
/// environment's step limit without natural termination.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum EpisodeStatus {
    /// The episode can accept another step.
    Running,
    /// The evaluator reported natural task completion.
    Terminated,
    /// The step budget ended before natural task completion.
    Truncated,
}

/// Observation and finite reward returned by a successful reset or step.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct StepOutcome<O> {
    /// Observation produced by the evaluation.
    pub observation: O,
    /// Finite reward produced by the evaluation.
    pub reward: f64,
    /// Status after the successful reset or step.
    pub status: EpisodeStatus,
    /// Committed episode step; reset outcomes use zero.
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
    /// Compatibility constructor that delegates to [`Self::try_new`].
    ///
    /// Use [`Self::try_new`] for the named fallible constructor. This method
    /// keeps the same validation behavior for existing callers.
    ///
    /// # Errors
    ///
    /// Returns an error when `max_steps` is zero or the initial graph violates
    /// `graph_limits`. See [`Self::try_new`] for the named fallible constructor.
    pub fn new(
        graph: Graph,
        seed: Seed,
        max_steps: usize,
        max_edits_per_step: usize,
        graph_limits: GraphLimits,
        evaluator: E,
    ) -> Result<Self, EnvironmentError<E::Error>> {
        Self::try_new(
            graph,
            seed,
            max_steps,
            max_edits_per_step,
            graph_limits,
            evaluator,
        )
    }

    /// Create an episode after validating its initial graph and step limit.
    ///
    /// `max_edits_per_step` may be zero, which permits only empty actions.
    ///
    /// # Errors
    ///
    /// Returns an error when `max_steps` is zero or the initial graph violates
    /// `graph_limits`.
    pub fn try_new(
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

    /// Return the graph from the most recently committed environment state.
    ///
    /// Failed validation, evaluation, or cancellation leaves this value unchanged.
    #[must_use]
    pub fn graph(&self) -> &Graph {
        &self.graph
    }

    /// Return the status from the most recently committed environment state.
    ///
    /// Failed validation, evaluation, or cancellation leaves this value unchanged.
    #[must_use]
    pub fn status(&self) -> EpisodeStatus {
        self.status
    }

    /// Return the step count from the most recently committed environment state.
    ///
    /// Failed validation, evaluation, or cancellation leaves this value unchanged.
    #[must_use]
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
    /// Returns [`EnvironmentError::Cancelled`] if the evaluator cancels the token supplied
    /// to its cancellation hook, or an error when evaluation fails or produces a non-finite
    /// reward.
    pub fn reset(&mut self) -> Result<StepOutcome<E::Observation>, EnvironmentError<E::Error>> {
        self.reset_cancellable(&CancellationToken::new())
    }

    /// Evaluate the original graph with cooperative cancellation, then reset
    /// graph, step count, and status.
    ///
    /// Cancellation before evaluation or after it returns leaves environment
    /// state unchanged. A legacy evaluator using the default cancellation hook
    /// cannot be interrupted while its `evaluate` call is running. Evaluator
    /// state and external side effects cannot be rolled back.
    ///
    /// # Errors
    ///
    /// Returns [`EnvironmentError::Cancelled`] when cancellation is observed,
    /// or an error when evaluation fails or produces a non-finite reward.
    pub fn reset_cancellable(
        &mut self,
        cancellation: &CancellationToken,
    ) -> Result<StepOutcome<E::Observation>, EnvironmentError<E::Error>> {
        let seed = self.seed.derive("simforge_agent.reset", 0);
        let evaluation = evaluate(&mut self.evaluator, &self.initial_graph, seed, cancellation)?;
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
    /// Returns [`EnvironmentError::Cancelled`] if the evaluator cancels the token supplied
    /// to its cancellation hook, or an error when the episode has finished, the action
    /// exceeds its edit bound, graph validation fails, the step counter overflows,
    /// evaluation fails, or the reward is non-finite.
    pub fn step(
        &mut self,
        action: &GraphAction,
    ) -> Result<StepOutcome<E::Observation>, EnvironmentError<E::Error>> {
        self.step_cancellable(action, &CancellationToken::new())
    }

    /// Validate and evaluate a candidate with cooperative cancellation before
    /// committing graph or step state.
    ///
    /// Cancellation is checked before action validation and immediately after
    /// evaluator return. Any observed cancellation leaves graph, step count,
    /// and status unchanged. A legacy evaluator cannot be interrupted while
    /// its `evaluate` call is running; evaluator state and external effects are
    /// outside the rollback guarantee.
    ///
    /// # Errors
    ///
    /// Returns an error when cancellation is observed, the episode has
    /// finished, the action exceeds its edit bound, graph validation fails,
    /// the step counter overflows, evaluation fails, or the reward is
    /// non-finite.
    pub fn step_cancellable(
        &mut self,
        action: &GraphAction,
        cancellation: &CancellationToken,
    ) -> Result<StepOutcome<E::Observation>, EnvironmentError<E::Error>> {
        let candidate = self.candidate(action, cancellation)?;
        let next_step = self
            .step
            .checked_add(1)
            .ok_or(EnvironmentError::StepOverflow)?;
        let seed = self.seed.derive(
            "simforge_agent.step",
            u64::try_from(self.step).unwrap_or(u64::MAX),
        );
        let evaluation = evaluate(&mut self.evaluator, &candidate, seed, cancellation)?;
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

impl<E: GraphEvaluator> GraphEnvironment<E> {
    /// The graph an action would produce, if the episode still runs and the action is
    /// within its edit bound. Nothing is committed.
    fn candidate(
        &self,
        action: &GraphAction,
        cancellation: &CancellationToken,
    ) -> Result<Graph, EnvironmentError<E::Error>> {
        if cancellation.is_cancelled() {
            return Err(EnvironmentError::Cancelled);
        }
        if self.status != EpisodeStatus::Running {
            return Err(EnvironmentError::EpisodeFinished(self.status));
        }
        if action.edits.len() > self.max_edits_per_step {
            return Err(EnvironmentError::TooManyEdits {
                actual: action.edits.len(),
                limit: self.max_edits_per_step,
            });
        }
        Ok(self.graph.apply(&action.edits, &self.graph_limits)?)
    }
}

/// Evaluate a graph, reporting cancellation seen before the call or once it returns
/// ahead of the evaluator's own result, and rejecting a non-finite reward.
fn evaluate<E: GraphEvaluator>(
    evaluator: &mut E,
    graph: &Graph,
    seed: Seed,
    cancellation: &CancellationToken,
) -> Result<Evaluation<E::Observation>, EnvironmentError<E::Error>> {
    if cancellation.is_cancelled() {
        return Err(EnvironmentError::Cancelled);
    }
    let result = evaluator.evaluate_cancellable(graph, seed, cancellation);
    if cancellation.is_cancelled() {
        return Err(EnvironmentError::Cancelled);
    }
    let evaluation = result.map_err(EnvironmentError::Evaluation)?;
    validate_reward(evaluation.reward)?;
    Ok(evaluation)
}

fn validate_reward<E>(reward: f64) -> Result<(), EnvironmentError<E>> {
    if reward.is_finite() {
        Ok(())
    } else {
        Err(EnvironmentError::NonFiniteReward)
    }
}

/// Failure to construct or operate a graph episode.
///
/// Errors include invalid limits or edits, cancellation, finished or
/// overflowing episodes, and evaluator failures or non-finite rewards. Only a
/// wrapped graph error is exposed through [`std::error::Error::source`].
#[must_use]
#[derive(Debug)]
#[non_exhaustive]
pub enum EnvironmentError<E> {
    /// The shared cancellation token was cancelled before commit.
    Cancelled,
    /// An environment limit is invalid; the contained text identifies it.
    InvalidLimit(&'static str),
    /// An action contained more edits than permitted.
    TooManyEdits {
        /// Number of edits in the rejected action.
        actual: usize,
        /// Maximum number of edits allowed per action.
        limit: usize,
    },
    /// A step was attempted after the episode had finished.
    EpisodeFinished(EpisodeStatus),
    /// The episode step counter cannot be incremented.
    StepOverflow,
    /// The evaluator returned a non-finite reward.
    NonFiniteReward,
    /// Applying the action failed graph validation.
    Graph(GraphError),
    /// Evaluating the candidate graph failed.
    Evaluation(E),
}

impl<E: fmt::Display> fmt::Display for EnvironmentError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => formatter.write_str("operation cancelled"),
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

impl<E: fmt::Debug + fmt::Display> StdError for EnvironmentError<E> {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Graph(error) => Some(error),
            Self::Cancelled
            | Self::InvalidLimit(_)
            | Self::TooManyEdits { .. }
            | Self::EpisodeFinished(_)
            | Self::StepOverflow
            | Self::NonFiniteReward
            | Self::Evaluation(_) => None,
        }
    }
}

impl<E> From<GraphError> for EnvironmentError<E> {
    fn from(error: GraphError) -> Self {
        Self::Graph(error)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::convert::Infallible;
    use std::error::Error as _;
    use std::fmt;

    use super::{
        EnvironmentError, EpisodeStatus, Evaluation, GraphAction, GraphEnvironment, GraphError,
        GraphEvaluator,
    };
    use simforge_core::{CancellationToken, Seed};
    use simforge_graph::{Graph, GraphEdit, GraphLimits, Operation};

    fn successful<T, E: fmt::Debug>(result: Result<T, E>) -> T {
        match result {
            Ok(value) => value,
            Err(error) => panic!("expected success, got {error:?}"),
        }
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
            Ok(Evaluation::new(
                graph.nodes.len() ^ usize::try_from(seed.0).unwrap_or(usize::MAX),
                f64::from(u32::try_from(graph.nodes.len()).unwrap_or(u32::MAX)),
                false,
            ))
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
        GraphAction::new(vec![GraphEdit::Add {
            id: "other".into(),
            operation: Operation::Cube { size: [0.5; 3] },
        }])
    }

    struct CancellingEvaluator {
        calls: Cell<usize>,
        cancel_on_call: Cell<bool>,
    }

    impl GraphEvaluator for CancellingEvaluator {
        type Observation = usize;
        type Error = Infallible;

        fn evaluate(&mut self, graph: &Graph, _: Seed) -> Result<Evaluation<usize>, Infallible> {
            self.calls.set(self.calls.get() + 1);
            Ok(Evaluation::new(graph.nodes.len(), 1.0, false))
        }

        fn evaluate_cancellable(
            &mut self,
            graph: &Graph,
            seed: Seed,
            cancellation: &CancellationToken,
        ) -> Result<Evaluation<usize>, Infallible> {
            let evaluation = self.evaluate(graph, seed)?;
            if self.cancel_on_call.get() {
                cancellation.cancel();
            }
            Ok(evaluation)
        }
    }

    fn cancellable_environment(max_steps: usize) -> GraphEnvironment<CancellingEvaluator> {
        successful(GraphEnvironment::new(
            Graph::cube([1.0; 3]),
            Seed(42),
            max_steps,
            2,
            GraphLimits::default(),
            CancellingEvaluator {
                calls: Cell::new(0),
                cancel_on_call: Cell::new(false),
            },
        ))
    }

    #[test]
    fn graph_action_commits_only_after_validation_and_evaluation() {
        let mut env = environment(3);
        let original = env.graph().clone();
        let invalid = GraphAction::new(vec![GraphEdit::Remove { id: "cube".into() }]);
        assert!(matches!(
            env.step(&invalid),
            Err(EnvironmentError::Graph(_))
        ));
        assert_eq!(env.graph(), &original);
        assert_eq!(env.step_count(), 0, "failed step must not advance episode");

        env.evaluator.fail.set(true);
        assert!(matches!(
            env.step(&add_cube_action()),
            Err(EnvironmentError::Evaluation(_))
        ));
        assert_eq!(env.graph(), &original);
        assert_eq!(
            env.step_count(),
            0,
            "evaluator failure must not advance episode"
        );
    }

    #[test]
    fn graph_action_limits_episode_status_and_reset_are_reproducible() {
        let mut env = environment(1);
        let over_limit = GraphAction::new(vec![add_cube_action().edits[0].clone(); 3]);
        assert!(matches!(
            env.step(&over_limit),
            Err(EnvironmentError::TooManyEdits { .. })
        ));
        let first = successful(env.step(&add_cube_action()));
        assert_eq!(first.status, EpisodeStatus::Truncated);
        assert_eq!(first.step, 1);
        assert!(matches!(
            env.step(&GraphAction::new(vec![])),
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
    fn reset_evaluates_with_the_first_seed_of_its_own_stream() {
        let mut environment = environment(4);
        let outcome = successful(environment.reset());
        let seed = Seed(42).derive("simforge_agent.reset", 0);
        assert_eq!(
            outcome.observation,
            1 ^ usize::try_from(seed.0).unwrap_or(usize::MAX),
            "the reset seed is part of episode reproducibility"
        );
    }

    #[test]
    fn precancelled_reset_and_step_do_not_invoke_evaluator() {
        let mut env = cancellable_environment(2);
        let cancellation = CancellationToken::new();
        cancellation.cancel();
        assert!(matches!(
            env.step_cancellable(&add_cube_action(), &cancellation),
            Err(EnvironmentError::Cancelled)
        ));
        assert!(matches!(
            env.reset_cancellable(&cancellation),
            Err(EnvironmentError::Cancelled)
        ));
        assert_eq!(env.evaluator.calls.get(), 0);
        assert_eq!(env.graph(), &Graph::cube([1.0; 3]));
        assert_eq!(env.step_count(), 0);
        assert_eq!(env.status(), EpisodeStatus::Running);
    }

    #[test]
    fn cancellation_during_step_evaluation_rolls_back_episode_state() {
        let mut env = cancellable_environment(2);
        let original_graph = env.graph().clone();
        let original_status = env.status();
        env.evaluator.cancel_on_call.set(true);
        let cancellation = CancellationToken::new();

        assert!(matches!(
            env.step_cancellable(&add_cube_action(), &cancellation),
            Err(EnvironmentError::Cancelled)
        ));
        assert!(cancellation.is_cancelled());
        assert_eq!(env.evaluator.calls.get(), 1);
        assert_eq!(env.graph(), &original_graph);
        assert_eq!(env.step_count(), 0);
        assert_eq!(env.status(), original_status);
    }

    #[test]
    fn cancellation_during_reset_evaluation_preserves_current_episode() {
        let mut env = cancellable_environment(3);
        successful(env.step(&add_cube_action()));
        let original_graph = env.graph().clone();
        let original_status = env.status();
        let original_step = env.step_count();
        env.evaluator.cancel_on_call.set(true);
        let cancellation = CancellationToken::new();

        assert!(matches!(
            env.reset_cancellable(&cancellation),
            Err(EnvironmentError::Cancelled)
        ));
        assert!(cancellation.is_cancelled());
        assert_eq!(env.graph(), &original_graph);
        assert_eq!(
            env.step_count(),
            original_step,
            "cancelled reset must preserve episode step"
        );
        assert_eq!(env.status(), original_status);
    }

    #[test]
    fn cancellable_and_legacy_episode_methods_have_matching_success_results() {
        let mut legacy = environment(3);
        let mut cancellable = environment(3);
        assert_eq!(
            successful(legacy.step(&add_cube_action())),
            successful(cancellable.step_cancellable(&add_cube_action(), &CancellationToken::new()))
        );
        assert_eq!(legacy.graph(), cancellable.graph());
        assert_eq!(legacy.step_count(), cancellable.step_count());
        assert_eq!(legacy.status(), cancellable.status());
        assert_eq!(
            successful(legacy.reset()),
            successful(cancellable.reset_cancellable(&CancellationToken::new()))
        );
        assert_eq!(legacy.graph(), cancellable.graph());
        assert_eq!(legacy.step_count(), cancellable.step_count());
        assert_eq!(legacy.status(), cancellable.status());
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
                Ok(Evaluation::new(graph.nodes.len(), 1.0, true))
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
        let outcome = successful(env.step(&GraphAction::new(vec![])));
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
                Ok(Evaluation::new((), f64::NAN, false))
            }
        }
        assert!(matches!(
            GraphEnvironment::try_new(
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
            env.step(&GraphAction::new(vec![])),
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
        let source = graph_error.source().expect("graph source is exposed");
        assert!(source.downcast_ref::<GraphError>().is_some());

        let evaluator_error = EnvironmentError::Evaluation(DisplayOnly);
        assert!(evaluator_error.source().is_none());
    }

    #[test]
    fn every_error_states_what_failed() {
        let cases: [(EnvironmentError<String>, &str); 8] = [
            (EnvironmentError::Cancelled, "operation cancelled"),
            (
                EnvironmentError::InvalidLimit("max_steps"),
                "invalid environment limit: max_steps",
            ),
            (
                EnvironmentError::TooManyEdits {
                    actual: 3,
                    limit: 2,
                },
                "action has 3 edits; limit is 2",
            ),
            (
                EnvironmentError::EpisodeFinished(EpisodeStatus::Truncated),
                "episode has finished with status Truncated",
            ),
            (
                EnvironmentError::StepOverflow,
                "episode step counter overflow",
            ),
            (
                EnvironmentError::NonFiniteReward,
                "evaluator returned a non-finite reward",
            ),
            (
                EnvironmentError::Graph(GraphError::Cycle),
                "graph edit failed: graph contains a cycle",
            ),
            (
                EnvironmentError::Evaluation("solver diverged".to_owned()),
                "evaluation failed: solver diverged",
            ),
        ];
        for (error, message) in cases {
            assert_eq!(error.to_string(), message, "message of {error:?}");
        }
    }
}
