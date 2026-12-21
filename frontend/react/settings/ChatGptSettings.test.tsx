// @vitest-environment happy-dom
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang, t } from "../../i18n.js";
import { LANGS } from "../../locales";
import { chatGptTranslations } from "../../chatgpt-i18n";
import { ChatGptSettings } from "./ChatGptSettings";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke }));
const onBusyChange = vi.fn();
const config = { enabled: false, autoStart: false, reconnect: true, tunnelId: "", tools: ["get_context"] };
const off = { config, hasKey: false, phase: "off", events: [], lastRequest: null, error: null };
const tunnelId = "tunnel_ab12_" + "a".repeat(32);
const key = "test-runtime-key";
const running = { ...off, hasKey: true, phase: "running", config: { ...config, enabled: true, tunnelId } };
beforeEach(() => {
  vi.resetAllMocks(); setLang("en"); invoke.mockResolvedValue(off);
});
afterEach(() => { cleanup(); vi.useRealTimers(); vi.unstubAllGlobals(); });
const view = () => render(<ChatGptSettings onBusyChange={onBusyChange} />);
const button = (name: string) => screen.getByRole<HTMLButtonElement>("button", { name: t(name) });
const input = (name: string) => screen.getByLabelText<HTMLInputElement>(t(name));
const change = (name: string, value: string) => fireEvent.change(input(name), { target: { value } });

it("registers all ChatGPT labels for every language", () => {
  for (const language of Object.keys(LANGS)) {
    setLang(language);
    for (const key of Object.keys(chatGptTranslations)) expect(t(`chat_${key}`)).not.toBe(`chat_${key}`);
  }
});

it("requires a tunnel ID and key to enable and only sends changes on apply", async () => {
  view(); await screen.findByText(t("mcp_off"));
  expect(input("chat_master_song").checked).toBe(false);
  expect(input("chat_remove_master").checked).toBe(false);
  fireEvent.click(input("chat_enable")); fireEvent.click(input("chat_generate_music"));
  fireEvent.click(input("chat_master_song"));
  expect(button("chat_apply").disabled).toBe(true);
  change("chat_key", key); change("chat_tunnel_id", "tunnel_short");
  expect(input("chat_key").type).toBe("password");
  expect(button("chat_apply").disabled).toBe(true);
  change("chat_tunnel_id", tunnelId);
  expect(invoke).toHaveBeenCalledOnce();
  invoke.mockResolvedValue(running);
  fireEvent.click(button("chat_apply"));
  await screen.findByText(t("chat_running"));
  expect(invoke).toHaveBeenLastCalledWith("chat_save", { config: { ...running.config, tools: ["get_context", "generate_music", "master_song"] }, key });
  expect(input("chat_key").value).toBe("");
  expect(onBusyChange.mock.calls).toEqual([[true], [false]]);
});

it("keeps the existing key private, reports only a local test, and allows disconnect and removal", async () => {
  invoke.mockResolvedValue(running);
  const writeText = vi.fn();
  vi.stubGlobal("navigator", { clipboard: { writeText } });
  view(); await screen.findByText(t("chat_running"));
  expect(input("chat_key").value).toBe("");
  fireEvent.click(button("chat_copy"));
  await screen.findByText(t("chat_copied"));
  expect(writeText).toHaveBeenCalledWith(tunnelId);
  fireEvent.click(button("chat_test")); await screen.findByText(t("chat_tested"));
  expect(invoke).toHaveBeenLastCalledWith("chat_test");
  invoke.mockResolvedValue({ ...off, hasKey: true });
  fireEvent.click(button("chat_stop")); await screen.findByText(t("mcp_off"));
  expect(invoke).toHaveBeenLastCalledWith("chat_disconnect");
  invoke.mockResolvedValue(off);
  fireEvent.click(button("chat_forget"));
  await waitFor(() => expect(screen.queryByText(t("chat_forget"))).toBeNull());
  expect(invoke).toHaveBeenLastCalledWith("chat_forget");
});

it("refreshes activity without overwriting draft permissions and stops polling after unmount", async () => {
  vi.useFakeTimers();
  const mounted = view();
  await act(async () => {});
  fireEvent.click(input("chat_generate_music"));
  invoke.mockResolvedValue({ ...running, events: ["12:00 UTC · get_context"], lastRequest: 12345 });
  await act(() => vi.advanceTimersByTimeAsync(3000));
  expect(screen.getByText("12:00 UTC · get_context")).toBeTruthy();
  expect(input("chat_generate_music").checked).toBe(true);
  mounted.unmount();
  await vi.advanceTimersByTimeAsync(3000);
  expect(invoke).toHaveBeenCalledTimes(2);
});

it("keeps failed drafts editable and redacts secret-bearing errors", async () => {
  view(); await screen.findByText(t("mcp_off"));
  change("chat_key", key); change("chat_tunnel_id", tunnelId);
  invoke.mockRejectedValueOnce(new Error(key));
  fireEvent.click(button("chat_apply"));
  expect((await screen.findByRole("alert")).textContent).not.toContain(key);
  expect(input("chat_tunnel_id").value).toBe(tunnelId);
  expect(onBusyChange).toHaveBeenLastCalledWith(false);
});
