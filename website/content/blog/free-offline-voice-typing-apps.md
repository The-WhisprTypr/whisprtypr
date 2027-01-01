---
title: Free offline voice typing apps, compared
about: Three open-source apps, and what your computer already has. We make one of them, so read this with that in mind.
date: 2027-01-01
order: 0
---
You talk, the words appear, and nothing you say leaves the computer. A few years ago that cost hundreds of dollars. Now there are several good ways to have it for nothing.

We make one of these apps, Whisprtypr. To keep this fair we say where the others are better, and link to them.

## The short answer

- **You want a free app with big models and no paid plan:** Handy.
- **You also want it on your phone:** OpenWhispr.
- **You speak something other than English, or your computer is slow:** Whisprtypr.
- **You write a paragraph now and then:** what your computer already has.

## Side by side

| | Whisprtypr | Handy | OpenWhispr | Windows + H | Mac Dictation |
|---|---|---|---|---|---|
| Price | Free, or $39 once for Pro | Free | Free, or from $6.67 a month | Free | Free |
| Offline | Yes | Yes | Yes, with local models | No | For some languages |
| Systems | Windows, Mac, Linux | Windows, Mac, Linux | Those, and iPhone and Android | Windows | Mac |
| Code | AGPL-3.0 | MIT | MIT | Closed | Closed |
| Speech models for free | One, for 75 languages | Several, large ones too | Several | Microsoft's | Apple's |

Checked on the makers' own pages in the last days of December 2026: [Handy](https://github.com/cjpais/Handy), [OpenWhispr](https://openwhispr.com/pricing), [Microsoft](https://support.microsoft.com/en-us/windows/use-voice-typing-to-talk-instead-of-type-on-your-pc-fec94565-c4bd-329d-e59a-af033fa5689f), [Apple](https://www.apple.com/macos/feature-availability/).

## Handy

Handy does one thing: press a key, talk, and the text is pasted into the app you are in. It is free with no paid plan, and it offers large speech models from the start. If English is all you need and you never want to see a price, take Handy.

On Linux with Wayland it needs a helper tool and a shortcut set in your desktop. Its page explains how.

## OpenWhispr

OpenWhispr has unlimited dictation with models on your computer, for free, plus a small amount of cloud dictation each week. It also has phone apps, an AI chat and meeting notes. The paid plans add more cloud use. Take it if you want one app for the computer and the phone.

## Whisprtypr

Ours. Dictation is free, with no word limit, in 75 languages. The speech model for one group of languages is a download of about 35 MB and runs well on an old processor.

What is not free: the larger speech models, live typing, recordings and voice commands are in Pro, $39 once. In English, the free model got about 7 words in 100 wrong, and the best in Pro about 4. If you want large models for nothing, Handy has them.

On Linux we need an X11 session. Wayland doesn't work properly yet.

## What your computer already has

**Windows key + H** types in any text box. It needs the internet, because the listening happens at Microsoft. More on [voice typing for Windows](/voice-typing-for-windows).

**Mac Dictation** works on the Mac itself for English, Spanish, French, German and some others, once their models are downloaded. Hindi is offered but isn't on that offline list. More on [dictation for Mac](/voice-typing-for-mac).

## How to choose

1. Write down the language you speak most. If a tool is weak in it, nothing else matters.
2. Try the one you picked on something real, like today's emails, for ten minutes.
3. Look at the mistakes. Wrong names can be taught. Wrong everything means another model.

You can try ours before you install anything: [voice typing online](/voice-typing-online) runs the same free model in your browser. The numbers above come from [our own small test](/blog/how-we-test-speech-models), with 12 recordings in English.
