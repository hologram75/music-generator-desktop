//! OpenAI tunnel-client (v0.0.23+). One foreground process per connection.
//! https://github.com/openai/tunnel-client/blob/master/docs/configuration.md
use std::{
    env,
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use serde_json::Value;
use tokio::process::{Child, Command};

pub(super) struct Client {
    pub(super) child: Child,
    directory: tempfile::TempDir,
    probe: reqwest::Client,
}

pub(super) fn valid_id(id: &str) -> bool {
    let Some(suffix) = id.strip_prefix("tunnel_") else {
        return false;
    };
    let valid = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    };
    let token = match suffix.split_once('_') {
        Some((ns, token)) if ns.len() == 4 && valid(ns) => token,
        Some(_) => return false,
        None => suffix,
    };
    token.len() == 32 && valid(token)
}

fn executable() -> Result<PathBuf, String> {
    let path = match env::var_os("MUSIC_GENERATOR_TUNNEL_CLIENT") {
        Some(path) => Some(PathBuf::from(path)),
        // Never consult the working directory or a shell to find the program.
        None => env::split_paths(&env::var_os("PATH").unwrap_or_default())
            .filter(|dir| dir.is_absolute())
            .map(|dir| dir.join(format!("tunnel-client{}", env::consts::EXE_SUFFIX)))
            .find(|path| path.is_file()),
    };
    path.filter(|p| p.is_absolute() && p.is_file())
        .filter(|p| !cfg!(windows) || p.extension().is_some_and(|s| s.eq_ignore_ascii_case("exe")))
        .ok_or_else(|| "Install tunnel-client on PATH or set MUSIC_GENERATOR_TUNNEL_CLIENT.".into())
}

fn command(program: &Path, id: &str, key: &str, url: &str, directory: &Path) -> Command {
    let mut cmd = Command::new(program);
    // Don't inherit alternative endpoints, raw HTTP logging, config files,
    // admin keys, local MCP credentials or any command configured for stdio.
    cmd.env_clear();
    for name in [
        "SystemRoot",
        "WINDIR",
        "TMP",
        "TEMP",
        "TMPDIR",
        "HOME",
        "USERPROFILE",
    ] {
        if let Some(value) = env::var_os(name) {
            cmd.env(name, value);
        }
    }
    cmd.arg("run")
        .current_dir(directory)
        .env("CONTROL_PLANE_TUNNEL_ID", id)
        .env("CONTROL_PLANE_API_KEY", key)
        .env("CONTROL_PLANE_POLL_CHANNELS", "main")
        .env("MCP_SERVER_URL", url)
        .env("MCP_OAUTH_DISCOVERY", "disabled")
        .env("LOG_LEVEL", "error")
        .env("LOG_FORMAT", "json")
        .env("HEALTH_LISTEN_ADDR", "127.0.0.1:0")
        .env("HEALTH_URL_FILE", directory.join("health.url"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    cmd
}

pub(super) fn spawn(id: &str, key: &str, url: &str) -> Result<Client, String> {
    if !valid_id(id) || key.is_empty() || !key.bytes().all(|b| b.is_ascii_graphic() && b != b':') {
        return Err("Invalid tunnel ID or runtime key.".into());
    }
    spawn_with(id, key, url, |_| {})
}

pub(super) fn spawn_with(
    id: &str,
    key: &str,
    url: &str,
    configure: impl FnOnce(&mut Command),
) -> Result<Client, String> {
    let program = executable()?;
    let directory = tempfile::tempdir().map_err(|_| "Cannot create tunnel working directory.")?;
    let probe = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(2))
        .build()
        .map_err(|_| "Cannot set up tunnel health check.")?;
    let mut cmd = command(&program, id, key, url, directory.path());
    configure(&mut cmd);
    let child = cmd
        .spawn()
        .map_err(|_| "Cannot start tunnel-client. Check executable permissions.")?;
    Ok(Client {
        child,
        directory,
        probe,
    })
}

fn health_port(base: &str) -> Option<u16> {
    base.trim()
        .trim_end_matches('/')
        .strip_prefix("http://127.0.0.1:")?
        .parse::<u16>()
        .ok()
        .filter(|p| *p != 0)
}

// /readyz alone can return 200 even when the runtime key is invalid.
fn connected(snapshot: &Value) -> bool {
    let poll = &snapshot["components"]["control-plane"]["details"];
    snapshot["schema_version"] == 1
        && snapshot["ready"] == true
        && poll["consecutive_failures"] == 0
        && poll["last_success"].is_string()
}

impl Client {
    pub(super) async fn ready(&self) -> bool {
        let Ok(base) = tokio::fs::read_to_string(self.directory.path().join("health.url")).await
        else {
            return false;
        };
        let Some(port) = health_port(&base) else {
            return false;
        };
        let Ok(response) = self
            .probe
            .get(format!("http://127.0.0.1:{port}/health?details=true"))
            .send()
            .await
        else {
            return false;
        };
        response.status() == reqwest::StatusCode::OK
            && response.json::<Value>().await.is_ok_and(|s| connected(&s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn checks_full_service_ids() {
        let token = "z123456789abcdef0123456789abcdef";
        assert!(valid_id(&format!("tunnel_{token}")));
        assert!(valid_id(&format!("tunnel_ab12_{token}")));
        assert!(!valid_id(&format!("tunnel_a_{token}")));
        assert!(!valid_id(&format!("tunnel_{token}?")));
        assert!(!valid_id(&format!("tunnel_{}", token.to_uppercase())));
        assert!(!valid_id("tunnel_"));
    }

    #[test]
    fn launch_keeps_both_secrets_out_of_arguments() {
        let cmd = command(Path::new("client"), "id", "secret", "url", Path::new("tmp"));
        let child = cmd.as_std();
        assert_eq!(child.get_args().collect::<Vec<_>>(), ["run"]);
        let env: std::collections::HashMap<_, _> = child.get_envs().collect();
        let value = |k: &str| env[std::ffi::OsStr::new(k)].unwrap().to_str().unwrap();
        assert_eq!(value("CONTROL_PLANE_API_KEY"), "secret");
        assert_eq!(value("MCP_SERVER_URL"), "url");
        assert_eq!(value("HEALTH_LISTEN_ADDR"), "127.0.0.1:0");
        assert_eq!(value("CONTROL_PLANE_POLL_CHANNELS"), "main");
    }

    #[test]
    fn only_connects_to_local_health_listener() {
        assert_eq!(health_port("http://127.0.0.1:1234/\n"), Some(1234));
        for url in [
            "http://localhost:1234",
            "http://127.0.0.1:1234@host",
            "http://127.0.0.1:0",
        ] {
            assert_eq!(health_port(url), None);
        }
    }

    #[test]
    fn requires_successful_poll_and_readiness() {
        let mut health = json!({"schema_version": 1, "ready": true});
        assert!(!connected(&health));
        health["components"]["control-plane"]["details"] = json!({
            "last_success": "2026-09-10T20:55:46Z", "consecutive_failures": 0
        });
        assert!(connected(&health));
        health["components"]["control-plane"]["details"]["consecutive_failures"] = json!(1);
        assert!(!connected(&health));
    }
}
