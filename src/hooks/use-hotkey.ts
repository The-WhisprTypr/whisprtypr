import { useEffect, useRef } from "react";
import {
  addTranscription,
  cancelRecording,
  executeShortcut,
  extractVoiceCommands,
  fitPiece,
  finishLiveDictation,
  formatTextWithAi,
  hideRecordingOverlay,
  injectText,
  joinParts,
  loadModel,
  onHotkeyPressed,
  onHotkeyReleased,
  onLiveDictationFailed,
  onTrayStartRecording,
  onTrayStopRecording,
  postProcessText,
  recordAndTranscribe,
  recordAndTranslate,
  registerHotkey,
  showRecordingOverlay,
  splitDictation,
  splitSnippets,
  startLiveDictation,
  startLivePreview,
  startRecording,
  styleForActiveApp,
  unregisterHotkeys,
  type DictationPart,
  type DictationResult,
  type HotkeyRegistration,
  type SnippetPart,
} from "@/lib/voice-api";
import { dictationError } from "@/lib/errors";
import { playFeedbackSound } from "@/lib/preferences-api";
import { useAppStore } from "@/store";
import { toast } from "sonner";

type Mode = "dictation" | "translate";

/** Number of the set-up step where the key works already; see setup-wizard.tsx. */
export const TRY_STEP = 4;

/** One press of the hotkey, from the microphone opening until it closes. */
interface Session {
  mode: Mode;
  /** The backend types the words while they are spoken. */
  live: boolean;
  startedAt: number;
  /** Resolves to true once the microphone is recording, false when it could not start. */
  started: Promise<boolean>;
  limitTimer: ReturnType<typeof setTimeout>;
}

/** The backend stops recording after five minutes; finish just before that. */
const MAX_RECORDING_MS = 5 * 60 * 1000 - 500;
const ERROR_NOTICE_MS = 5000;
/** Shorter presses are accidental, so say nothing when they hold no speech. */
const MIN_SPEECH_MS = 800;

/** Owns recording, transcription and typing. Lives outside React so it never sees stale state. */
class Dictation {
  private session: Session | null = null;
  /** Recordings that are still being transcribed or typed. */
  private pending = 0;
  /** Results are typed one after another, in the order they were spoken. */
  private queue: Promise<void> = Promise.resolve();
  private noticeTimer: ReturnType<typeof setTimeout> | undefined;

  get activeMode(): Mode | null {
    return this.session?.mode ?? null;
  }

  start(mode: Mode) {
    if (this.session) return;
    const { settings, setErrorMessage, pro } = useAppStore.getState();

    setErrorMessage(null);
    const live =
      pro &&
      (mode === "translate" ? settings.translationEngine === "builtin" && settings.translationLive : settings.liveTypingEnabled) &&
      !settings.clipboardMode &&
      !settings.selectedModelId.startsWith("cloud:");
    const preview =
      mode === "dictation" &&
      pro &&
      !live &&
      settings.livePreviewEnabled &&
      settings.showRecordingOverlay &&
      !settings.selectedModelId.startsWith("cloud:");
    const session: Session = {
      mode,
      live,
      startedAt: Date.now(),
      started: this.open(mode, live, preview).then(
        () => true,
        (error) => {
          console.error("Failed to start recording:", error);
          if (this.session === session) this.close();
          this.fail(error);
          return false;
        },
      ),
      limitTimer: setTimeout(() => {
        toast.info("Recording stopped after 5 minutes", {
          description: "What you said so far is being transcribed. Press the hotkey to go on.",
          duration: 10000,
        });
        this.finish();
      }, MAX_RECORDING_MS),
    };
    this.session = session;
    this.refresh();
    if (settings.playAudioFeedback) playFeedbackSound("start");
    void this.prepareModel(session);
  }

  private async open(mode: Mode, live: boolean, preview: boolean) {
    await startRecording();
    // Only for show: the dictation goes on without it.
    if (preview) startLivePreview().catch((error) => console.warn("No live preview:", error));
    if (!live) return;
    try {
      await startLiveDictation(mode === "translate");
    } catch (error) {
      await cancelRecording().catch(console.error);
      throw error;
    }
  }

  /** Load the model while the user speaks, and stop them early if it cannot be used. */
  private async prepareModel(session: Session) {
    const { settings, selectedModel } = useAppStore.getState();
    if (!selectedModel?.id) return;
    try {
      await loadModel(
        selectedModel.id,
        session.mode === "translate" ? settings.translationSourceLanguage : settings.language,
      );
    } catch (error) {
      // Once recording has ended, transcribing reports the same problem.
      if (!(await session.started) || this.session !== session) return;
      console.error("Failed to load the model:", error);
      this.close();
      await cancelRecording().catch(console.error);
      this.fail(error);
    }
  }

  private close() {
    if (this.session) clearTimeout(this.session.limitTimer);
    this.session = null;
  }

  /** Stop the microphone and type the result. A new recording can start straight away. */
  finish() {
    const session = this.session;
    if (!session) return;
    const heldMs = Date.now() - session.startedAt;
    this.close();
    this.pending += 1;
    this.refresh();

    const result = this.stopAndTranscribe(session);
    // Handled below; this only keeps a rejection from being reported as unhandled meanwhile.
    result.catch(() => {});
    this.queue = this.queue.then(async () => {
      try {
        const spoken = await result;
        if (spoken) await this.deliver(spoken, session, heldMs);
      } catch (error) {
        console.error("Dictation failed:", error);
        this.fail(error);
      } finally {
        this.pending -= 1;
        this.refresh();
      }
    });
  }

  private async stopAndTranscribe(session: Session): Promise<DictationResult | null> {
    // A quick tap can end before the microphone has opened. Wait for it, or it would stay on.
    if (!(await session.started)) return null;

    const { settings } = useAppStore.getState();
    if (settings.playAudioFeedback) playFeedbackSound("stop");

    if (session.live) return await finishLiveDictation();
    return session.mode === "translate"
      ? await recordAndTranslate(
          settings.translationSourceLanguage,
          settings.translationTargetLanguage,
          settings.translationApiKey,
        )
      : await recordAndTranscribe();
  }

  private async deliver(spoken: DictationResult, { mode, live }: Session, heldMs: number) {
    const { settings, selectedModel, setLastTranscription } = useAppStore.getState();
    if (!spoken.text.trim()) {
      if (spoken.error) throw new Error(spoken.error);
      if (heldMs < MIN_SPEECH_MS) return;
      if (spoken.duration_ms === 0) throw new Error("No audio recorded");
      this.notify("No speech heard");
      return;
    }

    const parts: DictationPart[] = live
      ? [{ type: "text", text: spoken.text }]
      : mode === "translate"
        ? await this.processTranslation(spoken.text)
        : await this.processDictation(spoken.text);
    const text = parts
      .flatMap((part) => (part.type === "text" ? [part.text] : []))
      .join(" ");

    // Save first: if typing fails, the words are still in History.
    if (text) {
      setLastTranscription(text);
      const source =
        mode === "translate"
          ? `translation:${settings.translationSourceLanguage}->${settings.translationTargetLanguage}`
          : selectedModel?.id;
      const language =
        mode === "translate" ? settings.translationTargetLanguage : settings.language;
      if (source) {
        await addTranscription(text, source, language, spoken.duration_ms).catch((error) =>
          console.error("Failed to save to history:", error),
        );
      }
    }

    if (spoken.error) {
      throw new Error(`${dictationError(spoken.error)} Your text is in History.`);
    }
    if (live) return;

    try {
      for (const part of parts) {
        if (part.type === "text") {
          await injectText(part.text);
        } else {
          await executeShortcut(part.shortcut);
        }
      }
    } catch (error) {
      throw new Error(`${dictationError(error)}${text ? " Your text is in History." : ""}`);
    }
  }

  private async processDictation(text: string): Promise<DictationPart[]> {
    const { settings, pro } = useAppStore.getState();
    const withAi = settings.aiFormattingEnabled && pro;
    // Asked now, because this is where the text is about to go.
    const style = withAi ? await styleForActiveApp().catch(() => null) : null;

    let pieces: SnippetPart[] = [{ type: "text", text }];
    if (settings.snippets.length > 0) {
      pieces = await splitSnippets(text).catch((error) => {
        console.error("Snippets failed:", error);
        return pieces;
      });
    }

    const parts: DictationPart[] = [];
    let aiWorks = withAi;
    for (const [index, piece] of pieces.entries()) {
      if (piece.type === "snippet") {
        parts.push({ type: "text", text: piece.text });
        continue;
      }
      const spoken = splitDictation(await this.tidy(piece.text));
      for (const part of spoken) {
        if (part.type !== "text" || !aiWorks) continue;
        try {
          part.text = await formatTextWithAi(part.text, style ?? settings.aiFormattingStyle);
        } catch (error) {
          aiWorks = false;
          console.error("AI formatting failed:", error);
          toast.warning("AI clean-up did not work", {
            description: `${dictationError(error)} Your words were typed as spoken.`,
            duration: 8000,
          });
        }
      }
      // With key presses in between, each text stands on its own.
      const only = spoken.length === 1 ? spoken[0] : null;
      if (only?.type === "text") {
        only.text = fitPiece(piece.text, only.text, index === 0, index === pieces.length - 1);
      }
      parts.push(...spoken);
    }
    return joinParts(parts);
  }

  private async tidy(text: string): Promise<string> {
    const { settings } = useAppStore.getState();
    try {
      if (settings.postProcessingEnabled) return await postProcessText(text);
      if (settings.voiceCommandsEnabled) return await extractVoiceCommands(text);
    } catch (error) {
      // The plain transcript is better than nothing.
      console.error("Text processing failed:", error);
    }
    return text;
  }

  private async processTranslation(text: string): Promise<DictationPart[]> {
    const { settings } = useAppStore.getState();
    if (settings.postProcessingEnabled) {
      try {
        text = await postProcessText(text, settings.translationTargetLanguage);
      } catch (error) {
        console.error("Text processing failed:", error);
      }
    }
    return text.trim() ? [{ type: "text", text: text.trim() }] : [];
  }

  /** Tell the user what went wrong, in the app and on top of whatever they are working in. */
  private fail(error: unknown) {
    const message = dictationError(error);
    useAppStore.getState().setErrorMessage(message);
    toast.error("Dictation failed", { description: message, duration: 8000 });
    this.notify(message, true);
  }

  private notify(message: string, isError = false) {
    clearTimeout(this.noticeTimer);
    this.noticeTimer = setTimeout(
      () => {
        this.noticeTimer = undefined;
        this.refresh();
      },
      isError ? ERROR_NOTICE_MS : 2000,
    );
    this.refresh();
    if (!this.session) {
      // Errors show even when the recording overlay is switched off: otherwise nothing at all
      // would tell someone working in another window that their words were lost.
      const { settings } = useAppStore.getState();
      if (isError || settings.showRecordingOverlay) {
        showRecordingOverlay(settings.recordingOverlayPosition, "error", message).catch(
          console.warn,
        );
      }
    }
  }

  /** Bring the status and the overlay in line with what is going on. */
  private refresh() {
    const { settings, setRecordingStatus } = useAppStore.getState();
    const state = this.session ? "recording" : this.pending > 0 ? "processing" : null;
    setRecordingStatus(state ?? (this.noticeTimer ? "error" : "idle"));

    if (state === "recording") {
      clearTimeout(this.noticeTimer);
      this.noticeTimer = undefined;
    }
    // A notice stays up until its timer ends or a new recording starts.
    if (this.noticeTimer) return;

    if (state && settings.showRecordingOverlay) {
      showRecordingOverlay(settings.recordingOverlayPosition, state).catch(console.warn);
    } else {
      hideRecordingOverlay().catch(console.warn);
    }
  }
}

const dictation = new Dictation();

export function useHotkey() {
  // The last step of the set-up lets people try their key.
  const setupComplete = useAppStore((s) => s.setupComplete || s.currentSetupStep === TRY_STEP);
  const settings = useAppStore((s) => s.settings);
  const selectedModel = useAppStore((s) => s.selectedModel);
  const hotkeysPaused = useAppStore((s) => s.hotkeysPaused);
  const setModelReady = useAppStore((s) => s.setModelReady);
  const lastHotkeyError = useRef("");

  const dictationHotkey =
    settings.hotkeyMode === "push-to-talk" ? settings.pushToTalkKey : settings.toggleKey;
  const translationHotkey = settings.translationEnabled ? settings.translationHotkey : "";

  // Register the hotkeys. Both calls run on the backend's main thread in the order they are
  // sent, so the clean-up of one run can never undo the registration of the next.
  useEffect(() => {
    if (!setupComplete || hotkeysPaused) return;

    const registrations: HotkeyRegistration[] = [];
    if (dictationHotkey) registrations.push({ hotkey: dictationHotkey, label: "dictation" });
    if (translationHotkey) registrations.push({ hotkey: translationHotkey, label: "translate" });

    registerHotkey(registrations)
      .then(() => {
        lastHotkeyError.current = "";
      })
      .catch((error) => {
        const message = dictationError(error);
        console.error("Failed to register hotkey:", error);
        if (message === lastHotkeyError.current) return;
        lastHotkeyError.current = message;
        toast.error("Hotkey not available", { description: message, duration: 12000 });
      });

    return () => {
      unregisterHotkeys().catch(console.error);
    };
  }, [setupComplete, hotkeysPaused, dictationHotkey, translationHotkey]);

  // React to hotkeys and to the tray menu.
  useEffect(() => {
    if (!setupComplete) return;

    const pressed = (mode: Mode) => {
      const toggle = useAppStore.getState().settings.hotkeyMode === "toggle";
      if (toggle && dictation.activeMode) {
        // Either hotkey ends what is running, in the mode it was started in.
        dictation.finish();
      } else {
        dictation.start(mode);
      }
    };
    const released = (mode: Mode) => {
      const pushToTalk = useAppStore.getState().settings.hotkeyMode === "push-to-talk";
      if (pushToTalk && dictation.activeMode === mode) dictation.finish();
    };
    const modeOf = (label: string): Mode => (label === "translate" ? "translate" : "dictation");

    const subscriptions = [
      onHotkeyPressed(({ label }) => pressed(modeOf(label))),
      onHotkeyReleased(({ label }) => released(modeOf(label))),
      onTrayStartRecording(() => dictation.start("dictation")),
      onTrayStopRecording(() => dictation.finish()),
      onLiveDictationFailed(() => dictation.finish()),
    ];
    subscriptions.forEach((s) => s.catch((e) => console.error("Failed to listen:", e)));

    return () => {
      subscriptions.forEach((s) => s.then((unlisten) => unlisten()).catch(() => {}));
    };
  }, [setupComplete]);

  // Preload the selected model in the background as soon as setup is
  // complete. This makes the first hotkey press feel instant — the heavy
  // 3-4 second ONNX load happens here, off the hotkey critical path.
  const selectedModelId = selectedModel?.id;
  const selectedModelDownloaded = selectedModel?.downloaded === true;
  const currentLanguage = settings.language;
  useEffect(() => {
    if (!setupComplete) return;
    if (!selectedModelId) return;
    if (!selectedModelDownloaded) return;

    setModelReady(false);

    let cancelled = false;
    loadModel(selectedModelId, currentLanguage)
      .then(() => {
        if (!cancelled) setModelReady(true);
      })
      .catch((err) => {
        if (cancelled) return;
        console.warn("Background model preload failed:", err);
        setModelReady(false);
      });

    return () => {
      cancelled = true;
    };
  }, [
    setupComplete,
    selectedModelId,
    selectedModelDownloaded,
    currentLanguage,
    setModelReady,
  ]);

  // On unmount, make sure the overlay window isn't left visible
  useEffect(() => {
    return () => {
      hideRecordingOverlay().catch(console.error);
    };
  }, []);
}
