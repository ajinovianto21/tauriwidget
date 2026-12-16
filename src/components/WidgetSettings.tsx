import type { Settings } from "../wellness";

const fields = [
  ["waterTargetMl", "Target harian (ml)", 100, 20000],
  ["waterStepMl", "Ukuran gelas (ml)", 10, 2000],
  ["waterIntervalMin", "Ingatkan minum (menit)", 1, 720],
  ["standIntervalMin", "Durasi duduk (menit)", 1, 720],
  ["standDurationSec", "Durasi berdiri (detik)", 60, 120],
  ["snoozeDurationMin", "Tunda (menit)", 1, 60],
] as const;

export function WidgetSettings({
  settings: s,
  change,
}: {
  settings: Settings;
  change: (patch: Partial<Settings>) => void;
}) {
  return (
    <section className="preferences">
      <label>
        Mulai saat masuk Windows
        <input
          type="checkbox"
          checked={s.autoStart}
          onChange={(e) => change({ autoStart: e.target.checked })}
        />
      </label>
      <label>
        Jeda saat layar penuh
        <input
          type="checkbox"
          checked={s.autoPauseFullscreen}
          onChange={(e) => change({ autoPauseFullscreen: e.target.checked })}
        />
      </label>
      <label>
        Warna aksen maskot
        <input
          type="checkbox"
          checked={s.mascotAccent}
          onChange={(e) => change({ mascotAccent: e.target.checked })}
        />
      </label>
      {fields.map(([key, label, min, max]) => (
        <label key={key}>
          {label}
          <input
            type="number"
            min={min}
            max={max}
            defaultValue={s[key]}
            onKeyDown={(e) => {
              if (e.key === "Enter") e.currentTarget.blur();
            }}
            onBlur={({ target }) => {
              const n = target.value
                ? Math.max(min, Math.min(max, Math.round(target.valueAsNumber)))
                : s[key];
              target.value = String(n);
              if (n !== s[key]) change({ [key]: n });
            }}
          />
        </label>
      ))}
      <label>
        Opasitas · {Math.round(s.opacity * 100)}%
        <input
          type="range"
          min="55"
          max="100"
          value={Math.round(s.opacity * 100)}
          onChange={(e) => change({ opacity: Number(e.target.value) / 100 })}
        />
      </label>
    </section>
  );
}
