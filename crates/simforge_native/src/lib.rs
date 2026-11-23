//! Deterministic CPU evaluation, generation, analysis, and mesh diagnostics.

mod graph_eval;
mod native_generator;
pub mod quality;

pub use graph_eval::{
    evaluate_graph, evaluate_graph_cancellable, evaluate_recipe_graph,
    evaluate_recipe_graph_cancellable,
};
pub use native_generator::{
    NativeAnalysis, NativeGenerator, analyze, analyze_cancellable, analyze_quality,
    analyze_quality_cancellable, evaluate, evaluate_cancellable,
};
pub use quality::{
    MeshQuality, NativeQualityAnalysis, ObjectQuality, mesh_quality, mesh_quality_cancellable,
};
