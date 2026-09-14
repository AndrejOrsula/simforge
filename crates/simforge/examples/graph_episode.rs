use simforge::{
    agent::{
        EpisodeStatus, Evaluation, GraphAction, GraphEnvironment, GraphEvaluator,
        PROPOSAL_SCHEMA_VERSION, Proposal, ProposalPolicy,
    },
    core::{AssetRecipe, Bounds, Error, GenerationLimits, GeometryStats, Seed},
    graph::{Graph, GraphEdit, GraphLimits, Operation},
    native,
};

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
            std::array::from_fn::<_, 3, _>(|axis| bounds.max[axis] - bounds.min[axis])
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
        Ok(Evaluation {
            terminated: observation.triangles >= TARGET_TRIANGLES,
            observation,
            reward,
        })
    }
}

fn grid_action(subdivisions: u32) -> GraphAction {
    GraphAction {
        edits: vec![GraphEdit::Replace {
            id: "cube".into(),
            operation: Operation::Grid {
                size: [2.0, 2.0],
                subdivisions: [subdivisions, subdivisions],
            },
        }],
    }
}

fn print_outcome(label: &str, outcome: &simforge::agent::StepOutcome<GeometryStats>) {
    println!(
        "{label}: status={:?}, step={}, observation={:?}, reward={:.3}",
        outcome.status, outcome.step, outcome.observation, outcome.reward
    );
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let proposed = Proposal {
        schema_version: PROPOSAL_SCHEMA_VERSION,
        recipe: AssetRecipe::cube("learned-grid", [2.0; 3]),
        provenance: None,
    };
    let proposal_bytes = serde_json::to_vec(&proposed)?;
    let validated = Proposal::parse_json(&proposal_bytes, &ProposalPolicy::default())?;
    let graph = match &validated.recipe.objects[0].geometry {
        simforge::core::GeometrySource::Graph { graph } => graph.clone(),
        _ => return Err("validated proposal did not contain a portable graph".into()),
    };

    let generation_limits = GenerationLimits::default();
    let evaluator = NativeEvaluator {
        limits: generation_limits,
    };
    let mut episode = GraphEnvironment::new(
        graph.clone(),
        Seed(17),
        3,
        1,
        GraphLimits::default(),
        evaluator,
    )?;

    let first = episode.step(&grid_action(2))?;
    print_outcome("coarse grid", &first);
    assert!(first.observation.vertices > 0 && first.observation.triangles > 0);
    assert!((0.0..=1.0).contains(&first.reward));

    let second = episode.step(&grid_action(4))?;
    print_outcome("target grid", &second);
    assert_eq!(second.observation.triangles, TARGET_TRIANGLES);
    assert_eq!(second.status, EpisodeStatus::Terminated);
    assert!((0.0..=1.0).contains(&second.reward));

    let reset = episode.reset()?;
    assert_eq!(reset.step, 0);
    assert_eq!(episode.graph(), &graph);
    let replay_first = episode.step(&grid_action(2))?;
    let replay_second = episode.step(&grid_action(4))?;
    assert_eq!(replay_first.observation, first.observation);
    assert_eq!(replay_first.reward, first.reward);
    assert_eq!(replay_second.observation, second.observation);
    assert_eq!(replay_second.reward, second.reward);
    assert_eq!(replay_second.status, second.status);
    println!("reset replay: identical observations and rewards");

    let mut bounded_episode = GraphEnvironment::new(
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
    assert_eq!(truncated.status, EpisodeStatus::Truncated);
    Ok(())
}
