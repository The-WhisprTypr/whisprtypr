import { Clipboard, Trash2 } from "@/components/icons";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import { useToast } from "@/hooks/use-toast";
import { useAppStore } from "@/store";
import { useState } from "react";

const words = (phrase: string) =>
  phrase.toLowerCase().split(/[^\p{L}\p{N}\p{M}']+/u).filter(Boolean);

/** Saved texts: say a phrase and the whole text is written. */
export function SnippetsCard() {
  const { settings, updateSettings } = useAppStore();
  const { error: toastError } = useToast();
  const [phrase, setPhrase] = useState("");
  const [text, setText] = useState("");
  const snippets = settings.snippets;

  const add = () => {
    const said = words(phrase);
    if (said.length === 0 || !text.trim()) {
      toastError("Both fields required", "Enter what you will say and the text to write.");
      return;
    }
    if (said.length === 1) {
      toastError("Use two words or more", `"${phrase.trim()}" would also be replaced in ordinary sentences.`);
      return;
    }
    if (snippets.some((s) => words(s.phrase).join(" ") === said.join(" "))) {
      toastError("Already there", `You have a snippet for "${phrase.trim()}".`);
      return;
    }
    updateSettings({ snippets: [...snippets, { phrase: phrase.trim(), text: text.trimEnd() }] });
    setPhrase("");
    setText("");
  };

  return (
    <section className="paper-card">
      <div className="flex items-center gap-2.5 mb-3">
        <div className="icon-plate">
          <Clipboard className="h-3.5 w-3.5" />
        </div>
        <div className="flex-1 min-w-0">
          <p className="eyebrow-uppercase text-ink-mid">Saved texts</p>
          <h3 className="title-md text-ink mt-0.5">Snippets</h3>
        </div>
      </div>

      <p className="body-sm text-body-muted mb-3 leading-relaxed">
        Say a phrase and a whole text is written: a signature, an address, an answer you give every
        day. It comes out exactly as you saved it.
      </p>

      <div className="space-y-2 mb-3">
        <div className="space-y-1">
          <Label htmlFor="snippet-phrase" className="caption-strong text-ink-mid">You say</Label>
          <Input
            id="snippet-phrase"
            value={phrase}
            onChange={(e) => setPhrase(e.target.value)}
            placeholder="e.g. insert signature"
            className="paper-input h-9"
            style={{ borderRadius: "8px" }}
          />
        </div>
        <div className="space-y-1">
          <Label htmlFor="snippet-text" className="caption-strong text-ink-mid">Whisprtypr writes</Label>
          <Textarea
            id="snippet-text"
            value={text}
            onChange={(e) => setText(e.target.value)}
            placeholder={"Best regards,\nAnna Smith"}
            className="paper-input min-h-[84px]"
            style={{ borderRadius: "8px" }}
          />
        </div>
        <Button type="button" onClick={add} className="paper-button-primary size-md cursor-pointer">
          Add snippet
        </Button>
      </div>

      {snippets.length > 0 && (
        <ul className="space-y-1">
          {snippets.map((snippet, index) => (
            <li
              key={snippet.phrase}
              className="flex items-start gap-2 p-2 rounded-md bg-canvas-soft border border-hairline-soft"
            >
              <div className="flex-1 min-w-0">
                <p className="body-sm-strong text-ink break-words">{snippet.phrase}</p>
                <p className="caption text-body-muted whitespace-pre-wrap break-words line-clamp-3 mt-0.5">
                  {snippet.text}
                </p>
              </div>
              <button
                type="button"
                onClick={() => updateSettings({ snippets: snippets.filter((_, i) => i !== index) })}
                className="text-body-muted hover:text-destructive transition-colors p-1 rounded-md hover:bg-canvas shrink-0 cursor-pointer"
                aria-label={`Remove ${snippet.phrase}`}
              >
                <Trash2 className="h-3 w-3" />
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
