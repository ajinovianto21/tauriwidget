import { useEffect, useRef, useState, type MouseEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Disc3,
  FastForward,
  Lock,
  LockOpen,
  MessageSquareQuote,
  Minus,
  Pause,
  Play,
  Plus,
  Rewind,
  Volume2,
  VolumeX,
  X,
} from "lucide-react";
import type { AppConfig, MediaState } from "../types";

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

export function MiniPlayer() {
  const [media, setMedia] = useState<MediaState>(DEFAULT_MEDIA);
  const [overlayVisible, setOverlayVisible] = useState<boolean>(true);
  const [isUnlocked, setIsUnlocked] = useState<boolean>(false);
  const [currentTimeMs, setCurrentTimeMs] = useState<number>(0);
  const [showVolume, setShowVolume] = useState<boolean>(false);
  const resizeTimerRef = useRef<number | null>(null);

  useEffect(() => {
    invoke<MediaState>("get_media_state").then(setMedia).catch(() => {});
    invoke<AppConfig>("get_config")
      .then((cfg) => setOverlayVisible(cfg.overlay_visible))
      .catch(() => {});
    invoke<boolean>("get_unlock_mode").then(setIsUnlocked).catch(() => {});

    const unlistenMedia = listen<MediaState>("media-update", (event) => {
      setMedia(event.payload);
    });
    const unlistenConfig = listen<AppConfig>("config-update", (event) => {
      setOverlayVisible(event.payload.overlay_visible);
    });
    const unlistenUnlock = listen<boolean>("unlock-mode-changed", (event) => {
      setIsUnlocked(event.payload);
    });

    const handleResize = () => {
      if (resizeTimerRef.current !== null) {
        window.clearTimeout(resizeTimerRef.current);
      }
      resizeTimerRef.current = window.setTimeout(() => {
        invoke("save_mini_player_position").catch(() => {});
      }, 300);
    };
    window.addEventListener("resize", handleResize);

    return () => {
      unlistenMedia.then((fn) => fn());
      unlistenConfig.then((fn) => fn());
      unlistenUnlock.then((fn) => fn());
      window.removeEventListener("resize", handleResize);
      if (resizeTimerRef.current !== null) {
        window.clearTimeout(resizeTimerRef.current);
      }
    };
  }, []);

  useEffect(() => {
    const computeTime = () => {
      if (!media.has_active_session) return 0;
      const elapsed = media.is_playing
        ? Math.max(0, Date.now() - media.last_updated_ms)
        : 0;
      return media.position_ms + elapsed;
    };

    setCurrentTimeMs(computeTime());
    if (!media.has_active_session || !media.is_playing) return;

    const interval = window.setInterval(() => {
      setCurrentTimeMs(computeTime());
    }, 150);

    return () => window.clearInterval(interval);
  }, [
    media.has_active_session,
    media.is_playing,
    media.position_ms,
    media.last_updated_ms,
  ]);

  const progressPct =
    media.duration_ms > 0
      ? Math.min(100, Math.max(0, (currentTimeMs / media.duration_ms) * 100))
      : 0;

  const handleResizeMouseDown = (e: MouseEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    e.stopPropagation();
    getCurrentWindow()
      .startResizeDragging("East")
      .then(() => invoke("save_mini_player_position").catch(() => {}))
      .catch(() => {});
  };

  const handleClose = () => {
    invoke("close_mini_player").catch(() => {});
  };

  return (
    <div className="w-screen h-screen flex items-start bg-transparent select-none overflow-hidden p-1">
      {/* Seamless Semi-Transparent Glass Pill (no outer drop shadow) */}
      <div
        data-tauri-drag-region
        onMouseUp={() => invoke("save_mini_player_position").catch(() => {})}
        className="relative w-full h-[64px] rounded-full bg-black/30 backdrop-blur-xl border border-white/25 px-3.5 flex items-center gap-2.5 cursor-move"
      >
        {/* Left Playback Controls */}
        <div className="flex items-center gap-2 text-white shrink-0">
          <button
            type="button"
            onClick={() => invoke("media_prev").catch(() => {})}
            title="Previous Track"
            className="p-1 rounded-full hover:bg-white/15 active:scale-95 transition cursor-pointer"
          >
            <Rewind className="w-4 h-4 fill-current" />
          </button>
          <button
            type="button"
            onClick={() => invoke("media_play_pause").catch(() => {})}
            title={media.is_playing ? "Pause" : "Play"}
            className="p-1 rounded-full hover:bg-white/15 active:scale-95 transition cursor-pointer"
          >
            {media.is_playing ? (
              <Pause className="w-4 h-4 fill-current" />
            ) : (
              <Play className="w-4 h-4 fill-current" />
            )}
          </button>
          <button
            type="button"
            onClick={() => invoke("media_next").catch(() => {})}
            title="Next Track"
            className="p-1 rounded-full hover:bg-white/15 active:scale-95 transition cursor-pointer"
          >
            <FastForward className="w-4 h-4 fill-current" />
          </button>
        </div>

        {/* Center Dark Inner Track Pill */}
        <div
          data-tauri-drag-region
          className="relative flex-1 min-w-0 h-[44px] rounded-xl bg-black/50 border border-white/10 px-2 flex items-center gap-2.5 overflow-hidden"
        >
          <div className="w-7 h-7 rounded-md overflow-hidden bg-neutral-800 shrink-0 flex items-center justify-center pointer-events-none">
            {media.thumbnail_base64 ? (
              <img
                src={media.thumbnail_base64}
                alt=""
                draggable={false}
                className="w-full h-full object-cover"
              />
            ) : (
              <Disc3 className="w-4 h-4 text-white/50" />
            )}
          </div>

          <div className="min-w-0 flex-1 pb-1 pointer-events-none">
            <div className="text-[11.5px] font-semibold text-white truncate leading-tight">
              {media.has_active_session && media.title
                ? media.title
                : "No Media Playing"}
            </div>
            <div className="text-[10px] text-white/65 truncate leading-tight">
              {media.has_active_session && media.artist
                ? media.artist
                : "GhostLyrics"}
            </div>
          </div>

          {/* Bottom Progress Bar */}
          <div className="absolute bottom-0 left-0 right-0 h-[2.5px] bg-white/15">
            <div
              className="h-full bg-white/90 transition-all duration-150"
              style={{ width: `${progressPct}%` }}
            />
          </div>
        </div>

        {/* Right Controls: Lyrics Toggle, Unlock Position, Volume, Close */}
        <div className="flex items-center gap-1 text-white shrink-0">
          <button
            type="button"
            onClick={() => invoke("toggle_overlay_cmd").catch(() => {})}
            title={
              overlayVisible ? "Sembunyikan Lirik" : "Tampilkan Lirik"
            }
            className={`p-1.5 rounded-full transition cursor-pointer ${
              overlayVisible
                ? "bg-white/20 text-white"
                : "text-white/65 hover:text-white hover:bg-white/15"
            }`}
          >
            <MessageSquareQuote className="w-3.5 h-3.5" />
          </button>

          <button
            type="button"
            onClick={() => invoke("toggle_unlock_mode_cmd").catch(() => {})}
            title={
              isUnlocked
                ? "Lock Position (Ghost Mode)"
                : "Unlock Position & Controls"
            }
            className={`p-1.5 rounded-full transition cursor-pointer ${
              isUnlocked
                ? "bg-white/25 text-white"
                : "text-white/65 hover:text-white hover:bg-white/15"
            }`}
          >
            {isUnlocked ? (
              <LockOpen className="w-3.5 h-3.5" />
            ) : (
              <Lock className="w-3.5 h-3.5" />
            )}
          </button>

          {showVolume ? (
            <div className="flex items-center gap-0.5 px-1.5 py-0.5 rounded-full bg-black/45 border border-white/15">
              <button
                type="button"
                onClick={() =>
                  invoke("system_volume_step", { direction: "down" }).catch(
                    () => {}
                  )
                }
                title="Volume Down"
                className="p-1 rounded-full hover:bg-white/15 cursor-pointer"
              >
                <Minus className="w-3 h-3" />
              </button>
              <button
                type="button"
                onClick={() =>
                  invoke("system_volume_step", { direction: "mute" }).catch(
                    () => {}
                  )
                }
                title="Mute / Unmute"
                className="p-1 rounded-full hover:bg-white/15 cursor-pointer"
              >
                <VolumeX className="w-3 h-3" />
              </button>
              <button
                type="button"
                onClick={() =>
                  invoke("system_volume_step", { direction: "up" }).catch(
                    () => {}
                  )
                }
                title="Volume Up"
                className="p-1 rounded-full hover:bg-white/15 cursor-pointer"
              >
                <Plus className="w-3 h-3" />
              </button>
              <button
                type="button"
                onClick={() => setShowVolume(false)}
                title="Hide Volume"
                className="p-0.5 ml-0.5 rounded-full text-white/60 hover:text-white cursor-pointer"
              >
                <X className="w-2.5 h-2.5" />
              </button>
            </div>
          ) : (
            <button
              type="button"
              onClick={() => setShowVolume(true)}
              title="Volume Control"
              className="p-1.5 rounded-full text-white/75 hover:text-white hover:bg-white/15 transition cursor-pointer"
            >
              <Volume2 className="w-3.5 h-3.5" />
            </button>
          )}

          <button
            type="button"
            onClick={handleClose}
            title="Close Mini Player"
            className="p-1 rounded-full text-white/60 hover:text-white hover:bg-white/15 transition cursor-pointer"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>

        {/* Right-edge Resize Handle */}
        <div
          data-resize-handle="true"
          onMouseDown={handleResizeMouseDown}
          title="Drag to resize width"
          className="absolute right-1 top-3 bottom-3 w-2 cursor-ew-resize"
        />
      </div>
    </div>
  );
}
