import {
    AlertCircle,
    Check,
    Info,
    Loader2,
    Mic,
    MicOff,
} from "@/components/icons";
import { cn } from "@/lib/utils";
import { MicrophonePicker } from "@/components/microphone-picker";
import { dictationError } from "@/lib/errors";
import { testMicrophone } from "@/lib/voice-api";
import { useAppStore } from "@/store";
import { useState } from "react";

interface MicrophoneStepProps {
  onNext: () => void;
  onBack: () => void;
}

const STEPS_TOTAL = 4;
const STEP_INDEX = 2;

type TestStatus = "pending" | "testing" | "heard" | "silent" | "failed";

/** Quieter than this for three seconds means nobody was heard. */
const SPEECH_LEVEL = 0.004;

export function MicrophoneStep({ onNext, onBack }: MicrophoneStepProps) {
  const inputDeviceName = useAppStore((s) => s.settings.inputDeviceName);
  const [status, setStatus] = useState<TestStatus>("pending");
  const [micLevel, setMicLevel] = useState(0);
  const [problem, setProblem] = useState("");

  // Uses the same recorder as dictation, so a pass here means dictation will hear you too.
  const runTest = async () => {
    setStatus("testing");
    try {
      const loudest = await testMicrophone(inputDeviceName, (level) =>
        // Speech sits around 0.02 to 0.2; the square root spreads it over the ring.
        setMicLevel(Math.min(100, Math.sqrt(level) * 220)),
      );
      setStatus(loudest >= SPEECH_LEVEL ? "heard" : "silent");
    } catch (error) {
      console.error("Microphone test failed:", error);
      setProblem(dictationError(error));
      setStatus("failed");
    } finally {
      setMicLevel(0);
    }
  };

  const isTesting = status === "testing";

  return (
    <div className="flex h-full flex-col overflow-hidden bg-canvas">
      <div className="flex-1 overflow-y-auto">
        <div className="@container max-w-[1280px] mx-auto w-full px-4 sm:px-6 xl:px-10 py-6 xl:py-10 space-y-6">
          {/* HERO — Dark band */}
          <section className="hero-band-dark">
            <div className="flex flex-col items-center text-center gap-4 p-8 sm:p-10">
              <p className="text-[11px] font-medium tracking-[0.1em] uppercase leading-none text-primary">
                <span className="inline-flex items-center gap-2">
                  <span className="h-1 w-1 rounded-full bg-primary" />
                  Step {STEP_INDEX} of {STEPS_TOTAL}
                </span>
              </p>
              <h2 className="text-[28px] font-medium leading-tight tracking-tight text-on-dark">
                Allow <span className="text-primary">microphone</span> access.
              </h2>
              <p className="text-sm text-on-dark-soft max-w-md leading-relaxed">
                Whisprtypr needs to hear you. We capture audio natively — no cloud calls.
              </p>
            </div>
          </section>

          {/* MIC TEST PANEL */}
          <section className="card-feature-cream">
            <div className="flex items-center gap-3 mb-6">
              <div className="flex items-center justify-center size-8 rounded-full bg-canvas-soft text-ink">
                <Mic className="h-4 w-4" />
              </div>
              <div className="min-w-0 flex-1">
                <p className="text-[11px] font-medium tracking-[0.1em] uppercase leading-none text-ink-mid">Test</p>
                <h3 className="text-[15px] font-semibold tracking-tight text-ink mt-1">
                  Microphone access
                </h3>
              </div>
            </div>

            {/* Mic icon with pulse ring */}
            <div className="flex flex-col items-center justify-center py-6">
              <div className="relative">
                <div
                  className={cn(
                    "h-28 w-28 rounded-full flex items-center justify-center transition-all",
                    status === "pending" && "bg-canvas-soft text-ink",
                    (isTesting || status === "heard") && "bg-primary/10 text-primary",
                    (status === "silent" || status === "failed") &&
                      "bg-destructive/10 text-destructive",
                  )}
                  style={{
                    boxShadow: isTesting
                      ? `0 0 0 ${micLevel / 3}px rgba(255, 79, 0, 0.25)`
                      : "none",
                  }}
                >
                  {status === "heard" ? (
                    <Check className="h-12 w-12" />
                  ) : status === "silent" || status === "failed" ? (
                    <MicOff className="h-12 w-12" />
                  ) : (
                    <Mic className="h-12 w-12" />
                  )}
                </div>
              </div>

              {isTesting && (
                <p className="text-xs text-body-muted mt-5 animate-pulse">
                  Say something...
                </p>
              )}

              {status === "heard" && (
                <p className="text-xs font-semibold text-primary mt-5 flex items-center gap-1.5">
                  <Check className="h-4 w-4" />
                  We can hear you
                </p>
              )}
            </div>

            <div className="space-y-1.5 mb-4">
              <p className="text-xs font-semibold text-ink">Microphone</p>
              <MicrophonePicker className="w-full" />
            </div>

            {(status === "silent" || status === "failed") && (
              <div className="p-4 rounded-md border flex items-start gap-3 border-[#cf202f]/30 bg-[#cf202f]/5" role="alert">
                <AlertCircle className="h-5 w-5 text-destructive shrink-0 mt-0.5" />
                <div className="space-y-1 min-w-0">
                  <p className="text-xs font-semibold text-ink">
                    {status === "silent" ? "We heard nothing" : "The microphone did not start"}
                  </p>
                  <p className="text-xs text-body-muted">
                    {status === "silent"
                      ? "Pick another microphone above, check that it is not muted, and allow microphone access for desktop apps in your system's privacy settings."
                      : problem}
                  </p>
                </div>
              </div>
            )}

            {status === "pending" && (
              <div className="p-4 rounded-md border border-hairline bg-canvas-soft flex items-start gap-3">
                <Info className="h-5 w-5 text-body-muted shrink-0 mt-0.5" />
                <p className="text-xs text-body-muted">
                  The test listens for three seconds. Nothing is saved or sent anywhere.
                </p>
              </div>
            )}

            {/* Action buttons */}
            <div className="flex flex-wrap items-center gap-3 pt-2">
              <button
                onClick={runTest}
                disabled={isTesting}
                className={cn(
                  status === "heard" ? "paper-button-outline" : "paper-button-primary",
                  "cursor-pointer disabled:cursor-not-allowed disabled:opacity-50",
                )}
              >
                {isTesting ? <Loader2 className="h-4 w-4 animate-spin" /> : null}
                {isTesting ? "Listening..." : status === "pending" ? "Test microphone" : "Test again"}
              </button>
            </div>
          </section>
        </div>
      </div>

      {/* STICKY FOOTER */}
      <div className="shrink-0 border-t border-hairline bg-canvas-soft">
        <div className="max-w-[1280px] mx-auto w-full px-4 sm:px-6 xl:px-10 py-4 flex items-center justify-between gap-3 flex-wrap">
          <button
            onClick={onBack}
            className="paper-button-outline cursor-pointer"
          >
            Back
          </button>
          <button
            onClick={onNext}
            disabled={isTesting}
            className={cn(
              status === "heard" ? "paper-button-primary" : "paper-button-outline",
              "cursor-pointer disabled:cursor-not-allowed disabled:opacity-50",
            )}
          >
            {status === "heard" ? "Continue" : "Continue without test"}
          </button>
        </div>
      </div>
    </div>
  );
}