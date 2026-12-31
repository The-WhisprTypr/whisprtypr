import { notFound } from "next/navigation";
import { A } from "@/components/link";
import { Head } from "@/components/page";
import { Prose } from "@/components/prose";
import { page, pages } from "@/lib/content";
import { meta } from "@/lib/meta";
import { EMAIL } from "@/lib/site";

type Props = { params: Promise<{ slug: string }> };
export const dynamicParams = false;
export const generateStaticParams = () => pages("help").map(({ slug }) => ({ slug }));
export async function generateMetadata({ params }: Props) {
  const { slug } = await params;
  const p = page("help", slug)!;
  return meta(`/help/${slug}`);
}

export default async function Article({ params }: Props) {
  const { slug } = await params;
  const p = page("help", slug);
  if (!p) notFound();
  const near = pages("help").filter((x) => x.group === p.group && x.slug !== slug);
  return (
    <main>
      <Head up={["Help", "/help"]} here={`/help/${slug}`} title={p.title} lead={p.about} />
      <div className="article">
        <Prose text={p.text} />
        <aside><h2>{p.group}</h2><ul>{near.map((n) => <li key={n.slug}><A href={`/help/${n.slug}`}>{n.title}</A></li>)}</ul><p>Still stuck? Write to <a href={`mailto:${EMAIL}`}>{EMAIL}</a>.</p></aside>
      </div>
    </main>
  );
}
