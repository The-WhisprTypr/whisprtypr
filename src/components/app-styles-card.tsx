import { Monitor, Trash2 } from "@/components/icons";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
import { useAppStore } from "@/store";
import { AI_FORMATTING_STYLES, type AppStyleChoice, type AppStyles } from "@/types";
import { useState } from "react";

const KINDS: { id: "chat" | "ai" | "code" | "email"; name: string; examples: string }[] = [
  { id: "chat", name: "Chat", examples: "Slack, Teams, Discord, WhatsApp" },
  { id: "ai", name: "AI assistants", examples: "ChatGPT, Claude, Gemini" },
  { id: "code", name: "Code", examples: "VS Code, Cursor, JetBrains, terminals" },
  { id: "email", name: "Email", examples: "Outlook, Gmail, Apple Mail" },
];

function StyleSelect({ label, value, onChange }: { label: string; value: AppStyleChoice; onChange: (style: AppStyleChoice) => void }) {
  return (
    <Select value={value} onValueChange={(v) => onChange(v as AppStyleChoice)}>
      <SelectTrigger
        aria-label={label}
        className="w-40 h-8 px-2.5 text-xs bg-canvas rounded-lg border border-hairline text-ink focus:outline-none focus:border-primary shrink-0"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="default" className="text-xs">Same as above</SelectItem>
        {AI_FORMATTING_STYLES.map((s) => (
          <SelectItem key={s.id} value={s.id} className="text-xs">{s.name}</SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}

/** Lets each kind of application have a style of its own. */
export function AppStylesCard() {
  const { settings, updateSettings } = useAppStore();
  const styles = settings.appStyles;
  const [app, setApp] = useState("");
  const update = (change: Partial<AppStyles>) => updateSettings({ appStyles: { ...styles, ...change } });

  const add = () => {
    const name = app.trim();
    if (!name || styles.own.some((o) => o.app.toLowerCase() === name.toLowerCase())) return;
    update({ own: [...styles.own, { app: name, style: "clean" }] });
    setApp("");
  };

  return (
    <section className="paper-card">
      <div className="flex items-center gap-2.5">
        <div className="icon-plate">
          <Monitor className="h-3.5 w-3.5 text-primary" />
        </div>
        <div className="min-w-0 flex-1">
          <p className="eyebrow-uppercase text-ink-mid">By application</p>
          <h3 className="title-md text-ink mt-0.5">Adapt to the app</h3>
        </div>
        <Switch
          aria-label="Adapt to the app"
          checked={styles.enabled}
          onCheckedChange={(enabled) => update({ enabled })}
          className="shrink-0"
        />
      </div>
      <p className="body-sm text-body-muted mt-2 leading-relaxed">
        A Slack message and an email don't read the same. Whisprtypr looks at which window you are
        writing in and picks the style for it. That stays on your computer.
      </p>

      {styles.enabled && (
        <>
          <div className="divide-y divide-hairline-soft mt-3">
            {KINDS.map((kind) => (
              <div key={kind.id} className="flex items-center gap-3 py-2.5">
                <div className="min-w-0 flex-1">
                  <p className="body-sm-strong text-ink">{kind.name}</p>
                  <p className="caption text-body-muted mt-0.5">{kind.examples}</p>
                </div>
                <StyleSelect label={`Style for ${kind.name}`} value={styles[kind.id]} onChange={(style) => update({ [kind.id]: style })} />
              </div>
            ))}
            {styles.own.map((own, index) => (
              <div key={own.app} className="flex items-center gap-3 py-2.5">
                <p className="body-sm-strong text-ink min-w-0 flex-1 truncate">{own.app}</p>
                <StyleSelect
                  label={`Style for ${own.app}`}
                  value={own.style}
                  onChange={(style) => update({ own: styles.own.map((o, i) => (i === index ? { ...o, style } : o)) })}
                />
                <button
                  type="button"
                  onClick={() => update({ own: styles.own.filter((_, i) => i !== index) })}
                  className="text-body-muted hover:text-destructive p-1 rounded-md shrink-0 cursor-pointer"
                  aria-label={`Remove ${own.app}`}
                >
                  <Trash2 className="h-3 w-3" />
                </button>
              </div>
            ))}
          </div>

          <div className="flex items-end gap-2 mt-2">
            <div className="flex-1 space-y-1">
              <Label htmlFor="own-app" className="caption-strong text-ink-mid">Another app or website</Label>
              <Input
                id="own-app"
                value={app}
                onChange={(e) => setApp(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") add();
                }}
                placeholder="e.g. Notion"
                className="paper-input h-9"
                style={{ borderRadius: "8px" }}
              />
            </div>
            <Button type="button" onClick={add} className="paper-button-outline size-md cursor-pointer" style={{ height: "2.25rem" }}>
              Add
            </Button>
          </div>
          <p className="caption text-body-muted mt-2.5">
            Websites are recognised by the title of the browser window. On Linux this needs an X11
            session.
          </p>
        </>
      )}
    </section>
  );
}
