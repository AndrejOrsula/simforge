//! Cancellable native entry points: pre-cancelled work is rejected, results match the
//! non-cancellable forms, and quality reports keep analysis identity and object order.

use std::collections::BTreeMap;

use simforge_core::{
    AssetRecipe, CancellationToken, Error, GenerationLimits, GeometrySource, Seed,
};
use simforge_graph::{Graph, Operation};

fn graph() -> Graph {
    Graph::new(
        BTreeMap::from([(
            "primitive".into(),
            Operation::Cylinder {
                radius: 1.0,
                depth: 2.0,
                segments: 8,
            },
        )]),
        "primitive",
    )
}

#[test]
fn all_public_cancellable_evaluators_reject_pre_cancelled_work() {
    let cancellation = CancellationToken::new();
    cancellation.cancel();
    let limits = GenerationLimits::default();
    let graph = graph();
    let mut recipe = AssetRecipe::cube("cancellable", [1.0; 3]);
    recipe.objects[0].geometry = GeometrySource::Graph {
        graph: graph.clone(),
    };

    assert!(matches!(
        simforge_native::evaluate_cancellable(&recipe, Seed(0), &limits, &cancellation),
        Err(Error::Cancelled)
    ));
    assert!(matches!(
        simforge_native::evaluate_graph_cancellable(&graph, Seed(0), &limits, &cancellation),
        Err(Error::Cancelled)
    ));
    assert!(matches!(
        simforge_native::evaluate_recipe_graph_cancellable(
            &recipe,
            0,
            Seed(0),
            &limits,
            &cancellation
        ),
        Err(Error::Cancelled)
    ));
    assert!(matches!(
        simforge_native::analyze_quality_cancellable(&recipe, Seed(0), &limits, &cancellation),
        Err(Error::Cancelled)
    ));
}

#[test]
fn cancellable_evaluators_match_existing_wrapper_results() {
    let cancellation = CancellationToken::new();
    let limits = GenerationLimits::default();
    let graph = graph();
    let mut recipe = AssetRecipe::cube("cancellable", [1.0; 3]);
    recipe.objects[0].geometry = GeometrySource::Graph {
        graph: graph.clone(),
    };

    assert_eq!(
        simforge_native::evaluate_cancellable(&recipe, Seed(5), &limits, &cancellation)
            .expect("cancellable recipe evaluates"),
        simforge_native::evaluate(&recipe, Seed(5), &limits).expect("recipe wrapper evaluates")
    );
    assert_eq!(
        simforge_native::evaluate_graph_cancellable(&graph, Seed(5), &limits, &cancellation)
            .expect("cancellable graph evaluates"),
        simforge_native::evaluate_graph(&graph, Seed(5), &limits).expect("graph wrapper evaluates")
    );
    assert_eq!(
        simforge_native::evaluate_recipe_graph_cancellable(
            &recipe,
            0,
            Seed(5),
            &limits,
            &cancellation
        )
        .expect("cancellable recipe graph evaluates"),
        simforge_native::evaluate_recipe_graph(&recipe, 0, Seed(5), &limits)
            .expect("recipe graph wrapper evaluates")
    );
}

#[test]
fn cancellation_token_is_checked_before_uninterruptible_validation() {
    let cancellation = CancellationToken::new();
    cancellation.cancel();
    let mut invalid = AssetRecipe::cube("invalid", [f64::NAN, 1.0, 1.0]);
    invalid.objects[0].geometry = GeometrySource::Graph { graph: graph() };
    assert!(matches!(
        simforge_native::evaluate_cancellable(
            &invalid,
            Seed(0),
            &GenerationLimits::default(),
            &cancellation
        ),
        Err(Error::Cancelled)
    ));
}

#[test]
fn recipe_quality_report_preserves_analysis_identity_and_object_order() {
    let mut recipe = AssetRecipe::cube("first", [1.0; 3]);
    recipe.objects[0].geometry = GeometrySource::Graph { graph: graph() };
    let mut second = recipe.objects[0].clone();
    second.name = "second".into();
    recipe.objects.push(second);

    let limits = GenerationLimits::default();
    let quality = simforge_native::analyze_quality(&recipe, Seed(13), &limits)
        .expect("quality analysis succeeds");
    let native =
        simforge_native::analyze(&recipe, Seed(13), &limits).expect("native analysis succeeds");
    assert_eq!(quality.schema_version, native.schema_version);
    assert_eq!(quality.recipe_hash, native.recipe_hash);
    assert_eq!(quality.generator, native.generator);
    assert_eq!(quality.seed, native.seed);
    assert_eq!(quality.metrics, native.metrics);
    assert_eq!(
        quality
            .objects
            .iter()
            .map(|object| object.name.as_str())
            .collect::<Vec<_>>(),
        ["first", "second"]
    );
    for object in &quality.objects {
        assert_eq!(object.quality.vertices, 18);
        assert_eq!(object.quality.triangles, 32);
        assert_eq!(object.quality.boundary_edges, 0);
        assert_eq!(object.quality.nonmanifold_edges, 0);
        assert_eq!(object.quality.connected_components, 1);
    }

    let cancellation = CancellationToken::new();
    assert_eq!(
        simforge_native::analyze_quality_cancellable(&recipe, Seed(13), &limits, &cancellation)
            .expect("cancellable quality analysis succeeds"),
        quality
    );
}
