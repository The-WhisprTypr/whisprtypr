import { day, type Page } from "@/lib/content";
import { A } from "./link";
import { Head } from "./page";
import { Prose } from "./prose";

const all = [["Privacy", "/privacy-policy"], ["Terms", "/terms"], ["Refunds", "/refund-policy"], ["Cookies", "/cookie-policy"]];
export function Legal({ p }: { p: Page }) {
  return (
    <main>
      <Head here={`/${p.slug}`} title={p.title} lead={p.about}><time dateTime={p.date}>Last changed {day(p.date)}</time></Head>
      <div className="article">
        <Prose text={p.text} />
        <aside><h2>Policies</h2><ul>{all.filter(([, h]) => h !== `/${p.slug}`).map(([n, h]) => <li key={h}><A href={h}>{n}</A></li>)}</ul></aside>
      </div>
    </main>
  );
}
