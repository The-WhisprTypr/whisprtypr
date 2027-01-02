/** Checked on 31 December 2026. Look at every `source` again before you change `checked`. */
export const checked = "31 December 2026";
export type Rival = {
  slug: string; name: string; price: string; plan: string; free: string; systems: string; offline: string; code: string; languages: string;
  short: string; lead: string; theirs: string[]; ours: string[]; source: string; three?: number;
};
export const us = { price: "Free. Pro $39 once, Team $99 once", plan: "Pro", free: "Unlimited dictation in 75 languages, forever", systems: "Windows, Mac, Linux", offline: "Yes", code: "Open source, AGPL-3.0", languages: "75 free, 99 with Pro" };

export const rivals: Rival[] = [
  {
    slug: "wispr-flow", name: "Wispr Flow", three: 432, source: "https://wisprflow.ai/pricing",
    price: "$15 a month, or $144 a year", plan: "Pro", free: "2,000 words a week on a computer", systems: "Windows, Mac, Linux, iPhone, Android", offline: "No, it works in the cloud", code: "Closed", languages: "100+",
    short: "A polished cloud service with phone apps. You pay every month and your voice goes to a server.",
    lead: "Both turn talking into typing in any app. The big difference is where it happens: Wispr Flow works on its servers, Whisprtypr on your computer.",
    theirs: ["You want the same tool on your phone. We have no phone app.", "You want an AI in the cloud to rewrite everything you say. Our built-in one tidies, it doesn\u2019t rewrite.", "Your company needs team controls and single sign-on."],
    ours: ["You often have bad internet, or your voice shouldn\u2019t leave the room.", "You would rather pay $39 once, or nothing, than $144 every year. And you don\u2019t want to count words.", "You want to read the code, or change it."],
  },
  {
    slug: "superwhisper", name: "Superwhisper", three: 250, source: "https://superwhisper.com/pricing",
    price: "$8.49 a month, $84.99 a year, or $249.99 once", plan: "Pro", free: "Unlimited, with models on your computer", systems: "Windows, Mac, Linux, iPhone, Android", offline: "Yes, with local models", code: "Closed", languages: "100+",
    short: "Strong on the Mac, works offline, and has a good free plan. Everything together costs $249.99.",
    lead: "Both can work offline, and both can be bought once. Both have a free plan that never ends. The difference is the rest: Superwhisper\u2019s lifetime licence is $249.99, ours is $39, and our code is open.",
    theirs: ["You want large speech models in the free plan, on a fast Mac.", "You want one licence for your computers and your phone.", "You want meeting recordings in the same app."],
    ours: ["You want every offline model for $39, not $249.99.", "You want open source."],
  },
  {
    slug: "aqua-voice", name: "Aqua Voice", three: 360, source: "https://aquavoice.com/pricing",
    price: "$12 a month, or $120 a year", plan: "Pro", free: "A small number of words, once", systems: "Windows, Mac, iPhone, Android", offline: "No, dictation needs internet", code: "Closed", languages: "49",
    short: "Very good with names and jargon, and with changing text by voice. It needs internet and a subscription.",
    lead: "Aqua Voice is a cloud service with its own speech model that looks at what is on your screen. Whisprtypr stays on your computer and doesn\u2019t look at your screen.",
    theirs: ["You dictate a lot of technical names and want the app to pick them up from your screen.", "You want to edit text by describing the change.", "You want it on your phone too."],
    ours: ["You need it to work offline.", "You use Linux.", "You want live typing for $39 once, not on a $24 a month plan."],
  },
  {
    slug: "dragon", name: "Dragon", three: 700, source: "https://www.nuance.com/dragon/business-solutions/dragon-professional.html",
    price: "About $700 once, from resellers", plan: "Professional v16", free: "None that we found", systems: "Windows", offline: "Yes", code: "Closed", languages: "A few, sold as separate editions",
    short: "The old hand of dictation, with deep control of Windows by voice. Windows only, and about $700.",
    lead: "Dragon has been around for decades and can run a whole Windows computer by voice. Whisprtypr does one job, typing what you say, on three systems, for $39.",
    theirs: ["You control your whole computer by voice, not only the typing.", "You need the legal vocabulary or your own recorded macros.", "Your workplace already depends on it."],
    ours: ["You use a Mac or Linux.", "You want to be typing in five minutes, with no training.", "$700 is too much for dictation."],
  },
  {
    slug: "otter-ai", name: "Otter.ai", three: 300, source: "https://otter.ai/pricing",
    price: "$16.99 a month, or $99.99 a year", plan: "Pro", free: "300 minutes a month, 30 at a time", systems: "Web, Windows, Mac, iPhone, Android", offline: "No", code: "Closed", languages: "17, with more promised",
    short: "A note-taker for meetings. It joins your calls and writes a summary, and keeps it online.",
    lead: "Otter joins your meetings and keeps them online. Whisprtypr types what you say in any app, and writes down your calls on your own computer, without joining them.",
    theirs: ["You want something to go to a call for you when you can\u2019t.", "You share meeting notes with a team.", "You need to know which of the others said what. Whisprtypr only tells you from the others."],
    ours: ["You want to write emails, documents and messages by talking.", "You have recordings that shouldn\u2019t be uploaded.", "You don\u2019t want to count minutes."],
  },
  {
    slug: "voicetypr", name: "VoiceTypr", three: 39, source: "https://voicetypr.com/",
    price: "$39 once for one computer, $69 for two, $99 for four", plan: "Lifetime", free: "7-day trial", systems: "Windows, Mac", offline: "Yes", code: "On GitHub", languages: "99",
    short: "The most similar app: offline, and paid once. No Linux version that we could find.",
    lead: "The names are close, and so are the ideas: dictation that runs on your computer and is paid once. We are not the same company. These are the differences.",
    theirs: ["You want a licence for four people who each have one computer."],
    ours: ["You use Linux.", "You want a free plan that never ends.", "You have more than one computer. Our $39 covers three, theirs one."],
  },
];
