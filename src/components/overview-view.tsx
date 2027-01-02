import { ArrowRight, Check, Copy, Cpu, Globe, Mic, Star } from "@/components/icons";
import { Btn, IconBtn, Notice, Section } from "@/components/page";
import { cn, openUrl } from "@/lib/utils";
import { clock, dayOf, parse } from "@/lib/time";
import { getTranscriptionHistory, type TranscriptionHistoryItem } from "@/lib/voice-api";
import { REPO_URL } from "@/lib/usage-api";
import { useAppStore } from "@/store";
import { LANGUAGE_NAMES } from "@/types";
import { useEffect, useMemo, useState, type ElementType } from "react";

const DAY = 86400000;
const wordsIn = (text: string) => (text.trim() ? text.trim().split(/\s+/).length : 0);

/** What dictating saves: about 40 words a minute on the keyboard, 150 by voice. */
function timeSaved(words: number) {
  const minutes = Math.round(words / 40 - words / 150);
  return minutes < 60 ? `${minutes} min` : `${Math.floor(minutes / 60)} h ${minutes % 60} min`;
}

function greeting() {
  const hour = new Date().getHours();
  return hour >= 5 && hour < 12 ? "Good morning" : hour >= 12 && hour < 18 ? "Good afternoon" : "Good evening";
}

/** Only people who came back and use it are asked for a star: 25 dictations on three days. */
function isRegular(history: TranscriptionHistoryItem[]) {
  return history.length >= 25 && new Set(history.map((item) => parse(item.created_at).toDateString())).size >= 3;
}

/** The last seven days, today last, and how many days in a row there was a dictation. */
function summary(history: TranscriptionHistoryItem[]) {
  const perDay = new Map<string, number>();
  for (const item of history) {
    const day = parse(item.created_at).toDateString();
    perDay.set(day, (perDay.get(day) ?? 0) + wordsIn(item.text));
  }
  const noon = new Date().setHours(12, 0, 0, 0);
  const back = (days: number) => new Date(noon - days * DAY);
  const days = Array.from({ length: 7 }, (_, i) => {
    const date = back(6 - i);
    return { date, words: perDay.get(date.toDateString()) ?? 0 };
  });
  // A day that has only begun does not end the row.
  let row = 0;
  for (let i = perDay.has(back(0).toDateString()) ? 0 : 1; perDay.has(back(i).toDateString()); i++) row++;
  return { days, row, words: days.reduce((sum, day) => sum + day.words, 0) };
}

export function OverviewView({ onNavigate }: { onNavigate: (page: string) => void }) {
  const { settings, updateSettings, selectedModel, modelReady, recordingStatus, lastTranscription, errorMessage, pro } = useAppStore();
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

  const week = useMemo(() => summary(history ?? []), [history]);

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

  // Once somebody dictates in their own apps, the practice field is only in the way.
  const isNew = history !== null && history.length < 3;
  const ideas = [
    { done: settings.customVocabulary.length > 1, to: "vocabulary", title: "Teach it a name", text: "For names and brands it keeps writing wrong" },
    { done: settings.snippets.length > 0, to: "vocabulary", title: "Save a snippet", text: "Say two words and your whole signature is typed" },
    { done: settings.aiFormattingEnabled, to: "ai-formatting", title: "Let AI tidy your sentences", text: "On this computer, without a key" },
  ].filter((idea) => !idea.done);

  return (
    <div className="h-full overflow-y-auto bg-canvas" data-page="">
      <div className="mx-auto w-full max-w-[760px] px-6 pt-7 pb-14 space-y-8">
        <header>
          <h1 className="text-[22px] leading-7 font-semibold tracking-[-0.02em] text-ink">{greeting()}</h1>
        </header>

        {notFree && (
          <Notice action={<Btn onClick={() => onNavigate("models")}>Choose it</Btn>}>
            {selectedModel.name} is part of Pro. The free model TinyASR dictates without a limit.
          </Notice>
        )}

        <section className="rounded-2xl border border-hairline bg-canvas-soft">
          <div className="p-6">
            <span role="status" className="inline-flex items-center gap-1.5 h-7 rounded-full border border-hairline bg-white px-2.5 text-[13px] font-medium text-ink">
              <span className={cn("h-2 w-2 rounded-full", !ready ? "bg-body-muted" : status === "Ready" ? "bg-[#078a54]" : status === "Listening" ? "bg-primary animate-pulse" : "bg-[#e0a100]")} />
              {status}
            </span>
            {ready ? (
              <h2 className="mt-5 flex flex-wrap items-center gap-x-3 gap-y-2 text-[30px] leading-10 font-semibold tracking-[-0.03em] text-ink">
                {hold ? "Hold" : "Press"}
                <span className="inline-flex items-center gap-1.5" role="img" aria-label={key}>
                  {key.split("+").map((name) => (
                    <kbd key={name} className="rounded-[10px] bg-white px-3 py-1 font-sans text-[19px] leading-7 font-semibold tracking-normal text-ink border border-hairline shadow-[0_3px_0_#e3dacb]">{name}</kbd>
                  ))}
                </span>
                and talk
              </h2>
            ) : (
              <h2 className="mt-5 text-[30px] leading-10 font-semibold tracking-[-0.03em] text-ink">Choose a speech model</h2>
            )}
            <p className="mt-2 text-[15px] leading-6 text-body">
              {!ready ? "You download it once. After that it works offline." : hold ? "Let go, and your words are where the cursor is." : "Press again, and your words are where the cursor is."}
            </p>
            {ready && isNew && (
              <textarea
                aria-label="Try it here"
                placeholder="Click here and try it"
                rows={2}
                className="mt-5 block w-full resize-none rounded-xl border border-hairline bg-white px-4 py-3 text-[15px] leading-[22px] text-ink placeholder:text-body-muted outline-none focus:border-primary focus:ring-2 focus:ring-primary/20"
              />
            )}
            <Wave state={recordingStatus === "recording" ? "on" : recordingStatus === "processing" ? "busy" : "off"} />
            <div className="flex flex-wrap gap-2">
              {ready ? (
                <>
                  <Setting icon={Cpu} name="Model" value={selectedModel?.name ?? ""} onClick={() => onNavigate("models")} />
                  <Setting icon={Globe} name="Language" value={LANGUAGE_NAMES[settings.language] ?? settings.language} onClick={() => onNavigate("models")} />
                  <Setting icon={Mic} name="Microphone" value={settings.inputDeviceName ?? "Default microphone"} onClick={() => onNavigate("settings")} />
                </>
              ) : (
                <button onClick={() => onNavigate("models")} className="h-10 rounded-lg bg-primary px-5 text-[14px] font-medium text-white cursor-pointer outline-none focus-visible:ring-2 focus-visible:ring-ink">See the models</button>
              )}
            </div>
          </div>
        </section>
        {errorMessage && <Notice kind="error">{errorMessage}</Notice>}

        {settings.usageStats === "ask" ? (
          <Notice
            action={
              <>
                <Btn kind="quiet" onClick={() => updateSettings({ usageStats: "off" })}>No</Btn>
                <Btn onClick={() => updateSettings({ usageStats: "on" })}>Yes, share</Btn>
              </>
            }
          >
            May we count anonymously how the app is used? Never your voice, your texts or your name.{" "}
            <button onClick={() => onNavigate("advanced")} className="underline underline-offset-2 cursor-pointer hover:text-[#b83800]">See what is sent</button>
          </Notice>
        ) : (
          !settings.starAsked && history && isRegular(history) && (
            <Notice
              action={
                <>
                  <Btn kind="quiet" onClick={() => updateSettings({ starAsked: true })}>No, thanks</Btn>
                  <Btn
                    onClick={() => {
                      updateSettings({ starAsked: true });
                      void openUrl(REPO_URL);
                    }}
                  >
                    <Star className="h-3.5 w-3.5 text-[#e0a100]" />Star on GitHub
                  </Btn>
                </>
              }
            >
              You use Whisprtypr a lot. If you like it, a star on GitHub helps others find it.
            </Notice>
          )
        )}

        {week.words > 0 && (
          <Section title="Your week" plain>
            <div className="grid grid-cols-[1fr_1.15fr] items-end gap-8 rounded-xl border border-hairline bg-white p-5">
              <div>
                <p className="text-[36px] leading-10 font-semibold tracking-[-0.035em] text-ink">{week.words.toLocaleString()}</p>
                <p className="text-[14px] leading-5 text-body-muted">{week.words === 1 ? "word" : "words"} by voice</p>
                <p className="mt-4 text-[14px] leading-5 text-ink">
                  {timeSaved(week.words)} saved over typing
                  {week.row > 1 && <><br />{week.row} days in a row</>}
                </p>
              </div>
              <Bars days={week.days} />
            </div>
          </Section>
        )}

        {history && history.length > 0 && (
          <Section title="What you said last" action={<Btn kind="quiet" onClick={() => onNavigate("history")}>See all</Btn>}>
            {history.slice(0, 5).map((item) => {
              const day = dayOf(item.created_at);
              return (
                <div key={item.id} className="flex items-start gap-4 px-4 py-3">
                  <span className="w-[76px] shrink-0 text-[13px] leading-5 text-body-muted">{day === "Today" ? clock(item.created_at) : day === "Yesterday" ? day : parse(item.created_at).toLocaleDateString(undefined, { day: "numeric", month: "short" })}</span>
                  <p className="min-w-0 flex-1 text-[14px] leading-5 text-ink line-clamp-2 break-words">{item.text}</p>
                  <span className="-my-1.5"><IconBtn label="Copy" onClick={() => copy(item)}>{copied === item.id ? <Check className="h-4 w-4 text-[#078a54]" /> : <Copy className="h-4 w-4" />}</IconBtn></span>
                </div>
              );
            })}
          </Section>
        )}

        {ready && history && ideas.length > 0 && (
          <Section title="Make it yours">
            {ideas.map((idea) => (
              <button key={idea.title} onClick={() => onNavigate(idea.to)} className="group flex w-full items-center justify-between gap-4 px-4 py-3 text-left cursor-pointer outline-none hover:bg-canvas-soft/50 focus-visible:bg-canvas-soft">
                <span>
                  <span className="block text-[14px] leading-5 font-medium text-ink">{idea.title}</span>
                  <span className="block text-[13px] leading-[18px] text-body-muted mt-0.5">{idea.text}</span>
                </span>
                <ArrowRight className="h-4 w-4 shrink-0 text-body-muted group-hover:text-primary" />
              </button>
            ))}
          </Section>
        )}
      </div>
    </div>
  );
}

/** What is set now. Opens the page where it can be changed. */
function Setting({ icon: Icon, name, value, onClick }: { icon: ElementType; name: string; value: string; onClick: () => void }) {
  return (
    <button onClick={onClick} aria-label={`${name}: ${value}. Change`} title={`Change: ${name.toLowerCase()}`} className="inline-flex h-9 max-w-60 items-center gap-2 rounded-lg border border-hairline bg-white px-3 text-[13px] font-medium text-ink cursor-pointer outline-none hover:bg-canvas focus-visible:ring-2 focus-visible:ring-primary">
      <Icon className="h-4 w-4 shrink-0 text-body-muted" />
      <span className="truncate">{value}</span>
    </button>
  );
}

const BARS = 72;
/** A voice at rest. It moves while the microphone is on. */
function Wave({ state }: { state: "off" | "on" | "busy" }) {
  return (
    <div aria-hidden="true" className="my-6 flex h-20 items-center justify-between">
      {Array.from({ length: BARS }, (_, i) => {
        const size = Math.abs(Math.sin(i * 0.41) * Math.sin(i * 0.13 + 0.6)) * 0.8 + Math.abs(Math.sin(i * 2.3)) * 0.2;
        return <span key={i} className={cn("w-[3px] rounded-full transition-colors duration-300", state === "on" ? "home-wave bg-primary" : state === "busy" ? "bg-[#ffb694]" : "bg-[#d9cfc0]")} style={{ height: `${8 + size * 92}%`, animationDelay: `${-((i * 137) % 900)}ms` }} />;
      })}
    </div>
  );
}

function Bars({ days }: { days: { date: Date; words: number }[] }) {
  const most = Math.max(...days.map((day) => day.words));
  return (
    <ol className="flex h-32 items-end gap-2" aria-label="Words on each day">
      {days.map(({ date, words }, i) => {
        const name = date.toLocaleDateString(undefined, { weekday: "long" });
        return (
          <li key={name} className="group flex h-full flex-1 flex-col justify-end text-center" aria-label={`${name}: ${words} words`}>
            <span aria-hidden="true" className={cn("text-[12px] leading-4 text-ink tabular-nums", words === most ? "" : "opacity-0 group-hover:opacity-100")}>{words.toLocaleString()}</span>
            <span aria-hidden="true" className={cn("mt-1 block rounded-t-[4px]", words === 0 ? "bg-hairline" : i === 6 ? "bg-primary" : "bg-[#ffb694]")} style={{ height: words === 0 ? 2 : `${Math.max(4, (words / most) * 68)}%` }} />
            <span aria-hidden="true" className={cn("mt-1.5 text-[12px] leading-4", i === 6 ? "font-medium text-ink" : "text-body-muted")}>{date.toLocaleDateString(undefined, { weekday: "short" })}</span>
          </li>
        );
      })}
    </ol>
  );
}
