"use client";
import { useEffect, useRef, useState } from "react";
import { Icon } from "./icons";

/** Counts up through `length` steps, only while the element is on screen. */
function useSteps(length: number, ms: number) {
  const ref = useRef<HTMLDivElement>(null);
  const [step, setStep] = useState(0);
  useEffect(() => {
    if (matchMedia("(prefers-reduced-motion:reduce)").matches) return;
    let timer = 0;
    const sight = new IntersectionObserver(([e]) => {
      clearInterval(timer);
      if (e.isIntersecting) timer = window.setInterval(() => setStep((s) => (s + 1) % length), ms);
    });
    sight.observe(ref.current!);
    return () => { clearInterval(timer); sight.disconnect(); };
  }, [length, ms]);
  return [ref, step] as const;
}

const HELLO = [
  ["How are you?", "en", "English"], ["Wie geht\u2019s?", "de", "Deutsch"], ["¿Cómo estás?", "es", "Español"], ["كيف حالك؟", "ar", "العربية"],
  ["कैसे हो?", "hi", "हिन्दी"], ["元気ですか", "ja", "日本語"], ["Ça va ?", "fr", "Français"], ["Nasılsın?", "tr", "Türkçe"],
] as const;

export function Languages() {
  const [ref, step] = useSteps(HELLO.length, 1900);
  return (
    <div className="hello" ref={ref} aria-hidden="true">
      <div className="roll" style={{ transform: `translateY(${-step * 1.5}em)` }}>
        {HELLO.map(([t, l], i) => <p key={l} lang={l} className={i === step ? "now" : undefined}>{t}</p>)}
      </div>
      <span lang={HELLO[step][1]}>{HELLO[step][2]}</span>
    </div>
  );
}

const COMMANDS = [["undo that", "Ctrl", "Z"], ["select all", "Ctrl", "A"], ["press enter", "Enter"]] as const;

export function Commands() {
  const [ref, step] = useSteps(COMMANDS.length, 2400);
  const [say, ...keys] = COMMANDS[step];
  return (
    <div className="cmd" ref={ref} aria-hidden="true">
      <p key={say}>&ldquo;{say}&rdquo;</p>
      <div key={step}>{keys.map((k) => <kbd key={k}>{k}</kbd>)}</div>
    </div>
  );
}

export function Offline() {
  const [on, setOn] = useState(true);
  return (
    <div className={`wifi${on ? "" : " none"}`}>
      <div className="big"><Icon name="wifi" size={104} /></div>
      <button type="button" role="switch" aria-checked={on} onClick={() => setOn(!on)}><span>Wi-Fi {on ? "on" : "off"}</span><i /></button>
      <p aria-live="polite">{on ? "Go on, switch it off." : "Still typing. It never needed it."}</p>
    </div>
  );
}
