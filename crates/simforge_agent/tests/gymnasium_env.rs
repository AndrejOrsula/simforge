//! A graph episode driven through the Gymnasium `Env` API with the native evaluator.

use gymnasium::space::{BoxBounds, BoxSpace};
use gymnasium::{
    CheckOptions, Env, GymnasiumError, GymnasiumResult, InfoValue, MutationDisposition, check_env,
};
use ndarray::{ArrayD, IxDyn};
use simforge_agent::{
    Evaluation, GRAPH_NODES_KEY, GraphAction, GraphEnv, GraphEnvConfig, GraphEvaluator,
    GymGraphEvaluator, STEP_KEY, discrete_action,
};
use simforge_core::{Error, GenerationLimits, Seed};
use simforge_graph::{Graph, GraphEdit, Operation};
use std::fmt;

const TARGET_TRIANGLES: usize = 32;

fn successful<T, E: fmt::Debug>(result: Result<T, E>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("expected success, got {error:?}"),
    }
}

/// Observation: vertex count, triangle count and the three bounding-box extents.
#[derive(Debug)]
struct NativeEvaluator {
    limits: GenerationLimits,
    /// Replace every encoded value with this one, to test out-of-space encodings.
    encode_override: Option<f32>,
}

impl NativeEvaluator {
    fn new() -> Self {
        Self {
            limits: GenerationLimits::default(),
            encode_override: None,
        }
    }
}

impl GraphEvaluator for NativeEvaluator {
    type Observation = [f64; 5];
    type Error = Error;

    fn evaluate(&mut self, graph: &Graph, seed: Seed) -> Result<Evaluation<[f64; 5]>, Error> {
        let mesh = simforge_native::evaluate_graph(graph, seed, &self.limits)?;
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for position in &mesh.positions {
            for axis in 0..3 {
                min[axis] = min[axis].min(position[axis]);
                max[axis] = max[axis].max(position[axis]);
            }
        }
        #[allow(clippy::cast_precision_loss)]
        let observation = [
            mesh.positions.len() as f64,
            mesh.triangles.len() as f64,
            max[0] - min[0],
            max[1] - min[1],
            max[2] - min[2],
        ];
        #[allow(clippy::cast_precision_loss)]
        let reward = -(mesh.triangles.len().abs_diff(TARGET_TRIANGLES) as f64);
        let terminated = mesh.triangles.len() == TARGET_TRIANGLES;
        Ok(Evaluation::new(observation, reward, terminated))
    }
}

impl GymGraphEvaluator for NativeEvaluator {
    fn observation_space(&self) -> GymnasiumResult<BoxSpace<f32>> {
        BoxSpace::new(vec![5], BoxBounds::Identical((0.0, 1.0e9)))
    }

    fn encode(&self, observation: &[f64; 5]) -> GymnasiumResult<ArrayD<f32>> {
        #[allow(clippy::cast_possible_truncation)]
        let values = observation
            .iter()
            .map(|value| self.encode_override.unwrap_or(*value as f32))
            .collect();
        Ok(ArrayD::from_shape_vec(IxDyn(&[5]), values)?)
    }
}

fn grid_action(subdivisions: u32) -> GraphAction {
    GraphAction::new(vec![GraphEdit::Replace {
        id: "cube".into(),
        operation: Operation::Grid {
            size: [2.0, 2.0],
            subdivisions: [subdivisions, subdivisions],
        },
    }])
}

fn initial_graph() -> Graph {
    Graph::cube([1.0; 3])
}

fn config(max_steps: usize) -> GraphEnvConfig<NativeEvaluator> {
    GraphEnvConfig::new(
        initial_graph(),
        Seed(17),
        max_steps,
        vec![grid_action(2), grid_action(4)],
        NativeEvaluator::new(),
    )
}

fn info_u64(info: &gymnasium::Info, key: &str) -> u64 {
    match info.get(key) {
        Some(InfoValue::U64(value)) => *value,
        other => panic!("expected u64 info {key}, got {other:?}"),
    }
}

#[test]
fn environment_passes_the_strict_gymnasium_checker() {
    let mut env = successful(GraphEnv::new(config(4)));
    let report = successful(check_env(&mut env, CheckOptions::strict()));
    assert!(
        report.issues().is_empty(),
        "checker issues: {:?}",
        report.issues()
    );
}

#[test]
fn discrete_actions_drive_the_episode_to_termination_and_reset_replays_it() {
    let mut env = successful(GraphEnv::new(config(4)));
    assert_eq!(
        env.action_space().end(),
        2,
        "one discrete action per table entry"
    );
    assert!(
        matches!(
            env.step(discrete_action(0)),
            Err(GymnasiumError::EnvLifecycleError(_))
        ),
        "stepping before reset must fail"
    );

    let reset = successful(env.reset());
    assert_eq!(
        reset.observation.shape(),
        [5],
        "observation has five features"
    );
    assert_eq!(
        info_u64(&reset.info, STEP_KEY),
        0,
        "reset reports step zero"
    );
    assert_eq!(
        info_u64(&reset.info, GRAPH_NODES_KEY),
        1,
        "initial graph has one node"
    );

    let coarse = successful(env.step(discrete_action(0)));
    assert!(
        !coarse.terminated && !coarse.truncated,
        "coarse grid continues the episode"
    );
    assert_eq!(
        coarse.observation[[1]],
        8.0,
        "a 2x2 grid has eight triangles"
    );

    let target = successful(env.step(discrete_action(1)));
    assert!(
        target.terminated && !target.truncated,
        "target triangle count terminates"
    );
    assert_eq!(target.reward, 0.0, "target reward is zero");
    assert_eq!(info_u64(&target.info, STEP_KEY), 2, "two committed steps");
    assert!(
        matches!(
            env.step(discrete_action(0)),
            Err(GymnasiumError::EnvLifecycleError(_))
        ),
        "stepping after termination must fail"
    );

    let replay = successful(env.reset());
    assert_eq!(
        replay.observation, reset.observation,
        "reset replays the first observation"
    );
    assert_eq!(
        env.graph(),
        &initial_graph(),
        "reset restores the initial graph"
    );
    let replay_coarse = successful(env.step(discrete_action(0)));
    assert_eq!(
        replay_coarse.observation, coarse.observation,
        "steps replay exactly"
    );
    assert_eq!(
        replay_coarse.reward, coarse.reward,
        "rewards replay exactly"
    );
}

#[test]
fn step_budget_truncates() {
    let mut env = successful(GraphEnv::new(config(1)));
    successful(env.reset());
    let step = successful(env.step(discrete_action(0)));
    assert!(
        step.truncated && !step.terminated,
        "one-step budget truncates"
    );
}

#[test]
fn rejected_actions_leave_the_episode_unchanged() {
    let mut env = successful(GraphEnv::new(config(4)));
    successful(env.reset());
    for action in [discrete_action(2), ArrayD::from_elem(IxDyn(&[2]), 0)] {
        match env.step(action) {
            Err(GymnasiumError::EnvironmentOperationError { disposition, .. }) => assert_eq!(
                disposition,
                MutationDisposition::Unchanged,
                "invalid action reports unchanged state"
            ),
            other => panic!("expected an operation error, got {other:?}"),
        }
    }
    assert_eq!(env.episode().step_count(), 0, "no step was committed");
    assert_eq!(env.graph(), &initial_graph(), "graph is unchanged");
    successful(env.step(discrete_action(0)));
}

#[test]
fn out_of_space_observations_require_a_reset() {
    let mut cfg = config(4);
    cfg.evaluator.encode_override = Some(-1.0);
    let mut env = successful(GraphEnv::new(cfg));
    match env.reset() {
        Err(GymnasiumError::EnvironmentOperationError { disposition, .. }) => assert_eq!(
            disposition,
            MutationDisposition::PartiallyCommitted,
            "encoding failure happens after the reset is committed"
        ),
        other => panic!("expected an operation error, got {other:?}"),
    }
    assert!(
        matches!(
            env.step(discrete_action(0)),
            Err(GymnasiumError::EnvLifecycleError(_))
        ),
        "a failed encoding requires a reset"
    );
}

#[test]
fn invalid_configuration_and_closed_environment_fail() {
    let mut empty = config(4);
    empty.actions.clear();
    assert!(
        matches!(
            GraphEnv::new(empty),
            Err(GymnasiumError::InvalidConfigError(_))
        ),
        "an empty action table is rejected"
    );
    assert!(
        matches!(
            GraphEnv::new(config(0)),
            Err(GymnasiumError::InvalidConfigError(_))
        ),
        "a zero step budget is rejected"
    );

    let mut env = successful(GraphEnv::new(config(4)));
    successful(env.reset());
    successful(env.close());
    assert!(env.reset().is_err(), "reset fails after close");
    assert!(env.render().is_err(), "render fails after close");
    assert!(
        env.step(discrete_action(0)).is_err(),
        "step fails after close"
    );
}
