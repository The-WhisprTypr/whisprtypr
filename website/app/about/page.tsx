import { A } from "@/components/link";
import { End, Head, Split } from "@/components/page";
import { meta } from "@/lib/meta";
import { GITHUB } from "@/lib/site";

export const metadata = meta("/about");

export default function About() {
  return (
    <main>
      <Head here="/about" title="Typing is the slow part" lead="You already know what you want to say. Whisprtypr lets you say it, and does the typing for you." />
      <Split title="What we believe">
        <ul className="notes">
          <li><b>Your voice is yours.</b> Speech models are now small enough to run on an ordinary laptop, so there is no good reason to send your voice to a server.</li>
          <li><b>A tool should be bought, not rented.</b> Dictation is free. If you want the rest, you pay once and it is yours, new versions included.</li>
          <li><b>Show the code.</b> When an app listens to you, you should be able to check what it does with that. All of it is <a href={GITHUB}>on GitHub</a>.</li>
          <li><b>Not only for English.</b> The free plan knows 75 languages and writes each one in its own script.</li>
        </ul>
      </Split>
      <Split title="Who makes it"><p className="lede">Whisprtypr is made by <a href="https://github.com/Johuniq">Johuniq</a>. Version 1.0 came out in September 2026, for Windows, Mac and Linux. There is no investor and there are no ads. Pro licences pay for the work.</p></Split>
      <Split title="How a model gets in"><p className="lede">We download it, give it real recordings, and count the wrong words. If it is too slow or gets too much wrong, it stays out, and if it is already in the app, it goes. We did that to our own list in December 2026. <A href="/blog/how-we-test-speech-models">Read how we test</A>.</p></Split>
      <Split title="What we haven&rsquo;t done yet"><p className="lede">There is no phone app. On Linux it needs X11, because Wayland isn&rsquo;t supported yet. The app isn&rsquo;t signed with a paid Microsoft or Apple certificate, so your computer warns you the first time. We would rather tell you here than have you find out.</p></Split>
      <End />
    </main>
  );
}
