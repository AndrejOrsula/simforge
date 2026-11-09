//! The `simforge` command line with the Blender backend: every portable command plus the
//! `blender` generator, served by an isolated worker process (the hidden `__worker` command).

use std::error::Error;
use std::path::Path;
use std::time::Duration;

use simforge::cli::{self, Backends, DEFAULT_WORKER_TIMEOUT};
use simforge::{Engine, Generator, GeneratorDescriptor};
use simforge_blender::worker::{self, DEFAULT_REQUEST_TIMEOUT, IsolatedBlenderGenerator};

const _: () = assert!(
    DEFAULT_REQUEST_TIMEOUT.as_secs() == DEFAULT_WORKER_TIMEOUT.as_secs(),
    "the CLI's default --worker-timeout equals the worker's default request deadline"
);

#[derive(Debug)]
struct WithBlender;

impl Backends for WithBlender {
    fn register(
        &self,
        engine: &mut Engine,
        id: &str,
        worker_timeout: Duration,
    ) -> Result<bool, Box<dyn Error>> {
        if id != "blender" {
            return Ok(false);
        }
        engine.register(Box::new(
            IsolatedBlenderGenerator::try_with_request_timeout(worker_timeout)?,
        ))?;
        Ok(true)
    }

    fn descriptors(&self) -> Result<Vec<GeneratorDescriptor>, Box<dyn Error>> {
        Ok(vec![IsolatedBlenderGenerator::try_new()?.descriptor()])
    }

    fn run_worker(&self, session: &Path) -> Result<(), Box<dyn Error>> {
        Ok(worker::run_worker_session(session)?)
    }
}

fn main() {
    cli::main(&WithBlender);
}
