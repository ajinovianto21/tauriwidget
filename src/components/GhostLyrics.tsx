import { AnimatePresence, motion } from "framer-motion";
import type { DisplayMode, FontSize, LyricLine, MediaState } from "../types";
import { romanizeKorean } from "../utils/romanize";

interface GhostLyricsProps {
  media: MediaState;
  displayMode: DisplayMode;
  fontSize: FontSize;
  romanizeKoreanEnabled: boolean;
  hasLyrics: boolean;
  activeIndex: number;
  currentLine: LyricLine | null;
  nextLine: LyricLine | null;
  showTrackToast: boolean;
  isIdle: boolean;
  isUnlocked: boolean;
}

const FONT_SIZE_CLASSES: Record<FontSize, { primary: string; secondary: string }> = {
  small: {
    primary: "text-[20px] leading-[1.3]",
    secondary: "text-[14px] leading-[1.3]",
  },
  medium: {
    primary: "text-[26px] leading-[1.28]",
    secondary: "text-[17px] leading-[1.3]",
  },
  large: {
    primary: "text-[32px] leading-[1.22]",
    secondary: "text-[20px] leading-[1.3]",
  },
};

export function GhostLyrics({
  media,
  displayMode,
  fontSize,
  romanizeKoreanEnabled,
  hasLyrics,
  activeIndex,
  currentLine,
  nextLine,
  showTrackToast,
  isIdle,
  isUnlocked,
}: GhostLyricsProps) {
  const sizes = FONT_SIZE_CLASSES[fontSize];
  const shouldHideAll = !isUnlocked && (isIdle || (!hasLyrics && !showTrackToast));

  const rawPrimary = currentLine?.text?.trim() || "";
  const rawSecondary = nextLine?.text?.trim() || "";
  const primaryText = romanizeKoreanEnabled ? romanizeKorean(rawPrimary) : rawPrimary;
  const secondaryText = romanizeKoreanEnabled ? romanizeKorean(rawSecondary) : rawSecondary;

  return (
    <motion.div
      className="flex flex-col items-center justify-center w-full px-4 text-center pointer-events-none"
      animate={{ opacity: shouldHideAll ? 0 : 1 }}
      transition={{ duration: 0.35, ease: "easeOut" }}
    >
      {/* 4-second Track Change Micro-Toast */}
      <AnimatePresence>
        {showTrackToast && media.has_active_session && media.title && (
          <motion.div
            key={`${media.title}-${media.artist}`}
            initial={{ opacity: 0, y: -6 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -6 }}
            transition={{ duration: 0.25 }}
            className="flex items-center gap-2 mb-1.5 px-2.5 py-0.5 rounded-full"
          >
            {media.thumbnail_base64 && (
              <img
                src={media.thumbnail_base64}
                alt=""
                className="w-6 h-6 rounded object-cover shadow-md"
              />
            )}
            <span className="text-[12px] font-medium text-white/90 ghost-subtext-shadow truncate max-w-[520px]">
              {media.artist ? `${media.title} — ${media.artist}` : media.title}
            </span>
          </motion.div>
        )}
      </AnimatePresence>

      {/* Synced Lyrics */}
      {hasLyrics ? (
        <div className="flex flex-col items-center justify-center w-full min-h-[64px]">
          <AnimatePresence mode="wait">
            <motion.div
              key={`${activeIndex}-${primaryText}`}
              initial={{ opacity: 0, y: 8 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -8 }}
              transition={{ duration: 0.22, ease: "easeOut" }}
              className="flex flex-col items-center w-full"
            >
              {primaryText ? (
                <div
                  className={`${sizes.primary} font-semibold text-white tracking-[-0.01em] ghost-text-shadow max-w-full break-words`}
                >
                  {primaryText}
                </div>
              ) : (
                <div className="h-4" />
              )}

              {displayMode === "two-line" && secondaryText && (
                <div
                  className={`${sizes.secondary} font-medium text-white/65 mt-1 ghost-subtext-shadow max-w-full break-words`}
                >
                  {secondaryText}
                </div>
              )}
            </motion.div>
          </AnimatePresence>
        </div>
      ) : isUnlocked && !showTrackToast ? (
        <div className="text-sm font-medium text-white/75 ghost-subtext-shadow">
          {media.has_active_session && media.title
            ? `${media.title}${media.artist ? ` — ${media.artist}` : ""}`
            : "GhostLyrics — Drag to reposition"}
        </div>
      ) : null}
    </motion.div>
  );
}
