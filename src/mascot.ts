export type MascotMood = "idle" | "thirsty" | "stretch" | "music" | "notes" | "sleep";

interface MascotState {
  alert: "water" | "stand" | "";
  stretching: boolean;
  afk: boolean;
  writing: boolean;
  playing: boolean;
}

export function getMascotMood(state: MascotState): MascotMood {
  if (state.alert === "water") return "thirsty";
  if (state.alert === "stand" || state.stretching) return "stretch";
  if (state.afk) return "sleep";
  if (state.writing) return "notes";
  if (state.playing) return "music";
  return "idle";
}
