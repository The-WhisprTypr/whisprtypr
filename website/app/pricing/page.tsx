import type { CSSProperties } from "react";
import { Faq, type Question } from "@/components/faq";
import { A } from "@/components/link";
import { End, Head, Split } from "@/components/page";
import { Plans } from "@/components/plans";
import { meta } from "@/lib/meta";
import { checked, rivals } from "@/lib/rivals";
import { EMAIL, GITHUB, GRACE, REFUND, TRIAL } from "@/lib/site";

export const metadata = meta("/pricing");

const yes = true, no = false;
const table: [string, boolean | string, boolean | string][] = [
  ["Dictation, in every app", "Unlimited", "Unlimited"],
  ["Offline speech models", "One, for 75 languages", "All of them"],
  ["Languages", "75", "99"],
  ["Your own names, words and snippets", yes, yes],
  ["Fillers left out, spoken punctuation", yes, yes],
  ["Grammar check, history, clipboard mode", yes, yes],
  ["Live typing, or a preview while you speak", no, yes],
  ["Built-in AI clean-up, no key", no, yes],
  ["A writing style for each app", no, yes],
  ["Meetings: live transcript, notes, summary", no, yes],
  ["Recordings, videos and voice notes", no, yes],
  ["Voice commands", no, yes],
  ["Code dictation", no, yes],
  ["Larger AIs for rewriting", no, "With your own key or Codex plan"],
  ["Live translation, offline", no, yes],
  ["Cloud models", no, "With your own keys"],
  ["Computers", "As many as you like", "3 with Pro, 15 with Team"],
];
const three = [
  { name: "Whisprtypr Free", three: 0, note: "unlimited dictation" }, { name: "Whisprtypr Pro", three: 39, note: "once" },
  ...rivals.filter((r) => ["superwhisper", "aqua-voice", "wispr-flow"].includes(r.slug)).map((r) => ({ name: r.name, three: r.three!, note: r.slug === "superwhisper" ? "once, their lifetime licence" : "three yearly payments" })).sort((a, b) => a.three - b.three),
];
const list: Question[] = [
  { q: "What is the catch with Free?", a: "There isn\u2019t one. It runs on your computer, so it costs us nothing when you use it. We hope you like it enough to want the rest, or to tell a friend." },
  { q: `What happens after the first ${TRIAL} days?`, a: "The Pro parts switch off and you are on Free. Nothing is charged, because we never asked for a card. Your settings, words and history stay." },
  { q: "Is Pro really one payment?", a: "Yes. There is no subscription, and updates are included. If you connect a cloud model or an AI with your own key, that company may charge you for it." },
  { q: "Can I move to a new computer?", a: "Yes. On the old one, open Settings, License, press Deactivate, and enter the same key on the new one." },
  { q: "Does Pro need the internet?", a: `Now and then, for a moment, to check that the key is still good. Without internet it keeps working for ${GRACE}. After that you are on Free until you connect.` },
  { q: "I bought a licence before 2027. Does it still work?", a: "Yes, but you need a new key. Write to hello@whisprtypr.app from the address you bought with and we send you one, free. Until then the app keeps Pro for up to 30 days after you update." },
  { q: "How do refunds work?", a: <>Write to <a href={`mailto:${EMAIL}`}>{EMAIL}</a> within {REFUND} days of buying, from the address you used. The <A href="/refund-policy">refund policy</A> is short.</> },
  { q: "Who takes the payment?", a: "Creem, a payment company that sells the licence for us and handles tax. On your statement you may see Creem or Johuniq. We never see your card number." },
  { q: "It is open source. Why pay?", a: <>You can build it yourself from <a href={GITHUB}>the code</a>, and that is fine. Paying gets you a ready-made app that updates itself, and it pays for the work.</> },
  { q: "We are more than five.", a: <>Write to <a href={`mailto:${EMAIL}`}>{EMAIL}</a> and tell us how many.</> },
];
const cell = (v: boolean | string) => (v === true ? <span className="yes">Yes</span> : v === false ? <span className="no">No</span> : v);

export default function Pricing() {
  return (
    <main>
      <Head middle here="/pricing" title="Free. Pro $39. Team $99." lead="Dictation that runs on your own computer costs us nothing, so it costs you nothing. Pro and Team are paid once, with no subscription." />
      <section className="flush"><Plans /></section>
      <Split title="Free or Pro?" text={<>If you mostly write messages and emails, start with Free and see. <A href="/features">What each part does</A></>}>
        <table className="plain duel"><thead><tr><th /><th>Free</th><th>Pro and Team</th></tr></thead><tbody>{table.map(([k, a, b]) => <tr key={k}><th scope="row">{k}</th><td>{cell(a)}</td><td>{cell(b)}</td></tr>)}</tbody></table>
      </Split>
      <Split title="What three years cost" text={<>One person, on the paid plan, at the lowest price each company shows. Some of them have a free plan too. <small>Checked {checked}. <A href="/alternatives">See the comparisons</A></small></>}>
        <ul className="cost" data-play="">{three.map((r, i) => <li key={r.name} className={r.name.startsWith("Whisprtypr") ? "best" : undefined} style={{ "--v": r.three / 432, "--i": i } as CSSProperties}><div><b>{r.name}</b><span>{r.note}</span></div><div className="run"><i /><strong>${r.three}</strong></div></li>)}</ul>
      </Split>
      <Split title="Questions about paying"><Faq list={list} /></Split>
      <End title="Start with Free" noPrice />
    </main>
  );
}
