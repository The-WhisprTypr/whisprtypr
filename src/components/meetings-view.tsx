import { Confirm } from "@/components/confirm";
import { ArrowLeft, Headphones, Search, Trash2, X } from "@/components/icons";
import { Markdown } from "@/components/markdown";
import { Btn, Empty, field, IconBtn, Notice, Page, ProTag, Section, Tabs } from "@/components/page";
import { useToast } from "@/hooks/use-toast";
import { downloadFile } from "@/lib/data-management";
import { errorText } from "@/lib/errors";
import {
  askMeeting, asMarkdown, deleteMeeting, getMeeting, getMeetings, getRunningMeeting, onMeetingNews, plainTitle, readQuestions,
  startMeeting, stopMeeting, summarizeMeeting, timer, turns, updateMeeting,
  type Meeting, type MeetingLine, type Question, type RunningMeeting, type Who,
} from "@/lib/meeting-api";
import { clock, dayOf } from "@/lib/time";
import { cn } from "@/lib/utils";
import { useAppStore } from "@/store";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";

type Go = (page: string) => void;

/** A connected AI that can read a whole meeting. The built-in one is too small for that. */
function useReader(): boolean {
  return useAppStore((s) => s.aiFormattingProviders).some((p) => p.configured && p.id !== "builtin");
}

export function MeetingsView({ onNavigate }: { onNavigate: Go }) {
  const [open, setOpen] = useState<number | null>(null);
  const [running, setRunning] = useState<RunningMeeting | null>(null);
  const [ready, setReady] = useState(false);

  // Whoever comes back to this page during a meeting wants to see the meeting.
  useEffect(() => {
    getRunningMeeting()
      .then((found) => {
        setRunning(found);
        if (found) setOpen(found.id);
      })
      .catch(console.error)
      .finally(() => setReady(true));
  }, []);

  if (!ready) return null;
  if (open !== null) {
    return (
      <MeetingPage
        key={open}
        id={open}
        running={running?.id === open ? running : null}
        onEnded={() => setRunning(null)}
        onBack={() => setOpen(null)}
        onNavigate={onNavigate}
      />
    );
  }
  return <MeetingList running={running} onOpen={setOpen} onStarted={(started) => { setRunning(started); setOpen(started.id); }} onNavigate={onNavigate} />;
}

function MeetingList({ running, onOpen, onStarted, onNavigate }: { running: RunningMeeting | null; onOpen: (id: number) => void; onStarted: (meeting: RunningMeeting) => void; onNavigate: Go }) {
  const { pro, selectedModel } = useAppStore();
  const reader = useReader();
  const [meetings, setMeetings] = useState<Meeting[] | null>(null);
  const [typed, setTyped] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let current = true;
    const wait = window.setTimeout(() => {
      getMeetings(typed)
        .then((found) => current && setMeetings(found))
        .catch((cause) => current && setError(errorText(cause)));
    }, typed ? 250 : 0);
    return () => {
      current = false;
      window.clearTimeout(wait);
    };
  }, [typed]);

  const start = async () => {
    setBusy(true);
    setError(null);
    try {
      onStarted(await startMeeting(plainTitle(new Date())));
    } catch (cause) {
      setError(errorText(cause, "The meeting could not be started."));
      setBusy(false);
    }
  };

  const noModel = !selectedModel?.downloaded;
  const cloud = selectedModel?.isCloud;
  const days = useMemo(() => {
    const groups: [string, Meeting[]][] = [];
    for (const meeting of meetings ?? []) {
      const day = dayOf(meeting.started_at);
      if (groups[groups.length - 1]?.[0] === day) groups[groups.length - 1][1].push(meeting);
      else groups.push([day, [meeting]]);
    }
    return groups;
  }, [meetings]);

  return (
    <Page title="Meetings" text="Writes down a call while you take part in it. No bot joins.">
      {!pro && <Notice action={<Btn kind="main" onClick={() => onNavigate("license")}>See Pro</Btn>}>Meetings are part of Pro.</Notice>}
      {error && <Notice kind="error">{error}</Notice>}

      <section className="rounded-2xl border border-hairline bg-canvas-soft p-6">
        <h2 className="flex items-center gap-2 text-[20px] leading-7 font-semibold tracking-[-0.02em] text-ink">In a call?<ProTag /></h2>
        <p className="mt-1 max-w-[520px] text-[14px] leading-[21px] text-body">
          Whisprtypr listens to your microphone and to what your computer plays, so it works with Zoom, Meet, Teams or any other app. The sound is not saved, only the text, on this computer.
        </p>
        <div className="mt-4 flex flex-wrap items-center gap-3">
          {running ? (
            <Btn kind="main" className="h-10 px-5 text-[14px]" onClick={() => onOpen(running.id)}>Back to the meeting</Btn>
          ) : noModel || cloud ? (
            <Btn kind="main" className="h-10 px-5 text-[14px]" onClick={() => onNavigate("models")}>Choose a model on this computer</Btn>
          ) : (
            <Btn kind="main" className="h-10 px-5 text-[14px]" onClick={start} busy={busy} disabled={!pro}>{!busy && <Headphones className="h-4 w-4" />}Start listening</Btn>
          )}
          <span className="text-[13px] leading-[18px] text-body-muted">Tell the others that you take a transcript. In many places you have to.</span>
        </div>
      </section>

      {pro && !reader && (
        <Notice action={<Btn onClick={() => onNavigate("ai-formatting")}>Connect an AI</Btn>}>The transcript works without the internet. For summaries and questions, connect an AI once: with a key, Codex or your own Ollama.</Notice>
      )}

      {((meetings?.length ?? 0) > 0 || typed) && (
        <div className="relative">
          <Search className="pointer-events-none absolute left-3 top-2.5 h-4 w-4 text-body-muted" />
          <input value={typed} onChange={(e) => setTyped(e.target.value)} placeholder="Search everything that was said" aria-label="Search your meetings" className={cn(field, "pl-9 pr-10")} />
          {typed && <span className="absolute right-0.5 top-0.5"><IconBtn label="Clear the search" onClick={() => setTyped("")}><X className="h-4 w-4" /></IconBtn></span>}
        </div>
      )}
      {meetings?.length === 0 && (
        <Section>
          {typed ? <Empty title="No match" text={`No meeting contains "${typed}".`} /> : <Empty title="No meetings yet" text="Start listening when your next call begins. Your notes, the transcript and the summary are kept here." />}
        </Section>
      )}
      {days.map(([day, list]) => (
        <Section key={day} title={day}>
          {list.map((meeting) => (
            <button key={meeting.id} onClick={() => onOpen(meeting.id)} className="flex w-full items-center justify-between gap-4 px-4 py-3 text-left cursor-pointer outline-none hover:bg-canvas-soft/50 focus-visible:bg-canvas-soft">
              <span className="min-w-0">
                <span className="block truncate text-[14px] leading-5 font-medium text-ink">{meeting.title}</span>
                <span className="block truncate text-[13px] leading-[18px] text-body-muted">{firstSentence(meeting) || "No summary yet"}</span>
              </span>
              <span className="shrink-0 text-right text-[12px] leading-4 text-body-muted tabular-nums">
                {running?.id === meeting.id ? <span className="text-[#b83800] font-medium">Listening</span> : <>{clock(meeting.started_at)}<br />{timer(meeting.duration_ms)}</>}
              </span>
            </button>
          ))}
        </Section>
      ))}
    </Page>
  );
}

function firstSentence(meeting: Meeting): string {
  const text = meeting.summary || meeting.notes;
  return (text.split("\n").find((line) => line.trim() && !line.startsWith("#")) ?? "").replace(/\*\*|^[-*]\s+(\[.\]\s+)?/g, "");
}

const QUICK_LIVE = ["What did I miss?", "What was decided so far?", "What should I ask next?"];
const QUICK_AFTER = ["What do I have to do?", "What was decided?", "Write a follow-up email"];

type Side = "transcript" | "summary" | "ask";

function MeetingPage({ id, running, onEnded, onBack, onNavigate }: { id: number; running: RunningMeeting | null; onEnded: () => void; onBack: () => void; onNavigate: Go }) {
  const reader = useReader();
  const { success } = useToast();
  const [meeting, setMeeting] = useState<Meeting | null>(null);
  const [lines, setLines] = useState<MeetingLine[]>([]);
  const [hearing, setHearing] = useState<Record<Who, string>>({ you: "", others: "" });
  const [side, setSide] = useState<Side>("transcript");
  const [problem, setProblem] = useState<string | null>(running?.not_heard ? `Only your microphone is heard. ${running.not_heard}` : null);
  const [busy, setBusy] = useState<"end" | "summary" | null>(null);
  const shownTitle = useRef("");
  const began = useRef(running ? Date.now() - running.elapsed_ms : 0);
  const live = running !== null;
  const waiting = useRef<{ title?: string; notes?: string }>({});

  const load = useCallback(async () => {
    const found = await getMeeting(id);
    setMeeting(found.meeting);
    setLines(found.lines);
    return found;
  }, [id]);

  useEffect(() => {
    load().then((found) => {
      shownTitle.current = found.meeting.title;
      if (!running && found.meeting.summary) setSide("summary");
    }).catch((cause) => setProblem(errorText(cause)));
    // Only when it opens.
  }, [load]);

  useEffect(() => {
    if (!live) return;
    const subscription = onMeetingNews((news) => {
      if (news.meeting !== id) return;
      if (news.kind === "line") {
        setLines((known) => [...known.filter((l) => l.id !== news.line.id), news.line].sort((a, b) => a.start_ms - b.start_ms || a.id - b.id));
      } else if (news.kind === "gone") setLines((known) => known.filter((l) => l.id !== news.id));
      else if (news.kind === "hearing") setHearing((known) => ({ ...known, [news.who]: news.text }));
      else if (news.kind === "problem") setProblem(news.text);
      else setHearing({ you: "", others: "" });
    });
    // Anything said before the listener was ready.
    subscription.then(() => load()).catch(console.error);
    return () => { subscription.then((stop) => stop()).catch(() => {}); };
  }, [live, id, load]);

  /** Saves what was typed, a moment after the last key and when the page is left. */
  const save = useCallback(async () => {
    const change = waiting.current;
    if (Object.keys(change).length === 0) return;
    waiting.current = {};
    await updateMeeting(id, change).catch((cause) => setProblem(errorText(cause, "Your notes could not be saved.")));
  }, [id]);
  const saveTimer = useRef(0);
  const write = (change: { title?: string; notes?: string }) => {
    setMeeting((m) => m && { ...m, ...change });
    waiting.current = { ...waiting.current, ...change };
    window.clearTimeout(saveTimer.current);
    saveTimer.current = window.setTimeout(save, 600);
  };
  useEffect(() => () => {
    window.clearTimeout(saveTimer.current);
    void save();
  }, [save]);

  const summarize = async () => {
    setBusy("summary");
    setProblem(null);
    setSide("summary");
    try {
      await save();
      const done = await summarizeMeeting(id, meeting?.title === shownTitle.current && shownTitle.current.startsWith("Meeting on "));
      // Notes can have changed while the AI was writing.
      setMeeting((m) => m && { ...m, title: waiting.current.title ?? done.title, summary: done.summary });
    } catch (cause) {
      setProblem(errorText(cause, "The summary could not be written."));
    } finally {
      setBusy(null);
    }
  };

  const end = async () => {
    setBusy("end");
    try {
      await save();
      await stopMeeting();
      onEnded();
      await load();
      // Writing the summary sends the transcript away, so that is a button and not a surprise.
      setSide("summary");
      setBusy(null);
    } catch (cause) {
      setProblem(errorText(cause));
      setBusy(null);
    }
  };

  const remove = async () => {
    try {
      waiting.current = {};
      await deleteMeeting(id);
      onBack();
    } catch (cause) {
      setProblem(errorText(cause));
    }
  };

  if (!meeting) {
    return <Page title="Meeting" actions={<Btn onClick={onBack}>Back</Btn>}>{problem && <Notice kind="error">{problem}</Notice>}</Page>;
  }

  return (
    <div className="flex h-full flex-col bg-canvas" data-page="">
      <header className="flex items-center gap-2 border-b border-hairline px-4 py-3">
        <IconBtn label="All meetings" onClick={onBack}><ArrowLeft className="h-4 w-4" /></IconBtn>
        <div className="min-w-0 flex-1">
          <input value={meeting.title} onChange={(e) => write({ title: e.target.value })} aria-label="Title" className="w-full truncate rounded-md bg-transparent px-1 text-[17px] leading-6 font-semibold tracking-[-0.01em] text-ink outline-none focus:bg-canvas-soft" />
          <p className="px-1 text-[12px] leading-4 text-body-muted">
            {live ? <Listening began={began.current} alone={running.not_heard !== null} /> : `${dayOf(meeting.started_at)}, ${clock(meeting.started_at)}, ${timer(meeting.duration_ms)}`}
          </p>
        </div>
        {live ? (
          <Btn kind="main" onClick={end} busy={busy === "end"}>End meeting</Btn>
        ) : (
          <>
            <Btn onClick={async () => {
              await save();
              if (await downloadFile(asMarkdown(meeting, lines), `${meeting.title.replace(/[^\p{L}\p{N} _-]/gu, "") || "Meeting"}.md`, "text/markdown")) success("Meeting saved");
            }}>Export</Btn>
            <Confirm title="Delete this meeting?" text="The transcript, your notes and the summary are deleted from this computer. This cannot be undone." yes="Delete" onYes={remove}>
              <IconBtn label="Delete" danger><Trash2 className="h-4 w-4" /></IconBtn>
            </Confirm>
          </>
        )}
      </header>

      {problem && (
        <div className="px-4 pt-3">
          <Notice kind="error" action={<IconBtn label="Close" onClick={() => setProblem(null)}><X className="h-4 w-4" /></IconBtn>}>{problem}</Notice>
        </div>
      )}

      <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
        <section className="flex min-h-0 flex-col border-r border-hairline p-4">
          <h2 className="pb-2.5 text-[14px] leading-5 font-medium text-ink">Your notes</h2>
          <textarea
            value={meeting.notes}
            onChange={(e) => write({ notes: e.target.value })}
            placeholder={live ? "Write down what matters to you. The summary builds on it." : "No notes"}
            aria-label="Your notes"
            className="min-h-0 flex-1 resize-none rounded-lg bg-transparent text-[14px] leading-[22px] text-ink outline-none placeholder:text-body-muted/80"
          />
        </section>
        <section className="flex min-h-0 flex-col pt-4">
          <div className="px-4">
            <Tabs<Side> label="Meeting" value={side} onChange={setSide} options={live ? [["transcript", "Transcript"], ["ask", "Ask"]] : [["summary", "Summary"], ["transcript", "Transcript"], ["ask", "Ask"]]} />
          </div>
          {side === "transcript" && <Transcript lines={lines} hearing={hearing} live={live} />}
          {side === "summary" && (
            <div className="min-h-0 flex-1 overflow-y-auto p-4">
              {busy === "summary" ? (
                <p role="status" className="text-[14px] text-body-muted animate-pulse">Writing the summary</p>
              ) : meeting.summary ? (
                <>
                  <Markdown
                    text={meeting.summary}
                    onTask={(at) => {
                      const summary = meeting.summary.split("\n").map((line, i) => (i === at ? line.replace(/\[[ xX]\]/, (box) => (box === "[ ]" ? "[x]" : "[ ]")) : line)).join("\n");
                      setMeeting({ ...meeting, summary });
                      updateMeeting(id, { summary }).catch((cause) => setProblem(errorText(cause)));
                    }}
                  />
                  <div className="mt-5 flex gap-2">
                    <Btn onClick={() => navigator.clipboard.writeText(meeting.summary).then(() => success("Summary copied")).catch((cause) => setProblem(errorText(cause)))}>Copy</Btn>
                    <Btn kind="quiet" onClick={summarize} disabled={!reader}>Write again</Btn>
                  </div>
                </>
              ) : reader ? (
                <Empty title="No summary yet" text="You get the decisions, who does what, and what is still open. The transcript and your notes are sent to the AI you connected." action={<Btn kind="main" onClick={summarize}>Write the summary</Btn>} />
              ) : (
                <NoReader onNavigate={onNavigate} />
              )}
            </div>
          )}
          {/* Stays there, so that an answer arrives while somebody reads the transcript. */}
          <div className={cn("min-h-0 flex-1", side === "ask" ? "flex flex-col" : "hidden")}>
            {reader ? (
              <Ask id={id} start={readQuestions(meeting.questions)} quick={live ? QUICK_LIVE : QUICK_AFTER} before={save} onChange={(questions) => setMeeting((m) => m && { ...m, questions: JSON.stringify(questions) })} />
            ) : (
              <NoReader onNavigate={onNavigate} />
            )}
          </div>
        </section>
      </div>
    </div>
  );
}

function NoReader({ onNavigate }: { onNavigate: Go }) {
  return <Empty title="Connect an AI first" text="Summaries and answers need a larger AI than the built-in one. Use a key, Codex or your own Ollama. The transcript is only sent when you ask for something." action={<Btn onClick={() => onNavigate("ai-formatting")}>Connect an AI</Btn>} />;
}

function Listening({ began, alone }: { began: number; alone: boolean }) {
  const [, tick] = useState(0);
  useEffect(() => {
    const each = window.setInterval(() => tick((n) => n + 1), 1000);
    return () => window.clearInterval(each);
  }, []);
  return (
    <span className="inline-flex items-center gap-1.5 tabular-nums">
      <span className="h-2 w-2 rounded-full bg-primary motion-safe:animate-pulse" />
      {alone ? "Listening to you only" : "Listening"}, {timer(Date.now() - began)}
    </span>
  );
}

function Transcript({ lines, hearing, live }: { lines: MeetingLine[]; hearing: Record<Who, string>; live: boolean }) {
  const box = useRef<HTMLDivElement>(null);
  const follow = useRef(live);
  const shown = useMemo(() => turns(lines), [lines]);

  // Follows the talk, unless somebody scrolled up to read.
  useEffect(() => {
    if (live && follow.current && box.current) box.current.scrollTop = box.current.scrollHeight;
  }, [shown, hearing, live]);

  const now = (["others", "you"] as const).filter((who) => hearing[who]);
  return (
    <div
      ref={box}
      onScroll={(e) => {
        const el = e.currentTarget;
        follow.current = el.scrollHeight - el.scrollTop - el.clientHeight < 60;
      }}
      className="min-h-0 flex-1 space-y-3.5 overflow-y-auto p-4"
    >
      {shown.length === 0 && now.length === 0 && (
        <p className="text-[14px] leading-[21px] text-body-muted">{live ? "What is said appears here, a moment after each sentence." : "Nothing was said in this meeting."}</p>
      )}
      {shown.map((line) => <Said key={line.id} who={line.who} at={timer(line.start_ms)} text={line.text} />)}
      {now.map((who) => <Said key={who} who={who} text={hearing[who]} unfinished />)}
    </div>
  );
}

function Said({ who, at, text, unfinished }: { who: Who; at?: string; text: string; unfinished?: boolean }) {
  return (
    <div>
      <p className="text-[12px] leading-4 text-body-muted"><span className={cn("font-medium", who === "you" ? "text-[#b83800]" : "text-ink")}>{who === "you" ? "You" : "Others"}</span>{at && <span className="ml-2 tabular-nums">{at}</span>}</p>
      <p className={cn("mt-0.5 text-[14px] leading-[21px] select-text break-words", unfinished ? "text-body-muted" : "text-ink")}>{text}</p>
    </div>
  );
}

function Ask({ id, start, quick, before, onChange }: { id: number; start: Question[]; quick: string[]; before: () => Promise<void>; onChange: (questions: Question[]) => void }) {
  const [asked, setAsked] = useState(start);
  const [typed, setTyped] = useState("");
  const [pending, setPending] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const end = useRef<HTMLDivElement>(null);

  useEffect(() => end.current?.scrollIntoView({ block: "nearest" }), [asked, pending]);

  const ask = async (question: string) => {
    if (!question.trim() || pending) return;
    setTyped("");
    setError(null);
    setPending(question);
    try {
      await before();
      const next = [...asked, { question, answer: (await askMeeting(id, question)).trim() }];
      setAsked(next);
      onChange(next);
      await updateMeeting(id, { questions: JSON.stringify(next) });
    } catch (cause) {
      setError(errorText(cause, "No answer came back."));
      setTyped(question);
    } finally {
      setPending(null);
    }
  };

  return (
    <>
      <div className="min-h-0 flex-1 space-y-4 overflow-y-auto p-4">
        {asked.length === 0 && !pending && <p className="text-[14px] leading-[21px] text-body-muted">Ask about anything that was said. The transcript so far and your notes are sent to the AI you connected.</p>}
        {asked.map((q, i) => (
          <div key={i}>
            <p className="text-[14px] leading-5 font-medium text-ink">{q.question}</p>
            <div className="mt-1"><Markdown text={q.answer} /></div>
          </div>
        ))}
        {pending && (
          <div role="status">
            <p className="text-[14px] leading-5 font-medium text-ink">{pending}</p>
            <p className="mt-1 text-[14px] text-body-muted animate-pulse">Reading the transcript</p>
          </div>
        )}
        {error && <Notice kind="error">{error}</Notice>}
        <div ref={end} />
      </div>
      <div className="border-t border-hairline p-3">
        <div className="mb-2 flex flex-wrap gap-1.5">
          {quick.map((question) => (
            <button key={question} onClick={() => ask(question)} disabled={pending !== null} className="h-7 rounded-full border border-hairline bg-white px-2.5 text-[12px] text-body cursor-pointer outline-none hover:text-ink hover:bg-canvas-soft focus-visible:ring-2 focus-visible:ring-primary disabled:opacity-50">{question}</button>
          ))}
        </div>
        <form className="flex gap-2" onSubmit={(e) => { e.preventDefault(); void ask(typed); }}>
          <input value={typed} onChange={(e) => setTyped(e.target.value)} placeholder="Ask a question" aria-label="Ask a question" className={field} />
          <Btn kind="main" type="submit" className="h-9" disabled={!typed.trim()} busy={pending !== null}>Ask</Btn>
        </form>
      </div>
    </>
  );
}
