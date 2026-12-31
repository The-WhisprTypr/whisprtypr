import { Copy } from "@/components/copy";
import { Logo } from "@/components/logo";
import { Head, Split } from "@/components/page";
import { meta } from "@/lib/meta";
import { EMAIL } from "@/lib/site";

export const metadata = meta("/brand");
const colours = [["Orange", "#FF4F00", "The one accent"], ["Ink", "#201515", "Text"], ["White", "#FFFFFF", "Background"], ["Soft", "#FAF8F6", "Quiet areas"]];
const words = [
  ["One line", "Whisprtypr is open-source voice typing for Windows, Mac and Linux that works on your own computer."],
  ["Short", "Whisprtypr turns talking into typing. Hold a key, speak, and the words appear at your cursor in any app. The speech model runs on your own computer, in 75 languages. It is open source and paid for once."],
];

export default function Brand() {
  return (
    <main>
      <Head here="/brand" title="Brand kit" lead={<>For articles, reviews and videos. The name is written Whisprtypr, with one capital letter. Need something else? Write to <a href={`mailto:${EMAIL}`}>{EMAIL}</a>.</>} />
      <section className="flush marks">
        <figure><div><Logo size={120} /></div><figcaption>Mark, orange<span><a href="/brand/whisprtypr-mark.svg" download>SVG</a><a href="/brand/whisprtypr-mark.png" download>PNG</a></span></figcaption></figure>
        <figure><div className="on-orange"><Logo size={120} /></div><figcaption>Mark, white<span><a href="/brand/whisprtypr-mark-white.svg" download>SVG</a><a href="/brand/whisprtypr-mark-white.png" download>PNG</a></span></figcaption></figure>
        <figure><div><img src="/brand/whisprtypr-app-icon.png" alt="Whisprtypr app icon" width={120} height={120} /></div><figcaption>App icon<span><a href="/brand/whisprtypr-app-icon.png" download>PNG</a></span></figcaption></figure>
      </section>
      <Split title="Colours"><ul className="swatches">{colours.map(([n, hex, use]) => <li key={hex}><i style={{ background: hex }} /><div><b>{n}</b><span>{use}</span></div><code>{hex}</code><Copy text={hex} /></li>)}</ul></Split>
      <Split title="Ready-made text"><ul className="notes copy">{words.map(([n, t]) => <li key={n}><b>{n}</b><p>{t}</p><Copy text={t} label="Copy the text" /></li>)}</ul></Split>
      <Split title="Please"><ul className="notes"><li>Leave some empty space around the mark.</li><li>Keep it orange, white or ink. Don&rsquo;t stretch it, tilt it or put it on a busy photo.</li><li>Don&rsquo;t use it as the icon of your own app, or in a way that looks like we made or approved something we didn&rsquo;t.</li></ul></Split>
    </main>
  );
}
