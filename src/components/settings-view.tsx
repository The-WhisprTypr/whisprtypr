import {
    AlertCircle,
    BookText,
    Circle,
    Clipboard,
    Code,
    Globe,
    Keyboard,
    Maximize2,
    MessageSquare,
    Mic,
    Monitor,
    Power,
    RefreshCw,
    Sparkles,
    Type,
    Volume2,
    Wand2,
    Waves,
    Zap,
} from "@/components/icons";
import { Label } from "@/components/ui/label";
import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
    SelectValue,
} from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
import { useToast } from "@/hooks/use-toast";
import { setAutoStart } from "@/lib/preferences-api";
import { cn } from "@/lib/utils";
import { hideRecordingOverlay, reportError } from "@/lib/voice-api";
import { useAppStore } from "@/store";
import { useEffect, useState } from "react";

import { MicrophonePicker } from "@/components/microphone-picker";
import { hotkeyProblem, useHotkeyCapture } from "@/lib/hotkey-capture";
import { errorText } from "@/lib/errors";
import { Logo } from "@/components/logo";
import { LANGUAGE_NAMES } from "@/types";
import { GRAMMAR_DIALECT_LABELS, type GrammarDialect } from "@/types";

type HotkeyField = "pushToTalkKey" | "toggleKey" | "translationHotkey";

const HOTKEY_LABELS: Record<HotkeyField, string> = {
  pushToTalkKey: "Push to talk key",
  toggleKey: "Toggle key",
  translationHotkey: "Translation hotkey",
};

interface SettingsViewProps {
  onClose: () => void;
}

export function SettingsView(_props: SettingsViewProps) {
  const { settings, updateSettings } = useAppStore();
  const { error: toastError } = useToast();

  const [capturing, setCapturing] = useState<HotkeyField | null>(null);
  const [recordingSecondsLeft, setRecordingSecondsLeft] = useState(0);
  const [hotkeyError, setHotkeyError] = useState<string | null>(null);
  const [settingsError, setSettingsError] = useState<string | null>(null);

  useHotkeyCapture(capturing !== null, {
    onCancel: () => setCapturing(null),
    onCapture: async (hotkey) => {
      const field = capturing;
      setCapturing(null);
      if (!field) return;

      const others = Object.fromEntries(
        (Object.keys(HOTKEY_LABELS) as HotkeyField[])
          // Push to talk and toggle are never active together.
          .filter((other) => other !== field)
          .filter((other) => field === "translationHotkey" || other === "translationHotkey")
          .filter((other) => other !== "translationHotkey" || settings.translationEnabled)
          .map((other) => [HOTKEY_LABELS[other], settings[other]]),
      );
      const problem = await hotkeyProblem(hotkey, others);
      setHotkeyError(problem);
      if (!problem) updateSettings({ [field]: hotkey });
    },
  });

  // Give up when no key is pressed.
  useEffect(() => {
    if (!capturing) return;
    setRecordingSecondsLeft(8);
    const interval = window.setInterval(() => setRecordingSecondsLeft((left) => left - 1), 1000);
    return () => window.clearInterval(interval);
  }, [capturing]);
  useEffect(() => {
    if (recordingSecondsLeft <= 0) setCapturing(null);
  }, [recordingSecondsLeft]);

  const hotkeyField = (field: HotkeyField) => (
    <HotkeyCaptureField
      label={HOTKEY_LABELS[field]}
      value={settings[field]}
      isRecording={capturing === field}
      secondsLeft={recordingSecondsLeft}
      onRecord={() => {
        setHotkeyError(null);
        setRecordingSecondsLeft(8);
        setCapturing(field);
      }}
    />
  );

  const powerUps = [
    settings.showRecordingOverlay,
    settings.playAudioFeedback,
    settings.postProcessingEnabled,
    settings.voiceCommandsEnabled,
    settings.grammarCheckEnabled,
    settings.codeDictationEnabled,
    settings.liveTypingEnabled,
  ];
  const activeCount = powerUps.filter(Boolean).length;

  return (
    <div className="flex h-full flex-col overflow-hidden bg-canvas">
      {/* ─── HEADER ─── */}
      <div className="shrink-0 border-b border-hairline">
        <div className="@container max-w-[1280px] mx-auto w-full px-4 sm:px-6 xl:px-10 py-3 sm:py-4">
          <p className="eyebrow-uppercase text-ink-mid">Settings</p>
<h1
              className="display-sm text-ink mt-1"
            >
              Tune Whisprtypr to your <span className="text-primary">workflow</span>.
            </h1>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto">
        <div className="@container max-w-[1280px] mx-auto w-full px-4 sm:px-6 xl:px-10 py-4 xl:py-5 space-y-4 xl:space-y-5">
          {settingsError && (
            <div className="p-3 rounded-md border border-destructive/30 bg-destructive/5 flex items-center gap-2.5 text-destructive">
              <AlertCircle className="h-4 w-4 shrink-0" />
              <span className="body-sm">{settingsError}</span>
            </div>
          )}

          {/* ─── HERO STATUS BAND — Dark coffee-ink ─── */}
          <section className="hero-band-dark">
            <div className="grid grid-cols-1 @xl:grid-cols-[1.4fr_1fr] gap-4 @xl:gap-6 p-4 sm:p-5 @xl:p-6 items-start @xl:items-center">
              <div className="min-w-0">
                <p className="eyebrow-uppercase text-primary mb-2">
                  <span className="inline-flex items-center gap-2">
                    <Circle className="h-1.5 w-1.5 fill-primary text-primary" />
                    Personalized
                  </span>
                </p>
                <h2
                  className="display-md text-on-dark"
                >
                  {activeCount} of {powerUps.length} power-ups <span className="text-primary">active</span>.
                </h2>
                <p className="body-sm text-on-dark-soft mt-2 max-w-xl">
                  Configure hotkeys, transcription behavior, and how Whisprtypr shows up on your desktop.
                </p>
              </div>

              <div className="product-ui-card-dark w-full">
                <div className="flex items-center gap-2.5 mb-3">
                  <div className="icon-plate-dark">
                    <Keyboard className="h-3.5 w-3.5 text-on-dark" />
                  </div>
                  <div className="min-w-0">
                    <p className="caption-strong text-on-dark">Current hotkey</p>
                    <p className="caption text-on-dark-soft mt-0.5 truncate">
                      {settings.hotkeyMode === "push-to-talk" ? settings.pushToTalkKey : settings.toggleKey}
                    </p>
                  </div>
                </div>
                <div className="flex items-center justify-between gap-2 pt-3 border-t" style={{ borderColor: '#36342e' }}>
                  <span className="caption text-on-dark-muted">Mode</span>
                  <span className="caption-strong text-on-dark">
                    {settings.hotkeyMode === "push-to-talk" ? "Push to talk" : "Toggle"}
                  </span>
                </div>
              </div>
            </div>
          </section>

          {/* ─── HOTKEY SETTINGS — Cream surface ─── */}
          <section className="card-feature-cream">
            <div className="flex items-center gap-2.5 mb-4">
              <div className="min-w-0">
                <p className="eyebrow-uppercase text-ink-mid">Hotkey</p>
                <h3
                  className="title-md text-ink mt-0.5"
                >
                  Recording shortcuts
                </h3>
              </div>
            </div>

            <div className="space-y-3.5">
              <div className="space-y-1.5">
                <Label className="eyebrow-uppercase text-ink-mid">Recording mode</Label>
                <Select
                  value={settings.hotkeyMode}
                  onValueChange={(value: "push-to-talk" | "toggle") =>
                    updateSettings({ hotkeyMode: value })
                  }
                >
                  <SelectTrigger
                    className="paper-input border border-hairline h-9 cursor-pointer"
                    style={{ background: '#ffffff', borderRadius: '8px' }}
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="push-to-talk">Push to talk</SelectItem>
                    <SelectItem value="toggle">Toggle</SelectItem>
                  </SelectContent>
                </Select>
                <p className="caption text-body-muted">
                  {settings.hotkeyMode === "push-to-talk"
                    ? "Hold the key to record, release to stop."
                    : "Press once to start, press again to stop."}
                </p>
              </div>

              <div className="h-px bg-hairline-soft" />

              <div className="grid grid-cols-1 min-[520px]:grid-cols-2 gap-3">
                {hotkeyField("pushToTalkKey")}
                {hotkeyField("toggleKey")}
              </div>
              {hotkeyError ? (
                <p className="caption text-destructive" role="alert">{hotkeyError}</p>
              ) : (
                <p className="caption text-body-muted">
                  Combine Ctrl, Alt, Shift or Win/Cmd with a key, or use a function key. Esc cancels.
                </p>
              )}
            </div>
          </section>

          {/* ─── TRANSLATION SETTINGS — Cream surface ─── */}
          <section className="card-feature-cream">
            <div className="flex items-center gap-2.5 mb-4">
              <div className="min-w-0">
                <p className="eyebrow-uppercase text-ink-mid">Translation</p>
                <h3
                  className="title-md text-ink mt-0.5"
                >
                  Dictation translation
                </h3>
              </div>
            </div>

            <div className="space-y-3.5">
              <SettingRow
                icon={<Globe className="h-3.5 w-3.5" />}
                iconClass={settings.translationEnabled ? "bg-primary/10 text-primary" : ""}
                title="Enable translation"
                proOnly
                description="Dictate in one language and paste the text in another"
                checked={settings.translationEnabled}
                onChange={(checked) => updateSettings({ translationEnabled: checked })}
              />

              {settings.translationEnabled && (
                <>
                  <div className="h-px bg-hairline-soft" />

                  {hotkeyField("translationHotkey")}

                  <div className="grid grid-cols-1 min-[520px]:grid-cols-2 gap-3">
                    <div className="space-y-1.5">
                      <Label className="eyebrow-uppercase text-ink-mid">Source language</Label>
                      <Select
                        value={settings.translationSourceLanguage}
                        onValueChange={(value) =>
                          updateSettings({ translationSourceLanguage: value })
                        }
                      >
                        <SelectTrigger
                          className="paper-input border border-hairline h-9 cursor-pointer"
                          style={{ background: '#ffffff', borderRadius: '8px' }}
                        >
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent className="max-h-60">
                          {Object.entries(LANGUAGE_NAMES)
                            .filter(([code]) => code !== "auto")
                            .map(([code, name]) => (
                              <SelectItem key={code} value={code}>
                                {name}
                              </SelectItem>
                            ))}
                        </SelectContent>
                      </Select>
                      <p className="caption text-body-muted">
                        Language you will speak in
                      </p>
                    </div>

                    <div className="space-y-1.5">
                      <Label className="eyebrow-uppercase text-ink-mid">Target language</Label>
                      <Select
                        value={settings.translationTargetLanguage}
                        onValueChange={(value) =>
                          updateSettings({ translationTargetLanguage: value })
                        }
                      >
                        <SelectTrigger
                          className="paper-input border border-hairline h-9 cursor-pointer"
                          style={{ background: '#ffffff', borderRadius: '8px' }}
                        >
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent className="max-h-60">
                          {Object.entries(LANGUAGE_NAMES)
                            .filter(([code]) => code !== "auto")
                            .map(([code, name]) => (
                              <SelectItem key={code} value={code}>
                                {name}
                              </SelectItem>
                            ))}
                        </SelectContent>
                      </Select>
                      <p className="caption text-body-muted">
                        Language to translate to
                      </p>
                    </div>
                  </div>

                  <div className="space-y-1.5">
                    <Label className="eyebrow-uppercase text-ink-mid">
                      MyMemory API key (optional)
                    </Label>
                    <input
                      type="password"
                      className="paper-input border border-hairline h-9 w-full px-3 py-1.5 text-sm"
                      style={{ background: '#ffffff', borderRadius: '8px' }}
                      placeholder="Leave empty for free tier (5,000 chars/day)"
                      value={settings.translationApiKey}
                      onChange={(e) =>
                        updateSettings({ translationApiKey: e.target.value })
                      }
                    />
                    <p className="caption text-body-muted">
                      Optional: add your own key for higher limits.
                    </p>
                  </div>
                </>
              )}
            </div>
          </section>

          {/* ─── RECORDING — White surface ─── */}
          <section className="paper-card">
            <div className="flex items-center gap-2.5 mb-3">
              <div className="min-w-0">
                <p className="eyebrow-uppercase text-ink-mid">Recording</p>
                <h3
                  className="title-md text-ink mt-0.5"
                >
                  Recording behavior
                </h3>
              </div>
            </div>

            <div className="divide-y divide-hairline-soft">
              <div className="grid grid-cols-[auto_1fr_auto] gap-2.5 sm:gap-3 items-center pb-2.5">
                <div className="icon-plate">
                  <Mic className="h-3.5 w-3.5" />
                </div>
                <div className="min-w-0">
                  <Label className="body-sm-strong text-ink">Microphone</Label>
                  <p className="caption text-body-muted mt-0.5">Used from the next recording on</p>
                </div>
                <MicrophonePicker className="w-[220px]" />
              </div>
              <SettingRow
                icon={<Waves className="h-3.5 w-3.5" />}
                iconClass={settings.showRecordingOverlay ? "bg-primary/10 text-primary" : ""}
                title="Recording overlay"
                description="Show animated pill while recording"
                checked={settings.showRecordingOverlay}
                onChange={async (checked) => {
                  if (!checked) {
                    hideRecordingOverlay().catch((err) => {
                      console.warn("Failed to hide recording overlay:", err);
                    });
                  }
                  updateSettings({ showRecordingOverlay: checked });
                }}
              />
              {settings.showRecordingOverlay && (
                <div className="grid grid-cols-[auto_1fr_auto] gap-2.5 sm:gap-3 items-center py-2.5">
                  <div className="icon-plate">
                    <Maximize2 className="h-3.5 w-3.5" />
                  </div>
                  <div className="min-w-0">
                    <Label className="body-sm-strong text-ink cursor-pointer">Overlay position</Label>
                    <p className="caption text-body-muted mt-0.5">Where the recording pill appears on screen</p>
                  </div>
                  <Select
                    value={settings.recordingOverlayPosition}
                    onValueChange={(value: "top-left" | "top-center" | "top-right" | "bottom-left" | "bottom-center" | "bottom-right") =>
                      updateSettings({ recordingOverlayPosition: value })
                    }
                  >
                    <SelectTrigger className="paper-input border border-hairline h-9 w-[140px] cursor-pointer" style={{ background: '#ffffff', borderRadius: '8px' }}>
                    <SelectValue placeholder="Top center" />
                    </SelectTrigger>
                    <SelectContent>
                      <SelectItem value="top-left">Top left</SelectItem>
                      <SelectItem value="top-center">Top center</SelectItem>
                      <SelectItem value="top-right">Top right</SelectItem>
                      <SelectItem value="bottom-left">Bottom left</SelectItem>
                      <SelectItem value="bottom-center">Bottom center</SelectItem>
                      <SelectItem value="bottom-right">Bottom right</SelectItem>
                    </SelectContent>
                  </Select>
                </div>
              )}
              <SettingRow
                icon={<Volume2 className="h-3.5 w-3.5" />}
                iconClass={settings.playAudioFeedback ? "bg-primary/10 text-primary" : ""}
                title="Audio feedback"
                description="Play sound when recording starts/stops"
                checked={settings.playAudioFeedback}
                onChange={(checked) => updateSettings({ playAudioFeedback: checked })}
              />
            </div>
          </section>

          {/* ─── SYSTEM — White surface ─── */}
          <section className="paper-card">
            <div className="flex items-center gap-2.5 mb-3">
              <div className="min-w-0">
                <p className="eyebrow-uppercase text-ink-mid">System</p>
                <h3
                  className="title-md text-ink mt-0.5"
                >
                  System behavior
                </h3>
              </div>
            </div>

            <div className="divide-y divide-hairline-soft">
              <SettingRow
                icon={<Power className="h-3.5 w-3.5" />}
                iconClass={settings.autoStartOnBoot ? "bg-primary/10 text-primary" : ""}
                title="Start on boot"
                description="Launch Whisprtypr when system starts"
                checked={settings.autoStartOnBoot}
                onChange={async (checked) => {
                  try {
                    setSettingsError(null);
                    await setAutoStart(checked);
                    updateSettings({ autoStartOnBoot: checked });
                  } catch (err) {
                    const message = errorText(err);
                    console.error("Failed to set autostart:", err);
                    setSettingsError("Could not change Start on Boot.");
                    toastError(
                      "Settings error",
                      "Failed to change autostart setting",
                    );
                    await reportError("configuration", message, "error", {
                      userAction: "Change autostart setting",
                    }).catch(console.error);
                  }
                }}
              />
              <SettingRow
                icon={<Monitor className="h-3.5 w-3.5" />}
                iconClass={settings.minimizeToTray ? "bg-primary/10 text-primary" : ""}
                title="Minimize to tray"
                description="Keep running in system tray when closed"
                checked={settings.minimizeToTray}
                onChange={(checked) => updateSettings({ minimizeToTray: checked })}
              />
            </div>
          </section>

          {/* ─── UPDATES — White surface ─── */}
          <section className="paper-card">
            <div className="flex items-center gap-2.5 mb-3">
              <div className="min-w-0">
                <p className="eyebrow-uppercase text-ink-mid">Updates</p>
                <h3
                  className="title-md text-ink mt-0.5"
                >
                  Software updates
                </h3>
              </div>
            </div>

            <div className="divide-y divide-hairline-soft">
              <SettingRow
                icon={<RefreshCw className="h-3.5 w-3.5" />}
                iconClass={settings.autoCheckForUpdates ? "bg-primary/10 text-primary" : ""}
                title="Check for updates automatically"
                description="Check daily and notify you before downloading or installing anything."
                checked={settings.autoCheckForUpdates}
                onChange={(checked) => updateSettings({ autoCheckForUpdates: checked })}
              />
            </div>
          </section>

          {/* ─── PROCESSING — White surface ─── */}
          <section className="paper-card">
            <div className="flex items-center gap-2.5 mb-3">
              <div className="min-w-0">
                <p className="eyebrow-uppercase text-ink-mid">Processing</p>
                <h3
                  className="title-md text-ink mt-0.5"
                >
                  Text processing
                </h3>
              </div>
            </div>

            <div className="divide-y divide-hairline-soft">
              <SettingRow
                icon={<Sparkles className="h-3.5 w-3.5" />}
                iconClass={settings.postProcessingEnabled ? "bg-primary/10 text-primary" : ""}
                title="Smart text processing"
                description='Capitals, "new line", web addresses and your vocabulary'
                checked={settings.postProcessingEnabled}
                onChange={(checked) => updateSettings({ postProcessingEnabled: checked })}
              />
              <SettingRow
                icon={<Wand2 className="h-3.5 w-3.5" />}
                iconClass={settings.removeFillersEnabled ? "bg-primary/10 text-primary" : ""}
                title="Leave out fillers"
                description='No more "um", "uh" or "I I think". In nine languages, on your computer.'
                checked={settings.removeFillersEnabled}
                onChange={(checked) =>
                  updateSettings(
                    checked
                      ? { removeFillersEnabled: true, postProcessingEnabled: true }
                      : { removeFillersEnabled: false },
                  )
                }
              />
              <div>
                <SettingRow
                  icon={<Type className="h-3.5 w-3.5" />}
                  iconClass={settings.spokenPunctuationEnabled ? "bg-primary/10 text-primary" : ""}
                  title="Spoken punctuation"
                  description='Say "comma", "Komma" or "virgule" and get the mark itself'
                  checked={settings.spokenPunctuationEnabled}
                  onChange={(checked) =>
                    updateSettings(
                      checked
                        ? { spokenPunctuationEnabled: true, postProcessingEnabled: true }
                        : { spokenPunctuationEnabled: false },
                    )
                  }
                />
                {settings.spokenPunctuationEnabled && (
                  <p className="caption text-body-muted pb-3">
                    Works in English, German, French, Spanish, Italian, Portuguese, Dutch, Polish and
                    Russian, in the language you dictate in. After a word like "the" or "a" it stays a
                    word: "the last period".
                  </p>
                )}
              </div>
              <SettingRow
                icon={<Zap className="h-3.5 w-3.5" />}
                iconClass={settings.voiceCommandsEnabled ? "bg-primary/10 text-primary" : ""}
                title="Voice commands"
                proOnly
                description='Say "undo that", "select all" or "press enter" on its own to use the keys'
                checked={settings.voiceCommandsEnabled}
                onChange={(checked) => updateSettings({ voiceCommandsEnabled: checked })}
              />
              <SettingRow
                icon={<Code className="h-3.5 w-3.5" />}
                iconClass={settings.codeDictationEnabled ? "bg-primary/10 text-primary" : ""}
                title="Code dictation"
                proOnly
                description='For programming: "function get user" → getUser(), "index dot ts" → @index.ts'
                checked={settings.codeDictationEnabled}
                onChange={(checked) =>
                  updateSettings(
                    // It is part of text processing, so it cannot work without it.
                    checked
                      ? { codeDictationEnabled: true, postProcessingEnabled: true }
                      : { codeDictationEnabled: false },
                  )
                }
              />
              <SettingRow
                icon={<BookText className="h-3.5 w-3.5" />}
                iconClass={settings.grammarCheckEnabled ? "bg-primary/10 text-primary" : ""}
                title="Grammar check"
                description="Fix small slips in English text, offline (Harper). Other languages and names stay as spoken."
                checked={settings.grammarCheckEnabled}
                onChange={(checked) => updateSettings({ grammarCheckEnabled: checked })}
              />
            </div>

            {settings.grammarCheckEnabled && (
              <div className="pt-3">
                <Label className="caption-strong text-ink block mb-1.5">
                  Grammar dialect
                </Label>
                <Select
                  value={settings.grammarCheckDialect ?? "american"}
                  onValueChange={(val) =>
                    updateSettings({ grammarCheckDialect: val as GrammarDialect })
                  }
                >
                  <SelectTrigger className="w-full h-8 px-2.5 text-xs bg-canvas rounded-lg border border-hairline text-ink focus:outline-none focus:border-primary">
                    <SelectValue placeholder="Select dialect" />
                  </SelectTrigger>
                  <SelectContent>
                    {(Object.entries(GRAMMAR_DIALECT_LABELS) as [GrammarDialect, string][]).map(
                      ([value, label]) => (
                        <SelectItem key={value} value={value} className="text-xs">
                          {label}
                        </SelectItem>
                      )
                    )}
                  </SelectContent>
                </Select>
              </div>
            )}
          </section>

          {/* ─── OUTPUT — White surface ─── */}
          <section className="paper-card">
            <div className="flex items-center gap-2.5 mb-3">
              <div className="min-w-0">
                <p className="eyebrow-uppercase text-ink-mid">Output</p>
                <h3
                  className="title-md text-ink mt-0.5"
                >
                  Output behavior
                </h3>
              </div>
            </div>

            <div className="divide-y divide-hairline-soft">
              <div>
                <SettingRow
                  icon={<Mic className="h-3.5 w-3.5" />}
                  iconClass={settings.liveTypingEnabled ? "bg-primary/10 text-primary" : ""}
                  title="Type while speaking"
                  proOnly
                  description="Words appear at the cursor as you say them. Works with local models."
                  checked={settings.liveTypingEnabled}
                  onChange={(checked) =>
                    updateSettings(
                      // Held keys would turn typed text into shortcuts, so recording has to start
                      // and stop with a press.
                      checked
                        ? { liveTypingEnabled: true, livePreviewEnabled: false, clipboardMode: false, hotkeyMode: "toggle" }
                        : { liveTypingEnabled: false },
                    )
                  }
                />
                {settings.liveTypingEnabled && (
                  <p className="caption text-body-muted pb-3">
                    {settings.selectedModelId.startsWith("cloud:")
                      ? "Not in use now, because a cloud model is selected. Choose a local model to use it."
                      : settings.hotkeyMode === "push-to-talk"
                        ? "With push to talk, the words appear when you release the key. Set the recording mode to Toggle to see them as you speak."
                        : `Press ${settings.toggleKey} to start and again to stop. Grammar check, voice commands, code dictation and AI formatting need whole sentences, so they are skipped.`}
                  </p>
                )}
              </div>
              <div>
                <SettingRow
                  icon={<MessageSquare className="h-3.5 w-3.5" />}
                  iconClass={settings.livePreviewEnabled ? "bg-primary/10 text-primary" : ""}
                  title="Preview while speaking"
                  proOnly
                  description="The recording pill shows your words first. They are typed when you stop."
                  checked={settings.livePreviewEnabled}
                  onChange={(checked) =>
                    updateSettings(
                      checked
                        ? { livePreviewEnabled: true, liveTypingEnabled: false, showRecordingOverlay: true }
                        : { livePreviewEnabled: false },
                    )
                  }
                />
                {settings.livePreviewEnabled && (
                  <p className="caption text-body-muted pb-3">
                    {settings.selectedModelId.startsWith("cloud:")
                      ? "Not in use now, because a cloud model is selected. Choose a local model to use it."
                      : "A quick first reading. The finished text is read again as a whole, so it can differ a little."}
                  </p>
                )}
              </div>
              <SettingRow
                icon={<Clipboard className="h-3.5 w-3.5" />}
                iconClass={settings.clipboardMode ? "bg-primary/10 text-primary" : ""}
                title="Clipboard mode"
                description="Copy text to clipboard instead of typing at cursor"
                checked={settings.clipboardMode}
                onChange={(checked) =>
                  updateSettings(
                    checked
                      ? { clipboardMode: true, liveTypingEnabled: false }
                      : { clipboardMode: false },
                  )
                }
              />
            </div>
          </section>

          {/* ─── APP INFO FOOTER — Dark coffee-ink band ─── */}
          <section className="hero-band-dark">
            <div className="flex flex-col items-center text-center p-5 sm:p-6 gap-2">
              <Logo size="sm" />
              <p className="caption text-on-dark-soft">
                Speak at the speed of thought.
              </p>
              <div className="h-px w-10 my-0.5" style={{ background: "#36342e" }} />
              <p className="caption text-on-dark-muted">
                © {new Date().getFullYear()} Whisprtypr · All rights reserved
              </p>
            </div>
          </section>
        </div>
      </div>
    </div>
  );
}

interface SettingRowProps {
  icon: React.ReactNode;
  iconClass?: string;
  title: string;
  description: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
  isLast?: boolean;
  /** Part of Pro: marked on the free plan. */
  proOnly?: boolean;
}

function SettingRow({
  icon,
  iconClass = "",
  title,
  description,
  checked,
  onChange,
  proOnly = false,
}: SettingRowProps) {
  const pro = useAppStore((s) => s.pro);
  return (
    <div className="grid grid-cols-[auto_1fr_auto] gap-2.5 sm:gap-3 items-center py-2.5 first:pt-0 last:pb-0">
      <div className={cn("icon-plate", iconClass)}>{icon}</div>
      <div className="min-w-0">
        <Label className="body-sm-strong text-ink cursor-pointer">
          {title}
          {proOnly && !pro && (
            <span className="caption-strong text-primary bg-primary/10 px-2 py-0.5 rounded-full ml-2">
              Pro
            </span>
          )}
        </Label>
        <p className="caption text-body-muted mt-0.5">{description}</p>
      </div>
      <Switch checked={checked} onCheckedChange={onChange} className="shrink-0" />
    </div>
  );
}

interface HotkeyCaptureFieldProps {
  label: string;
  value: string;
  isRecording: boolean;
  secondsLeft: number;
  onRecord: () => void;
}

function HotkeyCaptureField({
  label,
  value,
  isRecording,
  secondsLeft,
  onRecord,
}: HotkeyCaptureFieldProps) {
  return (
    <div className="space-y-1.5">
      <Label className="eyebrow-uppercase text-ink-mid">{label}</Label>
      <div className="flex items-stretch gap-2">
        <div
          className={cn(
            "relative flex-1 min-w-0 rounded-md transition-all flex items-center justify-between gap-2 px-3 py-2 overflow-hidden",
            isRecording ? "border-2 border-primary" : "border border-hairline"
          )}
          style={{ background: '#ffffff' }}
        >
          {/* Pulsing recording background */}
          {isRecording && (
            <div
              aria-hidden
              className="absolute inset-0 pointer-events-none"
              style={{
                background:
                  "linear-gradient(90deg, rgba(255,79,0,0.06), rgba(255,79,0,0.12), rgba(255,79,0,0.06))",
                animation: "shimmer 1.6s linear infinite",
                backgroundSize: "200% 100%",
              }}
            />
          )}

          {isRecording ? (
            <span className="relative z-10 flex items-center gap-2 min-w-0">
              <span className="relative flex h-2 w-2 shrink-0">
                <span className="absolute inset-0 rounded-full bg-primary opacity-60 animate-ping" />
                <span className="relative h-2 w-2 rounded-full bg-primary" />
              </span>
              <span className="body-sm-strong text-primary truncate">
                Press the new keys...
              </span>
              <span className="caption text-body-muted shrink-0 ml-auto tabular-nums">
                {secondsLeft}s
              </span>
            </span>
          ) : (
            <code
              className="relative z-10 font-mono text-ink truncate body-sm-strong"
            >
              {value}
            </code>
          )}
        </div>

        <button
          className={cn(
            "shrink-0 px-3.5 py-2 text-sm rounded-md transition-colors cursor-pointer disabled:cursor-not-allowed",
            isRecording
              ? "border border-hairline bg-canvas-soft text-body-muted"
              : "border border-ink bg-canvas text-ink hover:bg-canvas-soft"
          )}
          onClick={onRecord}
          disabled={isRecording}
        >
          {isRecording ? "Listening" : "Change"}
        </button>
      </div>
    </div>
  );
}