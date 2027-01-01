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
      rows: [["You type with a model on your computer", "Nothing you say"], ["You pick a cloud model", "Your audio, to the provider you chose"], ["You turn on AI clean-up", "The text, to the provider you chose"], ["You turn on translation", "The text, to MyMemory, an online translator"], ["You paste a web or YouTube link", "A download request, to that website"], ["The app looks after itself", "Model downloads, update and licence checks, and error reports you can switch off"]],
    },
    notes: ["You need the internet once, to download the app and a model.", `The free plan never needs the internet again. A Pro licence is checked online now and then: without internet it keeps working for ${GRACE}, and after that you are on the free plan until you connect. The check holds your licence key, never your words.`, "What you dictate is kept in a history on your computer, so you can find it again. You can delete it at any time."],
    help: ["Choose a speech model", "/help/choose-a-model"],
    tryIt: ["Voice typing online", "/voice-typing-online"],
  },
  {
    slug: "live-typing", plan: "Pro", menu: "Live typing", short: "Words land while you speak", icon: "message",
    title: "Words land while you speak",
    lead: "You don\u2019t wait for the end of the sentence. Each word appears at your cursor as you say it, with every model that runs on your computer.",
    how: ["Turn on \u201cType while speaking\u201d in Settings, under Output.", "Set Recording mode to Toggle, so you press the key once to start and once to stop.", "Talk. Words that are certain are typed at once. Nothing already typed is changed afterwards."],
    table: {
      title: "How fast the words come", text: "It depends on the speech model you choose and on your computer.",
      head: ["Speech model", "On an ordinary computer"],
      rows: [["Small and quick", "Word by word"], ["Large", "Word by word if your computer keeps up. If not, phrase by phrase, each time you pause"]],
    },
    notes: ["With hold-to-talk the words appear when you let go, because you are still holding down keys.", "Grammar check, voice commands, code dictation and AI clean-up need the whole sentence, so they rest while live typing is on.", "It works with models on your computer, not with cloud models."],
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
    notes: ["Speaking one language and writing another is possible too. That part uses MyMemory, an online translator, and is off until you turn it on.", "No speech model is equally good in every language. Try yours in the browser before you install anything."],
    help: ["Choose a speech model", "/help/choose-a-model"],
    tryIt: ["Voice typing online", "/voice-typing-online"],
  },
  {
    slug: "file-transcription", plan: "Pro", menu: "Recordings to text", short: "Audio, video and voice notes", icon: "file",
    title: "Turn recordings into text",
    lead: "Drop in an interview, a lecture, a video or a WhatsApp voice note, and get the words back. The file stays on your computer.",
    how: ["Open Transcribe and drop your files on the window. Several at once is fine.", "Or paste a link to a YouTube video or an audio file.", "Copy the text or save it. You can keep it in your history too."],
    table: {
      title: "What it reads", text: "Files from phones, recorders, chat apps and cameras.",
      head: ["Kind", "Formats"],
      rows: [["Audio", "MP3, WAV, M4A, AAC, FLAC, OGG, Opus"], ["Video", "MP4, MOV, MKV, WebM"], ["Voice notes", "WhatsApp and Telegram"], ["Links", "YouTube, or a direct link to an audio file"]],
    },
    notes: ["Labels for who is speaking work only for links, with a cloud model and your own key.", "For a YouTube link the app also downloads yt-dlp, a free helper, from GitHub.", "Only transcribe recordings you are allowed to use."],
    help: ["Transcribe a recording", "/help/transcribe-a-recording"],
    tryIt: ["Audio to text in your browser", "/audio-to-text"],
  },
  {
    slug: "code-dictation", plan: "Pro", menu: "Code dictation", short: "Casing, symbols and file names", icon: "code",
    title: "Talk to your code editor",
    lead: "Say casing, symbols and file names the way you\u2019d say them to a colleague. They come out as code. Made for prompts, commits and comments.",
    how: ["Turn on \u201cCode dictation\u201d in Settings.", "Put the cursor in your editor, your terminal or a chat with a coding assistant.", "Talk as usual. Names like API, JSON and SQL get their capitals by themselves."],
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
    how: ["Turn on \u201cVoice commands\u201d in Settings.", "Say the command alone, between two sentences. \u201cI am going home\u201d is a sentence. \u201cHome\u201d is a key.", "Chain them if you like. They run in the order you said them, after the text before them is typed."],
    table: {
      title: "Everything you can say", text: "There is more than one way to say most of these.",
      head: ["Say", "What happens"],
      rows: [["undo that, redo that", "Takes back the last change, or puts it back"], ["delete that, scratch that", "Removes what you just dictated"], ["select all, select next word, select previous word", "Selects text"], ["select to start, select to end", "Selects to the edge of the line"], ["copy that, cut that, paste that", "Uses the clipboard"], ["delete word, delete line, backspace", "Removes text"], ["press enter, press tab, press escape", "Presses that key"], ["go left, go right, go up, go down", "Moves the cursor"], ["next word, previous word", "Moves one word along"], ["go to start, go to end", "Jumps to the edge of the line"], ["page up, page down", "Moves one page"]],
    },
    notes: ["\u201cScratch that\u201d and \u201cpress enter\u201d also work in the middle of a sentence, because nobody says them by accident.", "The commands are in English.", "They rest while live typing is on."],
    help: ["Voice commands", "/help/voice-commands"],
  },
  {
    slug: "clean-up", plan: "Free and Pro", menu: "Clean-up and names", short: "Tidy text, with your names spelled right", icon: "check",
    title: "Text you can send as it is",
    lead: "Teach the app the names it keeps getting wrong, let it fix small slips in English, and hand the rest to an AI if you want to.",
    how: ["Add a word under Vocabulary: what you say, and how it should be written.", "Leave grammar check on. It fixes small slips in English on your computer and leaves names alone.", "If you want more, connect an AI with your own key. It can turn a ramble into a neat email."],
    table: {
      title: "Three layers, and where they run", text: "The first two never leave your computer.",
      head: ["Layer", "Where it runs"],
      rows: [["Your own words and names", "On your computer"], ["Punctuation, spacing and English grammar", "On your computer"], ["AI rewriting, off until you turn it on", "The AI service you choose, with your own key, or one on your own computer"]],
    },
    notes: ["AI clean-up sends your text to the provider you chose. They may charge you for it.", "If the provider doesn\u2019t answer, your words are typed as you said them. Nothing is lost.", "Your keys are stored encrypted on your computer."],
    help: ["Teach it a name", "/help/names-and-words"],
  },
];

export const smaller: [string, string][] = [
  ["Hold or toggle", "Hold the key while you talk, or press once to start and once to stop. The key is Alt+Shift+S until you change it."],
  ["History", "Everything you dictated, on your computer. Search it, copy it, or save it as a file."],
  ["Clipboard mode", "Copies the text and leaves the pasting to you."],
  ["Recording pill", "A small pill shows that the microphone is on. Choose where it sits, or hide it."],
  ["Choose your microphone", "The built-in one, a headset, or whatever is plugged in."],
  ["Starts with your computer", "It waits quietly next to the clock until you press the key."],
  ["Cloud models, if you want them", "Connect a speech service of your choice, with your own key."],
  ["Updates from inside the app", "It checks once a day, tells you, and asks before it installs."],
];
