import { invoke } from "@tauri-apps/api/core";

export const REPO_URL = "https://github.com/The-WhisprTypr/whisprtypr";

/** What would be sent today if anonymous numbers are on, for the user to read. */
export async function previewUsageStats(): Promise<Record<string, unknown>> {
  return await invoke("preview_usage_stats");
}

export interface Feedback {
  kind: string;
  rating: number | null;
  message: string;
  email: string | null;
}

export async function sendFeedback(feedback: Feedback): Promise<void> {
  return await invoke("send_feedback", { ...feedback });
}
