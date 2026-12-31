import { pages } from "./content";
import { search } from "./search";

/** When a page's words last changed. Change the date here when you rewrite one: search engines trust it only while it is true. */
const FIRST = "2027-01-01";
const CHANGED: Record<string, string> = {};

/** Every address of the site, with the day it last changed. The sitemap and the check read this. */
export function addresses() {
  const dated = Object.fromEntries([...pages("blog").map((p) => [`/blog/${p.slug}`, p.date]), ...pages("legal").map((p) => [`/${p.slug}`, p.date])]);
  return Object.keys(search).map((path) => ({ path, changed: CHANGED[path] ?? dated[path] ?? FIRST }));
}
