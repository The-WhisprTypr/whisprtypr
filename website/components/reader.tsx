"use client";
import { useEffect, useRef, useState, type DragEvent } from "react";
import { canRead, Engine, line, type Word } from "@/lib/engine";
import { Icon } from "./icons";
import { PickTongue, SAY, Sheet, subtitles, useTongue } from "./sheet";

const RATE = 16000, MINUTES = 15, MOST = 300e6;

/** Any sound the browser can open, as one channel at 16 kHz. Video files work too: only their sound is used. */
async function sound(file: File) {
  const ctx = new OfflineAudioContext(1, 1, RATE);
  const got = await ctx.decodeAudioData(await file.arrayBuffer());
  const n = Math.min(got.length, RATE * 60 * MINUTES), out = new Float32Array(n);
  for (let c = 0; c < got.numberOfChannels; c++) {
    const ch = got.getChannelData(c);
    for (let i = 0; i < n; i++) out[i] += ch[i] / got.numberOfChannels;
  }
  return { pcm: out, cut: got.length > n };
}
/** A new line after a pause of two seconds or more. */
const paragraphs = (words: Word[]) => {
  const parts: Word[][] = [];
  words.forEach((w, i) => { if (!i || w.start - words[i - 1].end > 2) parts.push([]); parts[parts.length - 1].push(w); });
  return parts.map(line).join("\n\n");
};

/** A recording in, text and subtitles out, all inside the browser. */
export function Reader() {
  const say = SAY;
  const [lang, setLang] = useTongue();
  const [step, setStep] = useState<"idle" | "loading" | "opening" | "reading">("idle");
  const [share, setShare] = useState(0);
  const [text, setText] = useState("");
  const [name, setName] = useState("");
  const [note, setNote] = useState("");
  const [over, setOver] = useState(false);
  const [able, setAble] = useState(true);
  const engine = useRef<Engine | null>(null);
  const words = useRef<Word[]>([]);
  const last = useRef<File | null>(null);
  const input = useRef<HTMLInputElement>(null);
  const busy = step !== "idle";

  useEffect(() => { setAble(canRead()); return () => engine.current?.quit(); }, []);

  const read = async (file: File, l = lang) => {
    last.current = file;
    setName(file.name);
    setNote("");
    setText("");
    words.current = [];
    if (file.size > MOST) { setNote(say.tooBig); return; }
    setStep("opening");
    let got: Awaited<ReturnType<typeof sound>>;
    try { got = await sound(file); } catch { setStep("idle"); setNote(say.badFile); return; }
    const e = (engine.current ??= new Engine({ words() {}, level() {}, failed() {} }));
    setStep("loading");
    setShare(0);
    try { await e.load(l, setShare); } catch { if (engine.current !== e) return; e.quit(); engine.current = null; setStep("idle"); setNote(say.noModel); return; }
    if (engine.current !== e) return;
    setStep("reading");
    setShare(0);
    try {
      await e.read(l, got.pcm, (all, done) => { words.current = all; setText(paragraphs(all)); setShare(done); });
    } catch { if (engine.current !== e) return; e.quit(); engine.current = null; setStep("idle"); setNote(say.broke); return; }
    setStep("idle");
    setNote(!words.current.length ? say.silent : got.cut ? say.cut : say.done);
  };
  const cancel = () => { engine.current?.quit(); engine.current = null; setStep("idle"); };
  const drop = (e: DragEvent) => { e.preventDefault(); setOver(false); const f = e.dataTransfer.files[0]; if (f && !busy) void read(f); };

  const percent = Math.round(share * 100);
  return (
    <div className="desk scene plain-desk">
      <Sheet
        lang={lang} text={text} setText={setText} busy={busy} subs={() => subtitles(words.current)} onClear={() => { setNote(""); setName(""); }}
        bar={
          <>
            <div className="top"><PickTongue value={lang} disabled={busy} onChange={(l) => { setLang(l); if (last.current && name) void read(last.current, l); }} /></div>
            <div className={`dropzone${over ? " over" : ""}`} onDragOver={(e) => { e.preventDefault(); setOver(true); }} onDragLeave={() => setOver(false)} onDrop={drop}>
              {busy && <i className="fill" style={{ transform: `scaleX(${step === "opening" ? 0 : share})` }} />}
              <Icon name="file" size={26} />
              <p><b>{name || say.drop}</b><span role="status">{step === "opening" ? say.opening : step === "loading" ? (percent < 99 ? say.ready(percent) : say.almost) : step === "reading" ? say.reading(percent) : !able ? say.old : note || say.kinds}</span></p>
              <input ref={input} type="file" accept="audio/*,video/*,.opus,.ogg,.oga,.m4a,.amr,.mkv" hidden onChange={(e) => { const f = e.target.files?.[0]; e.target.value = ""; if (f) void read(f); }} />
              {busy ? <button type="button" className="btn quiet" onClick={cancel}>{say.cancel}</button> : <button type="button" className="btn" disabled={!able} onClick={() => input.current?.click()}>{name ? say.again : say.pick}</button>}
            </div>
          </>
        }
      />
    </div>
  );
}
