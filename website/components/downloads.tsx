"use client";
import { useEffect, useState } from "react";
import { A } from "./link";
import { LATEST, REPO, SITE } from "@/lib/site";

const SYSTEMS = [
  { name: "Windows", needs: "Windows 10 or 11, 64-bit", files: [["Installer (.exe)", /setup\.exe$/], ["For IT teams (.msi)", /\.msi$/]] },
  { name: "Mac", needs: "macOS 13.4 or newer", files: [["Apple M1 or newer", /aarch64\.dmg$/], ["Intel Mac", /x64\.dmg$/]] },
  { name: "Linux", needs: "Ubuntu 24.04, Debian 13, Fedora 40 or newer", files: [["Ubuntu and Debian (.deb)", /\.deb$/], ["Other Linux (.AppImage)", /\.AppImage$/]] },
] as const;

function device() {
  const ua = navigator.userAgent;
  if (/Android|iPhone|iPad|Mobile/i.test(ua) || (/Mac/.test(ua) && navigator.maxTouchPoints > 1)) return "phone";
  return /Windows/.test(ua) ? "Windows" : /Mac/.test(ua) ? "Mac" : /Linux|X11/.test(ua) ? "Linux" : "";
}
function useDevice() {
  const [d, set] = useState("");
  useEffect(() => set(device()), []);
  return d;
}

export function TryButton() {
  const d = useDevice();
  return <A className="btn" href="/download">{d === "phone" ? "Get it on my computer" : d ? `Download for ${d}` : "Download for free"}</A>;
}

/** Links to the files of the newest release, so the site never hands out an old version. */
export function Downloads() {
  const system = useDevice();
  const [files, setFiles] = useState<{ name: string; url: string }[]>([]);
  const [version, setVersion] = useState("");
  useEffect(() => {
    fetch(`https://api.github.com/repos/${REPO}/releases/latest`)
      .then((r) => (r.ok ? r.json() : null))
      .then((r) => {
        if (!r) return;
        setVersion(String(r.tag_name).replace(/^v/, ""));
        setFiles(r.assets.map((a: { name: string; browser_download_url: string }) => ({ name: a.name, url: a.browser_download_url })));
      })
      .catch(() => {});
  }, []);
  return (
    <>
      <div className="os">
        {SYSTEMS.map((s) => (
          <div key={s.name} className={s.name === system ? "yours" : undefined}>
            <h3>{s.name}</h3>
            {s.files.map(([label, match]) => <a key={label} href={files.find((f) => match.test(f.name))?.url ?? LATEST}>{label}</a>)}
            <p>{s.needs}</p>
          </div>
        ))}
      </div>
      <p className="ver">{version ? `Version ${version}. ` : ""}<A href="/changelog">What&rsquo;s new</A></p>
    </>
  );
}

export function SendLink() {
  const d = useDevice();
  const [label, setLabel] = useState("Send the link to my computer");
  if (d !== "phone") return null;
  const send = async () => {
    try {
      await navigator.share({ title: "Whisprtypr", url: SITE });
      return;
    } catch (e) {
      if ((e as Error).name === "AbortError") return;
    }
    try {
      await navigator.clipboard.writeText(SITE);
      setLabel("Link copied");
    } catch {
      setLabel("whisprtypr.app");
    }
  };
  return <div className="phone">Whisprtypr runs on a computer. Send yourself the link and open it there.<button className="btn" type="button" onClick={send}>{label}</button></div>;
}
