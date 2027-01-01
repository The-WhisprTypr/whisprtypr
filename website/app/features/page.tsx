import { Art } from "@/components/art";
import { A } from "@/components/link";
import { End, Head, Split } from "@/components/page";
import { features, smaller } from "@/lib/features";
import { meta } from "@/lib/meta";

export const metadata = meta("/features");

export default function Features() {
  return (
    <main>
      <Head here="/features" title="Everything it does" lead="One key, and whatever you say is typed where your cursor is. These are the parts behind it." />
      <section className="rows">
        {features.map((f) => (
          <A key={f.slug} href={`/features/${f.slug}`} className="row" data-rise="">
            <div className={`pic${f.slug === "offline" ? " hot" : ""}`} data-play="" inert={f.slug === "offline" || undefined}><Art of={f.slug} /></div>
            <div><h2>{f.title}</h2><p>{f.lead}</p><span className="more">See how it works</span></div>
          </A>
        ))}
      </section>
      <Split title="And the small things" text="They don&rsquo;t need a page of their own, but you would miss them.">
        <dl className="leaves">{smaller.map(([k, v]) => <div key={k}><dt>{k}</dt><dd>{v}</dd></div>)}</dl>
      </Split>
      <End />
    </main>
  );
}
