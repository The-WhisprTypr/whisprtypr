import { A } from "@/components/link";
import { End, Head } from "@/components/page";
import { meta } from "@/lib/meta";
import { checked, rivals, us } from "@/lib/rivals";

export const metadata = meta("/alternatives");

export default function Alternatives() {
  return (
    <main>
      <Head here="/alternatives" title="How it compares" lead="Six other apps, and an honest word about when each of them is the better choice for you." />
      <section className="flush"><div className="scroll"><table className="plain wide-table versus">
        <thead><tr><th>App</th><th>Price</th><th>Works offline</th><th>Systems</th><th>Code</th></tr></thead>
        <tbody>
          <tr className="us"><th scope="row">Whisprtypr</th><td>{us.price}</td><td>{us.offline}</td><td>{us.systems}</td><td>{us.code}</td></tr>
          {rivals.map((r) => <tr key={r.slug}><th scope="row"><A href={`/alternatives/${r.slug}`}>{r.name}</A></th><td>{r.price}</td><td>{r.offline}</td><td>{r.systems}</td><td>{r.code}</td></tr>)}
        </tbody>
      </table></div><p className="fine">Checked {checked}, from each company&rsquo;s own pages and published reviews. Prices change, so look there before you buy.</p></section>
      <section className="wrap versus-list">
        {rivals.map((r) => <A key={r.slug} href={`/alternatives/${r.slug}`} data-rise=""><h2>{r.name}</h2><p>{r.short}</p><span className="more">Whisprtypr or {r.name}?</span></A>)}
      </section>
      <End title="Hear it for yourself" />
    </main>
  );
}
