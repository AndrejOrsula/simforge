//! Proposal import roots applied to the engine confine the complete declared input closure.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use simforge::agent::{Proposal, ProposalPolicy};
use simforge_core::{
    AssetRecipe, Error, ExecutionModel, GenerationOutput, GenerationRequest, Generator,
    GeneratorDescriptor, GeometrySource, GeometryStats, OutputFormat, ProducedArtifact, Result,
};
use simforge_engine::{Engine, GenerateOptions};

struct DeclaredInputGenerator {
    transitive_input: PathBuf,
    calls: Arc<AtomicUsize>,
}

impl Generator for DeclaredInputGenerator {
    fn descriptor(&self) -> GeneratorDescriptor {
        GeneratorDescriptor::new(
            "proposal-test",
            "1",
            vec![OutputFormat::Obj],
            ExecutionModel::InProcess,
        )
    }

    fn input_files(&self, recipe: &AssetRecipe) -> Result<Vec<PathBuf>> {
        let mut inputs = vec![self.transitive_input.clone()];
        for object in &recipe.objects {
            if let GeometrySource::Import { path } = &object.geometry {
                inputs.push(path.clone());
            }
        }
        Ok(inputs)
    }

    fn generate(&self, request: &GenerationRequest<'_>) -> Result<GenerationOutput> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let bytes = fs::read(&self.transitive_input)?;
        fs::write(request.output_dir.join("asset.obj"), bytes)?;
        Ok(GenerationOutput::new(
            vec![ProducedArtifact::new("asset.obj", OutputFormat::Obj)],
            GeometryStats::default(),
        ))
    }
}

#[test]
fn proposal_roots_confine_the_complete_declared_closure_when_applied_to_engine() {
    let dir = tempfile::tempdir().expect("temporary fixture directory");
    let root = dir.path().join("allowed");
    fs::create_dir(&root).expect("create proposal root");
    let direct = root.join("mesh.obj");
    let inside = root.join("texture.bin");
    let outside = dir.path().join("outside.bin");
    fs::write(&direct, b"direct import").expect("write direct import");
    fs::write(&inside, b"inside dependency").expect("write inside dependency");
    fs::write(&outside, b"outside dependency").expect("write outside dependency");
    let policy = ProposalPolicy {
        allow_imports: true,
        allowed_generator_ids: vec!["proposal-test".into()],
        allowed_import_roots: vec![root],
        ..ProposalPolicy::default()
    };
    let mut recipe = AssetRecipe::cube("proposal-inputs", [1.0; 3]);
    recipe.generator = "proposal-test".into();
    recipe.objects[0].geometry = GeometrySource::Import { path: direct };
    let json = serde_json::to_vec(&Proposal::new(recipe)).expect("encode proposal");
    let proposal = Proposal::parse_json(&json, &policy).expect("accept direct import");
    let calls = Arc::new(AtomicUsize::new(0));

    for (input, accepted) in [(outside, false), (inside, true)] {
        let mut engine = Engine::new();
        engine
            .register(Box::new(DeclaredInputGenerator {
                transitive_input: input.clone(),
                calls: calls.clone(),
            }))
            .expect("register test generator");
        engine
            .restrict_inputs_to_roots(&policy.allowed_import_roots)
            .expect("apply proposal roots to engine");
        let options = GenerateOptions {
            output_dir: dir
                .path()
                .join(if accepted { "accepted" } else { "denied" }),
            formats: vec![OutputFormat::Obj],
            ..GenerateOptions::default()
        };
        let result = engine.generate(&proposal.recipe, &options);
        if accepted {
            let records = result.expect("generate inside declared closure");
            assert_eq!(records.len(), 1);
            assert_eq!(
                fs::read(records[0].directory.join("asset.obj")).expect("read artifact"),
                b"inside dependency"
            );
            assert_eq!(calls.load(Ordering::SeqCst), 1);
        } else {
            assert!(matches!(result, Err(Error::InvalidRecipe(ref message))
                if message.contains(&input.display().to_string())));
            assert_eq!(calls.load(Ordering::SeqCst), 0);
        }
    }
}
