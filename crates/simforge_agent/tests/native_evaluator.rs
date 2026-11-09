//! A graph episode driven by the native evaluator, with real geometry as the observation.

use simforge_agent::{
    EnvironmentError, EpisodeStatus, Evaluation, GraphAction, GraphEnvironment, GraphEvaluator,
};
use simforge_core::{CancellationToken, Error, GenerationLimits, GeometryStats, Seed};
use simforge_graph::{Graph, GraphEdit, GraphLimits, Operation};
use std::fmt;

fn successful<T, E: fmt::Debug>(result: Result<T, E>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("expected success, got {error:?}"),
    }
}

struct NativeGraphEvaluator {
    limits: GenerationLimits,
}

impl GraphEvaluator for NativeGraphEvaluator {
    type Observation = GeometryStats;
    type Error = Error;

    fn evaluate(
        &mut self,
        graph: &Graph,
        seed: Seed,
    ) -> Result<Evaluation<GeometryStats>, Self::Error> {
        self.evaluate_mesh(graph, seed, &CancellationToken::new())
    }

    fn evaluate_cancellable(
        &mut self,
        graph: &Graph,
        seed: Seed,
        cancellation: &CancellationToken,
    ) -> Result<Evaluation<GeometryStats>, Self::Error> {
        self.evaluate_mesh(graph, seed, cancellation)
    }
}

impl NativeGraphEvaluator {
    fn evaluate_mesh(
        &self,
        graph: &Graph,
        seed: Seed,
        cancellation: &CancellationToken,
    ) -> Result<Evaluation<GeometryStats>, Error> {
        let mesh =
            simforge_native::evaluate_graph_cancellable(graph, seed, &self.limits, cancellation)?;
        let observation = GeometryStats {
            objects: 1,
            vertices: mesh.positions.len(),
            triangles: mesh.triangles.len(),
            bounds: None,
        };
        let reward = f64::from(u32::try_from(observation.triangles).unwrap_or(u32::MAX));
        Ok(Evaluation::new(observation, reward, false))
    }
}

#[test]
fn graph_environment_evaluates_candidate_with_native_geometry() {
    let evaluator = NativeGraphEvaluator {
        limits: GenerationLimits::default(),
    };
    let mut environment = successful(GraphEnvironment::try_new(
        Graph::cube([1.0; 3]),
        Seed(7),
        2,
        1,
        GraphLimits::default(),
        evaluator,
    ));
    let outcome = successful(environment.step(&GraphAction::new(vec![GraphEdit::Replace {
        id: "cube".into(),
        operation: Operation::Grid {
            size: [2.0, 3.0],
            subdivisions: [2, 3],
        },
    }])));

    assert_eq!(outcome.observation.objects, 1, "one graph object evaluated");
    assert_eq!(outcome.observation.vertices, 12, "2x3 grid vertex count");
    assert_eq!(outcome.observation.triangles, 12, "2x3 grid triangle count");
    assert_eq!(outcome.reward, 12.0);
    assert_eq!(outcome.status, EpisodeStatus::Running);
    assert!(matches!(
        environment.step(&GraphAction::new(vec![GraphEdit::Replace {
            id: "cube".into(),
            operation: Operation::Cube {
                size: [f64::NAN; 3]
            },
        }])),
        Err(EnvironmentError::Graph(_))
    ));
}
