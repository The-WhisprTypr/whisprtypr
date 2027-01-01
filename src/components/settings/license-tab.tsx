import { Confirm } from "@/components/confirm";
import { Btn, field, Hero, Notice, Row, Section } from "@/components/page";
import { getErrorMessage } from "@/lib/errors";
import { activateLicense, checkLicense, copyLicenseKey, deactivateLicense, describeLicense, getLicense, type LicenseData } from "@/lib/license-api";
import { openUrl } from "@/lib/utils";
import { reportError } from "@/lib/voice-api";
import { useEffect, useState } from "react";

const ADDS = ["Every speech model, small and large", "Words shown or typed while you speak", "Built-in AI clean-up and a style for each app", "Recordings and videos to text", "Voice commands, code dictation and translation"];

export function LicenseTab({ onLicenseChange }: { onLicenseChange?: () => void }) {
  const [license, setLicense] = useState<LicenseData | null>(null);
  const [key, setKey] = useState("");
  const [busy, setBusy] = useState<"activate" | "check" | "deactivate" | null>(null);
  const [message, setMessage] = useState<{ ok: boolean; text: string } | null>(null);

  const run = async (what: NonNullable<typeof busy>, work: () => Promise<LicenseData>, done: (data: LicenseData) => string | null) => {
    setBusy(what);
    setMessage(null);
    try {
      const data = await work();
      setLicense(data);
      const text = done(data);
      setMessage(text ? { ok: true, text } : null);
      onLicenseChange?.();
    } catch (error) {
      const text = getErrorMessage(error);
      setMessage({ ok: false, text });
      reportError("license", text, "error", { userAction: `License: ${what}` }).catch(console.error);
    } finally {
      setBusy(null);
    }
  };

  useEffect(() => {
    getLicense().then(setLicense).catch((error) => setMessage({ ok: false, text: getErrorMessage(error) }));
  }, []);

  if (!license) return message && <Notice kind="error">{message.text}</Notice>;

  const active = license.status === "active";
  const paid = active || license.status === "unconfirmed";
  const devices = license.device_limit
    ? license.devices_used
      ? `In use on ${license.devices_used} of ${license.device_limit} computers`
      : `For ${license.device_limit} computers`
    : license.device_label;

  return (
    <>
      {message && <Notice kind={message.ok ? "good" : "error"}>{message.text}</Notice>}

      <Hero
        pill={active ? "Active" : paid ? "Needs a check" : license.status === "trial" ? "Trial" : "Free, without a limit"}
        dot={active || license.status === "trial" ? "good" : paid ? "wait" : "off"}
        title={active ? `You have ${license.plan ?? "Pro"}` : license.status === "trial" ? "You are trying Pro" : paid ? "Pro" : "You are on Free"}
        text={describeLicense(license)}
        side={paid && (
          <Btn busy={busy === "check"} disabled={busy !== null} onClick={() => run("check", checkLicense, (data) => (data.status === "active" ? "Your license is fine." : null))}>Check now</Btn>
        )}
      />

      {(license.license_key || active) && (
      <Section>
        {license.license_key && (
          <Row title={<span className="font-mono text-[13px]">{license.license_key}</span>} text={devices}>
            <Btn onClick={() => copyLicenseKey().then(() => setMessage({ ok: true, text: "The key is on your clipboard." })).catch((error) => setMessage({ ok: false, text: getErrorMessage(error) }))}>Copy key</Btn>
          </Row>
        )}
        {active && (
          <Row title="Moving to a new computer?" text="Deactivate this one first, so that the key is free again">
            <Confirm title="Deactivate this computer?" text="It goes back to the free plan, and the key can be used on another one." yes="Deactivate" onYes={() => run("deactivate", async () => { await deactivateLicense(); return getLicense(); }, () => "Deactivated. You can use the key on another computer now.")}>
              <Btn kind="danger" busy={busy === "deactivate"} disabled={busy !== null}>Deactivate</Btn>
            </Confirm>
          </Row>
        )}
      </Section>
      )}

      {!active && (
        <Section title="Enter a key" text="You saw it after paying, and it is in the email from Creem." plain>
          <form
            className="flex items-center gap-2"
            onSubmit={(event) => {
              event.preventDefault();
              if (key.trim()) void run("activate", () => activateLicense(key.trim()), (data) => { setKey(""); return describeLicense(data); });
            }}
          >
            <input value={key} onChange={(e) => setKey(e.target.value)} placeholder="Paste your key" aria-label="License key" autoComplete="off" spellCheck={false} className={field} />
            <Btn kind="main" type="submit" className="h-9" busy={busy === "activate"} disabled={!key.trim() || busy !== null}>Activate</Btn>
          </form>
        </Section>
      )}

      {!paid && (
        <Section title="What Pro adds">
          <div className="px-4 py-4">
            <ul className="space-y-1.5 text-[14px] leading-5 text-ink list-disc pl-5 marker:text-primary">{ADDS.map((a) => <li key={a}>{a}</li>)}</ul>
            <div className="flex items-center justify-between gap-4 mt-4">
              <p className="text-[13px] leading-[18px] text-body-muted">Pro is $39 once, for one person. Team is $99 once, for five. No subscription.</p>
              <Btn kind="main" className="h-9" onClick={() => openUrl("https://www.whisprtypr.app/pricing")}>See plans</Btn>
            </div>
          </div>
        </Section>
      )}
    </>
  );
}
