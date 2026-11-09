//! Runs a graph-editing episode on a validated proposal with a native evaluator that scores
//! triangle count and extents against a target.

use simforge::agent::{
    EpisodeStatus, Evaluation, GraphAction, GraphEnvironment, GraphEvaluator, Proposal,
    ProposalPolicy, StepOutcome,
};
use simforge::core::{
    AssetRecipe, Bounds, Error, GenerationLimits, GeometrySource, GeometryStats, Seed,
};
use simforge::graph::{Graph, GraphEdit, GraphLimits, Operation};
use simforge::native;
use std::{array, error};

const TARGET_TRIANGLES: usize = 32;
const TARGET_EXTENTS: [f64; 3] = [2.0, 2.0, 0.0];

struct NativeEvaluator {
    limits: GenerationLimits,
}

impl NativeEvaluator {
    fn inspect(&self, graph: &Graph, seed: Seed) -> Result<GeometryStats, Error> {
        let mesh = native::evaluate_graph(graph, seed, &self.limits)?;
        let Some(first) = mesh.positions.first().copied() else {
            return Err(Error::Backend(
                "native evaluator returned no vertices".into(),
            ));
        };
        let mut min = first;
        let mut max = first;
        for position in &mesh.positions[1..] {
            for axis in 0..3 {
                min[axis] = min[axis].min(position[axis]);
                max[axis] = max[axis].max(position[axis]);
            }
        }
        Ok(GeometryStats {
            objects: 1,
            vertices: mesh.positions.len(),
            triangles: mesh.triangles.len(),
            bounds: Some(Bounds { min, max }),
        })
    }

    fn reward(stats: &GeometryStats) -> f64 {
        // Graph evaluation is bounded to 20M triangles, exactly representable by f64.
        #[allow(clippy::cast_precision_loss)]
        let triangle_error = stats.triangles.abs_diff(TARGET_TRIANGLES) as f64;
        #[allow(clippy::cast_precision_loss)]
        let triangle_score = 1.0 - (triangle_error / TARGET_TRIANGLES as f64).min(1.0);
        let extents = stats.bounds.map_or([0.0; 3], |bounds| {
            array::from_fn::<_, 3, _>(|axis| bounds.max[axis] - bounds.min[axis])
        });
        let extent_error: f64 = extents
            .iter()
            .zip(TARGET_EXTENTS)
            .map(|(actual, target)| (actual - target).abs())
            .sum();
        let extent_score = 1.0 / (1.0 + extent_error);
        (0.75 * triangle_score + 0.25 * extent_score).clamp(0.0, 1.0)
    }
}

impl GraphEvaluator for NativeEvaluator {
    type Observation = GeometryStats;
    type Error = Error;

    fn evaluate(
        &mut self,
        graph: &Graph,
        seed: Seed,
    ) -> Result<Evaluation<GeometryStats>, Self::Error> {
        let observation = self.inspect(graph, seed)?;
        let reward = Self::reward(&observation);
        let terminated = observation.triangles >= TARGET_TRIANGLES;
        Ok(Evaluation::new(observation, reward, terminated))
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

fn print_outcome(label: &str, outcome: &StepOutcome<GeometryStats>) {
    println!(
        "{label}: status={:?}, step={}, observation={:?}, reward={:.3}",
        outcome.status, outcome.step, outcome.observation, outcome.reward
    );
}

fn main() -> Result<(), Box<dyn error::Error>> {
    let proposed = Proposal::new(AssetRecipe::cube("learned-grid", [2.0; 3]));
    let proposal_bytes = serde_json::to_vec(&proposed)?;
    let validated = Proposal::parse_json(&proposal_bytes, &ProposalPolicy::default())?;
    let GeometrySource::Graph { graph } = &validated.recipe.objects[0].geometry else {
        return Err("validated proposal did not contain a portable graph".into());
    };
    let graph = graph.clone();

    let generation_limits = GenerationLimits::default();
    let evaluator = NativeEvaluator {
        limits: generation_limits,
    };
    let mut episode = GraphEnvironment::try_new(
        graph.clone(),
        Seed(17),
        3,
        1,
        GraphLimits::default(),
        evaluator,
    )?;

    let first = episode.step(&grid_action(2))?;
    print_outcome("coarse grid", &first);
    assert!(
        first.observation.vertices > 0 && first.observation.triangles > 0,
        "coarse grid evaluation should produce vertices and triangles"
    );
    assert!(
        (0.0..=1.0).contains(&first.reward),
        "coarse grid reward should stay within its declared range"
    );

    let second = episode.step(&grid_action(4))?;
    print_outcome("target grid", &second);
    assert_eq!(
        second.observation.triangles, TARGET_TRIANGLES,
        "target grid should reach the requested triangle count"
    );
    assert_eq!(
        second.status,
        EpisodeStatus::Terminated,
        "episode should terminate when target triangle count is reached"
    );
    assert!(
        (0.0..=1.0).contains(&second.reward),
        "target grid reward should stay within its declared range"
    );

    let reset = episode.reset()?;
    assert_eq!(
        reset.step, 0,
        "reset should return the episode to step zero"
    );
    assert_eq!(
        episode.graph(),
        &graph,
        "reset should restore the initial graph"
    );
    let replay_first = episode.step(&grid_action(2))?;
    let replay_second = episode.step(&grid_action(4))?;
    assert_eq!(
        replay_first.observation, first.observation,
        "reset replay changed first observation"
    );
    assert_eq!(
        replay_first.reward, first.reward,
        "reset replay changed first reward"
    );
    assert_eq!(
        replay_second.observation, second.observation,
        "reset replay changed second observation"
    );
    assert_eq!(
        replay_second.reward, second.reward,
        "reset replay changed second reward"
    );
    assert_eq!(
        replay_second.status, second.status,
        "reset replay changed terminal status"
    );
    println!("reset replay: identical observations and rewards");

    let mut bounded_episode = GraphEnvironment::try_new(
        graph,
        Seed(17),
        1,
        1,
        GraphLimits::default(),
        NativeEvaluator {
            limits: GenerationLimits::default(),
        },
    )?;
    let truncated = bounded_episode.step(&grid_action(2))?;
    print_outcome("one-step budget", &truncated);
    assert_eq!(
        truncated.status,
        EpisodeStatus::Truncated,
        "one-step budget should truncate before reaching the target"
    );
    Ok(())
}
