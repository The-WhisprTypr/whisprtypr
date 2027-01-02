import { Fragment, type ReactNode } from "react";

/** Bold, italic and code. Everything stays text, so nothing an AI writes can become a page element. */
function inline(text: string): ReactNode {
  return text.split(/(\*\*[^*]+\*\*|`[^`]+`|\*[^*\s][^*]*\*)/).map((part, i) =>
    part.startsWith("**") && part.length > 4 ? <strong key={i} className="font-semibold text-ink">{part.slice(2, -2)}</strong>
    : part.startsWith("`") && part.length > 2 ? <code key={i} className="rounded bg-canvas-soft px-1 text-[0.92em]">{part.slice(1, -1)}</code>
    : /^\*[^*]+\*$/.test(part) ? <em key={i}>{part.slice(1, -1)}</em>
    : <Fragment key={i}>{part}</Fragment>,
  );
}

/** The little Markdown an AI answers with: headings, lists, tasks and paragraphs. */
export function Markdown({ text, onTask }: { text: string; /** Ticks the task in this line of the text. */ onTask?: (line: number) => void }) {
  return (
    <div className="space-y-1.5 text-[14px] leading-[21px] text-body select-text break-words">
      {text.split("\n").map((raw, i) => {
        const line = raw.trim();
        const indent = raw.length - raw.trimStart().length >= 2 ? "ml-5" : "";
        if (!line || /^-{3,}$/.test(line)) return null;
        const heading = line.match(/^#{1,6}\s+(.*)/);
        if (heading) return <h3 key={i} className="pt-3 first:pt-0 text-[15px] leading-5 font-semibold text-ink">{inline(heading[1])}</h3>;
        const task = line.match(/^[-*]\s+\[([ xX])\]\s+(.*)/);
        if (task) {
          const done = task[1] !== " ";
          return (
            <label key={i} className={`flex items-start gap-2 ${indent} ${onTask ? "cursor-pointer" : ""}`}>
              <input type="checkbox" checked={done} readOnly={!onTask} onChange={() => onTask?.(i)} className="mt-[3.5px] h-3.5 w-3.5 shrink-0 accent-primary" />
              <span className={done ? "text-body-muted line-through" : ""}>{inline(task[2])}</span>
            </label>
          );
        }
        const point = line.match(/^([-*•]|\d+[.)])\s+(.*)/);
        if (point) {
          return (
            <p key={i} className={`flex gap-2 ${indent}`}>
              <span className="shrink-0 text-body-muted">{/\d/.test(point[1]) ? point[1] : "•"}</span>
              <span className="min-w-0">{inline(point[2])}</span>
            </p>
          );
        }
        return <p key={i}>{inline(line)}</p>;
      })}
    </div>
  );
}
