import { A } from "@/components/link";
import { Split } from "@/components/page";
import { System } from "@/components/system";
import { meta } from "@/lib/meta";
import { GITHUB } from "@/lib/site";

const path = "/voice-typing-for-linux";
export const metadata = meta(path);

export default function Linux() {
  return (
    <System
      path={path} title="Voice typing for Linux" lead="Hold a key, talk, and the words appear in whatever window you are in. Offline, open source, with no terminal and no Python setup." needs="Free. For Ubuntu 24.04, Debian 13, Fedora 40 or newer, in an X11 session."
      own={{
        title: "An app, or your own script", name: "A home-made script", text: "Many people on Linux build their own dictation from an open speech model, a hotkey and xdotool. That works. This is what you save, and what you give up.",
        table: [
          ["To set up", "Install a .deb or run an AppImage", "Python or a compiler, a model, a hotkey, a script"],
          ["Speech models", "One for 75 languages, free. Larger ones in Pro", "Whatever you can get running"],
          ["Without a graphics card", "Fine. The free model is quick on a processor", "Depends on the model. Big ones are slow"],
          ["Languages", "75 in the free plan, 99 with Pro", "Whatever your model knows"],
          ["Wayland", "Not yet, see below", "Possible, with tools like ydotool or wtype"],
          ["Source code", <>Open, <a href={GITHUB}>AGPL-3.0</a></>, "Yours"],
        ],
      }}
      steps={[
        <><b>Ubuntu, Debian, Mint:</b> get the .deb from the <A href="/download">download page</A> and run <code>sudo apt install ./Whisprtypr_*.deb</code></>,
        <><b>Fedora, Arch and others:</b> get the AppImage, run <code>chmod +x Whisprtypr_*.AppImage</code>, and start it.</>,
        <><b>Open Models, take the one marked Free,</b> and pick the language you speak.</>,
        <><b>Click where you want to type, hold Alt+Shift+S and talk.</b></>,
      ]}
      list={[
        { q: "Does it work on Wayland?", a: "Not properly yet. The shortcut and the typing both go through X11, so in a Wayland session the key may not be noticed while another window is in front. Use an X11 session for now." },
        { q: "How do I see which one I have?", a: <>Run <code>echo $XDG_SESSION_TYPE</code>. It prints x11 or wayland.</> },
        { q: "It says GLIBC_2.39 not found.", a: "Your system is older than the app supports. Ubuntu 22.04 is one of those. Ubuntu 24.04 and Debian 13 are new enough." },
        { q: "Is it in Flathub, Snap or the AUR?", a: "No. There is a .deb and an AppImage, and both are on our releases page." },
        { q: "Can I build it myself?", a: <>Yes. It is Rust and Tauri, and the steps are in the <a href={GITHUB}>readme on GitHub</a>.</> },
      ]}
    >
      <Split title="X11 and Wayland" text="The question every Linux dictation tool has to answer, so here is ours.">
        <ul className="notes">
          <li><b>X11 works.</b> Cinnamon, on Linux Mint, and MATE and Xfce normally run on it.</li>
          <li><b>Wayland doesn&rsquo;t yet.</b> It keeps apps from listening to keys and typing into each other&rsquo;s windows, which is good for safety and hard for dictation.</li>
          <li><b>On Ubuntu 24.04</b> click your name on the login screen, open the cog in the corner, and choose <b>Ubuntu on Xorg</b>.</li>
          <li><b>Newest Ubuntu and Fedora with GNOME</b> no longer offer an X11 session. There, <A href="/voice-typing-online">voice typing in the browser</A> works, or an app such as Handy, which has notes on Wayland.</li>
        </ul>
      </Split>
    </System>
  );
}
