import { CloudModelsTab } from "@/components/cloud-models-tab";
import { Confirm } from "@/components/confirm";
import { Trash2 } from "@/components/icons";
import { Btn, Empty, Hero, IconBtn, Notice, Page, Pick, Progress, Row, Section, Tabs, Tag } from "@/components/page";
import { useToast } from "@/hooks/use-toast";
import {
    cancelModelDownload,
    deleteModel,
    downloadModel,
    onDownloadProgress,
    reportError,
} from "@/lib/voice-api";
import { useAppStore, useAvailableModels, useIsInitialized } from "@/store";
import {
    getDefaultLanguageForModel,
    getModelCategories,
    getModelLanguageLabel,
    getModelLanguageOptions,
    hasLanguagePacks,
    isLanguageSupportedByModel,
    type WhisperModel,
} from "@/types";
import { useEffect, useMemo, useState } from "react";

/** What a model is good at, in a few words. */
function strengths(model: WhisperModel) {
  const words = { recommended: "", accurate: "accurate", fast: "fast", compact: "small", cloud: "", "ultra-fast": "very fast" };
  const said = getModelCategories(model).map((c) => words[c]).filter(Boolean).join(", ");
  return said ? said.charAt(0).toUpperCase() + said.slice(1) : "";
}

export function ModelsView() {
  const {
    initializeFromDb,
    selectedModel,
    setSelectedModel,
    settings,
    updateSettings,
    markModelDownloaded,
    setAvailableModels,
  } = useAppStore();
  const pro = useAppStore((s) => s.pro);
  const availableModels = useAvailableModels();
  const isInitialized = useIsInitialized();
  const { success: toastSuccess, error: toastError } = useToast();

  const [downloadingModelId, setDownloadingModelId] = useState<string | null>(
    null
  );
  const [downloadProgress, setDownloadProgress] = useState(0);
  const [deletingModelId, setDeletingModelId] = useState<string | null>(null);
  const [cancelingModelId, setCancelingModelId] = useState<string | null>(null);
  const [rowErrors, setRowErrors] = useState<Record<string, string>>({});
  const [pageError, setPageError] = useState<string | null>(null);
  const [isRetrying, setIsRetrying] = useState(false);

  const [activeTab, setActiveTab] = useState<"local" | "cloud">(() => {
    return selectedModel?.isCloud ? "cloud" : "local";
  });

  const localModels = useMemo(
    () => availableModels.filter((m) => !m.isCloud),
    [availableModels]
  );
  const cloudModels = useMemo(
    () => availableModels.filter((m) => m.isCloud),
    [availableModels]
  );

  const languageOptions = selectedModel
    ? getModelLanguageOptions(selectedModel)
    : [];
  const selectedLanguage =
    selectedModel && isLanguageSupportedByModel(selectedModel, settings.language)
      ? settings.language
      : languageOptions[0]?.code ?? "en";

  useEffect(() => {
    if (
      selectedModel &&
      !isLanguageSupportedByModel(selectedModel, settings.language)
    ) {
      updateSettings({ language: getDefaultLanguageForModel(selectedModel) });
    }
  }, [selectedModel, settings.language, updateSettings]);

  useEffect(() => {
    const unsubscribe = onDownloadProgress((progress) => {
      if (progress.model_id === downloadingModelId) {
        setDownloadProgress(Math.min(100, Math.max(0, progress.percentage)));
      }
    });

    return () => {
      unsubscribe
        .then((fn) => fn())
        .catch((err) => {
          console.error("Failed to unsubscribe download listener:", err);
        });
    };
  }, [downloadingModelId]);

  const getErrorMessage = (error: unknown) => {
    if (error instanceof Error) return error.message;
    if (typeof error === "string") return error;
    return "Something went wrong. Please try again.";
  };

  const setRowError = (modelId: string, message: string | null) => {
    setRowErrors((current) => {
      const next = { ...current };
      if (message) {
        next[modelId] = message;
      } else {
        delete next[modelId];
      }
      return next;
    });
  };

  const handleRetryLoad = async () => {
    try {
      setIsRetrying(true);
      setPageError(null);
      await initializeFromDb();
    } catch (err) {
      const message = getErrorMessage(err);
      setPageError(message);
      await reportError("model", message, "error", {
        userAction: "Retry loading model list",
      }).catch(console.error);
    } finally {
      setIsRetrying(false);
    }
  };

  const getLanguageFor = (model: WhisperModel) =>
    isLanguageSupportedByModel(model, settings.language)
      ? settings.language
      : getDefaultLanguageForModel(model);

  const installModel = async (
    model: WhisperModel,
    language: string
  ): Promise<"installed" | "canceled" | "failed"> => {
    try {
      setRowError(model.id, null);
      setDownloadingModelId(model.id);
      setCancelingModelId(null);
      setDownloadProgress(0);

      const modelPath = await downloadModel(model.id, language);
      markModelDownloaded(model.id, modelPath);
      return "installed";
    } catch (err) {
      const message = getErrorMessage(err);
      console.error("Download failed:", err);
      if (message.toLowerCase().includes("cancelled")) {
        toastSuccess("Download canceled", `${model.name} was not installed`);
        return "canceled";
      }
      setRowError(model.id, message);
      toastError("Download failed", `Failed to download ${model.name} model`);
      await reportError("model", message, "error", {
        userAction: `Download model: ${model.id}`,
        context: { modelId: model.id },
      }).catch(console.error);
      return "failed";
    } finally {
      setDownloadingModelId(null);
      setCancelingModelId(null);
    }
  };

  const handleDownloadModel = async (model: WhisperModel) => {
    if (downloadingModelId || deletingModelId) return;

    const language = getLanguageFor(model);
    if ((await installModel(model, language)) !== "installed") return;

    if (!selectedModel) {
      setSelectedModel({ ...model, downloaded: true });
      updateSettings({ language });
    }
    toastSuccess("Model downloaded", `${model.name} is ready to use`);
  };

  const handleLanguageChange = async (language: string) => {
    if (
      selectedModel &&
      hasLanguagePacks(selectedModel) &&
      (await installModel(selectedModel, language)) !== "installed"
    ) {
      return;
    }
    updateSettings({ language });
  };

  const handleCancelDownload = async (model: WhisperModel) => {
    if (downloadingModelId !== model.id || cancelingModelId) return;

    try {
      setCancelingModelId(model.id);
      const canceled = await cancelModelDownload(model.id);
      if (!canceled) {
        setCancelingModelId(null);
        setRowError(model.id, "Could not cancel because the download is no longer active.");
      }
    } catch (err) {
      const message = getErrorMessage(err);
      setCancelingModelId(null);
      setRowError(model.id, message);
      await reportError("model", message, "error", {
        userAction: `Cancel model download: ${model.id}`,
        context: { modelId: model.id },
      }).catch(console.error);
    }
  };

  const handleDeleteModel = async (model: WhisperModel) => {
    if (!model.downloaded || downloadingModelId || deletingModelId) return;

    try {
      setRowError(model.id, null);
      setDeletingModelId(model.id);
      await deleteModel(model.id);

      if (selectedModel?.id === model.id) {
        setSelectedModel(null);
      }

      setAvailableModels(
        availableModels.map((availableModel) =>
          availableModel.id === model.id
            ? { ...availableModel, downloaded: false }
            : availableModel
        )
      );
      toastSuccess("Model deleted", `${model.name} has been removed`);
    } catch (err) {
      const message = getErrorMessage(err);
      console.error("Delete failed:", err);
      setRowError(model.id, message);
      toastError("Delete failed", `Failed to delete ${model.name} model`);
      await reportError("model", message, "error", {
        userAction: `Delete model: ${model.id}`,
        context: { modelId: model.id },
      }).catch(console.error);
    } finally {
      setDeletingModelId(null);
    }
  };

  const handleSelectModel = async (model: WhisperModel) => {
    if (downloadingModelId || deletingModelId) return;

    if (model.downloaded) {
      setRowError(model.id, null);
      // Still select the model if a pack fails to download (e.g. offline), so that a language
      // that is already installed can be picked.
      if (
        hasLanguagePacks(model) &&
        (await installModel(model, getLanguageFor(model))) === "canceled"
      ) {
        return;
      }
      setSelectedModel(model);
      if (!isLanguageSupportedByModel(model, settings.language)) {
        updateSettings({ language: getDefaultLanguageForModel(model) });
      }
    }
  };

  const isBusy = Boolean(downloadingModelId || deletingModelId);
  // A download in progress shows in the list, so the panel is for what is ready.
  const current = selectedModel && (selectedModel.isCloud || selectedModel.downloaded) && downloadingModelId !== selectedModel.id ? selectedModel : null;
  // What can be used now comes first.
  const sorted = [...localModels].sort((a, b) => Number(b.downloaded) - Number(a.downloaded));

  return (
    <Page title="Models">
      {pageError && <Notice kind="error">{pageError}</Notice>}

      {!isInitialized ? null : availableModels.length === 0 ? (
        <Section>
          <Empty title="The list could not be loaded" text="Your models are still there." action={<Btn kind="main" onClick={handleRetryLoad} busy={isRetrying}>Try again</Btn>} />
        </Section>
      ) : (
        <>
          {current ? (
            <Hero
              pill={current.isCloud ? "In use, in the cloud" : "In use, on this computer"}
              dot="good"
              title={current.name}
              text={current.description}
              side={!current.isCloud && (
                <Confirm title={`Delete ${current.name}?`} text={`This frees ${current.size}. You can download it again at any time.`} yes="Delete" onYes={() => handleDeleteModel(current)}>
                  <IconBtn label={`Delete ${current.name}`} danger disabled={isBusy}><Trash2 className="h-4 w-4" /></IconBtn>
                </Confirm>
              )}
            >
              <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
                {languageOptions.length > 0 && (
                  <span className="flex items-center gap-2.5 text-[14px] font-medium text-ink">
                    You speak
                    <Pick
                      label="You speak"
                      className="h-9"
                      value={selectedLanguage}
                      onChange={(language) => {
                        handleLanguageChange(language).catch((err) => setPageError(getErrorMessage(err)));
                      }}
                      options={languageOptions.map((l) => [l.code, l.name] as const)}
                      disabled={isBusy}
                    />
                  </span>
                )}
                <span className="text-[13px] text-body-muted">{[strengths(current), !current.isCloud && current.size].filter(Boolean).join(", ")}</span>
              </div>
              {rowErrors[current.id] && <div className="mt-4"><Notice kind="error">{rowErrors[current.id]}</Notice></div>}
            </Hero>
          ) : (
            <Hero title="Choose a speech model" text="It turns your voice into words. You download it once, and then it works offline." />
          )}

          <Tabs label="Kind of model" value={activeTab} onChange={setActiveTab} options={[["local", "On this computer"], ["cloud", "In the cloud"]]} />

          {activeTab === "cloud" ? (
            <CloudModelsTab cloudModels={cloudModels} selectedModel={selectedModel} onSelectModel={handleSelectModel} isBusy={isBusy} />
          ) : (
          <Section title={current ? "Other models" : undefined} text={current ? "They work without the internet, and your voice stays here." : undefined}>
            {sorted.filter((model) => model.id !== current?.id).map((model) => {
              const isDownloading = downloadingModelId === model.id;
              const free = model.id === "tinyasr";
              return (
                <Row
                  key={model.id}
                  title={
                    <>
                      {model.name}
                      {model.recommended && <Tag>Recommended</Tag>}
                      {!pro && <Tag>{free ? "Free" : "Pro"}</Tag>}
                    </>
                  }
                  text={
                    <>
                      {model.description}
                      <span className="block">{[strengths(model), model.size, getModelLanguageLabel(model)].filter(Boolean).join(", ")}</span>
                    </>
                  }
                  below={
                    isDownloading ? (
                      <div className="flex items-center gap-3">
                        <Progress percent={downloadProgress} />
                        <span className="text-[13px] tabular-nums text-body-muted w-10 text-right">{Math.floor(downloadProgress)}%</span>
                        <Btn kind="quiet" onClick={() => handleCancelDownload(model)} disabled={cancelingModelId === model.id}>Cancel</Btn>
                      </div>
                    ) : (
                      rowErrors[model.id] && <Notice kind="error">{rowErrors[model.id]}</Notice>
                    )
                  }
                >
                  {model.downloaded ? (
                    <>
                      <Btn onClick={() => handleSelectModel(model)} disabled={isBusy}>Use</Btn>
                      <Confirm title={`Delete ${model.name}?`} text={`This frees ${model.size}. You can download it again at any time.`} yes="Delete" onYes={() => handleDeleteModel(model)}>
                        <IconBtn label={`Delete ${model.name}`} danger disabled={isBusy}><Trash2 className="h-4 w-4" /></IconBtn>
                      </Confirm>
                    </>
                  ) : (
                    !isDownloading && (
                      <Btn
                        onClick={() => handleDownloadModel(model)}
                        disabled={isBusy || (!pro && !free)}
                        title={!pro && !free ? "Part of Pro" : isBusy ? "Wait for the current download to finish" : undefined}
                      >
                        Download
                      </Btn>
                    )
                  )}
                </Row>
              );
            })}
          </Section>
          )}
        </>
      )}
    </Page>
  );
}
