use std::env;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

const MAX_LOG_LINE: usize = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamKind {
    Stdout,
    Stderr,
}

#[derive(Debug, Clone, Default)]
pub struct RunSpec {
    pub program: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub cwd: Option<PathBuf>,
}

impl RunSpec {
    pub fn new(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            ..Default::default()
        }
    }

    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }

    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    pub fn env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    pub fn cwd(mut self, cwd: impl Into<PathBuf>) -> Self {
        self.cwd = Some(cwd.into());
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct RunOutput {
    pub success: bool,
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub not_found: bool,
    pub duration_ms: u64,
}

impl RunOutput {
    pub fn combined(&self) -> String {
        match (self.stdout.trim().is_empty(), self.stderr.trim().is_empty()) {
            (false, false) => format!("{}\n{}", self.stdout.trim_end(), self.stderr.trim_end()),
            (false, true) => self.stdout.trim_end().to_string(),
            (true, false) => self.stderr.trim_end().to_string(),
            (true, true) => String::new(),
        }
    }

    /// Last `n` non-empty lines of combined output.
    pub fn tail(&self, n: usize) -> String {
        let combined = self.combined();
        let lines: Vec<&str> = combined.lines().filter(|l| !l.trim().is_empty()).collect();
        let start = lines.len().saturating_sub(n);
        lines[start..].join("\n")
    }
}

/// Abstraction over subprocess execution so the whole deployment pipeline
/// can be tested with fake binaries in a temporary PATH.
pub trait Runner: Send + Sync {
    fn run(&self, spec: &RunSpec) -> RunOutput;
    fn run_stream(&self, spec: &RunSpec, on_line: &mut dyn FnMut(StreamKind, &str)) -> RunOutput;
    fn find_program(&self, name: &str) -> Option<PathBuf>;
    fn spawn_detached(&self, spec: &RunSpec) -> std::io::Result<()>;
    /// PATH used to resolve child programs (also forwarded through pkexec).
    fn path_env(&self) -> String {
        env::var("PATH").unwrap_or_default()
    }
}


/// Execute a freshly written script may transiently fail with `ETXTBSY` when
/// another concurrently forked process still holds a writable descriptor to
/// the same inode (a classic race in multi-threaded programs that spawn
/// helpers). Retry briefly before giving up.
fn spawn_retrying(cmd: &mut Command) -> std::io::Result<std::process::Child> {
    let mut attempts = 0;
    loop {
        match cmd.spawn() {
            Ok(child) => return Ok(child),
            Err(err) if err.raw_os_error() == Some(libc::ETXTBSY) && attempts < 40 => {
                attempts += 1;
                thread::sleep(Duration::from_millis(5));
            }
            Err(err) => return Err(err),
        }
    }
}

/// Real subprocess runner. Optional environment overrides are applied to every
/// child process, which also lets tests isolate HOME / XDG_* / PATH.
#[derive(Debug, Clone, Default)]
pub struct RealRunner {
    pub env_overrides: Vec<(String, String)>,
    pub cwd: Option<PathBuf>,
}

impl RealRunner {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env_overrides.push((key.into(), value.into()));
        self
    }

    pub fn with_cwd(mut self, cwd: impl Into<PathBuf>) -> Self {
        self.cwd = Some(cwd.into());
        self
    }

    fn effective_path(&self) -> String {
        self.env_overrides
            .iter()
            .rev()
            .find(|(k, _)| k == "PATH")
            .map(|(_, v)| v.clone())
            .or_else(|| env::var("PATH").ok())
            .unwrap_or_default()
    }

    fn resolve_for_spec(&self, spec: &RunSpec) -> Option<PathBuf> {
        if spec.program.contains('/') {
            let p = PathBuf::from(&spec.program);
            return if is_executable_file(&p) { Some(p) } else { None };
        }
        let path_env = spec
            .env
            .iter()
            .rev()
            .find(|(k, _)| k == "PATH")
            .map(|(_, v)| v.clone())
            .unwrap_or_else(|| self.effective_path());
        find_program_in_path(&spec.program, &path_env)
    }

    fn build_command(&self, spec: &RunSpec, resolved: &Path) -> Command {
        let mut cmd = Command::new(resolved);
        cmd.args(&spec.args);
        cmd.current_dir(spec.cwd.clone().or_else(|| self.cwd.clone()).unwrap_or_else(|| PathBuf::from(".")));
        for (key, value) in &self.env_overrides {
            cmd.env(key, value);
        }
        for (key, value) in &spec.env {
            cmd.env(key, value);
        }
        cmd
    }
}

pub fn is_executable_file(path: &Path) -> bool {
    match path.metadata() {
        Ok(meta) => meta.is_file() && meta.permissions().mode() & 0o111 != 0,
        Err(_) => false,
    }
}

pub fn find_program_in_path(name: &str, path_env: &str) -> Option<PathBuf> {
    if name.contains('/') {
        let p = PathBuf::from(name);
        return if is_executable_file(&p) { Some(p) } else { None };
    }
    for dir in env::split_paths(path_env) {
        if dir.as_os_str().is_empty() {
            continue;
        }
        let candidate = dir.join(name);
        if is_executable_file(&candidate) {
            return Some(candidate);
        }
    }
    None
}

impl Runner for RealRunner {
    fn path_env(&self) -> String {
        self.effective_path()
    }

    fn run(&self, spec: &RunSpec) -> RunOutput {
        let started = Instant::now();
        let Some(resolved) = self.resolve_for_spec(spec) else {
            return RunOutput {
                not_found: true,
                duration_ms: started.elapsed().as_millis() as u64,
                ..Default::default()
            };
        };
        let mut cmd = self.build_command(spec, &resolved);
        cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        match spawn_retrying(&mut cmd).and_then(|child| child.wait_with_output()) {
            Ok(out) => RunOutput {
                success: out.status.success(),
                code: out.status.code(),
                stdout: String::from_utf8_lossy(&out.stdout).to_string(),
                stderr: String::from_utf8_lossy(&out.stderr).to_string(),
                not_found: false,
                duration_ms: started.elapsed().as_millis() as u64,
            },
            Err(_) => RunOutput {
                not_found: true,
                duration_ms: started.elapsed().as_millis() as u64,
                ..Default::default()
            },
        }
    }

    fn run_stream(&self, spec: &RunSpec, on_line: &mut dyn FnMut(StreamKind, &str)) -> RunOutput {
        let started = Instant::now();
        let Some(resolved) = self.resolve_for_spec(spec) else {
            return RunOutput {
                not_found: true,
                duration_ms: started.elapsed().as_millis() as u64,
                ..Default::default()
            };
        };
        let mut cmd = self.build_command(spec, &resolved);
        cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = match spawn_retrying(&mut cmd) {
            Ok(child) => child,
            Err(_) => {
                return RunOutput {
                    not_found: true,
                    duration_ms: started.elapsed().as_millis() as u64,
                    ..Default::default()
                }
            }
        };
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let (tx, rx) = mpsc::channel::<(StreamKind, String)>();

        let spawn_reader = |reader: Option<Box<dyn Read + Send>>,
                            kind: StreamKind,
                            tx: mpsc::Sender<(StreamKind, String)>| {
            thread::spawn(move || {
                if let Some(reader) = reader {
                    let mut buf = BufReader::new(reader);
                    let mut raw = Vec::new();
                    loop {
                        raw.clear();
                        match buf.read_until(b'\n', &mut raw) {
                            Ok(0) => break,
                            Ok(_) => {
                                while matches!(raw.last(), Some(b'\n' | b'\r')) {
                                    raw.pop();
                                }
                                let mut line = String::from_utf8_lossy(&raw).to_string();
                                if line.chars().count() > MAX_LOG_LINE {
                                    line = line.chars().take(MAX_LOG_LINE).collect::<String>() + "…";
                                }
                                if tx.send((kind, line)).is_err() {
                                    break;
                                }
                            }
                            Err(_) => break,
                        }
                    }
                }
            });
        };
        spawn_reader(
            stdout.map(|s| Box::new(s) as Box<dyn Read + Send>),
            StreamKind::Stdout,
            tx.clone(),
        );
        spawn_reader(
            stderr.map(|s| Box::new(s) as Box<dyn Read + Send>),
            StreamKind::Stderr,
            tx.clone(),
        );
        drop(tx);

        let mut stdout_acc = String::new();
        let mut stderr_acc = String::new();
        for (kind, line) in rx {
            match kind {
                StreamKind::Stdout => {
                    stdout_acc.push_str(&line);
                    stdout_acc.push('\n');
                }
                StreamKind::Stderr => {
                    stderr_acc.push_str(&line);
                    stderr_acc.push('\n');
                }
            }
            on_line(kind, &line);
        }
        let status = child.wait().ok();
        RunOutput {
            success: status.as_ref().map(|s| s.success()).unwrap_or(false),
            code: status.and_then(|s| s.code()),
            stdout: stdout_acc,
            stderr: stderr_acc,
            not_found: false,
            duration_ms: started.elapsed().as_millis() as u64,
        }
    }

    fn find_program(&self, name: &str) -> Option<PathBuf> {
        if name.contains('/') {
            let p = PathBuf::from(name);
            return if is_executable_file(&p) { Some(p) } else { None };
        }
        find_program_in_path(name, &self.effective_path())
    }

    fn spawn_detached(&self, spec: &RunSpec) -> std::io::Result<()> {
        let resolved = self
            .resolve_for_spec(spec)
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, spec.program.clone()))?;
        let mut cmd = self.build_command(spec, &resolved);
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // Start a new session so the engine survives the launcher's terminal.
        unsafe {
            cmd.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
        let mut child = spawn_retrying(&mut cmd)?;
        // Reap quickly-exiting children in the background to avoid zombies.
        thread::spawn(move || {
            let _ = child.wait();
        });
        Ok(())
    }
}

/// True when the current process runs as root.
pub fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

pub fn duration_ms(started: Instant) -> u64 {
    started.elapsed().as_millis() as u64
}

/// Convenience for writing to child stdin when needed in tests/tools.
#[allow(dead_code)]
pub fn write_all_stdin(child: &mut std::process::Child, data: &[u8]) -> std::io::Result<()> {
    if let Some(stdin) = child.stdin.as_mut() {
        stdin.write_all(data)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn fake_runner(dir: &Path) -> RealRunner {
        let bin = dir.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let script = bin.join("fake-tool");
        fs::write(
            &script,
            "#!/bin/sh\necho \"out:$1\"\necho \"err:$2\" >&2\nexit ${3:-0}\n",
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        RealRunner::new().with_env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
    }

    #[test]
    fn run_and_find_program() {
        let dir = tempdir().unwrap();
        let runner = fake_runner(dir.path());
        assert!(runner.find_program("fake-tool").is_some());
        assert!(runner.find_program("definitely-missing-tool").is_none());
        let out = runner.run(&RunSpec::new("fake-tool").args(["alpha", "beta", "0"]));
        assert!(out.success);
        assert_eq!(out.code, Some(0));
        assert_eq!(out.stdout.trim(), "out:alpha");
        assert_eq!(out.stderr.trim(), "err:beta");
    }

    #[test]
    fn stream_captures_lines_and_exit_code() {
        let dir = tempdir().unwrap();
        let runner = fake_runner(dir.path());
        let mut lines = Vec::new();
        let out = runner.run_stream(
            &RunSpec::new("fake-tool").args(["one", "two", "3"]),
            &mut |kind, line| lines.push((kind, line.to_string())),
        );
        assert!(!out.success);
        assert_eq!(out.code, Some(3));
        assert!(lines.iter().any(|(k, l)| *k == StreamKind::Stdout && l == "out:one"));
        assert!(lines.iter().any(|(k, l)| *k == StreamKind::Stderr && l == "err:two"));
    }

    #[test]
    fn missing_program_is_reported() {
        let dir = tempdir().unwrap();
        let runner = fake_runner(dir.path());
        let out = runner.run(&RunSpec::new("no-such-tool-xyz"));
        assert!(out.not_found);
        assert!(!out.success);
    }
}
