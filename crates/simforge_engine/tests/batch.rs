//! Batch generation: preflight before output or backend work, caller-thread order and seeds,
//! cache reuse for duplicate jobs, and earlier publications kept after a later failure.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, ThreadId};

use simforge_core::{
    AssetRecipe, CancellationToken, Error, ExecutionModel, GenerationLimits, GenerationOutput,
    GenerationRequest, Generator, GeneratorDescriptor, GeometryStats, OutputFormat,
    ProducedArtifact, Result, Seed,
};
use simforge_engine::{BatchOptions, Engine, GenerationBatch, GenerationJob};

struct MockGenerator {
    calls: Arc<AtomicUsize>,
    seeds: Arc<Mutex<Vec<u64>>>,
    caller: Arc<Mutex<Option<ThreadId>>>,
    fail_seed: Option<u64>,
    cancel_on_recipe: Option<String>,
}

impl Generator for MockGenerator {
    fn descriptor(&self) -> GeneratorDescriptor {
        GeneratorDescriptor::new(
            "mock",
            "1",
            vec![OutputFormat::Obj],
            ExecutionModel::InProcess,
        )
    }

    fn generate(&self, request: &GenerationRequest<'_>) -> Result<GenerationOutput> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        *self.caller.lock().expect("test mutex") = Some(thread::current().id());
        self.seeds.lock().expect("test mutex").push(request.seed.0);
        fs::write(request.output_dir.join("asset.obj"), b"mesh")?;
        if self.fail_seed == Some(request.seed.0) {
            return Err(Error::Backend("injected batch failure".into()));
        }
        Ok(GenerationOutput::new(
            vec![ProducedArtifact::new("asset.obj", OutputFormat::Obj)],
            GeometryStats::default(),
        ))
    }

    fn input_files_cancellable(
        &self,
        recipe: &AssetRecipe,
        cancellation: &CancellationToken,
    ) -> Result<Vec<PathBuf>> {
        if self.cancel_on_recipe.as_deref() == Some(recipe.name.as_str()) {
            cancellation.cancel();
        }
        cancellation.check()?;
        Ok(Vec::new())
    }
}

struct Fixture {
    engine: Engine,
    calls: Arc<AtomicUsize>,
    seeds: Arc<Mutex<Vec<u64>>>,
    caller: Arc<Mutex<Option<ThreadId>>>,
}

fn fixture(fail_seed: Option<u64>, cancel_on_recipe: Option<String>) -> Fixture {
    let calls = Arc::new(AtomicUsize::new(0));
    let seeds = Arc::new(Mutex::new(Vec::new()));
    let caller = Arc::new(Mutex::new(None));
    let mut engine = Engine::new();
    engine
        .register(Box::new(MockGenerator {
            calls: calls.clone(),
            seeds: seeds.clone(),
            caller: caller.clone(),
            fail_seed,
            cancel_on_recipe,
        }))
        .expect("register mock generator");
    Fixture {
        engine,
        calls,
        seeds,
        caller,
    }
}

fn recipe() -> AssetRecipe {
    let mut recipe = AssetRecipe::cube("batch", [1.0; 3]);
    recipe.generator = "mock".into();
    recipe
}

fn job(seed: u64) -> GenerationJob {
    GenerationJob::new(recipe(), Seed(seed))
}

fn batch(jobs: Vec<GenerationJob>) -> GenerationBatch {
    GenerationBatch::new(jobs)
}

fn options(output_dir: PathBuf) -> BatchOptions {
    BatchOptions {
        output_dir,
        formats: vec![OutputFormat::Obj],
        use_cache: true,
        limits: GenerationLimits::default(),
    }
}

#[test]
fn all_jobs_preflight_before_output_or_backend_work() {
    let temp = tempfile::tempdir().expect("temporary directory");
    let output = temp.path().join("not-created");
    let Fixture { engine, calls, .. } = fixture(None, None);
    let mut invalid = recipe();
    invalid.name.clear();
    let result = engine.generate_batch(
        &batch(vec![job(1), GenerationJob::new(invalid, Seed(2))]),
        &options(output.clone()),
    );
    assert!(matches!(result, Err(Error::InvalidRecipe(_))));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(!output.exists());
}

#[test]
fn batch_validate_checks_later_recipes_before_backend_construction() {
    let mut invalid = recipe();
    invalid.name.clear();
    let batch = batch(vec![job(1), GenerationJob::new(invalid, Seed(2))]);
    assert!(matches!(
        batch.validate(&GenerationLimits::default()),
        Err(Error::InvalidRecipe(_))
    ));
}

#[test]
fn explicit_seeds_and_input_order_are_preserved_on_caller_thread() {
    let temp = tempfile::tempdir().expect("temporary directory");
    let Fixture {
        engine,
        calls,
        seeds,
        caller,
    } = fixture(None, None);
    let caller_thread = thread::current().id();
    let results = engine
        .generate_batch(&batch(vec![job(41), job(7)]), &options(temp.path().into()))
        .expect("generate batch");
    assert_eq!(
        results
            .iter()
            .map(|result| result.job_index)
            .collect::<Vec<_>>(),
        [0, 1]
    );
    assert_eq!(
        results
            .iter()
            .map(|result| result.record.manifest.seed.0)
            .collect::<Vec<_>>(),
        [41, 7]
    );
    assert_eq!(*seeds.lock().expect("test mutex"), [41, 7]);
    assert_eq!(*caller.lock().expect("test mutex"), Some(caller_thread));
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[test]
fn duplicate_jobs_reuse_cache_and_no_cache_publishes_distinct_directories() {
    let temp = tempfile::tempdir().expect("temporary directory");
    let Fixture { engine, calls, .. } = fixture(None, None);
    let repeated = batch(vec![job(9), job(9)]);
    let cached = engine
        .generate_batch(&repeated, &options(temp.path().join("cached")))
        .expect("cached batch");
    assert!(!cached[0].record.cache_hit);
    assert!(cached[1].record.cache_hit);
    assert_eq!(cached[0].record.directory, cached[1].record.directory);

    let mut uncached_options = options(temp.path().join("uncached"));
    uncached_options.use_cache = false;
    let uncached = engine
        .generate_batch(&repeated, &uncached_options)
        .expect("uncached batch");
    assert!(
        uncached.iter().all(|result| !result.record.cache_hit),
        "no-cache batch must publish every job without a cache hit"
    );
    assert_ne!(uncached[0].record.directory, uncached[1].record.directory);
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}

#[test]
fn later_backend_failure_keeps_earlier_publication() {
    let temp = tempfile::tempdir().expect("temporary directory");
    let Fixture { engine, .. } = fixture(Some(2), None);
    let output = temp.path().join("out");
    assert!(matches!(
        engine.generate_batch(&batch(vec![job(1), job(2)]), &options(output.clone())),
        Err(Error::Backend(_))
    ));
    let entries: Vec<_> = fs::read_dir(output)
        .expect("first job output root exists")
        .map(|entry| entry.expect("directory entry").path())
        .collect();
    assert_eq!(entries.len(), 1);
    assert!(entries[0].join("manifest.json").is_file());
}

#[test]
fn cancellation_after_a_job_preserves_that_publication() {
    let temp = tempfile::tempdir().expect("temporary directory");
    // Target job two by recipe identity so cancellation stays at its first
    // discovery even if the engine adds or removes other discovery checks.
    let Fixture { engine, calls, .. } = fixture(None, Some("second-job".into()));
    let output = temp.path().join("out");
    let cancellation = CancellationToken::new();
    let mut second_job = job(2);
    second_job.recipe.name = "second-job".into();
    assert!(matches!(
        engine.generate_batch_cancellable(
            &batch(vec![job(1), second_job]),
            &options(output.clone()),
            &cancellation
        ),
        Err(Error::Cancelled)
    ));
    assert!(cancellation.is_cancelled());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let entries: Vec<_> = fs::read_dir(output)
        .expect("first job output root exists")
        .map(|entry| entry.expect("directory entry").path())
        .collect();
    assert_eq!(entries.len(), 1);
    assert!(entries[0].join("manifest.json").is_file());
}

#[test]
fn schema_empty_count_and_format_capability_are_rejected() {
    let temp = tempfile::tempdir().expect("temporary directory");
    let Fixture { engine, calls, .. } = fixture(None, None);
    let output = temp.path().join("out");
    let mut invalid_schema = batch(vec![job(1)]);
    invalid_schema.schema_version = 2;
    assert!(matches!(
        engine.generate_batch(&invalid_schema, &options(output.clone())),
        Err(Error::InvalidRecipe(_))
    ));
    assert!(matches!(
        engine.generate_batch(&batch(vec![]), &options(output.clone())),
        Err(Error::InvalidRecipe(_))
    ));
    let mut over_limit = options(output.clone());
    over_limit.limits.max_variants = 1;
    assert!(matches!(
        engine.generate_batch(&batch(vec![job(1), job(2)]), &over_limit),
        Err(Error::InvalidRecipe(_))
    ));
    let mut unsupported = options(output.clone());
    unsupported.formats = vec![OutputFormat::Stl];
    assert!(matches!(
        engine.generate_batch(&batch(vec![job(1)]), &unsupported),
        Err(Error::Unsupported(_))
    ));
    let mut wrong_backend = recipe();
    wrong_backend.generator = "missing".into();
    assert!(matches!(
        engine.generate_batch(
            &batch(vec![GenerationJob::new(wrong_backend, Seed(1))]),
            &options(output.clone())
        ),
        Err(Error::Unsupported(_))
    ));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(!output.exists());
}

#[test]
fn serialized_batch_contract_rejects_unknown_fields() {
    let encoded = serde_json::json!({
        "schema_version": 1,
        "jobs": [{ "recipe": recipe(), "seed": 3 }],
        "extra": true
    });
    let error = serde_json::from_value::<GenerationBatch>(encoded)
        .expect_err("unknown batch field is rejected");
    assert!(
        error.to_string().contains("unknown field `extra`"),
        "{error}"
    );
    let encoded = serde_json::json!({
        "schema_version": 1,
        "jobs": [{ "recipe": recipe(), "seed": 3, "extra": true }]
    });
    let error = serde_json::from_value::<GenerationBatch>(encoded)
        .expect_err("unknown job field is rejected");
    assert!(
        error.to_string().contains("unknown field `extra`"),
        "{error}"
    );
}
