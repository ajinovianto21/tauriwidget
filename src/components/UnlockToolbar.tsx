import { invoke } from "@tauri-apps/api/core";
import { Lock, Pause, Play, SkipBack, SkipForward } from "lucide-react";

interface UnlockToolbarProps {
  isPlaying: boolean;
  offsetMs: number;
}

export function UnlockToolbar({ isPlaying, offsetMs }: UnlockToolbarProps) {
  const offsetSeconds = (offsetMs / 1000).toFixed(1);
  const offsetLabel = offsetMs > 0 ? `+${offsetSeconds}s` : `${offsetSeconds}s`;

  const handlePrev = () => {
    invoke("media_prev").catch(() => {});
  };

  const handlePlayPause = () => {
    invoke("media_play_pause").catch(() => {});
  };

  const handleNext = () => {
    invoke("media_next").catch(() => {});
  };

  const handleOffset = (deltaMs: number) => {
    invoke("adjust_offset", { deltaMs }).catch(() => {});
  };

  const handleLock = () => {
    invoke("lock_and_save_position").catch(() => {});
  };

  return (
    <div
      data-tauri-drag-region
      className="flex items-center justify-between gap-2 px-3 py-1.5 mb-1.5 rounded-full bg-black/40 border border-white/15 backdrop-blur-sm text-white text-xs cursor-move"
    >
      <div className="flex items-center gap-1">
        <button
          type="button"
          onClick={handlePrev}
          title="Previous Track"
          className="p-1.5 rounded-full hover:bg-white/15 transition-colors cursor-pointer"
        >
          <SkipBack className="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          onClick={handlePlayPause}
          title={isPlaying ? "Pause" : "Play"}
          className="p-1.5 rounded-full hover:bg-white/15 transition-colors cursor-pointer"
        >
          {isPlaying ? (
            <Pause className="w-3.5 h-3.5" />
          ) : (
            <Play className="w-3.5 h-3.5" />
          )}
        </button>
        <button
          type="button"
          onClick={handleNext}
          title="Next Track"
          className="p-1.5 rounded-full hover:bg-white/15 transition-colors cursor-pointer"
        >
          <SkipForward className="w-3.5 h-3.5" />
        </button>
      </div>

      <div className="h-3.5 w-px bg-white/15" />

      <div className="flex items-center gap-1">
        <button
          type="button"
          onClick={() => handleOffset(-500)}
          className="px-1.5 py-0.5 rounded hover:bg-white/15 transition-colors font-mono text-[11px] cursor-pointer"
          title="Delay lyrics by -0.5s"
        >
          -0.5s
        </button>
        <span className="px-1 text-[11px] text-white/75 font-mono min-w-[40px] text-center">
          {offsetLabel}
        </span>
        <button
          type="button"
          onClick={() => handleOffset(500)}
          className="px-1.5 py-0.5 rounded hover:bg-white/15 transition-colors font-mono text-[11px] cursor-pointer"
          title="Advance lyrics by +0.5s"
        >
          +0.5s
        </button>
      </div>

      <div className="h-3.5 w-px bg-white/15" />

      <button
        type="button"
        onClick={handleLock}
        className="flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-white/15 hover:bg-white/25 transition-colors font-medium text-[11px] cursor-pointer"
      >
        <Lock className="w-3 h-3" />
        Lock (Ghost Mode)
      </button>
    </div>
  );
}
