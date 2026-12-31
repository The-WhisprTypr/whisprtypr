import { A } from "@/components/link";
import { Head } from "@/components/page";
import { pages } from "@/lib/content";
import { meta } from "@/lib/meta";
import { EMAIL, GITHUB } from "@/lib/site";

export const metadata = meta("/help");
const groups = ["Start here", "Using it", "When something is wrong", "Licence and updates"];

export default function Help() {
  const all = pages("help");
  return (
    <main>
      <Head here="/help" title="How can we help?" lead={<>Short guides, one problem each. If yours isn&rsquo;t here, write to <a href={`mailto:${EMAIL}`}>{EMAIL}</a> or <a href={`${GITHUB}/issues/new?template=bug_report.yml`}>report a bug</a>.</>} />
      <section className="flush shelves">
        {groups.map((g) => <div key={g}><h2>{g}</h2><ul>{all.filter((p) => p.group === g).map((p) => <li key={p.slug}><A href={`/help/${p.slug}`}><b>{p.title}</b><span>{p.about}</span></A></li>)}</ul></div>)}
      </section>
    </main>
  );
}
