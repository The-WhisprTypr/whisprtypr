/**
 * Voice API - Recording, Transcription, and Text Injection
 */

import { errorText } from "@/lib/errors";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { captureSentryException } from "@/lib/sentry";
import type { GrammarError } from "@/types";

// ============================================
// Types
// ============================================

export interface DownloadProgress {
  model_id: string;
  bytes_downloaded: number;
  total_bytes: number;
  percentage: number;
}

export interface AudioInputDevice {
  name: string;
  is_default: boolean;
}

export interface AudioOutputDevice {
  name: string;
  is_default: boolean;
}

export type AudioCaptureSource = "mic" | "system" | "both";

// ============================================
// Recording API
// ============================================

export async function getAudioInputDevices(): Promise<AudioInputDevice[]> {
  return await invoke<AudioInputDevice[]>("get_audio_input_devices");
}

export async function getAudioOutputDevices(): Promise<AudioOutputDevice[]> {
  return await invoke<AudioOutputDevice[]>("get_audio_output_devices");
}

/** Listen for three seconds. Resolves to the loudest level heard, 0 to 1. */
export async function testMicrophone(
  deviceName: string | null,
  onLevel: (level: number) => void
): Promise<number> {
  const unlisten = await listen<number>("microphone-level", (event) => {
    onLevel(event.payload);
  });
  try {
    return await invoke<number>("test_microphone", { deviceName });
  } finally {
    unlisten();
  }
}

export async function setAudioCaptureConfig(
  captureSource: AudioCaptureSource,
  inputDeviceName: string | null,
  outputDeviceName: string | null
): Promise<void> {
  await invoke("set_audio_capture_config", {
    captureSource,
    inputDeviceName,
    outputDeviceName,
  });
}

export async function startRecording(): Promise<void> {
  await invoke("start_recording");
}

export async function stopRecording(): Promise<number[]> {
  return await invoke<number[]>("stop_recording");
}

export async function cancelRecording(): Promise<void> {
  await invoke("cancel_recording");
}

export async function saveTempAudio(audioSamples: number[]): Promise<string> {
  return await invoke<string>("save_temp_audio", { samples: audioSamples });
}

export async function isRecording(): Promise<boolean> {
  return await invoke<boolean>("is_recording");
}

export interface LoadedModelInfo {
  model_id: string;
  language: string;
}

export async function getLoadedModel(): Promise<LoadedModelInfo | null> {
  return await invoke<LoadedModelInfo | null>("get_loaded_model");
}

// ============================================
// Recording Overlay API
// ============================================

export type OverlayState = "recording" | "processing" | "error";

export async function showRecordingOverlay(
  position?: string,
  state: OverlayState = "recording",
  message?: string
): Promise<void> {
  await invoke("show_recording_overlay", { position, state, message });
}

export async function hideRecordingOverlay(): Promise<void> {
  await invoke("hide_recording_overlay");
}

// ============================================
// Transcription API
// ============================================

export async function loadModel(
  modelId: string,
  language: string = "en"
): Promise<void> {
  await invoke("load_model", { modelId, language });
}

export interface DictationResult {
  text: string;
  /** Length of the recording. */
  duration_ms: number;
  /** Live dictation only: why it stopped before the end. */
  error?: string | null;
}

/** Stop the microphone at once, then transcribe what was recorded. */
export async function recordAndTranscribe(): Promise<DictationResult> {
  return await invoke<DictationResult>("record_and_transcribe");
}

/** Type what the running recording picks up while the user is still speaking, or its translation. */
export async function startLiveDictation(translate: boolean): Promise<void> {
  return await invoke("start_live_dictation", { translate });
}

/** Show what the running recording picks up in the recording pill. Nothing is typed. */
export async function startLivePreview(): Promise<void> {
  return await invoke("start_live_preview");
}

/** Stop the microphone and type the last words. The text returned is at the cursor already. */
export async function finishLiveDictation(): Promise<DictationResult> {
  return await invoke<DictationResult>("finish_live_dictation");
}

export async function onLiveDictationFailed(callback: () => void): Promise<UnlistenFn> {
  return await listen("live-dictation-failed", () => callback());
}

export interface FileTranscription {
  path: string;
  name: string;
  /** Null when the file failed; see `error`. */
  text: string | null;
  error: string | null;
}

export async function transcribeFilesBatch(
  filePaths: string[],
  enableSpeakerDetection = false
): Promise<FileTranscription[]> {
  return await invoke<FileTranscription[]>("transcribe_files_batch", {
    filePaths,
    enableSpeakerDetection,
  });
}

/** Stop the running file or batch transcription as soon as possible. */
export async function cancelTranscription(): Promise<void> {
  await invoke("cancel_transcription");
}

export interface TranscriptionProgress {
  index: number;
  total: number;
  name: string;
  /** Finished part of the current file, 0 to 1. */
  fraction: number;
}

export async function onTranscriptionProgress(
  callback: (progress: TranscriptionProgress) => void
): Promise<UnlistenFn> {
  return await listen<TranscriptionProgress>("transcription-progress", (event) => {
    callback(event.payload);
  });
}

// ============================================
// Model Download API
// ============================================

export async function downloadModel(
  modelId: string,
  language?: string
): Promise<string> {
  return await invoke<string>("download_model", { modelId, language });
}

export async function cancelModelDownload(modelId: string): Promise<boolean> {
  return await invoke<boolean>("cancel_model_download", { modelId });
}

export async function deleteModel(modelId: string): Promise<void> {
  await invoke("delete_model", { modelId });
}

export async function isModelDownloaded(modelId: string): Promise<boolean> {
  try {
    return await invoke<boolean>("is_model_downloaded", { modelId });
  } catch (error) {
    console.error("Error checking if model is downloaded:", error);
    return false;
  }
}

export async function getDownloadedModels(): Promise<string[]> {
  return await invoke<string[]>("get_downloaded_models");
}

export async function getModelPath(modelId: string): Promise<string> {
  try {
    return await invoke<string>("get_model_path", { modelId });
  } catch (error) {
    console.error("Error getting model path:", error);
    throw error;
  }
}

export async function getModelsDir(): Promise<string> {
  return await invoke<string>("get_models_dir");
}

// ============================================
// Download Progress Listener
// ============================================

export async function onDownloadProgress(
  callback: (progress: DownloadProgress) => void
): Promise<UnlistenFn> {
  return await listen<DownloadProgress>("download-progress", (event) => {
    callback(event.payload);
  });
}

// ============================================
// Post-Processing API
// ============================================

/**
 * Clean up transcribed text. Pass `language` for anything that is not a live dictation in the
 * dictation language (files, translations): those never trigger voice commands.
 */
export async function postProcessText(
  text: string,
  language?: string
): Promise<string> {
  return await invoke<string>("post_process_text", { text, language });
}

/** Rewrite text with the configured AI provider, in the given style. */
export async function formatTextWithAi(
  text: string,
  style: string
): Promise<string> {
  return await invoke<string>("format_text_with_ai", { text, style });
}

export async function extractVoiceCommands(text: string): Promise<string> {
  return await invoke<string>("extract_voice_commands", { text });
}

// ============================================
// Grammar Checking API (local, offline via Harper)
// ============================================

export async function checkGrammar(text: string): Promise<GrammarError[]> {
  return await invoke<GrammarError[]>("check_grammar", { text });
}

export async function fixGrammar(text: string): Promise<string> {
  return await invoke<string>("fix_grammar", { text });
}

// ============================================
// Text Injection API
// ============================================

export async function injectText(text: string): Promise<void> {
  await invoke("inject_text", { text });
}

// ============================================
// Voice Commands
// ============================================

/** Markers the backend puts in the text, and the shortcut each one stands for. */
const VOICE_COMMANDS: Record<string, string> = {
  DELETE_LAST: "backspace_word",
  UNDO: "undo",
  REDO: "redo",
  SELECT_ALL: "select_all",
  COPY: "copy",
  CUT: "cut",
  PASTE: "paste",
  BACKSPACE: "backspace",
  DELETE_FORWARD: "delete",
  DELETE_WORD: "delete_word",
  DELETE_LINE: "delete_line",
  ENTER: "enter",
  TAB: "tab",
  ESCAPE: "escape",
  PAGE_UP: "page_up",
  PAGE_DOWN: "page_down",
  LEFT: "left",
  RIGHT: "right",
  UP: "up",
  DOWN: "down",
  HOME: "home",
  END: "end",
  WORD_LEFT: "word_left",
  WORD_RIGHT: "word_right",
  SELECT_LEFT: "select_left",
  SELECT_RIGHT: "select_right",
  SELECT_UP: "select_up",
  SELECT_DOWN: "select_down",
  SELECT_WORD_LEFT: "select_word_left",
  SELECT_WORD_RIGHT: "select_word_right",
  SELECT_TO_START: "select_to_start",
  SELECT_TO_END: "select_to_end",
};

export type DictationPart =
  | { type: "text"; text: string }
  | { type: "command"; shortcut: string };

/**
 * Split processed text into what has to be typed and which keys have to be pressed, in the order
 * they were spoken: "Send it. Press enter." types first and presses Enter afterwards.
 */
export function splitDictation(text: string): DictationPart[] {
  const parts: DictationPart[] = [];
  // Odd entries are the marker names captured by the group.
  text.split(/\[\[([A-Z_]+)\]\]/).forEach((piece, index) => {
    if (index % 2 === 1) {
      const shortcut = VOICE_COMMANDS[piece];
      if (shortcut) parts.push({ type: "command", shortcut });
    } else if (piece.trim()) {
      parts.push({ type: "text", text: piece.trim() });
    }
  });
  return parts;
}

export type SnippetPart = { type: "text" | "snippet"; text: string };

/** Cut a dictation where the user asked for one of their saved texts. */
export async function splitSnippets(text: string): Promise<SnippetPart[]> {
  return await invoke<SnippetPart[]>("split_snippets", { text });
}

/** The AI style for the application the user is writing in, or null for the usual one. */
export async function styleForActiveApp(): Promise<string | null> {
  return await invoke<string | null>("style_for_active_app");
}

/**
 * Formatting treats every piece as a whole text: it starts with a capital and ends with a full
 * stop. Undo that for a piece in the middle of a sentence, next to a saved text.
 */
export function fitPiece(spoken: string, formatted: string, first: boolean, last: boolean): string {
  let text = formatted;
  const start = spoken.charAt(0);
  if (!first && start !== start.toUpperCase() && text.charAt(0) === start.toUpperCase()) {
    text = start + text.slice(1);
  }
  if (!last && !/[.!?…]\s*$/.test(spoken)) text = text.replace(/\.\s*$/, "");
  return text;
}

/** Put pieces that are typed one after another together, so that they arrive in one go. */
export function joinParts(parts: DictationPart[]): DictationPart[] {
  const joined: DictationPart[] = [];
  for (const part of parts) {
    const last = joined[joined.length - 1];
    if (part.type === "text" && last?.type === "text") {
      last.text += (/\s$/.test(last.text) || /^\s/.test(part.text) ? "" : " ") + part.text;
    } else {
      joined.push({ ...part });
    }
  }
  return joined;
}

export async function executeShortcut(shortcut: string): Promise<void> {
  await invoke("execute_keyboard_shortcut", { shortcut });
}

// ============================================
// Translation API
// ============================================

export async function translateText(
  text: string,
  sourceLanguage: string,
  targetLanguage: string,
  apiKey?: string
): Promise<string> {
  return await invoke<string>("translate_text", {
    text,
    sourceLanguage,
    targetLanguage,
    apiKey,
  });
}

/** Stop the microphone at once, then transcribe and translate what was recorded. */
export async function recordAndTranslate(
  sourceLanguage: string,
  targetLanguage: string,
  apiKey?: string
): Promise<DictationResult> {
  return await invoke<DictationResult>("record_and_translate", {
    sourceLanguage,
    targetLanguage,
    apiKey,
  });
}

// ============================================
// Hotkey API
// ============================================

export interface HotkeyRegistration {
  hotkey: string;
  label: string;
}

export async function registerHotkey(registrations: HotkeyRegistration[]): Promise<void> {
  await invoke("register_hotkey", { registrations });
}

/** Rejects with the reason when the backend cannot use this hotkey. */
export async function validateHotkey(hotkey: string): Promise<void> {
  await invoke("validate_hotkey", { hotkey });
}

export async function unregisterHotkeys(): Promise<void> {
  await invoke("unregister_hotkeys");
}

export interface HotkeyEventPayload {
  label: string;
}

export async function onHotkeyPressed(
  callback: (payload: HotkeyEventPayload) => void
): Promise<UnlistenFn> {
  return await listen<HotkeyEventPayload>("hotkey-pressed", (event) => {
    callback(event.payload);
  });
}

export async function onHotkeyReleased(
  callback: (payload: HotkeyEventPayload) => void
): Promise<UnlistenFn> {
  return await listen<HotkeyEventPayload>("hotkey-released", (event) => {
    callback(event.payload);
  });
}

// ============================================
// Tray Events
// ============================================

export async function onTrayStartRecording(
  callback: () => void
): Promise<UnlistenFn> {
  return await listen("tray-start-recording", () => {
    callback();
  });
}

export async function onTrayStopRecording(
  callback: () => void
): Promise<UnlistenFn> {
  return await listen("tray-stop-recording", () => {
    callback();
  });
}

export type TrayNavigationTarget =
  | "main"
  | "transcribe"
  | "history"
  | "models"
  | "settings"
  | "help";

export async function onTrayNavigate(
  callback: (target: TrayNavigationTarget) => void
): Promise<UnlistenFn> {
  return await listen<TrayNavigationTarget>("tray-navigate", (event) => {
    callback(event.payload);
  });
}

// ============================================
// History API
// ============================================

export interface TranscriptionHistoryItem {
  id: number;
  text: string;
  model_id: string;
  language: string;
  duration_ms: number;
  created_at: string;
}

export async function getTranscriptionHistory(
  limit?: number,
  offset?: number,
  search?: string
): Promise<TranscriptionHistoryItem[]> {
  return await invoke<TranscriptionHistoryItem[]>("get_transcription_history", {
    limit,
    offset,
    search: search?.trim() || null,
  });
}

export async function getTranscriptionHistoryCount(search?: string): Promise<number> {
  return await invoke<number>("get_transcription_history_count", {
    search: search?.trim() || null,
  });
}

export async function addTranscription(
  text: string,
  modelId: string,
  language: string,
  durationMs: number
): Promise<number> {
  return await invoke<number>("add_transcription", {
    text,
    modelId,
    language,
    durationMs,
  });
}

export async function clearTranscriptionHistory(): Promise<void> {
  await invoke("clear_transcription_history");
}

export async function deleteTranscriptionItem(id: number): Promise<void> {
  await invoke("delete_transcription", { id });
}

// ============================================
// Error Reporting API
// ============================================

export type ErrorSeverity =
  | "debug"
  | "info"
  | "warning"
  | "error"
  | "critical"
  | "fatal";

export type ErrorCategory =
  | "transcription"
  | "audio"
  | "model"
  | "database"
  | "network"
  | "filesystem"
  | "license"
  | "ui"
  | "system"
  | "configuration"
  | "unknown";

export interface ErrorReport {
  id: string;
  timestamp: string;
  severity: ErrorSeverity;
  category: ErrorCategory;
  message: string;
  details?: string;
  stack_trace?: string;
  user_action?: string;
  context?: Record<string, string>;
  occurrence_count: number;
  app_version: string;
  os_info: string;
}

export interface ErrorStats {
  total_errors: number;
  by_category: Record<string, number>;
  by_severity: Record<string, number>;
}

/**
 * Report an error to the error reporting system
 */
export async function reportError(
  category: ErrorCategory,
  message: string,
  severity: ErrorSeverity = "error",
  options?: {
    stackTrace?: string;
    userAction?: string;
    context?: Record<string, string>;
  }
): Promise<void> {
  captureSentryException(new Error(message), {
    category,
    severity,
    ...options?.context,
  });

  await invoke("report_error", {
    category,
    message,
    severity,
    stackTrace: options?.stackTrace,
    userAction: options?.userAction,
    context: options?.context,
  });
}

/**
 * Get recent error reports
 */
export async function getErrorReports(limit?: number): Promise<ErrorReport[]> {
  return await invoke<ErrorReport[]>("get_error_reports", { limit });
}

/**
 * Get error statistics
 */
export async function getErrorStats(): Promise<ErrorStats> {
  return await invoke<ErrorStats>("get_error_stats");
}

/**
 * Export error reports to a file and get the content
 */
export async function exportErrorReports(
  format: "json" | "markdown" = "json"
): Promise<string> {
  return await invoke<string>("export_error_reports", { format });
}

/**
 * Clear all error reports from memory
 */
export async function clearErrorReports(): Promise<void> {
  await invoke("clear_error_reports");
}

/**
 * Load error reports from disk
 */
export async function loadErrorReports(): Promise<number> {
  return await invoke<number>("load_error_reports");
}

/**
 * Helper to capture and report errors from async operations
 */
export async function withErrorReporting<T>(
  operation: () => Promise<T>,
  category: ErrorCategory,
  userAction?: string
): Promise<T> {
  try {
    return await operation();
  } catch (error) {
    const errorMessage = errorText(error);
    const stackTrace = error instanceof Error ? error.stack : undefined;

    await reportError(category, errorMessage, "error", {
      stackTrace,
      userAction,
    });

    throw error;
  }
}
