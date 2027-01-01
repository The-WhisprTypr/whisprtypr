/** How loud the voice is right now, shared between the demo (which sets it) and the drawing (which follows it). */
export const voice = {
  level: 0,
  speaking: false,
  /** A believable speech rhythm for the scripted demo: syllables inside words, small gaps between them. */
  pretend(seconds: number) {
    const word = Math.max(0, Math.sin(seconds * 5.1) * 0.6 + Math.sin(seconds * 3.3 + 1) * 0.5 + 0.25);
    const syllable = 0.65 + 0.35 * Math.sin(seconds * 17);
    return Math.min(1, word * syllable);
  },
};
