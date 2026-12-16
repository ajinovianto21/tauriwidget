import { useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { AppConfig, LyricLine, LyricsResult, MediaState } from "../types";

const DEFAULT_CONFIG: AppConfig = {
  x: null,
  y: null,
  width: null,
  height: null,
  display_mode: "two-line",
  font_size: "medium",
  offset_ms: 0,
  auto_hide_fullscreen: true,
  overlay_visible: true,
  romanize_korean: true,
  mini_player_visible: true,
  mini_x: null,
  mini_y: null,
  mini_width: null,
  mini_height: null,
};

const DEFAULT_MEDIA: MediaState = {
  title: "",
  artist: "",
  album: "",
  is_playing: false,
  position_ms: 0,
  duration_ms: 0,
  last_updated_ms: Date.now(),
  thumbnail_base64: null,
  has_active_session: false,
  is_shuffle: false,
};

export function useMediaSync() {
  const [config, setConfig] = useState<AppConfig>(DEFAULT_CONFIG);
  const [media, setMedia] = useState<MediaState>(DEFAULT_MEDIA);
  const [isUnlocked, setIsUnlocked] = useState<boolean>(false);
  const [lyrics, setLyrics] = useState<LyricLine[]>([]);
  const [hasLyrics, setHasLyrics] = useState<boolean>(false);
  const [currentTimeMs, setCurrentTimeMs] = useState<number>(0);
  const [showTrackToast, setShowTrackToast] = useState<boolean>(false);
  const [isIdle, setIsIdle] = useState<boolean>(true);

  const lastTrackKeyRef = useRef<string>("");
  const durationRef = useRef<number>(0);
  const toastTimerRef = useRef<number | null>(null);
  const idleTimerRef = useRef<number | null>(null);

  durationRef.current = media.duration_ms;

  useEffect(() => {
    invoke<AppConfig>("get_config").then(setConfig).catch(() => {});
    invoke<boolean>("get_unlock_mode").then(setIsUnlocked).catch(() => {});
    invoke<MediaState>("get_media_state").then(setMedia).catch(() => {});

    const unlistenMedia = listen<MediaState>("media-update", (event) => {
      setMedia(event.payload);
    });
    const unlistenConfig = listen<AppConfig>("config-update", (event) => {
      setConfig(event.payload);
    });
    const unlistenUnlock = listen<boolean>("unlock-mode-changed", (event) => {
      setIsUnlocked(event.payload);
    });

    return () => {
      unlistenMedia.then((fn) => fn());
      unlistenConfig.then((fn) => fn());
      unlistenUnlock.then((fn) => fn());
    };
  }, []);

  // Fetch lyrics and trigger 4-second track-change micro-toast when track changes
  useEffect(() => {
    if (!media.has_active_session || !media.title.trim()) {
      lastTrackKeyRef.current = "";
      setLyrics([]);
      setHasLyrics(false);
      setShowTrackToast(false);
      return;
    }

    const trackKey = `${media.title}||${media.artist}`;
    if (trackKey === lastTrackKeyRef.current) {
      return;
    }
    lastTrackKeyRef.current = trackKey;

    if (
      media.title.trim().toLowerCase() === "advertisement" &&
      !media.artist.trim()
    ) {
      setLyrics([]);
      setHasLyrics(false);
      setShowTrackToast(false);
      return;
    }

    setShowTrackToast(true);
    if (toastTimerRef.current !== null) {
      window.clearTimeout(toastTimerRef.current);
    }
    toastTimerRef.current = window.setTimeout(() => {
      setShowTrackToast(false);
    }, 4000);

    let cancelled = false;
    setLyrics([]);
    setHasLyrics(false);

    invoke<LyricsResult>("fetch_lyrics", {
      title: media.title,
      artist: media.artist,
      durationMs: durationRef.current,
    })
      .then((res) => {
        if (cancelled) return;
        setLyrics(res.lines);
        setHasLyrics(res.found && res.lines.length > 0);
      })
      .catch(() => {
        if (cancelled) return;
        setLyrics([]);
        setHasLyrics(false);
      });

    return () => {
      cancelled = true;
    };
  }, [media.has_active_session, media.title, media.artist]);

  // 100ms interpolation loop when playing
  useEffect(() => {
    const computeTime = () => {
      if (!media.has_active_session) return 0;
      const elapsed = media.is_playing
        ? Math.max(0, Date.now() - media.last_updated_ms)
        : 0;
      return media.position_ms + elapsed + config.offset_ms;
    };

    setCurrentTimeMs(computeTime());

    if (!media.has_active_session || !media.is_playing) {
      return;
    }

    const interval = window.setInterval(() => {
      setCurrentTimeMs(computeTime());
    }, 100);

    return () => {
      window.clearInterval(interval);
    };
  }, [
    media.has_active_session,
    media.is_playing,
    media.position_ms,
    media.last_updated_ms,
    config.offset_ms,
  ]);

  // Quiet idle behavior: fade out after 4s when paused or no active session
  useEffect(() => {
    if (idleTimerRef.current !== null) {
      window.clearTimeout(idleTimerRef.current);
      idleTimerRef.current = null;
    }

    if (!media.has_active_session) {
      setIsIdle(true);
      return;
    }

    if (media.is_playing) {
      setIsIdle(false);
      return;
    }

    idleTimerRef.current = window.setTimeout(() => {
      setIsIdle(true);
    }, 4000);

    return () => {
      if (idleTimerRef.current !== null) {
        window.clearTimeout(idleTimerRef.current);
      }
    };
  }, [media.has_active_session, media.is_playing]);

  const { activeIndex, currentLine, nextLine } = useMemo(() => {
    if (lyrics.length === 0) {
      return { activeIndex: -1, currentLine: null, nextLine: null };
    }

    let idx = -1;
    for (let i = 0; i < lyrics.length; i++) {
      if (lyrics[i].time_ms <= currentTimeMs) {
        idx = i;
      } else {
        break;
      }
    }

    const current = idx >= 0 ? lyrics[idx] : null;
    const next =
      idx + 1 < lyrics.length
        ? lyrics[idx + 1]
        : null;

    return { activeIndex: idx, currentLine: current, nextLine: next };
  }, [lyrics, currentTimeMs]);

  return {
    config,
    media,
    isUnlocked,
    hasLyrics,
    activeIndex,
    currentLine,
    nextLine,
    showTrackToast,
    isIdle,
  };
}
