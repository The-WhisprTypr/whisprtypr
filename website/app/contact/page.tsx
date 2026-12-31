import { A } from "@/components/link";
import { Head } from "@/components/page";
import { meta } from "@/lib/meta";
import { EMAIL, GITHUB } from "@/lib/site";

export const metadata = meta("/contact");
const ways = [
  { name: "Write to us", text: "Questions, licences, refunds, press, anything.", link: EMAIL, href: `mailto:${EMAIL}` },
  { name: "Report a bug", text: "Tell us your system, the model you use, and what you said. Everyone can read it, so leave private things out.", link: "Open a bug report on GitHub", href: `${GITHUB}/issues/new?template=bug_report.yml` },
  { name: "Suggest something", text: "A language, a command, a feature you miss.", link: "Start a discussion on GitHub", href: `${GITHUB}/discussions` },
  { name: "Follow along", text: "New versions and small tips.", link: "@whisprtypr on X", href: "https://x.com/whisprtypr" },
];

export default function Contact() {
  return (
    <main>
      <Head here="/contact" title="Say hello" lead={<>A person reads every email. The <A href="/help">help pages</A> may be faster if something isn&rsquo;t working.</>} />
      <section className="flush ways">{ways.map((w) => <div key={w.name}><h2>{w.name}</h2><p>{w.text}</p><a href={w.href}>{w.link}</a></div>)}</section>
    </main>
  );
}
