"use client";
import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { tongues } from "@/lib/tongues";
import type { Word } from "@/lib/engine";

/** The words on the two free tools. */
export const SAY = {
    speak: "Language you speak", start: "Start talking", stop: "Stop", allow: "Allow the microphone", listening: "Listening", ready: (n: number) => `Getting ready, ${n}%`, almost: "Almost ready",
    empty: "Your words will appear here. You can edit them at any time.", first: "The first time, your browser downloads a speech model of about 35 MB. After that it starts at once.",
    copy: "Copy", copied: "Copied", text: "Save .txt", subs: "Save subtitles", clear: "Clear", words: (n: number) => `${n} ${n === 1 ? "word" : "words"}`,
    noMic: "No microphone access. Allow it for this page in your browser, then press the button again.", noModel: "The speech model did not download. Check your connection and try again.", broke: "The speech engine stopped. Your text is still here. Reload the page to go on.", nothing: "No words came through. Check the language, move closer to the microphone and try again.",
    old: "This browser can\u2019t run the speech model. Update it, or use a current Chrome, Edge, Firefox or Safari.",
    pick: "Choose a file", again: "Choose another file", drop: "Drop a voice note, audio file or video here", kinds: "MP3, M4A, WAV, OGG, Opus, MP4 and more. The first 15 minutes are read.", opening: "Opening the file", reading: (n: number) => `Writing it down, ${n}%`, cancel: "Cancel",
    badFile: "Your browser can\u2019t open this kind of file. Try MP3, M4A or WAV, or use Chrome or Firefox.", tooBig: "This file is larger than 300 MB, too much for a browser. The app has no such limit.", cut: "The first 15 minutes are here. The desktop app reads recordings of any length.", silent: "No speech was found. Is the language right?", done: "Done. The file never left this device.",
};


/** The visitor's own language when we know it, else English. */
export function useTongue() {
  const [lang, set] = useState("en");
  useEffect(() => {
    const own = navigator.language.split("-")[0];
    if (tongues.some((t) => t.id === own)) set(own);
  }, []);
  return [lang, set] as const;
}
export function PickTongue({ value, onChange, disabled }: { value: string; onChange: (l: string) => void; disabled: boolean }) {
  return (
    <label className="speak"><span>{SAY.speak}</span>
      <select value={value} disabled={disabled} onChange={(e) => onChange(e.target.value)}>
        {tongues.map((t) => <option key={t.id} value={t.id}>{t.own === t.name ? t.name : `${t.name} (${t.own})`}</option>)}
      </select>
    </label>
  );
}

const two = (n: number, size = 2) => String(Math.floor(n)).padStart(size, "0");
const clock = (s: number) => `${two(s / 3600)}:${two((s / 60) % 60)}:${two(s % 60)},${two((s % 1) * 1000, 3)}`;
/** Subtitles: short lines that end where a sentence or a pause does. */
export function subtitles(words: Word[]) {
  const cues: { from: number; to: number; text: string }[] = [];
  for (const w of words) {
    const c = cues[cues.length - 1];
    if (c && !/[.?!\u0964\u3002\uff1f\uff01]$/.test(c.text) && w.start - c.to < 1 && w.end - c.from < 6 && c.text.length + w.text.length < 76) { c.text += (w.join ? "" : " ") + w.text; c.to = w.end; }
    else cues.push({ from: w.start, to: w.end, text: w.text });
  }
  return cues.map((c, i) => `${i + 1}\n${clock(c.from)} --> ${clock(c.to)}\n${c.text}\n`).join("\n");
}
export function save(name: string, text: string) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([text], { type: "text/plain;charset=utf-8" }));
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}

/** The page the words land on, with what you can do with them. */
export function Sheet({ lang, text, setText, busy, children, bar, subs, onClear, onSaved, area }: { lang: string; text: string; setText: (t: string) => void; busy: boolean; children?: ReactNode; bar?: ReactNode; subs?: () => string; onClear?: () => void; onSaved?: () => void; area?: React.Ref<HTMLTextAreaElement> }) {
  const say = SAY;
  const [said, setSaid] = useState(false);
  const own = useRef<HTMLTextAreaElement | null>(null);
  const count = useMemo(() => text.trim().split(/\s+/).filter(Boolean).length, [text]);
  useEffect(() => { if (busy && own.current) own.current.scrollTop = own.current.scrollHeight; }, [text, busy]);
  const copy = async () => {
    try { await navigator.clipboard.writeText(text); } catch { own.current?.select(); document.execCommand("copy"); }
    onSaved?.();
    setSaid(true);
    setTimeout(() => setSaid(false), 1800);
  };
  return (
    <div className="sheet-in">
      {bar}
      <div className="page">
        <textarea
          ref={(el) => { own.current = el; if (typeof area === "function") area(el); else if (area) area.current = el; }}
          lang={lang} dir="auto" spellCheck={false} readOnly={busy} aria-label={say.empty} value={text} onChange={(e) => setText(e.target.value)}
        />
        {!text && <p className="hint" aria-hidden="true">{say.empty}</p>}
      </div>
      {children}
      <div className="tools">
        <button type="button" disabled={!text} onClick={copy} aria-live="polite">{said ? say.copied : say.copy}</button>
        <button type="button" disabled={!text} onClick={() => { save("whisprtypr.txt", text); onSaved?.(); }}>{say.text}</button>
        {subs && <button type="button" disabled={!text || busy} onClick={() => save("whisprtypr.srt", subs())}>{say.subs}</button>}
        <button type="button" disabled={!text || busy} onClick={() => { setText(""); onClear?.(); }}>{say.clear}</button>
        <span>{say.words(count)}</span>
      </div>
    </div>
  );
}
