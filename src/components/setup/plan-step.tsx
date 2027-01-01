import { Btn, Choice, field, Notice, Section } from "@/components/page";
import { errorText } from "@/lib/errors";
import { activateLicense, describeLicense, getLicense, hasPro, startTrial, type LicenseData } from "@/lib/license-api";
import { useAppStore } from "@/store";
import { useEffect, useState } from "react";
import { big, Step } from "./setup-wizard";

type Plan = "trial" | "free" | "key";

export function PlanStep({ onNext }: { onNext: () => void }) {
  const setPro = useAppStore((s) => s.setPro);
  const [license, setLicense] = useState<LicenseData | null>(null);
  const [plan, setPlan] = useState<Plan>("trial");
  const [key, setKey] = useState("");
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    getLicense()
      .then((data) => {
        setLicense(data);
        if (data.status !== "not_activated") setPlan("free");
      })
      // Without an answer the trial is still offered, and says itself why it cannot start.
      .catch(console.error);
  }, []);

  const has = license ? hasPro(license.status) : false;
  const canTry = !license || license.status === "not_activated";

  const go = async () => {
    setBusy(true);
    setProblem(null);
    try {
      let pro = has;
      if (!has && plan === "trial") pro = hasPro((await startTrial()).status);
      if (!has && plan === "key") pro = hasPro((await activateLicense(key.trim())).status);
      setPro(pro);
      onNext();
    } catch (error) {
      setProblem(errorText(error, "That did not work. Please try again."));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Step
      at={0}
      title="Talk, and it types"
      text="Hold a key, speak, and your words appear where the cursor is. Three short steps and you are ready."
      next={<Btn kind="main" className={big} busy={busy} disabled={!has && plan === "key" && !key.trim()} onClick={go}>{!has && plan === "trial" ? "Start the trial" : "Continue"}</Btn>}
    >
      {license && has ? (
        <Notice kind="good">{describeLicense(license)}</Notice>
      ) : (
        <Section>
          <Choice<Plan>
            name="Plan"
            value={plan}
            onChange={(next) => { setPlan(next); setProblem(null); }}
            options={[
              ...(canTry ? [{ id: "trial" as const, title: "Try everything for 7 days", text: "No card and no account. After that you stay on the free plan." }] : []),
              { id: "free", title: "Start with the free plan", text: "Dictate without a limit in 75 languages, offline." },
              { id: "key", title: "I have a key", text: "From the email you got after buying Pro or Team." },
            ]}
          />
        </Section>
      )}
      {!has && plan === "key" && <input autoFocus value={key} onChange={(e) => setKey(e.target.value)} placeholder="Paste your key" aria-label="License key" autoComplete="off" spellCheck={false} className={field} />}
      {problem && <Notice kind="error">{problem}</Notice>}
    </Step>
  );
}
