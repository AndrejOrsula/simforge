//! Process boundary for Blender's Python-owning generator.
//!
//! One worker process serves a session of requests, so Blender and Python start once per
//! [`IsolatedBlenderGenerator`] rather than once per request. The parent writes
//! `request-<n>.json` into a private session directory and sends `<n>` on the worker's stdin;
//! the worker answers with `response-<n>.json`, written under a temporary name and renamed.
//! Closing stdin ends the session; on Unix the worker also ends itself when its parent exits.

use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, ErrorKind, Write};
use std::os::unix::process as unix_process;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{env, io, process, result, thread};

use crate::BlenderGenerator;
use serde::{Deserialize, Serialize};
use simforge_core::{
    AssetRecipe, CancellationToken, Error, ExecutionModel, GenerationLimits, GenerationOutput,
    GenerationRequest, Generator, GeneratorDescriptor, OutputFormat, Result, Seed,
};

const WORKER_PROTOCOL_VERSION: u32 = 2;
const MAX_REQUEST_BYTES: u64 = 2_097_152;
const MAX_RESPONSE_BYTES: u64 = 4_194_304;
/// Default deadline for one worker request; see [`IsolatedBlenderGenerator::try_with_request_timeout`].
pub const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_mins(20);
const WORKER_POLL: Duration = Duration::from_millis(5);
const WORKER_EXIT_GRACE: Duration = Duration::from_secs(5);
const PARENT_POLL: Duration = Duration::from_secs(1);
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
    result: result::Result<WorkerValue, String>,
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
///
/// The worker that answered the descriptor request serves later requests too. Any failed
/// request, including a generator error, cancellation or timeout, ends that worker; the next
/// request starts a fresh one from the executable resolved at construction. Each request,
/// including the descriptor request during construction, is bounded by
/// [`DEFAULT_REQUEST_TIMEOUT`] unless [`Self::try_with_request_timeout`] replaces it.
#[derive(Debug)]
pub struct IsolatedBlenderGenerator {
    descriptor: GeneratorDescriptor,
    executable: PathBuf,
    request_timeout: Duration,
    session: Mutex<Option<WorkerSession>>,
}

impl IsolatedBlenderGenerator {
    /// Compatibility alias for [`Self::try_new`].
    ///
    /// Prefer [`Self::try_new`] to make the fallible construction explicit.
    ///
    /// # Errors
    ///
    /// Same as [`Self::try_new`].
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
        Self::try_with_request_timeout(DEFAULT_REQUEST_TIMEOUT)
    }

    /// Like [`Self::try_new`], but bounds every request, starting with the descriptor request
    /// made here, by `timeout`. The clock starts once the request file is written and synced and
    /// its sequence number is sent, and stops when the response file appears; serialization and
    /// reading the response are outside it. A freshly spawned worker starts Blender before it
    /// reads its first request, so that startup counts against the first request's deadline. A
    /// request that exceeds it fails and its worker is killed and reaped. A full-resolution
    /// texture bake can need more than [`DEFAULT_REQUEST_TIMEOUT`] on few CPUs.
    ///
    /// # Errors
    ///
    /// Returns an error if the worker cannot be started, queried, or reports an
    /// unexpected response or generator identity.
    pub fn try_with_request_timeout(timeout: Duration) -> Result<Self> {
        Self::start(worker_executable()?, timeout)
    }

    fn start(executable: PathBuf, request_timeout: Duration) -> Result<Self> {
        let mut session = WorkerSession::start(&executable)?;
        let WorkerValue::Descriptor(mut descriptor) =
            session.request(WorkerAction::Describe, request_timeout, None)?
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
        Ok(Self {
            descriptor,
            executable,
            request_timeout,
            session: Mutex::new(Some(session)),
        })
    }

    /// Sends one request to the session worker, starting a worker when none is running, and
    /// passes the response to `accept`. The worker is discarded when the request or `accept`
    /// fails, so the next request starts a fresh one.
    fn invoke<T>(
        &self,
        action: WorkerAction,
        cancellation: Option<&CancellationToken>,
        accept: impl FnOnce(WorkerValue) -> Result<T>,
    ) -> Result<T> {
        // A panic while the lock was held leaves the session in an unknown state, so the
        // generator fails closed; dropping it still ends the worker.
        let Ok(mut slot) = self.session.lock() else {
            return Err(Error::Backend(
                "Blender worker session lock is poisoned: an earlier request panicked; \
                 create a new generator"
                    .into(),
            ));
        };
        let session = match slot.as_mut() {
            Some(session) => session,
            None => slot.insert(WorkerSession::start(&self.executable)?),
        };
        let result = session
            .request(action, self.request_timeout, cancellation)
            .and_then(accept);
        if result.is_err() {
            *slot = None;
        }
        result
    }

    fn discover_inputs(
        &self,
        recipe: &AssetRecipe,
        cancellation: Option<&CancellationToken>,
    ) -> Result<Vec<PathBuf>> {
        self.invoke(
            WorkerAction::Dependencies {
                recipe: recipe.clone(),
            },
            cancellation,
            |value| match value {
                WorkerValue::Dependencies(files) => Ok(files),
                _ => Err(Error::Backend(
                    "Blender worker returned the wrong response for dependency request".into(),
                )),
            },
        )
    }
}

impl Generator for IsolatedBlenderGenerator {
    fn descriptor(&self) -> GeneratorDescriptor {
        self.descriptor.clone()
    }

    fn generate(&self, request: &GenerationRequest<'_>) -> Result<GenerationOutput> {
        request.cancellation.check()?;
        let output = self.invoke(
            WorkerAction::Generate {
                recipe: request.recipe.clone(),
                output_dir: request.output_dir.to_path_buf(),
                formats: request.formats.to_vec(),
                seed: request.seed,
                limits: request.limits.clone(),
            },
            Some(request.cancellation),
            |value| {
                let WorkerValue::Generated {
                    mut descriptor,
                    output,
                } = value
                else {
                    return Err(Error::Backend(
                        "Blender worker returned the wrong response for generation request"
                            .into(),
                    ));
                };
                descriptor.execution = ExecutionModel::IsolatedProcess;
                if descriptor != self.descriptor {
                    return Err(Error::Backend(format!(
                        "Blender worker identity changed during generation: expected {:?}, found {:?}",
                        self.descriptor, descriptor
                    )));
                }
                Ok(output)
            },
        )?;
        request.cancellation.check()?;
        Ok(output)
    }

    fn input_files(&self, recipe: &AssetRecipe) -> Result<Vec<PathBuf>> {
        self.discover_inputs(recipe, None)
    }

    fn input_files_cancellable(
        &self,
        recipe: &AssetRecipe,
        cancellation: &CancellationToken,
    ) -> Result<Vec<PathBuf>> {
        cancellation.check()?;
        let files = self.discover_inputs(recipe, Some(cancellation))?;
        cancellation.check()?;
        Ok(files)
    }
}

/// Serves the hidden CLI worker command until the parent closes stdin.
///
/// Each stdin line names the sequence number `n` of `request-<n>.json` in `directory`. The
/// worker executes the request in this process and writes `response-<n>.json` under a
/// temporary name before renaming it. Request, protocol, and generator failures are encoded
/// in the response; malformed control lines and response encoding or writing failures end
/// the session with an error.
///
/// On Unix the worker also kills itself within about a second of its parent process exiting,
/// even mid-request, because it reads stdin only between requests.
///
/// # Errors
///
/// Returns an I/O error for a malformed control line, a failed response write, or a failure
/// to start watching the parent process.
pub fn run_worker_session(directory: &Path) -> io::Result<()> {
    watch_parent()?;
    let generator = BlenderGenerator::try_new().map_err(|error| error.to_string());
    serve_requests(directory, io::stdin().lock(), generator.as_ref())
}

/// Answers each control line of `input` until it ends; see [`run_worker_session`].
fn serve_requests(
    directory: &Path,
    input: impl BufRead,
    generator: result::Result<&BlenderGenerator, &String>,
) -> io::Result<()> {
    for line in input.lines() {
        let line = line?;
        let sequence: u64 = line.trim().parse().map_err(|error| {
            io::Error::new(
                ErrorKind::InvalidData,
                format!("invalid Blender worker control line {line:?}: {error}"),
            )
        })?;
        let result = handle_request(&directory.join(request_name(sequence)), generator);
        let response = WorkerResponse {
            protocol_version: WORKER_PROTOCOL_VERSION,
            result: result.map_err(|error| error.to_string()),
        };
        write_response(directory, sequence, &response)?;
    }
    Ok(())
}

/// Writes `response-<sequence>.json` under a temporary name, syncs it, then renames it.
fn write_response(directory: &Path, sequence: u64, response: &WorkerResponse) -> io::Result<()> {
    let mut writer = CappedWriter::new(MAX_RESPONSE_BYTES);
    serde_json::to_writer(&mut writer, response).map_err(io_error)?;
    let partial = directory.join(format!("{}.partial", response_name(sequence)));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&partial)?;
    file.write_all(&writer.into_inner())?;
    file.sync_all()?;
    fs::rename(&partial, directory.join(response_name(sequence)))
}

/// Starts a thread that kills this process once its parent changes.
///
/// The parent is sampled before Blender starts. A parent that is already gone by then leaves
/// the worker to the stdin end-of-file it will read before its first request.
#[cfg(unix)]
fn watch_parent() -> io::Result<()> {
    let parent = unix_process::parent_id();
    thread::Builder::new()
        .name("simforge-parent-watch".to_owned())
        .spawn(move || {
            wait_for_parent_change(parent, PARENT_POLL, unix_process::parent_id);
            kill_process(process::id());
            process::abort();
        })?;
    Ok(())
}

#[cfg(not(unix))]
fn watch_parent() -> io::Result<()> {
    Ok(())
}

/// Returns once `current_parent` stops reporting `parent`, sampling every `interval`.
#[cfg(unix)]
fn wait_for_parent_change(parent: u32, interval: Duration, current_parent: impl Fn() -> u32) {
    while current_parent() == parent {
        thread::sleep(interval);
    }
}

/// Sends SIGKILL to `pid` through `/bin/sh`, as this crate forbids the unsafe `kill(2)` call.
///
/// SIGKILL skips Blender's exit handlers and crash reports, which could stall or write files.
#[cfg(unix)]
fn kill_process(pid: u32) {
    let _ = Command::new("/bin/sh")
        .args(["-c", "kill -KILL \"$1\"", "sh", &pid.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn handle_request(
    request_path: &Path,
    generator: result::Result<&BlenderGenerator, &String>,
) -> Result<WorkerValue> {
    let request_bytes = read_limited(request_path, MAX_REQUEST_BYTES)?;
    let request: WorkerRequest = serde_json::from_slice(&request_bytes)?;
    if request.protocol_version != WORKER_PROTOCOL_VERSION {
        return Err(Error::Backend(format!(
            "unsupported Blender worker protocol version {}",
            request.protocol_version
        )));
    }
    let generator = generator.map_err(|message| Error::Backend(message.clone()))?;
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
}

fn request_name(sequence: u64) -> String {
    format!("request-{sequence}.json")
}

fn response_name(sequence: u64) -> String {
    format!("response-{sequence}.json")
}

/// A running worker and its private protocol directory.
///
/// Dropping a session closes the worker's stdin and gives an idle worker a short grace
/// period to exit on its own; the child owner then kills and reaps a worker that is still
/// running, and only then is the protocol directory removed.
#[derive(Debug)]
struct WorkerSession {
    stdin: Option<ChildStdin>,
    child: WorkerChild,
    directory: WorkerTempDir,
    next: u64,
}

impl WorkerSession {
    fn start(executable: &Path) -> Result<Self> {
        let directory = WorkerTempDir::create()?;
        let mut child = Command::new(executable)
            .arg("__worker")
            .arg("--session")
            .arg(&directory.path)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let Some(stdin) = child.stdin.take() else {
            let _ = terminate_and_reap(&mut child);
            return Err(Error::Backend(
                "Blender worker started without a control pipe".into(),
            ));
        };
        Ok(Self {
            stdin: Some(stdin),
            child: WorkerChild::new(child),
            directory,
            next: 0,
        })
    }

    /// Sends one request and waits for its response file to appear, bounded by `timeout`.
    ///
    /// Callers discard the session after any error.
    fn request(
        &mut self,
        action: WorkerAction,
        timeout: Duration,
        cancellation: Option<&CancellationToken>,
    ) -> Result<WorkerValue> {
        check_cancellation(cancellation)?;
        let sequence = self.next;
        self.next += 1;
        let request_path = self.directory.path.join(request_name(sequence));
        let response_path = self.directory.path.join(response_name(sequence));
        write_request(&request_path, action)?;

        check_cancellation(cancellation)?;
        self.await_response(sequence, &response_path, timeout, cancellation)?;
        read_response(&request_path, &response_path)
    }

    /// Sends `sequence` on the worker stdin and waits until `response_path` appears or fails.
    fn await_response(
        &mut self,
        sequence: u64,
        response_path: &Path,
        timeout: Duration,
        cancellation: Option<&CancellationToken>,
    ) -> Result<()> {
        let stdin = self
            .stdin
            .as_mut()
            .expect("worker stdin remains open until the session drops");
        writeln!(stdin, "{sequence}")
            .and_then(|()| stdin.flush())
            .map_err(|error| {
                Error::Backend(format!(
                    "Blender worker stopped accepting requests: {error}"
                ))
            })?;
        match wait_bounded(&mut self.child, timeout, cancellation, || {
            response_path.exists()
        })? {
            Wait::Ready => Ok(()),
            Wait::Exited(status) => Err(Error::Backend(format!(
                "Blender worker exited with status {status}"
            ))),
        }
    }
}

/// Checks `cancellation` when a token is provided.
fn check_cancellation(cancellation: Option<&CancellationToken>) -> Result<()> {
    cancellation.map_or(Ok(()), CancellationToken::check)
}

/// Serializes `action` and writes it to `request_path` within [`MAX_REQUEST_BYTES`].
fn write_request(request_path: &Path, action: WorkerAction) -> Result<()> {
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
        .open(request_path)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    Ok(())
}

/// Reads and validates a worker response after removing the request and response files.
fn read_response(request_path: &Path, response_path: &Path) -> Result<WorkerValue> {
    let response_bytes = read_limited(response_path, MAX_RESPONSE_BYTES)?;
    let _ = fs::remove_file(request_path);
    let _ = fs::remove_file(response_path);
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

impl Drop for WorkerSession {
    fn drop(&mut self) {
        drop(self.stdin.take());
        let deadline = Instant::now() + WORKER_EXIT_GRACE;
        while let Some(child) = self.child.child_mut() {
            match child.try_wait() {
                Ok(Some(_)) => self.child.disarm(),
                Ok(None) if Instant::now() < deadline => thread::sleep(WORKER_POLL),
                Ok(None) | Err(_) => break,
            }
        }
    }
}

fn worker_executable() -> Result<PathBuf> {
    let configured = env::var_os("SIMFORGE_WORKER_EXECUTABLE");
    let path = env::var_os("PATH");
    locate_worker_executable(
        configured.as_deref(),
        &env::current_exe()?,
        path.as_deref(),
        env::current_dir,
    )
}

/// Picks the worker executable: the configured override, then the running executable when
/// it is `simforge`, then a `simforge` beside it, then the first usable one on `path`.
fn locate_worker_executable(
    configured: Option<&OsStr>,
    current: &Path,
    path: Option<&OsStr>,
    current_dir: impl FnOnce() -> io::Result<PathBuf>,
) -> Result<PathBuf> {
    if let Some(value) = configured {
        return configured_worker_executable(value, current_dir);
    }
    if current.file_stem().is_some_and(|name| name == "simforge") {
        return Ok(current.to_path_buf());
    }
    sibling_worker_executable(current)
        .or_else(|| path.and_then(path_worker_executable))
        .ok_or_else(|| {
            Error::Backend(
                "could not locate the simforge worker executable; set SIMFORGE_WORKER_EXECUTABLE"
                    .into(),
            )
        })
}

/// The `simforge` file beside `current`, if there is one.
fn sibling_worker_executable(current: &Path) -> Option<PathBuf> {
    let sibling = current.parent()?.join(WORKER_FILE_NAME);
    sibling.is_file().then_some(sibling)
}

/// File name of the worker executable on this platform.
const WORKER_FILE_NAME: &str = if cfg!(windows) {
    "simforge.exe"
} else {
    "simforge"
};

/// Resolves `SIMFORGE_WORKER_EXECUTABLE` once to a canonical absolute path. A relative value,
/// including a bare name, is a path from the construction-time working directory, never a
/// PATH search, so a replacement worker started later runs the same executable.
fn configured_worker_executable(
    value: &OsStr,
    current_dir: impl FnOnce() -> io::Result<PathBuf>,
) -> Result<PathBuf> {
    let path = Path::new(value);
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        current_dir()?.join(path)
    };
    match fs::canonicalize(&path) {
        Ok(resolved) if worker_candidate_is_usable(&resolved) => Ok(resolved),
        _ => Err(Error::Backend(format!(
            "SIMFORGE_WORKER_EXECUTABLE is not an executable file: {}",
            Path::new(value).display()
        ))),
    }
}

fn path_worker_executable(path: &OsStr) -> Option<PathBuf> {
    for directory in env::split_paths(path) {
        if directory.as_os_str().is_empty() || !directory.is_absolute() {
            continue;
        }
        let candidate = directory.join(WORKER_FILE_NAME);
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

/// How a bounded wait on a worker ended.
#[derive(Debug)]
enum Wait {
    /// The awaited response is available; the worker keeps running.
    Ready,
    /// The worker exited before the response appeared.
    Exited(ExitStatus),
}

fn wait_bounded(
    child: &mut WorkerChild,
    timeout: Duration,
    cancellation: Option<&CancellationToken>,
    mut ready: impl FnMut() -> bool,
) -> Result<Wait> {
    let started = Instant::now();
    loop {
        if ready() {
            return Ok(Wait::Ready);
        }
        if let Some(status) = child
            .child_mut()
            .expect("worker child remains owned until its exit status is collected")
            .try_wait()?
        {
            child.disarm();
            return Ok(Wait::Exited(status));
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
                "Blender worker exceeded its {timeout:?} request timeout and was terminated"
            )));
        }
        thread::sleep(WORKER_POLL);
    }
}

/// Owns a spawned worker until its exit has been collected.
#[derive(Debug)]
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

fn terminate_and_reap(child: &mut Child) -> io::Result<()> {
    match child.kill() {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::InvalidInput => {}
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

fn io_error(error: serde_json::Error) -> io::Error {
    io::Error::other(error)
}

#[derive(Debug)]
struct WorkerTempDir {
    path: PathBuf,
}

impl WorkerTempDir {
    fn create() -> io::Result<Self> {
        let root = env::temp_dir();
        for _ in 0..32 {
            let counter = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let path = root.join(format!(
                ".simforge-worker-{}-{nanos:x}-{counter:x}",
                process::id()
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
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            ErrorKind::AlreadyExists,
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

impl Write for CappedWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let next_len = self
            .bytes
            .len()
            .checked_add(bytes.len())
            .ok_or_else(|| io::Error::other("Blender worker response exceeds size limit"))?;
        if next_len as u64 > self.limit {
            return Err(io::Error::other(
                "Blender worker response exceeds size limit",
            ));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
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
    use std::os::unix::fs as unix_fs;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::AtomicU32;

    use super::*;
    use serde_json::Value;
    use simforge_core::{AssetKind, GeometrySource, GeometryStats, ObjectSpec};
    use simforge_graph::Graph;

    #[test]
    fn cancellation_kills_and_reaps_worker_child() -> io::Result<()> {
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
        let started = Instant::now();

        assert!(matches!(
            wait_bounded(
                &mut child,
                Duration::from_secs(5),
                Some(&cancellation),
                || false
            ),
            Err(Error::Cancelled)
        ));
        assert!(canceller.join().is_ok());
        assert!(started.elapsed() < Duration::from_secs(2));
        assert!(child.0.is_none());
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn dropping_owned_worker_kills_and_reaps_child() -> io::Result<()> {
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
    fn session_answers_each_control_line_and_rejects_malformed_ones() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let request = WorkerRequest {
            protocol_version: WORKER_PROTOCOL_VERSION,
            action: WorkerAction::Describe,
        };
        fs::write(
            directory.path().join(request_name(3)),
            serde_json::to_vec(&request)?,
        )?;
        let unavailable = "Blender is unavailable".to_owned();

        serve_requests(directory.path(), "3\n".as_bytes(), Err(&unavailable))?;

        let response: WorkerResponse =
            serde_json::from_slice(&fs::read(directory.path().join(response_name(3)))?)?;
        assert_eq!(response.protocol_version, WORKER_PROTOCOL_VERSION);
        assert!(
            matches!(response.result, Err(message) if message.contains("Blender is unavailable"))
        );
        assert!(
            !directory
                .path()
                .join(format!("{}.partial", response_name(3)))
                .exists()
        );
        let error = serve_requests(directory.path(), "x\n".as_bytes(), Err(&unavailable))
            .expect_err("a malformed control line ends the session");
        assert_eq!(error.kind(), ErrorKind::InvalidData);
        Ok(())
    }

    #[test]
    fn parent_watch_returns_only_after_the_parent_changes() {
        let samples = AtomicU32::new(0);

        wait_for_parent_change(7, Duration::from_millis(1), || {
            if samples.fetch_add(1, Ordering::SeqCst) < 3 {
                7
            } else {
                1
            }
        });

        assert_eq!(samples.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn kill_process_ends_the_target_with_sigkill() -> io::Result<()> {
        use std::os::unix::process::ExitStatusExt;

        let mut child = Command::new("sh")
            .args(["-c", "exec sleep 30"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;

        kill_process(child.id());

        assert_eq!(child.wait()?.signal(), Some(9));
        Ok(())
    }

    #[test]
    fn normal_exit_disarms_worker_owner() -> io::Result<()> {
        let child = Command::new("sh")
            .args(["-c", "exit 0"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let mut owner = WorkerChild::new(child);

        let wait = wait_bounded(&mut owner, Duration::from_secs(2), None, || false)
            .expect("worker exits within its deadline");

        assert!(matches!(wait, Wait::Exited(status) if status.success()));
        assert!(owner.0.is_none());
        Ok(())
    }

    #[test]
    fn timeout_kills_and_reaps_worker_child() -> io::Result<()> {
        let child = Command::new("sh")
            .args(["-c", "exec sleep 30"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let mut owner = WorkerChild::new(child);
        let started = Instant::now();

        let error = wait_bounded(&mut owner, Duration::from_millis(75), None, || false)
            .expect_err("worker must exceed its short timeout");

        assert!(matches!(error, Error::Backend(message) if message.contains("was terminated")));
        assert!(started.elapsed() < Duration::from_secs(2));
        assert!(owner.0.is_none());
        Ok(())
    }

    #[test]
    fn path_worker_skips_empty_relative_dot_and_non_executable_entries() -> io::Result<()> {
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
        let path = env::join_paths([
            OsStr::new(""),
            OsStr::new("."),
            relative,
            non_executable_dir.as_os_str(),
            executable_dir.as_os_str(),
        ])
        .map_err(io::Error::other)?;
        assert_eq!(path_worker_executable(&path), Some(executable));

        let rejected = env::join_paths([
            OsStr::new(""),
            OsStr::new("."),
            relative,
            non_executable_dir.as_os_str(),
        ])
        .map_err(io::Error::other)?;
        assert_eq!(path_worker_executable(&rejected), None);

        let dangling_dir = root.path().join("dangling");
        let linked_dir = root.path().join("linked");
        fs::create_dir(&dangling_dir)?;
        fs::create_dir(&linked_dir)?;
        unix_fs::symlink(root.path().join("missing"), dangling_dir.join("simforge"))?;
        let linked = linked_dir.join("simforge");
        unix_fs::symlink(executable_dir.join("simforge"), &linked)?;
        let symlinked = env::join_paths([dangling_dir.as_os_str(), linked_dir.as_os_str()])
            .map_err(io::Error::other)?;
        assert_eq!(path_worker_executable(&symlinked), Some(linked));
        Ok(())
    }

    #[test]
    fn worker_lookup_prefers_configured_then_self_then_sibling_then_path() -> io::Result<()> {
        let root = tempfile::tempdir()?;
        let executable = |directory: &str, name: &str| -> io::Result<PathBuf> {
            let directory = root.path().join(directory);
            fs::create_dir_all(&directory)?;
            let path = directory.join(name);
            File::create(&path)?;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700))?;
            Ok(path)
        };
        let configured = fs::canonicalize(executable("configured", "worker")?)?;
        let own = executable("own", "simforge")?;
        let host = executable("host", "blender-host")?;
        let sibling = executable("host", "simforge")?;
        let lonely = executable("lonely", "blender-host")?;
        let on_path = executable("path", "simforge")?;
        let path = env::join_paths([on_path.parent().expect("path directory")])
            .map_err(io::Error::other)?;
        let construction_dir = || Ok(root.path().to_path_buf());

        let lookup = |configured: Option<&OsStr>, current: &Path, path: Option<&OsStr>| {
            locate_worker_executable(configured, current, path, construction_dir)
        };
        assert_eq!(
            lookup(Some(configured.as_os_str()), &own, Some(&path)).expect("configured worker"),
            configured,
            "SIMFORGE_WORKER_EXECUTABLE wins over every other source"
        );
        assert_eq!(
            lookup(None, &own, Some(&path)).expect("own executable"),
            own,
            "a running simforge serves as its own worker"
        );
        assert_eq!(
            lookup(None, &host, Some(&path)).expect("sibling executable"),
            sibling,
            "another host uses the simforge beside it"
        );
        assert_eq!(
            lookup(None, &lonely, Some(&path)).expect("PATH executable"),
            on_path,
            "without a sibling, PATH supplies the worker"
        );
        let error = lookup(None, &lonely, None).expect_err("no source has a worker");
        let named = matches!(&error, Error::Backend(message)
            if message.contains("SIMFORGE_WORKER_EXECUTABLE"));
        assert!(named, "the error names the override: {error}");
        Ok(())
    }

    #[test]
    fn configured_worker_resolves_once_to_a_canonical_executable() -> io::Result<()> {
        let root = tempfile::tempdir()?;
        let bin = root.path().join("bin");
        fs::create_dir(&bin)?;
        let executable = bin.join("simforge");
        File::create(&executable)?;
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o700))?;
        File::create(bin.join("plain"))?;
        let canonical = fs::canonicalize(&executable)?;
        let construction_dir = || Ok(root.path().to_path_buf());

        let relative = configured_worker_executable(OsStr::new("bin/simforge"), construction_dir)
            .expect("a relative executable resolves against the construction directory");
        assert!(relative.is_absolute(), "{}", relative.display());
        assert_eq!(relative, canonical);
        let absolute = configured_worker_executable(executable.as_os_str(), || {
            Err(io::Error::other(
                "an absolute value needs no working directory",
            ))
        })
        .expect("an absolute executable resolves");
        assert_eq!(absolute, canonical);

        for rejected in ["simforge", "bin/plain", "bin", ""] {
            let error = configured_worker_executable(OsStr::new(rejected), construction_dir)
                .expect_err("only an executable file is accepted");
            let named = matches!(&error, Error::Backend(message)
                if message.contains("SIMFORGE_WORKER_EXECUTABLE"));
            assert!(named, "{rejected:?}: {error}");
        }
        Ok(())
    }

    #[test]
    fn worker_response_rejects_unknown_fields_at_every_level() {
        let valid =
            r#"{"protocol_version":2,"result":{"Ok":{"kind":"dependencies","value":["/a"]}}}"#;
        let response: WorkerResponse = serde_json::from_str(valid).expect("valid response parses");
        assert!(matches!(
            response.result,
            Ok(WorkerValue::Dependencies(ref paths)) if paths == &[PathBuf::from("/a")]
        ));
        for invalid in [
            r#"{"protocol_version":2,"result":{"Ok":{"kind":"dependencies","value":[],"extra":1}}}"#,
            r#"{"protocol_version":2,"result":{"Ok":{"kind":"dependencies","value":[]}},"extra":1}"#,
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
                output: GenerationOutput::new(Vec::new(), GeometryStats::default()),
            }),
        };
        let mut value = serde_json::to_value(&generated).expect("response serializes");
        serde_json::from_value::<WorkerResponse>(value.clone()).expect("generated response parses");
        value["result"]["Ok"]["value"]
            .as_object_mut()
            .expect("generated value is an object")
            .insert("extra".into(), Value::from(1));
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
    fn worker_protocol_directory_has_private_mode_at_creation() -> io::Result<()> {
        let temp = WorkerTempDir::create()?;
        let mode = fs::metadata(&temp.path)?.permissions().mode() & 0o777;
        assert_eq!(mode, 0o700);
        Ok(())
    }

    /// A shell stand-in for `simforge __worker --session DIR`. It answers a describe request
    /// with a Blender descriptor and selects other behavior by recipe name: `fail` returns a
    /// generator error, `wrong` answers with a descriptor, `exit` exits without answering,
    /// `hang` sleeps, and any other name answers its own process ID as the single dependency.
    fn fake_worker(root: &Path) -> io::Result<PathBuf> {
        let descriptor = serde_json::to_string(&WorkerValue::Descriptor(GeneratorDescriptor::new(
            "blender",
            "test",
            vec![OutputFormat::Glb],
            ExecutionModel::InProcess,
        )))
        .map_err(io::Error::other)?;
        let script = root.join("fake-simforge");
        fs::write(
            &script,
            format!(
                r#"#!/bin/sh
dir="$3"
while read -r n; do
  request="$(cat "$dir/request-$n.json")"
  case "$request" in
    *'"action":"describe"'*) body='{{"Ok":{descriptor}}}' ;;
    *'"name":"exit"'*) exit 3 ;;
    *'"name":"hang"'*) exec sleep 30 ;;
    *'"name":"fail"'*) body='{{"Err":"failed"}}' ;;
    *'"name":"wrong"'*) body='{{"Ok":{descriptor}}}' ;;
    *) body="{{\"Ok\":{{\"kind\":\"dependencies\",\"value\":[\"$$\"]}}}}" ;;
  esac
  printf '{{"protocol_version":{WORKER_PROTOCOL_VERSION},"result":%s}}' "$body" > "$dir/response-$n.json.partial"
  mv "$dir/response-$n.json.partial" "$dir/response-$n.json"
done
"#
            ),
        )?;
        fs::set_permissions(&script, fs::Permissions::from_mode(0o700))?;
        Ok(script)
    }

    /// Starts the fake worker, retrying while a concurrently forked test child still holds
    /// the script's write descriptor (`ETXTBSY`).
    fn start_fake(script: &Path) -> Result<IsolatedBlenderGenerator> {
        start_fake_with_timeout(script, DEFAULT_REQUEST_TIMEOUT)
    }

    fn start_fake_with_timeout(
        script: &Path,
        timeout: Duration,
    ) -> Result<IsolatedBlenderGenerator> {
        let mut attempts = 0;
        loop {
            match IsolatedBlenderGenerator::start(script.to_path_buf(), timeout) {
                Err(Error::Io(error))
                    if error.kind() == ErrorKind::ExecutableFileBusy && attempts < 100 =>
                {
                    attempts += 1;
                    thread::sleep(Duration::from_millis(10));
                }
                result => return result,
            }
        }
    }

    fn recipe(name: &str) -> AssetRecipe {
        AssetRecipe::new(
            name,
            AssetKind::Model,
            "blender",
            vec![ObjectSpec::new(
                "body",
                GeometrySource::Graph {
                    graph: Graph::cube([1.0; 3]),
                },
            )],
        )
    }

    fn worker_pid(generator: &IsolatedBlenderGenerator) -> Result<PathBuf> {
        let files = generator.input_files(&recipe("pid"))?;
        assert_eq!(
            files.len(),
            1,
            "the fake worker reports its process ID as one input"
        );
        Ok(files[0].clone())
    }

    #[test]
    fn session_worker_serves_consecutive_requests() -> Result<()> {
        let root = tempfile::tempdir()?;
        let generator = start_fake(&fake_worker(root.path())?)?;
        assert_eq!(
            generator.descriptor().execution,
            ExecutionModel::IsolatedProcess
        );

        let first = worker_pid(&generator)?;
        let cancellation = CancellationToken::new();
        let second = generator.input_files_cancellable(&recipe("pid"), &cancellation)?;

        assert_eq!(second, [first]);
        Ok(())
    }

    #[test]
    fn failed_requests_restart_the_session_worker() -> Result<()> {
        let root = tempfile::tempdir()?;
        let generator = start_fake(&fake_worker(root.path())?)?;
        let mut pid = worker_pid(&generator)?;

        let error = generator
            .input_files(&recipe("fail"))
            .expect_err("worker reports a generator failure");
        assert!(matches!(error, Error::Backend(ref message) if message.ends_with("failed")));
        assert!(generator.session.lock().expect("session lock").is_none());
        let next = worker_pid(&generator)?;
        assert_ne!(next, pid);
        pid = next;

        let error = generator
            .input_files(&recipe("wrong"))
            .expect_err("worker answers with the wrong response variant");
        assert!(matches!(error, Error::Backend(ref message) if message.contains("wrong response")));
        let next = worker_pid(&generator)?;
        assert_ne!(next, pid);
        pid = next;

        let error = generator
            .input_files(&recipe("exit"))
            .expect_err("worker exits without a response");
        assert!(matches!(error, Error::Backend(ref message) if message.contains("exited")));
        let next = worker_pid(&generator)?;
        assert_ne!(next, pid);
        pid = next;

        let cancellation = CancellationToken::new();
        let signal = cancellation.clone();
        let canceller = thread::spawn(move || {
            thread::sleep(Duration::from_millis(50));
            signal.cancel();
        });
        let started = Instant::now();
        let error = generator
            .input_files_cancellable(&recipe("hang"), &cancellation)
            .expect_err("cancellation stops a hung worker");
        assert!(canceller.join().is_ok());
        assert!(matches!(error, Error::Cancelled));
        assert!(started.elapsed() < Duration::from_secs(5));
        assert_ne!(worker_pid(&generator)?, pid);
        Ok(())
    }

    #[test]
    fn request_timeout_bounds_construction_and_every_request() -> Result<()> {
        let root = tempfile::tempdir()?;
        // A worker that never answers fails construction at the configured deadline.
        let silent = root.path().join("silent-simforge");
        fs::write(&silent, "#!/bin/sh\nexec sleep 30\n")?;
        fs::set_permissions(&silent, fs::Permissions::from_mode(0o700))?;
        let started = Instant::now();
        let error = start_fake_with_timeout(&silent, Duration::from_millis(300))
            .expect_err("a silent worker exceeds the configured construction deadline");
        assert!(
            matches!(error, Error::Backend(ref message) if message.contains("exceeded its 300ms request timeout")),
            "{error}"
        );
        assert!(started.elapsed() < Duration::from_secs(5));

        // A generous deadline still bounds later requests and restarts the worker.
        let generator =
            start_fake_with_timeout(&fake_worker(root.path())?, Duration::from_secs(2))?;
        assert_eq!(generator.request_timeout, Duration::from_secs(2));
        let pid = worker_pid(&generator)?;
        let started = Instant::now();
        let error = generator
            .input_files(&recipe("hang"))
            .expect_err("a hung request exceeds the configured timeout");
        assert!(
            matches!(error, Error::Backend(ref message) if message.contains("exceeded its 2s request timeout")),
            "{error}"
        );
        assert!(started.elapsed() >= Duration::from_secs(2));
        assert!(started.elapsed() < Duration::from_secs(10));
        assert!(generator.session.lock().expect("session lock").is_none());
        assert_ne!(worker_pid(&generator)?, pid);
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_poisoned_session_lock_refuses_requests_and_drop_still_ends_the_worker() -> Result<()> {
        let root = tempfile::tempdir()?;
        let generator = start_fake(&fake_worker(root.path())?)?;
        let pid = worker_pid(&generator)?;
        let poisoner = thread::scope(|scope| {
            scope
                .spawn(|| {
                    let _guard = generator.session.lock();
                    panic!("poison the session lock");
                })
                .join()
        });
        assert!(
            poisoner.is_err(),
            "the thread panicked while holding the lock"
        );

        for _ in 0..2 {
            let error = generator
                .input_files(&recipe("pid"))
                .expect_err("a poisoned session serves no request");
            assert!(
                matches!(error, Error::Backend(ref message) if message.contains("poisoned")),
                "{error}"
            );
        }
        assert!(
            generator.session.is_poisoned(),
            "the session state is never recovered from the poisoned lock"
        );
        assert!(
            Path::new("/proc").join(&pid).exists(),
            "no request reached a new worker"
        );
        drop(generator);
        assert!(
            !Path::new("/proc").join(&pid).exists(),
            "dropping the generator ends the worker"
        );
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn dropping_the_generator_ends_its_worker_and_removes_the_session_directory() -> Result<()> {
        let root = tempfile::tempdir()?;
        let generator = start_fake(&fake_worker(root.path())?)?;
        let pid = worker_pid(&generator)?;
        let directory = generator
            .session
            .lock()
            .expect("session lock")
            .as_ref()
            .expect("session is running")
            .directory
            .path
            .clone();
        assert!(Path::new("/proc").join(&pid).exists());
        assert!(directory.is_dir());

        drop(generator);

        assert!(!Path::new("/proc").join(&pid).exists());
        assert!(!directory.exists());
        Ok(())
    }
}
