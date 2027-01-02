import { GRACE } from "./site";

export type Feature = {
  slug: string; menu: string; short: string; title: string; lead: string;
  plan: "Free" | "Free and Pro" | "Pro";
  icon: "mic" | "wifi" | "code" | "file" | "message" | "note" | "check";
  how: string[]; table?: { title: string; text: string; head: string[]; rows: string[][] }; notes: string[]; help?: [string, string]; tryIt?: [string, string];
};

/** Each one is a page at /features/<slug>. The picture for it is in components/art.tsx. */
export const features: Feature[] = [
  {
    slug: "offline", plan: "Free", menu: "Works offline", short: "The speech model sits on your computer", icon: "wifi",
    title: "Your voice stays on your computer",
    lead: "Whisprtypr downloads a speech model once. After that it types with no internet, and nothing you say goes anywhere.",
    how: ["Pick a model and let it download. The smallest is about 35 MB.", "Turn the internet off if you like. On a plane, on a train or with bad Wi-Fi, it types just the same.", "Hold the key and talk. The model on your own processor turns the sound into words."],
    table: {
      title: "What leaves your computer", text: "The whole list. Everything below the first line is something you turn on, or something the app needs to work.",
      head: ["When", "What is sent, and to whom"],
      rows: [["You type with a model on your computer", "Nothing you say"], ["You pick a cloud model", "Your audio, to the provider you chose"], ["You turn on the built-in AI", "Nothing. It runs on your computer"], ["You connect another AI", "The text, to the provider you chose"], ["You write down a meeting", "Nothing. Only if you ask for a summary or an answer: the text, to the AI you connected"], ["You translate on your computer", "Nothing. It runs on your computer"], ["You translate online", "The text, to MyMemory, an online translator"], ["The app looks after itself", "Model downloads, update and licence checks, error reports you can switch off, and anonymous numbers if you say yes"]],
    },
    notes: ["You need the internet once, to download the app and a model.", `The free plan never needs the internet again. A Pro licence is checked online now and then: without internet it keeps working for ${GRACE}, and after that you are on the free plan until you connect. The check holds your licence key, never your words.`, "What you dictate is kept in a history on your computer, so you can find it again. You can delete it at any time."],
    help: ["Choose a speech model", "/help/choose-a-model"],
    tryIt: ["Voice typing online", "/voice-typing-online"],
  },
  {
    slug: "live-typing", plan: "Pro", menu: "Live typing", short: "Words land while you speak", icon: "message",
    title: "Words land while you speak",
    lead: "You don\u2019t wait for the end of the sentence. Each word appears at your cursor as you say it, with every model that runs on your computer.",
    how: ["Open Settings, Dictation, and choose \u201cType while I speak\u201d.", "Press the key once to start, and once more to stop.", "Talk. Words that are certain are typed at once. Nothing already typed is changed afterwards."],
    table: {
      title: "How fast the words come", text: "It depends on the speech model you choose and on your computer.",
      head: ["Speech model", "On an ordinary computer"],
      rows: [["Small and quick", "Word by word"], ["Large", "Word by word if your computer keeps up. If not, phrase by phrase, each time you pause"]],
    },
    notes: ["With hold-to-talk the words appear when you let go, because you are still holding down keys.", "Grammar check, voice commands, code dictation and AI clean-up need the whole sentence, so they rest while live typing is on.", "It works with models on your computer, not with cloud models.", "Want to see the words but not have them typed yet? Turn on \u201cPreview while speaking\u201d instead. The recording pill shows them, and the finished text is typed when you stop."],
    help: ["Set up live typing", "/help/live-typing"],
  },
  {
    slug: "languages", plan: "Free and Pro", menu: "Languages", short: "75 languages for free, 99 with Pro", icon: "note",
    title: "It speaks your language",
    lead: "Spanish, French, Hindi, Arabic, Japanese and many more, in their own script. Switch the language and the app offers the model that knows it best.",
    how: ["Choose the language you speak at the top of the Models page in the app.", "The free speech model knows 75 of them. In Pro, each larger one shows the languages it knows.", "Talk. Every language comes out in its own script, with its own accents."],
    table: {
      title: "What each plan knows", text: "All of it runs on your own computer.",
      head: ["Plan", "Languages"],
      rows: [["Free", "75, from English and Spanish to Hindi, Arabic and Japanese"], ["Pro", "99. The larger speech models add languages such as Swahili, Welsh and Nepali"]],
    },
    notes: ["Speaking one language and writing another is possible too, offline and while you talk. That is part of Pro.", "No speech model is equally good in every language. Try yours in the browser before you install anything."],
    help: ["Choose a speech model", "/help/choose-a-model"],
    tryIt: ["Voice typing online", "/voice-typing-online"],
  },
  {
    slug: "meetings", plan: "Pro", menu: "Meetings", short: "Live transcript, notes and minutes", icon: "message",
    title: "Notes from every call, and no bot in it",
    lead: "Start it when your call begins. What you say and what the others say is written down as it happens, next to your own notes. Nothing joins the call, and the sound is never saved.",
    how: ["Open Meetings and press Start listening. It hears your microphone and what your computer plays, so it works with Zoom, Meet, Teams or any other app.", "Read along, write your own notes, and ask questions while the call goes on: \u201cWhat did I miss?\u201d", "Press End meeting, then Write the summary. You get the decisions, a list of who does what, and the open questions. It builds on your notes."],
    table: {
      title: "What happens where", text: "The transcript needs no internet. The summary and the answers need a larger AI, which you connect yourself.",
      head: ["What", "Where it runs"],
      rows: [["Turning the call into text", "On your computer"], ["Transcript, notes and summary", "Kept on your computer"], ["The sound of the call", "Never saved, never sent"], ["Summary and answers", "The AI you connect: your own key, your Codex plan, or Ollama on your own computer"]],
    },
    notes: ["Tell the others that you take a transcript. In many places the law asks for it.", "It tells you from the others, but not the others from each other. They appear together as \u201cOthers\u201d.", "Headphones give the cleanest transcript. Without them, it leaves out what your microphone picks up from the loudspeakers.", "On a Mac, hearing the others needs macOS 14.6 or newer. On Linux it needs PulseAudio or PipeWire."],
    help: ["Write down a meeting", "/help/meetings"],
  },
  {
    slug: "live-translation", plan: "Pro", menu: "Live translation", short: "Speak one language, type another", icon: "note",
    title: "Speak your language, type theirs",
    lead: "Say a sentence, and it appears at your cursor in another language, while you go on talking. It runs on your own computer, in more than 90 languages.",
    how: ["Open Settings, Translation, turn it on, and choose both languages.", "Download the translation model. It is 1.25 GB, once. After that it needs no internet.", "Press the translation key and talk. Each sentence is typed when you finish it."],
    notes: ["It waits for the end of a sentence, because other languages put the words in another order.", "It has a key of its own, so your normal dictation stays as it is.", "It makes mistakes, as every translator does. Read it again before you send something important.", "It needs about 2 GB of free memory while it translates."],
    help: ["Speak one language, write another", "/help/translate"],
  },
  {
    slug: "file-transcription", plan: "Pro", menu: "Recordings to text", short: "Audio, video and voice notes", icon: "file",
    title: "Turn recordings into text",
    lead: "Transcription from any audio or video file: an interview, a lecture, a video or a WhatsApp voice note. The file stays on your computer.",
    how: ["Open Files and drop your files on the window. Several at once is fine.", "Wait while the app writes out the words.", "Copy the text or save it. You can keep it in your history too."],
    table: {
      title: "What it reads", text: "Files from phones, recorders, chat apps and cameras.",
      head: ["Kind", "Formats"],
      rows: [["Audio", "MP3, WAV, M4A, AAC, FLAC, OGG, Opus"], ["Video", "MP4, MOV, MKV, WebM"], ["Voice notes", "WhatsApp and Telegram"]],
    },
    notes: ["Only transcribe recordings you are allowed to use."],
    help: ["Transcribe a recording", "/help/transcribe-a-recording"],
    tryIt: ["Audio to text in your browser", "/audio-to-text"],
  },
  {
    slug: "code-dictation", plan: "Pro", menu: "Code dictation", short: "Casing, symbols and file names", icon: "code",
    title: "Talk to your code editor",
    lead: "Say casing, symbols and file names the way you\u2019d say them to a colleague. They come out as code. Made for prompts, commits and comments.",
    how: ["Turn on \u201cCode dictation\u201d in Settings, Text.", "Put the cursor in your editor, your terminal or a chat with a coding assistant.", "Talk as usual. Names like API, JSON and SQL get their capitals by themselves."],
    table: {
      title: "Say it, see it", text: "Real output from the app, not a mock-up.",
      head: ["You say", "It types"],
      rows: [["use camel case get user data", "`Use getUserData`"], ["use snake case user id", "`Use user_id`"], ["use pascal case user profile card", "`Use UserProfileCard`"], ["use kebab case main menu", "`Use main-menu`"], ["use constant case max retries", "`Use MAX_RETRIES`"], ["fix the bug in index dot ts", "`Fix the bug in @index.ts`"], ["call function get user", "`Call getUser()`"]],
    },
    notes: ["It is off at first. In an ordinary email, \u201cclass\u201d and \u201ccolon\u201d are just words.", "It is best for talking about code. Whole programs, symbol by symbol, are still quicker to type.", "It understands English words only."],
    help: ["Dictate your first sentence", "/help/first-dictation"],
  },
  {
    slug: "voice-commands", plan: "Pro", menu: "Voice commands", short: "Press keys without your hands", icon: "mic",
    title: "Say it, and the key is pressed",
    lead: "Undo, select, copy, move the cursor, press Enter. Say the command on its own and your hands never touch the keyboard.",
    how: ["Turn on \u201cVoice commands\u201d in Settings, Text.", "Say the command alone, between two sentences. \u201cI am going home\u201d is a sentence. \u201cHome\u201d is a key.", "Chain them if you like. They run in the order you said them, after the text before them is typed."],
    table: {
      title: "Everything you can say", text: "There is more than one way to say most of these.",
      head: ["Say", "What happens"],
      rows: [["undo that, redo that", "Takes back the last change, or puts it back"], ["delete that, scratch that", "Removes what you just dictated"], ["select all, select next word, select previous word", "Selects text"], ["select to start, select to end", "Selects to the edge of the line"], ["copy that, cut that, paste that", "Uses the clipboard"], ["delete word, delete line, backspace", "Removes text"], ["press enter, press tab, press escape", "Presses that key"], ["go left, go right, go up, go down", "Moves the cursor"], ["next word, previous word", "Moves one word along"], ["go to start, go to end", "Jumps to the edge of the line"], ["page up, page down", "Moves one page"]],
    },
    notes: ["\u201cScratch that\u201d and \u201cpress enter\u201d also work in the middle of a sentence, because nobody says them by accident.", "The commands are in English.", "They rest while live typing is on."],
    help: ["Voice commands", "/help/voice-commands"],
  },
  {
    slug: "clean-up", plan: "Free and Pro", menu: "Clean-up and names", short: "Tidy text, no AI key needed", icon: "check",
    title: "Text you can send as it is",
    lead: "No more \u201cum\u201d and \u201cI I think\u201d. The app leaves them out, spells your names right, and a built-in AI can tidy the rest without a key and without the internet.",
    how: ["Talk the way you talk. Fillers and words said twice are left out, in nine languages.", "Add a name under Words & snippets: what you say, and how it should be written.", "With Pro, open AI clean-up and download the built-in AI. It takes out false starts and fixes slips, on your own computer."],
    table: {
      title: "Each layer, and where it runs", text: "Only the last two send anything, and only if you turn them on.",
      head: ["Layer", "Where it runs"],
      rows: [["Fillers, repeated words, your own names", "On your computer"], ["Punctuation, spacing and English grammar", "On your computer"], ["Built-in AI, in Pro", "On your computer, no key, no internet"], ["Your Codex plan, in Pro", "OpenAI, through the Codex you already have"], ["A larger AI, in Pro", "The service you choose, with your own key"]],
    },
    notes: ["The built-in AI tidies and doesn\u2019t rewrite. To turn a ramble into a full email, connect a larger one.", "It checks its own work: if the result says something you didn\u2019t, your own words are typed.", "Services you connect may charge you. Your keys are stored encrypted on your computer."],
    help: ["Set up the built-in AI", "/help/ai-clean-up"],
  },
  {
    slug: "app-styles", plan: "Pro", menu: "Adapts to the app", short: "Casual in chat, clear in a prompt", icon: "message",
    title: "It knows where you are writing",
    lead: "A Slack message, a prompt for ChatGPT and a commit message don\u2019t read the same. The app sees which window you are in and picks the style for it.",
    how: ["Turn on AI clean-up. \u201cAdapt to the app\u201d is on from the start.", "Talk in any window. Chat stays casual, a prompt keeps every detail, technical terms are spelled right.", "Change the style for any of them, or add an app of your own, such as Notion."],
    table: {
      title: "What it picks at first", text: "You can change every one of these.",
      head: ["Where you write", "Style"],
      rows: [["Slack, Teams, Discord, WhatsApp", "Chat: short and casual, no sign-off"], ["ChatGPT, Claude, Gemini", "Prompt: clear, with every detail you said"], ["VS Code, Cursor, JetBrains, terminals", "Technical: terms and file names written properly"], ["Outlook, Gmail, Apple Mail", "Clean: tidy sentences, no greeting added"]],
    },
    notes: ["It reads the name of the program and, in a browser, the title of the window. Both stay on your computer. It doesn\u2019t look at what is on your screen.", "With the built-in AI the difference is small. A larger AI follows the styles fully.", "On Linux it needs an X11 session. Live typing leaves no time for styles, so they rest while it is on."],
    help: ["Set up the built-in AI", "/help/ai-clean-up"],
  },
  {
    slug: "snippets", plan: "Free", menu: "Snippets", short: "Say two words, get a whole text", icon: "note",
    title: "Say \u201cinsert signature\u201d",
    lead: "Save the texts you write again and again: a signature, an address, an answer. Say their name and the whole thing is typed.",
    how: ["Open Words & snippets and go to Snippets.", "Write the phrase you will say and the text it stands for. Several lines are fine.", "Say it anywhere in a sentence. It comes out exactly as you saved it, and no AI touches it."],
    table: {
      title: "A few to start with", text: "The phrase is yours to choose, in any language.",
      head: ["You say", "It types"],
      rows: [["insert signature", "Best regards, and your name below"], ["my office address", "The whole address, with the post code"], ["meeting link", "The long link nobody can spell out loud"]],
    },
    notes: ["Use two words or more. A single word would also be replaced in ordinary sentences.", "Your texts are kept on your computer, in the app\u2019s own settings. Don\u2019t save passwords there.", "They work while live typing is on, too."],
    help: ["Save a snippet", "/help/snippets"],
  },
  {
    slug: "spoken-punctuation", plan: "Free", menu: "Spoken punctuation", short: "Nine languages, from comma to Komma", icon: "mic",
    title: "Say \u201ccomma\u201d. Or \u201cKomma\u201d.",
    lead: "The app sets punctuation by itself. When you want to decide, say the mark out loud, in the language you are speaking.",
    how: ["Turn on \u201cSpoken punctuation\u201d in Settings, Text.", "Say the mark where it belongs: \u201cvirgule\u201d, \u201csigno de interrogaci\u00f3n\u201d, \u201cneue Zeile\u201d.", "It follows the rules of the language: French gets its space before a question mark, German its own quotes."],
    table: {
      title: "How to say it", text: "Colons, semicolons, brackets, quotes and new paragraphs work as well.",
      head: ["Language", "Comma, full stop, question mark, new line"],
      rows: [["English", "comma, period, question mark, new line"], ["German", "Komma, Punkt, Fragezeichen, neue Zeile"], ["French", "virgule, point, point d\u2019interrogation, \u00e0 la ligne"], ["Spanish", "coma, punto, signo de interrogaci\u00f3n, nueva l\u00ednea"], ["Italian", "virgola, punto, punto interrogativo, a capo"], ["Portuguese", "v\u00edrgula, ponto, ponto de interroga\u00e7\u00e3o, nova linha"], ["Dutch", "komma, punt, vraagteken, nieuwe regel"], ["Polish", "przecinek, kropka, znak zapytania, nowa linia"], ["Russian", "\u0437\u0430\u043f\u044f\u0442\u0430\u044f, \u0442\u043e\u0447\u043a\u0430, \u0432\u043e\u043f\u0440\u043e\u0441\u0438\u0442\u0435\u043b\u044c\u043d\u044b\u0439 \u0437\u043d\u0430\u043a, \u043d\u043e\u0432\u0430\u044f \u0441\u0442\u0440\u043e\u043a\u0430"]],
    },
    notes: ["It is off at first, because \u201cpoint\u201d and \u201cperiod\u201d are words too.", "After \u201cthe\u201d or \u201ca\u201d the word stays a word: \u201cthe last period\u201d."],
    help: ["Say punctuation out loud", "/help/spoken-punctuation"],
  },
];

export const smaller: [string, string][] = [
  ["Hold or toggle", "Hold the key while you talk, or press once to start and once to stop. The key is Alt+Shift+S until you change it."],
  ["History", "Everything you dictated, on your computer. Search it, copy it, or save it as a file."],
  ["Copy only", "Copies the text and leaves the pasting to you."],
  ["Recording pill", "A small pill shows that the microphone is on. With Pro it can show your words as you speak, before they are typed."],
  ["Choose your microphone", "The built-in one, a headset, or whatever is plugged in."],
  ["Starts with your computer", "It waits quietly next to the clock until you press the key."],
  ["Cloud models, if you want them", "Connect a speech service of your choice, with your own key."],
  ["Updates from inside the app", "It checks once a day, tells you, and asks before it installs."],
];
