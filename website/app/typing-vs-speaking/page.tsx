import { Data, tool } from "@/components/data";
import { Faq, type Question } from "@/components/faq";
import { A } from "@/components/link";
import { End, Head, Split } from "@/components/page";
import { Race } from "@/components/race";
import { meta } from "@/lib/meta";

const path = "/typing-vs-speaking";
export const metadata = meta(path);

const list: Question[] = [
  { q: "How do you count the time?", a: "For typing, from your first letter to your last. For speaking, from the start of the first word to the end of the last one, so the wait for the microphone doesn\u2019t count against you." },
  { q: "Is this a fair race?", a: "It is fair about speed, and only about that. You read a sentence that is already there, so you don\u2019t have to think of it. In real writing you stop to think, whichever way you write. And after dictating you still read it once, to fix a name or a comma." },
  { q: "What if I type faster than I talk?", a: "Then your keyboard is the better tool for short things. Many people who type fast still dictate when their hands are tired, or when a long text is mostly in their head already." },
  { q: "Is my voice uploaded?", a: <>No. The browser downloads a speech model once, about 35 MB, and does the listening itself. If you would rather not use the microphone, read the sentence out loud and let the clock run. More in <A href="/privacy-policy">Privacy</A>.</> },
  { q: "Can I race in another language?", a: <>There is a sentence in English and one in Spanish. To dictate in any of 75 languages, use <A href="/voice-typing-online">voice typing online</A>.</> },
];

export default function Speeds() {
  return (
    <main className="tool">
      <Data of={tool(path, "Typing speed against speaking speed", "en")} />
      <Head middle here={path} title="Race your keyboard" lead="Type one sentence, then say it. You see both, side by side, at the speed they really had." />
      <section className="flush"><Race /></section>
      <Split title="What to do with your number" text="A race is a game. This is the useful part.">
        <ul className="ticked"><li>Voice much faster? Dictate the long things: emails, notes, first drafts, reports</li><li>About the same? Keep typing short replies, and talk when your hands want a rest</li><li>Many wrong words when typing? Dictation spells for you</li></ul>
        <p className="after">To talk instead of type in every program, get <A href="/download">the free app</A>. To try more than one sentence first, there is <A href="/voice-typing-online">voice typing online</A>.</p>
      </Split>
      <Split title="Questions"><Faq list={list} /></Split>
      <End title="Let your voice do the long ones" />
    </main>
  );
}
