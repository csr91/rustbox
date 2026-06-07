use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

const TIMEOUT_SECS: u64 = 30;

pub struct RunResult {
    pub stdout: String,
    pub stderr: String,
    pub success: bool,
}

pub fn run_snippet(code: &str, deps: &str) -> Result<RunResult, String> {
    let tmp_dir = build_temp_project(code, deps)?;
    let result = execute(&tmp_dir);
    let _ = fs::remove_dir_all(&tmp_dir);
    result
}

fn build_temp_project(code: &str, deps: &str) -> Result<PathBuf, String> {
    let tmp = std::env::temp_dir().join(format!("rustbox_{}", std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()));

    fs::create_dir_all(tmp.join("src")).map_err(|e| e.to_string())?;

    let cargo_toml = build_cargo_toml(deps);
    fs::write(tmp.join("Cargo.toml"), cargo_toml).map_err(|e| e.to_string())?;
    fs::write(tmp.join("src").join("main.rs"), code).map_err(|e| e.to_string())?;

    Ok(tmp)
}

fn build_cargo_toml(deps: &str) -> String {
    let mut toml = String::from(
        "[package]\nname = \"snippet\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n",
    );

    for line in deps.lines() {
        let line = line.trim();
        if !line.is_empty() && !line.starts_with('#') {
            toml.push_str(line);
            toml.push('\n');
        }
    }

    toml
}

fn execute(project_dir: &PathBuf) -> Result<RunResult, String> {
    let mut child = Command::new("cargo")
        .arg("run")
        .arg("--manifest-path")
        .arg(project_dir.join("Cargo.toml"))
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("No se pudo iniciar cargo: {}", e))?;

    let timeout = Duration::from_secs(TIMEOUT_SECS);
    let start = std::time::Instant::now();

    loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(_) => {
                let output = child.wait_with_output().map_err(|e| e.to_string())?;
                return Ok(RunResult {
                    stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
                    stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
                    success: output.status.success(),
                });
            }
            None => {
                if start.elapsed() > timeout {
                    let _ = child.kill();
                    return Ok(RunResult {
                        stdout: String::new(),
                        stderr: format!("Timeout: el programa superó {} segundos de ejecución.", TIMEOUT_SECS),
                        success: false,
                    });
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
}
