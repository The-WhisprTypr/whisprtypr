import { Check, Copy } from "@/components/icons";
import { Btn, Empty, IconBtn, Keys, Notice, Page, Row, Section } from "@/components/page";
import { ago } from "@/lib/time";
import { getTranscriptionHistory, type TranscriptionHistoryItem } from "@/lib/voice-api";
import { useAppStore } from "@/store";
import { LANGUAGE_NAMES } from "@/types";
import { useEffect, useMemo, useState } from "react";

const wordsIn = (text: string) => (text.trim() ? text.trim().split(/\s+/).length : 0);

/** What dictating saves: about 40 words a minute on the keyboard, 150 by voice. */
function timeSaved(words: number) {
  const minutes = Math.round(words / 40 - words / 150);
  return minutes < 60 ? `${minutes} min` : `${Math.floor(minutes / 60)} h ${minutes % 60} min`;
}

export function OverviewView({ onNavigate }: { onNavigate: (page: string) => void }) {
  const { settings, selectedModel, modelReady, recordingStatus, lastTranscription, errorMessage, pro } = useAppStore();
  const [history, setHistory] = useState<TranscriptionHistoryItem[] | null>(null);
  const [copied, setCopied] = useState<number | null>(null);

  // Also after every dictation, so the page does not show old numbers.
  useEffect(() => {
    getTranscriptionHistory(1000, 0)
      .then((items) => setHistory(items ?? []))
      .catch((error) => {
        console.error("Failed to load the history:", error);
        setHistory([]);
      });
  }, [lastTranscription]);

  const week = useMemo(() => {
    const since = Date.now() - 7 * 24 * 60 * 60 * 1000;
    const recent = (history ?? []).filter((item) => new Date(item.created_at).getTime() > since);
    return { count: recent.length, words: recent.reduce((sum, item) => sum + wordsIn(item.text), 0) };
  }, [history]);

  const hold = settings.hotkeyMode === "push-to-talk";
  const key = hold ? settings.pushToTalkKey : settings.toggleKey;
  const ready = Boolean(selectedModel?.downloaded);
  const notFree = !pro && selectedModel && selectedModel.id !== "tinyasr";

  const status = !ready
    ? "No model yet"
    : recordingStatus === "recording"
      ? "Listening"
      : recordingStatus === "processing"
        ? "Writing"
        : notFree
          ? "Needs another model"
          : modelReady || selectedModel?.isCloud
          ? "Ready"
          : "Getting ready";

  const copy = async (item: TranscriptionHistoryItem) => {
    await navigator.clipboard.writeText(item.text).catch(console.error);
    setCopied(item.id);
    setTimeout(() => setCopied(null), 1500);
  };

  return (
    <Page title="Home">
      {notFree && (
        <Notice action={<Btn onClick={() => onNavigate("models")}>Choose it</Btn>}>
          {selectedModel.name} is part of Pro. The free model TinyASR dictates without a limit.
        </Notice>
      )}

      <section className="rounded-xl border border-hairline bg-white p-6">
        <div className="flex items-start justify-between gap-4">
          {ready ? (
            <h2 className="text-[20px] leading-8 font-semibold tracking-[-0.015em] text-ink flex flex-wrap items-center gap-x-2">
              {hold ? "Hold" : "Press"} <Keys of={key} /> {hold ? "and talk" : "and talk, press again to stop"}
            </h2>
          ) : (
            <h2 className="text-[20px] leading-8 font-semibold tracking-[-0.015em] text-ink">Choose a speech model to start</h2>
          )}
          <span role="status" className="flex items-center gap-1.5 text-[13px] leading-8 text-body-muted shrink-0">
            <span className={`h-2 w-2 rounded-full ${!ready ? "bg-body-muted" : recordingStatus === "recording" ? "bg-primary animate-pulse" : status === "Ready" ? "bg-[#078a54]" : "bg-[#e0a100]"}`} />
            {status}
          </span>
        </div>
        <p className="text-[14px] leading-5 text-body-muted mt-1">
          {ready ? "It works in every app: your words go where the cursor is." : "You download it once. After that it works without the internet."}
        </p>
        {ready ? (
          <textarea
            aria-label="Try it here"
            placeholder="Click here and try it"
            rows={3}
            className="mt-4 w-full resize-none rounded-lg border border-hairline bg-canvas px-3 py-2.5 text-[14px] leading-5 text-ink placeholder:text-body-muted/80 outline-none focus:border-primary focus:ring-2 focus:ring-primary/20"
          />
        ) : (
          <Btn kind="main" className="mt-4 h-9" onClick={() => onNavigate("models")}>Choose a model</Btn>
        )}
        {errorMessage && <div className="mt-3"><Notice kind="error">{errorMessage}</Notice></div>}
      </section>

      <Section title="Your set-up">
        <Row title="Model" text={selectedModel ? `${selectedModel.name}${selectedModel.isCloud ? ", in the cloud" : ", on this computer"}` : "None chosen"}>
          <Btn onClick={() => onNavigate("models")}>Change</Btn>
        </Row>
        <Row title="You speak" text={LANGUAGE_NAMES[settings.language] ?? settings.language}>
          <Btn onClick={() => onNavigate("models")}>Change</Btn>
        </Row>
        <Row title="Microphone" text={settings.inputDeviceName ?? "System default"}>
          <Btn onClick={() => onNavigate("settings")}>Change</Btn>
        </Row>
      </Section>

      {week.count > 0 && (
        <Section title="Last 7 days" plain>
          <dl className="grid grid-cols-3 rounded-xl border border-hairline bg-white divide-x divide-hairline-soft">
            {[["Dictations", week.count.toLocaleString()], ["Words", week.words.toLocaleString()], ["Saved over typing", timeSaved(week.words)]].map(([name, value]) => (
              <div key={name} className="px-4 py-3">
                <dt className="text-[13px] leading-[18px] text-body-muted">{name}</dt>
                <dd className="text-[18px] leading-7 font-semibold tracking-[-0.01em] text-ink">{value}</dd>
              </div>
            ))}
          </dl>
        </Section>
      )}

      {history && (
        <Section title="Recent" action={history.length > 0 ? <Btn kind="quiet" onClick={() => onNavigate("history")}>See all</Btn> : undefined}>
          {history.length === 0 ? (
            <Empty title="Nothing here yet" text="What you dictate is kept here, on your computer, so you can copy it again." />
          ) : (
            history.slice(0, 4).map((item) => (
              <div key={item.id} className="flex items-start gap-3 px-4 py-3">
                <p className="min-w-0 flex-1 text-[14px] leading-5 text-ink line-clamp-2 break-words">{item.text}</p>
                <span className="text-[13px] leading-8 -my-1.5 text-body-muted whitespace-nowrap">{ago(item.created_at)}</span>
                <span className="-my-1.5"><IconBtn label="Copy" onClick={() => copy(item)}>{copied === item.id ? <Check className="h-4 w-4 text-[#078a54]" /> : <Copy className="h-4 w-4" />}</IconBtn></span>
              </div>
            ))
          )}
        </Section>
      )}
    </Page>
  );
}
