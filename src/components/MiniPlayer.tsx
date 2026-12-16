import { useEffect, useRef, useState, type ReactNode } from "react";
import { AnimatePresence, motion } from "framer-motion";
import {
  ChevronUp,
  Moon,
  Sun,
  Droplet,
  MessageSquareQuote,
  Music2,
  Pause,
  PersonStanding,
  Pin,
  Play,
  RotateCcw,
  Settings2,
  SkipBack,
  SkipForward,
  Undo2,
  Volume1,
  Volume2,
  VolumeX,
} from "lucide-react";
import { useIslandSize, useWidget } from "../hooks/useWidget";
import { act, configure, type Settings, type Action } from "../wellness";
import { QuickNotes } from "./QuickNotes";
import { MascotIcon } from "./MascotIcon";
import { getMascotMood } from "../mascot";
import { WidgetSettings } from "./WidgetSettings";
import "./island.css";

const spring = {
  type: "spring",
  stiffness: 420,
  damping: 32,
  mass: 0.8,
} as const;
const number = new Intl.NumberFormat("id-ID");
const time = (sec: number) =>
  [Math.floor(sec / 60), sec % 60]
    .map((n) => String(n).padStart(2, "0"))
    .join(":");

function Icon({
  title,
  children,
  click,
  active,
  disabled,
}: {
  title: string;
  children: ReactNode;
  click: () => void;
  active?: boolean;
  disabled?: boolean;
}) {
  return (
    <button
      title={title}
      aria-label={title}
      className="icon"
      aria-pressed={active}
      disabled={disabled}
      onClick={click}
    >
      {children}
    </button>
  );
}

export function MiniPlayer() {
  const {
    state,
    update,
    media,
    fullscreen,
    afk,
    settingsOpen,
    setSettingsOpen,
    error,
    command,
  } = useWidget();
  const hover = useRef<number>();
  const [writing, setWriting] = useState(false);
  const expanded = state?.window.isExpanded;
  const paused =
    state?.paused || (fullscreen && state?.settings.autoPauseFullscreen);
  const standDue =
    state &&
    !paused &&
    !state.dailyState.standPaused &&
    state.dailyState.standRemainingSec === 0;
  const waterDue =
    state &&
    !paused &&
    state.dailyState.waterRemainingSec === 0 &&
    state.dailyState.waterIntakeMl < state.settings.waterTargetMl;
  const alert = standDue ? "stand" : waterDue ? "water" : "";
  const mode = expanded ? "card" : alert || "compact";
  const width = expanded ? 800 : alert ? 320 : 300;
  const height = expanded ? 264 : alert ? 56 : 40;
  useIslandSize(width, height);
  const run = (action: Action) =>
    update((p) => ({ ...p, dailyState: act(p, action) }));
  useEffect(() => {
    window.clearTimeout(hover.current);
    if (mode !== "stand" && mode !== "water") return;
    const id = window.setTimeout(
      () => run(mode === "stand" ? "snooze" : "later"),
      30000,
    );
    return () => window.clearTimeout(id);
  }, [mode]);
  if (!state) return error ? <div className="island">{error}</div> : null;
  const { settings: s, dailyState: d, window: w, notes } = state;
  const percent = Math.min(
    100,
    Math.floor((100 * d.waterIntakeMl) / s.waterTargetMl),
  );
  const cover = (
    <span className="art">
      {media?.thumbnail_base64 ? (
        <img alt="" src={media.thumbnail_base64} />
      ) : (
        <Music2 />
      )}
    </span>
  );
  const track = media?.title || "GhostLyrics";
  const playing = media?.is_playing;
  const mood = getMascotMood({
    alert,
    stretching: d.standing && !paused && !d.standPaused,
    afk,
    writing: writing && w.isExpanded && !settingsOpen,
    playing: !!playing,
  });
  const mascot = (
    <MascotIcon
      mood={mood}
      size={expanded ? 184 : alert ? 36 : 28}
      useAccent={s.mascotAccent}
    />
  );
  const step = "+" + number.format(s.waterStepMl) + " ml";
  const pauseAll = () => update((p) => ({ ...p, paused: !p.paused }));
  const expand = (isExpanded: boolean) => {
    setSettingsOpen(false);
    update((p) => ({ ...p, window: { ...p.window, isExpanded } }));
  };
  const change = async (patch: Partial<Settings>) => {
    if (
      patch.autoStart !== undefined &&
      !(await command("set_startup", { enabled: patch.autoStart }))
    )
      return;
    update((p) => configure(p, patch));
  };
  const status =
    error ||
    (state.paused
      ? "Lanjutkan pengingat"
      : paused
        ? "Jeda · layar penuh"
        : settingsOpen
          ? "Pengaturan"
          : s.autoPauseFullscreen
            ? "Jeda otomatis aktif"
            : "Pengingat aktif");
  const add = (
    <motion.button
      className="action water"
      whileTap={{ scale: 0.94 }}
      onClick={() => run("drink")}
    >
      {step}
    </motion.button>
  );
  const standActions = (
    <>
      <button className="action stand" onClick={() => run("start")}>
        Mulai
      </button>
      <button className="action" onClick={() => run("snooze")}>
        +{s.snoozeDurationMin} m
      </button>
    </>
  );
  return (
    <motion.main
      initial={false}
      transition={spring}
      className={"island " + mode}
      data-theme={s.theme}
      animate={{
        width,
        height,
        borderRadius: expanded ? 24 : 28,
      }}
      style={{ opacity: s.opacity }}
    >
      <AnimatePresence initial={false}>
        <motion.div
          key={mode}
          className="inside"
          style={{ width: width - 2, height: height - 2 }}
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.15 }}
        >
          {mode === "compact" ? (
            <button
              className="row pill"
              onClick={() => expand(true)}
              title="Buka widget"
              onMouseEnter={() => {
                hover.current = window.setTimeout(() => expand(true), 600);
              }}
              onMouseLeave={() => window.clearTimeout(hover.current)}
            >
              {mascot}
              {media?.thumbnail_base64 && cover}
              <strong>{error || track}</strong>
              {playing && (
                <span className="wave">
                  <i />
                  <i />
                  <i />
                  <i />
                </span>
              )}
              <span className={"row " + (paused ? "muted" : "water")}>
                <Droplet />
                {percent}%
              </span>
              <span
                className={
                  "row " + (paused || d.standPaused ? "muted" : "stand")
                }
              >
                <PersonStanding />
                {paused || d.standPaused ? (
                  <Pause />
                ) : (
                  Math.ceil(d.standRemainingSec / 60) + "m"
                )}
              </span>
            </button>
          ) : !expanded ? (
            <div className={"row reminder " + alert} role="status">
              {mascot}
              {standDue ? (
                <>
                  <strong>Waktunya berdiri</strong>
                  {standActions}
                </>
              ) : (
                <>
                  <strong>Waktunya minum</strong>
                  {add}
                  <button className="action" onClick={() => run("later")}>
                    Tunda
                  </button>
                </>
              )}
            </div>
          ) : (
            <>
              <div data-tauri-drag-region title="Geser widget" className="drag">
                {mascot}
              </div>
              <header className="row" data-tauri-drag-region>
                <button
                  className="status"
                  title="Jeda / lanjutkan semua pengingat"
                  onClick={pauseAll}
                >
                  <i className={paused ? "off" : ""} />
                  {status}
                </button>
                {settingsOpen && (
                  <div className="row themes" role="group" aria-label="Tema widget">
                    <button
                      aria-pressed={s.theme === "dark"}
                      onClick={() => change({ theme: "dark" })}
                    >
                      <Moon /> Hitam
                    </button>
                    <button
                      aria-pressed={s.theme === "light"}
                      onClick={() => change({ theme: "light" })}
                    >
                      <Sun /> Putih
                    </button>
                  </div>
                )}
                <Icon
                  title="Ghost Lyrics"
                  active={s.ghostLyricsEnabled}
                  click={() => command("toggle_overlay_cmd")}
                >
                  <MessageSquareQuote />
                </Icon>
                <Icon
                  title="Selalu di atas"
                  active={w.isPinned}
                  click={async () => {
                    if (await command("pin_widget", { pinned: !w.isPinned }))
                      update((p) => ({
                        ...p,
                        window: { ...p.window, isPinned: !w.isPinned },
                      }));
                  }}
                >
                  <Pin />
                </Icon>
                <Icon
                  title="Pengaturan"
                  active={settingsOpen}
                  click={() => setSettingsOpen(!settingsOpen)}
                >
                  <Settings2 />
                </Icon>
                <Icon title="Ciutkan" click={() => expand(false)}>
                  <ChevronUp />
                </Icon>
              </header>
              {settingsOpen ? (
                <>
                  <WidgetSettings settings={s} change={change} />
                  <div className="row volume">
                    Volume sistem
                    {(["down", "mute", "up"] as const).map((direction, i) => (
                      <Icon
                        key={direction}
                        title={["Kecilkan", "Bisukan", "Besarkan"][i]}
                        click={() =>
                          command("system_volume_step", { direction })
                        }
                      >
                        {[<Volume1 />, <VolumeX />, <Volume2 />][i]}
                      </Icon>
                    ))}
                  </div>
                </>
              ) : (
                <>
                  <section className="row player">
                    {cover}
                    <div className="track">
                      <strong title={track}>{track}</strong>
                      <small>{media?.artist || "Belum ada musik"}</small>
                    </div>
                    <Icon
                      title="Sebelumnya"
                      click={() => command("media_prev")}
                    >
                      <SkipBack />
                    </Icon>
                    <Icon
                      title={playing ? "Jeda" : "Putar"}
                      click={() => command("media_play_pause")}
                    >
                      {playing ? <Pause /> : <Play />}
                    </Icon>
                    <Icon
                      title="Berikutnya"
                      click={() => command("media_next")}
                    >
                      <SkipForward />
                    </Icon>
                    {media && media.duration_ms > 0 && (
                      <progress
                        value={media.position_ms}
                        max={media.duration_ms}
                      />
                    )}
                  </section>
                  <div className="wellness">
                    <section className="water">
                      <small className="row">
                        <Droplet />
                        {waterDue ? "Saatnya minum" : "Hidrasi"}
                      </small>
                      <div className="value">
                        {number.format(d.waterIntakeMl)}{" "}
                        <small>/ {number.format(s.waterTargetMl)} ml</small>
                      </div>
                      <div className="bar">
                        <motion.div
                          animate={{ width: percent + "%" }}
                          transition={spring}
                        />
                      </div>
                      <div className="row">
                        {add}
                        <Icon
                          title="Batalkan minum"
                          disabled={!d.lastDrinkMl}
                          click={() => run("undo")}
                        >
                          <Undo2 />
                        </Icon>
                      </div>
                    </section>
                    <section
                      className={
                        "stand " + (paused || d.standPaused ? "muted" : "")
                      }
                    >
                      <small className="row">
                        <PersonStanding />
                        {standDue
                          ? "Saatnya berdiri"
                          : d.standing
                            ? "Peregangan"
                            : "Jeda berdiri"}
                      </small>
                      <div className="value">{time(d.standRemainingSec)}</div>
                      <div className="row">
                        {standDue ? (
                          standActions
                        ) : (
                          <>
                            <button
                              className="action"
                              disabled={!!paused}
                              onClick={() => run("pause")}
                            >
                              {d.standPaused ? <Play /> : <Pause />}
                              {d.standPaused ? "Lanjut" : "Jeda"}
                            </button>
                            <Icon title="Atur ulang" click={() => run("reset")}>
                              <RotateCcw />
                            </Icon>
                          </>
                        )}
                      </div>
                    </section>
                  </div>
                  <QuickNotes
                    onFocusChange={setWriting}
                    notes={notes}
                    onChange={(notes) => update((p) => ({ ...p, notes }))}
                  />
                </>
              )}
            </>
          )}
        </motion.div>
      </AnimatePresence>
    </motion.main>
  );
}
