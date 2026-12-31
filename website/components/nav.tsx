"use client";
import { usePathname } from "next/navigation";
import { useEffect, useRef, useState } from "react";
import type { Group, Item } from "@/lib/menu";
import { A } from "./link";
import { Logo } from "./logo";

export function Nav({ menu }: { menu: (Item | Group)[] }) {
  const path = usePathname();
  const [open, setOpen] = useState("");
  const [phone, setPhone] = useState(false);
  const bar = useRef<HTMLElement>(null);
  const shut = () => { setOpen(""); setPhone(false); };

  useEffect(shut, [path]);
  useEffect(() => {
    document.documentElement.classList.toggle("still", phone);
    const key = (e: KeyboardEvent) => { if (e.key === "Escape") shut(); };
    const out = (e: PointerEvent) => { if (!bar.current?.contains(e.target as Node)) shut(); };
    addEventListener("keydown", key);
    addEventListener("pointerdown", out);
    return () => { removeEventListener("keydown", key); removeEventListener("pointerdown", out); };
  }, [phone]);

  const here = (href: string) => (path === href || path.startsWith(`${href}/`) ? "page" as const : undefined);
  return (
    <nav className={`nav${phone ? " full" : ""}`} aria-label="Main" ref={bar}>
      <A className="name" href="/" onClick={shut}><Logo size={28} />Whisprtypr</A>
      <div className="links" id="menu">
        {menu.map((m) =>
          "items" in m ? (
            <div key={m.name} className="group" onPointerEnter={(e) => e.pointerType === "mouse" && setOpen(m.name)} onPointerLeave={(e) => e.pointerType === "mouse" && setOpen("")}>
              <button type="button" aria-expanded={open === m.name} onClick={() => setOpen((o) => (o === m.name && !matchMedia("(hover:hover)").matches ? "" : m.name))}>{m.name}<svg viewBox="0 0 12 12" width="11" height="11" aria-hidden="true"><path d="m2.500 4.500 3.500 3.500 3.500-3.500" fill="none" stroke="currentColor" strokeWidth="1.700" strokeLinecap="round" strokeLinejoin="round" /></svg></button>
              <div className="drop-down" data-open={open === m.name || undefined}>
                <ul>
                  {m.items.map((i) => <li key={i.href}><A href={i.href} onClick={shut} aria-current={here(i.href)}><b lang={i.lang}>{i.name}</b><span>{i.about}</span></A></li>)}
                  {m.all && <li><A href={m.all.href} onClick={shut}><b>{m.all.name}</b><span>{m.all.about}</span></A></li>}
                </ul>
              </div>
            </div>
          ) : (
            <A key={m.name} href={m.href} lang={m.lang} onClick={shut} aria-current={here(m.href)}>{m.name}</A>
          ),
        )}
      </div>
      <div className="ends">
        <A className="btn small" href="/download" onClick={shut}>Download</A>
        <button type="button" className="burger" aria-expanded={phone} aria-controls="menu" aria-label={phone ? "Close the menu" : "Open the menu"} onClick={() => setPhone((p) => !p)}><i /><i /></button>
      </div>
    </nav>
  );
}
