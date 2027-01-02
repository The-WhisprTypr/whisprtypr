import { Logo } from "@/components/logo";
import { Btn } from "@/components/page";
import { cn } from "@/lib/utils";
import { useAppStore } from "@/store";
import type { ReactNode } from "react";
import { KeyStep } from "./key-step";
import { MicrophoneStep } from "./microphone-step";
import { ModelStep } from "./model-step";
import { PlanStep } from "./plan-step";
import { TryStep } from "./try-step";
import { TRY_STEP } from "@/hooks/use-hotkey";

const STEPS = ["Start", "Microphone", "Model", "Key", "Try it"];

export function SetupWizard() {
  const { currentSetupStep, nextSetupStep, setSetupComplete, selectedModel } = useAppStore();
  // Without a model there is nothing to try.
  if (currentSetupStep === TRY_STEP && selectedModel?.downloaded) return <TryStep onNext={() => setSetupComplete(true)} />;
  switch (currentSetupStep) {
    case 1: return <MicrophoneStep onNext={nextSetupStep} />;
    case 2: return <ModelStep onNext={nextSetupStep} />;
    case 3: return <KeyStep onNext={nextSetupStep} />;
    // An older version had more steps. Whoever was in the middle of them starts again.
    default: return <PlanStep onNext={() => useAppStore.getState().setCurrentSetupStep(1)} />;
  }
}

/** One question per screen, the answer button always in the same place. */
export function Step({ at, title, text, next, children }: { at: number; title: string; text: string; next: ReactNode; children: ReactNode }) {
  const prevSetupStep = useAppStore((s) => s.prevSetupStep);
  return (
    <div className="flex h-full flex-col bg-canvas">
      <header className="shrink-0 flex items-center justify-between px-6 py-4">
        <Logo size="sm" />
        <ol className="flex items-center gap-2" aria-label="Steps">
          {STEPS.map((name, i) => (
            <li key={name} aria-current={i === at ? "step" : undefined} className={cn("h-1.5 rounded-full transition-all", i === at ? "w-6 bg-primary" : i < at ? "w-1.5 bg-primary/50" : "w-1.5 bg-hairline")}>
              <span className="sr-only">{name}</span>
            </li>
          ))}
        </ol>
      </header>
      <div className="flex-1 overflow-y-auto">
        <div className="mx-auto w-full max-w-[560px] px-6 pt-6 pb-10">
          <h1 className="text-[26px] leading-8 font-semibold tracking-[-0.025em] text-ink">{title}</h1>
          <p className="text-[15px] leading-[22px] text-body-muted mt-2">{text}</p>
          <div className="mt-7 space-y-5">{children}</div>
        </div>
      </div>
      <footer className="shrink-0 border-t border-hairline">
        <div className="mx-auto w-full max-w-[560px] px-6 py-4 flex items-center justify-between gap-3">
          {at > 0 ? <Btn kind="quiet" className="h-10 text-[14px]" onClick={prevSetupStep}>Back</Btn> : <span />}
          <div className="flex items-center gap-2">{next}</div>
        </div>
      </footer>
    </div>
  );
}

/** Buttons of the set-up are a size larger than in the app. */
export const big = "h-10 px-5 text-[14px]";
