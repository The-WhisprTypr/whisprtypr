# Changelog

All notable changes to Whisprtypr will be documented in this file.

This project follows the spirit of [Keep a Changelog](https://keepachangelog.com/) and uses semantic version tags when releases are published.

## 1.4.0

### Added
- **Meetings.** Press Start listening when a call begins, and what you and the others say is written down live, next to your own notes. Ask questions while the call goes on, such as "What did I miss?", and get a summary with decisions and action items at the end. No bot joins, it works with every meeting app, and the sound is never saved. The transcript is made on your computer. Summaries and answers use the AI you connect: your key, your Codex plan or your own Ollama. Hearing the others needs Windows, macOS 14.6 or newer, or Linux with PulseAudio or PipeWire. Part of Pro.
- **Three new speech models**, all for computers without a graphics card. Cohere 2 Nano: 515 MB, 14 languages, the quickest of them. Nemotron 3.5: 680 MB, 32 languages, finds out by itself which one you speak. Parakeet Ultra: 800 MB, 25 European languages. Part of Pro.
- **Live translation, offline.** Speak one language and the app types another, sentence by sentence, while you go on talking. It runs on your own computer, in more than 90 languages. Download it once (1.25 GB) under Settings, Translation. Part of Pro.
- The translation model is Hy-MT3 1.8B by Tencent.
- **Try it during the set-up.** The last step has a field where your key works already, and you choose whether words are typed while you speak or when you stop.
- **Send feedback** from the side of every page. It needs no account any more.
- **Anonymous numbers, only if you say yes.** They tell us how many people use the app and which features. Never your voice, your texts or your name. Settings, App shows exactly what is sent, and turning it off deletes what was sent.

### Changed
- If you already use translation, it stays online with MyMemory until you choose "This computer". New installations start with "This computer".
- Parakeet models lose fewer words: the app now follows how long the model says each sound lasts.
- Once you use it regularly, the app asks a single time whether you want to star the project on GitHub.

## 1.3.0

### Changed
- **A new layout.** Seven pages instead of eleven, with one look everywhere. Settings are sorted into Dictation, Text, Translation, App, License and Help, and every setting says what it does in one sentence. Your settings stay as they are.
- **How your words arrive** is now one choice: when you stop, shown first, typed while you speak, or only copied.
- **A new Home.** Your key, large and clear, a wave that moves while you talk, your words on each day of the week, and the last things you said.
- **A shorter set-up.** Four steps. You choose your language and the app suggests a model for it.
- Transcribe is now Files, Vocabulary is Words & snippets, AI Formatting is AI clean-up.

### Added
- **Built-in AI clean-up, without a key.** Download it once under AI clean-up. It takes out false starts and fixes slips on your own computer, offline. If its answer says something you didn't, your own words are typed. Part of Pro.
- **Clean-up with your Codex plan.** If you use Codex on this computer, the app can use it. Part of Pro.
- **Adapts to the app.** With AI clean-up on, chat, AI assistants, code editors and email each get their own style, and you can add apps of your own. Three new styles: Chat Message, AI Prompt and Technical. Part of Pro.
- **Snippets.** Save a text under Words & snippets, say its phrase ("insert signature"), and the whole text is typed.
- **Spoken punctuation in nine languages**: English, German, French, Spanish, Italian, Portuguese, Dutch, Polish and Russian. Off at first, under Settings, Text.
- **Preview while speaking.** The recording pill shows your words before they are typed. Local models only, off at first. Part of Pro.
- "Um", "uh" and words said twice by accident are left out. You can switch this off under Settings, Text.
- Speaker labels for files, with a Deepgram model.

### Removed
- Transcription from web addresses. Recordings on your computer work as before.

## 1.2.2

### Changed
- Licences from our new Creem store work. Keys bought before keep working. Install this version before using a newly bought key.

## 1.2.1

### Fixed
- Linux: dictating into a terminal typed nothing. It works now, also in the terminals inside VS Code, Cursor and similar editors. Windows and macOS are not affected.

## 1.2.0

### Added
- **Free plan**: dictation with TinyASR is free in 75 languages, without a time or word limit. When the 7-day trial ends, the app goes on with TinyASR instead of stopping. Pro adds the other models, type while speaking, file transcription, voice commands, code dictation, translation, AI formatting and cloud models.
- **Licenses from Creem.** The License page shows the plan, how many computers use the key, and when it was last checked. "Check now" asks right away.

### Changed
- Licenses are now checked by Creem alone. Polar is gone from the app.
- A license works for 30 days without the internet. It was one day.
- Entering the same key again on the same computer no longer uses up another activation.
- License messages say what happened and what to do: wrong key, too many computers, switched off, expired, or no connection.

### Fixed
- "See the price" opened a page that does not exist.
- After a refund, the app could go on as if the license was still there.
- If the file with the license was lost, the app now asks for it again by itself instead of locking you out.
- Activating a license and removing it again ended a trial that still had days left.

## 1.1.1

### Fixed
- Version 1.1.0 needed a newer Linux than most people have and did not start on Ubuntu 24.04. It runs there again. Windows and macOS are not affected.

## 1.1.0

### Added
- **TinyASR (Telegram)**: New local model for 75 languages, including Bengali. Runs on any CPU and downloads one ~35 MB pack per group of languages, when that language is first chosen.
- **Type while speaking** (Settings > Output, off by default): the words appear at the cursor as they are said, with every local model. Nothing that was typed is changed afterwards. Models too slow for that type phrase by phrase, at each pause. Grammar check, voice commands, code dictation and AI formatting are skipped in this mode.
- **Cohere Transcribe** (14 languages) and **Qwen3-ASR 1.7B** (30 languages): two of the most accurate open models.
- **Microphone picker** in Settings and setup. The setup test now uses the same recorder as dictation and says when it hears nothing.
- **Code dictation** switch (off by default). It holds the programming features that used to be part of smart text processing: `camel case`, `function get user`, spoken symbols and `@file.ts` mentions. **Turn it on if you relied on them.**
- **Opus audio**: WhatsApp and Telegram voice notes, WebM and MKV files, plus MP4 and MOV video.
- Progress, a cancel button and an error per file when transcribing files. Dropping files on the window works.
- Update notices have an Install button. The provider used for AI formatting can be chosen.

### Changed
- The model list now holds only models that did well on real recordings. The smaller Whisper models are gone from it, because Parakeet and TinyASR are faster and more accurate. If you already downloaded one, it stays.
- Voice commands count only when said on their own, so "I am going home" no longer presses Home. They run in the order they were spoken, after the text before them is typed.
- Grammar check runs on English only and no longer "corrects" names or spelling.
- The recording overlay is a small window that lets clicks through. It also shows "Transcribing" and errors.
- Default cloud models replaced where the provider has retired them (Anthropic, Gemini, DeepSeek, Groq) or announced it (OpenAI, early 2027).
- The main window can be made smaller, minimised and maximised, and appears in the taskbar.

### Fixed
- Whisper dropped words when speech was fast, and transcribed other languages as English when set to auto-detect.
- AI formatting always failed and lost the dictation. If a provider fails now, the words are typed as spoken.
- Errors were never shown. They now appear in the app and on top of the window being worked in.
- A quick tap left the microphone on; a second dictation during processing was lost; recordings over five minutes stopped silently.
- The app contacted the licence server several times per dictation, and a rate limit or proxy error removed the licence.
- The device ID could change on Windows (WMIC removed, USB drive plugged in), which broke the licence and saved API keys. Existing IDs are kept.
- The app crashed at start without Accessibility permission on macOS, or with a non-Latin character in a saved key.
- macOS called the downloaded app "damaged" because the bundle was not signed. It is signed ad hoc now, so it can be allowed in System Settings.
- Whisper closed the app with "illegal instruction" on processors other than the one of the build machine.
- Long recordings lost whole sentences with Whisper and Parakeet, and everything after about four minutes with Qwen3.
- Qwen3 typed `<asr_text>` in front of the text.
- Loading a Parakeet model on macOS closed the app, because the bundled ONNX Runtime was older than the version asked for.
- Hotkeys the system refuses are reported instead of silently disabling all hotkeys. Keys are read by position, so other keyboard layouts work.
- Clipboard mode had no effect, and dictating overwrote the clipboard. It is restored afterwards.
- Translation failed on longer dictations, hid its errors, and did not work in toggle mode.
- M4A files recorded in mono were decoded at double speed. Audio is now filtered before it is converted to 16 kHz.
- Saving a provider with an empty key field erased the key.
- Tray menu entries, factory reset, re-running setup, export of more than 1,000 entries, and history times outside UTC.
- Only one copy of the app can run at a time.
- Windows and Linux were missing from the update file, so the app never found updates there.

## 1.0.1

### Fixed
- **macOS Launch Crash (`DYLD: Library missing`)**: Resolved a fatal crash on macOS (especially Intel x86_64) at startup caused by missing `libonnxruntime.1.23.2.dylib` and absent `LC_RPATH` headers.
  - Bundled `libonnxruntime.1.23.2.dylib` directly into `Whisprtypr.app/Contents/Frameworks/`.
  - Embedded `@executable_path/../Frameworks` into the Mach-O binary runtime search paths.
  - Resolved `___isPlatformVersionAtLeast` undefined symbol linker errors on macOS by linking Apple Clang `compiler-rt` and providing runtime availability check shims.
  - Aligned macOS deployment target to 13.4 to match ONNX Runtime 1.23.2 and Metal requirements.
  - Added automated CI verification to assert `LC_RPATH` headers and framework presence on macOS builds.

### Added
- **Offline Grammar Checking**: Integrated local, privacy-focused grammar checking using Harper.
- **Security & Integrity Enhancements**: Strengthened trial integrity mechanisms, salt hashing, and encrypted credential storage.

## 1.0.0

feat(ui): release v1.0.0 with dashboard, custom vocabulary, and redesigned UI

This major release introduces a complete overhaul of the user interface and
adds several high-impact features to improve the dictation experience.

Key changes include:
- **New Dashboard Layout**: Replaced the single-view interface with a
  multi-page dashboard featuring an Overview, History, Models,
  Vocabulary, and Advanced views.
- **Custom Vocabulary**: Added a new feature allowing users to define
  domain-specific term replacements (e.g., "next js" -> "Next.js")
  using case-insensitive, word-boundary-aware regex matching.
- **Redesigned Visual Identity**: Implemented a new "Zapier-aligned"
  color palette and a more modern, editorial design system using
  container queries and improved typography.
- **Enhanced Recording Overlay**: Replaced the edge-glow with a
  versatile "notch-pill" overlay that can be positioned in various
  screen locations (top-center, bottom-right, etc.).
- **Improved License Management**: Optimized the license verification
  flow with smart caching to ensure hotkey-driven dictation remains
  responsive and works offline during grace periods.
- **Data Management**: Added ability to export transcription history
  as JSON files.
- **Automated Updates**: Integrated background update checking with
  user notifications.
- **Model Capabilities**: Refactored model metadata to include
  explicit language support and auto-detection capabilities.

BREAKING CHANGE: The application structure has changed from a single-view
setup to a dashboard-based navigation system. Existing settings are
migrated to include new fields for custom vocabulary and overlay
positioning.
