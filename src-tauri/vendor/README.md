# Libraries we changed

Each folder keeps its own licence. They are here because the published version does not fit, not because we wrote them.

| Folder | From | Why it is here |
|---|---|---|
| `tinyasr` | [dkaraush/tinyasr](https://github.com/dkaraush/tinyasr) | Runs the free speech model. The one on crates.io is older and has another licence. |
| `ort` | [pykeio/ort](https://github.com/pykeio/ort) | Uses the functions of ONNX Runtime 1.23, which the Mac version ships with. 2.0.0-rc.12, otherwise the same. |
| `qwen3-asr` | [qwen3-asr](https://crates.io/crates/qwen3-asr) 0.2.2 | Picks CUDA or Metal when the app is built. |
| `esaxx-rs` | [esaxx-rs](https://crates.io/crates/esaxx-rs) 0.1.10 | Builds with the same C++ runtime as the rest on Windows. |
| `cpal-taps` | [RustAudio/cpal](https://github.com/RustAudio/cpal) 0.18.2 | Hears the sound of the computer on a Mac. Only the Mac part, because two full versions of cpal do not build together. |
