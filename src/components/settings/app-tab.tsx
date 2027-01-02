import { Confirm } from "@/components/confirm";
import { Btn, Notice, Progress, Row, Section, Toggle } from "@/components/page";
import { useToast } from "@/hooks/use-toast";
import { factoryReset } from "@/lib/data-management";
import { errorText } from "@/lib/errors";
import { setAutoStart } from "@/lib/preferences-api";
import { checkForUpdates, downloadAndInstallUpdate, getCurrentVersion, relaunchApp, type UpdateStatus } from "@/lib/updater-api";
import { previewUsageStats } from "@/lib/usage-api";
import { openUrl } from "@/lib/utils";
import { reportError } from "@/lib/voice-api";
import { useAppStore } from "@/store";
import { useEffect, useState } from "react";

export function AppTab() {
  const { settings, updateSettings, initializeFromDb, setCurrentSetupStep, setSetupComplete } = useAppStore();
  const { success: toastSuccess } = useToast();
  const [problem, setProblem] = useState<string | null>(null);
  const [resetting, setResetting] = useState(false);

  const failed = (message: string, error: unknown, action: string) => {
    console.error(message, error);
    setProblem(message);
    reportError("configuration", errorText(error), "error", { userAction: action }).catch(console.error);
  };

  return (
    <>
      {problem && <Notice kind="error">{problem}</Notice>}
      <Updates />
      <Section title="On this computer">
        <Row title="Start with the computer" text="It waits quietly until you press the key">
          <Toggle
            checked={settings.autoStartOnBoot}
            onChange={async (autoStartOnBoot) => {
              setProblem(null);
              try {
                await setAutoStart(autoStartOnBoot);
                updateSettings({ autoStartOnBoot });
              } catch (error) {
                failed("This could not be changed. Your system may not allow it.", error, "Change autostart setting");
              }
            }}
          />
        </Row>
        <Row title="Keep running when I close the window" text="You find it next to the clock. Without this, closing the window ends dictation.">
          <Toggle checked={settings.minimizeToTray} onChange={(minimizeToTray) => updateSettings({ minimizeToTray })} />
        </Row>
        <Row title="Send error reports" text="What broke and the app version. Never your voice or your texts.">
          <Toggle checked={settings.diagnosticsEnabled} onChange={(diagnosticsEnabled) => updateSettings({ diagnosticsEnabled })} />
        </Row>
        <UsageStats />
      </Section>
      <Section title="Start over">
        <Row title="Run the set-up again" text="Your settings, history and models stay">
          <Btn onClick={() => { setCurrentSetupStep(0); setSetupComplete(false); }}>Run set-up</Btn>
        </Row>
        <Row title="Reset the app" text="Deletes your history, settings, words, snippets and saved keys. Your license and models stay.">
          <Confirm
            title="Reset the app?"
            text="Your history, settings, words, snippets and saved keys are deleted. Your license and downloaded models stay. This cannot be undone."
            yes="Reset"
            onYes={async () => {
              setResetting(true);
              setProblem(null);
              try {
                await factoryReset();
                await initializeFromDb();
                toastSuccess("The app was reset");
              } catch (error) {
                failed("The app could not be reset.", error, "Reset app data");
              } finally {
                setResetting(false);
              }
            }}
          >
            <Btn kind="danger" busy={resetting}>Reset</Btn>
          </Confirm>
        </Row>
      </Section>
    </>
  );
}

function UsageStats() {
  const { settings, updateSettings } = useAppStore();
  const [sent, setSent] = useState<string | null>(null);

  const show = async () => {
    if (sent) return setSent(null);
    const ping = await previewUsageStats().catch(() => null);
    setSent(ping ? JSON.stringify(ping, null, 2) : "This could not be read.");
  };

  return (
    <Row
      title="Share anonymous numbers"
      text="Once a day: the version, your system, your plan, the speech model and which features are on. If you turn it off, what was sent is deleted."
      below={sent && <pre className="overflow-x-auto rounded-lg bg-canvas-soft p-3 text-[12px] leading-[18px] text-ink">{sent}</pre>}
    >
      <Btn kind="quiet" onClick={show}>{sent ? "Hide" : "See it"}</Btn>
      <Toggle checked={settings.usageStats === "on"} onChange={(on) => updateSettings({ usageStats: on ? "on" : "off" })} />
    </Row>
  );
}

function Updates() {
  const { settings, updateSettings } = useAppStore();
  const [version, setVersion] = useState("");
  const [status, setStatus] = useState<UpdateStatus>({ status: "idle" });

  useEffect(() => {
    getCurrentVersion().then(setVersion).catch(console.error);
  }, []);

  const run = async (work: () => Promise<UpdateStatus>) => {
    try {
      setStatus(await work());
    } catch (error) {
      setStatus({ status: "error", message: errorText(error, "The update did not work.") });
    }
  };
  const install = () => {
    setStatus({ status: "downloading", progress: { downloaded: 0, total: null } });
    void run(() => downloadAndInstallUpdate((progress) => setStatus({ status: "downloading", progress })));
  };

  const text = {
    idle: version && `You have version ${version}`,
    checking: "Looking for a new version",
    "not-available": `Version ${version} is the newest`,
    available: status.status === "available" ? `Version ${status.info.version} is out` : "",
    downloading: "Downloading. Keep the app open.",
    ready: "Installed. It is used after a restart.",
    error: version && `You have version ${version}`,
  }[status.status];

  return (
    <Section title="Updates">
      <Row
        title={`Whisprtypr ${version}`}
        text={text}
        below={
          status.status === "downloading" ? (
            <Progress percent={status.progress.total ? (status.progress.downloaded / status.progress.total) * 100 : 5} />
          ) : (
            status.status === "error" && <Notice kind="error">{status.message}</Notice>
          )
        }
      >
        <Btn kind="quiet" onClick={() => openUrl("https://www.whisprtypr.app/changelog")}>What's new</Btn>
        {status.status === "available" ? (
          <Btn kind="main" onClick={install}>Install</Btn>
        ) : status.status === "ready" ? (
          <Btn kind="main" onClick={() => run(async () => { await relaunchApp(); return status; })}>Restart</Btn>
        ) : (
          status.status !== "downloading" && (
            <Btn busy={status.status === "checking"} onClick={() => { setStatus({ status: "checking" }); void run(checkForUpdates); }}>Check now</Btn>
          )
        )}
      </Row>
      <Row title="Look for updates every day" text="You are asked before anything is installed">
        <Toggle checked={settings.autoCheckForUpdates} onChange={(autoCheckForUpdates) => updateSettings({ autoCheckForUpdates })} />
      </Row>
    </Section>
  );
}
