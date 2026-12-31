import { tongue } from "./tongues";

/** Real dictation in the browser. The model is downloaded once; the visitor's voice never leaves the page. */
export type Word = { text: string; start: number; end: number; join?: boolean };
/** A language code from lib/tongues.ts */
export type Lang = string;
/** The ones offered in the small demo on the home page. */
export const LANGS = ["en", "es", "fr"].map((id) => ({ id, name: tongue(id).own }));

/** Both are pinned to one version, so a later change there cannot break this page. */
const HOSTS = process.env.NEXT_PUBLIC_MODEL_HOST
  ? [process.env.NEXT_PUBLIC_MODEL_HOST]
  : [
      "https://raw.githubusercontent.com/dkaraush/tinyasr/c2e03f26442ab2e4b9e14c3919a85eede2f86d84/models",
      "https://huggingface.co/TelegramMessenger/TinyASR/resolve/444b8ff30da9237f4b0e9532bf483d158dde40cb/models",
    ];
const CACHE = "whisprtypr-models-1";

/** WebAssembly with relaxed SIMD is faster, but not every browser has it. */
const RELAXED = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, 10, 15, 1, 13, 0, 65, 1, 253, 15, 65, 2, 253, 15, 253, 128, 2, 11]);

/** Can this browser run the speech model at all? */
export const canRead = () => typeof window !== "undefined" && "DecompressionStream" in window && "WebAssembly" in window && "OfflineAudioContext" in window;
export const canListen = () => canRead() && !!navigator.mediaDevices?.getUserMedia && "AudioWorkletNode" in window;

async function unzip(buf: ArrayBuffer) {
  const b = new Uint8Array(buf, 0, 2);
  if (b[0] !== 0x1f || b[1] !== 0x8b) return buf;
  return new Response(new Blob([buf]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
}
const bytes = (url: string) =>
  fetch(url).then((r) => {
    if (!r.ok) throw new Error(`${url}: ${r.status}`);
    return r.arrayBuffer();
  });

async function model(file: string, progress: (share: number) => void) {
  const store = await caches.open(CACHE).catch(() => null);
  const kept = await store?.match(`/models/${file}`).catch(() => undefined);
  if (kept) return kept.arrayBuffer();
  let failure: unknown;
  for (const host of HOSTS) {
    try {
      const res = await fetch(`${host}/${file}`);
      if (!res.ok || !res.body) throw new Error(`${res.status}`);
      const total = Number(res.headers.get("content-length")) || 36e6;
      const reader = res.body.getReader();
      const parts: BlobPart[] = [];
      let got = 0;
      for (;;) {
        const { done, value } = await reader.read();
        if (done) break;
        parts.push(value as BlobPart);
        got += value.length;
        progress(Math.min(0.99, got / total));
      }
      const blob = new Blob(parts);
      await store?.put(`/models/${file}`, new Response(blob)).catch(() => {});
      return blob.arrayBuffer();
    } catch (e) {
      failure = e;
    }
  }
  throw failure;
}

/** No empty words, and no full stop after a danda. */
const tidy = (words: Word[]) => words.filter((w) => w.text.trim()).map((w) => ({ ...w, text: w.text.replace(/\u0964\.$/, "\u0964") }));
export const line = (words: Word[]) => words.map((w, i) => (i && !w.join ? " " : "") + w.text).join("");

type Handlers = {
  words: (all: Word[]) => void;
  level: (loud: number) => void;
  failed: (why: string) => void;
};

export class Engine {
  private worker?: Worker;
  private stream?: MediaStream;
  private audio?: AudioContext;
  private waiting?: { ok: () => void; no: (e: Error) => void };
  private ready = new Set<string>();
  private sure: Word[] = [];
  private turn = 0;
  private hearing = false;
  private stopped?: () => void;
  private piece?: (words: Word[], share: number) => void;

  constructor(private on: Handlers) {}

  /** Asks for the microphone. Throws when the visitor or the browser says no. */
  async openMic() {
    if (this.stream?.active) return;
    this.stream = await navigator.mediaDevices.getUserMedia({
      audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: false },
    });
    const ctx = (this.audio = new AudioContext());
    await ctx.audioWorklet.addModule("/engine/mic.js");
    const node = new AudioWorkletNode(ctx, "mic");
    node.port.onmessage = ({ data }: MessageEvent<Float32Array>) => {
      if (!this.hearing) return;
      let sum = 0;
      for (const v of data) sum += v * v;
      this.on.level(Math.sqrt(sum / data.length));
      this.worker?.postMessage({ type: "audio", turn: this.turn, pcm: data }, [data.buffer]);
    };
    ctx.createMediaStreamSource(this.stream).connect(node);
    if (ctx.state === "suspended") await ctx.resume();
  }

  closeMic() {
    this.hearing = false;
    this.stream?.getTracks().forEach((t) => t.stop());
    void this.audio?.close();
    this.stream = undefined;
    this.audio = undefined;
  }

  async load(lang: Lang, progress: (share: number) => void) {
    const { file } = tongue(lang);
    if (this.ready.has(file)) return;
    if (!this.worker) {
      const wasm = WebAssembly.validate(RELAXED) ? "tinyasr-relaxed" : "tinyasr";
      const [w, vad] = await Promise.all([bytes(`/engine/${wasm}.wasm`), bytes("/engine/silero_vad.onnx.gz").then(unzip)]);
      const worker = new Worker("/engine/worker.js?2");
      worker.onmessage = (e) => this.message(e.data);
      worker.onerror = () => this.fail("The speech engine did not start.");
      this.worker = worker;
      await this.ask({ type: "init", wasm: w, vad }, [w, vad]);
    }
    const buf = await unzip(await model(file, progress));
    await this.ask({ type: "model", name: file, buf }, [buf]);
    this.ready.add(file);
    progress(1);
  }

  start(lang: Lang) {
    this.turn++;
    this.sure = [];
    this.worker?.postMessage({ type: "start", name: tongue(lang).file, lang: tongue(lang).code });
    void this.audio?.resume();
    this.hearing = true;
  }

  /** Resolves once the last word is in. */
  stop(): Promise<void> {
    this.hearing = false;
    const turn = this.turn;
    return new Promise((ok) => {
      this.stopped = ok;
      this.worker?.postMessage({ type: "stop", turn });
    });
  }

  /** A whole recording: 16 kHz, one channel. Slower and more accurate than live. `heard` gets all words so far and the share that is done. */
  async read(lang: Lang, pcm: Float32Array, heard: (words: Word[], share: number) => void) {
    const { file, code } = tongue(lang);
    const words: Word[] = [];
    this.piece = (more, share) => { words.push(...more); heard([...words], share); };
    await this.ask({ type: "read", name: file, lang: code, pcm }, [pcm.buffer as ArrayBuffer]);
    return words;
  }

  /** Stops everything at once, also a recording that is being read. */
  quit() {
    this.closeMic();
    this.worker?.terminate();
    this.worker = undefined;
    this.ready.clear();
    this.waiting?.no(new Error("stopped"));
    this.waiting = undefined;
  }

  private ask(message: object, transfer: Transferable[]) {
    return new Promise<void>((ok, no) => {
      this.waiting = { ok, no };
      this.worker!.postMessage(message, transfer);
    });
  }

  private fail(why: string) {
    this.waiting?.no(new Error(why));
    this.waiting = undefined;
    this.stopped?.();
    this.on.failed(why);
  }

  private message(m: { type: string; text?: string; words?: Word[]; share?: number; turn?: number; events?: { type: string; words?: Word[]; open?: Word[]; tail?: Word[] }[] }) {
    if (m.type === "piece") {
      this.piece?.(tidy(m.words ?? []), m.share ?? 0);
    } else if (m.type === "ready" || m.type === "loaded" || m.type === "read") {
      this.waiting?.ok();
      this.waiting = undefined;
    } else if (m.type === "error") {
      this.fail(m.text ?? "The speech engine stopped.");
    } else if (m.turn !== this.turn) {
      return;
    } else if (m.type === "stopped") {
      this.stopped?.();
    } else if (m.type === "words" && m.events?.length) {
      let rest: Word[] = [];
      for (const e of m.events) {
        if (e.type === "commit") this.sure.push(...(e.words ?? []));
        else if (e.type === "replace") this.sure = e.words ?? [];
        else if (e.type === "partial") rest = [...(e.open ?? []), ...(e.tail ?? [])];
        else continue;
        if (e.type !== "partial") rest = [];
      }
      if (m.events.some((e) => e.type !== "eou")) this.on.words(tidy([...this.sure, ...rest]));
    }
  }
}
