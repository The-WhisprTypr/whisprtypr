import { A } from "@/components/link";
import { Split } from "@/components/page";
import { System } from "@/components/system";
import { meta } from "@/lib/meta";

const path = "/voice-typing-for-windows";
export const metadata = meta(path);
const MS = "https://support.microsoft.com/en-us/windows/use-voice-typing-to-talk-instead-of-type-on-your-pc-fec94565-c4bd-329d-e59a-af033fa5689f";

export default function Windows() {
  return (
    <System
      path={path} title="Voice typing for Windows" lead="Windows has voice typing built in, and it may be all you need. When you want it offline, in another language or in the same way everywhere, there is a free app." needs="Free. For Windows 11 and 64-bit Windows 10, build 19041 or newer."
      own={{
        title: "Windows + H, or an app", name: "Windows voice typing", text: <>Press <b>Windows key + H</b> in any text box and Windows starts listening. This is how the two differ.</>,
        table: [
          ["Internet", "Only to download a model", "Always. Your speech goes to Microsoft\u2019s online service"],
          ["Price", "Free. Pro $39 once, Team $99 once", "Free, part of Windows"],
          ["To start", "Hold a key you choose, let go when done", "Windows key + H"],
          ["Languages", "75 in the free plan", "36 on the Windows 11 list, Hindi, Tamil and Telugu included"],
          ["Your own names and words", "Yes, a list you control", "No list you can edit that we found"],
        ],
        after: <>Checked 31 December 2026 on <a href={MS} rel="nofollow">Microsoft&rsquo;s support page</a>.</>,
      }}
      steps={[
        <><b>Get the installer</b> from the <A href="/download">download page</A> and open it. Windows says &ldquo;Windows protected your PC&rdquo;, because the app isn&rsquo;t signed with a paid certificate yet. Choose <b>More info</b>, then <b>Run anyway</b>. The <A href="/help/install-on-windows">install guide</A> shows how to check the file first.</>,
        <><b>Open Models and take the one marked Free.</b> It is about 35 MB for one group of languages. Pick the language you speak.</>,
        <><b>Click into Word, Outlook, a browser or a chat.</b></>,
        <><b>Hold Alt+Shift+S, talk, let go.</b> The words are at your cursor.</>,
      ]}
      list={[
        { q: "Windows + H does nothing. What can I check?", a: "First, that the cursor is in a text box. Second, that you are online: it doesn\u2019t work without the internet. Third, that the microphone is allowed under Settings, Privacy and security, Microphone. Last, that your keyboard language is one that voice typing knows." },
        { q: "Does it work in Microsoft Word?", a: "Yes. Whisprtypr types wherever your cursor is: Word, Excel, Outlook, Teams, a browser or Notepad. You don\u2019t need Microsoft 365 for it." },
        { q: "Will it slow down my PC?", a: "The free speech model runs on an ordinary processor, with no graphics card. It works for the moment you talk and rests in between." },
        { q: "Some programs ignore the text. Why?", a: <>Windows doesn&rsquo;t let an ordinary app type into a program that runs as administrator. More under <A href="/help/nothing-is-typed">Nothing is typed</A>.</> },
      ]}
    >
      <Split title="When Windows + H is enough"><ul className="ticked"><li>You are always online, and it is fine that your speech goes to Microsoft</li><li>You speak a language on its list</li><li>You dictate now and then, and don&rsquo;t want to install anything</li></ul><p className="after">In that case, use it. It is a good tool.</p></Split>
    </System>
  );
}
