import { useEffect, useRef, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { backend } from "../backend";
import { updateCyberSettings, type CyberSettings } from "../cybertek/settings";
import { setTheme } from "../desktop-theme";
import type { LiveInsert } from "../mastering/effect/useLiveInsert";
import { MasterPreview } from "../mastering/MasterPreview";
import type { PreviewOutput } from "../mastering/output-level";
import type { MasterOptions } from "../mastering/types";
import { useI18n } from "./i18n";
import { Dialog, ErrorState } from "./ui";

type PreviewRequest = { id: string; options: MasterOptions };

/** Only listening happens here: without a deck nothing is monitored live and no effect is loaded. */
const NO_INSERT: LiveInsert = {
  enabled: false, available: false, live: false, editor: false, late: false, error: null, route: undefined, loading: false,
  async toggle() {}, activate() {}, windowAction() {}, snapshot: async () => undefined,
};
const NO_PEAKS = () => {};

export function McpStudioControls() {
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
  return preview && <McpMasterPreview key={preview.id} request={preview} onClose={() => setPreview(undefined)} />;
}

/**
 * The A/B comparison an agent asked for. The request names the song and its options, the user starts the passage
 * locally, and no master is saved.
 */
function McpMasterPreview({ request, onClose }: { request: PreviewRequest; onClose: () => void }) {
  const { t } = useI18n(), output = useRef<PreviewOutput>(null);
  const song = useQuery({ queryKey: ["mcp-preview-song", request.id], queryFn: () => backend.song(request.id), retry: false });
  // As in the mastering dialog, separated tracks are heard once their proposal has arrived.
  const proposal = useQuery({
    queryKey: ["mcp-preview-proposal", request.id, request.options],
    queryFn: () => backend.proposeMaster(request.id, request.options), enabled: song.isSuccess && request.options.tracks, retry: false,
  });
  const ready = song.isSuccess && (!request.options.tracks || proposal.isSuccess);
  return <Dialog open title={t("master_preview")} onClose={onClose} className="master-dialog">
    <h2>{t("master_preview")}</h2>
    {song.isSuccess && <MasterPreview song={song.data} options={request.options} disabled={!ready} deck={null}
      separable={false} proposal={proposal.data ?? undefined} measuring={!ready}
      insert={NO_INSERT} onPeaks={NO_PEAKS} output={output} />}
    {proposal.isSuccess && proposal.data === null && <p className="small">{t("master_treatment_waiting")}</p>}
    {song.error && <ErrorState error={song.error} retry={() => void song.refetch()} />}
    {proposal.error && <ErrorState error={proposal.error} retry={() => void proposal.refetch()} />}
    <button type="button" className="sek" onClick={onClose}>{t("desktop_close")}</button>
  </Dialog>;
}
