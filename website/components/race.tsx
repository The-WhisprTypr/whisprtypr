"use client";
import { useCallback, useEffect, useRef, useState, type CSSProperties, type KeyboardEvent } from "react";
import { canListen, Engine, line, type Word } from "@/lib/engine";
import { Copy } from "./copy";
import { Icon } from "./icons";
import { SAY } from "./race-words";

type Tongue = "en" | "es";
/** When each word landed, in seconds, and how long the whole sentence took. */
type Lap = { at: number[]; total: number };
type Step = "type" | "say" | "asking" | "loading" | "saying" | "reading" | "ending" | "done";

const TEXT: Record<Tongue, string[]> = {
  en: "Can we move the meeting to Thursday? I need one more day to finish the last page.".split(" "),
  es: "¿Podemos mover la reunión al jueves? Necesito un día más para terminar la última página.".split(" "),
};
/** Without capitals, punctuation and accents: nobody should lose a race over an accent. */
const plain = (s = "") => s.normalize("NFD").toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");
const split = (s: string) => s.trim().split(/\s+/).filter(Boolean);
/** People start again or say something else first. This finds the stretch that is most like the sentence, or nothing. */
function attempt(said: Word[], text: string[]): Word[] | null {
  const want = text.map(plain), n = want.length;
  let best: Word[] | null = null, top = 0;
  for (let i = 0; i < said.length; i++) {
    let row = new Array<number>(n + 1).fill(0);
    for (let j = i; j < Math.min(said.length, i + Math.ceil(n * 1.4)); j++) {
      const w = plain(said[j].text), next = [0];
      for (let k = 1; k <= n; k++) next[k] = w === want[k - 1] ? row[k - 1] + 1 : Math.max(row[k], next[k - 1]);
      row = next;
      // Words that match count, words that don't belong cost a little. A later attempt wins a tie.
      const score = row[n] - Math.max(0, j - i + 1 - n) * 0.5 - (w === want[n - 1] ? 0 : 0.4) + (plain(said[i].text) === want[0] ? 0.4 : 0);
      if (score >= top) { top = score; best = said.slice(i, j + 1); }
    }
  }
  if (best && top >= n * 0.5 && best.length >= n * 0.7) return best;
  // An accent or another spelling: right length, few exact matches.
  return said.length >= n * 0.75 && said.length <= n * 1.35 ? said : null;
}
const now = () => performance.now() / 1000;

/** The visitor types a sentence, then says it. Both are replayed side by side, at the speed they really had. */
export function Race() {
  const say = SAY;
  const [lang, setLang] = useState<Tongue>("en");
  const [step, setStep] = useState<Step>("type");
  const [typed, setTyped] = useState("");
  const [note, setNote] = useState("");
  const [share, setShare] = useState(0);
  const [heard, setHeard] = useState("");
  const [laps, setLaps] = useState<{ keys?: Lap; voice?: Lap }>({});
  const [round, setRound] = useState(0);
  const [able, setAble] = useState(true);
  const engine = useRef<Engine | null>(null);
  const box = useRef<HTMLTextAreaElement>(null);
  const meter = useRef<HTMLElement>(null);
  const live = useRef({ start: 0, at: [] as number[], words: [] as Word[], last: 0, step: "type" as Step });
  const text = TEXT[lang], n = text.length;
  const go = (s: Step) => { live.current.step = s; setStep(s); };

  useEffect(() => { setAble(canListen()); return () => engine.current?.quit(); }, []);

  const reset = (l: Tongue = lang) => {
    engine.current?.closeMic();
    live.current = { start: 0, at: [], words: [], last: 0, step: "type" };
    setLang(l); setTyped(""); setNote(""); setHeard(""); setLaps({}); go("type");
  };

  /* Round one: the keyboard */
  const typing = (value: string) => {
    const c = live.current, words = split(value);
    if (!value) { c.start = 0; c.at = []; } else if (!c.start) c.start = now();
    while (c.at.length < Math.min(words.length - 1, n - 1)) c.at.push(now() - c.start);
    setTyped(value);
    const long = value.length >= text.join(" ").length * 0.8;
    if (long && plain(words[words.length - 1]) === plain(text[n - 1])) typedAll();
  };
  const typedAll = () => {
    const c = live.current, total = now() - c.start;
    while (c.at.length < n) c.at.push(total);
    setLaps({ keys: { at: c.at, total } });
    go("say");
  };
  const enter = (e: KeyboardEvent) => { if (e.key === "Enter") { e.preventDefault(); if (split(typed).length >= n - 1) typedAll(); } };

  /* Round two: the voice. Time runs from the start of the first word to the end of the last one. */
  const finish = useCallback((lap: Lap) => { setLaps((l) => ({ ...l, voice: lap })); setRound((r) => r + 1); go("done"); }, []);
  const saidAll = useCallback(async () => {
    const c = live.current;
    if (c.step !== "saying") return;
    go("ending");
    await engine.current?.stop();
    engine.current?.closeMic();
    const w = attempt(c.words, text), m = w?.length ?? 0;
    if (!w) { setNote(say.again); setHeard(""); go("say"); return; }
    setHeard(line(w));
    const from = w[0].start;
    finish({ at: text.map((_, i) => w[Math.max(0, Math.min(m, Math.round(((i + 1) / n) * m)) - 1)].end - from), total: w[m - 1].end - from });
  }, [finish, n, say.again, text]);
  useEffect(() => {
    if (step !== "saying") return;
    const t = setInterval(() => { const c = live.current; if (now() - c.last > 1.3 && attempt(c.words, text)) void saidAll(); }, 200);
    return () => clearInterval(t);
  }, [step, text, saidAll]);

  const speak = async () => {
    setNote("");
    setHeard("");
    const e = (engine.current ??= new Engine({
      words: (all) => { const c = live.current; c.words = all; c.last = now(); setHeard(line(all)); },
      level: (v) => { if (meter.current) meter.current.style.transform = `scale(${1 + Math.min(1, v * 9)})`; },
      failed: () => { engine.current?.quit(); engine.current = null; setNote(say.noModel); go("say"); },
    }));
    go("asking");
    try { await e.openMic(); } catch { setNote(say.noMic); go("say"); return; }
    setShare(0);
    go("loading");
    try { await e.load(lang, setShare); } catch { e.closeMic(); setNote(say.noModel); go("say"); return; }
    live.current.words = [];
    e.start(lang);
    go("saying");
  };
  const readOut = () => { setNote(""); setHeard(""); live.current.start = now(); go("reading"); };
  const readAll = () => { const total = Math.max(0.5, now() - live.current.start); finish({ at: text.map((_, i) => ((i + 1) / n) * total), total }); };

  const words = split(typed), slips = laps.keys ? text.filter((t, i) => plain(t) !== plain(words[i])).length : 0;
  const { keys, voice } = laps;
  const kpm = keys ? (n / keys.total) * 60 : 0, vpm = voice ? (n / voice.total) * 60 : 0, times = kpm ? vpm / kpm : 0;
  const lane = (name: string, lap: Lap, mine?: boolean) => (
    <div className={`lane${mine ? " mine-lane" : ""}`} style={{ "--all": `${lap.total}s`, "--long": lap.total / Math.max(keys?.total ?? 1, voice?.total ?? 1) } as CSSProperties}>
      <div><b>{name}</b><strong>{say.seconds(lap.total)}</strong></div>
      <p lang={lang}>{text.map((w, i) => <span key={i} style={{ animationDelay: `${lap.at[i]}s` }}>{w} </span>)}</p>
      <i aria-hidden="true" />
    </div>
  );

  return (
    <div className="race">
      <div className="race-top">
        <div className="tabs" role="group" aria-label={say.which}>{(["en", "es"] as const).map((l) => <button type="button" key={l} lang={l} aria-pressed={l === lang} disabled={step === "asking" || step === "loading" || step === "ending"} onClick={() => l !== lang && reset(l)}>{l === "en" ? "English" : "Español"}</button>)}</div>
        {step !== "done" && <p role="status">{step === "type" ? say.first : step === "saying" || step === "ending" ? say.listening : step === "reading" ? say.timing : say.second}</p>}
      </div>

      {step === "done" && keys && voice ? (
        <div className="finish">
          <div key={round}>{lane(say.keys, keys)}{lane(say.voice, voice, true)}</div>
          <div className="verdict" role="status">
            <h3>{times > 1.1 ? say.won(times) : times < 0.9 ? say.lost : say.tie}</h3>
            <p>{say.sum(kpm, vpm)} {say.slips(slips)}</p>
            {heard && <p className="heard">{say.heard} <span lang={lang}>{heard}</span></p>}
          </div>
          <div className="act left"><button type="button" className="btn" onClick={() => setRound((r) => r + 1)}>{say.replay}</button><Copy text={say.result(Math.round(kpm), Math.round(vpm))} label={say.share} /><button type="button" className="btn quiet small" onClick={() => reset()}>{say.restart}</button></div>
        </div>
      ) : (
        <>
          <p className="line" lang={lang}>{text.map((w, i) => {
            const past = step === "type" ? i < words.length - 1 || (i === words.length - 1 && plain(words[i]) === plain(w)) : false;
            return <span key={i} className={past ? (plain(words[i]) === plain(w) ? "ok" : "slip") : step === "type" && i === Math.max(0, words.length - 1) ? "at" : undefined}>{w} </span>;
          })}</p>
          {step === "type" ? (
            <textarea ref={box} rows={2} lang={lang} value={typed} placeholder={say.box} aria-label={say.box} onChange={(e) => typing(e.target.value)} onKeyDown={enter} onPaste={(e) => e.preventDefault()} onDrop={(e) => e.preventDefault()} autoComplete="off" autoCorrect="off" autoCapitalize="off" spellCheck={false} />
          ) : (
            <div className="turn">
              {keys && <p className="first-lap"><b>{say.keys}</b> {say.seconds(keys.total)}</p>}
              {step === "saying" || step === "reading" || step === "ending" ? (
                <div className="act left"><span className="ear" aria-hidden="true"><i ref={meter} /><Icon name="mic" size={24} /></span><button type="button" className="btn" disabled={step === "ending"} onClick={step === "reading" ? readAll : saidAll}>{say.stop}</button></div>
              ) : (
                <div className="act left">
                  {able && <button type="button" className="talk" aria-disabled={step !== "say"} onClick={() => step === "say" && speak()}>{step === "loading" && <i className="fill" style={{ transform: `scaleX(${share})` }} />}<span><Icon name="mic" size={22} />{step === "asking" ? say.allow : step === "loading" ? say.loading(Math.round(share * 100)) : say.mic}</span></button>}
                  <button type="button" className="aloud" disabled={step !== "say"} onClick={readOut}>{say.aloud}</button>
                </div>
              )}
              <p className="said" role="status">{note || (step === "saying" || step === "ending" ? <span lang={lang}>{heard}</span> : able && step !== "reading" ? say.size : "")}</p>
            </div>
          )}
        </>
      )}
    </div>
  );
}
