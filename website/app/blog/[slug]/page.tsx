import { notFound } from "next/navigation";
import { Data, maker } from "@/components/data";
import { A } from "@/components/link";
import { End, Head } from "@/components/page";
import { Prose } from "@/components/prose";
import { day, page, pages } from "@/lib/content";
import { meta } from "@/lib/meta";
import { SITE } from "@/lib/site";

type Props = { params: Promise<{ slug: string }> };
export const dynamicParams = false;
export const generateStaticParams = () => pages("blog").map(({ slug }) => ({ slug }));
export async function generateMetadata({ params }: Props) {
  const { slug } = await params;
  const p = page("blog", slug)!;
  return meta(`/blog/${slug}`, { article: p.date });
}

export default async function Post({ params }: Props) {
  const { slug } = await params;
  const p = page("blog", slug);
  if (!p) notFound();
  const about = { image: `${SITE}/og/blog-${slug}.png`, dateModified: p.date, publisher: maker, "@type": "BlogPosting", headline: p.title, description: p.about, datePublished: p.date, url: `${SITE}/blog/${slug}`, author: maker };
  return (
    <main>
      <Data of={about} />
      <Head up={["Blog", "/blog"]} here={`/blog/${slug}`} title={p.title} lead={p.about}><time dateTime={p.date}>{day(p.date)}</time></Head>
      <div className="article">
        <Prose text={p.text} />
        <aside><h2>More from the blog</h2><ul>{pages("blog").filter((x) => x.slug !== slug).map((n) => <li key={n.slug}><A href={`/blog/${n.slug}`}>{n.title}</A></li>)}</ul></aside>
      </div>
      <End />
    </main>
  );
}
