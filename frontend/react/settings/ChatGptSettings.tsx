import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useEffect, useRef, useState } from "react";
import { Switch } from "../../Switch";
import { useI18n } from "../i18n";

const guide = "https://developers.openai.com/api/docs/guides/secure-mcp-tunnels";
const tools = ["get_context", "list_models", "list_songs", "get_song", "generate_music", "update_song", "cancel_job",
  "set_cybertek", "propose_master", "preview_master", "master_song", "rerender_song", "select_song_version", "remove_master", "suggest_music_from_images"];
type Config = { enabled: boolean; autoStart: boolean; reconnect: boolean; tunnelId: string; tools: string[] };
type Status = {
  config: Config; hasKey: boolean; phase: "off" | "starting" | "running" | "retrying" | "error";
  error: string | null; lastRequest: number | null; events: string[];
};
type Action = "chat_save" | "chat_test" | "chat_disconnect" | "chat_forget";

export function ChatGptSettings({ onBusyChange }: { onBusyChange: (busy: boolean) => void }) {
  const { t, language } = useI18n();
  const [status, setStatus] = useState<Status>();
  const [draft, setDraft] = useState<Config>();
  const [key, setKey] = useState("");
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const revision = useRef(0);
  const pending = useRef(false);

  useEffect(() => {
    let timer: ReturnType<typeof setTimeout>;
    let active = true;
    async function refresh() {
      const current = revision.current;
      if (!pending.current) {
        try {
          const value = await invoke<Status>("chat_status");
          if (active && current === revision.current) { setStatus(value); setFailed(false); }
        } catch {
          if (active && current === revision.current) setFailed(true);
        }
      }
      if (active) timer = setTimeout(refresh, 3000);
    }
    void refresh();
    return () => { active = false; clearTimeout(timer); };
  }, []);

  const config = draft ?? status?.config;
  function edit(changes: Partial<Config>) {
    if (config) setDraft({ ...config, ...changes });
    setError(""); setNotice("");
  }
  async function run(action: Action) {
    if (!config || pending.current) return;
    revision.current++;
    pending.current = true;
    setBusy(true); onBusyChange(true); setError(""); setNotice("");
    try {
      const result = action === "chat_save"
        ? await invoke<Status>(action, { config, key: key.trim() })
        : await invoke<Status>(action);
      setStatus(result); setFailed(false);
      if (action === "chat_test") setNotice("chat_tested");
      else { setDraft(undefined); setKey(""); }
    } catch (reason) {
      const message = reason instanceof Error ? reason.message : String(reason);
      setError(key.trim() && message.includes(key.trim()) ? t("mcp_save_failed") : message);
    } finally {
      pending.current = false;
      setBusy(false); onBusyChange(false);
    }
  }

  const phase = status?.phase;
  const phaseLabel = phase === "off" ? "mcp_off" : phase === "error" ? "error" : phase ? `chat_${phase}` : "desktop_checking";
  const validId = /^tunnel_(?:[a-z0-9]{4}_)?[a-z0-9]{32}$/.test(config?.tunnelId ?? "");
  const reuse = status?.hasKey && config?.tunnelId === status.config.tunnelId;
  return <section className="mcp-settings chat-settings" aria-labelledby="chatHeading" aria-busy={busy}>
    <div className="mcp-heading"><h3 id="chatHeading">ChatGPT · Secure MCP Tunnel</h3>
      <span role="status" className={phase === "running" && !failed ? "mcp-status is-running" : "mcp-status"}>
        {t(failed ? "mcp_failed" : phaseLabel)}
      </span>
    </div>
    <p className="small">{t("chat_privacy")}</p>
    {failed && <p className="small err" role="alert">{t("mcp_load_failed")}</p>}
    {status && config && <>
      {status.lastRequest != null && <p className="small">{t("chat_last")} · {new Date(status.lastRequest * 1000).toLocaleString(language)}</p>}
      {status.error && <p className="small err" role="alert">{status.error}</p>}
      <details>
        <summary>{t("chat_setup")}</summary>
        <ol className="small"><li>{t("chat_install")}</li><li>{t("chat_scan")}</li></ol>
        <button type="button" className="sek" onClick={() => void openUrl(guide).catch(() => setError(guide))}>{t("chat_guide")}</button>
      </details>
      <fieldset disabled={busy}>
        <Switch className="check-row" label={t("chat_enable")} checked={config.enabled} onChange={event => edit({ enabled: event.target.checked })} />
        <label className="field"><span className="lbl">{t("chat_tunnel_id")}</span>
          <input value={config.tunnelId} onChange={event => edit({ tunnelId: event.target.value.trim() })}
            aria-invalid={!!config.tunnelId && !validId} autoComplete="off" spellCheck={false} placeholder="tunnel_…" />
        </label>
        <label className="field"><span className="lbl">{t("chat_key")}</span>
          <input type="password" autoComplete="new-password" spellCheck={false} value={key}
            placeholder={reuse ? t("chat_reuse") : ""} onChange={event => { edit({}); setKey(event.target.value); }} />
        </label>
        <Switch className="check-row" label={t("chat_auto")} checked={config.autoStart} onChange={event => edit({ autoStart: event.target.checked })} />
        <Switch className="check-row" label={t("chat_reconnect")} checked={config.reconnect} onChange={event => edit({ reconnect: event.target.checked })} />
        <fieldset className="chat-permissions"><legend>{t("chat_permissions")}</legend>
          {tools.map(tool => <Switch key={tool} className="check-row" label={t(`chat_${tool}`)} checked={config.tools.includes(tool)}
            onChange={event => edit({ tools: event.target.checked ? [...config.tools, tool] : config.tools.filter(value => value !== tool) })} />)}
        </fieldset>
        <div className="mcp-actions">
          <button type="button" className="aktion" disabled={failed || (config.enabled && (!validId || (!key.trim() && !reuse)))}
            onClick={() => void run("chat_save")}>{t("chat_apply")}</button>
          {status.config.enabled && <button type="button" className="sek" onClick={() => void run("chat_disconnect")}>{t("chat_stop")}</button>}
          {phase === "running" && <button type="button" className="sek" onClick={() => void run("chat_test")}>{t("chat_test")}</button>}
          {validId && <button type="button" className="sek" onClick={async () => {
            try { await navigator.clipboard.writeText(config.tunnelId); setNotice("chat_copied"); }
            catch { setError(t("error")); }
          }}>{t("chat_copy")}</button>}
          {status.hasKey && !status.config.enabled && <button type="button" className="sek" onClick={() => void run("chat_forget")}>{t("chat_forget")}</button>}
        </div>
      </fieldset>
      {draft && <p className="small">{t("settings_unsaved")}</p>}
      {error && <p role="alert" className="small err">{error}</p>}
      {notice && <p role="status" className="small">{t(notice)}</p>}
      {status.events.length > 0 && <details>
        <summary>{t("chat_activity")}</summary>
        <code>{status.events.join("\n")}</code>
      </details>}
    </>}
  </section>;
}
