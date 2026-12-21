import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { useI18n } from "./i18n";
import { setTheme } from "../desktop-theme";
import { updateCyberSettings, type CyberSettings } from "../cybertek/settings";
import { MasterPreview } from "../mastering/MasterPreview";
import type { MasterOptions } from "../mastering/types";
import { Dialog } from "./ui";

type PreviewRequest = { id: string; options: MasterOptions };

export function McpStudioControls() {
  const { t } = useI18n();
  const [preview, setPreview] = useState<PreviewRequest>();
  useEffect(() => {
    let active = true;
    const registrations = [
      listen<Partial<CyberSettings>>("mcp-cybertek", ({ payload }) => {
        if (!active) return;
        updateCyberSettings(payload);
        setTheme("cybertek");
      }),
      listen<PreviewRequest>("mcp-master-preview", ({ payload }) => {
        if (active) setPreview(payload);
      }),
    ];
    const cleanups = registrations.map(registration => registration.catch(error => {
      console.error(error);
    }));
    return () => {
      active = false;
      for (const cleanup of cleanups) void cleanup.then(off => off?.());
    };
  }, []);
  if (!preview) return null;
  return <Dialog open title={t("master_preview")} onClose={() => setPreview(undefined)} className="master-dialog">
    <h2>{t("master_preview")}</h2>
    <MasterPreview key={preview.id} song={preview.id} options={preview.options} disabled={false} />
    <button type="button" className="sek" onClick={() => setPreview(undefined)}>{t("desktop_close")}</button>
  </Dialog>;
}
