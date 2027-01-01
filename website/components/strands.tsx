"use client";
import { useEffect, useRef } from "react";
import { voice } from "@/lib/voice";

const ORANGE = "255,79,0";
const INK = "28,21,18";
/** Lengths of pretend words and the gaps between them, in pixels. */
const WORDS = [34, 12, 18, 12, 52, 12, 26, 12, 14, 12, 40, 12, 22, 12, 30, 12, 58, 12, 16, 12];
const LOOP = WORDS.reduce((a, b) => a + b, 0);

/**
 * The picture that explains the product: a voice comes in from the left as loose waves, goes through
 * the first visible element that matches `through`, and comes out on the right as tidy lines of text.
 */
export function Strands({ through }: { through: string }) {
  const ref = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = ref.current!;
    const c = canvas.getContext("2d")!;
    const calm = matchMedia("(prefers-reduced-motion:reduce)").matches;
    let w = 0, h = 0, x0 = 0, x1 = 0, cy = 0;
    const measure = () => {
      const box = canvas.getBoundingClientRect();
      const mid = [...document.querySelectorAll(through)].find((el) => el.getClientRects().length)?.getBoundingClientRect();
      const dpr = Math.min(2, devicePixelRatio || 1);
      w = box.width;
      h = box.height;
      canvas.width = w * dpr;
      canvas.height = h * dpr;
      c.setTransform(dpr, 0, 0, dpr, 0, 0);
      x0 = mid ? mid.left - box.left + 2 : w * 0.45;
      x1 = mid ? mid.right - box.left - 2 : w * 0.55;
      cy = mid ? (mid.top + mid.bottom) / 2 - box.top : h / 2;
    };

    /* Loudness over the last two seconds. The waves near the window show the newest sound last,
       so every syllable is seen travelling towards it. */
    const past = new Float32Array(120);
    let at = 0, soft = 0, flow = 0, moved = 0, last = 0, time = 0;

    const draw = () => {
      c.clearRect(0, 0, w, h);
      const small = w < 700;
      const count = small ? 18 : 34;
      const reach = Math.min(h * 0.46, small ? 74 : 210);
      const tight = small ? 14 : 34;
      const wide = small ? 2.3 : 1;
      const step = small ? 5 : 7;

      c.lineCap = "round";
      c.lineJoin = "round";
      const fade = c.createLinearGradient(0, 0, x0, 0);
      fade.addColorStop(0, `rgba(${ORANGE},0)`);
      fade.addColorStop(0.18, `rgba(${ORANGE},.75)`);
      fade.addColorStop(1, `rgba(${ORANGE},1)`);
      c.strokeStyle = fade;
      for (let i = 0; i < count; i++) {
        const u = (i / (count - 1)) * 2 - 1;
        const near = 1 - Math.abs(u);
        c.globalAlpha = 0.16 + 0.62 * near * near;
        c.lineWidth = 0.9 + near * 0.9;
        c.beginPath();
        for (let x = -step; x <= x0 + step; x += step) {
          const k = Math.min(1, Math.max(0, x / x0));
          const age = (1 - k) * 56;
          const a = past[(at + past.length - Math.floor(age)) % past.length];
          const b = past[(at + past.length - Math.floor(age) - 1) % past.length];
          const loud = a + (b - a) * (age % 1);
          const open = Math.pow(1 - k, 1.35);
          const belly = Math.sin(Math.PI * Math.min(1, k * 1.04));
          const wave =
            Math.sin(x * wide * 0.0105 - time * 1.5 + u * 1.5) * 0.5 +
            Math.sin(x * wide * 0.021 - time * 2.3 - u * 2.4) * 0.3 +
            Math.sin(x * wide * 0.047 - time * 5.2 + u * 5) * 0.34 * loud;
          const y = cy + u * (tight + (reach * 0.5 - tight) * open) + wave * reach * belly * (0.24 + 0.86 * loud);
          if (x <= -step) c.moveTo(x, y);
          else c.lineTo(x, y);
        }
        c.stroke();
      }

      /* Out: words, in straight lines. */
      const lines = small ? 5 : 11;
      const gap = small ? 15 : 25;
      const right = w - x1;
      c.lineWidth = small ? 4 : 6;
      const out = c.createLinearGradient(x1, 0, w, 0);
      out.addColorStop(0, `rgba(${ORANGE},1)`);
      out.addColorStop(Math.min(0.5, 90 / Math.max(right, 91)), `rgba(${ORANGE},.95)`);
      out.addColorStop(0.62, `rgba(${INK},.8)`);
      out.addColorStop(1, `rgba(${INK},0)`);
      c.strokeStyle = out;
      c.setLineDash(WORDS.map((v, i) => (i % 2 ? v + (small ? 2 : 5) : v * (small ? 0.6 : 1))));
      const loop = WORDS.reduce((s, v, i) => s + (i % 2 ? v + (small ? 2 : 5) : v * (small ? 0.6 : 1)), 0) || LOOP;
      for (let i = 0; i < lines; i++) {
        const u = i - (lines - 1) / 2;
        const edge = Math.abs(u) / ((lines - 1) / 2);
        const y = cy + u * gap;
        c.globalAlpha = 0.92 - 0.72 * edge;
        c.lineDashOffset = loop - ((moved + i * 97.3) % loop);
        c.beginPath();
        const bend = Math.min(right * 0.42, small ? 46 : 120);
        c.moveTo(x1 - 8, cy + u * (tight / lines) * 1.6);
        c.bezierCurveTo(x1 + bend * 0.5, cy + u * (tight / lines) * 1.6, x1 + bend * 0.5, y, x1 + bend, y);
        c.lineTo(w + 20, y);
        c.stroke();
      }
      c.setLineDash([]);
      c.globalAlpha = 1;
    };

    let frame = 0, seen = true;
    const tick = (now: number) => {
      frame = 0;
      if (!seen || document.hidden) return;
      const dt = Math.min(0.05, (now - last) / 1000 || 0.016);
      last = now;
      time += dt * (0.55 + soft * 0.9);
      const target = voice.speaking ? voice.level : 0.06;
      soft += (target - soft) * Math.min(1, dt * (target > soft ? 16 : 7));
      at = (at + 1) % past.length;
      past[at] = soft;
      flow += ((voice.speaking ? 150 : 12) - flow) * Math.min(1, dt * 2.5);
      moved += flow * dt;
      draw();
      frame = requestAnimationFrame(tick);
    };
    const run = () => {
      if (!frame && !calm) {
        last = performance.now();
        frame = requestAnimationFrame(tick);
      }
    };
    measure();
    past.fill(calm ? 0.5 : 0.06);
    draw();
    const size = new ResizeObserver(() => { measure(); draw(); });
    size.observe(canvas);
    for (const el of document.querySelectorAll(through)) size.observe(el);
    const sight = new IntersectionObserver(([e]) => { seen = e.isIntersecting; if (seen) run(); });
    sight.observe(canvas);
    document.addEventListener("visibilitychange", run);
    run();
    return () => {
      cancelAnimationFrame(frame);
      size.disconnect();
      sight.disconnect();
      document.removeEventListener("visibilitychange", run);
    };
  }, [through]);

  return <canvas ref={ref} className="strands" aria-hidden="true" />;
}
