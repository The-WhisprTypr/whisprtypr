import { Trash2 } from "@/components/icons";
import { BeforeAfter, Btn, field, Hero, IconBtn, Notice, Page, Pick, Progress, Row, Section, Tag, Toggle } from "@/components/page";
import { ProviderKey, type Provider } from "@/components/provider-key";
import { deleteAiFormattingProvider, saveAiFormattingProvider, testAiFormattingConnection } from "@/lib/ai-formatting-api";
import { dictationError } from "@/lib/errors";
import { cancelModelDownload, deleteModel, downloadModel, onDownloadProgress } from "@/lib/voice-api";
import { useAppStore } from "@/store";
import { AI_FORMATTING_STYLES, BUILT_IN_AI_MODEL, type AiFormattingProviderId, type AiFormattingStyle, type AppStyleChoice, type AppStyles } from "@/types";
import { useEffect, useState } from "react";

const SERVICES: (Provider & { id: AiFormattingProviderId })[] = [
  { id: "openai", name: "OpenAI", text: "ChatGPT's models", placeholder: "sk-...", keyUrl: "https://platform.openai.com/api-keys" },
  { id: "gemini", name: "Gemini", text: "Google's models", placeholder: "Your Gemini key", keyUrl: "https://aistudio.google.com/apikey" },
  { id: "anthropic", name: "Anthropic", text: "Claude's models", placeholder: "sk-ant-...", keyUrl: "https://console.anthropic.com/settings/keys" },
  { id: "deepseek", name: "DeepSeek", text: "Low prices", placeholder: "sk-...", keyUrl: "https://platform.deepseek.com/api-keys" },
  { id: "custom", name: "Your own server", text: "Ollama, vLLM or anything that speaks the OpenAI format", placeholder: "Optional", keyUrl: "" },
];

const KINDS = [
  ["chat", "Chat", "Slack, Teams, Discord, WhatsApp"],
  ["ai", "AI assistants", "ChatGPT, Claude, Gemini"],
  ["code", "Code", "VS Code, Cursor, JetBrains, terminals"],
  ["email", "Email", "Outlook, Gmail, Apple Mail"],
] as const;

const styleNames = AI_FORMATTING_STYLES.map((s) => [s.id, s.name] as const);
const withDefault: (readonly [AppStyleChoice, string])[] = [["default", "Usual style"], ...styleNames];

export function AiFormattingView({ onNavigate }: { onNavigate: (page: string) => void }) {
  const { settings, updateSettings, aiFormattingProviders, refreshAiFormattingProviders, pro } = useAppStore();
  const on = settings.aiFormattingEnabled && pro;
  // The backend falls back in the same order.
  const active =
    aiFormattingProviders.find((p) => p.id === settings.aiFormattingProviderId && p.configured) ??
    aiFormattingProviders.find((p) => p.configured);
  const style = AI_FORMATTING_STYLES.find((s) => s.id === settings.aiFormattingStyle) ?? AI_FORMATTING_STYLES[0];
  const use = (id: AiFormattingProviderId) => updateSettings({ aiFormattingProviderId: id, aiFormattingEnabled: true });
  // A larger AI is for the few who want one. Open the list if they have it already.
  const [more, setMore] = useState(() => SERVICES.some((s) => aiFormattingProviders.find((p) => p.id === s.id)?.configured));

  return (
    <Page title="AI clean-up">
      {!pro && <Notice action={<Btn kind="main" onClick={() => onNavigate("license")}>See Pro</Btn>}>AI clean-up is part of Pro. Fillers like "um" are left out on every plan.</Notice>}

      <Hero
        pill={on && active ? `On, done by ${active.name}` : on ? "Choose below who does it" : "Off"}
        dot={on && active ? "good" : on ? "wait" : "off"}
        title="Tidy my dictation"
        text="Takes out false starts and fixes slips before your words are typed."
        side={<Toggle label="Tidy my dictation" checked={on} disabled={!pro} onChange={(aiFormattingEnabled) => updateSettings({ aiFormattingEnabled })} />}
      >
        <BeforeAfter said="let's meet on tuesday no wait thursday at four" written="Let's meet on Thursday at four." />
      </Hero>

      <Section title="Who does it">
        <BuiltIn inUse={on && active?.id === "builtin"} ready={Boolean(aiFormattingProviders.find((p) => p.id === "builtin")?.configured)} onUse={() => use("builtin")} />
        <Codex inUse={on && active?.id === "codex"} ready={Boolean(aiFormattingProviders.find((p) => p.id === "codex")?.configured)} onUse={() => use("codex")} />
        {more ? (
          SERVICES.map((service) => (
            <ProviderKey
              key={service.id}
              provider={service}
              saved={aiFormattingProviders.find((p) => p.id === service.id)}
              inUse={on && active?.id === service.id}
              onUse={() => use(service.id)}
              save={async (key, url, model) => {
                await saveAiFormattingProvider(service.id, key, url, model);
                await refreshAiFormattingProviders();
                if (!active) use(service.id);
              }}
              remove={async () => {
                await deleteAiFormattingProvider(service.id);
                await refreshAiFormattingProviders();
              }}
              test={(key, url, model) => testAiFormattingConnection(service.id, key, url, model)}
            />
          ))
        ) : (
          <Row title="Another service, with your own key" text="OpenAI, Gemini, Anthropic, DeepSeek or your own server. These can rewrite, not only tidy.">
            <Btn onClick={() => setMore(true)}>Show</Btn>
          </Row>
        )}
      </Section>

      {on && (
        <>
          <Section title="Style">
            <Row title="Usual style" text={style.description}>
              <Pick<AiFormattingStyle> value={style.id} onChange={(aiFormattingStyle) => updateSettings({ aiFormattingStyle })} options={styleNames} />
            </Row>
          </Section>
          {active?.id === "builtin" && <Notice>The built-in AI tidies and doesn't rewrite. For emails, notes or articles from a few spoken lines, connect another service.</Notice>}
          <ByApp />
        </>
      )}
    </Page>
  );
}

function BuiltIn({ inUse, ready, onUse }: { inUse: boolean; ready: boolean; onUse: () => void }) {
  const { refreshAiFormattingProviders, pro } = useAppStore();
  const [percent, setPercent] = useState<number | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    const subscription = onDownloadProgress((progress) => {
      if (progress.model_id === BUILT_IN_AI_MODEL) setPercent(progress.percentage);
    });
    return () => {
      subscription.then((unlisten) => unlisten()).catch(() => {});
    };
  }, []);

  const get = async () => {
    setPercent(0);
    setProblem(null);
    try {
      await downloadModel(BUILT_IN_AI_MODEL);
      await refreshAiFormattingProviders();
      onUse();
    } catch (error) {
      const message = dictationError(error);
      if (!/cancelled/i.test(message)) setProblem(message);
    } finally {
      setPercent(null);
    }
  };
  const remove = async () => {
    try {
      await deleteModel(BUILT_IN_AI_MODEL);
      await refreshAiFormattingProviders();
    } catch (error) {
      setProblem(dictationError(error));
    }
  };

  return (
    <Row
      title={<>Built-in AI{inUse ? <Tag accent>In use</Tag> : !ready && <Tag>Recommended</Tag>}</>}
      text="Runs on this computer, works offline, needs no key."
      below={
        percent !== null ? (
          <div className="flex items-center gap-3">
            <Progress percent={percent} />
            <span className="text-[13px] tabular-nums text-body-muted w-10 text-right">{Math.floor(percent)}%</span>
            <Btn kind="quiet" onClick={() => cancelModelDownload(BUILT_IN_AI_MODEL)}>Cancel</Btn>
          </div>
        ) : (
          problem && <Notice kind="error">{problem}</Notice>
        )
      }
    >
      {ready ? (
        <>
          {!inUse && <Btn onClick={onUse} disabled={!pro}>Use</Btn>}
          <IconBtn label="Delete the built-in AI" danger onClick={remove}><Trash2 className="h-4 w-4" /></IconBtn>
        </>
      ) : (
        percent === null && <Btn kind="main" onClick={get} disabled={!pro}>Download, 618 MB</Btn>
      )}
    </Row>
  );
}

function Codex({ inUse, ready, onUse }: { inUse: boolean; ready: boolean; onUse: () => void }) {
  const { refreshAiFormattingProviders, pro } = useAppStore();
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  const run = async (work: () => Promise<void>) => {
    setBusy(true);
    setProblem(null);
    try {
      await work();
      await refreshAiFormattingProviders();
    } catch (error) {
      setProblem(dictationError(error));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Row
      title={<>Your Codex plan{inUse && <Tag accent>In use</Tag>}</>}
      text="If you use Codex from OpenAI on this computer. Your text goes to OpenAI and counts towards your plan."
      below={problem && <Notice kind="error">{problem}</Notice>}
    >
      {ready ? (
        <>
          {!inUse && <Btn onClick={onUse} disabled={!pro}>Use</Btn>}
          <Btn kind="quiet" busy={busy} onClick={() => run(() => deleteAiFormattingProvider("codex"))}>Disconnect</Btn>
        </>
      ) : (
        <Btn
          busy={busy}
          disabled={!pro}
          onClick={() =>
            run(async () => {
              await testAiFormattingConnection("codex");
              await saveAiFormattingProvider("codex", "");
              onUse();
            })
          }
        >
          Connect
        </Btn>
      )}
    </Row>
  );
}

/** A style of its own for each kind of application. */
function ByApp() {
  const { settings, updateSettings } = useAppStore();
  const styles = settings.appStyles;
  const [app, setApp] = useState("");
  const update = (change: Partial<AppStyles>) => updateSettings({ appStyles: { ...styles, ...change } });

  return (
    <Section title="By app" text="Whisprtypr looks at the name of the window you write in. That stays on this computer.">
      <Row title="Adapt to the app" text="A chat message and an email don't read the same">
        <Toggle checked={styles.enabled} onChange={(enabled) => update({ enabled })} />
      </Row>
      {styles.enabled && (
        <>
          {KINDS.map(([id, name, examples]) => (
            <Row key={id} title={name} text={examples}>
              <Pick value={styles[id]} onChange={(choice) => update({ [id]: choice })} options={withDefault} />
            </Row>
          ))}
          {styles.own.map((own, index) => (
            <Row key={own.app} title={own.app}>
              <Pick value={own.style} onChange={(choice) => update({ own: styles.own.map((o, i) => (i === index ? { ...o, style: choice } : o)) })} options={withDefault} />
              <IconBtn label={`Remove ${own.app}`} danger onClick={() => update({ own: styles.own.filter((_, i) => i !== index) })}><Trash2 className="h-4 w-4" /></IconBtn>
            </Row>
          ))}
          <form
            className="flex items-center gap-2 px-4 py-3"
            onSubmit={(event) => {
              event.preventDefault();
              const name = app.trim();
              if (!name || styles.own.some((o) => o.app.toLowerCase() === name.toLowerCase())) return;
              update({ own: [...styles.own, { app: name, style: "clean" }] });
              setApp("");
            }}
          >
            <input value={app} onChange={(e) => setApp(e.target.value)} placeholder="Another app or website, such as Notion" aria-label="Another app or website" className={field} />
            <Btn type="submit" className="h-9" disabled={!app.trim()}>Add</Btn>
          </form>
        </>
      )}
    </Section>
  );
}
