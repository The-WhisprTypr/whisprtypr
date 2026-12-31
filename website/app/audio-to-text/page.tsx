import { Data, tool } from "@/components/data";
import { Faq, type Question } from "@/components/faq";
import { A } from "@/components/link";
import { End, Head, Split } from "@/components/page";
import { Reader } from "@/components/reader";
import { meta } from "@/lib/meta";

const path = "/audio-to-text";
export const metadata = meta(path);

const list: Question[] = [
  { q: "How do I get a WhatsApp voice note onto this page?", a: "On a phone, press and hold the voice note, choose Share or Forward, then save it to your files. On a computer, open WhatsApp Web, point at the voice note, open its menu and choose Download. The file ends in .ogg or .opus. Drop it here as it is." },
  { q: "Is the file uploaded?", a: "No. Your browser opens the file and the speech model runs on your own device. We couldn\u2019t listen to it if we wanted to." },
  { q: "How long does it take?", a: "On an ordinary laptop a one-minute voice note takes roughly 10 to 15 seconds, after the first download of about 35 MB. A phone may take longer. Leave the page open while it works." },
  { q: "Is there a limit?", a: <>The page reads the first 15 minutes of a file, up to 300 MB, one file at a time. There is no limit on how many you do. For lectures, whole folders and YouTube links there is <A href="/features/file-transcription">the desktop app</A>, where recordings are part of Pro.</> },
  { q: "My file doesn\u2019t open. Why?", a: "Browsers differ in what they can read. MP3, M4A and WAV open everywhere. Voice notes in OGG or Opus open in Chrome, Edge and Firefox, and in recent versions of Safari. AMR files from old phones usually don\u2019t open." },
  { q: "Can it tell who is speaking?", a: "No. You get one text, with a new paragraph after a longer pause." },
];

export default function AudioToText() {
  return (
    <main className="tool">
      <Data of={tool(path, "Audio to text", "en")} />
      <Head middle here={path} title="Audio to text" lead="Drop in a WhatsApp voice note, an MP3 or a video and read it instead. Free, in 75 languages, and the file never leaves your device." />
      <Reader />

      <Split title="How to use it">
        <ol className="steps">
          <li><b>Choose the language</b> that is spoken in the recording. The model doesn&rsquo;t guess it.</li>
          <li><b>Choose your file</b> or drop it on the box. The first time, your browser downloads a speech model.</li>
          <li><b>Read along</b> while the text appears, then copy it, or save it as text or as subtitles.</li>
        </ol>
      </Split>
      <Split title="What people use it for">
        <ul className="ticked"><li>Reading a long voice note in a meeting, a class or a quiet room</li><li>Finding the address or the number somebody said at minute three</li><li>Making subtitles for a short video. Save the .srt file and add it in your video editor</li><li>Getting a written copy of an interview, without handing it to a website</li></ul>
        <p className="after">Only use recordings you are allowed to use, and check names and numbers against the sound.</p>
      </Split>
      <Split title="Private because of how it works" text="Not because of a promise in small print.">
        <p className="lede">Most transcription sites upload your file to their server. This page does the opposite: it brings a small open-source speech model to your browser. Load the page, open one file, then turn off your internet and open another. It still works.</p>
      </Split>
      <Split title="Questions"><Faq list={list} /></Split>
      <section className="wrap next"><h2>Rather talk than read?</h2><div><A href="/voice-typing-online"><b>Voice typing online</b><span>Speak, and get text you can copy</span></A><A href="/features/file-transcription"><b>Recordings in the app</b><span>Any length, many files, and links</span></A><A href="/typing-vs-speaking"><b>Race your keyboard</b><span>How much faster is your voice?</span></A></div></section>
      <End title="Do it in every app" />
    </main>
  );
}
