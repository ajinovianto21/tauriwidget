import type { MouseEvent } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { GhostLyrics } from "./components/GhostLyrics";
import { UnlockToolbar } from "./components/UnlockToolbar";
import { useMediaSync } from "./hooks/useMediaSync";

export function App() {
  const {
    config,
    media,
    isUnlocked,
    hasLyrics,
    activeIndex,
    currentLine,
    nextLine,
    showTrackToast,
    isIdle,
  } = useMediaSync();

  const handleContainerMouseDown = (e: MouseEvent<HTMLDivElement>) => {
    if (!isUnlocked || e.button !== 0) return;
    const target = e.target as HTMLElement;
    if (target.closest("button") || target.closest("[data-resize-handle]")) {
      return;
    }
    getCurrentWindow().startDragging().catch(() => {});
  };

  const handleResizeMouseDown = (e: MouseEvent<HTMLDivElement>) => {
    if (!isUnlocked || e.button !== 0) return;
    e.stopPropagation();
    getCurrentWindow().startResizeDragging("SouthEast").catch(() => {});
  };

  return (
    <div
      data-tauri-drag-region={isUnlocked ? true : undefined}
      onMouseDown={handleContainerMouseDown}
      className={
        isUnlocked
          ? "relative w-screen h-screen flex flex-col items-center justify-center rounded-xl border border-dashed border-white/35 px-3 transition-colors cursor-move"
          : "w-screen h-screen flex flex-col items-center justify-center bg-transparent pointer-events-none"
      }
      style={
        isUnlocked
          ? { backgroundColor: "rgba(15, 15, 20, 0.75)" }
          : undefined
      }
    >
      {isUnlocked && (
        <UnlockToolbar
          isPlaying={media.is_playing}
          offsetMs={config.offset_ms}
        />
      )}

      <GhostLyrics
        media={media}
        displayMode={config.display_mode}
        fontSize={config.font_size}
        romanizeKoreanEnabled={config.romanize_korean}
        hasLyrics={hasLyrics}
        activeIndex={activeIndex}
        currentLine={currentLine}
        nextLine={nextLine}
        showTrackToast={showTrackToast}
        isIdle={isIdle}
        isUnlocked={isUnlocked}
      />

      {isUnlocked && (
        <div
          data-resize-handle="true"
          onMouseDown={handleResizeMouseDown}
          title="Drag to resize"
          className="absolute bottom-1.5 right-1.5 w-4 h-4 flex items-end justify-end cursor-nwse-resize text-white/50 hover:text-white/90 transition-colors"
        >
          <svg
            width="12"
            height="12"
            viewBox="0 0 12 12"
            fill="none"
            className="pointer-events-none"
          >
            <path
              d="M11 3L3 11M11 7L7 11"
              stroke="currentColor"
              strokeWidth="1.5"
              strokeLinecap="round"
            />
          </svg>
        </div>
      )}
    </div>
  );
}

export default App;
