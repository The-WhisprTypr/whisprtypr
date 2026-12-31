import { notFound } from "next/navigation";
import { Art } from "@/components/art";
import { TryButton } from "@/components/downloads";
import { A } from "@/components/link";
import { End, Head, Split, Stage } from "@/components/page";
import { inline } from "@/components/prose";
import { features } from "@/lib/features";
import { meta } from "@/lib/meta";

type Props = { params: Promise<{ slug: string }> };
export const dynamicParams = false;
export const generateStaticParams = () => features.map(({ slug }) => ({ slug }));
export async function generateMetadata({ params }: Props) {
  const { slug } = await params;
  const it = features.find((x) => x.slug === slug)!;
  return meta(`/features/${slug}`);
}

export default async function Page({ params }: Props) {
  const { slug } = await params;
  const at = features.findIndex((x) => x.slug === slug);
  if (at < 0) notFound();
  const f = features[at];
  const next = [1, 2, 3].map((n) => features[(at + n) % features.length]);
  return (
    <main>
      <Head middle up={["Features", "/features"]} here={`/features/${slug}`} title={f.title} lead={f.lead}>
        <div className="act"><TryButton /></div>
        <small>{f.plan === "Pro" ? <>Part of <A href="/pricing">Pro</A>, $39 once. Free to try for 7 days.</> : f.plan === "Free" ? "Part of the free plan." : <>In the free plan. <A href="/pricing">Pro</A> adds more.</>}</small>
      </Head>
      <Stage icon={f.icon}><div className={slug === "offline" ? "hot pic" : "pic"}><Art of={slug} /></div></Stage>
      <Split title="How it works"><ol className="steps">{f.how.map((s) => <li key={s}>{s}</li>)}</ol></Split>
      {f.table && (
        <Split title={f.table.title} text={f.table.text}>
          <table className="plain"><thead><tr>{f.table.head.map((h) => <th key={h}>{h}</th>)}</tr></thead><tbody>{f.table.rows.map((r) => <tr key={r[0]}><td>{r[0]}</td><td>{inline(r[1])}</td></tr>)}</tbody></table>
        </Split>
      )}
      <Split title="Good to know">
        <ul className="notes">{f.notes.map((n) => <li key={n}>{n}</li>)}</ul>
        {f.help && <p className="after">Step by step: <A href={f.help[1]}>{f.help[0]}</A></p>}
        {f.tryIt && <p className="after">Try it without installing anything: <A href={f.tryIt[1]}>{f.tryIt[0]}</A></p>}
      </Split>
      <section className="wrap next"><h2>More it can do</h2><div>{next.map((n) => <A key={n.slug} href={`/features/${n.slug}`}><b>{n.menu}</b><span>{n.short}</span></A>)}</div></section>
      <End />
    </main>
  );
}
