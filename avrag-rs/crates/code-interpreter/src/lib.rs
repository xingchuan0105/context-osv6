//! Sandboxed Python code interpreter for the UnifiedAgent.
//!
//! ## Security
//!
//! The interpreter runs user-submitted Python code in an isolated subprocess:
//! - Child env is cleared (no inherited `JWT_SECRET` / `DATABASE_URL` / API keys)
//! - Unix `pre_exec` `setrlimit(RLIMIT_AS, RLIMIT_CPU)`; Windows job object
//! - Process-level timeout (30s wall-clock)
//! - Temp directory working dir
//! - Import hook blocks dangerous modules (defense in depth, not the boundary)
//!
//! ## Output
//!
//! The Python wrapper captures `stdout`, `stderr`, and the value of the last
//! expression (if it is not `None`).  Results are serialized as JSON and
//! returned via the Rust `ExecutionResult` struct.

mod bridge;

pub use bridge::{HostBridge, bridge_shim_client_method_names};

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

#[cfg(unix)]
use std::os::unix::process::CommandExt;

/// Result of a single code execution.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExecutionResult {
    /// Captured stdout.
    pub stdout: String,
    /// Captured stderr.
    pub stderr: String,
    /// Value of the last expression (Python repr), if any.
    pub result: Option<String>,
    /// Whether the process exited successfully (code 0).
    pub success: bool,
    /// Process exit code.
    pub exit_code: Option<i32>,
    /// Whether the run was killed by timeout or resource limit.
    pub killed: bool,
}

/// Errors that can occur when executing code.
#[derive(Debug, thiserror::Error)]
pub enum InterpreterError {
    #[error("python3 not found: {0}")]
    PythonNotFound(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("rlimit error: {0}")]
    Rlimit(String),

    #[error("timeout after {0}s")]
    Timeout(u64),

    #[error("utf-8 error: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),

    #[error("bridge error: {0}")]
    Bridge(String),
}

/// Sandboxed Python code interpreter.
pub struct CodeInterpreter {
    python_path: String,
    timeout_secs: u64,
    memory_limit_mb: u64,
    cpu_limit_secs: u64,
}

impl Default for CodeInterpreter {
    fn default() -> Self {
        Self {
            python_path: default_python_path(),
            timeout_secs: 30,
            memory_limit_mb: 256,
            cpu_limit_secs: 30,
        }
    }
}

/// Platform default Python binary. Unix keeps `python3`; Windows prefers the
/// bundle shipped next to the exe (`python/python.exe`), falling back to PATH
/// discovery at spawn time (see `bridge::resolve_python_path`).
fn default_python_path() -> String {
    if cfg!(windows) {
        "python".to_string()
    } else {
        "python3".to_string()
    }
}

impl CodeInterpreter {
    /// Create a new interpreter with default limits (256MB memory, 30s CPU, 30s wall).
    pub fn new() -> Self {
        Self::default()
    }

    /// Override the Python binary path.
    pub fn with_python(mut self, path: impl Into<String>) -> Self {
        self.python_path = path.into();
        self
    }

    /// Set wall-clock timeout in seconds.
    pub fn with_timeout(mut self, secs: u64) -> Self {
        self.timeout_secs = secs;
        self
    }

    /// Set memory limit in MB.
    pub fn with_memory_limit(mut self, mb: u64) -> Self {
        self.memory_limit_mb = mb;
        self
    }

    /// Execute Python code in the sandbox and return the result.
    ///
    /// # Security
    ///
    /// The code runs in a subprocess with a cleared environment, OS resource
    /// limits (unix rlimits / windows job object), and an import hook. The
    /// import hook is defense in depth, not a security boundary.
    pub fn execute(&self, code: &str) -> Result<ExecutionResult, InterpreterError> {
        let sandbox_code = build_sandbox_wrapper(code, self.memory_limit_mb, self.cpu_limit_secs);

        let temp_dir = tempfile::TempDir::new()
            .map_err(|e| InterpreterError::Io(std::io::Error::other(format!("temp dir: {e}"))))?;

        // Windows PATH may only offer the zero-byte WindowsApps store stub, so
        // resolve a real interpreter first (env override → bundle → probed PATH).
        let python_path = resolve_python_executable(&self.python_path)?;
        let mut command = Command::new(&python_path);
        command
            .arg("-c")
            .arg(&sandbox_code)
            .current_dir(temp_dir.path())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        apply_sandbox_env(&mut command, &python_path, temp_dir.path(), &[]);
        #[cfg(unix)]
        {
            command.process_group(0);
            let memory_mb = self.memory_limit_mb;
            let cpu_secs = self.cpu_limit_secs;
            unsafe {
                command.pre_exec(move || apply_unix_rlimits(memory_mb, cpu_secs));
            }
        }
        let mut child = command.spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                InterpreterError::PythonNotFound(self.python_path.clone())
            } else {
                InterpreterError::Io(e)
            }
        })?;
        // Capture the child's pid before it is moved into the wait thread; with
        // process_group(0) set, this pid doubles as the process-group id for
        // killpg (unix). Windows kills via the job object assigned below.
        #[cfg(unix)]
        let child_pid = child.id();
        #[cfg(windows)]
        let job = bridge::job_object_for_child(child.id(), self.memory_limit_mb, self.cpu_limit_secs);

        // Resource limits are applied in the child (unix: pre_exec setrlimit;
        // windows: job object below). The Python wrapper also tries resource
        // as defense in depth and must not be treated as the security boundary.

        let timeout = Duration::from_secs(self.timeout_secs);
        let (tx, rx) = std::sync::mpsc::channel();
        let mut child_stdout = child.stdout.take();
        let mut child_stderr = child.stderr.take();

        std::thread::spawn(move || {
            let status = child.wait();
            let _ = tx.send(status);
        });

        match rx.recv_timeout(timeout) {
            Ok(status_result) => {
                let status = status_result?;
                let stdout = read_pipe(&mut child_stdout)?;
                let stderr = read_pipe(&mut child_stderr)?;

                match serde_json::from_str::<ExecutionResult>(&stdout) {
                    Ok(mut result) => {
                        if !stderr.is_empty() && result.stderr.is_empty() {
                            result.stderr = stderr;
                        }
                        Ok(result)
                    }
                    Err(_) => Ok(ExecutionResult {
                        stdout,
                        stderr,
                        result: None,
                        success: status.success(),
                        exit_code: status.code(),
                        killed: false,
                    }),
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                // Child was moved into the wait thread; kill its whole process
                // tree (unix: process group; windows: job object), then reap
                // via the wait thread (which still owns `child`).
                #[cfg(unix)]
                unsafe {
                    let _ = libc::killpg(child_pid as i32, libc::SIGKILL);
                }
                #[cfg(windows)]
                if let Some(job) = job.as_ref() {
                    job.terminate();
                }
                Err(InterpreterError::Timeout(self.timeout_secs))
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => Err(InterpreterError::Io(
                std::io::Error::other("child process communication channel disconnected"),
            )),
        }
    }

    /// Execute Python code with a host retrieval bridge (fd3/fd4 pipe RPC).
    pub async fn execute_with_bridge<B: HostBridge + Send + Sync + 'static>(
        &self,
        code: &str,
        bridge: std::sync::Arc<B>,
    ) -> Result<ExecutionResult, InterpreterError> {
        bridge::execute_with_bridge_arc(
            &self.python_path,
            self.timeout_secs,
            self.memory_limit_mb,
            self.cpu_limit_secs,
            code,
            bridge,
        )
        .await
    }
}

fn read_pipe<R: Read>(stream: &mut Option<R>) -> Result<String, InterpreterError> {
    let mut buf = Vec::new();
    if let Some(s) = stream.as_mut() {
        s.read_to_end(&mut buf)?;
    }
    Ok(String::from_utf8(buf)?)
}

pub(crate) fn resolve_python_executable(configured: &str) -> Result<String, InterpreterError> {
    #[cfg(windows)]
    {
        return bridge::resolve_python_path(configured);
    }
    #[cfg(not(windows))]
    {
        let path = Path::new(configured);
        if path.is_absolute() {
            return Ok(configured.to_string());
        }
        if let Ok(path_var) = std::env::var("PATH") {
            for dir in std::env::split_paths(&path_var) {
                let candidate = dir.join(configured);
                if candidate.is_file() {
                    return Ok(candidate.to_string_lossy().into_owned());
                }
            }
        }
        Err(InterpreterError::PythonNotFound(configured.to_string()))
    }
}

/// Minimal child environment: no inherited secrets. `python_path` must already
/// be an executable path whose parent can be used as PATH.
pub(crate) fn apply_sandbox_env(
    command: &mut Command,
    python_path: &str,
    temp_dir: &Path,
    extra_env: &[(&str, &str)],
) {
    command.env_clear();
    let python_dir = Path::new(python_path)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    command.env("PATH", python_dir);
    command.env("HOME", temp_dir);
    command.env("TMPDIR", temp_dir);
    command.env("LANG", "C.UTF-8");
    command.env("LC_ALL", "C.UTF-8");
    command.env("PYTHONDONTWRITEBYTECODE", "1");
    #[cfg(windows)]
    {
        command.env("TEMP", temp_dir);
        command.env("TMP", temp_dir);
        for key in ["SYSTEMROOT", "SYSTEMDRIVE", "WINDIR", "PATHEXT"] {
            if let Ok(value) = std::env::var(key) {
                command.env(key, value);
            }
        }
    }
    for (key, value) in extra_env {
        command.env(*key, *value);
    }
}

#[cfg(unix)]
pub(crate) fn apply_unix_rlimits(memory_mb: u64, cpu_secs: u64) -> std::io::Result<()> {
    unsafe {
        let mem_bytes = (memory_mb as libc::rlim_t).saturating_mul(1024 * 1024);
        let mem = libc::rlimit {
            rlim_cur: mem_bytes,
            rlim_max: mem_bytes,
        };
        if libc::setrlimit(libc::RLIMIT_AS, &mem) != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let cpu = libc::rlimit {
            rlim_cur: cpu_secs as libc::rlim_t,
            rlim_max: cpu_secs as libc::rlim_t,
        };
        if libc::setrlimit(libc::RLIMIT_CPU, &cpu) != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Python sandbox wrapper
// ---------------------------------------------------------------------------

const BLOCKED_MODULES: &[&str] = &[
    "os",
    "subprocess",
    "socket",
    "sys",
    "ctypes",
    "shutil",
    "posix",
    "fcntl",
    "pty",
    "pwd",
    "grp",
    "resource",
    "signal",
    "multiprocessing",
    "threading",
    "importlib",
];

pub(crate) fn blocked_modules_literal() -> String {
    BLOCKED_MODULES
        .iter()
        .map(|m| format!("'{m}'"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Build the Python sandbox wrapper.
///
/// OS rlimits are applied by the parent (`pre_exec` / job object). This wrapper
/// still tries `resource` before installing the import hook (defense in depth).
/// User code runs in an isolated globals dict so wrapper names are not visible.
fn build_sandbox_wrapper(user_code: &str, memory_mb: u64, cpu_secs: u64) -> String {
    let blocked_list = blocked_modules_literal();

    // Escape user code for safe embedding in a Python string literal.
    let escaped_code = user_code
        .replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', "\\n");

    format!(
        r#"import sys, io, json, traceback

try:
    import resource
    mem_bytes = {memory_mb} * 1024 * 1024
    resource.setrlimit(resource.RLIMIT_AS, (mem_bytes, mem_bytes))
    resource.setrlimit(resource.RLIMIT_CPU, ({cpu_secs}, {cpu_secs}))
except Exception:
    pass

BLOCKED = {{{blocked_list}}}

def _install_import_hook(blocked):
    orig = __builtins__.__import__
    def _safe_import(name, *args, **kwargs):
        top = name.split('.')[0]
        if top in blocked:
            raise ImportError(f"import of '{{name}}' is blocked for security reasons")
        return orig(name, *args, **kwargs)
    __builtins__.__import__ = _safe_import

_install_import_hook(BLOCKED)
del _install_import_hook, BLOCKED

_real_stdout = sys.stdout
_real_stderr = sys.stderr
_cap_stdout = io.StringIO()
_cap_stderr = io.StringIO()
sys.stdout = _cap_stdout
sys.stderr = _cap_stderr

_result = None
_code = '{escaped_code}'
_user_ns = {{'__name__': '__main__'}}
try:
    exec(compile(_code, '<sandbox>', 'exec'), _user_ns)
except Exception:
    traceback.print_exc()

output = {{
    "stdout": _cap_stdout.getvalue(),
    "stderr": _cap_stderr.getvalue(),
    "result": repr(_result) if _result is not None else None,
    "success": True,
    "exit_code": 0,
    "killed": False
}}
_real_stdout.write(json.dumps(output))
"#,
        blocked_list = blocked_list,
        memory_mb = memory_mb,
        cpu_secs = cpu_secs,
        escaped_code = escaped_code,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use serde_json::json;

    struct StubBridge;

    #[async_trait]
    impl HostBridge for StubBridge {
        async fn call(&self, method: &str, _args: serde_json::Value) -> serde_json::Value {
            match method {
                "grep" => json!({
                    "total_hits": 1,
                    "chunks": [{
                        "chunk_id": "00000000-0000-4000-8000-000000000001",
                        "doc_id": "00000000-0000-4000-8000-000000000010",
                        "content": "hello from stub",
                        "score": 0.9
                    }]
                }),
                _ => json!({ "chunks": [] }),
            }
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn bridge_grep_returns_chunks_in_stdout() {
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let code = r#"
hits = await client.grep(pattern="x")
import json
print(json.dumps(hits))
"#;
        let result = interpreter
            .execute_with_bridge(code, std::sync::Arc::new(StubBridge))
            .await
            .unwrap();
        assert!(result.success, "stderr: {}", result.stderr);
        assert!(
            result
                .stdout
                .contains("00000000-0000-4000-8000-000000000001"),
            "stdout: {}",
            result.stdout
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn bridge_blocks_socket_import() {
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let result = interpreter
            .execute_with_bridge("import socket", std::sync::Arc::new(StubBridge))
            .await
            .unwrap();
        assert!(
            !result.stderr.is_empty() || !result.success,
            "stderr: {}",
            result.stderr
        );
    }

    #[test]
    fn test_simple_expression() {
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let result = interpreter.execute("x = 1 + 2\nprint(x)").unwrap();
        assert!(result.success);
        assert!(result.stdout.contains("3"));
    }

    #[test]
    fn test_print_capture() {
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let result = interpreter.execute("print('hello')").unwrap();
        assert!(result.success);
        assert!(result.stdout.contains("hello"));
    }

    #[test]
    fn test_error_capture() {
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let result = interpreter.execute("raise ValueError('boom')").unwrap();
        assert!(
            result.stderr.contains("ValueError"),
            "stderr: {}",
            result.stderr
        );
    }

    #[test]
    fn test_blocked_os_import() {
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let result = interpreter.execute("import os").unwrap();
        assert!(
            !result.stderr.is_empty(),
            "stderr should contain error: {}",
            result.stderr
        );
        assert!(result.stderr.contains("blocked") || result.stderr.contains("ImportError"));
    }

    #[test]
    fn test_blocked_subprocess_import() {
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let result = interpreter.execute("import subprocess").unwrap();
        assert!(!result.stderr.is_empty(), "stderr: {}", result.stderr);
    }

    #[test]
    fn original_import_is_not_visible_to_user_code() {
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let result = interpreter
            .execute("print('_original_import' in globals() or '_original_import' in dir())")
            .unwrap();
        assert!(
            result.stdout.contains("False"),
            "stdout={} stderr={}",
            result.stdout,
            result.stderr
        );
    }

    #[test]
    fn importlib_is_blocked() {
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let result = interpreter
            .execute("import importlib")
            .unwrap();
        assert!(
            result.stderr.contains("blocked") || result.stderr.contains("ImportError"),
            "stderr: {}",
            result.stderr
        );
    }

    #[test]
    fn importlib_import_module_subprocess_is_blocked() {
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let result = interpreter
            .execute("__import__('importlib').import_module('subprocess')")
            .unwrap();
        assert!(
            result.stderr.contains("blocked") || result.stderr.contains("ImportError"),
            "stderr: {}",
            result.stderr
        );
    }

    #[cfg(unix)]
    #[test]
    fn child_rlimit_as_is_not_unlimited() {
        if std::process::Command::new("python3")
            .arg("--version")
            .output()
            .is_err()
        {
            eprintln!("skipping: python3 not found on PATH");
            return;
        }
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let result = interpreter
            .execute("print(open('/proc/self/limits').read())")
            .unwrap();
        assert!(result.success, "stderr: {}", result.stderr);
        let line = result
            .stdout
            .lines()
            .find(|l| l.contains("Max address space"))
            .expect("Max address space row in /proc/self/limits");
        assert!(
            !line.to_ascii_lowercase().contains("unlimited"),
            "RLIMIT_AS should be finite: {line}"
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn bridge_user_ns_hides_wrapper_globals() {
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let result = interpreter
            .execute_with_bridge(
                "print('sys' in globals())\nprint('client' in globals())",
                std::sync::Arc::new(StubBridge),
            )
            .await
            .unwrap();
        assert!(result.success, "stderr: {}", result.stderr);
        let lines: Vec<&str> = result.stdout.lines().collect();
        assert!(
            lines.iter().any(|l| *l == "False"),
            "sys must not be in user globals: stdout={}",
            result.stdout
        );
        assert!(
            lines.iter().any(|l| *l == "True"),
            "client must be in user globals: stdout={}",
            result.stdout
        );
    }

    #[cfg(unix)]
    #[test]
    fn child_does_not_inherit_parent_secrets() {
        if std::process::Command::new("python3")
            .arg("--version")
            .output()
            .is_err()
        {
            eprintln!("skipping: python3 not found on PATH");
            return;
        }
        unsafe {
            std::env::set_var("JWT_SECRET", "unit-test-should-not-leak");
            std::env::set_var("DATABASE_URL", "postgres://unit-test-should-not-leak");
        }
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let result = interpreter
            .execute(
                "env = open('/proc/self/environ','rb').read()\nprint('LEAK' if b'unit-test-should-not-leak' in env else 'CLEAN')",
            )
            .unwrap();
        assert!(
            result.stdout.contains("CLEAN"),
            "stdout={} stderr={}",
            result.stdout,
            result.stderr
        );
    }

    #[test]
    fn test_list_comprehension() {
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let result = interpreter
            .execute("print(sum([i*i for i in range(10)]))")
            .unwrap();
        assert!(result.stdout.contains("285"));
    }

    #[test]
    fn test_data_analysis() {
        let interpreter = CodeInterpreter::new().with_timeout(10);
        let code = "import json, math
data = [1, 2, 3, 4, 5]
mean = sum(data) / len(data)
std = math.sqrt(sum((x - mean) ** 2 for x in data) / len(data))
print(json.dumps({'mean': mean, 'std': round(std, 2)}))";
        let result = interpreter.execute(code).unwrap();
        assert!(result.success);
        assert!(result.stdout.contains("3.0"), "stdout: {}", result.stdout);
        assert!(result.stdout.contains("1.41"), "stdout: {}", result.stdout);
    }

    /// The non-bridge path must kill the child on timeout and return
    /// `InterpreterError::Timeout`. `while True: pass` spins forever, so the
    /// only way this completes is via the timeout arm. Requires `python3`.
    #[cfg(unix)]
    #[test]
    fn execute_timeout_kills_busy_python() {
        if std::process::Command::new("python3")
            .arg("--version")
            .output()
            .is_err()
        {
            eprintln!("skipping: python3 not found on PATH");
            return;
        }

        let started = std::time::Instant::now();
        let interpreter = CodeInterpreter::new().with_timeout(2);
        let result = interpreter.execute("while True:\n    pass");
        let elapsed = started.elapsed();

        assert!(
            matches!(result, Err(InterpreterError::Timeout(2))),
            "expected Timeout(2), got {:?}",
            result
        );
        // If the kill/reap regressed, recv_timeout itself still fires at 2s, but
        // a leaked process can keep the test runner's machine hot; bound the
        // wall clock as a sanity check.
        assert!(
            elapsed.as_secs() < 10,
            "timeout path took too long ({elapsed:?})"
        );
    }
}
