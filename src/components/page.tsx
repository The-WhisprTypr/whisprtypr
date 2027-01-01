/**
 * The building blocks of every screen. A page has one title, sections with a plain heading, and
 * rows: what it is on the left, the control on the right.
 */
import { Check, AlertCircle, Loader2 } from "@/components/icons";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
import { cn } from "@/lib/utils";
import { useAppStore } from "@/store";
import { createContext, useContext, useId, type ButtonHTMLAttributes, type ReactNode } from "react";

export function Page({ title, text, actions, tabs, children }: { title: string; text?: ReactNode; actions?: ReactNode; tabs?: ReactNode; children: ReactNode }) {
  return (
    <div className="h-full overflow-y-auto bg-canvas" data-page="">
      <div className="mx-auto w-full max-w-[760px] px-6 pt-7 pb-14">
        <header className="flex items-start justify-between gap-4 mb-6">
          <div className="min-w-0">
            <h1 className="text-[22px] leading-7 font-semibold tracking-[-0.02em] text-ink">{title}</h1>
            {text && <p className="text-[14px] leading-5 text-body-muted mt-1">{text}</p>}
          </div>
          {actions && <div className="flex items-center gap-2 shrink-0">{actions}</div>}
        </header>
        {tabs && <div className="mb-6">{tabs}</div>}
        <div className="space-y-8">{children}</div>
      </div>
    </div>
  );
}

/** A heading and one card of rows. */
export function Section({ title, text, action, plain, children }: { title?: string; text?: ReactNode; action?: ReactNode; plain?: boolean; children: ReactNode }) {
  return (
    <section>
      {(title || action) && (
        <div className="flex items-end justify-between gap-4 mb-2.5">
          <div className="min-w-0">
            {title && <h2 className="text-[15px] leading-5 font-semibold text-ink">{title}</h2>}
            {text && <p className="text-[13px] leading-[18px] text-body-muted mt-0.5">{text}</p>}
          </div>
          {action}
        </div>
      )}
      {plain ? children : <div className="rounded-xl border border-hairline bg-white divide-y divide-hairline-soft overflow-hidden">{children}</div>}
    </section>
  );
}

/** The title of a row names the control next to it. */
const RowLabel = createContext<string | undefined>(undefined);

export function Row({ title, text, pro, children, below, className }: { title: ReactNode; text?: ReactNode; pro?: boolean; children?: ReactNode; below?: ReactNode; className?: string }) {
  const id = useId();
  return (
    <div className={cn("px-4 py-3", className)}>
      <div className="flex items-center justify-between gap-5 min-h-8">
        <div className="min-w-0">
          <p id={id} className="text-[14px] leading-5 font-medium text-ink flex items-center gap-2">
            {title}
            {pro && <ProTag />}
          </p>
          {text && <p className="text-[13px] leading-[18px] text-body-muted mt-0.5">{text}</p>}
        </div>
        {children && (
          <RowLabel.Provider value={id}>
            <div className="flex items-center gap-2 shrink-0">{children}</div>
          </RowLabel.Provider>
        )}
      </div>
      {below && <div className="mt-3">{below}</div>}
    </div>
  );
}

/** Marks what the free plan does not include. Shows nothing to people who have Pro. */
export function ProTag() {
  const pro = useAppStore((s) => s.pro);
  return pro ? null : <Tag accent>Pro</Tag>;
}

export function Tag({ children, accent }: { children: ReactNode; accent?: boolean }) {
  return (
    <span className={cn("text-[11px] leading-4 font-medium px-1.5 rounded-[5px] whitespace-nowrap", accent ? "bg-primary/10 text-[#b83800]" : "bg-canvas-soft text-body")}>
      {children}
    </span>
  );
}

export function Toggle({ checked, onChange, disabled, label }: { label?: string; checked: boolean; onChange: (on: boolean) => void; disabled?: boolean }) {
  return <Switch aria-label={label} aria-labelledby={useContext(RowLabel)} checked={checked} onCheckedChange={onChange} disabled={disabled} className="cursor-pointer" />;
}

export function Pick<T extends string>({ value, onChange, options, label, disabled, className }: {
  value: T; onChange: (value: T) => void; options: readonly (readonly [T, string])[]; label?: string; disabled?: boolean; className?: string;
}) {
  const row = useContext(RowLabel);
  return (
    <Select value={value} onValueChange={(v) => onChange(v as T)} disabled={disabled}>
      <SelectTrigger aria-label={label} aria-labelledby={label ? undefined : row} className={cn("h-8 min-w-36 max-w-60 rounded-lg border-hairline bg-white px-2.5 text-[13px] text-ink cursor-pointer shadow-none", className)}>
        <SelectValue />
      </SelectTrigger>
      <SelectContent className="max-h-72">
        {options.map(([id, name]) => <SelectItem key={id} value={id} className="text-[13px]">{name}</SelectItem>)}
      </SelectContent>
    </Select>
  );
}

/** One of several, each with a line that says what happens. */
export function Choice<T extends string>({ name, value, onChange, options }: {
  name: string; value: T; onChange: (value: T) => void; options: { id: T; title: string; text: string; pro?: boolean }[];
}) {
  return (
    <div role="radiogroup" aria-label={name}>
      {options.map((option) => (
        <label key={option.id} className="flex items-start gap-3 px-4 py-3 cursor-pointer border-t border-hairline-soft first:border-t-0 hover:bg-canvas-soft/50 has-[:focus-visible]:bg-canvas-soft">
          <input type="radio" name={name} checked={value === option.id} onChange={() => onChange(option.id)} className="mt-[3px] h-4 w-4 accent-primary shrink-0 cursor-pointer" />
          <span className="min-w-0">
            <span className="text-[14px] leading-5 font-medium text-ink flex items-center gap-2">{option.title}{option.pro && <ProTag />}</span>
            <span className="block text-[13px] leading-[18px] text-body-muted mt-0.5">{option.text}</span>
          </span>
        </label>
      ))}
    </div>
  );
}

export function Tabs<T extends string>({ value, onChange, options, label }: { value: T; onChange: (value: T) => void; options: readonly (readonly [T, string])[]; label: string }) {
  return (
    <div role="tablist" aria-label={label} className="flex gap-5 border-b border-hairline overflow-x-auto">
      {options.map(([id, name]) => (
        <button
          key={id}
          role="tab"
          aria-selected={value === id}
          onClick={() => onChange(id)}
          className={cn(
            "pb-2.5 -mb-px text-[14px] leading-5 border-b-2 whitespace-nowrap cursor-pointer transition-colors",
            value === id ? "border-primary text-ink font-medium" : "border-transparent text-body-muted hover:text-ink",
          )}
        >
          {name}
        </button>
      ))}
    </div>
  );
}

type BtnKind = "main" | "plain" | "quiet" | "danger";

export function Btn({ kind = "plain", busy, children, className, disabled, ...rest }: ButtonHTMLAttributes<HTMLButtonElement> & { kind?: BtnKind; busy?: boolean }) {
  return (
    <button
      type="button"
      disabled={disabled || busy}
      className={cn(
        "inline-flex items-center justify-center gap-1.5 h-8 px-3 rounded-lg text-[13px] leading-none font-medium whitespace-nowrap cursor-pointer transition-colors outline-none focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-offset-1 disabled:opacity-50 disabled:cursor-not-allowed",
        kind === "main" && "bg-primary text-white hover:bg-[#e64700]",
        kind === "plain" && "border border-hairline bg-white text-ink hover:bg-canvas-soft",
        kind === "quiet" && "px-2 text-body-muted hover:text-ink hover:bg-canvas-soft",
        kind === "danger" && "border border-hairline bg-white text-destructive hover:bg-destructive/5",
        className,
      )}
      {...rest}
    >
      {busy && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
      {children}
    </button>
  );
}

export function IconBtn({ label, danger, children, ...rest }: ButtonHTMLAttributes<HTMLButtonElement> & { label: string; danger?: boolean }) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      className={cn("inline-flex h-8 w-8 items-center justify-center rounded-lg text-body-muted cursor-pointer transition-colors outline-none focus-visible:ring-2 focus-visible:ring-primary disabled:opacity-50 disabled:cursor-not-allowed hover:bg-canvas-soft", danger ? "hover:text-destructive" : "hover:text-ink")}
      {...rest}
    >
      {children}
    </button>
  );
}

export function Notice({ kind = "info", children, action }: { kind?: "info" | "error" | "good"; children: ReactNode; action?: ReactNode }) {
  return (
    <div role={kind === "error" ? "alert" : "status"} className={cn("flex items-center justify-between gap-4 rounded-xl px-4 py-2.5 text-[13px] leading-[18px]", kind === "error" ? "bg-destructive/5 text-destructive" : "bg-canvas-soft text-ink")}>
      <span className="flex items-start gap-2 min-w-0">
        {kind === "error" && <AlertCircle className="h-4 w-4 mt-px shrink-0" />}
        {kind === "good" && <Check className="h-4 w-4 mt-px shrink-0 text-[#078a54]" />}
        <span className="min-w-0 break-words">{children}</span>
      </span>
      {action && <span className="flex items-center gap-2 shrink-0">{action}</span>}
    </div>
  );
}

export function Progress({ percent }: { percent: number }) {
  return (
    <div role="progressbar" aria-valuenow={Math.round(percent)} aria-valuemin={0} aria-valuemax={100} className="h-1.5 w-full rounded-full bg-canvas-soft overflow-hidden">
      <div className="h-full rounded-full bg-primary transition-[width] duration-300" style={{ width: `${percent}%` }} />
    </div>
  );
}

export function Empty({ title, text, action }: { title: string; text: ReactNode; action?: ReactNode }) {
  return (
    <div className="px-6 py-12 text-center">
      <p className="text-[15px] font-semibold text-ink">{title}</p>
      <p className="text-[13px] leading-[18px] text-body-muted mt-1 max-w-sm mx-auto">{text}</p>
      {action && <div className="mt-4 flex justify-center gap-2">{action}</div>}
    </div>
  );
}

/** Text fields look the same everywhere. */
export const field = "w-full h-9 rounded-lg border border-hairline bg-white px-3 text-[14px] text-ink placeholder:text-body-muted/70 outline-none focus:border-primary focus:ring-2 focus:ring-primary/20 disabled:opacity-50";

/** The keys of a shortcut, as keys. */
export function Keys({ of }: { of: string }) {
  return (
    <span className="inline-flex items-center gap-1" aria-label={of}>
      {of.split("+").map((key) => (
        <kbd key={key} className="rounded-md border border-hairline border-b-2 bg-white px-1.5 py-0.5 font-sans text-[12px] leading-4 font-medium text-ink">{key}</kbd>
      ))}
    </span>
  );
}

/** The calm panel at the top of a page: its main thing in large type, and what can be changed about it. */
export function Hero({ pill, dot = "off", title, text, side, children }: { pill?: ReactNode; dot?: "off" | "good" | "on" | "wait"; title: ReactNode; text?: ReactNode; side?: ReactNode; children?: ReactNode }) {
  return (
    <section className="rounded-2xl border border-hairline bg-canvas-soft p-6">
      <div className="flex items-start justify-between gap-5">
        <div className="min-w-0 flex-1">
          {pill && (
            <span role="status" className="mb-5 inline-flex h-7 max-w-full items-center gap-1.5 rounded-full border border-hairline bg-white px-2.5 text-[13px] font-medium text-ink">
              <span className={cn("h-2 w-2 shrink-0 rounded-full", { off: "bg-[#b9ae9d]", good: "bg-[#078a54]", on: "bg-primary animate-pulse", wait: "bg-[#e0a100]" }[dot])} />
              <span className="truncate">{pill}</span>
            </span>
          )}
          <h2 className="flex flex-wrap items-center gap-x-3 gap-y-2 text-[30px] leading-10 font-semibold tracking-[-0.03em] text-ink break-words">{title}</h2>
          {text && <p className="mt-2 text-[15px] leading-6 text-body">{text}</p>}
        </div>
        {side && <div className="flex shrink-0 items-center gap-2">{side}</div>}
      </div>
      {children && <div className="mt-6">{children}</div>}
    </section>
  );
}

/** A shortcut in the size of a heading. */
export function BigKeys({ of }: { of: string }) {
  return (
    <span className="inline-flex flex-wrap items-center gap-1.5" role="img" aria-label={of}>
      {of.split("+").map((name) => (
        <kbd key={name} className="rounded-[10px] border border-hairline bg-white px-3 py-1 font-sans text-[19px] leading-7 font-semibold tracking-normal text-ink shadow-[0_3px_0_#e3dacb]">{name}</kbd>
      ))}
    </span>
  );
}

const BARS = 72;
/** A voice at rest. It moves, in orange, while there is something to hear. */
export function Wave({ state }: { state: "off" | "on" | "busy" }) {
  return (
    <div aria-hidden="true" className="flex h-20 items-center justify-between">
      {Array.from({ length: BARS }, (_, i) => {
        const size = Math.abs(Math.sin(i * 0.41) * Math.sin(i * 0.13 + 0.6)) * 0.8 + Math.abs(Math.sin(i * 2.3)) * 0.2;
        return <span key={i} className={cn("w-[3px] rounded-full transition-colors duration-300", state === "on" ? "home-wave bg-primary" : state === "busy" ? "bg-[#ffb694]" : "bg-[#d9cfc0]")} style={{ height: `${8 + size * 92}%`, animationDelay: `${-((i * 137) % 900)}ms` }} />;
      })}
    </div>
  );
}

/** What was said, and what is written. */
export function BeforeAfter({ said, written }: { said: string; written: string }) {
  return (
    <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 rounded-xl border border-hairline bg-white px-4 py-3.5 text-[15px] leading-6">
      <dt className="text-[13px] text-body-muted">You say</dt>
      <dd className="text-body-muted">{said}</dd>
      <dt className="text-[13px] text-body-muted">It writes</dt>
      <dd className="font-medium text-ink">{written}</dd>
    </dl>
  );
}
