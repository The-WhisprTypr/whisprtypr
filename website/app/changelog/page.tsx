import { meta } from "@/lib/meta";
import { Head } from "@/components/page";
import { Prose } from "@/components/prose";
import { LATEST, REPO } from "@/lib/site";

export const metadata = meta("/changelog");
export const revalidate = 3600;

/** The site names no speech models. Lines in the release notes that do stay on GitHub, except that the free one is called what it is. */
const NAMES = /tinyasr|parakeet|whisper(?!typr)|qwen|cohere|nemotron|hy-mt|asr_text/i;
const notes = (body: string) => body.replace(/TinyASR/g, "the free speech model").split(/\r?\n/).filter((l) => !NAMES.test(l)).join("\n").replace(/^#{1,2} /gm, "### ");

type Release = { id: number; name: string; tag_name: string; published_at: string; body: string | null; html_url: string; draft: boolean };

async function releases(): Promise<Release[]> {
  try {
    const r = await fetch(`https://api.github.com/repos/${REPO}/releases?per_page=30`, { next: { revalidate } });
    return r.ok ? ((await r.json()) as Release[]).filter((x) => !x.draft) : [];
  } catch {
    return [];
  }
}

export default async function Changelog() {
  const all = await releases();
  return (
    <main>
      <Head here="/changelog" title="What’s new" lead="Every version, and what changed in it." />
      <section className="log">
        {all.length ? all.map((r) => (
          <article key={r.id}>
            <div><h2>{r.tag_name.replace(/^v/, "")}</h2><time dateTime={r.published_at}>{new Date(r.published_at).toLocaleDateString("en-GB", { day: "numeric", month: "long", year: "numeric", timeZone: "UTC" })}</time></div>
            <Prose text={notes(r.body ?? "")} />
            <p className="fine"><a href={r.html_url}>Full notes on GitHub</a></p>
          </article>
        )) : <p>The list did not load. You can read it <a href={LATEST}>on GitHub</a>.</p>}
      </section>
    </main>
  );
}
