import { Btn, Choice, Section } from "@/components/page";
import { HotkeyRow } from "@/components/settings/hotkey";
import { useAppStore } from "@/store";
import { big, Step } from "./setup-wizard";

export function KeyStep({ onNext }: { onNext: () => void }) {
  const { settings, updateSettings } = useAppStore();
  const hold = settings.hotkeyMode === "push-to-talk";
  return (
    <Step
      at={3}
      title="Which key do you want to use?"
      text="It works in every app. On the next page you can try it."
      next={<Btn kind="main" className={big} onClick={onNext}>Continue</Btn>}
    >
      <Section>
        <Choice
          name="How the key works"
          value={settings.hotkeyMode}
          onChange={(hotkeyMode) => updateSettings({ hotkeyMode })}
          options={[
            { id: "push-to-talk", title: "Hold it while I talk", text: "Let go and the text is typed. Good for short messages." },
            { id: "toggle", title: "Press to start, press to stop", text: "Your hands are free. Good for longer texts." },
          ]}
        />
      </Section>
      <Section>
        <HotkeyRow key={settings.hotkeyMode} of={hold ? "pushToTalkKey" : "toggleKey"} title="Key" />
      </Section>
    </Step>
  );
}
