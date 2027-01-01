import { Btn, Hero, Notice, Page, Progress, Row, Section, Toggle, Wave } from "@/components/page";
import { cn } from "@/lib/utils";
import {
  addTranscription,
  cancelTranscription,
  onTranscriptionProgress,
  postProcessText,
  reportError,
  transcribeFilesBatch,
  type TranscriptionProgress,
} from "@/lib/voice-api";
import { dictationError, errorText } from "@/lib/errors";
import { useAppStore } from "@/store";
import { open } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { useEffect, useRef, useState } from "react";

// Same list as AUDIO_FILE_EXTENSIONS in src-tauri/src/utils/mod.rs.
const FILE_EXTENSIONS = [
  "wav", "mp3", "m4a", "mp4", "mov", "ogg", "oga", "opus", "flac", "aac", "webm", "mkv",
];

const fileName = (path: string) => path.split(/[/\\]/).pop() || path;

export function TranscribeView({ onNavigate }: { onNavigate: (page: string) => void }) {
  const { settings, pro } = useAppStore();
  const [selectedFiles, setSelectedFiles] = useState<string[]>([]);
  const [isSelectingFile, setIsSelectingFile] = useState(false);
  const [isTranscribing, setIsTranscribing] = useState(false);
  const [transcription, setTranscription] = useState<string>("");
  const [error, setError] = useState<string | null>(null);
  const [warning, setWarning] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const [enableSpeakerDetection, setEnableSpeakerDetection] = useState(false);
  const [isDragOver, setIsDragOver] = useState(false);
  const [progress, setProgress] = useState<TranscriptionProgress | null>(null);
  const [fileErrors, setFileErrors] = useState<Record<string, string>>({});
  const [isCancelling, setIsCancelling] = useState(false);
  const cancelledRef = useRef(false);

  useEffect(() => {
    const subscription = onTranscriptionProgress(setProgress);
    return () => {
      subscription.then((unlisten) => unlisten()).catch(() => {});
    };
  }, []);

  // The browser's own drop event does not tell where a file is; Tauri's does.
  useEffect(() => {
    const subscription = getCurrentWebview().onDragDropEvent(({ payload }) => {
      if (payload.type === "enter" || payload.type === "over") {
        setIsDragOver(true);
        return;
      }
      setIsDragOver(false);
      if (payload.type !== "drop" || isTranscribing || payload.paths.length === 0) return;

      const usable = payload.paths.filter((path) =>
        FILE_EXTENSIONS.includes(path.split(".").pop()?.toLowerCase() ?? ""),
      );
      const skipped = payload.paths.length - usable.length;
      setError(usable.length === 0 ? "None of these files is an audio or video file we can read." : null);
      setWarning(
        usable.length > 0 && skipped > 0
          ? `${skipped} ${skipped === 1 ? "file was" : "files were"} skipped: not audio or video.`
          : null,
      );
      if (usable.length > 0) {
        setSelectedFiles(usable);
        setFileErrors({});
      }
    });
    return () => {
      subscription.then((unlisten) => unlisten()).catch(() => {});
    };
  }, [isTranscribing]);

  /** Tidy up a transcript the way dictation does, without voice commands. */
  const tidy = async (text: string) => {
    if (!text.trim() || !settings.postProcessingEnabled) return text;
    // Speaker labels rely on their line breaks and brackets.
    if (text.startsWith("[Speaker")) return text;
    return postProcessText(text, settings.language).catch(() => text);
  };

  const saveToHistory = async (text: string) => {
    try {
      // The length of the audio is not known here, and processing time would only skew the stats.
      await addTranscription(text, settings.selectedModelId || "parakeet-v3", settings.language, 0);
    } catch (historyErr) {
      console.error("Failed to save to history:", historyErr);
      setWarning("Transcription completed, but history could not be saved.");
      await reportError("database", errorText(historyErr), "warning", {
        userAction: "Save file transcription to history",
      }).catch(console.error);
    }
  };

  const handleCancel = async () => {
    cancelledRef.current = true;
    setIsCancelling(true);
    await cancelTranscription().catch(console.error);
  };

  const handleSelectFiles = async () => {
    if (isSelectingFile || isTranscribing) return;

    try {
      setIsSelectingFile(true);
      setError(null);
      setWarning(null);
      const selected = await open({
        multiple: true,
        filters: [
          {
            name: "Audio",
            extensions: FILE_EXTENSIONS,
          },
        ],
      });

      if (selected && Array.isArray(selected)) {
        setSelectedFiles(selected);
        setFileErrors({});
      }
    } catch (err) {
      const message = errorText(err);
      console.error("File selection failed:", err);
      setError(message);
      await reportError("filesystem", message, "error", {
        userAction: "Select audio files",
      }).catch(console.error);
    } finally {
      setIsSelectingFile(false);
    }
  };

  const handleTranscribeFiles = async () => {
    if (selectedFiles.length === 0 || isTranscribing) return;

    cancelledRef.current = false;
    setIsTranscribing(true);
    setProgress(null);
    setFileErrors({});
    setError(null);
    setWarning(null);
    setTranscription("");

    try {
      const results = await transcribeFilesBatch(
        selectedFiles,
        enableSpeakerDetection && settings.selectedModelId.startsWith("cloud:deepgram"),
      );
      const sections: string[] = [];
      const errors: Record<string, string> = {};
      for (const result of results) {
        if (result.error) {
          errors[result.path] = cancelledRef.current ? "Cancelled" : dictationError(result.error);
          continue;
        }
        const text = await tidy(result.text ?? "");
        if (!text.trim()) {
          errors[result.path] = "No speech found";
          continue;
        }
        sections.push(results.length > 1 ? `${result.name}\n${text}` : text);
        await saveToHistory(text);
      }

      setFileErrors(errors);
      setTranscription(sections.join("\n\n"));
      const failed = Object.keys(errors).length;
      if (cancelledRef.current) {
        setWarning(sections.length > 0 ? "Cancelled. Finished files are below." : "Cancelled.");
      } else if (failed > 0) {
        const message =
          results.length === 1
            ? Object.values(errors)[0]
            : `${failed} of ${results.length} files could not be transcribed. See the list below.`;
        if (sections.length > 0) setWarning(message);
        else setError(message);
      }
    } catch (err) {
      const message = errorText(err);
      console.error("Batch transcription failed:", err);
      setError(dictationError(err));
      await reportError("transcription", message, "error", {
        userAction: "Transcribe files batch",
      }).catch(console.error);
    } finally {
      setIsTranscribing(false);
      setIsCancelling(false);
      setProgress(null);
    }
  };

  const handleCopy = async () => {
    if (!transcription) return;
    try {
      await navigator.clipboard.writeText(transcription);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch (err) {
      const message = errorText(err);
      console.error("Copy failed:", err);
      setError(message);
    }
  };

  const handleClear = () => {
    setSelectedFiles([]);
    setFileErrors({});
    setTranscription("");
    setError(null);
    setWarning(null);
  };

  const withSpeakers = settings.selectedModelId.startsWith("cloud:deepgram");
  const many = selectedFiles.length > 1;

  const statusOf = (path: string, index: number) => {
    if (fileErrors[path]) return fileErrors[path];
    if (isTranscribing) {
      if (progress?.index === index) return progress.fraction > 0 ? `Transcribing, ${Math.round(progress.fraction * 100)}%` : "Transcribing";
      return index < (progress?.index ?? 0) ? "Done" : "Waiting";
    }
    return transcription ? "Done" : "Ready";
  };

  return (
    <Page title="Files">
      {!pro && <Notice action={<Btn kind="main" onClick={() => onNavigate("license")}>See Pro</Btn>}>Files are part of Pro. Your dictation stays free.</Notice>}
      {error && <Notice kind="error">{error}</Notice>}
      {warning && <Notice>{warning}</Notice>}

      {selectedFiles.length === 0 ? (
        <div className={cn("rounded-2xl transition-shadow", isDragOver && "ring-2 ring-primary ring-offset-2 ring-offset-canvas")}>
          <Hero title={isDragOver ? "Let go to add" : "Drop a recording here"} text="Audio, video or a voice note, up to 500 MB each. Several at once is fine.">
            <div className="space-y-6">
              <Wave state={isDragOver ? "on" : "off"} />
              <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
                <Btn kind="main" className="h-10 px-5 text-[14px]" onClick={handleSelectFiles} disabled={isSelectingFile || !pro}>Choose files</Btn>
                <span className="text-[13px] leading-[18px] text-body-muted">MP3, WAV, M4A, AAC, OGG, Opus, FLAC, MP4, MOV, WebM, MKV</span>
              </div>
            </div>
          </Hero>
        </div>
      ) : (
        <>
          <Hero
            pill={isTranscribing ? (progress && progress.fraction > 0 ? `Writing, ${Math.round(progress.fraction * 100)}%` : "Writing") : transcription ? "Done" : "Ready"}
            dot={isTranscribing ? "on" : "good"}
            title={many ? `${selectedFiles.length} files` : <span className="min-w-0 break-all line-clamp-2">{fileName(selectedFiles[0])}</span>}
            text={transcription ? "The text is below, and in History." : "It is written out on this computer, or by the service you chose under Models."}
          >
            <div className="space-y-6">
              <Wave state={isTranscribing ? "on" : "off"} />
              <div className="flex flex-wrap items-center gap-2">
                {isTranscribing ? (
                  <Btn className="h-10 px-5 text-[14px]" onClick={handleCancel} busy={isCancelling}>Cancel</Btn>
                ) : (
                  <>
                    {!transcription && <Btn kind="main" className="h-10 px-5 text-[14px]" onClick={handleTranscribeFiles}>Write it out</Btn>}
                    <Btn className="h-10 px-5 text-[14px]" onClick={handleClear}>{transcription ? "Another file" : "Remove"}</Btn>
                  </>
                )}
              </div>
            </div>
          </Hero>
          {(many || withSpeakers || Object.keys(fileErrors).length > 0) && (
            <Section>
              {(many || Object.keys(fileErrors).length > 0) && selectedFiles.map((path, index) => (
                <Row
                  key={path}
                  title={<span className="truncate" title={path}>{fileName(path)}</span>}
                  text={<span className={fileErrors[path] ? "text-destructive" : undefined}>{statusOf(path, index)}</span>}
                  below={isTranscribing && progress?.index === index && <Progress percent={progress.fraction * 100} />}
                />
              ))}
              {withSpeakers && !transcription && (
                <Row title="Label the speakers" text="Shows who says what">
                  <Toggle checked={enableSpeakerDetection} onChange={setEnableSpeakerDetection} disabled={isTranscribing} />
                </Row>
              )}
            </Section>
          )}
        </>
      )}

      {transcription && (
        <Section title="Text" text={`${transcription.trim().split(/\s+/).length.toLocaleString()} words, also saved in History`} action={<Btn kind="main" onClick={handleCopy}>{copied ? "Copied" : "Copy"}</Btn>} plain>
          <textarea readOnly aria-label="Text" value={transcription} className="w-full min-h-64 resize-y rounded-xl border border-hairline bg-white px-4 py-3 text-[14px] leading-[22px] text-ink outline-none focus:border-primary" />
        </Section>
      )}
    </Page>
  );
}
