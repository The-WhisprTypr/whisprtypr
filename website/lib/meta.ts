import { existsSync } from "node:fs";
import { join } from "node:path";
import type { Metadata } from "next";
import { search } from "./search";

/** The picture shown when a page is shared. Made by scripts/share-images.py. */
const picture = (path: string) => {
  const file = `/og/${path === "/" ? "home" : path.slice(1).replaceAll("/", "-")}.png`;
  return existsSync(join(process.cwd(), "public", file)) ? file : "/og/home.png";
};

/** Title, description, address and picture of one page, for search engines and shared links. The words are in lib/search.ts. */
export function meta(path: string, more: { article?: string } = {}): Metadata {
  const found = search[path];
  if (!found) throw new Error(`Add ${path} to lib/search.ts`);
  const [title, description] = found;
  const image = { url: picture(path), width: 1200, height: 630, alt: title };
  return {
    title: { absolute: title }, description,
    alternates: { canonical: path, types: path.startsWith("/blog") ? { "application/rss+xml": "/blog/feed.xml" } : undefined },
    openGraph: { siteName: "Whisprtypr", title, description, url: path, images: [image], locale: "en_US", ...(more.article ? { type: "article", publishedTime: more.article } : { type: "website" }) },
    twitter: { card: "summary_large_image", title, description, site: "@whisprtypr", images: [image] },
  };
}
