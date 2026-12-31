import type { ReactNode } from "react";
export type Question = { q: string; a: ReactNode };
export const Faq = ({ list }: { list: Question[] }) => <div className="faq">{list.map((q, i) => <details key={q.q} open={!i}><summary>{q.q}</summary><p>{q.a}</p></details>)}</div>;
