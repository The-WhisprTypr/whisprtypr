import { checkout, plans } from "@/lib/facts";
import { REFUND } from "@/lib/site";
import { A } from "./link";

/** Three plans. `short` leaves out the lists, for the home page. */
export function Plans({ short }: { short?: boolean }) {
  return (
    <>
      <div className="plans" data-rise="">
        {plans.map((p) => (
          <div key={p.id} className={p.id === "pro" ? "main" : undefined}>
            <h3>{p.name}</h3><p>{p.line}</p>
            <p className="amt">${p.price}<span>{p.per}</span></p>
            {p.price ? <a className={`btn${p.id === "pro" ? "" : " quiet"}`} href={checkout(p.creem)} rel="nofollow">Get {p.name}</a> : <A className="btn quiet" href="/download">Download</A>}
            <p className="who">{p.who}</p>
            {!short && <ul className="ticked">{p.points.map((t) => <li key={t}>{t}</li>)}</ul>}
          </div>
        ))}
      </div>
      <p className="deal" data-rise="">The first 7 days include everything in Pro. After that you choose: stay on Free, or pay once. Your money back within {REFUND} days. Some countries add tax at checkout.</p>
    </>
  );
}
