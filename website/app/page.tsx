import { Data, maker } from "@/components/data";
import { Demo } from "@/components/demo";
import { Downloads, SendLink, TryButton } from "@/components/downloads";
import { Art } from "@/components/art";
import { Faq } from "@/components/faq";
import { Icon } from "@/components/icons";
import { A } from "@/components/link";
import { Plans } from "@/components/plans";
import { Race } from "@/components/race";
import { Strands } from "@/components/strands";
import { leaves, plans, questions } from "@/lib/facts";
import { meta } from "@/lib/meta";
import { search } from "@/lib/search";
import { GITHUB, SITE } from "@/lib/site";

export const metadata = meta("/");
const app = {
  "@type": "SoftwareApplication", "@id": `${SITE}/#app`, name: "Whisprtypr", url: SITE, description: search["/"][1], image: `${SITE}/og/home.png`,
  applicationCategory: "UtilitiesApplication", operatingSystem: "Windows 10, Windows 11, macOS 13.4 or newer, Linux", downloadUrl: `${SITE}/download`, releaseNotes: `${SITE}/changelog`,
  license: `${GITHUB}/blob/main/LICENSE`, publisher: { "@id": maker["@id"] },
  offers: plans.map((p) => ({ "@type": "Offer", name: p.name, price: p.price, priceCurrency: "USD", url: `${SITE}/pricing` })),
};
const site = { "@type": "WebSite", "@id": `${SITE}/#site`, name: "Whisprtypr", url: `${SITE}/`, inLanguage: "en", publisher: { "@id": maker["@id"] } };

export default function Home() {
  return (
    <>
      <Data of={{ "@graph": [maker, site, app] }} />
      <header className="hero" id="top">
        <h1>Talk. It types.</h1>
        <p>Voice typing for Windows, Mac and Linux. Hold a key, speak, and the words appear at your cursor in any app, with no internet needed.</p>
        <div className="act"><TryButton /><A className="btn quiet" href="/pricing">See the price</A></div>
        <small>Free forever, no card. Pro is $39 once. Team is $99 once, for five people.</small>
      </header>
      <Demo />

      <main>
        <section className="wrap" id="features">
          <h2 data-rise="">Made for how people really talk</h2>
          <div className="tiles">
            <article className="wide" data-rise="" data-play=""><Art of="live-typing" /><h3><A href="/features/live-typing">Words land while you speak</A></h3><p>Turn on live typing and you don&rsquo;t wait for the end of the sentence.</p></article>
            <article className="hot" data-rise=""><Art of="offline" /><h3><A href="/features/offline">Works with no internet</A></h3><p>The speech model sits on your computer. So does your voice.</p></article>
            <article data-rise=""><Art of="languages" /><h3><A href="/features/languages">75 languages, for free</A></h3><p>From Spanish and Hindi to Arabic and Japanese, each in its own script.</p></article>
            <article data-rise="" data-play=""><Art of="code-dictation" /><h3><A href="/features/code-dictation">Speaks code</A></h3><p>Say casing, symbols and file names. They come out as code.</p></article>
            <article data-rise=""><Art of="voice-commands" /><h3><A href="/features/voice-commands">Presses keys for you</A></h3><p>Say a command on its own and your hands stay off the keyboard.</p></article>
            <article data-rise="" data-play=""><Art of="clean-up" /><h3><A href="/features/clean-up">Tidies up after you</A></h3><p>No &ldquo;um&rdquo;, names spelled right, and a built-in AI that needs no key.</p></article>
            <article className="wide" data-rise="" data-play=""><Art of="file-transcription" /><h3><A href="/features/file-transcription">Turns recordings into text</A></h3><p>Drop in an audio or video file, or a WhatsApp or Telegram voice note.</p></article>
            <article className="wide" data-rise=""><Art of="meetings" /><h3><A href="/features/meetings">Takes notes in your calls</A></h3><p>A live transcript, answers while you talk, then a summary. No bot joins.</p></article>
            <article data-rise=""><Art of="live-translation" /><h3><A href="/features/live-translation">Types another language</A></h3><p>Say it in yours, and it is typed in theirs. Offline too.</p></article>
          </div>
          <p className="onward"><A href="/features">Everything it does</A></p>
        </section>

        <section className="wrap" id="race">
          <h2 data-rise="">Race your keyboard</h2>
          <p className="under" data-rise="">Type one sentence, then say it. The times are yours, not ours.</p>
          <Race />
        </section>

        <section className="wrap split" id="privacy">
          <div className="side" data-rise=""><h2>What leaves your computer</h2><p>The whole list, so you don&rsquo;t have to take our word for it. The code is public too. <A href="/features/offline">How offline works</A></p></div>
          <dl className="leaves" data-rise="">{leaves.map(([what, where], i) => <div key={what}><dt>{what}</dt><dd>{i ? where : <strong>{where}</strong>}</dd></div>)}</dl>
        </section>

        <section className="wrap" id="pricing">
          <h2 data-rise="">Free. Pro $39. Team $99.</h2>
          <Plans short />
          <p className="onward"><A href="/pricing">Compare Free and Pro</A></p>
        </section>

        <section className="wrap split" id="questions">
          <div className="side" data-rise=""><h2>Good questions</h2><p>The <A href="/help">help pages</A> have more, or write to <a href="mailto:hello@whisprtypr.app">hello@whisprtypr.app</a>.</p></div>
          <Faq list={questions} />
        </section>
      </main>

      <section className="end" id="download">
        <div className="scene"><Strands through="#dot" /><div className="dot" id="dot"><Icon name="mic" size={38} /></div></div>
        <h2>Your turn to talk</h2>
        <SendLink />
        <Downloads />
      </section>
    </>
  );
}
