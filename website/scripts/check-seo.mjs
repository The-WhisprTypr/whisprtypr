// Reads the built site and says what would hurt it in search. Run after `npm run build`: npm run seo
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
const dir = ".next/server/app", site = readFileSync("lib/site.ts", "utf8").match(/SITE = "([^"]+)"/)[1];
if (!existsSync(dir)) { console.error("Build the site first."); process.exit(1); }
const walk = (d) => readdirSync(d).flatMap((f) => { const p = join(d, f); return statSync(p).isDirectory() ? walk(p) : p.endsWith(".html") ? [p] : []; });
const text = (s) => s.replace(/&amp;/g, "&").replace(/&quot;/g, '"').replace(/&#x27;/g, "'").replace(/&lt;/g, "<");
const wrong = [], titles = new Map(), abouts = new Map(), links = new Map();
const files = walk(dir).filter((f) => !/_not-found|_global-error/.test(f));
const paths = new Set(files.map((f) => f.slice(dir.length, -5).replace(/^\/index$/, "/")));
const map = readFileSync(join(dir, "sitemap.xml.body"), "utf8");
for (const f of files) {
  const path = f.slice(dir.length, -5).replace(/^\/index$/, "/"), h = readFileSync(f, "utf8"), say = (m) => wrong.push(`${path}: ${m}`);
  const get = (re) => text(h.match(re)?.[1] ?? "");
  const title = get(/<title>([^<]*)/), about = get(/<meta name="description" content="([^"]*)"/), canon = get(/<link rel="canonical" href="([^"]*)"/), image = get(/<meta property="og:image" content="([^"]*)"/);
  if (!title || title.length > 60) say(`title has ${title.length} characters: ${title}`);
  if (about.length < 70 || about.length > 155) say(`description has ${about.length} characters`);
  for (const [seen, v, what] of [[titles, title, "title"], [abouts, about, "description"]]) { if (seen.has(v)) say(`same ${what} as ${seen.get(v)}`); seen.set(v, path); }
  if (canon !== site + (path === "/" ? "" : path)) say(`canonical is ${canon}`);
  if (!image || !existsSync(join("public", new URL(image).pathname))) say(`share picture missing: ${image}`);
  const own = image && path !== "/" && image.endsWith("/og/home.png"); if (own) say("uses the home page's share picture: run scripts/share-images.py");
  const h1 = (h.match(/<h1[\s>]/g) ?? []).length; if (h1 !== 1) say(`${h1} h1 headings`);
  if (/<meta name="robots" content="[^"]*noindex/.test(h)) say("hidden from search engines");
  for (const [, j] of h.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)) { try { JSON.parse(j); } catch { say("structured data is broken"); } }
  if (!map.includes(`<loc>${canon}</loc>`)) say("not in the sitemap");
  for (const [, href] of h.matchAll(/<a [^>]*href="(\/[^"#?]*)/g)) { if (!paths.has(href) && !existsSync(join("public", href))) say(`link to a page that isn't there: ${href}`); if (href !== path) links.set(href, (links.get(href) ?? new Set()).add(path)); }
}
for (const [, u] of map.matchAll(/<loc>([^<]*)<\/loc>/g)) if (!paths.has(u.slice(site.length) || "/")) wrong.push(`sitemap has a page that isn't there: ${u}`);
for (const p of paths) if ((links.get(p)?.size ?? 0) < 2) wrong.push(`${p}: only ${links.get(p)?.size ?? 0} pages link to it`);
console.log(wrong.length ? wrong.join("\n") : `${paths.size} pages, nothing wrong.`);
process.exit(wrong.length ? 1 : 0);
