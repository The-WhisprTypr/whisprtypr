import type { CSSProperties } from "react";
import { Icon } from "./icons";
import { Commands, Languages, Offline } from "./tiles";

const order = (i: number) => ({ "--i": i }) as CSSProperties;

/** One moving picture per feature. They move only while they are on screen. */
export function Art({ of }: { of: string }) {
  switch (of) {
    case "offline": return <Offline />;
    case "languages": return <div className="art"><Languages /></div>;
    case "voice-commands": return <div className="art"><Commands /></div>;
    case "live-typing": return (
      <div className="art land" aria-hidden="true">
        <div className="ticks">{Array.from({ length: 44 }, (_, i) => <i key={i} style={order(i)} />)}</div>
        <p>{"Let's move the call to Thursday, I need one more day.".split(" ").map((w, i) => <span key={i} style={order(i)}>{w} </span>)}</p>
      </div>
    );
    case "code-dictation": return <div className="art say" aria-hidden="true"><p>&ldquo;use camel case get user data&rdquo;</p><code>Use getUserData</code></div>;
    case "clean-up": return <div className="art names" aria-hidden="true"><p><del>Shivonne</del><ins>Siobhan</ins></p><div><span>Reykjavík</span><span>Whisprtypr</span><span>PostgreSQL</span></div></div>;
    default: return (
      <div className="art drop" aria-hidden="true">
        <div className="card"><Icon name="file" size={26} /><div><b>voice-note.ogg</b><span><i /></span></div><em><Icon name="check" size={16} /></em></div>
        <div className="sheet">{[92, 100, 84, 96, 58].map((w, i) => <i key={i} style={{ ...order(i), width: `${w}%` }} />)}</div>
      </div>
    );
  }
}
