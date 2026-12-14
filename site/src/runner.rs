use std::collections::BTreeSet;
use std::fs;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use std::os::unix::process::ExitStatusExt;

const SOURCE_CAP: usize = 16 * 1024;
const OUTPUT_CAP: usize = 16 * 1024;
const COMPILE_WALL: Duration = Duration::from_secs(10);
const RUN_WALL: Duration = Duration::from_secs(2);
const COMPILE_AS: u64 = 1024 * 1024 * 1024;
const RUN_AS: u64 = 512 * 1024 * 1024;
const COMPILE_NPROC: u64 = 64;
const RUN_NPROC: u64 = 32;
const COMPILE_CPU: u64 = 10;
const RUN_CPU: u64 = 2;
const COMPILE_NOFILE: u64 = 64;
const RUN_NOFILE: u64 = 32;
const COMPILE_FSIZE: u64 = 256 * 1024 * 1024;
const RUN_FSIZE: u64 = 16 * 1024 * 1024;

/// One method, so the jail can stand in for any other way of running a file.
/// The binary that serves pages binds to 127.0.0.1. This runner is the jail.
/// Do not replace it with a host `rustc` that can read your home directory.
pub trait Runner: Send + Sync {
    fn run(&self, source: &str) -> RunOutput;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOutput {
    pub compiled: bool,
    pub ran: bool,
    pub ok: bool,
    pub timed_out: bool,
    pub compiler: String,
    pub stdout: String,
    pub stderr: String,
}

impl RunOutput {
    fn rejected(message: impl Into<String>) -> Self {
        Self {
            compiled: false,
            ran: false,
            ok: false,
            timed_out: false,
            compiler: message.into(),
            stdout: String::new(),
            stderr: String::new(),
        }
    }
}

struct Limits {
    wall: Duration,
    address_space: u64,
    processes: u64,
    cpu_seconds: u64,
    open_files: u64,
    file_size: u64,
}

pub struct JailedRunner {
    bwrap: PathBuf,
    timeout: PathBuf,
    rustc: PathBuf,
    linker: PathBuf,
    ldd: PathBuf,
    sysroot: PathBuf,
    helper: PathBuf,
    toolchain: crate::toolchain::Toolchain,
}

impl JailedRunner {
    pub fn new() -> Result<Self, String> {
        let gcc = tool("gcc")?;
        let rustc = tool("rustc")?;
        let toolchain = crate::toolchain::Toolchain::detect(&rustc)?;
        Ok(Self {
            bwrap: tool("bwrap")?,
            timeout: tool("timeout")?,
            linker: fs::canonicalize(tool("cc")?).map_err(|err| format!("cc: {err}"))?,
            ldd: tool("ldd")?,
            sysroot: rustc_sysroot(&rustc)?,
            helper: ensure_helper(&gcc)?,
            toolchain,
            rustc,
        })
    }

    pub fn toolchain(&self) -> &crate::toolchain::Toolchain {
        &self.toolchain
    }
}

impl Runner for JailedRunner {
    fn run(&self, source: &str) -> RunOutput {
        if source.len() > SOURCE_CAP {
            return RunOutput::rejected(format!("program is longer than {SOURCE_CAP} bytes"));
        }
        if source.as_bytes().contains(&0) {
            return RunOutput::rejected("program contains a null byte");
        }

        let work = match WorkDir::create() {
            Ok(work) => work,
            Err(err) => return RunOutput::rejected(err),
        };
        if let Err(err) = fs::write(work.path.join("main.rs"), source) {
            return RunOutput::rejected(format!("write source: {err}"));
        }

        let compile = self.spawn(
            &work,
            Limits {
                wall: COMPILE_WALL,
                address_space: COMPILE_AS,
                processes: COMPILE_NPROC,
                cpu_seconds: COMPILE_CPU,
                open_files: COMPILE_NOFILE,
                file_size: COMPILE_FSIZE,
            },
            &[
                self.rustc.display().to_string(),
                "--edition".to_string(),
                self.toolchain.edition.to_string(),
                "-C".to_string(),
                format!("linker={}", self.linker.display()),
                "-o".to_string(),
                "main".to_string(),
                "main.rs".to_string(),
            ],
            true,
        );
        let compile = match compile {
            Ok(compile) => compile,
            Err(err) => return RunOutput::rejected(err),
        };
        if compile.timed_out || !compile.success {
            return RunOutput {
                compiled: false,
                ran: false,
                ok: false,
                timed_out: compile.timed_out,
                compiler: compile.merged(),
                stdout: String::new(),
                stderr: String::new(),
            };
        }

        let run = self.spawn(
            &work,
            Limits {
                wall: RUN_WALL,
                address_space: RUN_AS,
                processes: RUN_NPROC,
                cpu_seconds: RUN_CPU,
                open_files: RUN_NOFILE,
                file_size: RUN_FSIZE,
            },
            &["./main".to_string()],
            false,
        );
        match run {
            Ok(run) => RunOutput {
                compiled: true,
                ran: run.started,
                ok: run.success && !run.timed_out,
                timed_out: run.timed_out,
                compiler: compile.merged(),
                stdout: run.stdout,
                stderr: run.stderr,
            },
            Err(err) => RunOutput {
                compiled: true,
                ran: false,
                ok: false,
                timed_out: false,
                compiler: compile.merged(),
                stdout: String::new(),
                stderr: err,
            },
        }
    }
}

struct Captured {
    started: bool,
    success: bool,
    timed_out: bool,
    stdout: String,
    stderr: String,
}

impl Captured {
    fn merged(&self) -> String {
        join_streams(&self.stderr, &self.stdout)
    }
}

impl JailedRunner {
    fn spawn(
        &self,
        work: &WorkDir,
        limits: Limits,
        program: &[String],
        compile: bool,
    ) -> Result<Captured, String> {
        let mut cmd = Command::new(&self.timeout);
        cmd.arg("-k")
            .arg("1s")
            .arg(format!("{}s", limits.wall.as_secs()))
            .arg(&self.bwrap)
            .arg("--unshare-user")
            .arg("--unshare-pid")
            .arg("--unshare-net")
            .arg("--unshare-ipc")
            .arg("--unshare-uts")
            .arg("--hostname")
            .arg("sandbox")
            .arg("--die-with-parent")
            .arg("--new-session")
            .arg("--clearenv")
            .arg("--uid")
            .arg("65534")
            .arg("--gid")
            .arg("65534");

        if compile {
            self.mount_toolchain(&mut cmd)?;
            cmd.arg("--symlink")
                .arg("usr/bin")
                .arg("/bin")
                .arg("--symlink")
                .arg("usr/lib")
                .arg("/lib")
                .arg("--symlink")
                .arg("usr/lib64")
                .arg("/lib64")
                .arg("--setenv")
                .arg("PATH")
                .arg("/usr/bin:/bin");
        } else {
            let binary = work.path.join("main");
            mount_libraries(&mut cmd, &self.ldd, &[&self.helper, &binary])?;
        }

        cmd.arg("--proc")
            .arg("/proc")
            .arg("--dev")
            .arg("/dev")
            .arg("--tmpfs")
            .arg("/tmp")
            .arg("--bind")
            .arg(&work.path)
            .arg("/work")
            .arg("--chdir")
            .arg("/work")
            .arg("--ro-bind")
            .arg(&self.helper)
            .arg("/limit-exec")
            .arg("--setenv")
            .arg("HOME")
            .arg("/work")
            .arg("--setenv")
            .arg("TMPDIR")
            .arg("/tmp")
            .arg("--")
            .arg("/limit-exec")
            .arg(limits.address_space.to_string())
            .arg(limits.processes.to_string())
            .arg(limits.cpu_seconds.to_string())
            .arg(limits.open_files.to_string())
            .arg(limits.file_size.to_string())
            .arg("--");
        for arg in program {
            cmd.arg(arg);
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|err| format!("spawn jail: {err}"))?;
        let stdout = child.stdout.take().expect("stdout pipe");
        let stderr = child.stderr.take().expect("stderr pipe");
        let stdout_thread = std::thread::spawn(move || read_capped(stdout, OUTPUT_CAP));
        let stderr_thread = std::thread::spawn(move || read_capped(stderr, OUTPUT_CAP));
        let finished = wait_child(&mut child, limits.wall + Duration::from_secs(2));
        let (stdout, stdout_cut) = stdout_thread.join().unwrap_or_default();
        let (stderr, stderr_cut) = stderr_thread.join().unwrap_or_default();

        Ok(Captured {
            started: true,
            success: finished.status.is_some_and(|status| status.success()),
            timed_out: finished.killed || finished.status.is_some_and(was_timeout),
            stdout: mark_cut(stdout, stdout_cut),
            stderr: mark_cut(stderr, stderr_cut),
        })
    }

    fn mount_toolchain(&self, cmd: &mut Command) -> Result<(), String> {
        let usr = PathBuf::from("/usr");
        if !usr.is_dir() {
            return Err("the jail needs /usr for rustc and the linker".into());
        }
        cmd.arg("--ro-bind").arg(&usr).arg(&usr);
        let mut covered = vec![usr];
        if !covered_by(&self.sysroot, &covered) {
            cmd.arg("--ro-bind").arg(&self.sysroot).arg(&self.sysroot);
            covered.push(self.sysroot.clone());
        }
        if !covered_by(&self.rustc, &covered) {
            bind_file(cmd, &self.rustc);
        }
        if !covered_by(&self.linker, &covered) {
            bind_file(cmd, &self.linker);
        }
        Ok(())
    }
}

fn covered_by(path: &Path, roots: &[PathBuf]) -> bool {
    roots.iter().any(|root| path == root || path.starts_with(root))
}

fn bind_file(cmd: &mut Command, path: &Path) {
    let mut dirs = Vec::new();
    let mut parent = path.parent();
    while let Some(dir) = parent {
        if dir == Path::new("/") {
            break;
        }
        dirs.push(dir.to_path_buf());
        parent = dir.parent();
    }
    dirs.reverse();
    for dir in dirs {
        cmd.arg("--dir").arg(dir);
    }
    cmd.arg("--ro-bind").arg(path).arg(path);
}

fn mount_libraries(cmd: &mut Command, ldd: &Path, binaries: &[&Path]) -> Result<(), String> {
    let mut files = BTreeSet::new();
    for binary in binaries {
        for path in ldd_paths(ldd, binary)? {
            files.insert(path);
        }
    }
    let mut dirs = BTreeSet::new();
    for file in &files {
        let mut parent = file.parent();
        while let Some(dir) = parent {
            if dir == Path::new("/") {
                break;
            }
            dirs.insert(dir.to_path_buf());
            parent = dir.parent();
        }
    }
    for dir in &dirs {
        cmd.arg("--dir").arg(dir);
    }
    for file in &files {
        cmd.arg("--ro-bind").arg(file).arg(file);
    }
    Ok(())
}

fn ldd_paths(ldd: &Path, binary: &Path) -> Result<Vec<PathBuf>, String> {
    let output = Command::new(ldd)
        .arg(binary)
        .output()
        .map_err(|err| format!("ldd {}: {err}", binary.display()))?;
    let text = String::from_utf8_lossy(&output.stdout);
    if text.contains("not a dynamic executable") {
        return Ok(Vec::new());
    }
    if !output.status.success() && text.trim().is_empty() {
        return Err(format!(
            "ldd {}: {}",
            binary.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(paths_from_ldd(&text))
}

fn paths_from_ldd(text: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("linux-vdso") {
            continue;
        }
        let candidate = if let Some((_, rest)) = line.split_once("=>") {
            rest.trim().split_whitespace().next().unwrap_or("")
        } else {
            line.split_whitespace().next().unwrap_or("")
        };
        if candidate.starts_with('/') {
            paths.push(PathBuf::from(candidate));
        }
    }
    paths
}

struct Finished {
    status: Option<ExitStatus>,
    killed: bool,
}

fn wait_child(child: &mut std::process::Child, grace: Duration) -> Finished {
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return Finished {
                    status: Some(status),
                    killed: false,
                };
            }
            Ok(None) if started.elapsed() > grace => {
                let _ = child.kill();
                let status = child.wait().ok();
                return Finished {
                    status,
                    killed: true,
                };
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(30)),
            Err(_) => {
                return Finished {
                    status: None,
                    killed: true,
                };
            }
        }
    }
}

fn was_timeout(status: ExitStatus) -> bool {
    status.code() == Some(124) || matches!(status.signal(), Some(9 | 24))
}

fn read_capped(mut reader: impl Read, limit: usize) -> (String, bool) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 2048];
    let mut truncated = false;
    loop {
        if buf.len() >= limit {
            let mut extra = [0u8; 1];
            truncated = !matches!(reader.read(&mut extra), Ok(0));
            break;
        }
        let want = (limit - buf.len()).min(chunk.len());
        match reader.read(&mut chunk[..want]) {
            Ok(0) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(err) if err.kind() == ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }
    (String::from_utf8_lossy(&buf).into_owned(), truncated)
}

fn mark_cut(text: String, truncated: bool) -> String {
    if !truncated {
        return text;
    }
    let mut text = text;
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str("[truncated]\n");
    text
}

fn join_streams(stderr: &str, stdout: &str) -> String {
    let mut out = String::new();
    if !stderr.is_empty() {
        out.push_str(stderr);
        if !stderr.ends_with('\n') {
            out.push('\n');
        }
    }
    out.push_str(stdout);
    out
}

fn tool(name: &str) -> Result<PathBuf, String> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(format!(
        "missing `{name}` on PATH. The sandbox does not run compilers on the host without bubblewrap."
    ))
}

fn rustc_sysroot(rustc: &Path) -> Result<PathBuf, String> {
    let output = Command::new(rustc)
        .arg("--print")
        .arg("sysroot")
        .output()
        .map_err(|err| format!("rustc --print sysroot: {err}"))?;
    if !output.status.success() {
        return Err(format!(
            "rustc --print sysroot: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if path.is_empty() {
        return Err("rustc --print sysroot returned nothing".into());
    }
    Ok(PathBuf::from(path))
}

fn ensure_helper(gcc: &Path) -> Result<PathBuf, String> {
    static LOCK: Mutex<()> = Mutex::new(());
    let _guard = LOCK.lock().unwrap_or_else(|err| err.into_inner());
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("limit-exec.c");
    let out = std::env::temp_dir().join("rust-learn-site-limit-exec");
    let rebuild = match (fs::metadata(&src), fs::metadata(&out)) {
        (Ok(source), Ok(binary)) => binary.modified().ok() < source.modified().ok() || binary.len() == 0,
        _ => true,
    };
    if rebuild {
        let status = Command::new(gcc)
            .arg("-O2")
            .arg("-Wall")
            .arg("-Wextra")
            .arg("-o")
            .arg(&out)
            .arg(&src)
            .status()
            .map_err(|err| format!("gcc limit-exec: {err}"))?;
        if !status.success() {
            return Err("gcc failed to build limit-exec".into());
        }
    }
    Ok(out)
}

struct WorkDir {
    path: PathBuf,
}

impl WorkDir {
    fn create() -> Result<Self, String> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("rust-learn-{}-{n}", std::process::id()));
        fs::create_dir(&path).map_err(|err| format!("temp dir: {err}"))?;
        Ok(Self { path })
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::OnceLock;

    fn runner() -> &'static JailedRunner {
        static RUNNER: OnceLock<JailedRunner> = OnceLock::new();
        RUNNER.get_or_init(|| JailedRunner::new().expect("jail tools"))
    }

    #[test]
    fn parses_ldd_paths() {
        let text = "\tlinux-vdso.so.1 (0x1)\n\tlibc.so.6 => /usr/lib/x86_64-linux-gnu/libc.so.6 (0x2)\n\t/lib64/ld-linux-x86-64.so.2 (0x3)\n\tlibmissing.so => not found\n";
        let paths = paths_from_ldd(text);
        assert_eq!(
            paths,
            vec![
                PathBuf::from("/usr/lib/x86_64-linux-gnu/libc.so.6"),
                PathBuf::from("/lib64/ld-linux-x86-64.so.2"),
            ]
        );
    }

    #[test]
    fn runs_hello_inside_the_jail() {
        let out = runner().run("fn main() { println!(\"hello-sandbox\"); }\n");
        assert!(out.compiled, "{}", out.compiler);
        assert!(out.ran, "{}", out.stderr);
        assert!(!out.timed_out);
        assert!(out.stdout.contains("hello-sandbox"), "{}", out.stdout);
    }

    #[test]
    fn shows_compiler_errors() {
        let out = runner().run("fn main() { let x: i32 = \"no\"; }\n");
        assert!(!out.compiled);
        assert!(!out.ran);
        assert!(out.compiler.contains("error"), "{}", out.compiler);
    }

    #[test]
    fn hides_the_host_filesystem_and_network() {
        let source = r#"
            fn main() {
                println!("passwd={}", std::path::Path::new("/etc/passwd").exists());
                println!("rustc={}", std::path::Path::new("/usr/bin/rustc").exists());
                let net = std::net::TcpStream::connect_timeout(
                    &"1.1.1.1:80".parse().unwrap(),
                    std::time::Duration::from_millis(300),
                );
                println!("net={}", net.is_ok());
            }
        "#;
        let out = runner().run(source);
        assert!(out.compiled, "{}", out.compiler);
        assert!(out.stdout.contains("passwd=false"), "{}", out.stdout);
        assert!(out.stdout.contains("rustc=false"), "{}", out.stdout);
        assert!(out.stdout.contains("net=false"), "{}", out.stdout);
    }

    #[test]
    fn stops_an_infinite_loop() {
        let started = Instant::now();
        let out = runner().run("fn main() { loop {} }\n");
        assert!(out.compiled, "{}", out.compiler);
        assert!(out.timed_out, "stdout={} stderr={}", out.stdout, out.stderr);
        assert!(started.elapsed() < Duration::from_secs(8));
    }

    #[test]
    fn caps_threads() {
        let source = r#"
            fn main() {
                let mut n = 0usize;
                loop {
                    match std::thread::Builder::new().spawn(|| std::thread::park()) {
                        Ok(_) => n += 1,
                        Err(_) => {
                            println!("blocked={n}");
                            return;
                        }
                    }
                    if n > 1000 {
                        println!("unbounded");
                        return;
                    }
                }
            }
        "#;
        let out = runner().run(source);
        assert!(out.compiled, "{}", out.compiler);
        assert!(out.stdout.contains("blocked="), "{}", out.stdout);
        assert!(!out.stdout.contains("unbounded"), "{}", out.stdout);
    }
}
