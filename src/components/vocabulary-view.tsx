import { ArrowRight, Trash2 } from "@/components/icons";
import { Btn, Empty, field, Hero, IconBtn, Notice, Page, Section, Tabs } from "@/components/page";
import { useAppStore } from "@/store";
import { useState, type FormEvent, type ReactNode } from "react";

const bigField = `${field} h-11 rounded-xl text-[15px] font-normal`;
const words = (phrase: string) => phrase.toLowerCase().split(/[^\p{L}\p{N}\p{M}']+/u).filter(Boolean);
const same = (a: string, b: string) => words(a).join(" ") === words(b).join(" ");

export function VocabularyView() {
  const [tab, setTab] = useState<"words" | "snippets">("words");
  return (
    <Page
      title="Words & snippets"
      tabs={<Tabs label="Kind" value={tab} onChange={setTab} options={[["words", "Words"], ["snippets", "Snippets"]]} />}
    >
      {tab === "words" ? <Words /> : <Snippets />}
    </Page>
  );
}

function Words() {
  const { settings, updateSettings } = useAppStore();
  const entries = settings.customVocabulary;
  const [spoken, setSpoken] = useState("");
  const [written, setWritten] = useState("");
  const [problem, setProblem] = useState<string | null>(null);

  const add = (event: FormEvent) => {
    event.preventDefault();
    if (!spoken.trim() || !written.trim()) return setProblem("Fill in both fields.");
    if (entries.some((e) => same(e.spoken, spoken))) return setProblem(`"${spoken.trim()}" is already in the list.`);
    updateSettings({ customVocabulary: [{ spoken: spoken.trim(), written: written.trim() }, ...entries] });
    setSpoken("");
    setWritten("");
    setProblem(null);
  };

  return (
    <>
      <Hero title="Teach it a word" text="For names and terms that come out wrong.">
        <form onSubmit={add} className="flex items-end gap-3">
          <label className="flex-1 text-[13px] font-medium text-ink">When it hears<input value={spoken} onChange={(e) => setSpoken(e.target.value)} placeholder="shivonne" className={`${bigField} mt-1.5`} /></label>
          <ArrowRight aria-hidden="true" className="mb-3 h-5 w-5 shrink-0 text-body-muted" />
          <label className="flex-1 text-[13px] font-medium text-ink">It writes<input value={written} onChange={(e) => setWritten(e.target.value)} placeholder="Siobhan" className={`${bigField} mt-1.5`} /></label>
          <Btn kind="main" type="submit" className="h-11 px-5 text-[14px]">Add</Btn>
        </form>
        {problem && <div className="mt-3"><Notice kind="error">{problem}</Notice></div>}
      </Hero>
      <Section title="Your words">
        {entries.length === 0 ? (
          <Empty title="No words yet" text="Add the first one above." />
        ) : (
          entries.map((entry, index) => (
            <Entry key={entry.spoken} name={entry.written} onRemove={() => updateSettings({ customVocabulary: entries.filter((_, i) => i !== index) })}>
              <div className="grid grid-cols-2 gap-3 text-[14px] leading-5">
                <span className="text-body-muted break-words">{entry.spoken}</span>
                <span className="text-ink font-medium break-words">{entry.written}</span>
              </div>
            </Entry>
          ))
        )}
      </Section>
    </>
  );
}

function Snippets() {
  const { settings, updateSettings } = useAppStore();
  const snippets = settings.snippets;
  const [phrase, setPhrase] = useState("");
  const [text, setText] = useState("");
  const [problem, setProblem] = useState<string | null>(null);

  const add = (event: FormEvent) => {
    event.preventDefault();
    const said = words(phrase);
    if (said.length === 0 || !text.trim()) return setProblem("Fill in both fields.");
    if (said.length === 1) return setProblem(`Use two words or more. "${phrase.trim()}" alone would also be replaced in ordinary sentences.`);
    if (snippets.some((s) => same(s.phrase, phrase))) return setProblem(`You have a snippet for "${phrase.trim()}" already.`);
    updateSettings({ snippets: [{ phrase: phrase.trim(), text: text.trimEnd() }, ...snippets] });
    setPhrase("");
    setText("");
    setProblem(null);
  };

  return (
    <>
      <Hero title="Save a snippet" text="Say a few words and a whole text is typed, exactly as you saved it.">
        <form onSubmit={add} className="space-y-4">
          <label className="block text-[13px] font-medium text-ink">When you say<input value={phrase} onChange={(e) => setPhrase(e.target.value)} placeholder="insert signature" className={`${bigField} mt-1.5`} /></label>
          <label className="block text-[13px] font-medium text-ink">It types<textarea value={text} onChange={(e) => setText(e.target.value)} rows={3} placeholder={"Best regards,\nAnna Smith"} className={`${bigField} mt-1.5 block h-auto py-2.5 leading-[22px] resize-y`} /></label>
          {problem && <Notice kind="error">{problem}</Notice>}
          <Btn kind="main" type="submit" className="h-10 px-5 text-[14px]">Add</Btn>
        </form>
      </Hero>
      <Section title="Your snippets">
        {snippets.length === 0 ? (
          <Empty title="No snippets yet" text="A signature or an address is a good first one." />
        ) : (
          snippets.map((snippet, index) => (
            <Entry key={snippet.phrase} name={snippet.phrase} onRemove={() => updateSettings({ snippets: snippets.filter((_, i) => i !== index) })}>
              <p className="text-[14px] leading-5 font-medium text-ink break-words">{snippet.phrase}</p>
              <p className="text-[13px] leading-[18px] text-body-muted whitespace-pre-wrap break-words line-clamp-3 mt-0.5">{snippet.text}</p>
            </Entry>
          ))
        )}
      </Section>
    </>
  );
}

function Entry({ name, onRemove, children }: { name: string; onRemove: () => void; children: ReactNode }) {
  return (
    <div className="flex items-start gap-3 px-4 py-3">
      <div className="flex-1 min-w-0">{children}</div>
      <span className="-my-1.5"><IconBtn label={`Remove ${name}`} danger onClick={onRemove}><Trash2 className="h-4 w-4" /></IconBtn></span>
    </div>
  );
}
