import { memo } from "react";
import type { MascotMood } from "../mascot";
import "./mascot.css";

// Square viewports in the supplied 2336 × 1752 transparent sprite sheet.
const poses = {
  idle: "379 880 810 810",
  notes: "379 880 810 810",
  thirsty: "0 94 784 784",
  stretch: "781 100 780 780",
  music: "1550 94 790 790",
  sleep: "1180 888 810 810",
} satisfies Record<MascotMood, string>;

interface MascotProps {
  mood: MascotMood;
  size: number;
  useAccent: boolean;
}

export const MascotIcon = memo(function MascotIcon({
  mood,
  size,
  useAccent,
}: MascotProps) {
  return (
    <span
      className="mascot"
      style={{ width: size, height: size }}
      data-mood={mood}
      data-accent={useAccent}
      aria-hidden="true"
    >
      <svg
        key={mood}
        viewBox={poses[mood]}
        overflow="hidden"
        xmlns="http://www.w3.org/2000/svg"
      >
        <image href="/mascot-poses.png" width="2336" height="1752" />
        {(mood === "idle" || mood === "notes") && (
          <g className="mascot-blink">
            <ellipse cx="699" cy="1242" rx="27" ry="33" fill="white" />
            <ellipse cx="848" cy="1237" rx="27" ry="33" fill="white" />
            <path
              d="M679 1246 q20 15 40 0 M828 1241 q20 15 40 0"
              stroke="black"
              strokeWidth="9"
              strokeLinecap="round"
              fill="none"
            />
          </g>
        )}
      </svg>
    </span>
  );
});
