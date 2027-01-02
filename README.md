# Whisprtypr

> Speak at the speed of thought.

Open-source, local-first voice typing for your desktop.

[![Latest Release](https://img.shields.io/github/v/release/The-Whisprtypr/whisprtypr?label=Release)](https://github.com/The-Whisprtypr/whisprtypr/releases/latest)
[![License: AGPL-3.0](https://img.shields.io/badge/License-AGPL--3.0-blue.svg)](LICENSE)

**Hold a hotkey. Speak naturally. Release.** Your words are transcribed, cleaned up, and inserted directly where your cursor is. No switching windows. No breaking your flow. Just speak.

[Download](https://whisprtypr.app) · [Documentation](https://github.com/The-Whisprtypr/whisprtypr/blob/main/README.md) · [Report a Bug](https://github.com/The-Whisprtypr/whisprtypr/issues/new?template=bug_report.yml) · [Contribute](CONTRIBUTING.md)

---

## Features

- **Dictate anywhere** — global hotkeys, push-to-talk, toggle recording, and automatic insertion at the active cursor.
- **Local transcription** — Parakeet, TinyASR, Cohere Transcribe, Cohere 2 Nano, Nemotron 3.5, Qwen3-ASR and Whisper Large as downloadable models. No audio leaves your device by default.
- **Meetings** — a live transcript of both sides of a call, your notes, questions while it goes on, and a summary with action items. No bot joins, and the sound is not saved.
- **Live translation** — speak one language, type another, sentence by sentence, offline.
- **Type while speaking** — words appear at the cursor as you say them, with every local model. Off by default.
- **Cloud transcription (optional)** — Groq, OpenAI, Deepgram, and Mistral providers available when you need them.
- **AI clean-up without a key** — a built-in model tidies your text on your own computer, or use the Codex plan you already have.
- **AI clean-up with your key** — OpenAI, Anthropic, Gemini, DeepSeek, or a custom OpenAI-compatible endpoint.
- **Adapts to the app** — a style of its own for chat, AI assistants, code editors and email.
- **Snippets** — say "insert signature" and the whole signature is typed.
- **Spoken punctuation** — in English, German, French, Spanish, Italian, Portuguese, Dutch, Polish and Russian. Off by default.
- **Preview while speaking** — the recording pill shows your words before they are typed. Off by default.
- **Custom vocabulary** — define domain-specific terms that local models consistently mangle, and have them replaced automatically.
- **File transcription** — transcribe audio and video files with local or cloud-based engines.
- **Transcript history** — search, filter, copy, or save.
- **Voice commands** — say "undo that", "select all" or "press enter" on its own to use the keyboard hands-free. Off by default.
- **Code dictation** — spoken casing, symbols, functions and file names for programming. Off by default.
- **Desktop integration** — system tray, background-ready, launch on startup, and recording overlays.
- **In-app updates** — background update checking with signed and verified installations.
- **Cross-platform** — Windows, macOS, and Linux desktop support.

## Free and Pro

Dictation with TinyASR is free, in 75 languages, without a time or word limit. Pro adds the other models, type while speaking, preview while speaking, meetings, file transcription, voice commands, code dictation, translation, AI formatting and cloud models. It is [paid once](https://whisprtypr.app/pricing). The first 7 days include everything.

## Quick Start

1. Download and install Whisprtypr for your platform.
2. Launch the app and choose a transcription model (local or cloud).
3. Set your recording hotkey in **Settings → Dictation**.
4. Place your cursor in any text field.
5. Press the shortcut, speak, and release.
6. Whisprtypr inserts the transcript at your cursor and stores it in local history.

## Privacy and Data Flow

Whisprtypr is offline-first. The selected mode determines what leaves your computer:

| Mode | Data Flow |
|------|-----------|
| Local transcription | Audio and transcripts stay on your device. Models are downloaded once and stored locally. |
| Cloud transcription | Audio is sent to your selected cloud provider for transcription. |
| Meetings | The transcript is made and kept on your computer. The sound is not saved. If you ask for a summary or an answer, the transcript and your notes go to the AI you connected. |
| Translation on this computer | Nothing leaves your computer. The model is downloaded once. |
| Translation online | The transcript is sent to [MyMemory](https://mymemory.translated.net), an online translation service. Only if you choose it. |
| Built-in AI clean-up | Nothing leaves your computer. The model is downloaded once. |
| AI clean-up with Codex or your key | Transcript is sent to that provider for rewriting. |
| Licence | Your key and the name of your computer are sent to Creem when you activate it and now and then after. Without the internet it works for 30 days. |
| Error reports | What broke, the app version and your system, to Sentry. No audio or transcripts. On at first; switch them off under Settings, App. |
| Usage numbers | Only if you say yes: a random number, the version, your system, your plan, the speech model and which features are on, once a day to whisprtypr.app. Turning it off deletes them. |
| Feedback | What you write, when you press Send, with the app version and your system. |

## Installation

### macOS

Requirements: macOS 13.4 or later, microphone permission, and Accessibility permission for cursor insertion.

1. Download the latest macOS package from [Releases](https://whisprtypr.app).
2. Open the DMG and drag Whisprtypr to Applications.
3. Open Whisprtypr. If macOS says it was not opened, click **Done**, go to **System Settings → Privacy & Security**, and click **Open Anyway**. This is needed once, because the app is not notarised by Apple yet.
4. Grant the requested permissions and download a transcription model.
5. Set your hotkey and start dictating.

### Windows

Requirements: 64-bit Windows 10 build 19041 or later, or Windows 11.

1. Download the latest Windows installer from [Releases](https://whisprtypr.app).
2. Run the installer and complete the setup wizard.
3. Choose a model, set hotkeys, and grant microphone access.
4. Press the recording hotkey and speak.

> **Note:** Whisprtypr is not yet signed with a Windows code-signing certificate. Windows may show an "Unknown publisher" warning. Click **More info** → **Run anyway** to continue.

### Linux

1. Download the latest AppImage, DEB, or RPM from [Releases](https://whisprtypr.app).
2. **AppImage:** `chmod +x Whisprtypr_*.AppImage` then `./Whisprtypr_*.AppImage`
3. **DEB:** `sudo apt install ./whisprtypr_*.deb`
4. **RPM:** `sudo dnf install ./whisprtypr-*.rpm`
5. Complete the setup wizard and start dictating.

> **Note:** PulseAudio or ALSA is required for microphone access on Linux.

## Architecture

| Layer | Technology |
|-------|-----------|
| Desktop shell | Tauri v2 (windowing, menus, updater, permissions, packaging) |
| Frontend | React 19, TypeScript, Tailwind CSS |
| Backend | Rust (audio recording, transcription orchestration, hotkeys, history, cursor insertion) |
| Linux | Ubuntu 24.04, Debian 13, Fedora 40 or newer (glibc 2.39) |
| Local engines | Parakeet v2, v3 and [Ultra](https://huggingface.co/FarhadShabani/parakeet-ultra-onnx-w8); Nemotron 3.5; Cohere 2 Nano; [TinyASR](https://github.com/dkaraush/tinyasr) (75 languages); Cohere Transcribe; Qwen3-ASR 0.6B and 1.7B; Whisper Large v3 and v3 Turbo |
| Translation | [Hy-MT3 1.8B](https://huggingface.co/tencent/Hy-MT3-1.8B) by Tencent (Apache 2.0), as a 4-bit [ONNX export](https://huggingface.co/jiangzhuo9357/Hy-MT3-1.8B-ONNX), on ONNX Runtime |
| Cloud engines | Groq, OpenAI, Deepgram, Mistral |

## Build from Source

Prerequisites:

- Node.js LTS and pnpm
- Rust stable toolchain
- Tauri v2 platform prerequisites for your operating system

```sh
git clone https://github.com/The-Whisprtypr/whisprtypr.git
cd whisprtypr
pnpm install
cd src-tauri
cargo build
```

Useful checks:

```sh
pnpm run typecheck
cd src-tauri && cargo test -j 1
```

## How It Works

1. **Record** with push-to-talk or toggle mode.
2. **Transcribe** speech into text with your selected model.
3. **Clean up** the output with optional post-processing.
4. **Insert or copy** the result into your current workflow.
5. **Reuse** through searchable local history.

## Who It Is For

- Writers capturing ideas quickly
- Developers dictating notes, paths, commands, and technical text
- Professionals replying to messages and drafting documents
- Support and operations teams handling repetitive text entry
- Privacy-conscious users who prefer local-first tools

## Contributing and Support

- Report reproducible bugs through [GitHub Issues](https://github.com/The-Whisprtypr/whisprtypr/issues).
- Review existing issues and pull requests before starting overlapping work.
- Read [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), and [SECURITY.md](SECURITY.md) before opening an issue or pull request.

## License

Whisprtypr is licensed under the [GNU Affero General Public License v3.0](LICENSE).

The speech and language models are not part of this repository. The app downloads them when you ask for one, and they keep their own licences. Among them: Parakeet v2 and v3 by NVIDIA (CC BY 4.0), Parakeet Ultra by Moondream, trained further from NVIDIA's Parakeet v3 (CC BY 4.0), Nemotron 3.5 by NVIDIA (OpenMDW 1.1), Cohere Transcribe and Cohere 2 Nano by Cohere (Apache 2.0), and Hy-MT3 by Tencent (Apache 2.0). Some were converted to ONNX and made smaller.

This repository includes vendored third-party code under `src-tauri/vendor/`. Those components keep their own upstream license files where provided.
