//! Disposable workspaces and bounded subprocess evidence.
use crate::{plan::digest, EngineError};
use std::os::unix::process::CommandExt;
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
fn err(e: impl std::fmt::Display) -> EngineError {
    EngineError::new("WORKSPACE_ERROR", e.to_string(), 3)
}
fn ignored(name: &str) -> bool {
    matches!(name, ".git" | "target" | "node_modules" | ".rulemut")
}
pub fn snapshot(root: &Path) -> Result<BTreeMap<String, String>, EngineError> {
    snapshot_excluding(root, None)
}
pub fn snapshot_excluding(
    root: &Path,
    excluded: Option<&Path>,
) -> Result<BTreeMap<String, String>, EngineError> {
    fn visit(
        root: &Path,
        at: &Path,
        out: &mut BTreeMap<String, String>,
        excluded: Option<&Path>,
    ) -> Result<(), EngineError> {
        for entry in fs::read_dir(at).map_err(err)? {
            let entry = entry.map_err(err)?;
            let path = entry.path();
            if excluded.is_some_and(|e| path.starts_with(e))
                || ignored(&entry.file_name().to_string_lossy())
            {
                continue;
            }
            let ty = entry.file_type().map_err(err)?;
            if ty.is_symlink() {
                return Err(err("Project symlinks are unsupported"));
            }
            if ty.is_dir() {
                visit(root, &path, out, excluded)?
            } else if ty.is_file() {
                out.insert(
                    path.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                    digest(&fs::read(&path).map_err(err)?),
                );
            } else {
                return Err(err("Unsupported special file"));
            }
        }
        Ok(())
    }
    let mut out = BTreeMap::new();
    visit(root, root, &mut out, excluded)?;
    Ok(out)
}
pub fn isolated_execution(root: &Path) -> Result<tempfile::TempDir, EngineError> {
    isolated_copy(root, None, true)
}
pub fn isolated(root: &Path) -> Result<tempfile::TempDir, EngineError> {
    isolated_excluding(root, None)
}
pub fn isolated_excluding(
    root: &Path,
    excluded: Option<&Path>,
) -> Result<tempfile::TempDir, EngineError> {
    isolated_copy(root, excluded, false)
}
fn isolated_copy(
    root: &Path,
    excluded: Option<&Path>,
    prepared: bool,
) -> Result<tempfile::TempDir, EngineError> {
    fn copy(
        from: &Path,
        to: &Path,
        base: &Path,
        excluded: Option<&Path>,
        prepared: bool,
    ) -> Result<(), EngineError> {
        fs::create_dir_all(to).map_err(err)?;
        for entry in fs::read_dir(from).map_err(err)? {
            let entry = entry.map_err(err)?;
            if excluded.is_some_and(|e| entry.path().starts_with(e)) {
                continue;
            }
            let name = entry.file_name();
            if matches!(name.to_str(), Some(".git" | ".rulemut")) || (!prepared && name == "target")
            {
                continue;
            }
            let src = entry.path();
            let dst = to.join(name);
            let ty = entry.file_type().map_err(err)?;
            if ty.is_symlink() {
                let resolved = src.canonicalize().map_err(err)?;
                if !resolved.starts_with(base) {
                    return Err(err("Symlink escapes project"));
                }
                if resolved.is_dir() {
                    return Err(err("Directory symlinks unsupported"));
                }
                fs::copy(resolved, dst).map_err(err)?;
            } else if ty.is_dir() {
                copy(&src, &dst, base, excluded, prepared)?
            } else if ty.is_file() {
                fs::copy(src, dst).map_err(err)?;
            } else {
                return Err(err("Unsupported special file"));
            }
        }
        Ok(())
    }
    let temp = tempfile::tempdir().map_err(err)?;
    let base = root.canonicalize().map_err(err)?;
    copy(root, temp.path(), &base, excluded, prepared)?;
    Ok(temp)
}
#[derive(Debug, serde::Serialize)]
pub struct ProcessResult {
    pub duration_ms: u128,
    pub status: Option<i32>,
    pub timed_out: bool,
    pub stdout: String,
    pub stderr: String,
}
pub fn execute(
    root: &Path,
    program: &str,
    args: &[&str],
    seconds: u64,
) -> Result<ProcessResult, EngineError> {
    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    unsafe {
        command.pre_exec(|| {
            if libc::setpgid(0, 0) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = command.spawn().map_err(err)?;
    let pid = child.id() as i32;
    fn drain(mut stream: impl Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> {
        std::thread::spawn(move || {
            let mut kept = Vec::new();
            let mut buf = [0u8; 8192];
            loop {
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        kept.extend_from_slice(&buf[..n]);
                        if kept.len() > 16384 {
                            kept.drain(..kept.len() - 16384);
                        }
                    }
                }
            }
            kept
        })
    }
    let stdout = drain(child.stdout.take().unwrap());
    let stderr = drain(child.stderr.take().unwrap());
    let started = Instant::now();
    let deadline = started + Duration::from_secs(seconds);
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child.try_wait().map_err(err)? {
            break status;
        }
        if Instant::now() >= deadline {
            timed_out = true;
            unsafe {
                libc::kill(-pid, libc::SIGKILL);
            }
            break child.wait().map_err(err)?;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    // Descendants must not survive a completed command or retain its pipe handles.
    unsafe {
        libc::kill(-pid, libc::SIGKILL);
    }
    Ok(ProcessResult {
        duration_ms: started.elapsed().as_millis(),
        status: status.code(),
        timed_out,
        stdout: crate::evidence::bounded_tail(
            &String::from_utf8_lossy(&stdout.join().map_err(|_| err("stdout thread failed"))?)
                .into_owned(),
        ),
        stderr: crate::evidence::bounded_tail(
            &String::from_utf8_lossy(&stderr.join().map_err(|_| err("stderr thread failed"))?)
                .into_owned(),
        ),
    })
}
