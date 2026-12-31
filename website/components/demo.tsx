"use client";
import { useCallback, useEffect, useRef, useState, type KeyboardEvent, type PointerEvent, type ReactNode } from "react";
import { canListen, Engine, LANGS, line, type Lang } from "@/lib/engine";
import { voice } from "@/lib/voice";
import { Icon } from "./icons";
import { Strands } from "./strands";

type App = { id: string; tab: string; icon: "message" | "mail" | "code" | "note" | "mic"; title: string; text: string; lang?: string; before?: ReactNode; after?: ReactNode };

const APPS: App[] = [
  {
    id: "message", tab: "Message", icon: "message", title: "Sam", text: "Running ten minutes late, start without me.",
    before: <div className="chat"><p>Table for six is ready 🎉</p><p className="me">Amazing, thank you</p><p>Are you close?</p></div>,
  },
  {
    id: "email", tab: "Email", icon: "mail", title: "New message", text: "Hi Nadia, the draft is ready. Can you check page two before Friday? I changed the ending.",
    before: <dl className="mail"><div><dt>To</dt><dd>Nadia Klein</dd></div><div><dt>Subject</dt><dd>The new draft</dd></div></dl>,
  },
  {
    id: "code", tab: "Code", icon: "code", title: "utils.py", text: "Refactor @utils.py and add a test for an empty list.",
    before: <pre className="src"><b>def</b> average(numbers):{"\n"}    total = sum(numbers){"\n"}    <b>return</b> total / len(numbers)</pre>,
  },
  {
    id: "note", tab: "Español", icon: "note", title: "Notas", text: "Mañana va a llover, no olvides el paraguas.", lang: "es",
    before: <p className="day" lang="es">Para mañana</p>,
  },
];
const OWN: App = { id: "own", tab: "Your voice", icon: "mic", title: "Your voice", text: "" };

type Mode = "show" | "asking" | "loading" | "mine";

export function Demo() {
  const [index, setIndex] = useState(0);
  const [typed, setTyped] = useState(APPS[0].text);
  const [live, setLive] = useState(false);
  const [mode, setMode] = useState<Mode>("show");
  const [lang, setLang] = useState<Lang>("en");
  const [share, setShare] = useState(0);
  const [note, setNote] = useState("");
  const [held, setHeld] = useState(false);
  const [able, setAble] = useState(false);
  const engine = useRef<Engine | null>(null);
  const peak = useRef(0.05);
  const s = useRef({ mode: "show" as Mode, held: false, lang: "en" as Lang, turn: 0, any: false });

  const own = mode !== "show";
  const app = own ? OWN : APPS[index];
  const go = (m: Mode) => { s.current.mode = m; setMode(m); };

  /* The scripted loop: say it, and the words land while it is being said. */
  useEffect(() => {
    if (own) return;
    if (matchMedia("(prefers-reduced-motion:reduce)").matches) { setTyped(APPS[index].text); return; }
    const words = APPS[index].text.split(" ");
    let frame = 0, timer = 0, start = 0, shown = 0;
    const pace = 0.24;
    setTyped("");
    const tick = (now: number) => {
      start ||= now;
      const t = (now - start) / 1000 - 0.45;
      voice.level = voice.pretend(now / 1000);
      const n = Math.max(0, Math.min(words.length, Math.floor(t / pace)));
      if (n !== shown) setTyped(words.slice(0, (shown = n)).join(" "));
      if (n < words.length) { frame = requestAnimationFrame(tick); return; }
      voice.speaking = false;
      setLive(false);
      timer = window.setTimeout(() => setIndex((i) => (i + 1) % APPS.length), 2600);
    };
    timer = window.setTimeout(() => {
      voice.speaking = true;
      setLive(true);
      frame = requestAnimationFrame(tick);
    }, 700);
    return () => { cancelAnimationFrame(frame); clearTimeout(timer); voice.speaking = false; setLive(false); };
  }, [index, own]);

  /* The visitor's own voice */
  const down = useCallback(() => {
    const c = s.current;
    if (c.mode !== "mine" || c.held) return;
    c.held = true;
    c.turn++;
    c.any = false;
    peak.current = 0.05;
    setHeld(true);
    setLive(true);
    setTyped("");
    setNote("");
    voice.speaking = true;
    voice.level = 0;
    engine.current!.start(c.lang);
  }, []);
  const up = useCallback(async () => {
    const c = s.current;
    if (!c.held) return;
    c.held = false;
    setHeld(false);
    setLive(false);
    voice.speaking = false;
    const turn = c.turn;
    await engine.current!.stop();
    if (turn !== s.current.turn) return;
    setNote(c.any ? "That ran on this device. Turn your Wi-Fi off and try again: it still works." : "No words came through. Hold a little longer and speak up.");
  }, []);

  useEffect(() => {
    setAble(canListen());
    const hold = (e: globalThis.KeyboardEvent) => {
      if (s.current.mode === "mine" && e.altKey && e.shiftKey && e.code === "KeyS") { e.preventDefault(); if (!e.repeat) down(); }
    };
    const lift = (e: globalThis.KeyboardEvent) => { if (/^(KeyS|Alt|Shift)/.test(e.code)) void up(); };
    const away = () => void up();
    addEventListener("keydown", hold);
    addEventListener("keyup", lift);
    addEventListener("blur", away);
    return () => {
      removeEventListener("keydown", hold);
      removeEventListener("keyup", lift);
      removeEventListener("blur", away);
      engine.current?.closeMic();
    };
  }, [down, up]);

  const mine = async (l: Lang) => {
    s.current.lang = l;
    setLang(l);
    setNote("");
    setTyped("");
    engine.current ??= new Engine({
      words: (all) => { s.current.any = all.length > 0; setTyped(line(all)); },
      level: (v) => { peak.current = Math.max(peak.current * 0.998, v, 0.03); voice.level = Math.pow(v / peak.current, 0.7); },
      failed: () => setNote("The speech engine stopped. Reload the page to try again."),
    });
    go("asking");
    try {
      await engine.current.openMic();
    } catch {
      go("show");
      setNote("No microphone access. Allow it for this page in your browser, then try again.");
      return;
    }
    go("loading");
    setShare(0);
    try {
      await engine.current.load(l, setShare);
    } catch {
      engine.current.closeMic();
      go("show");
      setNote("The speech model did not download. Check your connection and try again.");
      return;
    }
    go("mine");
  };
  const leave = (to = 0) => {
    engine.current?.closeMic();
    voice.speaking = false;
    setNote("");
    setIndex(to);
    go("show");
  };

  const press = (e: PointerEvent<HTMLButtonElement>) => {
    if (e.button) return;
    try { e.currentTarget.setPointerCapture(e.pointerId); } catch {}
    down();
  };
  const isKey = (e: KeyboardEvent) => e.code === "Space" || e.code === "Enter";
  const hint = mode === "asking" ? "Your browser is asking for the microphone." : mode === "loading" ? "One download of about 35 MB. Your voice is never uploaded." : "Hold the button and say anything. Your voice stays on this page.";

  return (
    <div className="demo" id="demo">
      <div className="scene">
        <Strands through=".mid, .win" />
        <div className="mid" aria-hidden="true"><Icon name="mic" size={26} /></div>
        <div className={`win${live ? " on" : ""}`} id="win">
          <div className="bar"><i /><i /><i /><span lang={app.lang}>{app.title}</span></div>
          <div className={`view ${app.id}`} key={app.id}>
            {own ? (
              <div className="langs" role="group" aria-label="Language you will speak">
                {LANGS.map((l) => <button type="button" key={l.id} lang={l.id} aria-pressed={l.id === lang} disabled={mode === "asking" || mode === "loading"} onClick={() => l.id !== lang && mine(l.id)}>{l.name}</button>)}
              </div>
            ) : app.before}
            <p className="type" lang={own ? lang : app.lang} aria-live={own ? "polite" : "off"}>
              {typed || (own ? <em>{hint}</em> : "")}{(typed || !own) && <s />}
            </p>
          </div>
          <div className={`pill${live ? " show" : ""}`} aria-hidden="true"><b><u /><u /><u /><u /><u /></b>Recording</div>
        </div>
      </div>

      <div className="pick">
        <div className="tabs" role="group" aria-label="Where to type">
          {APPS.map((a, i) => <button type="button" key={a.id} lang={a.lang} aria-pressed={!own && i === index} onClick={() => (own ? leave(i) : setIndex(i))}><Icon name={a.icon} size={18} />{a.tab}</button>)}
        </div>
        {own ? (
          <button
            type="button" className={`hold${held ? " down" : ""}`} aria-disabled={mode !== "mine"}
            onPointerDown={press} onPointerUp={up} onPointerCancel={up} onLostPointerCapture={up} onBlur={up} onContextMenu={(e) => e.preventDefault()}
            onKeyDown={(e) => { if (isKey(e)) { e.preventDefault(); if (!e.repeat) down(); } }} onKeyUp={(e) => { if (isKey(e)) { e.preventDefault(); void up(); } }}
          >
            {mode === "loading" && <span className="fill" style={{ transform: `scaleX(${share})` }} />}
            <span>{mode === "asking" ? "Allow the microphone" : mode === "loading" ? (share < 0.99 ? `Getting ready, ${Math.round(share * 100)}%` : "Almost ready") : held ? "Listening" : "Hold to talk"}</span>
          </button>
        ) : able ? (
          <button type="button" className="mine" onClick={() => mine("en")}><Icon name="mic" size={18} />Try it with your voice</button>
        ) : null}
      </div>
      <p className="note" role="status">{note}</p>
    </div>
  );
}
