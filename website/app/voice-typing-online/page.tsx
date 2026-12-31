import { Data, tool } from "@/components/data";
import { Faq, type Question } from "@/components/faq";
import { A } from "@/components/link";
import { End, Head, Split } from "@/components/page";
import { Writer } from "@/components/writer";
import { meta } from "@/lib/meta";
import { tongues } from "@/lib/tongues";

const path = "/voice-typing-online";
export const metadata = meta(path);

const list: Question[] = [
  { q: "Is it really free?", a: "Yes. No account, no word limit and no ads. It costs us almost nothing, because your own computer does the listening." },
  { q: "Is my voice uploaded?", a: <>No. The speech model runs inside your browser. Turn your Wi-Fi off once it is ready and it still works. The model comes from GitHub or Hugging Face, and nothing you say goes to them or to us. More in <A href="/privacy-policy">Privacy</A>.</> },
  { q: "Which browsers work?", a: "Current versions of Chrome, Edge, Firefox and Safari, on a computer or a phone. A recent phone or laptop keeps up with your voice. A very old one may fall behind." },
  { q: "Do I have to say \u201ccomma\u201d and \u201cfull stop\u201d?", a: "No. The model hears where a sentence ends and adds the punctuation itself. Check it before you send something important." },
  { q: "Why is the first start slow?", a: "Your browser downloads the speech model for your language, about 35 MB. It keeps it, so the next start takes a second or two." },
  { q: "Can I use it for a recording?", a: <>Yes, on another page: <A href="/audio-to-text">audio to text</A> reads voice notes, MP3 files and videos.</> },
];

export default function Online() {
  return (
    <main className="tool">
      <Data of={tool(path, "Voice typing online", "en")} />
      <Head middle here={path} title="Voice typing online" lead="Press the button and talk. Your words turn into text you can edit, copy or save. It is free, and your voice stays on this device." />
      <Writer />

      <Split title="How to use it">
        <ol className="steps">
          <li><b>Choose the language you speak.</b> There are {tongues.length}, from English and Spanish to Hindi, Arabic and Japanese.</li>
          <li><b>Press &ldquo;Start talking&rdquo;</b> and allow the microphone. The first time, wait for the speech model to download.</li>
          <li><b>Talk in whole sentences.</b> The words appear while you speak, and the last few may still change.</li>
          <li><b>Press &ldquo;Stop&rdquo;,</b> fix what needs fixing, and copy the text. To add more, click where it should go and start again.</li>
        </ol>
      </Split>

      <Split title="Why it doesn&rsquo;t need a server" text="Most voice typing pages send your microphone to a speech service, often Google&rsquo;s, and many work only in Chrome because of that.">
        <p className="lede">This page downloads a small open-source speech model and runs it in your browser. That is why it works in Firefox and Safari too, why there is nothing to sign up for, and why it goes on working when the internet doesn&rsquo;t. In our own small test it got about 7 words in 100 wrong in English. <A href="/blog/how-we-test-speech-models">See the test</A>.</p>
      </Split>

      <Split title="On this page, or in every app" text="A web page can only type into itself. The free app types wherever your cursor is.">
        <div className="scroll"><table className="plain"><thead><tr><th /><th>This page</th><th>The free app</th></tr></thead><tbody>
          <tr><td>Where the words go</td><td>Into the box above</td><td>Into Word, email, chat, any app</td></tr>
          <tr><td>How you start</td><td>A button</td><td>Hold a key, from anywhere</td></tr>
          <tr><td>Languages</td><td>{tongues.length}</td><td>{tongues.length}</td></tr>
          <tr><td>Internet</td><td>To open the page</td><td>Only to download it</td></tr>
          <tr><td>Your own names and words</td><td>No</td><td>Yes</td></tr>
          <tr><td>Runs on</td><td>Phone and computer</td><td>Windows, Mac and Linux</td></tr>
        </tbody></table></div>
        <p className="after">Get it for <A href="/voice-typing-for-windows">Windows</A>, <A href="/voice-typing-for-mac">Mac</A> or <A href="/voice-typing-for-linux">Linux</A>.</p>
      </Split>

      <Split title="Languages you can speak" text="Pick one before you start. The model writes each in its own script."><p className="lede">{tongues.map((t) => t.name).join(", ").replace(/, ([^,]*)$/, " and $1")}.</p></Split>
      <Split title="Questions"><Faq list={list} /></Split>
      <End title="Take it to every app" />
    </main>
  );
}
