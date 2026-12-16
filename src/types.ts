export type DisplayMode = "one-line" | "two-line";
export type FontSize = "small" | "medium" | "large";

export interface AppConfig {
  x: number | null;
  y: number | null;
  width: number | null;
  height: number | null;
  display_mode: DisplayMode;
  font_size: FontSize;
  offset_ms: number;
  auto_hide_fullscreen: boolean;
  overlay_visible: boolean;
  romanize_korean: boolean;
  mini_player_visible: boolean;
  mini_x: number | null;
  mini_y: number | null;
  mini_width: number | null;
  mini_height: number | null;
}

export interface MediaState {
  title: string;
  artist: string;
  album: string;
  is_playing: boolean;
  position_ms: number;
  duration_ms: number;
  last_updated_ms: number;
  thumbnail_base64: string | null;
  has_active_session: boolean;
  is_shuffle: boolean;
}

export interface LyricLine {
  time_ms: number;
  text: string;
}

export interface LyricsResult {
  found: boolean;
  lines: LyricLine[];
  sanitized_title: string;
  sanitized_artist: string;
}
