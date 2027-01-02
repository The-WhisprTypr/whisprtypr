---
title: Write down a meeting
about: A live transcript, notes, answers and a summary. Part of Pro.
group: Using it
order: 9.2
---
1. Open **Meetings** in the app when your call begins, and press **Start listening**.
2. Take part in the call as usual. What you say appears as **You**, what comes out of your computer as **Others**.
3. Write your own notes on the left. A few words are enough.
4. Press **End meeting**. The last words are written down. Then press **Write the summary**.

Nothing joins the call. Whisprtypr hears your microphone and your computer, so it works with every meeting app. **Tell the others** that you take a transcript: it is polite, and in many places the law asks for it.

## Ask questions, and get a summary

Summaries and answers need a larger AI than the one built in. Connect one once under **AI clean-up**: your own key, the Codex you already have, or Ollama on your own computer. Then open **Ask**, during the call or after it. The text of the meeting is sent only when you ask for a summary or an answer, and only to the AI you connected.

Your notes, the transcript and the summary stay on your computer. **Export** saves all of it as one file. The sound is never saved.

## What it needs

- A speech model on your computer. Cloud models don't work here.
- **Windows:** nothing more.
- **Mac:** macOS 14.6 or newer to hear the others. The first time, the Mac asks if the app may record the computer's sound. If you said no, turn it on under System Settings, Privacy & Security, Screen & System Audio Recording.
- **Linux:** PulseAudio or PipeWire. If the app asks for it, install the package `pulseaudio-utils`.

## If something is missing

- **Only you appear, not the others.** Check that the call plays through the sound output your computer uses by default.
- **The others appear twice.** Your microphone hears your loudspeakers. The app leaves most of that out, but headphones are better.
- **The text comes late.** Choose a quicker speech model under **Models**.
