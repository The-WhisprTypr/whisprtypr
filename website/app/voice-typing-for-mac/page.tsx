import { A } from "@/components/link";
import { Split } from "@/components/page";
import { System } from "@/components/system";
import { meta } from "@/lib/meta";

const path = "/voice-typing-for-mac";
export const metadata = meta(path);

export default function Mac() {
  return (
    <System
      path={path} title="Dictation for Mac" lead="Your Mac already takes dictation, and for many people that is enough. Here is what it does well, what it leaves out, and a free app that fills the gap." needs="Free. For macOS 13.4 or newer, on Apple M1 or newer and on Intel."
      own={{
        title: "Apple\u2019s Dictation, or an app", name: "Apple Dictation", text: <>Turn Apple&rsquo;s on under <b>System Settings, Keyboard, Dictation</b>. This is how the two differ.</>,
        table: [
          ["On your Mac", "Every language, once the model is there", "For some languages, after a download"],
          ["Hindi", "Yes, on your Mac", "Yes, but not on the on-device list"],
          ["Price", "Free. Pro $39 once, Team $99 once", "Free, part of macOS"],
          ["When it stops", "When you let go of the key", "After 30 seconds without speech, or when you stop it"],
          ["Choice of speech model", "Yes, from small and quick to large and careful", "None"],
          ["Source code", "Open", "Closed"],
        ],
        after: <>Checked 31 December 2026 on <a href="https://support.apple.com/guide/mac-help/use-dictation-mh40584/mac" rel="nofollow">Apple&rsquo;s guide</a> and its <a href="https://www.apple.com/macos/feature-availability/" rel="nofollow">list of languages</a>.</>,
      }}
      steps={[
        <><b>Choose your Mac</b> on the <A href="/download">download page</A>: Apple M1 or newer, or Intel. Drag the app into Applications.</>,
        <><b>Open it once past the warning.</b> macOS says it was not opened, because the app isn&rsquo;t checked by Apple yet. Go to System Settings, Privacy &amp; Security, and press <b>Open Anyway</b>.</>,
        <><b>Allow the microphone and Accessibility.</b> Accessibility is what lets it type into other apps.</>,
        <><b>Take a model, click where you want to type, hold Option+Shift+S and talk.</b></>,
      ]}
      list={[
        { q: "Does it work on an Intel Mac?", a: "Yes, there is a separate download for Intel. Take the speech model marked Free there. It is small and runs well." },
        { q: "Why does it need Accessibility?", a: "macOS lets an app type into other apps only with that permission. Whisprtypr uses it to put your words at the cursor and to press the keys you ask for by voice." },
        { q: "Is it on the App Store?", a: "No. You download it from us, and the files are built in public on GitHub." },
        { q: "Which model should I take?", a: <>The one marked Free is a good start for everyone. With Pro, the app marks a recommended one as well. <A href="/help/choose-a-model">More about choosing</A>.</> },
        { q: "How is it different from Superwhisper?", a: <>Both work offline. Superwhisper&rsquo;s lifetime licence costs more, and it has iPhone apps, which we don&rsquo;t. <A href="/alternatives/superwhisper">Side by side</A>.</> },
      ]}
    >
      <Split title="When Apple&rsquo;s Dictation is enough"><ul className="ticked"><li>You speak English, Spanish, French, German or another language it handles on the Mac itself</li><li>You want something that is simply there</li><li>You also dictate on an iPhone and like it to work the same way</li></ul><p className="after">In that case, use it. It is free too.</p></Split>
    </System>
  );
}
