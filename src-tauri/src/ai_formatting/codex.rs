//! AI clean-up with the user's own Codex plan. Runs the `codex` program they installed and signed
//! in to themselves; this app never sees the account.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

pub const PROVIDER_ID: &str = "codex";

const TIME_LIMIT: Duration = Duration::from_secs(60);

/// Applications started from a desktop do not get the PATH of the terminal, so look in the usual
/// places as well.
fn folders() -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if let Some(home) = dirs::home_dir() {
        folders.extend(
            [".local/bin", ".npm-global/bin", ".volta/bin", ".bun/bin", ".cargo/bin", "bin", "AppData/Roaming/npm", ".local/share/pnpm", "Library/pnpm"]
                .iter()
                .map(|f| home.join(f)),
        );
        if let Ok(versions) = std::fs::read_dir(home.join(".nvm/versions/node")) {
            let mut versions: Vec<PathBuf> = versions.flatten().map(|v| v.path().join("bin")).collect();
            versions.sort();
            folders.extend(versions.into_iter().rev());
        }
    }
    if cfg!(unix) {
        folders.extend(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"].map(PathBuf::from));
    }
    folders
}

pub fn find() -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) { &["codex.exe", "codex.cmd"] } else { &["codex"] };
    folders().iter().flat_map(|f| names.iter().map(move |n| f.join(n))).find(|p| p.is_file())
}

fn command(program: &Path) -> Command {
    let mut command = Command::new(program);
    // The npm version is a script that needs the `node` next to it.
    if let Ok(path) = std::env::join_paths(folders()) {
        command.env("PATH", path);
    }
    #[cfg(windows)]
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    command.kill_on_drop(true);
    command
}

/// Check that the program is there and signed in.
pub async fn test() -> Result<String, String> {
    let program = find().ok_or_else(missing)?;
    let status = command(&program)
        .args(["login", "status"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    match tokio::time::timeout(Duration::from_secs(20), status).await {
        Ok(Ok(status)) if status.success() => Ok("Codex is installed and signed in.".to_string()),
        Ok(Ok(_)) => Err("Codex is installed but not signed in. Run \"codex login\" in a terminal.".to_string()),
        Ok(Err(e)) => Err(format!("Codex could not start: {e}")),
        Err(_) => Err("Codex does not respond.".to_string()),
    }
}

fn missing() -> String {
    "Codex is not installed on this computer.".to_string()
}

pub async fn format(system_prompt: &str, text: &str, model: &str) -> Result<String, String> {
    format_with(&find().ok_or_else(missing)?, system_prompt, text, model).await
}

async fn format_with(program: &Path, system_prompt: &str, text: &str, model: &str) -> Result<String, String> {
    // An empty folder of its own: nothing of the user's is there to be read.
    let folder = std::env::temp_dir().join(format!("whisprtypr-codex-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&folder).map_err(|e| format!("Codex could not start: {e}"))?;
    let result = tokio::time::timeout(TIME_LIMIT + Duration::from_millis(text.len().min(180_000) as u64), run(program, &folder, system_prompt, text, model))
        .await
        .unwrap_or_else(|_| Err("Codex took too long.".to_string()));
    let _ = std::fs::remove_dir_all(&folder);
    result
}

async fn run(program: &Path, folder: &Path, system_prompt: &str, text: &str, model: &str) -> Result<String, String> {
    let answer = folder.join("answer.txt");
    let mut command = command(program);
    command
        .current_dir(folder)
        .args(["exec", "--skip-git-repo-check", "--sandbox", "read-only", "--ephemeral", "--color", "never"])
        .args(["-c", "model_reasoning_effort=\"low\"", "-o"])
        .arg(&answer);
    if !model.trim().is_empty() {
        command.args(["--model", model.trim()]);
    }
    // The text goes in through stdin, so that it is never part of a command line.
    let mut child = command
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Codex could not start: {e}"))?;
    let prompt = format!("{system_prompt}\n\nUse no tools and run no commands. The text:\n\n{text}");
    if let Some(mut stdin) = child.stdin.take() {
        // A program that gives up early closes the pipe; its message says more than this error.
        let _ = stdin.write_all(prompt.as_bytes()).await;
    }
    let output = child.wait_with_output().await.map_err(|e| format!("Codex stopped: {e}"))?;
    if !output.status.success() {
        let errors = String::from_utf8_lossy(&output.stderr);
        if errors.contains("Not logged in") || errors.contains("codex login") {
            return Err("Codex is not signed in. Run \"codex login\" in a terminal.".to_string());
        }
        let last = errors.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("no reason given");
        return Err(format!("Codex stopped: {}", last.trim()));
    }
    let text = std::fs::read_to_string(&answer).unwrap_or_default();
    super::formatting::finished_text(Some(&text), false)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// A stand-in for codex that follows `script`.
    fn program(dir: &Path, script: &str) -> PathBuf {
        let path = dir.join("codex");
        std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[tokio::test]
    async fn the_answer_comes_back_and_the_text_goes_through_stdin() {
        let dir = tempfile::tempdir().unwrap();
        // Puts the last line of stdin in the file named after -o.
        let codex = program(
            dir.path(),
            r#"case "$*" in *secret*) exit 9;; esac
while [ $# -gt 0 ]; do [ "$1" = -o ] && out="$2"; shift; done
tail -n 1 > "$out""#,
        );
        assert_eq!(format_with(&codex, "Tidy.", "secret words", "").await.unwrap(), "secret words");
    }

    #[tokio::test]
    async fn problems_are_explained() {
        let dir = tempfile::tempdir().unwrap();
        let codex = program(dir.path(), "echo 'Error: Not logged in. Run `codex login`' >&2; exit 1");
        assert!(format_with(&codex, "", "a", "").await.unwrap_err().contains("not signed in"));
        let codex = program(dir.path(), "exit 0");
        assert!(format_with(&codex, "", "a", "").await.unwrap_err().contains("empty"));
    }
}
