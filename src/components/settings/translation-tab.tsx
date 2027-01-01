import { field, Pick, Row, Section, Toggle } from "@/components/page";
import { HotkeyRow } from "@/components/settings/hotkey";
import { useAppStore } from "@/store";
import { LANGUAGE_NAMES } from "@/types";

const LANGUAGES = Object.entries(LANGUAGE_NAMES).filter(([code]) => code !== "auto") as [string, string][];

export function TranslationTab() {
  const { settings, updateSettings, pro } = useAppStore();
  const on = pro && settings.translationEnabled;

  return (
    <Section title="Speak one language, write another" text="It has a key of its own. Your text is sent to MyMemory, an online translator.">
      <Row title="Translate" pro>
        <Toggle checked={on} disabled={!pro} onChange={(translationEnabled) => updateSettings({ translationEnabled })} />
      </Row>
      {on && (
        <>
          <HotkeyRow of="translationHotkey" title="Key" />
          <Row title="You speak">
            <Pick value={settings.translationSourceLanguage} onChange={(translationSourceLanguage) => updateSettings({ translationSourceLanguage })} options={LANGUAGES} />
          </Row>
          <Row title="It writes">
            <Pick value={settings.translationTargetLanguage} onChange={(translationTargetLanguage) => updateSettings({ translationTargetLanguage })} options={LANGUAGES} />
          </Row>
          <Row
            title="MyMemory key"
            text="Only if you need more than 5,000 characters a day"
            below={<input type="password" autoComplete="off" aria-label="MyMemory key" value={settings.translationApiKey} onChange={(e) => updateSettings({ translationApiKey: e.target.value })} placeholder="Optional" className={field} />}
          />
        </>
      )}
    </Section>
  );
}
