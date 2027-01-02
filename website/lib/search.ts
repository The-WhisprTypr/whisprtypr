import creem from "./creem.json";
/**
 * What Google and Bing show for every page: the blue line, then the grey text under it.
 * Keep the title under 60 characters and the text under 155, or search engines cut them off.
 * `npm run seo` checks the lengths, and that no two pages say the same.
 */
export const search: Record<string, [title: string, text: string]> = {
  "/": ["Whisprtypr: offline voice typing for Windows, Mac and Linux", "Hold a key, talk, and the words appear at your cursor in any app. Works offline, in 75 languages, with no word limit. Free and open source."],

  "/voice-typing-online": ["Voice typing online: free, in 75 languages, no sign-up", "Speak and watch it turn into text you can edit, copy or download. It runs in your browser, so your voice is not uploaded. Free, with no account."],
  "/audio-to-text": ["Audio to text, free and private: voice notes, MP3, video", "Turn a WhatsApp voice note, an MP3 or a video into text or subtitles, in 75 languages. The file is not uploaded: your own browser does the work."],

  "/typing-vs-speaking": ["Typing speed vs speaking speed: race yourself, free", "Type one sentence, then say it, and see how much faster your voice is. Your own words per minute for both, in English or Spanish. No sign-up."],

  "/voice-typing-for-windows": ["Voice typing for Windows 10 and 11 that works offline", "Windows + H needs the internet, always. How to use it well, what it can’t do, and a free offline app that types in any program."],
  "/voice-typing-for-mac": ["Dictation for Mac: offline, in any app, 75 languages", "What Apple’s own Dictation does well, the languages it leaves out, and a free open-source app that types at your cursor with no internet."],
  "/voice-typing-for-linux": ["Voice typing for Linux: free, offline, open source", "Dictate into any X11 app on Ubuntu, Debian, Fedora and Mint. Honest notes on Wayland, how to install it, and what works without a graphics card."],

  "/features": ["Voice typing features: offline, live, calls and recordings", "Offline dictation, live typing, 75 languages, built-in AI clean-up, snippets, recordings to text and voice commands. See each one working."],
  "/features/offline": ["Offline speech to text that never leaves your computer", "Download a speech model once, about 35 MB, then dictate with no internet. See exactly what leaves your computer and what doesn’t."],
  "/features/live-typing": ["Real-time dictation: words appear while you speak", "Live typing puts each word at your cursor as you say it, in any app, with every offline model. How fast each one is, and how to turn it on."],
  "/features/languages": ["Dictation in 75 languages, offline and free", "Speak Spanish, French, Hindi, Arabic, Japanese and many more, and get the real script. See which offline model knows your language best."],
  "/features/meetings": ["AI meeting notes without a bot, on your own computer", "Live transcript of both sides of a call, your own notes, answers while you talk and a summary after. Works with Zoom, Meet and Teams. No audio saved."],
  "/features/live-translation": ["Live voice translation that types, offline", "Speak one language and the text appears in another at your cursor, sentence by sentence. More than 90 languages, on your own computer."],
  "/features/file-transcription": ["Transcribe audio and video files offline on your computer", "Interviews, lectures, videos and WhatsApp voice notes to text, with no upload and no minutes to count. MP3, M4A, WAV, Opus, MP4 and more."],
  "/features/code-dictation": ["Code dictation: talk to Cursor, VS Code and your terminal", "Say camel case, symbols and file names, and they come out as code. Voice typing for prompts, commits and comments, in any editor, offline."],
  "/features/voice-commands": ["Voice commands for typing: undo, select, copy, Enter", "The full list of voice commands: undo, select a word, copy, move the cursor, press Enter. Works offline on Windows, Mac and Linux."],
  "/features/clean-up": ["AI dictation clean-up without an API key, offline", "Fillers and stutters go, names come out right, and a built-in AI tidies the rest on your own computer. What each step changes, and where it runs."],
  "/features/app-styles": ["Dictation that adapts to Slack, ChatGPT and your editor", "Casual in chat, clear in a prompt, precise in code. The app picks the writing style for the window you are in, and you can change every one."],
  "/features/snippets": ["Voice snippets: say a phrase, type a whole text", "Say insert signature and the signature is there. Save addresses, links and replies, and call them up by voice in any app, free and offline."],
  "/features/spoken-punctuation": ["Spoken punctuation in 9 languages, from comma to Komma", "Say comma, Punkt or point d’interrogation and get the mark. English, German, French, Spanish, Italian, Portuguese, Dutch, Polish and Russian."],

  "/pricing": ["Pricing: free, Pro $39 once, Team $99 once", "Unlimited offline dictation in 75 languages is free. Pro adds every model, live typing and recordings for $39, paid once. Team is $99, for five people."],
  "/download": ["Download Whisprtypr for Windows, Mac and Linux, free", "Free offline voice typing. Installers for Windows 10 and 11, Mac (Apple and Intel) and Linux (.deb and AppImage). No card, no account."],

  "/alternatives": ["Best voice typing apps compared: price, offline, systems", "Wispr Flow, Superwhisper, Aqua Voice, Dragon, Otter.ai and VoiceTypr side by side with Whisprtypr, and when each one is the better choice."],
  "/alternatives/wispr-flow": ["Wispr Flow alternative: free, offline and open source", "Wispr Flow is $15 a month and works in the cloud. Whisprtypr types offline, free, with Pro at $39 once. An honest side-by-side, and who should pick which."],
  "/alternatives/superwhisper": ["Superwhisper alternative for Windows, Mac and Linux", "Both work offline. Superwhisper’s lifetime licence is $249.99, ours is $39, and our code is open. Where each one wins, side by side."],
  "/alternatives/aqua-voice": ["Aqua Voice alternative that works offline, $39 once", "Aqua Voice needs the internet and a subscription. Whisprtypr runs on your own computer, Linux included. Price, languages and privacy compared."],
  "/alternatives/dragon": ["Dragon NaturallySpeaking alternative: free and offline", "Dragon Professional costs about $700 and is Windows only. Whisprtypr types what you say on Windows, Mac and Linux. Free, or Pro for $39 once."],
  "/alternatives/otter-ai": ["Otter.ai alternative for private, offline transcription", "Otter joins your calls and keeps them online. Whisprtypr writes them down on your own computer, with no bot. Which one you need, and why."],
  "/alternatives/voicetypr": ["VoiceTypr alternative with Linux and a free plan", "Similar names, different apps. Compare price, computers per licence, languages and systems, and see which offline dictation app fits you."],

  "/help": ["Whisprtypr help: install, set up, and fix problems", "Step-by-step guides: install on Windows, Mac or Linux, choose a speech model, set up live typing, and fix dictation that types nothing."],
  "/help/install-on-windows": ["How to install Whisprtypr on Windows 10 and 11", "Which file to choose, what to press when Windows says “Windows protected your PC”, and how to check that the download is really ours."],
  "/help/install-on-mac": ["How to install Whisprtypr on a Mac (Apple or Intel)", "Open the app past the macOS warning, then allow the microphone and Accessibility so it can type into other apps. Four short steps."],
  "/help/install-on-linux": ["How to install Whisprtypr on Ubuntu, Debian and Fedora", "Install the .deb or run the AppImage, choose an X11 session, and what the GLIBC_2.39 error means. Commands you can copy."],
  "/help/first-dictation": ["How to dictate your first sentence with Whisprtypr", "Click where you want to type, hold the key, talk, let go. How to choose another key, and what to do if the words land in the wrong place."],
  "/help/choose-a-model": ["Which speech model should I use? A short guide", "Small and quick, or large and careful? How to choose a speech model for your language and your computer, and what to do if it is slow."],
  "/help/ai-clean-up": ["How to tidy dictated text with AI, without an API key", "Download the built-in AI, connect the Codex you already have, or use your own key. What each one does, and how to choose a style for each app."],
  "/help/snippets": ["How to save a text and type it by voice", "Save a signature, address or reply once, say its phrase, and the whole text is typed. Tips for phrases that are understood well."],
  "/help/spoken-punctuation": ["How to say punctuation out loud when you dictate", "Turn on spoken punctuation, say the mark in your own language, and learn why the word sometimes stays a word. Nine languages."],
  "/help/meetings": ["How to get a transcript and summary of a call", "Start listening, take notes, ask questions during the call, and get the summary. What it needs on Windows, Mac and Linux, and what to tell the others."],
  "/help/translate": ["How to dictate in one language and type in another", "Live offline translation in Whisprtypr: choose two languages, download the model once, and each sentence is typed in the other language as you speak."],
  "/help/live-typing": ["How to turn on live typing in Whisprtypr", "Show words at your cursor while you are still speaking: the setting to turn on, what works with it, and what rests while it is on."],
  "/help/voice-commands": ["How to use voice commands in Whisprtypr", "Turn voice commands on, then say undo, select all or new line on its own and the key is pressed. What to do if a command is typed as text."],
  "/help/transcribe-a-recording": ["How to transcribe audio, video and voice notes offline", "Drop MP3, M4A, WAV, Opus or MP4 files into Whisprtypr and get text back without uploading them. WhatsApp and Telegram notes work as they are."],
  "/help/names-and-words": ["How to teach dictation a name or an unusual word", "When it keeps writing a name wrong, add the correct spelling once in the app. How replacements work, with examples to copy."],
  "/help/nothing-is-typed": ["Dictation types nothing? Five things to check", "No text after you speak? Check the cursor, the shortcut, the microphone, the permissions and the model, starting with the most common cause."],
  "/help/wrong-words": ["Voice typing gets words wrong? How to fix it", "Wrong language, a distant microphone or a small model cause most mistakes. What to change first to make speech to text more accurate."],
  "/help/licence-key": ["Use, move or find your Whisprtypr licence key", "Enter your key, move it to a new computer, or find it again in your e-mail. What happens when you are offline for a long time."],
  "/help/updates": ["How to update or remove Whisprtypr", "Get new versions inside the app, install one by hand, or remove Whisprtypr and its speech models from your computer completely."],

  "/blog": ["Whisprtypr blog: speech model tests and dictation tips", "Measured tests of offline speech models, comparisons of dictation apps, and notes on how we build an open-source voice typing app."],
  "/blog/how-we-test-speech-models": ["How accurate is offline voice typing? We counted", "We played the same recordings to offline speech recognition on an ordinary 4-core computer and counted every wrong word. This is what came out."],
  "/blog/why-dictation-is-free": ["Why our offline dictation is free, with no word limit", "The speech model runs on your computer, so a word costs us nothing. What is in the free plan, what is in Pro, and why we ended the trial wall."],
  "/blog/free-offline-voice-typing-apps": ["Free offline voice typing apps for PC and Mac, compared", "Handy, OpenWhispr, Whisprtypr, and what Windows and macOS already have. Which are really free, which work offline, and who each one suits."],

  "/changelog": ["Whisprtypr changelog: every version and what changed", "New speech models, live typing, fixes and speed-ups. Every release of the open-source voice typing app, newest first."],
  "/about": ["About Whisprtypr: open-source voice typing by Johuniq", "Who makes Whisprtypr, why it runs on your own computer, how it is paid for, and what we will not do with your voice."],
  "/contact": ["Contact Whisprtypr: help, bugs and ideas", "Write to a person, report a bug on GitHub, or suggest a feature. What to include so that we can fix your problem the first time."],
  "/affiliate": [`Whisprtypr affiliate programme: earn ${creem.affiliate.percent}% of every sale`, `Recommend an offline voice typing app and earn ${creem.affiliate.percent}% of each $39 or $99 sale. How it works, how you are paid, and how to join.`],
  "/brand": ["Whisprtypr brand kit: logos, colours and texts", "Download the Whisprtypr logo as SVG or PNG, copy the colours, and use ready-made descriptions in your article, review or video."],

  "/privacy-policy": ["Privacy policy: your voice stays on your computer", "What the Whisprtypr app and website collect, what they never collect, which services are involved, and how to have your data removed."],
  "/terms": ["Terms of use for the Whisprtypr app and website", "The licence, what you may do with the app and its open-source code, payments, and the limits of what we promise. In plain words."],
  "/refund-policy": ["Refund policy: 60 days, one e-mail", "Changed your mind about Whisprtypr Pro or Team? Write to us within 60 days and get your money back. How to ask, and how long it takes."],
  "/cookie-policy": ["Cookie policy: what this website keeps in your browser", "Whisprtypr has no advertising cookies. The short list of what the site stores in your browser, why it does, and how to clear it."],
};
