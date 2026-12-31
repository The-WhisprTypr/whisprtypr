import { A } from "@/components/link";
import { Head } from "@/components/page";
import { day, pages } from "@/lib/content";
import { meta } from "@/lib/meta";

export const metadata = meta("/blog");

export default function Blog() {
  return (
    <main>
      <Head here="/blog" title="Blog" lead="What we tested, what we changed, and what we got wrong." />
      <section className="flush posts">{pages("blog").map((p) => <A key={p.slug} href={`/blog/${p.slug}`}><time dateTime={p.date}>{day(p.date)}</time><div><h2>{p.title}</h2><p>{p.about}</p></div></A>)}</section>
    </main>
  );
}
