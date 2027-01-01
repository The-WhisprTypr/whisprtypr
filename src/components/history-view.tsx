import { Check, Copy, Search, Trash2, X } from "@/components/icons";
import { Confirm } from "@/components/confirm";
import { Btn, Empty, field, Hero, IconBtn, Notice, Page, Section } from "@/components/page";
import { useToast } from "@/hooks/use-toast";
import { downloadFile, exportAppData } from "@/lib/data-management";
import { errorText } from "@/lib/errors";
import { clock, dayOf } from "@/lib/time";
import { cn } from "@/lib/utils";
import {
  clearTranscriptionHistory,
  deleteTranscriptionItem,
  getTranscriptionHistory,
  getTranscriptionHistoryCount,
  reportError,
  type TranscriptionHistoryItem,
} from "@/lib/voice-api";
import { useAppStore } from "@/store";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";

const STEP = 50;

function duration(ms: number) {
  const seconds = Math.round(ms / 1000);
  return seconds < 60 ? `${seconds} s` : `${Math.floor(seconds / 60)} min ${seconds % 60} s`;
}

export function HistoryView() {
  const models = useAppStore((s) => s.availableModels);
  const lastTranscription = useAppStore((s) => s.lastTranscription);
  const { success: toastSuccess } = useToast();
  const [items, setItems] = useState<TranscriptionHistoryItem[]>([]);
  const [total, setTotal] = useState(0);
  const [loaded, setLoaded] = useState(false);
  const [busy, setBusy] = useState<"more" | "export" | "clear" | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [typed, setTyped] = useState("");
  const [search, setSearch] = useState("");
  const [copied, setCopied] = useState<number | null>(null);
  /** Only the newest request counts: an older search may answer later. */
  const request = useRef(0);

  const failed = useCallback((message: string, cause: unknown, action: string) => {
    console.error(message, cause);
    setError(message);
    reportError("database", errorText(cause), "error", { userAction: action }).catch(console.error);
  }, []);

  useEffect(() => {
    const timer = window.setTimeout(() => setSearch(typed.trim()), 250);
    return () => window.clearTimeout(timer);
  }, [typed]);

  const load = useCallback(
    async (offset: number) => {
      const mine = ++request.current;
      try {
        const [next, count] = await Promise.all([
          getTranscriptionHistory(STEP, offset, search || undefined),
          getTranscriptionHistoryCount(search || undefined),
        ]);
        if (mine !== request.current) return;
        setItems((known) => (offset === 0 ? next : [...known, ...next.filter((n) => !known.some((k) => k.id === n.id))]));
        setTotal(count);
        setError(null);
      } catch (cause) {
        if (mine === request.current) failed("The history could not be loaded.", cause, "Load transcription history");
      } finally {
        if (mine === request.current) setLoaded(true);
      }
    },
    [search, failed],
  );

  useEffect(() => {
    void load(0);
  }, [load, lastTranscription]);

  const days = useMemo(() => {
    const groups: { day: string; items: TranscriptionHistoryItem[] }[] = [];
    for (const item of items) {
      const day = dayOf(item.created_at);
      const last = groups[groups.length - 1];
      if (last?.day === day) last.items.push(item);
      else groups.push({ day, items: [item] });
    }
    return groups;
  }, [items]);

  const madeBy = (id: string) => {
    if (id.startsWith("translation:")) return `Translated ${id.slice(12).replace("->", " to ").toUpperCase().replace(" TO ", " to ")}`;
    return models.find((m) => m.id === id)?.name ?? id.split(":").pop() ?? id;
  };

  const copy = async (item: TranscriptionHistoryItem) => {
    try {
      await navigator.clipboard.writeText(item.text);
      setCopied(item.id);
      setTimeout(() => setCopied((id) => (id === item.id ? null : id)), 1500);
    } catch (cause) {
      failed("The text could not be copied.", cause, "Copy transcription history item");
    }
  };

  const remove = async (id: number) => {
    try {
      await deleteTranscriptionItem(id);
      setItems((known) => known.filter((item) => item.id !== id));
      setTotal((count) => count - 1);
    } catch (cause) {
      failed("The text could not be deleted.", cause, "Delete transcription history item");
    }
  };

  const exportAll = async () => {
    setBusy("export");
    try {
      const saved = await downloadFile(await exportAppData(), `Whisprtypr-history-${new Date().toISOString().slice(0, 10)}.json`);
      if (saved) toastSuccess("History exported");
    } catch (cause) {
      failed("The history could not be exported.", cause, "Export history");
    } finally {
      setBusy(null);
    }
  };

  const clear = async () => {
    setBusy("clear");
    try {
      await clearTranscriptionHistory();
      setItems([]);
      setTotal(0);
      setTyped("");
    } catch (cause) {
      failed("The history could not be cleared.", cause, "Clear transcription history");
    } finally {
      setBusy(null);
    }
  };

  const nothingAtAll = loaded && total === 0 && !search;

  return (
    <Page title="History">
      {error && <Notice kind="error" action={items.length === 0 && <Btn onClick={() => load(0)}>Try again</Btn>}>{error}</Notice>}

      {loaded && !nothingAtAll && (
        <Hero
          pill="Kept on this computer only"
          dot="good"
          title={`${total.toLocaleString()} ${search ? (total === 1 ? "match" : "matches") : total === 1 ? "text" : "texts"}`}
          text="Everything you said. Find it, and copy it again."
          side={
            <>
              <Btn onClick={exportAll} busy={busy === "export"}>Export</Btn>
              <Confirm title="Delete the whole history?" text={`All ${total.toLocaleString()} texts are deleted from this computer. This cannot be undone.`} yes="Delete all" onYes={clear}>
                <Btn kind="danger" busy={busy === "clear"} disabled={Boolean(search)} title={search ? "Clear the search first" : undefined}>Delete all</Btn>
              </Confirm>
            </>
          }
        >
          <div className="relative">
            <Search className="pointer-events-none absolute left-4 top-3.5 h-4 w-4 text-body-muted" />
            <input value={typed} onChange={(e) => setTyped(e.target.value)} placeholder="Search your texts" aria-label="Search your texts" className={cn(field, "h-11 rounded-xl pl-11 pr-11 text-[15px]")} />
            {typed && <span className="absolute right-1.5 top-1.5"><IconBtn label="Clear the search" onClick={() => setTyped("")}><X className="h-4 w-4" /></IconBtn></span>}
          </div>
        </Hero>
      )}

      {loaded && !error && items.length === 0 && (
        <Section>
          {search ? (
            <Empty title="No match" text={`Nothing contains "${search}".`} action={<Btn onClick={() => setTyped("")}>Clear the search</Btn>} />
          ) : (
            <Empty title="Nothing here yet" text="Everything you dictate is listed here, so you can copy it again." />
          )}
        </Section>
      )}

      {days.map(({ day, items: texts }) => (
        <Section key={day} title={day}>
          {texts.map((item) => (
            <article key={item.id} className="flex items-start gap-3 px-4 py-3">
              <div className="min-w-0 flex-1">
                <p className="text-[14px] leading-[21px] text-ink whitespace-pre-wrap break-words select-text">{item.text}</p>
                <p className="text-[12px] leading-4 text-body-muted mt-1.5">
                  {[clock(item.created_at), item.duration_ms > 0 && duration(item.duration_ms), madeBy(item.model_id)].filter(Boolean).join(", ")}
                </p>
              </div>
              <div className="flex shrink-0 -my-1">
                <IconBtn label="Copy" onClick={() => copy(item)}>{copied === item.id ? <Check className="h-4 w-4 text-[#078a54]" /> : <Copy className="h-4 w-4" />}</IconBtn>
                <IconBtn label="Delete" danger onClick={() => remove(item.id)}><Trash2 className="h-4 w-4" /></IconBtn>
              </div>
            </article>
          ))}
        </Section>
      ))}

      {items.length < total && (
        <div className="flex flex-col items-center gap-2">
          <Btn
            busy={busy === "more"}
            onClick={async () => {
              setBusy("more");
              await load(items.length);
              setBusy(null);
            }}
          >
            Show more
          </Btn>
          <p className="text-[12px] text-body-muted">{items.length.toLocaleString()} of {total.toLocaleString()}</p>
        </div>
      )}
    </Page>
  );
}
