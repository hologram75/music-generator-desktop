//! Private ChatGPT transport. Never forward the desktop's unrestricted MCP bearer.
use super::{chat_client, chat_policy};
use crate::state::AppState;
use axum::{
    extract::DefaultBodyLimit,
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    routing::post,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::{AppHandle, Manager, Runtime};
use tokio_util::sync::CancellationToken;

type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Config {
    enabled: bool,
    auto_start: bool,
    reconnect: bool,
    tunnel_id: String,
    tools: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: false,
            auto_start: false,
            reconnect: true,
            tunnel_id: String::new(),
            tools: ["get_context", "list_models", "list_songs", "get_song"]
                .map(String::from)
                .into(),
        }
    }
}

impl Config {
    fn validate(&self) -> Result<()> {
        if (self.enabled || !self.tunnel_id.is_empty()) && !chat_client::valid_id(&self.tunnel_id) {
            return Err("Invalid tunnel ID".into());
        }
        if self.tools.len() > chat_policy::TOOLS.len()
            || self.tools.iter().enumerate().any(|(i, name)| {
                !chat_policy::TOOLS.contains(&name.as_str()) || self.tools[..i].contains(name)
            })
        {
            return Err("Invalid tool permissions".into());
        }
        Ok(())
    }
}

#[derive(Default, Deserialize, Serialize, Clone)]
struct Preferences {
    config: Config,
    has_key: bool,
}

#[derive(Default, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Live {
    phase: &'static str,
    error: Option<String>,
    last_request: Option<i64>,
    events: Vec<String>,
    #[serde(skip)]
    url: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    config: Config,
    has_key: bool,
    #[serde(flatten)]
    live: Live,
}

struct Session {
    prefs: Preferences,
    live: Arc<Mutex<Live>>,
    cancel: CancellationToken,
    finished: Option<std::sync::mpsc::Receiver<()>>,
}

impl Session {
    fn status(&self) -> Status {
        Status {
            config: self.prefs.config.clone(),
            has_key: self.prefs.has_key,
            live: self.live.lock().unwrap().clone(),
        }
    }
    fn reset(&mut self, shutdown: &CancellationToken) {
        self.cancel.cancel();
        self.cancel = shutdown.child_token();
        self.live = Arc::new(Mutex::new(Live {
            phase: "off",
            ..Default::default()
        }));
    }
    fn launch<R: Runtime>(&mut self, state: Arc<AppState>, app: AppHandle<R>, account: String) {
        let config = self.prefs.config.clone();
        let live = self.live.clone();
        let cancel = self.cancel.clone();
        live.lock().unwrap().phase = "starting";
        let (done, finished) = std::sync::mpsc::channel::<()>();
        self.finished = Some(finished);
        tauri::async_runtime::spawn(async move {
            let _until_client_dropped = done;
            let result = tokio::select! {
                biased;
                _=cancel.cancelled()=>return,
                result=serve(config,state,app,account,live.clone(),cancel.clone())=>result,
            };
            cancel.cancel();
            let mut l = live.lock().unwrap();
            l.phase = "error";
            l.url = None;
            l.error = result.err();
        });
    }
}

struct Control {
    file: PathBuf,
    account: String,
    shutdown: CancellationToken,
    session: tokio::sync::Mutex<Session>,
}

const KEY_ERROR: &str =
    "Cannot access the system credential store. Unlock it and check the tunnel runtime key.";
async fn credential<T: Send + 'static>(
    account: String,
    f: impl FnOnce(keyring::Entry) -> keyring::Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(move || {
        keyring::Entry::new("Music Generator ChatGPT", &account).and_then(f)
    })
    .await
    .map_err(|_| KEY_ERROR)?
    .map_err(|_| KEY_ERROR.into())
}

pub fn start<R: Runtime>(state: Arc<AppState>, app: AppHandle<R>) {
    use sha2::{Digest, Sha256};
    let file = state.db.root.join("chatgpt-settings.json");
    let account = format!("{:x}", Sha256::digest(file.as_os_str().as_encoded_bytes()));
    let loaded = match std::fs::read(&file) {
        Ok(bytes) => serde_json::from_slice::<Preferences>(&bytes)
            .ok()
            .filter(|p| p.config.validate().is_ok()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(Preferences::default()),
        Err(_) => None,
    };
    let mut live = Live {
        phase: "off",
        ..Default::default()
    };
    if loaded.is_none() {
        live.phase = "error";
        live.error =
            Some("Cannot read ChatGPT settings. Check the file or reapply settings.".into());
    }
    let shutdown = CancellationToken::new();
    let session = Session {
        prefs: loaded.unwrap_or_default(),
        live: Arc::new(Mutex::new(live)),
        cancel: shutdown.child_token(),
        finished: None,
    };
    let control = Arc::new(Control {
        file,
        account,
        shutdown,
        session: tokio::sync::Mutex::new(session),
    });
    let mut current = control.session.try_lock().unwrap();
    if app.manage(control.clone())
        && current.prefs.config.enabled
        && current.prefs.config.auto_start
    {
        current.launch(state, app, control.account.clone());
    }
}

pub fn stop<R: Runtime>(app: &AppHandle<R>) {
    if let Some(ctrl) = app.try_state::<Arc<Control>>() {
        ctrl.shutdown.cancel();
        // Tauri may terminate the runtime as soon as the Exit handler returns.
        // Give the worker time to drop its kill-on-drop child first.
        if let Ok(mut session) = ctrl.session.try_lock() {
            if let Some(done) = session.finished.take() {
                let _ = done.recv_timeout(Duration::from_secs(2));
            }
        }
    }
}

fn control(app: &AppHandle) -> Result<Arc<Control>> {
    app.try_state::<Arc<Control>>()
        .map(|c| c.inner().clone())
        .ok_or_else(|| "ChatGPT settings not ready".into())
}

fn persist(control: &Control, prefs: &Preferences) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(prefs).map_err(|e| e.to_string())?;
    crate::paths::write_private(&control.file, &bytes)
        .map_err(|_| "Cannot save ChatGPT settings".into())
}

#[tauri::command]
pub async fn chat_status(app: AppHandle) -> Result<Status> {
    Ok(control(&app)?.session.lock().await.status())
}

#[tauri::command]
pub async fn chat_save(
    app: AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    config: Config,
    key: String,
) -> Result<Status> {
    config.validate()?;
    let ctrl = control(&app)?;
    let mut session = ctrl.session.lock().await;
    if session.prefs.has_key && session.prefs.config.tunnel_id != config.tunnel_id && key.is_empty()
    {
        return Err(
            "Enter a new runtime key or remove the previous key before changing tunnels.".into(),
        );
    }
    if !key.is_empty() {
        if !(12..=2048).contains(&key.len())
            || !key.bytes().all(|b| b.is_ascii_graphic() && b != b':')
        {
            return Err("Invalid runtime key".into());
        }
        credential(ctrl.account.clone(), move |entry| entry.set_password(&key)).await?;
        session.prefs.has_key = true;
    }
    if config.enabled && !session.prefs.has_key {
        return Err("Enter the tunnel runtime key".into());
    }
    session.reset(&ctrl.shutdown);
    let prefs = Preferences {
        config,
        has_key: session.prefs.has_key,
    };
    persist(&ctrl, &prefs)?;
    session.prefs = prefs;
    if session.prefs.config.enabled {
        session.launch(state.inner().clone(), app, ctrl.account.clone());
    }
    Ok(session.status())
}

async fn disconnect(app: AppHandle, forget: bool) -> Result<Status> {
    let ctrl = control(&app)?;
    let mut session = ctrl.session.lock().await;
    session.reset(&ctrl.shutdown);
    session.prefs.config.enabled = false;
    persist(&ctrl, &session.prefs)?;
    if forget {
        credential(ctrl.account.clone(), |entry| {
            match entry.delete_credential() {
                Err(keyring::Error::NoEntry) => Ok(()),
                other => other,
            }
        })
        .await?;
        session.prefs.has_key = false;
        persist(&ctrl, &session.prefs)?;
    }
    Ok(session.status())
}

#[tauri::command]
pub async fn chat_disconnect(app: AppHandle) -> Result<Status> {
    disconnect(app, false).await
}
#[tauri::command]
pub async fn chat_forget(app: AppHandle) -> Result<Status> {
    disconnect(app, true).await
}

#[tauri::command]
pub async fn chat_test(app: AppHandle) -> Result<Status> {
    let ctrl = control(&app)?;
    let status = ctrl.session.lock().await.status();
    let url = status
        .live
        .url
        .as_deref()
        .ok_or("Tunnel client is not running")?;
    probe(url, &status.config.tools)
        .await
        .map_err(|_| "Local MCP test failed")?;
    let result = ctrl.session.lock().await.status();
    Ok(result)
}

async fn probe(url: &str, tools: &[String]) -> Result<()> {
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(3))
        .build()
        .map_err(|_| "HTTP client")?;
    for (id, method, params) in [
        (
            1,
            "initialize",
            json!({"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"Music Generator","version":"1"}}),
        ),
        (2, "tools/list", json!({})),
    ] {
        let reply: Value = client
            .post(url)
            .header("x-music-probe", "1")
            .json(&json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}))
            .send()
            .await
            .map_err(|_| "Send")?
            .json()
            .await
            .map_err(|_| "Response")?;
        if reply["id"] != id || !reply["result"].is_object() {
            return Err("Handshake".into());
        }
        if id == 2 {
            let list = reply["result"]["tools"].as_array().ok_or("Catalog")?;
            if list.len() != tools.len()
                || !tools
                    .iter()
                    .all(|name| list.iter().any(|t| t["name"] == name.as_str()))
            {
                return Err("Permissions".into());
            }
        }
    }
    Ok(())
}

fn router<R: Runtime>(
    path: &str,
    host: String,
    tools: Vec<String>,
    state: Arc<AppState>,
    app: AppHandle<R>,
    live: Arc<Mutex<Live>>,
    cancel: CancellationToken,
) -> Router {
    Router::new()
        .route(
            path,
            post(move |headers: HeaderMap, Json(request): Json<Value>| {
                let (host, tools, state, app, live, cancel) = (
                    host.clone(),
                    tools.clone(),
                    state.clone(),
                    app.clone(),
                    live.clone(),
                    cancel.clone(),
                );
                async move {
                    if headers.contains_key(header::ORIGIN)
                        || headers.get_all(header::HOST).iter().count() != 1
                        || headers[header::HOST] != host
                    {
                        return StatusCode::FORBIDDEN.into_response();
                    }
                    if !headers.contains_key("x-music-probe")
                        && matches!(
                            request["method"].as_str(),
                            Some("tools/list" | "tools/call")
                        )
                    {
                        let mut l = live.lock().unwrap();
                        let now = chrono::Utc::now();
                        l.last_request = Some(now.timestamp());
                        let action = match request["method"].as_str() {
                            Some("tools/call") => request["params"]["name"]
                                .as_str()
                                .filter(|n| tools.iter().any(|t| t == n))
                                .unwrap_or("unknown tool"),
                            _ => "tools/list",
                        };
                        l.events
                            .insert(0, format!("{} UTC · {action}", now.format("%H:%M:%S")));
                        l.events.truncate(20);
                    }
                    tokio::select! {
                        biased;
                        _=cancel.cancelled()=>StatusCode::SERVICE_UNAVAILABLE.into_response(),
                        reply=chat_policy::handle(request,&tools,state,&app)=>match reply {
                            Some(value)=>Json(value).into_response(),
                            None=>StatusCode::ACCEPTED.into_response(),
                        }
                    }
                }
            }),
        )
        .layer(DefaultBodyLimit::max(super::transport::MAX_REQUEST_BYTES))
}

async fn serve<R: Runtime>(
    config: Config,
    state: Arc<AppState>,
    app: AppHandle<R>,
    account: String,
    live: Arc<Mutex<Live>>,
    cancel: CancellationToken,
) -> Result<()> {
    let key = credential(account, |entry| entry.get_password()).await?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|_| "Cannot start local ChatGPT listener")?;
    let host = listener
        .local_addr()
        .map_err(|_| "No local address")?
        .to_string();
    let path = format!("/{}", uuid::Uuid::new_v4().simple());
    let url = format!("http://{host}{path}");
    let routes = router(
        &path,
        host,
        config.tools.clone(),
        state,
        app,
        live.clone(),
        cancel,
    );
    tokio::select! {
        _=axum::serve(listener,routes)=>Err("Local ChatGPT listener stopped".into()),
        result=supervise(config,key,url,live)=>result,
    }
}

async fn supervise(config: Config, key: String, url: String, live: Arc<Mutex<Live>>) -> Result<()> {
    probe(&url, &config.tools)
        .await
        .map_err(|_| "Local MCP handshake failed")?;
    live.lock().unwrap().url = Some(url.clone());
    let mut delay = 2;
    loop {
        let mut client = chat_client::spawn(&config.tunnel_id, &key, &url)?;
        let mut unhealthy = tokio::time::Instant::now();
        loop {
            tokio::select! {
                result=client.child.wait()=>{result.map_err(|_|"Cannot monitor tunnel client")?; break;}
                _=tokio::time::sleep(Duration::from_secs(3))=>{}
            }
            if client.ready().await {
                delay = 2;
                unhealthy = tokio::time::Instant::now();
                let mut l = live.lock().unwrap();
                l.phase = "running";
                l.error = None;
            } else {
                let mut l = live.lock().unwrap();
                if l.phase == "running" {
                    l.phase = "retrying";
                }
                if unhealthy.elapsed() > Duration::from_secs(120) {
                    break;
                }
            }
        }
        drop(client);
        let reason="Tunnel stopped or unavailable. Check client version, network, tunnel ID and runtime key.";
        if !config.reconnect {
            return Err(reason.into());
        }
        {
            let mut l = live.lock().unwrap();
            l.phase = "retrying";
            l.error = Some(reason.into());
            l.last_request = None;
        }
        tokio::time::sleep(Duration::from_secs(delay)).await;
        delay = (delay * 2).min(60);
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::db::Database;
    #[test]
    fn disabled_read_only_defaults_and_unknown_permissions_fail_closed() {
        let mut config = Config::default();
        assert!(!config.enabled && !config.auto_start);
        assert!(!config.tools.iter().any(|name| name == "generate_music"));
        config.validate().unwrap();
        config.enabled = true;
        assert!(config.validate().is_err());
        config.tunnel_id = format!("tunnel_{}", "a".repeat(32));
        config.validate().unwrap();
        config.tools.push("delete_song".into());
        assert!(config.validate().is_err());
    }

    #[tokio::test]
    async fn loopback_permissions_privacy_and_revocation() {
        let root = tempfile::tempdir().unwrap();
        let app = tauri::test::mock_app();
        let state = Arc::new(AppState::new(
            Database::open(root.path()).unwrap(),
            root.path().join("resources"),
        ));
        start(state.clone(), app.handle().clone());
        let ctrl = app.state::<Arc<Control>>();
        let mut session = ctrl.session.lock().await;
        assert_eq!(session.status().live.phase, "off");
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let host = listener.local_addr().unwrap().to_string();
        let url = format!("http://{host}/secret");
        let tools = vec!["get_context".to_string()];
        session.live.lock().unwrap().url = Some(url.clone());
        let routes = router(
            "/secret",
            host,
            tools.clone(),
            state,
            app.handle().clone(),
            session.live.clone(),
            session.cancel.clone(),
        );
        let task = tokio::spawn(async move { axum::serve(listener, routes).await.unwrap() });
        probe(&url, &tools).await.unwrap();
        assert!(session.status().live.last_request.is_none());
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let request = || {
            client.post(&url).json(&json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_context","arguments":{"sections":["queue"]}}}))
        };
        assert_eq!(
            request()
                .header("Origin", "https://example.com")
                .send()
                .await
                .unwrap()
                .status(),
            403
        );
        assert_eq!(
            request()
                .header("Host", "example.com")
                .send()
                .await
                .unwrap()
                .status(),
            403
        );
        assert_eq!(
            client
                .post(url.replace("secret", "guess"))
                .json(&json!({}))
                .send()
                .await
                .unwrap()
                .status(),
            404
        );
        let reply = request()
            .send()
            .await
            .unwrap()
            .json::<Value>()
            .await
            .unwrap();
        assert_eq!(
            reply["result"]["structuredContent"]["queue"]["queued"], 0,
            "{reply}"
        );
        let snapshot = serde_json::to_string(&session.status()).unwrap();
        assert!(snapshot.contains("get_context") && !snapshot.contains("secret"));
        assert_eq!(session.status().live.events.len(), 1);
        session.reset(&ctrl.shutdown);
        assert_eq!(request().send().await.unwrap().status(), 503);
        task.abort();
    }

    /// Uses an installed official tunnel-client and a local stand-in for OpenAI.
    #[tokio::test]
    #[ignore = "requires tunnel-client v0.0.23+ on PATH or MUSIC_GENERATOR_TUNNEL_CLIENT"]
    async fn official_client_round_trip() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let root = tempfile::tempdir().unwrap();
        let app = tauri::test::mock_app();
        let state = Arc::new(AppState::new(
            Database::open(root.path()).unwrap(),
            root.path().join("resources"),
        ));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let host = listener.local_addr().unwrap().to_string();
        let url = format!("http://{host}/private");
        let routes = router(
            "/private",
            host,
            vec!["get_context".into()],
            state,
            app.handle().clone(),
            Arc::default(),
            CancellationToken::new(),
        );
        let local = tokio::spawn(async move { axum::serve(listener, routes).await.unwrap() });

        let control = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", control.local_addr().unwrap());
        let (tx, mut rx) = tokio::sync::mpsc::channel(8);
        let count = Arc::new(AtomicUsize::new(0));
        let mock=Router::new().fallback(axum::routing::get(move |uri:axum::http::Uri|{
            let count=count.clone();
            async move {
                tokio::time::sleep(Duration::from_millis(100)).await;
                if !uri.path().ends_with("/poll"){return StatusCode::NO_CONTENT.into_response();}
                let id=count.fetch_add(1,Ordering::Relaxed);
                let (method,params)=match id {
                    0=>("tools/list",json!({})),
                    1=>("tools/call",json!({"name":"get_context","arguments":{"sections":["queue"]}})),
                    _=>return StatusCode::NO_CONTENT.into_response()
                };
                Json(json!({"commands":[{"request_id":method,"shard_token":"test","command_type":"jsonrpc","channel":"main","created_at":chrono::Utc::now().to_rfc3339(),"jsonrpc":{"jsonrpc":"2.0","id":id+1,"method":method,"params":params}}]})).into_response()
            }
        }).post(move |Json(reply):Json<Value>|{
            let tx=tx.clone();
            async move{let _=tx.send(reply).await;StatusCode::OK}
        }));
        let remote = tokio::spawn(async move { axum::serve(control, mock).await.unwrap() });
        let mut client = chat_client::spawn_with(
            &format!("tunnel_{}", "a".repeat(32)),
            "dummy-local-key",
            &url,
            |cmd| {
                cmd.env("CONTROL_PLANE_BASE_URL", base);
            },
        )
        .unwrap();
        tokio::time::timeout(Duration::from_secs(12), async {
            for _ in 0..2 {
                let response = rx.recv().await.unwrap();
                assert_eq!(response["resp_code"], 200, "{response}");
                let result = &response["resp_json"]["result"];
                match response["request_id"].as_str() {
                    Some("tools/list") => assert_eq!(result["tools"][0]["name"], "get_context"),
                    Some("tools/call") => assert_eq!(
                        result["structuredContent"]["queue"]["queued"], 0,
                        "{response}"
                    ),
                    _ => panic!("Unexpected reply {response}"),
                }
            }
            while !client.ready().await {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        })
        .await
        .unwrap();
        client.child.kill().await.unwrap();
        local.abort();
        remote.abort();
    }
}
