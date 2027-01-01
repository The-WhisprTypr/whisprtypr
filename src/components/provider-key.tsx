import { Btn, field, Notice, Row, Tag } from "@/components/page";
import { dictationError } from "@/lib/errors";
import { openUrl } from "@/lib/utils";
import { useState } from "react";

export interface Provider {
  id: string;
  name: string;
  text: string;
  placeholder: string;
  /** Where to get a key. Empty for a server of one's own, which needs an address instead. */
  keyUrl: string;
}
interface Saved { configured: boolean; masked_key: string; base_url?: string | null; custom_model?: string | null }

interface ProviderKeyProps {
  provider: Provider;
  saved?: Saved;
  /** This one is used now. */
  inUse?: boolean;
  onUse?: () => void;
  save: (key: string, baseUrl: string | null, model: string | null) => Promise<void>;
  remove: () => Promise<void>;
  test: (key: string | null, baseUrl: string | null, model: string | null) => Promise<string>;
}

/** A service the user has a key for. Closed until they want to set it up. */
export function ProviderKey({ provider, saved, inUse, onUse, save, remove, test }: ProviderKeyProps) {
  const own = !provider.keyUrl;
  const [open, setOpen] = useState(false);
  const [key, setKey] = useState("");
  const [address, setAddress] = useState(saved?.base_url ?? (own ? "http://localhost:8000/v1" : ""));
  const [model, setModel] = useState(saved?.custom_model ?? "");
  const [busy, setBusy] = useState<"save" | "test" | "remove" | null>(null);
  const [result, setResult] = useState<{ ok: boolean; text: string } | null>(null);
  const ready = Boolean(saved?.configured);

  const run = async (what: "save" | "test" | "remove", work: () => Promise<string | null>) => {
    setBusy(what);
    setResult(null);
    try {
      const text = await work();
      setResult(text ? { ok: true, text } : null);
    } catch (error) {
      setResult({ ok: false, text: dictationError(error) });
    } finally {
      setBusy(null);
    }
  };
  const values = [own ? address : saved?.base_url ?? null, own ? model : saved?.custom_model ?? null] as const;

  return (
    <Row
      title={<>{provider.name}{inUse ? <Tag accent>In use</Tag> : ready ? <Tag>Connected</Tag> : null}</>}
      text={provider.text}
      below={
        open && (
          <form
            className="space-y-3"
            onSubmit={(event) => {
              event.preventDefault();
              if (!key.trim() && !ready && !own) {
                setResult({ ok: false, text: "Enter a key first." });
                return;
              }
              void run("save", async () => {
                await save(key, ...values);
                setKey("");
                return "Saved.";
              });
            }}
          >
            {own && (
              <div className="grid grid-cols-2 gap-3">
                <label className="text-[13px] text-ink">Address<input value={address} onChange={(e) => setAddress(e.target.value)} className={`${field} mt-1`} /></label>
                <label className="text-[13px] text-ink">Model name<input value={model} onChange={(e) => setModel(e.target.value)} placeholder="As your server calls it" className={`${field} mt-1`} /></label>
              </div>
            )}
            <label className="block text-[13px] text-ink">
              <span className="flex justify-between">
                {own ? "Key, if your server wants one" : "API key"}
                {provider.keyUrl && <button type="button" onClick={() => openUrl(provider.keyUrl)} className="text-[#b83800] hover:underline cursor-pointer">Get a key</button>}
              </span>
              <input type="password" autoComplete="off" value={key} onChange={(e) => setKey(e.target.value)} placeholder={saved?.masked_key ? `Saved: ${saved.masked_key}` : provider.placeholder} className={`${field} mt-1`} />
            </label>
            {result && <Notice kind={result.ok ? "good" : "error"}>{result.text}</Notice>}
            <div className="flex items-center gap-2">
              <Btn kind="main" type="submit" busy={busy === "save"} disabled={busy !== null}>Save</Btn>
              <Btn busy={busy === "test"} disabled={busy !== null} onClick={() => run("test", () => test(key || null, ...values))}>Test</Btn>
              {ready && <Btn kind="quiet" className="ml-auto hover:text-destructive" busy={busy === "remove"} disabled={busy !== null} onClick={() => run("remove", async () => { await remove(); return null; })}>Remove key</Btn>}
            </div>
          </form>
        )
      }
    >
      {ready && !inUse && onUse && <Btn onClick={onUse}>Use</Btn>}
      <Btn kind={ready ? "quiet" : "plain"} aria-expanded={open} onClick={() => setOpen(!open)}>{open ? "Close" : ready ? "Edit" : "Connect"}</Btn>
    </Row>
  );
}
