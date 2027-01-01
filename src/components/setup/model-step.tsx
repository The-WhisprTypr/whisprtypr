import { Btn, Choice, Notice, Pick, Progress, Row, Section } from "@/components/page";
import { dictationError } from "@/lib/errors";
import { cancelModelDownload, downloadModel, isModelDownloaded, onDownloadProgress } from "@/lib/voice-api";
import { useAppStore, useAvailableModels } from "@/store";
import { ALL_MODELS, isLanguageSupportedByModel, LANGUAGE_NAMES, type WhisperModel } from "@/types";
import { useEffect, useMemo, useState } from "react";
import { big, Step } from "./setup-wizard";

const FREE = "tinyasr";
const LANGUAGES = Object.entries(LANGUAGE_NAMES)
  .filter(([code]) => code !== "auto")
  .sort((a, b) => a[1].localeCompare(b[1])) as [string, string][];

/** The best start for a language: good and quick first, then small, then the one that knows most. */
function best(models: WhisperModel[], pro: boolean) {
  const wanted = pro ? ["parakeet-v3", FREE, "large-v3-turbo"] : [FREE];
  return wanted.map((id) => models.find((m) => m.id === id)).find(Boolean) ?? models[0];
}

export function ModelStep({ onNext }: { onNext: () => void }) {
  const { settings, updateSettings, setSelectedModel, markModelDownloaded, pro } = useAppStore();
  const stored = useAvailableModels();
  const [chosen, setChosen] = useState<string | null>(null);
  const [all, setAll] = useState(false);
  const [percent, setPercent] = useState<number | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const language = settings.language === "auto" ? "en" : settings.language;

  const fitting = useMemo(
    () => (stored.length > 0 ? stored : ALL_MODELS).filter((m) => !m.isCloud && (pro || m.id === FREE) && isLanguageSupportedByModel(m, language)),
    [stored, language, pro],
  );
  const suggested = best(fitting, pro);
  const model = fitting.find((m) => m.id === chosen) ?? suggested;
  const ordered = [...fitting].sort((a, b) => Number(b === suggested) - Number(a === suggested));
  const shown = all ? ordered : ordered.filter((m) => m === suggested || m.id === FREE || m === model);

  useEffect(() => {
    const subscription = onDownloadProgress((progress) => {
      setPercent((now) => (now !== null && progress.model_id === model?.id ? progress.percentage : now));
    });
    return () => {
      subscription.then((unlisten) => unlisten()).catch(() => {});
    };
  }, [model?.id]);

  const go = async () => {
    if (!model) return;
    setProblem(null);
    setPercent(0);
    try {
      // TinyASR has a file per language, so being there is not enough.
      if (model.id === FREE || !(await isModelDownloaded(model.id))) {
        markModelDownloaded(model.id, await downloadModel(model.id, language));
      }
      updateSettings({ language });
      setSelectedModel({ ...model, downloaded: true });
      onNext();
    } catch (error) {
      const message = dictationError(error);
      if (!/cancelled/i.test(message)) setProblem(message);
    } finally {
      setPercent(null);
    }
  };
  const busy = percent !== null;

  return (
    <Step
      at={2}
      title="What do you speak?"
      text="A speech model for your language is downloaded once. Then it works offline, and your voice stays on this computer."
      next={<Btn kind="main" className={big} disabled={busy || !model} onClick={go}>{busy ? "Downloading" : model?.downloaded && model.id !== FREE ? "Continue" : "Download"}</Btn>}
    >
      <Section>
        <Row title="Language">
          <Pick value={language} disabled={busy} onChange={(next) => { updateSettings({ language: next }); setChosen(null); }} options={LANGUAGES} />
        </Row>
      </Section>
      {model ? (
        <Section title="Model">
          <fieldset disabled={busy}>
            <Choice
              name="Model"
              value={model.id}
              onChange={setChosen}
              options={shown.map((m) => ({ id: m.id, title: m === suggested ? `${m.name}, recommended` : m.name, text: `${m.size}. ${m.description}` }))}
            />
          </fieldset>
        </Section>
      ) : (
        <Notice kind="error">The free plan has no model for this language. Go back and try Pro, which knows more languages.</Notice>
      )}
      {!all && shown.length < fitting.length && !busy && <Btn kind="quiet" onClick={() => setAll(true)}>Show {fitting.length - shown.length} more</Btn>}
      {busy && (
        <div className="flex items-center gap-3" role="status">
          <Progress percent={percent} />
          <span className="text-[13px] tabular-nums text-body-muted w-10 text-right">{Math.floor(percent)}%</span>
          <Btn kind="quiet" onClick={() => model && cancelModelDownload(model.id)}>Cancel</Btn>
        </div>
      )}
      {problem && <Notice kind="error">{problem}</Notice>}
    </Step>
  );
}
