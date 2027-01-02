import { Check, Star } from "@/components/icons";
import { Btn, field, Notice, Pick } from "@/components/page";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { sendFeedback } from "@/lib/usage-api";
import { cn, openUrl } from "@/lib/utils";
import { useEffect, useState } from "react";

const KINDS = [["general", "General"], ["ideas", "An idea"], ["problem", "A problem"], ["q-a", "A question"]] as const;
type Kind = (typeof KINDS)[number][0];
const WORDS = ["Not great", "Could be better", "It's okay", "Pretty good", "Loving it"];
const DISCUSSIONS = "https://github.com/The-WhisprTypr/whisprtypr/discussions/new";

/** Goes straight to us, without an account. GitHub is the way out when there is no connection. */
export function FeedbackDialog({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
  const [rating, setRating] = useState(0);
  const [kind, setKind] = useState<Kind>("general");
  const [message, setMessage] = useState("");
  const [email, setEmail] = useState("");
  const [state, setState] = useState<"writing" | "sending" | "failed" | "sent">("writing");

  // What was written stays when the dialog is closed by accident, until it was sent.
  useEffect(() => {
    if (open || state !== "sent") return;
    setRating(0);
    setKind("general");
    setMessage("");
    setState("writing");
  }, [open, state]);

  const wantsAnswer = kind === "q-a" || kind === "problem";
  const badEmail = email.trim() !== "" && !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email.trim());

  const send = async () => {
    setState("sending");
    try {
      await sendFeedback({ kind, rating: rating || null, message, email: email.trim() || null });
      setState("sent");
    } catch (error) {
      console.error("Failed to send feedback:", error);
      setState("failed");
    }
  };
  const openGitHub = () => {
    const title = message.trim().split("\n")[0].slice(0, 80) || "Feedback";
    // Public there, so the address stays out.
    const params = new URLSearchParams({ category: kind === "problem" ? "q-a" : kind, title, body: message.trim() });
    void openUrl(`${DISCUSSIONS}?${params}`);
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-w-md rounded-2xl border-hairline bg-white">
        {state === "sent" ? (
          <>
            <DialogHeader>
              <DialogTitle className="flex items-center gap-2 text-[17px] text-ink"><Check className="h-5 w-5 text-[#078a54]" />Thank you</DialogTitle>
              <DialogDescription className="text-[14px] leading-5 text-body-muted">
                Your message has arrived.{email.trim() && ` If it needs an answer, we write to ${email.trim()}.`}
              </DialogDescription>
            </DialogHeader>
            <div className="flex justify-end"><Btn kind="main" onClick={() => onOpenChange(false)}>Close</Btn></div>
          </>
        ) : (
          <form
            className="space-y-4"
            onSubmit={(event) => {
              event.preventDefault();
              void send();
            }}
          >
            <DialogHeader>
              <DialogTitle className="text-[17px] text-ink">Tell us what you think</DialogTitle>
              <DialogDescription className="text-[14px] leading-5 text-body-muted">What annoys you helps us most. You need no account.</DialogDescription>
            </DialogHeader>
            <div className="flex items-center justify-between gap-3">
              <div role="radiogroup" aria-label="How do you like Whisprtypr?" className="flex items-center">
                {WORDS.map((word, i) => (
                  <button key={word} type="button" role="radio" aria-checked={rating === i + 1} aria-label={word} title={word} onClick={() => setRating(rating === i + 1 ? 0 : i + 1)} className="p-1 rounded-md cursor-pointer outline-none focus-visible:ring-2 focus-visible:ring-primary">
                    <Star className={cn("h-5 w-5", i < rating ? "fill-[#e0a100] text-[#e0a100]" : "text-body-muted/60")} />
                  </button>
                ))}
                <span className="ml-2 text-[13px] text-body-muted">{rating ? WORDS[rating - 1] : ""}</span>
              </div>
              <Pick<Kind> label="What is it about?" value={kind} onChange={setKind} options={KINDS} />
            </div>
            <textarea autoFocus aria-label="Your message" value={message} onChange={(e) => setMessage(e.target.value)} maxLength={4000} rows={5} placeholder={kind === "problem" ? "What did you do, and what happened?" : "Write as you would to a friend"} className={cn(field, "h-auto resize-none py-2 leading-5")} />
            <div>
              <input type="email" aria-label="Your email address" value={email} onChange={(e) => setEmail(e.target.value)} placeholder={wantsAnswer ? "Your email, so we can answer" : "Your email, if you want an answer"} className={field} />
              <p className="mt-1.5 text-[13px] leading-[18px] text-body-muted">We also get the app version and your operating system.</p>
            </div>
            {state === "failed" && (
              <Notice kind="error" action={<Btn onClick={openGitHub}>Use GitHub</Btn>}>It could not be sent. Your text is still here.</Notice>
            )}
            <div className="flex justify-end gap-2">
              <Btn kind="quiet" onClick={() => onOpenChange(false)}>Cancel</Btn>
              <Btn type="submit" kind="main" busy={state === "sending"} disabled={badEmail || (!message.trim() && !rating)}>{state === "failed" ? "Try again" : "Send"}</Btn>
            </div>
          </form>
        )}
      </DialogContent>
    </Dialog>
  );
}
