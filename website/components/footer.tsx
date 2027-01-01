import { footer } from "@/lib/menu";
import { A } from "./link";
import { Logo } from "./logo";

export function Footer() {
  return (
    <footer>
      <div className="maker"><A className="name" href="/"><Logo />Whisprtypr</A><p>Voice typing that stays on your computer. Made by Johuniq.</p></div>
      {footer.map((g) => (
        <div key={g.name}>
          <h2>{g.name}</h2>
          <ul>{g.items.map((i) => <li key={i.name}><A href={i.href} lang={i.lang}>{i.name}</A></li>)}</ul>
        </div>
      ))}
    </footer>
  );
}
