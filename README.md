<p align="center"><img src="website/public/logo.png" alt="" width="88"></p>
<h1 align="center">Whisprtypr</h1>
<p align="center">Talk, and it types. In every app, on your own computer.</p>

<p align="center">
  <a href="https://github.com/The-WhisprTypr/whisprtypr/releases/latest"><img src="https://img.shields.io/github/v/release/The-WhisprTypr/whisprtypr?label=release&color=ff4f00" alt="Latest release"></a>
  <a href="https://github.com/The-WhisprTypr/whisprtypr/actions/workflows/ci.yml"><img src="https://github.com/The-WhisprTypr/whisprtypr/actions/workflows/ci.yml/badge.svg?branch=main" alt="Tests"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue.svg" alt="License: AGPL-3.0"></a>
</p>

<p align="center">
  <a href="https://www.whisprtypr.app/download">Download</a> ·
  <a href="https://www.whisprtypr.app/help">Help</a> ·
  <a href="https://github.com/The-WhisprTypr/whisprtypr/discussions">Discussions</a> ·
  <a href="CONTRIBUTING.md">Contribute</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

![The home page of Whisprtypr: press Alt, Shift and D, and talk](docs/images/home.png)

Press a key, talk, and the words appear where your cursor is: in an email, a chat, a document or your code editor. The speech model runs on your computer, so it works without the internet and your voice stays with you. Windows, macOS and Linux.

## Install

| System | |
|---|---|
| **Windows** 10 (build 19041) or 11, 64-bit | [Download](https://www.whisprtypr.app/download) the installer. At the warning, choose **More info**, then **Run anyway** |
| **macOS** 13.4 or newer | [Download](https://www.whisprtypr.app/download) the disk image. After the warning, go to **System Settings, Privacy & Security** and choose **Open Anyway** |
| **Linux** with glibc 2.39: Ubuntu 24.04, Debian 13, Fedora 40 or newer | [Download](https://www.whisprtypr.app/download) the `.deb` or the AppImage. Typing into other apps needs an X11 session |

The warnings appear because the installers are not signed with a Microsoft or Apple certificate yet. Each release has a `SHA256SUMS.txt` to check your download. Step by step: [Windows](https://www.whisprtypr.app/help/install-on-windows), [Mac](https://www.whisprtypr.app/help/install-on-mac), [Linux](https://www.whisprtypr.app/help/install-on-linux).

## What it does

**Free, without a time or word limit**

- Dictation in every app, offline, in 75 languages
- Your own names and words, and snippets: say "insert signature" and it is typed
- "Um" and repeated words are left out, English grammar is checked, punctuation can be spoken in nine languages
- A searchable history, on your computer

**Pro, [paid once](https://www.whisprtypr.app/pricing), with 7 days to try**

- **Live typing:** words appear while you speak
- **Meetings:** a live transcript of both sides of a call, your notes, answers while it goes on, and a summary. No bot joins
- **Live translation:** speak one language, type another, offline
- Larger speech models, recordings and videos to text, voice commands, code dictation
- AI clean-up with a built-in model, or with your own key, Codex or Ollama

![A meeting in Whisprtypr, with notes on the left and the summary on the right](docs/images/meeting.png)

The code of the Pro features is here too. You may build it yourself; buying it gets you ready-made installers with updates, and pays for the work.

## Your privacy

With a speech model on your computer, **your voice and your words never leave it.** There is no account. The sound of a meeting is never saved.

Some features use the internet, such as cloud models, online translation, or an AI you connect yourself. They are off until you turn them on, and the app says what is sent and to whom. Usage numbers are anonymous and only sent if you say yes. Error reports hold no sound and no text, and you can switch them off.

The [privacy policy](https://www.whisprtypr.app/privacy-policy) has the whole list, and the code is here to check it.

## Build it yourself

With [Node.js](https://nodejs.org), [pnpm](https://pnpm.io), [Rust](https://rustup.rs) and the packages for your system from [CONTRIBUTING.md](CONTRIBUTING.md#run-the-app):

```sh
git clone https://github.com/The-WhisprTypr/whisprtypr.git
cd whisprtypr
pnpm install
pnpm tauri:dev
```

It is a [Tauri](https://tauri.app) app: React and TypeScript for the screens, Rust for sound, speech and typing. [Where things are](CONTRIBUTING.md#where-things-are) explains the folders.

## Help, and helping

- Something does not work: [help pages](https://www.whisprtypr.app/help), then a [bug report](https://github.com/The-WhisprTypr/whisprtypr/issues/new?template=bug_report.yml)
- A question or an idea: [Discussions](https://github.com/The-WhisprTypr/whisprtypr/discussions)
- A security problem: [privately, please](SECURITY.md)
- You want to take part: [CONTRIBUTING.md](CONTRIBUTING.md)

## Licence and credits

Whisprtypr is free software under the [GNU Affero General Public License v3.0](LICENSE). Libraries in `src-tauri/vendor` keep [their own licences](src-tauri/vendor/README.md).

The speech and language models are not in this repository. The app downloads them when you ask for one, and they keep their own licences. Some were converted to ONNX and made smaller.

| Model | By | Licence |
|---|---|---|
| [TinyASR](https://github.com/dkaraush/tinyasr) | Telegram | Apache 2.0 |
| [Parakeet v2](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v2) and [v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3) | NVIDIA | CC BY 4.0 |
| [Parakeet Ultra](https://huggingface.co/moondream/parakeet-ultra), trained further from Parakeet v3 | Moondream | CC BY 4.0 |
| [Nemotron 3.5](https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b) | NVIDIA | OpenMDW 1.1 |
| [Cohere Transcribe](https://huggingface.co/CohereLabs/cohere-transcribe-03-2026) and [Cohere 2 Nano](https://huggingface.co/CohereLabs/cohere-transcribe-2.0-nano) | Cohere | Apache 2.0 |
| Qwen3-ASR 0.6B and 1.7B, Qwen3 0.6B (built-in AI) | Alibaba | Apache 2.0 |
| Whisper Large v3, Whisper Large v3 Turbo | OpenAI | Apache 2.0, MIT |
| [Hy-MT3 1.8B](https://huggingface.co/tencent/Hy-MT3-1.8B) (translation) | Tencent | Apache 2.0 |
