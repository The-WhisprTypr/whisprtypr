import { pages } from "@/lib/content";
import { SITE } from "@/lib/site";
export const dynamic = "force-static";
const safe = (s: string) => s.replace(/[&<>]/g, (c) => `&#${c.charCodeAt(0)};`);
export function GET() {
  const items = pages("blog").map((p) => `<item><title>${safe(p.title)}</title><link>${SITE}/blog/${p.slug}</link><guid>${SITE}/blog/${p.slug}</guid><pubDate>${new Date(p.date).toUTCString()}</pubDate><description>${safe(p.about)}</description></item>`);
  return new Response(`<?xml version="1.0" encoding="UTF-8"?><rss version="2.0"><channel><title>Whisprtypr blog</title><link>${SITE}/blog</link><description>Tests, notes and releases</description><language>en</language>${items.join("")}</channel></rss>`, { headers: { "Content-Type": "application/rss+xml; charset=utf-8" } });
}
