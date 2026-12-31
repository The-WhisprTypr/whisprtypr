import {
    AlertCircle,
    Circle,
    FileAudio,
    Globe,
    Headphones,
    Loader2,
    Sparkles,
    Upload,
} from "@/components/icons";
import { Textarea } from "@/components/ui/textarea";
import {
  addTranscription,
  cancelTranscription,
  onTranscriptionProgress,
  postProcessText,
  reportError,
  transcribeFilesBatch,
  transcribeUrl,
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

interface TranscribeViewProps {
  onClose: () => void;
}

type InputMode = "file" | "url";

export function TranscribeView(_props: TranscribeViewProps) {
  const { settings } = useAppStore();
  const [inputMode, setInputMode] = useState<InputMode>("file");
  const [selectedFiles, setSelectedFiles] = useState<string[]>([]);
  const [isSelectingFile, setIsSelectingFile] = useState(false);
  const [isTranscribing, setIsTranscribing] = useState(false);
  const [transcription, setTranscription] = useState<string>("");
  const [error, setError] = useState<string | null>(null);
  const [warning, setWarning] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const [urlInput, setUrlInput] = useState("");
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
      setInputMode("file");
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
      const results = await transcribeFilesBatch(selectedFiles);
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

  const handleTranscribeUrl = async () => {
    if (!urlInput.trim() || isTranscribing) return;

    cancelledRef.current = false;
    setIsTranscribing(true);
    setError(null);
    setWarning(null);
    setTranscription("");

    try {
      const text = await tidy(await transcribeUrl(urlInput.trim(), enableSpeakerDetection));
      setTranscription(text);
      if (text.trim()) await saveToHistory(text);
      else setWarning("No speech found.");
    } catch (err) {
      if (cancelledRef.current) {
        setWarning("Cancelled.");
        return;
      }
      console.error("URL transcription failed:", err);
      setError(errorText(err));
      // The address may be private, so it stays out of the report.
      await reportError("transcription", errorText(err).split(urlInput.trim()).join("[url]"), "error", {
        userAction: "Transcribe URL",
      }).catch(console.error);
    } finally {
      setIsTranscribing(false);
      setIsCancelling(false);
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
    setUrlInput("");
  };

  return (
    <div className="flex h-full flex-col overflow-hidden bg-canvas">
      {/* ─── HEADER ─── */}
      <div className="shrink-0 border-b border-hairline">
        <div className="@container max-w-[1280px] mx-auto w-full px-4 sm:px-6 xl:px-10 py-3 sm:py-4">
          <p className="eyebrow-uppercase text-ink-mid">Transcribe</p>
          <h1
            className="display-sm text-ink mt-1"
          >
            From audio file or URL to <span className="text-primary">text</span>.
          </h1>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto">
        <div className="@container max-w-[1280px] mx-auto w-full px-4 sm:px-6 xl:px-10 py-4 xl:py-5 space-y-4 xl:space-y-5">

          {error && (
            <div className="p-3 rounded-md border border-destructive/30 bg-destructive/5 flex items-center gap-2.5 text-destructive">
              <AlertCircle className="h-4 w-4 shrink-0" />
              <span className="body-sm">{error}</span>
            </div>
          )}

          {warning && (
            <div
              className="p-3 rounded-md border flex items-center gap-2.5"
              style={{
                borderColor: 'rgba(255,79,0,0.3)',
                background: 'rgba(255,79,0,0.06)',
                color: '#ff4f00',
              }}
            >
              <AlertCircle className="h-4 w-4 shrink-0" />
              <span className="body-sm">{warning}</span>
            </div>
          )}

          {/* ─── HERO STATUS BAND ─── */}
          <section className="hero-band-dark">
            <div className="grid grid-cols-1 @xl:grid-cols-[1.4fr_1fr] gap-4 @xl:gap-6 p-4 sm:p-5 @xl:p-6 items-start @xl:items-center">
              <div className="min-w-0">
                <p className="eyebrow-uppercase text-primary mb-2">
                  <span className="inline-flex items-center gap-2">
                    <Circle className="h-1.5 w-1.5 fill-primary text-primary" />
                    Audio import & transcription
                  </span>
                </p>
                <h2
                  className="display-md text-on-dark"
                >
                  Drop in files, paste a URL. Get <span className="text-primary">words</span>.
                </h2>
                <p className="body-sm text-on-dark-soft mt-2 max-w-xl">
                  Drag and drop audio files, batch-upload recordings, or paste a YouTube or direct audio link. Whisprtypr turns them into clean, copyable text.
                </p>
              </div>

              <div className="product-ui-card-dark w-full">
                <div className="flex items-center gap-2.5 mb-3">
                  <div className="icon-plate-dark">
                    <Headphones className="h-3.5 w-3.5 text-on-dark" />
                  </div>
                  <div className="min-w-0">
                    <p className="caption-strong text-on-dark">Supported formats</p>
                    <p className="caption text-on-dark-soft mt-0.5">Common audio & video types + URLs</p>
                  </div>
                </div>
                <div className="flex flex-wrap gap-1">
                  {["WAV", "MP3", "M4A", "AAC", "OGG", "OPUS", "FLAC", "WEBM", "MKV", "MP4", "MOV"].map((format) => (
                    <span
                      key={format}
                      className="caption-strong px-2 py-0.5 rounded-md"
                      style={{ background: '#14100e', color: '#c5c0b1', border: '1px solid #36342e' }}
                    >
                      {format}
                    </span>
                  ))}
                </div>
              </div>
            </div>
          </section>

          {/* ─── INPUT MODE TOGGLE ─── */}
          <div className="flex items-center gap-2">
            <button
              onClick={() => { setInputMode("file"); setError(null); setWarning(null); }}
              className={`paper-button-outline size-sm cursor-pointer ${inputMode === "file" ? "border-ink text-ink" : "border-hairline text-body-muted"}`}
            >
              <Upload className="h-3.5 w-3.5" />
              Files
            </button>
            <button
              onClick={() => { setInputMode("url"); setError(null); setWarning(null); }}
              className={`paper-button-outline size-sm cursor-pointer ${inputMode === "url" ? "border-ink text-ink" : "border-hairline text-body-muted"}`}
            >
              <Globe className="h-3.5 w-3.5" />
              URL / YouTube
            </button>
          </div>

          {/* ─── FILE INPUT ─── */}
          {inputMode === "file" && !selectedFiles.length ? (
            <section
              className={`card-feature-cream cursor-pointer group transition-all hover:border-ink ${isDragOver ? "border-primary bg-primary/5" : ""}`}
              onClick={handleSelectFiles}
            >
              <div className="flex flex-col items-center justify-center text-center py-7 sm:py-9 px-5">
                <div className="icon-plate-orange mb-4 group-hover:scale-105 transition-transform">
                  <Upload className="h-4 w-4" />
                </div>
                <p className="eyebrow-uppercase text-ink-mid mb-2">Step 1</p>
                <h3
                  className="display-md text-ink"
                >
                  Drop files or browse
                </h3>
                <p className="body-sm text-body-muted mt-2 max-w-md">
                  Drag and drop audio files here, or click to browse. You can select multiple files for batch transcription.
                </p>
                <button
                  className="paper-button-primary mt-4 cursor-pointer disabled:cursor-not-allowed disabled:opacity-50"
                  disabled={isSelectingFile}
                  onClick={(e) => { e.stopPropagation(); handleSelectFiles(); }}
                >
                  {isSelectingFile ? <Loader2 className="h-3.5 w-3.5 animate-spin" /> : null}
                  {isSelectingFile ? "Opening..." : "Browse files"}
                </button>
              </div>
            </section>
          ) : inputMode === "file" && selectedFiles.length > 0 ? (
            <section className="card-feature-cream">
              <div className="flex items-center gap-2.5 mb-3">
                <div className="icon-plate">
                  <FileAudio className="h-3.5 w-3.5" />
                </div>
                <div className="min-w-0">
                  <p className="eyebrow-uppercase text-ink-mid">Step 2</p>
                  <h3
                    className="title-md text-ink mt-0.5"
                  >
                    Ready to transcribe {selectedFiles.length > 1 ? `${selectedFiles.length} files` : "file"}
                  </h3>
                </div>
              </div>

              <div className="space-y-2 mb-3">
                {selectedFiles.map((path, idx) => {
                  const name = fileName(path);
                  const failure = fileErrors[path];
                  const current = isTranscribing && progress?.index === idx;
                  const status = failure
                    ? failure
                    : current
                      ? progress.fraction > 0
                        ? `Transcribing · ${Math.round(progress.fraction * 100)}%`
                        : "Transcribing..."
                      : isTranscribing
                        ? idx < (progress?.index ?? 0)
                          ? "Done"
                          : "Waiting"
                        : transcription
                          ? "Done"
                          : "Ready to transcribe";
                  return (
                  <div
                    key={path}
                    className="flex items-center gap-2.5 sm:gap-3 p-3 rounded-md border border-hairline"
                    style={{ background: '#fffefb' }}
                  >
                    <div className="icon-plate shrink-0">
                      <FileAudio className="h-3.5 w-3.5" />
                    </div>
                    <div className="min-w-0 flex-1">
                      <p
                        className="body-sm-strong text-ink truncate"
                        title={name}
                      >
                        {name}
                      </p>
                      <p className={`caption mt-0.5 ${failure ? "text-destructive" : "text-body-muted"}`}>
                        {status}
                      </p>
                    </div>
                    {current && <Loader2 className="h-3.5 w-3.5 animate-spin text-primary shrink-0" />}
                  </div>
                  );
                })}
              </div>

              <div className="flex items-center gap-2 flex-wrap">
                <button
                  onClick={handleTranscribeFiles}
                  disabled={isTranscribing}
                  className="paper-button-primary w-full sm:w-auto"
                >
                  {isTranscribing ? <Loader2 className="h-3.5 w-3.5 animate-spin" /> : null}
                  {isTranscribing ? "Transcribing..." : `Transcribe ${selectedFiles.length > 1 ? `${selectedFiles.length} files` : "file"}`}
                </button>
                {isTranscribing && (
                  <button
                    onClick={handleCancel}
                    disabled={isCancelling}
                    className="paper-button-outline size-md cursor-pointer disabled:cursor-not-allowed disabled:opacity-50"
                  >
                    {isCancelling ? "Cancelling..." : "Cancel"}
                  </button>
                )}
                <button
                  onClick={handleClear}
                  disabled={isTranscribing}
                  className="paper-button-outline size-md cursor-pointer disabled:cursor-not-allowed disabled:opacity-50"
                >
                  Clear
                </button>
              </div>
            </section>
          ) : null}

          {/* ─── URL INPUT ─── */}
          {inputMode === "url" && (
            <section className="card-feature-cream">
              <div className="flex items-center gap-2.5 mb-3">
                <div className="icon-plate">
                  <Globe className="h-3.5 w-3.5" />
                </div>
                <div className="min-w-0">
                  <p className="eyebrow-uppercase text-ink-mid">Step 1</p>
                  <h3
                    className="title-md text-ink mt-0.5"
                  >
                    Paste an audio or YouTube URL
                  </h3>
                </div>
              </div>

              <div className="flex flex-col sm:flex-row gap-2 mb-3">
                <input
                  type="text"
                  value={urlInput}
                  onChange={(e) => setUrlInput(e.target.value)}
                  onKeyDown={(e) => { if (e.key === "Enter") handleTranscribeUrl(); }}
                  placeholder="https://www.youtube.com/watch?v=... or direct audio link"
                  className="paper-input flex-1"
                  disabled={isTranscribing}
                />
                <button
                  onClick={handleTranscribeUrl}
                  disabled={isTranscribing || !urlInput.trim()}
                  className="paper-button-primary w-full sm:w-auto whitespace-nowrap"
                >
                  {isTranscribing ? <Loader2 className="h-3.5 w-3.5 animate-spin" /> : null}
                  {isTranscribing ? "Transcribing..." : "Transcribe URL"}
                </button>
                {isTranscribing && (
                  <button
                    onClick={handleCancel}
                    disabled={isCancelling}
                    className="paper-button-outline size-md cursor-pointer disabled:cursor-not-allowed disabled:opacity-50"
                  >
                    {isCancelling ? "Cancelling..." : "Cancel"}
                  </button>
                )}
              </div>

              <p className="caption text-body-muted">
                Paste a YouTube link or the address of an audio or video file. The first YouTube link
                also downloads the yt-dlp helper, which can take a minute.
              </p>
            </section>
          )}

          {/* ─── OPTIONS ─── */}
          {inputMode === "url" && <section className="paper-card">
            <div className="flex items-center gap-3">
              <label className="flex items-center gap-2 cursor-pointer select-none">
                <input
                  type="checkbox"
                  checked={enableSpeakerDetection}
                  onChange={(e) => setEnableSpeakerDetection(e.target.checked)}
                  disabled={isTranscribing || !settings.selectedModelId.startsWith("cloud:deepgram")}
                  className="h-4 w-4 rounded border-hairline accent-primary"
                />
                <Sparkles className="h-4 w-4 text-ink-mid" />
                <span className="body-sm text-ink">Enable speaker detection</span>
              </label>
              <span className="caption text-body-muted">
                {settings.selectedModelId.startsWith("cloud:deepgram")
                  ? "Labels who is speaking. For links only."
                  : "Only works with Deepgram. Select a Deepgram model first."}
              </span>
            </div>
          </section>}

          {/* ─── TRANSCRIPTION RESULT ─── */}
          {transcription && (
            <section className="paper-card">
              <div className="flex items-center justify-between gap-2 mb-3 flex-wrap">
                <div className="min-w-0 flex-1">
                  <p className="eyebrow-uppercase text-ink-mid mb-1">Result</p>
                  <h3
                    className="title-md text-ink"
                  >
                    Transcription
                  </h3>
                </div>
                <button
                  onClick={handleCopy}
                  className="paper-button-outline size-md shrink-0 cursor-pointer"
                  style={{ borderColor: copied ? '#ff4f00' : '#201515', color: copied ? '#ff4f00' : '#201515' }}
                >
                  {copied ? "Copied" : "Copy text"}
                </button>
              </div>

              <Textarea
                readOnly
                value={transcription}
                className="paper-input min-h-[140px] sm:min-h-[180px] resize-none leading-relaxed"
                style={{
                  fontSize: 'var(--type-body-sm)',
                  letterSpacing: '-0.005em',
                  borderRadius: '8px',
                }}
              />

              <div className="flex items-center gap-1.5 mt-3 flex-wrap">
                <span className="inline-flex items-center gap-1 caption px-2 py-0.5 rounded-md bg-canvas-soft text-body">
                  {transcription.trim().split(/\s+/).length} words
                </span>
                <span className="inline-flex items-center gap-1 caption px-2 py-0.5 rounded-md bg-canvas-soft text-body">
                  {transcription.length} characters
                </span>
              </div>
            </section>
          )}
        </div>
      </div>
    </div>
  );
}
