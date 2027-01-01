import { MicrophonePicker } from "@/components/microphone-picker";
import { Btn, Notice, Row, Section } from "@/components/page";
import { dictationError } from "@/lib/errors";
import { testMicrophone } from "@/lib/voice-api";
import { useAppStore } from "@/store";
import { useState } from "react";
import { big, Step } from "./setup-wizard";

/** Quieter than this for three seconds means nobody was heard. */
const SPEECH_LEVEL = 0.004;
const BARS = 24;

export function MicrophoneStep({ onNext }: { onNext: () => void }) {
  const inputDeviceName = useAppStore((s) => s.settings.inputDeviceName);
  const [status, setStatus] = useState<"new" | "testing" | "heard" | "silent" | "failed">("new");
  const [level, setLevel] = useState(0);
  const [problem, setProblem] = useState("");

  // Uses the same recorder as dictation, so a pass here means dictation will hear you too.
  const test = async () => {
    setStatus("testing");
    try {
      // Speech sits around 0.02 to 0.2; the square root spreads it over the bars.
      const loudest = await testMicrophone(inputDeviceName, (now) => setLevel(Math.min(1, Math.sqrt(now) * 2.2)));
      setStatus(loudest >= SPEECH_LEVEL ? "heard" : "silent");
    } catch (error) {
      console.error("Microphone test failed:", error);
      setProblem(dictationError(error));
      setStatus("failed");
    } finally {
      setLevel(0);
    }
  };
  const heard = status === "heard";

  return (
    <Step
      at={1}
      title="Can we hear you?"
      text="Choose Test and say a sentence. It listens for three seconds and keeps nothing."
      next={
        <>
          {!heard && <Btn kind="quiet" className={big} disabled={status === "testing"} onClick={onNext}>Skip</Btn>}
          {heard ? <Btn kind="main" className={big} onClick={onNext}>Continue</Btn> : <Btn kind="main" className={big} busy={status === "testing"} onClick={test}>{status === "new" ? "Test" : status === "testing" ? "Listening" : "Test again"}</Btn>}
        </>
      }
    >
      <Section>
        <Row title="Microphone"><MicrophonePicker className="h-8 w-64 text-[13px]" /></Row>
        <div className="px-4 py-6 flex items-center justify-center gap-1 h-24" aria-hidden="true">
          {Array.from({ length: BARS }, (_, i) => {
            const shape = 1 - Math.abs(i - (BARS - 1) / 2) / BARS;
            return <span key={i} className={`w-1 rounded-full transition-[height] duration-100 ${status === "testing" || heard ? "bg-primary" : "bg-hairline"}`} style={{ height: `${6 + level * shape * 52 * (0.7 + 0.3 * Math.sin(i * 1.7))}px` }} />;
          })}
        </div>
      </Section>
      {heard && <Notice kind="good">We can hear you.</Notice>}
      {status === "silent" && <Notice kind="error">We heard nothing. Choose another microphone, check that it isn't muted, and allow microphone access in your system's privacy settings.</Notice>}
      {status === "failed" && <Notice kind="error">{problem}</Notice>}
    </Step>
  );
}
