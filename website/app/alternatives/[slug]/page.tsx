import { notFound } from "next/navigation";
import { TryButton } from "@/components/downloads";
import { A } from "@/components/link";
import { End, Head } from "@/components/page";
import { meta } from "@/lib/meta";
import { checked, rivals, us } from "@/lib/rivals";

type Props = { params: Promise<{ slug: string }> };
export const dynamicParams = false;
export const generateStaticParams = () => rivals.map(({ slug }) => ({ slug }));
export async function generateMetadata({ params }: Props) {
  const { slug } = await params;
  const one = rivals.find((x) => x.slug === slug)!;
  return meta(`/alternatives/${slug}`);
}

export default async function Page({ params }: Props) {
  const { slug } = await params;
  const r = rivals.find((x) => x.slug === slug);
  if (!r) notFound();
  const rows = ([["Price", "price"], ["Free", "free"], ["Works offline", "offline"], ["Systems", "systems"], ["Languages", "languages"], ["Code", "code"]] as const).map(([k, f]) => [k, us[f], r[f]]);
  return (
    <main>
      <Head up={["Compare", "/alternatives"]} here={`/alternatives/${slug}`} title={`Whisprtypr or ${r.name}?`} lead={r.lead}>
        <div className="act left"><TryButton /><A className="btn quiet" href="/pricing">See the price</A></div>
      </Head>
      <section className="flush choose">
        <div className="pro"><h2>Choose Whisprtypr if</h2><ul className="ticked">{r.ours.map((t) => <li key={t}>{t}</li>)}</ul></div>
        <div><h2>Choose {r.name} if</h2><ul className="ticked">{r.theirs.map((t) => <li key={t}>{t}</li>)}</ul></div>
      </section>
      <section className="wrap">
        <h2 data-rise="">Side by side</h2>
        <div className="scroll"><table className="plain wide-table pair"><thead><tr><th /><th>Whisprtypr</th><th>{r.name}</th></tr></thead><tbody>{rows.map(([k, a, b]) => <tr key={k}><th scope="row">{k}</th><td>{a}</td><td>{b}</td></tr>)}</tbody></table></div>
        <p className="fine">Checked {checked}. Prices change: see <a href={r.source} rel="nofollow">{r.name}&rsquo;s own page</a>. {r.name} is a trademark of its owner, and we have no link with them.</p>
      </section>
      <section className="wrap next"><h2>Compare another</h2><div>{rivals.filter((x) => x !== r).map((x) => <A key={x.slug} href={`/alternatives/${x.slug}`}><b>{x.name}</b><span>{x.price}</span></A>)}</div></section>
      <End title="Hear it for yourself" />
    </main>
  );
}
