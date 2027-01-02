import { AiFormattingView } from "@/components/ai-formatting-view";
import type { Page } from "@/components/dashboard-sidebar";
import { HistoryView } from "@/components/history-view";
import { MeetingsView } from "@/components/meetings-view";
import { ModelsView } from "@/components/models-view";
import { OverviewView } from "@/components/overview-view";
import { SettingsView, type SettingsTab } from "@/components/settings-view";
import { TranscribeView } from "@/components/transcribe-view";
import { VocabularyView } from "@/components/vocabulary-view";

interface MainViewProps {
  currentPage: Page;
  onLicenseChange?: () => void;
  onNavigate: (page: string) => void;
}

const SETTINGS: Partial<Record<Page, SettingsTab>> = { settings: "dictation", license: "license", help: "help", advanced: "app" };

export function MainView({ currentPage, onLicenseChange, onNavigate }: MainViewProps) {
  const tab = SETTINGS[currentPage];
  if (tab) return <SettingsView start={tab} onLicenseChange={onLicenseChange} />;
  switch (currentPage) {
    case "history": return <HistoryView />;
    case "transcribe": return <TranscribeView onNavigate={onNavigate} />;
    case "meetings": return <MeetingsView onNavigate={onNavigate} />;
    case "models": return <ModelsView />;
    case "vocabulary": return <VocabularyView />;
    case "ai-formatting": return <AiFormattingView onNavigate={onNavigate} />;
    default: return <OverviewView onNavigate={onNavigate} />;
  }
}
