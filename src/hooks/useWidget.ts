import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { restore, tick, type Widget } from "../wellness";
import type { AppConfig, MediaState } from "../types";

const native = isTauri();
const win = native ? getCurrentWindow() : null;
const previewKey = "ghostlyrics-preview";

async function load() {
  if (!win)
    return restore(JSON.parse(localStorage.getItem(previewKey) ?? "null"));
  const [saved, pos, config] = await Promise.all([
    invoke<Widget | null>("load_widget"),
    win.outerPosition(),
    invoke<AppConfig>("get_config"),
  ]);
  const data = restore(saved);
  data.window = { ...data.window, x: pos.x, y: pos.y };
  data.settings.ghostLyricsEnabled = config.overlay_visible;
  data.settings.autoStart = await invoke<boolean>("set_startup", {
    enabled: null,
    firstRun: !saved,
  }).catch(() => false);
  return data;
}

export function useWidget() {
  const [state, setState] = useState<Widget | null>(null);
  const [media, setMedia] = useState<MediaState>();
  const [fullscreen, setFullscreen] = useState(false);
  const [afk, setAfk] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [error, setError] = useState("");
  const current = useRef(state);
  current.current = state;

  function save() {
    const data = current.current;
    if (!data) return;
    if (!native) return localStorage.setItem(previewKey, JSON.stringify(data));
    return invoke("save_widget", { data }).then(
      () => setError((last) => (last === "Gagal menyimpan" ? "" : last)),
      () => setError("Gagal menyimpan"),
    );
  }

  useEffect(() => {
    let active = true;
    const listeners: Promise<() => void>[] = [];
    let timer: number | undefined;
    function pulse(full: boolean) {
      setFullscreen(full);
      setState((prev) => prev && tick(prev, full));
    }
    load()
      .then((data) => {
        if (!active) return;
        setState(data);
        if (!win) {
          timer = window.setInterval(() => pulse(false), 1000);
          return;
        }
        void invoke<MediaState>("get_media_state").then(setMedia);
        listeners.push(
          listen<MediaState>("media-update", (e) => setMedia(e.payload)),
          listen<AppConfig>("config-update", ({ payload }) =>
            setState(
              (p) =>
                p && {
                  ...p,
                  settings: {
                    ...p.settings,
                    ghostLyricsEnabled: payload.overlay_visible,
                  },
                },
            ),
          ),
          win.listen<{ fullscreen: boolean; afk: boolean }>(
            "widget-tick",
            ({ payload }) => {
              setAfk(payload.afk);
              pulse(payload.fullscreen);
            },
          ),
          win.listen("widget-pause", () =>
            setState((p) => p && { ...p, paused: !p.paused }),
          ),
          win.listen("widget-settings", () => {
            setState(
              (p) => p && { ...p, window: { ...p.window, isExpanded: true } },
            );
            setSettingsOpen(true);
          }),
          win.listen("widget-quit", save),
          win.onMoved(({ payload: { x, y } }) => {
            if (x > -10000 && y > -10000)
              setState((p) => p && { ...p, window: { ...p.window, x, y } });
          }),
        );
      })
      .catch(() => setError("Data gagal dimuat"));
    window.addEventListener("pagehide", save);
    return () => {
      active = false;
      window.removeEventListener("pagehide", save);
      window.clearInterval(timer);
      listeners.forEach((p) => p.then((stop) => stop()));
    };
  }, []);

  // Debounce edits and movement. Checkpoint a running timer twice a minute.
  const d = state?.dailyState;
  useEffect(() => {
    if (!d) return;
    const id = window.setTimeout(save, 350);
    return () => window.clearTimeout(id);
  }, [
    state?.notes,
    state?.window,
    state?.settings,
    state?.paused,
    d?.date,
    d?.waterIntakeMl,
    d?.standPaused,
    d?.standing,
    Math.ceil((d?.standRemainingSec ?? 0) / 30),
    Math.ceil((d?.waterRemainingSec ?? 0) / 30),
  ]);

  function update(fn: (prev: Widget) => Widget) {
    setState((p) => p && fn(p));
  }
  async function command(name: string, args?: Record<string, unknown>) {
    if (!native) {
      if (name === "toggle_overlay_cmd")
        update((p) => ({
          ...p,
          settings: {
            ...p.settings,
            ghostLyricsEnabled: !p.settings.ghostLyricsEnabled,
          },
        }));
      return true;
    }
    try {
      const result = await invoke(name, args);
      if (name === "set_startup" && result !== args?.enabled) throw new Error();
      return true;
    } catch {
      setError("Aksi gagal");
      window.setTimeout(
        () => setError((last) => (last === "Aksi gagal" ? "" : last)),
        3000,
      );
      return false;
    }
  }
  return {
    state,
    update,
    media,
    fullscreen,
    afk,
    settingsOpen,
    setSettingsOpen,
    error,
    command,
  };
}

// Grow the webview before expansion, keep it around until the collapse spring finishes.
export function useIslandSize(width: number, height: number) {
  const nativeWidth = useRef(300);
  useLayoutEffect(() => {
    if (!win) return;
    const resize = () => {
      nativeWidth.current = width;
      void invoke("resize_widget", { width, height }).catch(console.error);
    };
    if (width >= nativeWidth.current) {
      resize();
      return;
    }
    // Leave room for the shrinking card until its spring settles.
    const id = window.setTimeout(resize, 380);
    return () => window.clearTimeout(id);
  }, [width, height]);
}
