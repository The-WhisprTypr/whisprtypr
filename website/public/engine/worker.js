/* Speech to text inside the browser: TinyASR (Apache-2.0, github.com/dkaraush/tinyasr) as WebAssembly.
   Audio comes in from the page, words go back to the page. This file makes no network requests. */
let x = null, vad = null, M = 0, S = 0;
const models = {};
const mem = () => new Uint8Array(x.memory.buffer);
function str(p) { if (!p) return ""; const m = mem(); let e = p; while (m[e]) e++; return new TextDecoder().decode(m.slice(p, e)); }
function put(b) { const p = x.tinyasr_alloc(b.length); mem().set(b, p); return [p, b.length]; }
function free([p, n]) { x.tinyasr_dealloc(p, n); }

function load(name, buf) {
  if (models[name]) return;
  const a = put(new Uint8Array(buf)), v = put(vad), err = x.tinyasr_alloc(256);
  mem()[err] = 0;
  const m = x.tinyasr_load(a[0], a[1], v[0], v[1], err, 256);
  free(a); free(v);
  const why = str(err); x.tinyasr_dealloc(err, 256);
  if (!m) throw new Error(why || "could not load " + name);
  models[name] = m;
}

function start(name, lang) {
  if (S) { x.tinyasr_session_free(S); S = 0; }
  M = models[name];
  const l = put(new TextEncoder().encode(lang + "\0")), err = x.tinyasr_alloc(512);
  mem()[err] = 0;
  S = x.tinyasr_session_new(M, l[0], x.tinyasr_clock(), 1, 0, err, 512);
  const why = str(err); free(l); x.tinyasr_dealloc(err, 512);
  if (!S) throw new Error(why || "could not start");
}

function push(a) {
  const n = a.length * 4, p = x.tinyasr_alloc(n);
  new Float32Array(x.memory.buffer, p, a.length).set(a);
  try { return JSON.parse(str(x.tinyasr_session_push(S, p, a.length))); } finally { x.tinyasr_dealloc(p, n); }
}

/* A whole recording. The page hears about every part as soon as it is ready. */
function read(name, lang, pcm) {
  const l = put(new TextEncoder().encode(lang + "\0")), err = x.tinyasr_alloc(512);
  mem()[err] = 0;
  const F = x.tinyasr_file_new(models[name], l[0], 0, err, 512), why = str(err);
  free(l); x.tinyasr_dealloc(err, 512);
  if (!F) throw new Error(why || "could not start");
  const drain = () => { for (let p; (p = x.tinyasr_file_next(F)); ) { const words = JSON.parse(str(p)); postMessage({ type: "piece", words, share: Math.min(1, x.tinyasr_file_position(F) * 16000 / pcm.length) }); } };
  try {
    for (let i = 0; i < pcm.length; i += 160000) {
      const part = pcm.subarray(i, i + 160000), n = part.length * 4, p = x.tinyasr_alloc(n);
      new Float32Array(x.memory.buffer, p, part.length).set(part);
      x.tinyasr_file_push(F, p, part.length); x.tinyasr_dealloc(p, n);
      drain();
    }
    x.tinyasr_file_finish(F); drain();
  } finally { x.tinyasr_file_free(F); }
}

onmessage = ({ data: m }) => {
  try {
    if (m.type === "init") {
      vad = new Uint8Array(m.vad);
      x = new WebAssembly.Instance(new WebAssembly.Module(m.wasm), { env: { now: () => performance.now() / 1000 } }).exports;
      postMessage({ type: "ready" });
    } else if (m.type === "model") {
      load(m.name, m.buf); postMessage({ type: "loaded" });
    } else if (m.type === "read") {
      read(m.name, m.lang, m.pcm); postMessage({ type: "read" });
    } else if (m.type === "start") {
      start(m.name, m.lang);
    } else if (m.type === "audio") {
      if (S) postMessage({ type: "words", turn: m.turn, events: push(m.pcm) });
    } else if (m.type === "stop") {
      if (S) { postMessage({ type: "words", turn: m.turn, events: JSON.parse(str(x.tinyasr_session_finish(S))) }); x.tinyasr_session_free(S); S = 0; }
      postMessage({ type: "stopped", turn: m.turn });
    }
  } catch (e) { postMessage({ type: "error", text: String((e && e.message) || e) }); }
};
