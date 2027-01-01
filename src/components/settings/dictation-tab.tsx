import { MicrophonePicker } from "@/components/microphone-picker";
import { Choice, Notice, Pick, Row, Section, Toggle } from "@/components/page";
import { HotkeyRow } from "@/components/settings/hotkey";
import { hideRecordingOverlay } from "@/lib/voice-api";
import { useAppStore } from "@/store";
import type { AppSettings } from "@/types";

type Arrival = "after" | "preview" | "live" | "clipboard";

const ARRIVALS: Record<Arrival, Partial<AppSettings>> = {
  after: { liveTypingEnabled: false, livePreviewEnabled: false, clipboardMode: false },
  preview: { liveTypingEnabled: false, livePreviewEnabled: true, clipboardMode: false, showRecordingOverlay: true },
  // Held keys would turn typed text into shortcuts, so recording has to start and stop with a press.
  live: { liveTypingEnabled: true, livePreviewEnabled: false, clipboardMode: false, hotkeyMode: "toggle" },
  clipboard: { liveTypingEnabled: false, livePreviewEnabled: false, clipboardMode: true },
};

const PLACES = [
  ["top-left", "Top left"], ["top-center", "Top center"], ["top-right", "Top right"],
  ["bottom-left", "Bottom left"], ["bottom-center", "Bottom center"], ["bottom-right", "Bottom right"],
] as const;

export function DictationTab() {
  const { settings, updateSettings } = useAppStore();
  const arrival: Arrival = settings.clipboardMode ? "clipboard" : settings.liveTypingEnabled ? "live" : settings.livePreviewEnabled ? "preview" : "after";
  const cloud = settings.selectedModelId.startsWith("cloud:");
  const hold = settings.hotkeyMode === "push-to-talk";

  return (
    <>
      <HotkeyRow
        key={settings.hotkeyMode}
        of={hold ? "pushToTalkKey" : "toggleKey"}
        title="Key"
        hero={{
          before: hold ? "Hold" : "Press",
          after: "and talk",
          children: (
            <div className="flex flex-wrap items-center gap-2">
              <Pick label="How the key works" className="h-9" value={settings.hotkeyMode} onChange={(hotkeyMode) => updateSettings({ hotkeyMode })} options={[["push-to-talk", "Hold the key"], ["toggle", "Press the key"]]} />
              <MicrophonePicker className="h-9 w-56 text-[13px]" />
            </div>
          ),
        }}
      />

      <Section title="How your words arrive">
        <Choice<Arrival>
          name="How your words arrive"
          value={arrival}
          onChange={(next) => updateSettings(ARRIVALS[next])}
          options={[
            { id: "after", title: "When I stop", text: "The finished text is typed at the cursor." },
            { id: "preview", title: "Show me first, then type", text: "The recording pill shows your words while you speak. The finished text is typed when you stop.", pro: true },
            { id: "live", title: "Type while I speak", text: "Each word lands at the cursor as you say it. Grammar check, voice commands, code and AI clean-up need whole sentences, so they rest.", pro: true },
            { id: "clipboard", title: "Copy it, I paste it myself", text: "The text goes to the clipboard and nothing is typed." },
          ]}
        />
      </Section>
      {cloud && (arrival === "live" || arrival === "preview") && <Notice>This works with models on your computer. You are using a cloud model, so the text comes when you stop.</Notice>}
      {arrival === "live" && hold && <Notice>While you hold keys down, nothing can be typed. Choose "Press the key" above to see words as you speak.</Notice>}

      <Section title="While recording">
        <Row title="Show the recording pill" text="A small sign that the microphone is on">
          <Toggle
            checked={settings.showRecordingOverlay}
            onChange={(showRecordingOverlay) => {
              if (!showRecordingOverlay) hideRecordingOverlay().catch(console.warn);
              updateSettings({ showRecordingOverlay, ...(!showRecordingOverlay && { livePreviewEnabled: false }) });
            }}
          />
        </Row>
        {settings.showRecordingOverlay && (
          <Row title="Where">
            <Pick value={settings.recordingOverlayPosition} onChange={(recordingOverlayPosition) => updateSettings({ recordingOverlayPosition })} options={PLACES} />
          </Row>
        )}
        <Row title="Play a sound" text="When recording starts and stops">
          <Toggle checked={settings.playAudioFeedback} onChange={(playAudioFeedback) => updateSettings({ playAudioFeedback })} />
        </Row>
      </Section>
    </>
  );
}
