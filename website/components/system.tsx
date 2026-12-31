import type { ReactNode } from "react";
import { TryButton } from "./downloads";
import { Faq, type Question } from "./faq";
import { A } from "./link";
import { End, Head, Split } from "./page";

type Props = { path: string; title: string; lead: string; needs: string; own: { title: string; text: ReactNode; table: [string, ReactNode, ReactNode][]; name: string; after?: ReactNode }; steps: ReactNode[]; children?: ReactNode; list: Question[] };
const all = [["Windows", "/voice-typing-for-windows", "Windows 10 and 11"], ["Mac", "/voice-typing-for-mac", "Apple and Intel"], ["Linux", "/voice-typing-for-linux", "Ubuntu, Debian, Fedora, Mint"], ["In your browser", "/voice-typing-online", "Nothing to install"]];

/** The page for one operating system: what it already has, what we add, and how to start. */
export function System({ path, title, lead, needs, own, steps, children, list }: Props) {
  return (
    <main className="tool">
      <Head middle here={path} title={title} lead={lead}><div className="act"><TryButton /><A className="btn quiet" href="/voice-typing-online">Try it in the browser</A></div><small>{needs}</small></Head>
      <Split title={own.title} text={own.text}>
        <div className="scroll"><table className="plain wide-table pair"><thead><tr><th /><th>Whisprtypr</th><th>{own.name}</th></tr></thead><tbody>{own.table.map(([k, a, b]) => <tr key={k}><th scope="row">{k}</th><td>{a}</td><td>{b}</td></tr>)}</tbody></table></div>
        {own.after && <p className="fine">{own.after}</p>}
      </Split>
      <Split title="From download to first sentence" text="About five minutes, most of it waiting for a speech model."><ol className="steps">{steps.map((s, i) => <li key={i}>{s}</li>)}</ol></Split>
      {children}
      <Split title="Questions"><Faq list={list} /></Split>
      <section className="wrap next"><h2>On another computer?</h2><div>{all.filter(([, href]) => href !== path).map(([name, href, about]) => <A key={href} href={href}><b>{name}</b><span>{about}</span></A>)}</div></section>
      <End />
    </main>
  );
}
