import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { REFUND } from "./site";

export type Page = { slug: string; title: string; about: string; text: string; date: string; group: string; order: number };

/** Reads content/<folder>/*.md. The lines between the --- marks at the top hold the title and so on. */
export function pages(folder: "help" | "blog" | "legal"): Page[] {
  const dir = join(process.cwd(), "content", folder);
  return readdirSync(dir).filter((f) => f.endsWith(".md")).map((f) => {
    const [, top, text] = readFileSync(join(dir, f), "utf8").match(/^---\n([\s\S]*?)\n---\n([\s\S]*)$/) ?? ["", "", ""];
    const get = (k: string) => top.match(new RegExp(`^${k}:\\s*(.*)$`, "m"))?.[1].replace("{{refund}}", String(REFUND)) ?? "";
    return { slug: f.slice(0, -3), title: get("title"), about: get("about"), date: get("date"), group: get("group"), order: Number(get("order")), text };
  }).sort((a, b) => b.date.localeCompare(a.date) || a.order - b.order);
}
export const page = (folder: Parameters<typeof pages>[0], slug: string) => pages(folder).find((p) => p.slug === slug);
export const day = (iso: string) => new Date(iso).toLocaleDateString("en-GB", { day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });
