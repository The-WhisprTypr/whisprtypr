/** The words around the race. */
const en = (n: number, d = 0) => n.toLocaleString("en-GB", { minimumFractionDigits: d, maximumFractionDigits: d });
const minutes = (perMinute: number) => Math.max(1, Math.round(1000 / perMinute));
export const SAY = {
    which: "Language of the sentence", first: "Type this sentence. The clock starts at your first letter.", box: "Type the sentence here", second: "Now say the same sentence.",
    mic: "Say it", loading: (n: number) => `Getting ready, ${n}%`, allow: "Allow the microphone", stop: "Done", aloud: "No microphone? Read it out loud and we\u2019ll time you", listening: "Listening. Say the whole sentence.", timing: "Read it out loud, then press Done.",
    size: "Your browser downloads a speech model once, about 35 MB. Your voice stays on this device.",
    noMic: "No microphone access. Allow it in your browser, or read the sentence out loud and use the clock.", noModel: "The download didn\u2019t work. You can still read it out loud and use the clock.", again: "That was only part of the sentence. Say it once more, from start to end.",
    keys: "Your keyboard", voice: "Your voice", seconds: (n: number) => `${en(n, 1)} s`,
    won: (x: number) => `Your voice was ${en(x, 1)} times faster.`, tie: "That was a tie.", lost: "Your keyboard won.",
    sum: (k: number, v: number) => `You typed ${en(k)} words a minute and spoke ${en(v)}. At that pace, 1,000 words take about ${en(minutes(k))} minutes to type and ${en(minutes(v))} to say.`,
    slips: (n: number) => (n ? `${n} ${n === 1 ? "word" : "words"} typed wrong.` : ""), heard: "What we heard:", replay: "Watch it again", restart: "Race again", share: "Copy my result",
    result: (k: number, v: number) => `I type ${en(k)} words a minute and speak ${en(v)}. Race your own keyboard: https://www.whisprtypr.app/typing-vs-speaking`,
};
