import type { ReactNode } from "react";
import { EMAIL, GRACE, REFUND, TRIAL } from "@/lib/site";
import { A } from "./link";

/** The part of Markdown the articles, policies and release notes use. Anything else stays plain text. */
export function inline(s: string): ReactNode[] {
  return s.split(/(\*\*[^*]+\*\*|`[^`]+`|\[[^\]]+\]\([^)\s]+\))/).map((p, i) => {
    if (p.startsWith("**")) return <strong key={i}>{p.slice(2, -2)}</strong>;
    if (p.startsWith("`")) return <code key={i}>{p.slice(1, -1)}</code>;
    const link = p.match(/^\[([^\]]+)\]\(([^)]+)\)$/);
    return link ? <A key={i} href={link[2]}>{link[1]}</A> : p;
  });
}
export const anchor = (s: string) => s.toLowerCase().replace(/[^\p{L}\p{M}\p{N}]+/gu, "-").replace(/^-|-$/g, "");

export function Prose({ text }: { text: string }) {
  const out: ReactNode[] = [];
  let items: string[] = [], kind = "", rows: string[][] = [];
  const close = () => {
    if (items.length) {
      const li = items.map((l, i) => <li key={i}>{inline(l)}</li>);
      out.push(kind === "ol" ? <ol key={out.length}>{li}</ol> : <ul key={out.length}>{li}</ul>);
    }
    if (rows.length) {
      const [head, ...body] = rows;
      out.push(<div className="scroll" key={out.length}><table><thead><tr>{head.map((h, i) => <th key={i}>{inline(h)}</th>)}</tr></thead><tbody>{body.map((r, i) => <tr key={i}>{r.map((d, j) => <td key={j}>{inline(d)}</td>)}</tr>)}</tbody></table></div>);
    }
    items = []; rows = []; kind = "";
  };
  const add = (k: string, line: string) => { if (kind !== k) close(); kind = k; items.push(line); };
  const filled = text.replaceAll("{{trial}}", String(TRIAL)).replaceAll("{{refund}}", String(REFUND)).replaceAll("{{grace}}", GRACE).replaceAll("{{email}}", `[${EMAIL}](mailto:${EMAIL})`);
  for (const line of filled.split(/\r?\n/)) {
    const dot = line.match(/^\s*[-*]\s+(.*)/), num = line.match(/^\s*\d+\.\s+(.*)/), head = line.match(/^(#{1,4})\s+(.*)/);
    if (line.startsWith("|")) {
      if (kind !== "table") close();
      kind = "table";
      const cells = line.split("|").slice(1, -1).map((c) => c.trim());
      if (!cells.every((c) => /^:?-+:?$/.test(c))) rows.push(cells);
    } else if (num) add("ol", num[1]);
    else if (dot) add("ul", dot[1]);
    else if (head) {
      close();
      out.push(head[1].length < 3 ? <h2 key={out.length} id={anchor(head[2])}>{inline(head[2])}</h2> : <h3 key={out.length}>{inline(head[2])}</h3>);
    } else if (line.trim()) { close(); out.push(<p key={out.length}>{inline(line)}</p>); }
  }
  close();
  return <div className="prose">{out}</div>;
}
