export function localDay(now = new Date()) {
  return [now.getFullYear(), now.getMonth() + 1, now.getDate()]
    .map((n) => String(n).padStart(2, "0"))
    .join("-");
}

export const defaults = {
  autoStart: true,
  autoPauseFullscreen: true,
  waterTargetMl: 2000,
  waterStepMl: 250,
  waterIntervalMin: 60,
  standIntervalMin: 45,
  standDurationSec: 120,
  snoozeDurationMin: 10,
  ghostLyricsEnabled: true,
  mascotAccent: true,
  theme: "dark" as "dark" | "light",
  opacity: 0.95,
};
export type Settings = typeof defaults;

export function newDay(settings: Settings, date = localDay()) {
  return {
    date,
    waterIntakeMl: 0,
    lastDrinkMl: 0,
    waterRemainingSec: settings.waterIntervalMin * 60,
    standRemainingSec: settings.standIntervalMin * 60,
    standing: false,
    standPaused: false,
    standSnoozed: false,
    waterSnoozed: false,
  };
}
export type Daily = ReturnType<typeof newDay>;

export function initialState() {
  return {
    settings: defaults,
    window: { x: 0, y: 0, isPinned: true, isExpanded: false },
    paused: false,
    dailyState: newDay(defaults),
    notes: [
      { id: "today", title: "Checklist", content: "" },
      { id: "notes", title: "Catatan", content: "" },
    ],
  };
}
export type Widget = ReturnType<typeof initialState>;

export function restore(saved: Partial<Widget> | null) {
  const base = initialState();
  const settings = { ...defaults, ...saved?.settings };
  const fresh = newDay(settings);
  const savedText = (id: string) =>
    saved?.notes?.find((n) => n.id === id)?.content ?? "";
  const ideas = savedText("ideas");
  const notes = base.notes.map((note) => ({ ...note, content: savedText(note.id) }));
  if (ideas.trim()) {
    notes[1].content = [notes[1].content, "Ide\n" + ideas].filter(Boolean).join("\n\n");
  }
  return {
    ...base,
    settings,
    paused: saved?.paused ?? false,
    window: { ...base.window, ...saved?.window },
    dailyState:
      saved?.dailyState?.date === fresh.date
        ? { ...fresh, ...saved.dailyState }
        : fresh,
    notes,
  };
}

export function tick(
  state: Widget,
  fullscreen: boolean,
  date = localDay(),
): Widget {
  const { settings: s, dailyState: d } = state;
  if (date !== d.date)
    return {
      ...state,
      dailyState: {
        ...d,
        date,
        waterIntakeMl: 0,
        waterSnoozed: false,
        lastDrinkMl: 0,
        waterRemainingSec: s.waterIntervalMin * 60,
      },
    };
  if (state.paused || (fullscreen && s.autoPauseFullscreen)) return state;
  const next = { ...d };
  if (d.waterIntakeMl < s.waterTargetMl && d.waterRemainingSec > 0)
    next.waterRemainingSec--;
  if (!d.standPaused && d.standRemainingSec > 0) {
    next.standRemainingSec--;
    if (next.standing && !next.standRemainingSec) {
      next.standing = false;
      next.standRemainingSec = s.standIntervalMin * 60;
    }
  }
  if (!next.waterRemainingSec) next.waterSnoozed = false;
  if (!next.standRemainingSec) next.standSnoozed = false;
  return { ...state, dailyState: next };
}

export type Action =
  "drink" | "undo" | "later" | "start" | "snooze" | "pause" | "reset";
export function act(
  { settings: s, dailyState: d }: Widget,
  action: Action,
): Daily {
  switch (action) {
    case "drink":
      return {
        ...d,
        waterIntakeMl: d.waterIntakeMl + s.waterStepMl,
        lastDrinkMl: s.waterStepMl,
        waterSnoozed: false,
        waterRemainingSec: s.waterIntervalMin * 60,
      };
    case "undo":
      return {
        ...d,
        waterIntakeMl: Math.max(0, d.waterIntakeMl - d.lastDrinkMl),
        lastDrinkMl: 0,
      };
    case "later":
      return { ...d, waterSnoozed: true, waterRemainingSec: s.snoozeDurationMin * 60 };
    case "pause":
      return { ...d, standPaused: !d.standPaused };
    case "start":
      return {
        ...d,
        standing: true,
        standSnoozed: false,
        standPaused: false,
        standRemainingSec: s.standDurationSec,
      };
    case "snooze":
      return {
        ...d,
        standSnoozed: true,
        standing: false,
        standPaused: false,
        standRemainingSec: s.snoozeDurationMin * 60,
      };
    case "reset":
      return {
        ...d,
        standSnoozed: false,
        standing: false,
        standPaused: false,
        standRemainingSec: s.standIntervalMin * 60,
      };
  }
}

export function configure(state: Widget, patch: Partial<Settings>) {
  const settings = { ...state.settings, ...patch };
  const dailyState = { ...state.dailyState };
  if (patch.waterIntervalMin) {
    dailyState.waterSnoozed = false;
    dailyState.waterRemainingSec = settings.waterIntervalMin * 60;
  }
  if (patch.standIntervalMin && !dailyState.standing) {
    dailyState.standSnoozed = false;
    dailyState.standRemainingSec = settings.standIntervalMin * 60;
  }
  return { ...state, settings, dailyState };
}
