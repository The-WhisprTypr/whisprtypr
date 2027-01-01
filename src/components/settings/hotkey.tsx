import { BigKeys, Btn, Hero, Keys, Notice, Row } from "@/components/page";
import { hotkeyProblem, useHotkeyCapture } from "@/lib/hotkey-capture";
import { useAppStore } from "@/store";
import { useEffect, useState, type ReactNode } from "react";

type HotkeyField = "pushToTalkKey" | "toggleKey" | "translationHotkey";

const NAMES: Record<HotkeyField, string> = { pushToTalkKey: "dictation key", toggleKey: "dictation key", translationHotkey: "translation key" };

/** Shows a shortcut and records a new one. */
export function HotkeyRow({ of, title, hero }: { of: HotkeyField; title: string; hero?: { before: string; after: string; children: ReactNode } }) {
  const { settings, updateSettings } = useAppStore();
  const [left, setLeft] = useState(0);
  const [problem, setProblem] = useState<string | null>(null);
  const recording = left > 0;

  useHotkeyCapture(recording, {
    onCancel: () => setLeft(0),
    onCapture: async (hotkey) => {
      setLeft(0);
      // Holding and pressing are never active together, so only dictation and translation can clash.
      const dictation = settings.hotkeyMode === "push-to-talk" ? "pushToTalkKey" : "toggleKey";
      const other: HotkeyField | null = of === "translationHotkey" ? dictation : settings.translationEnabled ? "translationHotkey" : null;
      const found = await hotkeyProblem(hotkey, other ? { [NAMES[other]]: settings[other] } : {});
      setProblem(found);
      if (!found) updateSettings({ [of]: hotkey });
    },
  });

  // Give up when no key is pressed.
  useEffect(() => {
    if (!recording) return;
    const timer = window.setTimeout(() => setLeft((n) => n - 1), 1000);
    return () => window.clearTimeout(timer);
  }, [left, recording]);

  if (hero) {
    return (
      <Hero
        title={recording ? "Press the new keys now" : <>{hero.before}<BigKeys of={settings[of]} />{hero.after}</>}
        text={recording ? `Ctrl, Alt, Shift or Win/Cmd with another key, or a function key. ${left} seconds left.` : "Works in every app."}
        side={<Btn kind={recording ? "main" : "plain"} onClick={() => { setProblem(null); setLeft(recording ? 0 : 8); }}>{recording ? "Cancel" : "Change key"}</Btn>}
      >
        {problem && <div className="mb-4"><Notice kind="error">{problem}</Notice></div>}
        {hero.children}
      </Hero>
    );
  }

  return (
    <Row
      title={title}
      text={recording ? `Press the new keys now (${left})` : "Ctrl, Alt, Shift or Win/Cmd with another key, or a function key"}
      below={problem && <Notice kind="error">{problem}</Notice>}
    >
      {!recording && <Keys of={settings[of]} />}
      <Btn kind={recording ? "main" : "plain"} onClick={() => { setProblem(null); setLeft(recording ? 0 : 8); }}>{recording ? "Cancel" : "Change"}</Btn>
    </Row>
  );
}
