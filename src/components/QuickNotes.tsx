import { useRef, useState } from "react";
import { ListChecks, PencilLine, Plus, Trash2 } from "lucide-react";
import type { Widget } from "../wellness";

export function QuickNotes({
  notes,
  onFocusChange,
  onChange,
}: {
  onFocusChange: (focused: boolean) => void;
  notes: Widget["notes"];
  onChange: (notes: Widget["notes"]) => void;
}) {
  const [tab, setTab] = useState(0);
  const [notesAsList, setNotesAsList] = useState(false);
  const list = tab === 0 || notesAsList;
  const input = useRef<HTMLInputElement>(null);
  const tasks = useRef<HTMLDivElement>(null);
  const [draft, setDraft] = useState("");
  const { content } = notes[tab];
  const lines = content.split("\n");
  const change = (value: string) =>
    onChange(notes.map((n, i) => (i === tab ? { ...n, content: value } : n)));
  return (
    <section
      className="notes"
      onFocus={() => onFocusChange(true)}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) onFocusChange(false);
      }}
    >
      <div className="row tabs">
        {notes.map((n, i) => (
          <button
            key={n.id}
            aria-pressed={tab === i}
            onClick={() => {
              setTab(i);
              setDraft("");
            }}
          >
            {n.title}
          </button>
        ))}
        {tab === 1 && (
          <button
            className="icon"
            title={list ? "Edit teks" : "Tampilkan sebagai daftar"}
            onClick={() => setNotesAsList(!notesAsList)}
          >
            {list ? <PencilLine /> : <ListChecks />}
          </button>
        )}
      </div>
      {list ? (
        <div className="checklist">
          <div className="tasks" ref={tasks}>
            {lines.map((line, i) => {
              const match = /^- \[([ xX])\] (.*)$/.exec(line);
              return (
                line.trim() && (
                  <div className="row task" key={i}>
                    <label>
                      <input
                        type="checkbox"
                        checked={!!match && match[1] !== " "}
                        onChange={(e) => {
                          lines[i] =
                            (e.target.checked ? "- [x] " : "- [ ] ") +
                            (match?.[2] ?? line);
                          change(lines.join("\n"));
                        }}
                      />
                      <span>{match?.[2] ?? line}</span>
                    </label>
                    <button
                      className="icon remove-task"
                      title="Hapus tugas"
                      aria-label={"Hapus " + (match?.[2] ?? line)}
                      onClick={() => change(lines.filter((_, j) => j !== i).join("\n"))}
                    >
                      <Trash2 />
                    </button>
                  </div>
                )
              );
            })}
          </div>
          <form
            className="row"
            onSubmit={(e) => {
              e.preventDefault();
              if (!draft.trim()) return;
              change((content ? content + "\n" : "") + "- [ ] " + draft.trim());
              setDraft("");
              input.current?.focus();
              requestAnimationFrame(() => {
                if (tasks.current) tasks.current.scrollTop = tasks.current.scrollHeight;
              });
            }}
          >
            <input
              ref={input}
              aria-label="Tugas baru"
              placeholder="Tambah tugas…"
              value={draft}
              onChange={(e) => setDraft(e.target.value)}
            />
            <button className="icon" title="Tambah tugas" disabled={!draft.trim()}>
              <Plus />
            </button>
          </form>
        </div>
      ) : (
        <textarea
          aria-label={notes[tab].title}
          key={tab}
          spellCheck={false}
          placeholder="Tulis catatan singkat…"
          value={content}
          onChange={(e) => change(e.target.value)}
        />
      )}
    </section>
  );
}
