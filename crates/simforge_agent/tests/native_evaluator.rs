use simforge_agent::{
    EnvironmentError, EpisodeStatus, Evaluation, GraphAction, GraphEnvironment, GraphEvaluator,
};
use simforge_core::{GenerationLimits, GeometryStats, Seed};
use simforge_graph::{Graph, GraphEdit, GraphLimits, Operation};

struct NativeGraphEvaluator {
    limits: GenerationLimits,
}

impl GraphEvaluator for NativeGraphEvaluator {
    type Observation = GeometryStats;
    type Error = simforge_core::Error;

    fn evaluate(
        &mut self,
        graph: &Graph,
        seed: Seed,
    ) -> Result<Evaluation<GeometryStats>, Self::Error> {
        let mesh = simforge_native::evaluate_graph(graph, seed, &self.limits)?;
        let observation = GeometryStats {
            objects: 1,
            vertices: mesh.positions.len(),
            triangles: mesh.triangles.len(),
            bounds: None,
        };
        Ok(Evaluation {
            reward: observation.triangles as f64,
            observation,
            terminated: false,
        })
    }
}

#[test]
fn graph_environment_evaluates_candidate_with_native_geometry() {
    let evaluator = NativeGraphEvaluator {
        limits: GenerationLimits::default(),
    };
    let mut environment = GraphEnvironment::new(
        Graph::cube([1.0; 3]),
        Seed(7),
        2,
        1,
        GraphLimits::default(),
        evaluator,
    )
    .unwrap();
    let outcome = environment
        .step(&GraphAction {
            edits: vec![GraphEdit::Replace {
                id: "cube".into(),
                operation: Operation::Grid {
                    size: [2.0, 3.0],
                    subdivisions: [2, 3],
                },
            }],
        })
        .unwrap();

    assert_eq!(outcome.observation.objects, 1);
    assert_eq!(outcome.observation.vertices, 12);
    assert_eq!(outcome.observation.triangles, 12);
    assert_eq!(outcome.reward, 12.0);
    assert_eq!(outcome.status, EpisodeStatus::Running);
    assert!(matches!(
        environment.step(&GraphAction {
            edits: vec![GraphEdit::Replace {
                id: "cube".into(),
                operation: Operation::Cube {
                    size: [f64::NAN; 3]
                },
            }],
        }),
        Err(EnvironmentError::Graph(_))
    ));
}
