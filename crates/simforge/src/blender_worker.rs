//! Process boundary for Blender's Python-owning generator.

use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use simforge_blender::BlenderGenerator;
use simforge_core::{
    AssetRecipe, CancellationToken, Error, ExecutionModel, GenerationLimits, GenerationOutput,
    GenerationRequest, Generator, GeneratorDescriptor, OutputFormat, Result, Seed,
};

const WORKER_PROTOCOL_VERSION: u32 = 1;
const MAX_REQUEST_BYTES: u64 = 2_097_152;
const MAX_RESPONSE_BYTES: u64 = 4_194_304;
const WORKER_TIMEOUT: Duration = Duration::from_mins(20);
static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkerRequest {
    protocol_version: u32,
    action: WorkerAction,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum WorkerAction {
    Describe,
    Dependencies {
        recipe: AssetRecipe,
    },
    Generate {
        recipe: AssetRecipe,
        output_dir: PathBuf,
        formats: Vec<OutputFormat>,
        seed: Seed,
        limits: GenerationLimits,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkerResponse {
    protocol_version: u32,
    result: std::result::Result<WorkerValue, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
enum WorkerValue {
    Descriptor(GeneratorDescriptor),
    Generated {
        descriptor: GeneratorDescriptor,
        output: GenerationOutput,
    },
    Dependencies(Vec<PathBuf>),
}

/// Blender generator proxy. Its descriptor is obtained from a live worker at construction.
#[derive(Debug)]
pub struct IsolatedBlenderGenerator {
    descriptor: GeneratorDescriptor,
}

impl IsolatedBlenderGenerator {
    /// Compatibility alias for [`Self::try_new`].
    ///
    /// Prefer [`Self::try_new`] to make the fallible construction explicit.
    pub fn new() -> Result<Self> {
        Self::try_new()
    }

    /// Probe Blender in the child process so cache identity includes live runtime identity.
    ///
    /// # Errors
    ///
    /// Returns an error if the worker cannot be started, queried, or reports an
    /// unexpected response or generator identity.
    pub fn try_new() -> Result<Self> {
        let WorkerValue::Descriptor(mut descriptor) = invoke_worker(WorkerAction::Describe, None)?
        else {
            return Err(Error::Backend(
                "Blender worker returned the wrong response for descriptor request".into(),
            ));
        };
        if descriptor.id != "blender" {
            return Err(Error::Backend(format!(
                "Blender worker reported unexpected generator ID {:?}",
                descriptor.id
            )));
        }
        descriptor.execution = ExecutionModel::IsolatedProcess;
        Ok(Self { descriptor })
    }

    fn discover_inputs(
        recipe: &AssetRecipe,
        cancellation: Option<&CancellationToken>,
    ) -> Result<Vec<PathBuf>> {
        match invoke_worker(
            WorkerAction::Dependencies {
                recipe: recipe.clone(),
            },
            cancellation,
        )? {
            WorkerValue::Dependencies(files) => Ok(files),
            _ => Err(Error::Backend(
                "Blender worker returned the wrong response for dependency request".into(),
            )),
        }
    }
}

impl Generator for IsolatedBlenderGenerator {
    fn descriptor(&self) -> GeneratorDescriptor {
        self.descriptor.clone()
    }

    fn generate(&self, request: &GenerationRequest<'_>) -> Result<GenerationOutput> {
        request.cancellation.check()?;
        let result = invoke_worker(
            WorkerAction::Generate {
                recipe: request.recipe.clone(),
                output_dir: request.output_dir.to_path_buf(),
                formats: request.formats.to_vec(),
                seed: request.seed,
                limits: request.limits.clone(),
            },
            Some(request.cancellation),
        )?;
        let WorkerValue::Generated {
            mut descriptor,
            output,
        } = result
        else {
            return Err(Error::Backend(
                "Blender worker returned the wrong response for generation request".into(),
            ));
        };
        descriptor.execution = ExecutionModel::IsolatedProcess;
        if descriptor != self.descriptor {
            return Err(Error::Backend(format!(
                "Blender worker identity changed during generation: expected {:?}, found {:?}",
                self.descriptor, descriptor
            )));
        }
        request.cancellation.check()?;
        Ok(output)
    }

    fn input_files(&self, recipe: &AssetRecipe) -> Result<Vec<PathBuf>> {
        Self::discover_inputs(recipe, None)
    }

    fn input_files_cancellable(
        &self,
        recipe: &AssetRecipe,
        cancellation: &CancellationToken,
    ) -> Result<Vec<PathBuf>> {
        cancellation.check()?;
        let files = Self::discover_inputs(recipe, Some(cancellation))?;
        cancellation.check()?;
        Ok(files)
    }
}

/// Handles one bounded JSON request for the hidden CLI worker command.
///
/// The function validates and executes the request in this process, then writes a
/// response to `response_path`. Request, protocol, and generator failures are
/// encoded in that response; response encoding and writing failures are returned
/// directly.
pub fn run_worker(request_path: &Path, response_path: &Path) -> std::io::Result<()> {
    use std::io::Write;

    let result = (|| -> Result<WorkerValue> {
        let request_bytes = read_limited(request_path, MAX_REQUEST_BYTES)?;
        let request: WorkerRequest = serde_json::from_slice(&request_bytes)?;
        if request.protocol_version != WORKER_PROTOCOL_VERSION {
            return Err(Error::Backend(format!(
                "unsupported Blender worker protocol version {}",
                request.protocol_version
            )));
        }
        let generator = BlenderGenerator::try_new()?;
        match request.action {
            WorkerAction::Describe => Ok(WorkerValue::Descriptor(generator.descriptor())),
            WorkerAction::Dependencies { recipe } => {
                Ok(WorkerValue::Dependencies(generator.input_files(&recipe)?))
            }
            WorkerAction::Generate {
                recipe,
                output_dir,
                formats,
                seed,
                limits,
            } => {
                let descriptor = generator.descriptor();
                let cancellation = CancellationToken::new();
                let request = GenerationRequest::new(
                    &recipe,
                    &output_dir,
                    &formats,
                    seed,
                    &limits,
                    &cancellation,
                );
                let output = generator.generate(&request)?;
                Ok(WorkerValue::Generated { descriptor, output })
            }
        }
    })();
    let response = WorkerResponse {
        protocol_version: WORKER_PROTOCOL_VERSION,
        result: result.map_err(|error| error.to_string()),
    };
    let mut writer = CappedWriter::new(MAX_RESPONSE_BYTES);
    serde_json::to_writer(&mut writer, &response).map_err(io_error)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(response_path)?;
    file.write_all(&writer.into_inner())?;
    file.sync_all()
}

fn invoke_worker(
    action: WorkerAction,
    cancellation: Option<&CancellationToken>,
) -> Result<WorkerValue> {
    use std::io::Write;

    if let Some(cancellation) = cancellation {
        cancellation.check()?;
    }
    let temp = WorkerTempDir::create()?;
    let request_path = temp.path.join("request.json");
    let response_path = temp.path.join("response.json");
    let request = WorkerRequest {
        protocol_version: WORKER_PROTOCOL_VERSION,
        action,
    };
    let bytes = serde_json::to_vec(&request)?;
    if bytes.len() as u64 > MAX_REQUEST_BYTES {
        return Err(Error::Backend(
            "Blender worker request exceeds size limit".into(),
        ));
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&request_path)?;
    file.write_all(&bytes)?;
    file.sync_all()?;

    if let Some(cancellation) = cancellation {
        cancellation.check()?;
    }
    let executable = worker_executable()?;
    let child = Command::new(executable)
        .arg("__worker")
        .arg("--request")
        .arg(&request_path)
        .arg("--response")
        .arg(&response_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let mut child = WorkerChild::new(child);
    let status = wait_bounded(&mut child, WORKER_TIMEOUT, cancellation)?;
    if !status.success() {
        return Err(Error::Backend(format!(
            "Blender worker exited with status {status}"
        )));
    }
    let response_bytes = read_limited(&response_path, MAX_RESPONSE_BYTES)?;
    let response: WorkerResponse = serde_json::from_slice(&response_bytes)?;
    if response.protocol_version != WORKER_PROTOCOL_VERSION {
        return Err(Error::Backend(format!(
            "Blender worker returned unsupported protocol version {}",
            response.protocol_version
        )));
    }
    response
        .result
        .map_err(|message| Error::Backend(format!("Blender worker failed: {message}")))
}

fn worker_executable() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("SIMFORGE_WORKER_EXECUTABLE") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Ok(path);
        }
        return Err(Error::Backend(format!(
            "SIMFORGE_WORKER_EXECUTABLE is not a file: {}",
            path.display()
        )));
    }
    let current = std::env::current_exe()?;
    if current.file_stem().is_some_and(|name| name == "simforge") {
        return Ok(current);
    }
    if let Some(parent) = current.parent() {
        let sibling = parent.join(if cfg!(windows) {
            "simforge.exe"
        } else {
            "simforge"
        });
        if sibling.is_file() {
            return Ok(sibling);
        }
    }
    if let Some(path) = std::env::var_os("PATH")
        && let Some(candidate) = path_worker_executable(&path)
    {
        return Ok(candidate);
    }
    Err(Error::Backend(
        "could not locate the simforge worker executable; set SIMFORGE_WORKER_EXECUTABLE".into(),
    ))
}

fn path_worker_executable(path: &OsStr) -> Option<PathBuf> {
    for directory in std::env::split_paths(path) {
        if directory.as_os_str().is_empty() || !directory.is_absolute() {
            continue;
        }
        let candidate = directory.join(if cfg!(windows) {
            "simforge.exe"
        } else {
            "simforge"
        });
        if worker_candidate_is_usable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn worker_candidate_is_usable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Follow symlinks so packaged installs that link the executable stay usable.
        fs::metadata(path)
            .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}

fn wait_bounded(
    child: &mut WorkerChild,
    timeout: Duration,
    cancellation: Option<&CancellationToken>,
) -> Result<std::process::ExitStatus> {
    let started = std::time::Instant::now();
    loop {
        if let Some(status) = child
            .child_mut()
            .expect("worker child remains owned until its exit status is collected")
            .try_wait()?
        {
            child.disarm();
            return Ok(status);
        }
        if cancellation.is_some_and(CancellationToken::is_cancelled) {
            terminate_and_reap(
                child
                    .child_mut()
                    .expect("worker child remains owned until cancellation cleanup completes"),
            )
            .map_err(|error| {
                Error::Backend(format!(
                    "generation cancelled but Blender worker cleanup failed: {error}"
                ))
            })?;
            child.disarm();
            return Err(Error::Cancelled);
        }
        if started.elapsed() >= timeout {
            terminate_and_reap(
                child
                    .child_mut()
                    .expect("worker child remains owned until timeout cleanup completes"),
            )
            .map_err(|error| {
                Error::Backend(format!(
                    "Blender worker timed out and cleanup failed: {error}"
                ))
            })?;
            child.disarm();
            return Err(Error::Backend(format!(
                "Blender worker exceeded {} second timeout and was terminated",
                timeout.as_secs()
            )));
        }
        thread::sleep(Duration::from_millis(25));
    }
}

/// Owns a spawned worker until its exit has been collected.
struct WorkerChild(Option<Child>);

impl WorkerChild {
    fn new(child: Child) -> Self {
        Self(Some(child))
    }

    fn child_mut(&mut self) -> Option<&mut Child> {
        self.0.as_mut()
    }

    fn disarm(&mut self) {
        self.0 = None;
    }
}

impl Drop for WorkerChild {
    fn drop(&mut self) {
        if let Some(child) = &mut self.0 {
            let _ = terminate_and_reap(child);
        }
    }
}

fn terminate_and_reap(child: &mut Child) -> std::io::Result<()> {
    match child.kill() {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::InvalidInput => {}
        Err(error) => return Err(error),
    }
    child.wait().map(|_| ())
}

fn read_limited(path: &Path, limit: u64) -> Result<Vec<u8>> {
    use std::io::Read;

    let file = File::open(path)?;
    if file.metadata()?.len() > limit {
        return Err(Error::Backend(format!(
            "worker file exceeds {limit} byte limit"
        )));
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(Error::Backend(format!(
            "worker file exceeds {limit} byte limit"
        )));
    }
    Ok(bytes)
}

fn io_error(error: serde_json::Error) -> std::io::Error {
    std::io::Error::other(error)
}

struct WorkerTempDir {
    path: PathBuf,
}

impl WorkerTempDir {
    fn create() -> std::io::Result<Self> {
        let root = std::env::temp_dir();
        for _ in 0..32 {
            let counter = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let path = root.join(format!(
                ".simforge-worker-{}-{nanos:x}-{counter:x}",
                std::process::id()
            ));
            #[cfg(unix)]
            let create_result = {
                use std::os::unix::fs::DirBuilderExt;
                let mut builder = fs::DirBuilder::new();
                builder.mode(0o700);
                builder.create(&path)
            };
            #[cfg(not(unix))]
            let create_result = fs::create_dir(&path);
            match create_result {
                Ok(()) => {
                    return Ok(Self { path });
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "could not allocate Blender worker protocol directory",
        ))
    }
}

struct CappedWriter {
    bytes: Vec<u8>,
    limit: u64,
}

impl CappedWriter {
    fn new(limit: u64) -> Self {
        Self {
            bytes: Vec::new(),
            limit,
        }
    }

    fn into_inner(self) -> Vec<u8> {
        self.bytes
    }
}

impl std::io::Write for CappedWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let next_len =
            self.bytes.len().checked_add(bytes.len()).ok_or_else(|| {
                std::io::Error::other("Blender worker response exceeds size limit")
            })?;
        if next_len as u64 > self.limit {
            return Err(std::io::Error::other(
                "Blender worker response exceeds size limit",
            ));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Drop for WorkerTempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn cancellation_kills_and_reaps_worker_child() -> std::io::Result<()> {
        let child = Command::new("sh")
            .args(["-c", "exec sleep 30"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let mut child = WorkerChild::new(child);
        let cancellation = CancellationToken::new();
        let signal = cancellation.clone();
        let canceller = thread::spawn(move || {
            thread::sleep(Duration::from_millis(50));
            signal.cancel();
        });
        let started = std::time::Instant::now();

        assert!(matches!(
            wait_bounded(&mut child, Duration::from_secs(5), Some(&cancellation)),
            Err(Error::Cancelled)
        ));
        assert!(canceller.join().is_ok());
        assert!(started.elapsed() < Duration::from_secs(2));
        assert!(child.0.is_none());
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn dropping_owned_worker_kills_and_reaps_child() -> std::io::Result<()> {
        let child = Command::new("sh")
            .args(["-c", "exec sleep 30"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let pid = child.id();
        let owner = WorkerChild::new(child);

        drop(owner);

        assert!(!Path::new(&format!("/proc/{pid}")).exists());
        Ok(())
    }

    #[test]
    fn normal_exit_disarms_worker_owner() -> std::io::Result<()> {
        let child = Command::new("sh")
            .args(["-c", "exit 0"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let mut owner = WorkerChild::new(child);

        let status = wait_bounded(&mut owner, Duration::from_secs(2), None)
            .expect("worker exits within its deadline");

        assert!(status.success());
        assert!(owner.0.is_none());
        Ok(())
    }

    #[test]
    fn timeout_kills_and_reaps_worker_child() -> std::io::Result<()> {
        let child = Command::new("sh")
            .args(["-c", "exec sleep 30"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let mut owner = WorkerChild::new(child);
        let started = std::time::Instant::now();

        let error = wait_bounded(&mut owner, Duration::from_millis(75), None)
            .expect_err("worker must exceed its short timeout");

        assert!(matches!(error, Error::Backend(message) if message.contains("was terminated")));
        assert!(started.elapsed() < Duration::from_secs(2));
        assert!(owner.0.is_none());
        Ok(())
    }

    #[test]
    fn path_worker_skips_empty_relative_dot_and_non_executable_entries() -> std::io::Result<()> {
        let root = tempfile::tempdir()?;
        let non_executable_dir = root.path().join("non-executable");
        let executable_dir = root.path().join("executable");
        fs::create_dir(&non_executable_dir)?;
        fs::create_dir(&executable_dir)?;

        let non_executable = non_executable_dir.join("simforge");
        File::create(&non_executable)?;
        let executable = executable_dir.join("simforge");
        File::create(&executable)?;
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o700))?;

        let relative = OsStr::new("relative-worker-dir");
        let path = std::env::join_paths([
            OsStr::new(""),
            OsStr::new("."),
            relative,
            non_executable_dir.as_os_str(),
            executable_dir.as_os_str(),
        ])
        .map_err(std::io::Error::other)?;
        assert_eq!(path_worker_executable(&path), Some(executable));

        let rejected = std::env::join_paths([
            OsStr::new(""),
            OsStr::new("."),
            relative,
            non_executable_dir.as_os_str(),
        ])
        .map_err(std::io::Error::other)?;
        assert_eq!(path_worker_executable(&rejected), None);

        let dangling_dir = root.path().join("dangling");
        let linked_dir = root.path().join("linked");
        fs::create_dir(&dangling_dir)?;
        fs::create_dir(&linked_dir)?;
        std::os::unix::fs::symlink(root.path().join("missing"), dangling_dir.join("simforge"))?;
        let linked = linked_dir.join("simforge");
        std::os::unix::fs::symlink(executable_dir.join("simforge"), &linked)?;
        let symlinked = std::env::join_paths([dangling_dir.as_os_str(), linked_dir.as_os_str()])
            .map_err(std::io::Error::other)?;
        assert_eq!(path_worker_executable(&symlinked), Some(linked));
        Ok(())
    }

    #[test]
    fn worker_response_rejects_unknown_fields_at_every_level() {
        let valid =
            r#"{"protocol_version":1,"result":{"Ok":{"kind":"dependencies","value":["/a"]}}}"#;
        let response: WorkerResponse = serde_json::from_str(valid).expect("valid response parses");
        assert!(matches!(
            response.result,
            Ok(WorkerValue::Dependencies(ref paths)) if paths == &[PathBuf::from("/a")]
        ));
        for invalid in [
            r#"{"protocol_version":1,"result":{"Ok":{"kind":"dependencies","value":[],"extra":1}}}"#,
            r#"{"protocol_version":1,"result":{"Ok":{"kind":"dependencies","value":[]}},"extra":1}"#,
        ] {
            assert!(
                serde_json::from_str::<WorkerResponse>(invalid).is_err(),
                "accepted {invalid}"
            );
        }

        let generated = WorkerResponse {
            protocol_version: WORKER_PROTOCOL_VERSION,
            result: Ok(WorkerValue::Generated {
                descriptor: GeneratorDescriptor::new(
                    "blender",
                    "test",
                    vec![OutputFormat::Glb],
                    ExecutionModel::InProcess,
                ),
                output: GenerationOutput::new(Vec::new(), simforge_core::GeometryStats::default()),
            }),
        };
        let mut value = serde_json::to_value(&generated).expect("response serializes");
        serde_json::from_value::<WorkerResponse>(value.clone()).expect("generated response parses");
        value["result"]["Ok"]["value"]
            .as_object_mut()
            .expect("generated value is an object")
            .insert("extra".into(), serde_json::Value::from(1));
        assert!(serde_json::from_value::<WorkerResponse>(value).is_err());
    }

    #[test]
    fn response_writer_preserves_valid_json_and_rejects_oversize() {
        let response = WorkerResponse {
            protocol_version: WORKER_PROTOCOL_VERSION,
            result: Ok(WorkerValue::Dependencies(Vec::new())),
        };
        let expected = serde_json::to_vec(&response).expect("response serializes");
        let mut writer = CappedWriter::new(MAX_RESPONSE_BYTES);
        serde_json::to_writer(&mut writer, &response).expect("response fits limit");
        assert_eq!(writer.into_inner(), expected);

        let oversized = WorkerResponse {
            protocol_version: WORKER_PROTOCOL_VERSION,
            result: Err(
                "x".repeat(usize::try_from(MAX_RESPONSE_BYTES).expect("response cap fits usize"))
            ),
        };
        let mut writer = CappedWriter::new(MAX_RESPONSE_BYTES);
        let error = serde_json::to_writer(&mut writer, &oversized)
            .expect_err("response exceeding limit is rejected during serialization");
        assert!(error.to_string().contains("response exceeds size limit"));
        assert!(writer.bytes.len() as u64 <= MAX_RESPONSE_BYTES);
    }

    #[test]
    fn worker_protocol_directory_has_private_mode_at_creation() -> std::io::Result<()> {
        let temp = WorkerTempDir::create()?;
        let mode = fs::metadata(&temp.path)?.permissions().mode() & 0o777;
        assert_eq!(mode, 0o700);
        Ok(())
    }
}
