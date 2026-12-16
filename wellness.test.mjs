import { getMascotMood } from "./src/mascot.ts";
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  initialState,
  act,
  configure,
  tick,
  restore,
  localDay,
} from "./src/wellness.ts";

test("existing settings default to dark and preserve the selected theme", () => {
  const old = initialState();
  old.settings = { ...old.settings };
  delete old.settings.theme;
  const migrated = restore(old);
  assert.equal(migrated.settings.theme, "dark");
  const light = configure(migrated, { theme: "light" });
  assert.equal(restore(JSON.parse(JSON.stringify(light))).settings.theme, "light");
  assert.equal(restore(configure(light, { theme: "dark" })).settings.theme, "dark");
});

test("daily reset uses local midnight even while paused", () => {
  const s = initialState();
  s.paused = true;
  s.dailyState = act(s, "drink");
  assert.equal(localDay(new Date(2026, 11, 17, 0, 0)), "2026-12-17");
  assert.equal(tick(s, false, "2099-01-01").dailyState.waterIntakeMl, 0);
});
test("fullscreen and manual pauses are independent", () => {
  let s = initialState();
  assert.equal(tick(s, true), s);
  s = configure(s, { autoPauseFullscreen: false });
  s.dailyState = act(s, "pause");
  const next = tick(s, true);
  assert.equal(next.dailyState.standRemainingSec, 2700);
  assert.equal(next.dailyState.waterRemainingSec, 3599);
  next.paused = true;
  assert.equal(tick(next, false), next);
});
test("simultaneous alerts, snooze and stand cycle", () => {
  let s = configure(initialState(), {
    standIntervalMin: 1,
    waterIntervalMin: 1,
  });
  for (let i = 0; i < 61; i++) s = tick(s, false);
  assert.equal(s.dailyState.waterRemainingSec, 0);
  assert.equal(s.dailyState.standRemainingSec, 0);
  assert.equal(act(s, "snooze").standRemainingSec, 600);
  s.dailyState = act(s, "start");
  for (let i = 0; i < 120; i++) s = tick(s, false);
  assert.equal(s.dailyState.standing, false);
  assert.equal(s.dailyState.standRemainingSec, 60);
  assert.equal(s.dailyState.waterRemainingSec, 0);
});
test("restore preserves notes, position and undo amount after step changes", () => {
  let s = initialState();
  s.notes[1].content = "- [x] Task";
  s.window.x = -100;
  s.dailyState = act(s, "drink");
  s = configure(s, { waterStepMl: 500 });
  const saved = restore(JSON.parse(JSON.stringify(s)));
  assert.deepEqual(saved, s);
  assert.equal(act(saved, "undo").waterIntakeMl, 0);
});

test("mascot sleeps only when AFK and wakes on input", () => {
  const state = { alert: "", stretching: false, afk: false, writing: false, playing: false };
  assert.equal(getMascotMood(state), "idle");
  state.afk = true;
  assert.equal(getMascotMood(state), "sleep");
  state.afk = false;
  assert.equal(getMascotMood(state), "idle");
  state.playing = true;
  assert.equal(getMascotMood(state), "music");
  state.writing = true;
  assert.equal(getMascotMood(state), "notes");
  state.afk = true;
  assert.equal(getMascotMood(state), "sleep");
  state.alert = "stand";
  assert.equal(getMascotMood(state), "stretch");
  state.stretching = true;
  state.alert = "water";
  assert.equal(getMascotMood(state), "thirsty");
});

test("snooze expressions clear on expiry, reset or drinking", () => {
  const s = initialState();
  s.dailyState = act(s, "snooze");
  s.dailyState = act(s, "later");
  assert.ok(s.dailyState.waterSnoozed && s.dailyState.standSnoozed);
  assert.equal(act(s, "drink").waterSnoozed, false);
  assert.equal(act(s, "reset").standSnoozed, false);
  s.dailyState.waterRemainingSec = s.dailyState.standRemainingSec = 1;
  const { dailyState } = tick(s, false);
  assert.equal(dailyState.waterSnoozed, false);
  assert.equal(dailyState.standSnoozed, false);
});

test("old checklist and ideas migrate once into two tabs", () => {
  const old = initialState();
  old.notes[0] = { id: "today", title: "Hari Ini", content: "- [x] A\n- [ ] B" };
  old.notes[1].content = "Catatan lama";
  old.notes.push({ id: "ideas", title: "Ide", content: "Coba desain" });
  const next = restore(old);
  assert.deepEqual(next.notes.map(n => n.title), ["Checklist", "Catatan"]);
  assert.equal(next.notes[0].content, old.notes[0].content);
  assert.equal(next.notes[1].content, "Catatan lama\n\nIde\nCoba desain");
  assert.deepEqual(restore(next).notes, next.notes);
});
