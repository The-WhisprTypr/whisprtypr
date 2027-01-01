import { BeforeAfter, Hero, Pick, Row, Section, Toggle } from "@/components/page";
import { useAppStore } from "@/store";
import { GRAMMAR_DIALECT_LABELS, type GrammarDialect } from "@/types";

export function TextTab() {
  const { settings, updateSettings, pro } = useAppStore();
  const on = settings.postProcessingEnabled;
  // These are parts of the tidying, so switching one on switches that on too.
  const part = (change: Parameters<typeof updateSettings>[0], turnedOn: boolean) => updateSettings(turnedOn ? { ...change, postProcessingEnabled: true } : change);

  return (
    <>
      <Hero title="Clean text by itself" text="All of this happens on your computer.">
        <BeforeAfter said="um the the report is ready new line call me" written="The report is ready ↵ Call me" />
      </Hero>
      <Section title="Tidy text">
        <Row title="Capitals, new lines and your words" text={'Starts sentences with a capital, writes "new line" as one, uses your word list'}>
          <Toggle checked={on} onChange={(postProcessingEnabled) => updateSettings({ postProcessingEnabled })} />
        </Row>
        <Row title="Leave out fillers" text={'"Um", "uh" and words said twice, in nine languages'}>
          <Toggle checked={on && settings.removeFillersEnabled} onChange={(removeFillersEnabled) => part({ removeFillersEnabled }, removeFillersEnabled)} />
        </Row>
        <Row title="Grammar check" text="Fixes small slips in English">
          <Toggle checked={on && settings.grammarCheckEnabled} onChange={(grammarCheckEnabled) => part({ grammarCheckEnabled }, grammarCheckEnabled)} />
        </Row>
        {on && settings.grammarCheckEnabled && (
          <Row title="Kind of English">
            <Pick value={settings.grammarCheckDialect} onChange={(grammarCheckDialect) => updateSettings({ grammarCheckDialect })} options={Object.entries(GRAMMAR_DIALECT_LABELS) as [GrammarDialect, string][]} />
          </Row>
        )}
      </Section>

      <Section title="Things you can say">
        <Row title="Spoken punctuation" text={'Say "comma", "Komma" or "virgule" and get the mark. English, German, French, Spanish, Italian, Portuguese, Dutch, Polish and Russian. After "the" or "a" it stays a word.'}>
          <Toggle checked={on && settings.spokenPunctuationEnabled} onChange={(spokenPunctuationEnabled) => part({ spokenPunctuationEnabled }, spokenPunctuationEnabled)} />
        </Row>
        <Row title="Voice commands" pro text={'Say "undo that", "select all" or "press enter" on its own'}>
          <Toggle checked={pro && settings.voiceCommandsEnabled} disabled={!pro} onChange={(voiceCommandsEnabled) => updateSettings({ voiceCommandsEnabled })} />
        </Row>
        <Row title="Code dictation" pro text={'"function get user" becomes getUser(), "index dot ts" becomes @index.ts'}>
          <Toggle checked={pro && on && settings.codeDictationEnabled} disabled={!pro} onChange={(codeDictationEnabled) => part({ codeDictationEnabled }, codeDictationEnabled)} />
        </Row>
      </Section>
    </>
  );
}
