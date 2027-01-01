import { Faq, type Question } from "@/components/faq";
import { A } from "@/components/link";
import { Head, Split } from "@/components/page";
import { plans } from "@/lib/facts";
import { meta } from "@/lib/meta";
import { EMAIL } from "@/lib/site";

export const metadata = meta("/affiliate");
const RATE = 0.3;
const apply = `mailto:${EMAIL}?subject=${encodeURIComponent("Affiliate application")}&body=${encodeURIComponent("My name:\nWhere I would share it (link):\nWho reads or watches it:\n")}`;
const list: Question[] = [
  { q: "When am I paid?", a: "Every month, by PayPal or bank transfer, once you have earned $50." },
  { q: "How long does a click count?", a: "90 days. If someone buys within 90 days of using your link, the sale is yours." },
  { q: "May I run ads?", a: "Yes, but not on the name Whisprtypr or anything close to it." },
  { q: "What must I tell people?", a: "That you earn something when they buy. In many countries the law asks for it, and it is fair to your readers." },
  { q: "What if someone gets a refund?", a: "Then the commission for that sale is taken back." },
];

export default function Affiliate() {
  return (
    <main>
      <Head here="/affiliate" title="Tell people, earn 30%" lead="If you write, film or teach, and your audience types a lot, share Whisprtypr with your own link. You get 30% of every sale it brings.">
        <div className="act left"><a className="btn" href={apply}>Apply by email</a></div>
      </Head>
      <Split title="What one sale brings you" text="Before tax. With a discount code, it is 30% of what the buyer paid.">
        <dl className="leaves money">{plans.filter((p) => p.price).map((p) => <div key={p.id}><dt>{p.name}, ${p.price}</dt><dd><strong>${(p.price * RATE).toFixed(2)}</strong></dd></div>)}</dl>
      </Split>
      <Split title="How to join"><ol className="steps"><li><b>Write to us</b> with a link to your site, channel or newsletter.</li><li><b>Get your link.</b> We answer within two days.</li><li><b>Share it your own way.</b> Logos and ready-made text are in the <A href="/brand">brand kit</A>.</li></ol></Split>
      <Split title="Questions"><Faq list={list} /></Split>
    </main>
  );
}
