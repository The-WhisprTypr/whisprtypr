import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Who = "you" | "others";
export interface MeetingLine { id: number; who: Who; start_ms: number; end_ms: number; text: string }
export interface Meeting {
  id: number; title: string; started_at: string; duration_ms: number; notes: string; summary: string;
  /** JSON, see `Question`. */
  questions: string;
}
export interface Question { question: string; answer: string }
export interface RunningMeeting { id: number; elapsed_ms: number; /** Why only the microphone is heard, if so. */ not_heard: string | null }
export type MeetingNews =
  | { kind: "line"; meeting: number; line: MeetingLine }
  | { kind: "gone"; meeting: number; id: number }
  | { kind: "hearing"; meeting: number; who: Who; text: string }
  | { kind: "problem"; meeting: number; text: string }
  | { kind: "ended"; meeting: number };

export const startMeeting = (title: string) => invoke<RunningMeeting>("start_meeting", { title });
export const stopMeeting = () => invoke<void>("stop_meeting");
export const getRunningMeeting = () => invoke<RunningMeeting | null>("get_running_meeting");
export const getMeetings = (search: string) => invoke<Meeting[]>("get_meetings", { search });
export const getMeeting = (id: number) => invoke<{ meeting: Meeting; lines: MeetingLine[] }>("get_meeting", { id });
export const updateMeeting = (id: number, change: Partial<Pick<Meeting, "title" | "notes" | "summary" | "questions">>) => invoke<void>("update_meeting", { id, ...change });
export const deleteMeeting = (id: number) => invoke<void>("delete_meeting", { id });
export const askMeeting = (id: number, question: string) => invoke<string>("ask_meeting", { id, question });
export const summarizeMeeting = (id: number, rename: boolean) => invoke<Meeting>("summarize_meeting", { id, rename });
export const onMeetingNews = (hear: (news: MeetingNews) => void) => listen<MeetingNews>("meeting", (event) => hear(event.payload));

/** The title a meeting has until somebody, or the AI, names it. */
export const plainTitle = (date: Date) =>
  `Meeting on ${date.toLocaleDateString(undefined, { day: "numeric", month: "long" })}, ${date.toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" })}`;

export function readQuestions(json: string): Question[] {
  try {
    const list: unknown = JSON.parse(json);
    return Array.isArray(list) ? list : [];
  } catch {
    return [];
  }
}

export function timer(ms: number): string {
  const seconds = Math.max(0, Math.floor(ms / 1000));
  const two = (n: number) => String(n).padStart(2, "0");
  const rest = `${two(Math.floor(seconds / 60) % 60)}:${two(seconds % 60)}`;
  return seconds >= 3600 ? `${Math.floor(seconds / 3600)}:${rest}` : rest;
}

/** Lines of one side that follow each other closely read as one paragraph. */
export function turns(lines: MeetingLine[]): MeetingLine[] {
  const found: MeetingLine[] = [];
  for (const line of lines) {
    const last = found[found.length - 1];
    if (last && last.who === line.who && line.start_ms - last.end_ms < 3000 && last.text.length < 400) {
      last.text += ` ${line.text}`;
      last.end_ms = line.end_ms;
    } else {
      found.push({ ...line });
    }
  }
  return found;
}

export function asMarkdown(meeting: Meeting, lines: MeetingLine[]): string {
  const when = new Date(meeting.started_at).toLocaleString(undefined, { dateStyle: "full", timeStyle: "short" });
  const parts = [`# ${meeting.title}`, `${when}, ${timer(meeting.duration_ms)}`];
  if (meeting.summary.trim()) parts.push(meeting.summary.trim());
  if (meeting.notes.trim()) parts.push("## Notes", meeting.notes.trim());
  const questions = readQuestions(meeting.questions);
  if (questions.length) parts.push("## Questions", ...questions.map((q) => `**${q.question}**\n\n${q.answer}`));
  if (lines.length) parts.push("## Transcript", ...turns(lines).map((l) => `**${l.who === "you" ? "You" : "Others"}** (${timer(l.start_ms)}): ${l.text}`));
  return `${parts.join("\n\n")}\n`;
}
