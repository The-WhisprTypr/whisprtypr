/* Turns the microphone's own rate into 16 kHz pieces of 40 ms. From the TinyASR web demo (Apache-2.0). */
class Mic extends AudioWorkletProcessor {
  constructor() { super(); this.r = sampleRate / 16000; this.t = 0; this.p = 0; this.q = 0; this.o = []; }
  process(i) {
    const c = i[0][0]; if (!c) return true;
    const r = this.r, n = c.length, x = new Float32Array(n);
    for (let j = 0; j < n; j++) { const a = j > 0 ? c[j - 1] : this.p, b = c[j], d = j + 1 < n ? c[j + 1] : c[j]; x[j] = r >= 2 ? (a + b + d) / 3 : b; }
    let t = this.t;
    while (t < n - 1) { const k = Math.floor(t), f = t - k, a = k < 0 ? this.q : x[k]; this.o.push(a + (x[k + 1] - a) * f); t += r; }
    this.t = t - n; this.p = c[n - 1]; this.q = x[n - 1];
    while (this.o.length >= 640) { const o = Float32Array.from(this.o.splice(0, 640)); this.port.postMessage(o, [o.buffer]); }
    return true;
  }
}
registerProcessor("mic", Mic);
