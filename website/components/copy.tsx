"use client";
import { useState } from "react";
export function Copy({ text, label = "Copy" }: { text: string; label?: string }) {
  const [said, setSaid] = useState("");
  const copy = async () => {
    try { await navigator.clipboard.writeText(text); setSaid("Copied"); } catch { setSaid("Select it and copy by hand"); }
    setTimeout(() => setSaid(""), 1800);
  };
  return <button type="button" className="btn quiet small" onClick={copy} aria-live="polite">{said || label}</button>;
}
