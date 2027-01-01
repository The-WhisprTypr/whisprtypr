"use client";
import { useCallback, useEffect, useRef, useState } from "react";
import { canListen, Engine, line, type Word } from "@/lib/engine";
import { TIGHT } from "@/lib/tongues";
import { voice } from "@/lib/voice";
import { Icon } from "./icons";
import { PickTongue, SAY, Sheet, useTongue } from "./sheet";
import { Strands } from "./strands";

type Mode = "idle" | "asking" | "loading" | "on" | "ending";

/** Voice typing in the browser: press, talk, and the words land in a text box. */
export function Writer() {
  const say = SAY;
  const [lang, setLang] = useTongue();
  const [mode, setMode] = useState<Mode>("idle");
  const [text, setText] = useState("");
  const [share, setShare] = useState(0);
  const [note, setNote] = useState("");
  const [able, setAble] = useState(true);
  const engine = useRef<Engine | null>(null);
  const box = useRef<HTMLTextAreaElement | null>(null);
  const peak = useRef(0.05);
  const kept = useRef(true);
  const at = useRef({ before: "", after: "", any: false, lang: "en" });

  useEffect(() => { setAble(canListen()); return () => { engine.current?.quit(); voice.speaking = false; }; }, []);
  useEffect(() => {
    const ask = (e: BeforeUnloadEvent) => { if (!kept.current) e.preventDefault(); };
    addEventListener("beforeunload", ask);
    return () => removeEventListener("beforeunload", ask);
  }, []);

  const put = (words: Word[]) => {
    const { before, after, lang: l } = at.current;
    const said = line(words);
    const gap = TIGHT.has(l) ? "" : " ";
    at.current.any = words.length > 0;
    if (said) kept.current = false;
    setText(before + (said && before && !/\s$/.test(before) ? gap : "") + said + (said && after && !/^\s/.test(after) ? gap : "") + after);
  };

  const stop = useCallback(async (l?: string) => {
    setMode((m) => (m === "on" ? "ending" : m));
    voice.speaking = false;
    await engine.current?.stop();
    engine.current?.closeMic();
    setMode("idle");
    setNote(at.current.any ? "" : l ?? "");
  }, []);

  const start = async () => {
    setNote("");
    engine.current ??= new Engine({
      words: (w) => put(w),
      level: (v) => { peak.current = Math.max(peak.current * 0.998, v, 0.03); voice.level = Math.pow(v / peak.current, 0.7); },
      failed: () => { engine.current?.quit(); engine.current = null; voice.speaking = false; setMode("idle"); setNote(say.broke); },
    });
    const e = engine.current;
    setMode("asking");
    try { await e.openMic(); } catch { setMode("idle"); setNote(say.noMic); return; }
    setMode("loading");
    setShare(0);
    try { await e.load(lang, setShare); } catch { e.closeMic(); setMode("idle"); setNote(say.noModel); return; }
    if (engine.current !== e) return;
    const el = box.current, from = el?.selectionStart ?? text.length, to = el?.selectionEnd ?? text.length;
    at.current = { before: text.slice(0, from), after: text.slice(to), any: false, lang };
    peak.current = 0.05;
    voice.speaking = true;
    e.start(lang);
    setMode("on");
  };

  const busy = mode !== "idle";
  const press = () => (mode === "on" ? stop(say.nothing) : mode === "idle" ? start() : undefined);
  return (
    <div className="desk scene">
      <Strands through=".desk .sheet-in" />
      <Sheet
        lang={lang} text={text} setText={(t) => { kept.current = !t; setText(t); }} busy={busy} area={box} onSaved={() => { kept.current = true; }}
        bar={<div className="top"><PickTongue value={lang} onChange={setLang} disabled={busy} /><span className={`live${mode === "on" ? " on" : ""}`} role="status">{mode === "on" ? say.listening : ""}</span></div>}
      >
        <div className="speakup">
          <button type="button" className={`talk${mode === "on" ? " on" : ""}`} disabled={!able} aria-disabled={busy && mode !== "on"} onClick={press}>
            {mode === "loading" && <i className="fill" style={{ transform: `scaleX(${share})` }} />}
            <span><Icon name="mic" size={22} />{mode === "asking" ? say.allow : mode === "loading" ? (share < 0.99 ? say.ready(Math.round(share * 100)) : say.almost) : mode === "on" || mode === "ending" ? say.stop : say.start}</span>
          </button>
          <p role="status">{!able ? say.old : note || (text || mode === "on" ? "" : say.first)}</p>
        </div>
      </Sheet>
    </div>
  );
}
