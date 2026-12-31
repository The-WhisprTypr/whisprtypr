import { Downloads, SendLink } from "@/components/downloads";
import { A } from "@/components/link";
import { Head, Split } from "@/components/page";
import { meta } from "@/lib/meta";
import { GITHUB, LATEST, TRIAL } from "@/lib/site";

export const metadata = meta("/download");

export default function Download() {
  return (
    <main>
      <Head middle here="/download" title="Get Whisprtypr" lead={`Free, with no card and no account. The first ${TRIAL} days include everything in Pro.`}><SendLink /></Head>
      <Downloads />
      <Split title="From download to first sentence" text="It takes about five minutes, most of it waiting for a model.">
        <ol className="steps">
          <li><b>Install it.</b> Your computer will warn you, because the app isn&rsquo;t signed with a paid certificate yet. The guides for <A href="/help/install-on-windows">Windows</A>, <A href="/help/install-on-mac">Mac</A> and <A href="/help/install-on-linux">Linux</A> show what to press.</li>
          <li><b>Press &ldquo;Start 7-day free trial&rdquo;.</b> That is all of Pro, without a card. When it ends you are on the free plan.</li>
          <li><b>Pick your language and a model.</b> Each is marked Free or Pro. The free one is a good start for every language.</li>
          <li><b>Click where you want to type, hold Alt+Shift+S and talk.</b> Let go, and the words are there.</li>
        </ol>
      </Split>
      <Split title="What your computer needs">
        <dl className="leaves">
          <div><dt>Windows</dt><dd>Windows 11, or 64-bit Windows 10, build 19041 or newer</dd></div>
          <div><dt>Mac</dt><dd>macOS 13.4 or newer, with an Apple or Intel processor</dd></div>
          <div><dt>Linux</dt><dd>Ubuntu 24.04, Debian 13, Fedora 40 or newer, in an X11 session. <A href="/voice-typing-for-linux">Wayland isn&rsquo;t supported yet</A></dd></div>
          <div><dt>Memory</dt><dd>Any ordinary computer will do. The largest speech models in Pro want 4 to 10 GB free</dd></div>
          <div><dt>A microphone</dt><dd>The one in your laptop is fine</dd></div>
        </dl>
      </Split>
      <section className="wrap next"><h2>More about your system</h2><div><A href="/voice-typing-for-windows"><b>Voice typing for Windows</b><span>Next to Windows + H</span></A><A href="/voice-typing-for-mac"><b>Dictation for Mac</b><span>Next to Apple&rsquo;s own</span></A><A href="/voice-typing-for-linux"><b>Voice typing for Linux</b><span>X11, Wayland and installing</span></A></div></section>
      <Split title="Check what you downloaded" text="For the careful, and for IT teams.">
        <ul className="notes">
          <li>Every version comes with a list of checksums, <a href={`${LATEST}/download/SHA256SUMS.txt`}>SHA256SUMS.txt</a>, so you can see that a file is the one we made.</li>
          <li>Files are built in public by GitHub from the <a href={GITHUB}>source code</a>. Updates inside the app are signed, and the app refuses one that isn&rsquo;t.</li>
          <li>Older versions stay on the <a href={`${GITHUB}/releases`}>releases page</a>.</li>
        </ul>
      </Split>
    </main>
  );
}
