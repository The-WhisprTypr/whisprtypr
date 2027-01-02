import type { ReactNode } from "react";
import { A } from "@/components/link";
import creem from "./creem.json";
import { GITHUB, REFUND } from "./site";

/** Creem opens a fresh checkout at this address. Its confirmation page and e-mail show the licence key. */
export const checkout = (product: string) => `https://www.creem.io/payment/${product}`;

/** `creem` is the product in Creem, from creem.json, which the app reads too. */
export const plans = [
  { id: "free", name: "Free", price: 0, per: "forever", who: "No card, no account, no word limit", line: "Dictate as much as you like, offline.", creem: "", points: ["Unlimited dictation, in every app", "75 languages, each in its own script", "Your own names, words and snippets", "Spoken punctuation in nine languages", "Grammar check and history", "Works with no internet"] },
  { id: "pro", name: "Pro", price: 39, per: "once", who: "One person, three computers", line: "The whole app, yours to keep.", creem: creem.pro.product, points: ["Everything in Free", "Every offline speech model, small and large", "Live typing, word by word", "Meetings: live transcript, notes and a summary", "Recordings, videos and voice notes to text", "Voice commands and code dictation", "Built-in AI clean-up, no key needed", "A writing style for each app", "Live translation into more than 90 languages, offline", "Larger AIs and cloud models, with your own keys", "All future updates"] },
  { id: "team", name: "Team", price: 99, per: "once", who: "Five people, fifteen computers", line: "Pro for everyone, one key.", creem: creem.team.product, points: ["Everything in Pro, for five people", "Less than $20 a person", "One key to share, one bill"] },
];

export const leaves: [string, string][] = [
  ["Typing with a model on your computer", "Nothing you say"],
  ["A cloud model, if you pick one", "Your audio, to the provider you chose"],
  ["The built-in AI clean-up, if you turn it on", "Nothing. It runs on your computer"],
  ["Another AI, if you connect one", "The text, to the provider you chose"],
  ["A meeting, if you write one down", "Nothing. Only if you ask for a summary or an answer: the text, to the AI you connected"],
  ["Translation on your computer", "Nothing. It runs on your computer"],
  ["Translation online, if you choose it", "The text, to MyMemory, an online translator"],
  ["The app itself", "Model downloads, update and licence checks, error reports you can switch off, and anonymous numbers if you say yes"],
];

export const questions: { q: string; a: ReactNode }[] = [
  { q: "Does it work in every app?", a: "If you can type there, you can talk there: Word, a browser, a chat window, a code editor. The text goes in at your cursor. There's also a clipboard mode if you'd rather paste it yourself." },
  { q: "Will it run on my computer?", a: "You need 64-bit Windows 10 (build 19041) or newer, macOS 13.4 or newer, or a recent Linux such as Ubuntu 24.04, in an X11 session. Dictation runs quickly on an ordinary processor, with no graphics card. The largest models in Pro want up to 10 GB of memory." },
  { q: "Why does Windows or Mac warn me when I open it?", a: "The app isn't signed with a paid Microsoft or Apple certificate yet. On Windows, choose More info, then Run anyway. On a Mac, open System Settings, then Privacy & Security, and choose Open Anyway. You only do this once." },
  { q: "Which languages does it know?", a: "The free plan covers 75, from Spanish, French and German to Hindi, Arabic and Japanese. Pro takes that to 99. You choose the language you speak, and the app shows what works for it." },
  { q: "Is the voice demo on the home page real?", a: "Yes. When you choose \u201cTry it with your voice\u201d, the same speech model as in the free plan runs inside your browser. It downloads once, about 35 MB, and your voice never leaves the page. The other examples are scripted." },
  { q: "Is it really open source?", a: <>Yes, all of it, under the AGPL-3.0 licence. You can read the code on <a href={GITHUB}>GitHub</a> or build it yourself. Buying a licence pays for the work.</> },
  { q: "Is it really free?", a: <>Yes. Dictation is free for good, offline, in 75 languages, with no word limit. Pro adds the larger speech models, live typing, recordings and more, for $39 once. The <A href="/pricing">pricing page</A> shows the difference.</> },
  { q: "Can I get a refund?", a: <>Yes, within {REFUND} days. Write to <a href="mailto:hello@whisprtypr.app">hello@whisprtypr.app</a>. The details are in the <A href="/refund-policy">refund policy</A>.</> },
];
