import type { AppSettings } from "@/types";

/** How the words get into the other application. */
export type Arrival = "after" | "preview" | "live" | "clipboard";

export const ARRIVALS: Record<Arrival, Partial<AppSettings>> = {
  after: { liveTypingEnabled: false, livePreviewEnabled: false, clipboardMode: false },
  preview: { liveTypingEnabled: false, livePreviewEnabled: true, clipboardMode: false, showRecordingOverlay: true },
  // Held keys would turn typed text into shortcuts, so recording has to start and stop with a press.
  live: { liveTypingEnabled: true, livePreviewEnabled: false, clipboardMode: false, hotkeyMode: "toggle" },
  clipboard: { liveTypingEnabled: false, livePreviewEnabled: false, clipboardMode: true },
};
