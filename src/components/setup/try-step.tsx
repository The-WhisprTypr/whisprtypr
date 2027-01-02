import { Btn, Choice, Keys, Notice, Row, Section, Toggle } from "@/components/page";
import { ARRIVALS } from "@/lib/arrival";
import { useAppStore } from "@/store";
import { useState } from "react";
import { big, Step } from "./setup-wizard";

/** The key works here already, so people see what they get before the set-up ends. */
export function TryStep({ onNext }: { onNext: () => void }) {
  const { settings, updateSettings, pro, errorMessage } = useAppStore();
  const [chosen] = useState(settings.hotkeyMode);
  const [text, setText] = useState("");
  const hold = settings.hotkeyMode === "push-to-talk";
  const live = settings.liveTypingEnabled;

  return (
    <Step
      at={4}
      title="Try it"
      text="Click into the field and say a few sentences."
      next={
        <Btn
          kind="main"
          className={big}
          onClick={() => {
            if (settings.usageStats === "ask") updateSettings({ usageStats: "off" });
            onNext();
          }}
        >
          Done
        </Btn>
      }
    >
      {pro && (
        <Section>
          <Choice<"live" | "after">
            name="When your words appear"
            value={live ? "live" : "after"}
            onChange={(next) => updateSettings(next === "live" ? ARRIVALS.live : { ...ARRIVALS.after, hotkeyMode: chosen })}
            options={[
              { id: "live", title: "Type while I speak", text: "Each word lands at the cursor as you say it. Press the key to start, and again to stop." },
              { id: "after", title: "Type when I stop", text: "The finished text comes in one go, with grammar check." },
            ]}
          />
        </Section>
      )}
      <div>
        <p className="mb-2.5 flex flex-wrap items-center gap-1.5 text-[14px] leading-5 text-ink">
          {hold ? "Hold" : "Press"} <Keys of={hold ? settings.pushToTalkKey : settings.toggleKey} /> {hold ? "and talk. Let go when you are done." : "and talk. Press it again when you are done."}
        </p>
        <textarea
          autoFocus
          aria-label="Try it here"
          value={text}
          onChange={(e) => setText(e.target.value)}
          placeholder="Your words appear here"
          rows={4}
          className="block w-full resize-none rounded-xl border border-hairline bg-white px-4 py-3 text-[15px] leading-[22px] text-ink placeholder:text-body-muted outline-none focus:border-primary focus:ring-2 focus:ring-primary/20"
        />
      </div>
      {errorMessage && <Notice kind="error">{errorMessage}</Notice>}
      <Section>
        <Row title="Share anonymous numbers" text="Helps us see what is used. Never your voice, your texts or your name. You can change it under Settings, App.">
          <Toggle checked={settings.usageStats === "on"} onChange={(yes) => updateSettings({ usageStats: yes ? "on" : "off" })} />
        </Row>
      </Section>
    </Step>
  );
}
