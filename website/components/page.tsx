import type { ReactNode } from "react";
import { SITE } from "@/lib/site";
import { Data } from "./data";
import { TryButton } from "./downloads";
import { Icon } from "./icons";
import { A } from "./link";
import { Strands } from "./strands";

export type Crumb = [name: string, href: string];

/** The opening of every inner page. `up` is the page above it, shown as a way back and told to search engines. */
export function Head({ up, title, lead, children, here, middle }: { up?: Crumb; title: ReactNode; lead?: ReactNode; children?: ReactNode; here?: string; middle?: boolean }) {
  const trail: Crumb[] = [["Home", "/"], ...(up ? [up] : []), ...(here ? [[String(title), here] as Crumb] : [])];
  return (
    <header className={`head${middle ? " middle" : ""}`}>
      {trail.length > 1 && here && <Data of={{ "@type": "BreadcrumbList", itemListElement: trail.map(([name, href], i) => ({ "@type": "ListItem", position: i + 1, name, item: SITE + href })) }} />}
      {up && <A className="back" href={up[1]}>{up[0]}</A>}
      <h1>{title}</h1>
      {lead && <p>{lead}</p>}
      {children}
    </header>
  );
}

/** A voice comes in from the left, goes through whatever this page is about, and leaves as text. */
export function Stage({ children, icon = "mic" }: { children: ReactNode; icon?: Parameters<typeof Icon>[0]["name"] }) {
  return (
    <div className="demo stage">
      <div className="scene">
        <Strands through=".mid, .show" />
        <div className="mid" aria-hidden="true"><Icon name={icon} size={26} /></div>
        <div className="show" data-play="">{children}</div>
      </div>
    </div>
  );
}

export function Split({ id, title, text, children }: { id?: string; title: ReactNode; text?: ReactNode; children: ReactNode }) {
  return (
    <section className="wrap split" id={id}>
      <div className="side" data-rise=""><h2>{title}</h2>{text && <p>{text}</p>}</div>
      <div data-rise="">{children}</div>
    </section>
  );
}

export function End({ title = "Your turn to talk", noPrice }: { title?: string; noPrice?: boolean }) {
  return (
    <section className="end">
      <div className="scene"><Strands through="#dot" /><div className="dot" id="dot"><Icon name="mic" size={38} /></div></div>
      <h2>{title}</h2>
      <div className="act"><TryButton />{!noPrice && <A className="btn quiet" href="/pricing">See the price</A>}</div>
      <small>Free forever. Pro is $39 once. Team is $99 once, for five people.</small>
    </section>
  );
}
