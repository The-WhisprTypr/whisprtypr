import { ModelRow } from "@/components/model-row";
import { Choice, field, Notice, Pick, Row, Section, Toggle } from "@/components/page";
import { HotkeyRow } from "@/components/settings/hotkey";
import { isModelDownloaded } from "@/lib/voice-api";
import { useAppStore } from "@/store";
import { LANGUAGE_NAMES, TRANSLATION_MODEL, TRANSLATOR_LANGUAGES } from "@/types";
import { useCallback, useEffect, useState } from "react";

const ALL = Object.entries(LANGUAGE_NAMES).filter(([code]) => code !== "auto") as [string, string][];
const KNOWN = ALL.filter(([code]) => TRANSLATOR_LANGUAGES.includes(code));

export function TranslationTab() {
  const { settings, updateSettings, pro } = useAppStore();
  const [ready, setReady] = useState<boolean | null>(null);
  const on = pro && settings.translationEnabled;
  const here = settings.translationEngine === "builtin";
  const cloud = settings.selectedModelId.startsWith("cloud:");
  const from = settings.translationSourceLanguage;
  const to = settings.translationTargetLanguage;

  const look = useCallback(async () => {
    setReady(await isModelDownloaded(TRANSLATION_MODEL).catch(() => false));
  }, []);
  useEffect(() => void look(), [look]);

  // A language that only the online translator knows stays visible until another one is chosen.
  const options = (chosen: string) => (here ? ALL.filter(([code]) => code === chosen || KNOWN.some(([known]) => known === code)) : ALL);
  const unknown = here ? [from, to].find((code) => !TRANSLATOR_LANGUAGES.includes(code)) : undefined;

  return (
    <>
      <Section title="Speak one language, write another" text="It has a key of its own, so your normal dictation stays as it is.">
        <Row title="Translate" pro>
          <Toggle checked={on} disabled={!pro} onChange={(translationEnabled) => updateSettings({ translationEnabled })} />
        </Row>
        {on && (
          <>
            <HotkeyRow of="translationHotkey" title="Key" />
            <Row title="You speak">
              <Pick value={from} onChange={(translationSourceLanguage) => updateSettings({ translationSourceLanguage })} options={options(from)} />
            </Row>
            <Row title="It writes">
              <Pick value={to} onChange={(translationTargetLanguage) => updateSettings({ translationTargetLanguage })} options={options(to)} />
            </Row>
          </>
        )}
      </Section>

      {on && (
        <>
          <Section title="Who translates">
            <Choice<"builtin" | "online">
              name="Who translates"
              value={settings.translationEngine}
              onChange={(translationEngine) => updateSettings({ translationEngine })}
              options={[
                { id: "builtin", title: "This computer", text: "Works offline and your text stays here. Needs about 2 GB of free memory while it translates." },
                { id: "online", title: "MyMemory, online", text: "Nothing to download. Your text is sent to MyMemory, and the translation comes when you stop." },
              ]}
            />
            {here && ready !== null && (
              <ModelRow
                model={TRANSLATION_MODEL}
                size="1.25 GB"
                name="the translation model"
                title="Translation model"
                text={ready ? "Hy-MT3 by Tencent. It is on this computer." : "Hy-MT3 by Tencent. You download it once."}
                ready={ready}
                onChange={look}
              />
            )}
            {here && ready && (
              <Row title="Type while I speak" text="Each sentence is typed when you finish it. Without this, everything comes when you stop.">
                <Toggle checked={settings.translationLive} onChange={(translationLive) => updateSettings({ translationLive })} />
              </Row>
            )}
            {!here && (
              <Row
                title="MyMemory key"
                text="Only if you need more than 5,000 characters a day"
                below={<input type="password" autoComplete="off" aria-label="MyMemory key" value={settings.translationApiKey} onChange={(e) => updateSettings({ translationApiKey: e.target.value })} placeholder="Optional" className={field} />}
              />
            )}
          </Section>
          {unknown && <Notice kind="error">The translation model does not know {LANGUAGE_NAMES[unknown] ?? unknown}. Choose another language, or translate online.</Notice>}
          {here && ready && settings.translationLive && cloud && <Notice>Typing while you speak works with speech models on your computer. You are using a cloud model, so the text comes when you stop.</Notice>}
          {here && ready && settings.translationLive && !cloud && settings.hotkeyMode === "push-to-talk" && <Notice>While you hold keys down, nothing can be typed. Under Dictation, choose "Press the key" to see sentences as you speak.</Notice>}
        </>
      )}
    </>
  );
}
