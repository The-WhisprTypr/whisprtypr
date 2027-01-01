import { AppTab } from "@/components/settings/app-tab";
import { DictationTab } from "@/components/settings/dictation-tab";
import { HelpTab } from "@/components/settings/help-tab";
import { LicenseTab } from "@/components/settings/license-tab";
import { TextTab } from "@/components/settings/text-tab";
import { TranslationTab } from "@/components/settings/translation-tab";
import { Page, Tabs } from "@/components/page";
import { useEffect, useState } from "react";

const TABS = [
  ["dictation", "Dictation"],
  ["text", "Text"],
  ["translation", "Translation"],
  ["app", "App"],
  ["license", "License"],
  ["help", "Help"],
] as const;
export type SettingsTab = (typeof TABS)[number][0];

/** Every setting that is not about models, words or AI. `start` opens a tab, for links from elsewhere. */
export function SettingsView({ start, onLicenseChange }: { start: SettingsTab; onLicenseChange?: () => void }) {
  const [tab, setTab] = useState<SettingsTab>(start);
  useEffect(() => setTab(start), [start]);

  return (
    <Page title="Settings" tabs={<Tabs label="Settings" value={tab} onChange={setTab} options={TABS} />}>
      {tab === "dictation" && <DictationTab />}
      {tab === "text" && <TextTab />}
      {tab === "translation" && <TranslationTab />}
      {tab === "app" && <AppTab />}
      {tab === "license" && <LicenseTab onLicenseChange={onLicenseChange} />}
      {tab === "help" && <HelpTab />}
    </Page>
  );
}
