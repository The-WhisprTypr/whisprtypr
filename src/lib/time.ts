/** SQLite stores UTC without saying so. */
export const parse = (date: string) => new Date(/Z|[+-]\d\d:\d\d$/.test(date) ? date : `${date.replace(" ", "T")}Z`);

export function ago(date: string): string {
  const then = parse(date);
  const minutes = Math.floor((Date.now() - then.getTime()) / 60000);
  if (minutes < 1) return "Just now";
  if (minutes < 60) return `${minutes} min ago`;
  if (minutes < 24 * 60) return `${Math.floor(minutes / 60)} h ago`;
  return then.toLocaleDateString(undefined, { day: "numeric", month: "short" });
}

/** "Today", "Yesterday" or the date: the heading above a day in the history. */
export function dayOf(date: string): string {
  const then = parse(date);
  const today = new Date();
  const days = Math.round((new Date(today.toDateString()).getTime() - new Date(then.toDateString()).getTime()) / 86400000);
  if (days <= 0) return "Today";
  if (days === 1) return "Yesterday";
  return then.toLocaleDateString(undefined, { weekday: "long", day: "numeric", month: "long", year: then.getFullYear() === today.getFullYear() ? undefined : "numeric" });
}

export const clock = (date: string) => parse(date).toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" });
