import { FeedbackDialog } from "@/components/feedback-dialog";
import { BookText, Cpu, FileAudio, Headphones, History, LayoutDashboard, MessageSquareHeart, Settings, Sparkles } from "@/components/icons";
import { Logo } from "@/components/logo";
import { cn } from "@/lib/utils";
import { useState } from "react";

/** "license", "help" and "advanced" are tabs of the settings; the tray and older links use these names. */
export type Page =
  | "overview" | "meetings" | "history" | "transcribe" | "models" | "vocabulary" | "ai-formatting" | "settings"
  | "license" | "help" | "advanced";

type Item = { id: Page; label: string; icon: React.ElementType };

const use: Item[] = [
  { id: "overview", label: "Home", icon: LayoutDashboard },
  { id: "meetings", label: "Meetings", icon: Headphones },
  { id: "history", label: "History", icon: History },
  { id: "transcribe", label: "Files", icon: FileAudio },
];
const setUp: Item[] = [
  { id: "models", label: "Models", icon: Cpu },
  { id: "vocabulary", label: "Words & snippets", icon: BookText },
  { id: "ai-formatting", label: "AI clean-up", icon: Sparkles },
  { id: "settings", label: "Settings", icon: Settings },
];

interface SidebarProps {
  currentPage: Page;
  onNavigate: (page: Page) => void;
  pro: boolean;
  /** Days left of a running trial. */
  trialDays?: number;
}

export function DashboardSidebar({ currentPage, onNavigate, pro, trialDays }: SidebarProps) {
  const [writing, setWriting] = useState(false);
  const shown: Page = ["license", "help", "advanced"].includes(currentPage) ? "settings" : currentPage;

  const list = (items: Item[]) => (
    <ul className="space-y-0.5">
      {items.map(({ id, label, icon: Icon }) => {
        const active = shown === id;
        return (
          <li key={id}>
            <button
              onClick={() => onNavigate(id)}
              aria-current={active ? "page" : undefined}
              className={cn(
                "flex w-full items-center gap-2.5 h-9 px-2.5 rounded-lg text-[14px] text-left cursor-pointer transition-colors outline-none focus-visible:ring-2 focus-visible:ring-primary",
                active ? "bg-white text-ink font-medium shadow-[0_0_0_1px_var(--hairline)]" : "text-body hover:text-ink hover:bg-white/60",
              )}
            >
              <Icon className={cn("h-4 w-4 shrink-0", active && "text-primary")} strokeWidth={1.75} />
              <span className="truncate">{label}</span>
            </button>
          </li>
        );
      })}
    </ul>
  );

  return (
    <aside className="flex h-full w-[208px] shrink-0 flex-col bg-canvas-soft border-r border-hairline p-3">
      <div className="px-2 pt-1.5 pb-4"><Logo size="sm" /></div>
      <nav aria-label="Main" className="flex-1 overflow-y-auto">
        {list(use)}
        <div className="h-px bg-hairline my-3 mx-2" />
        {list(setUp)}
      </nav>
      <button onClick={() => setWriting(true)} className="mb-2 flex h-9 w-full items-center gap-2.5 rounded-lg px-2.5 text-left text-[14px] text-body cursor-pointer transition-colors outline-none hover:bg-white/60 hover:text-ink focus-visible:ring-2 focus-visible:ring-primary">
        <MessageSquareHeart className="h-4 w-4 shrink-0" strokeWidth={1.75} />
        Send feedback
      </button>
      <FeedbackDialog open={writing} onOpenChange={setWriting} />
      {trialDays ? (
        <PlanCard title={`${trialDays} ${trialDays === 1 ? "day" : "days"} of Pro left`} action="See plans" onClick={() => onNavigate("license")} />
      ) : !pro ? (
        <PlanCard title="You are on Free" action="See what Pro adds" onClick={() => onNavigate("license")} />
      ) : null}
    </aside>
  );
}

function PlanCard({ title, action, onClick }: { title: string; action: string; onClick: () => void }) {
  return (
    <button onClick={onClick} className="w-full rounded-lg border border-hairline bg-white px-3 py-2.5 text-left cursor-pointer hover:border-primary/50 transition-colors outline-none focus-visible:ring-2 focus-visible:ring-primary">
      <span className="block text-[13px] leading-[18px] font-medium text-ink">{title}</span>
      <span className="block text-[13px] leading-[18px] text-[#b83800]">{action}</span>
    </button>
  );
}
