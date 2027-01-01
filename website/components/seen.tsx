"use client";
import { usePathname } from "next/navigation";
import { useEffect } from "react";

/** Marks parts of the page as they come into view: data-rise appears once, data-play runs only while visible. */
export function Seen() {
  const path = usePathname();
  useEffect(() => {
    if (matchMedia("(prefers-reduced-motion:reduce)").matches) return;
    const rise = new IntersectionObserver((all) => {
      for (const e of all) if (e.isIntersecting) { e.target.classList.add("in"); rise.unobserve(e.target); }
    }, { rootMargin: "0px 0px -8% 0px" });
    const play = new IntersectionObserver((all) => { for (const e of all) e.target.classList.toggle("play", e.isIntersecting); }, { threshold: 0.25 });
    for (const el of document.querySelectorAll("[data-rise]")) {
      if (el.getBoundingClientRect().top < innerHeight) continue;
      el.classList.add("out");
      rise.observe(el);
    }
    for (const el of document.querySelectorAll("[data-play]")) play.observe(el);
    return () => { rise.disconnect(); play.disconnect(); };
  }, [path]);
  return null;
}
