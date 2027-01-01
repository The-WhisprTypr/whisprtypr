import { Faq, type Question } from "@/components/faq";
import { A } from "@/components/link";
import { Head, Split } from "@/components/page";
import creem from "@/lib/creem.json";
import { plans } from "@/lib/facts";
import { meta } from "@/lib/meta";
import { EMAIL } from "@/lib/site";

export const metadata = meta("/affiliate");
const { joinUrl, percent, cookieDays } = creem.affiliate;
const apply = joinUrl || `mailto:${EMAIL}?subject=${encodeURIComponent("Affiliate application")}&body=${encodeURIComponent("My name:\nWhere I would share it (link):\nWho reads or watches it:\n")}`;
const list: Question[] = [
  { q: "When am I paid?", a: "On the 1st and 15th of the month, once you have $50 or more, by bank transfer or in USDC. Creem, our payment provider, sends the money and takes a small payout fee." },
  { q: "How long does a click count?", a: `${cookieDays} days. If someone buys within ${cookieDays} days of using your link, the sale is yours.` },
  { q: "May I run ads?", a: "Yes, but not on the name Whisprtypr or anything close to it." },
  { q: "What must I tell people?", a: "That you earn something when they buy. In many countries the law asks for it, and it is fair to your readers." },
  { q: "What if someone gets a refund?", a: "Then the commission for that sale is taken back." },
];

export default function Affiliate() {
  return (
    <main>
      <Head here="/affiliate" title={`Tell people, earn ${percent}%`} lead={`If you write, film or teach, and your audience types a lot, share Whisprtypr with your own link. You get ${percent}% of every sale it brings.`}>
        <div className="act left"><a className="btn" href={apply}>{joinUrl ? "Join the programme" : "Apply by email"}</a></div>
      </Head>
      <Split title="What one sale brings you" text={`Before tax. With a discount code, it is ${percent}% of what the buyer paid.`}>
        <dl className="leaves money">{plans.filter((p) => p.price).map((p) => <div key={p.id}><dt>{p.name}, ${p.price}</dt><dd><strong>${(p.price * percent / 100).toFixed(2)}</strong></dd></div>)}</dl>
      </Split>
      <Split title="How to join"><ol className="steps">{joinUrl ? <><li><b>Sign up</b> on Creem, which runs the programme for us.</li><li><b>Get your link</b> once you are approved.</li></> : <><li><b>Write to us</b> with a link to your site, channel or newsletter.</li><li><b>Get your link.</b> We answer within two days.</li></>}<li><b>Share it your own way.</b> Logos and ready-made text are in the <A href="/brand">brand kit</A>.</li></ol></Split>
      <Split title="Questions"><Faq list={list} /></Split>
    </main>
  );
}
