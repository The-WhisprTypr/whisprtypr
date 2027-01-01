import { AlertCircle, Check, Cpu, Download, Loader2, Trash2, Code } from "@/components/icons";
import { useToast } from "@/hooks/use-toast";
import { deleteAiFormattingProvider, saveAiFormattingProvider, testAiFormattingConnection } from "@/lib/ai-formatting-api";
import { dictationError } from "@/lib/errors";
import { cancelModelDownload, deleteModel, downloadModel, onDownloadProgress } from "@/lib/voice-api";
import { useAppStore } from "@/store";
import { BUILT_IN_AI_MODEL, type AiFormattingProviderId } from "@/types";
import { useEffect, useState, type ReactNode } from "react";

/** AI clean-up without an API key: the built-in model, and the user's own Codex plan. */
export function KeylessAiCards({ activeProviderId }: { activeProviderId?: AiFormattingProviderId }) {
  const { aiFormattingProviders, refreshAiFormattingProviders, updateSettings, pro } = useAppStore();
  const { error: toastError, success: toastSuccess } = useToast();
  const [percent, setPercent] = useState<number | null>(null);
  const [checking, setChecking] = useState(false);
  const [codexProblem, setCodexProblem] = useState<string | null>(null);

  const isReady = (id: AiFormattingProviderId) => Boolean(aiFormattingProviders.find((p) => p.id === id)?.configured);

  useEffect(() => {
    const subscription = onDownloadProgress((progress) => {
      if (progress.model_id === BUILT_IN_AI_MODEL) setPercent(progress.percentage);
    });
    return () => {
      subscription.then((unlisten) => unlisten()).catch(() => {});
    };
  }, []);

  const use = (id: AiFormattingProviderId) => updateSettings({ aiFormattingProviderId: id, aiFormattingEnabled: true });

  const getBuiltIn = async () => {
    setPercent(0);
    try {
      await downloadModel(BUILT_IN_AI_MODEL);
      await refreshAiFormattingProviders();
      use("builtin");
      toastSuccess("Built-in AI is ready", "Your next dictation will be tidied on this computer.");
    } catch (error) {
      const message = dictationError(error);
      if (!/cancelled/i.test(message)) toastError("Download failed", message);
    } finally {
      setPercent(null);
    }
  };

  const connectCodex = async () => {
    setChecking(true);
    setCodexProblem(null);
    try {
      await testAiFormattingConnection("codex");
      await saveAiFormattingProvider("codex", "");
      await refreshAiFormattingProviders();
      use("codex");
      toastSuccess("Codex is connected", "Your next dictation will be tidied with your Codex plan.");
    } catch (error) {
      setCodexProblem(dictationError(error));
    } finally {
      setChecking(false);
    }
  };

  const remove = async (id: "builtin" | "codex") => {
    try {
      await (id === "builtin" ? deleteModel(BUILT_IN_AI_MODEL) : deleteAiFormattingProvider("codex"));
      await refreshAiFormattingProviders();
    } catch (error) {
      toastError("Could not remove it", dictationError(error));
    }
  };

  const card = (id: "builtin" | "codex", icon: ReactNode, name: string, text: string, setUp: ReactNode) => (
    <div id={`ai-provider-${id}`} className="paper-card p-4 flex flex-col justify-between">
      <div>
        <div className="flex items-center justify-between gap-2 mb-2">
          <div className="flex items-center gap-2 min-w-0">
            <div className="flex h-7 w-7 items-center justify-center rounded-lg bg-canvas-soft border border-hairline text-primary shrink-0">
              {icon}
            </div>
            <h3 className="title-sm text-ink">{name}</h3>
          </div>
          {isReady(id) && (
            <span className="caption-strong inline-flex items-center gap-1 px-2 py-0.5 rounded-full" style={{ color: "#05b169", background: "rgba(5,177,105,0.1)" }}>
              <Check className="h-3 w-3" />
              {activeProviderId === id ? "In use" : "Ready"}
            </span>
          )}
        </div>
        <p className="body-sm text-body-muted leading-relaxed">{text}</p>
      </div>
      <div className="flex items-center justify-between gap-2 mt-4 pt-3 border-t border-hairline">
        {isReady(id) ? (
          <>
            <button onClick={() => remove(id)} className="caption text-body-muted hover:text-destructive cursor-pointer inline-flex items-center gap-1">
              <Trash2 className="h-3 w-3" />
              Remove
            </button>
            {activeProviderId !== id && (
              <button onClick={() => use(id)} className="paper-button-outline size-sm cursor-pointer">Use this</button>
            )}
          </>
        ) : (
          setUp
        )}
      </div>
    </div>
  );

  return (
    <section className="flex flex-col gap-3 sm:gap-4">
      <div className="min-w-0">
        <p className="eyebrow-uppercase text-ink-mid">No key needed</p>
        <h2 className="display-xs text-ink mt-1">Start in one click</h2>
      </div>
      <div className="grid grid-cols-1 md:grid-cols-2 gap-3 sm:gap-4">
        {card(
          "builtin",
          <Cpu className="h-3.5 w-3.5" />,
          "Built-in AI",
          "Takes out fillers, false starts and slips. Runs on this computer, works offline, costs nothing. It tidies and doesn't rewrite: for a full email or notes, connect a larger AI.",
          percent === null ? (
            <button
              onClick={getBuiltIn}
              disabled={!pro}
              className="paper-button-primary size-sm cursor-pointer disabled:opacity-50 inline-flex items-center gap-1.5"
            >
              <Download className="h-3 w-3" />
              {pro ? "Download (EDITOR_SIZE)" : "Part of Pro"}
            </button>
          ) : (
            <div className="flex items-center gap-3 w-full" role="status">
              <div className="h-1.5 flex-1 rounded-full bg-canvas-soft overflow-hidden">
                <div className="h-full bg-primary" style={{ width: `${percent}%` }} />
              </div>
              <span className="caption text-body-muted tabular-nums">{Math.round(percent)}%</span>
              <button onClick={() => cancelModelDownload(BUILT_IN_AI_MODEL)} className="caption text-body-muted hover:text-ink cursor-pointer">Cancel</button>
            </div>
          ),
        )}
        {card(
          "codex",
          <Code className="h-3.5 w-3.5" />,
          "Your Codex plan",
          "Have Codex on this computer? Whisprtypr can hand it your text, signed in as you. It does every style, and takes a few seconds longer. Your text goes to OpenAI and counts towards your plan.",
          <div className="w-full">
            <button onClick={connectCodex} disabled={checking || !pro} className="paper-button-outline size-sm cursor-pointer disabled:opacity-50 inline-flex items-center gap-1.5">
              {checking && <Loader2 className="h-3 w-3 animate-spin" />}
              {pro ? "Connect Codex" : "Part of Pro"}
            </button>
            {codexProblem && (
              <p className="caption text-destructive mt-2 flex items-start gap-1.5" role="alert">
                <AlertCircle className="h-3.5 w-3.5 shrink-0" />
                {codexProblem}
              </p>
            )}
          </div>,
        )}
      </div>
    </section>
  );
}
