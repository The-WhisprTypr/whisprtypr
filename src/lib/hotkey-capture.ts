import { errorText } from "@/lib/errors";
import { validateHotkey } from "@/lib/voice-api";
import { useAppStore } from "@/store";
import { useEffect, useRef } from "react";

const MODIFIER_KEYS = ["Control", "Shift", "Alt", "Meta", "AltGraph", "CapsLock", "Fn"];

const isMac = typeof navigator !== "undefined" && /mac/i.test(navigator.userAgent);

/** Hotkeys that other applications rely on for the same thing everywhere. */
const RESERVED: Record<string, string> = {
  "Ctrl+C": "Copy",
  "Ctrl+V": "Paste",
  "Ctrl+X": "Cut",
  "Ctrl+Z": "Undo",
  "Ctrl+Y": "Redo",
  "Ctrl+A": "Select all",
  "Ctrl+S": "Save",
  "Cmd+C": "Copy",
  "Cmd+V": "Paste",
  "Cmd+X": "Cut",
  "Cmd+Z": "Undo",
  "Cmd+A": "Select all",
  "Cmd+S": "Save",
  "Cmd+Q": "Quit",
  "Alt+Tab": "Switch window",
  "Cmd+Tab": "Switch window",
  "Alt+F4": "Close window",
  "Ctrl+Alt+Delete": "System menu",
};

export function modifiersOf(e: KeyboardEvent): string[] {
  const parts: string[] = [];
  if (e.ctrlKey) parts.push("Ctrl");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  if (e.metaKey) parts.push(isMac ? "Cmd" : "Win");
  return parts;
}

/**
 * The hotkey for a key press, or null while only modifiers are held.
 *
 * Uses the physical key (`code`), not the character it types: Alt+S types "ß" on a Mac, Shift+1
 * types "!", and with a Bangla layout every letter key types something else.
 */
export function hotkeyFromEvent(e: KeyboardEvent): string | null {
  if (MODIFIER_KEYS.includes(e.key) || !e.code) return null;
  const key = e.code.replace(/^(Key|Digit)/, "");
  return [...modifiersOf(e), key].join("+");
}

/** Resolves to a message when the hotkey cannot be used, otherwise to null. */
export async function hotkeyProblem(
  hotkey: string,
  inUse: Record<string, string> = {},
): Promise<string | null> {
  if (RESERVED[hotkey]) return `${hotkey} is "${RESERVED[hotkey]}" in other apps. Pick another one.`;
  for (const [label, other] of Object.entries(inUse)) {
    if (other === hotkey) return `${hotkey} is already your ${label}.`;
  }
  try {
    await validateHotkey(hotkey);
    return null;
  } catch (error) {
    return `${hotkey} does not work as a hotkey: ${errorText(error)}.`;
  }
}

interface CaptureHandlers {
  onCapture: (hotkey: string) => void;
  onCancel: () => void;
  onModifiers?: (modifiers: string[]) => void;
}

/**
 * Listen for a new hotkey while `active`. Escape cancels. The current hotkeys are switched off
 * meanwhile, so pressing one records it instead of starting a dictation.
 */
export function useHotkeyCapture(active: boolean, handlers: CaptureHandlers) {
  const setHotkeysPaused = useAppStore((s) => s.setHotkeysPaused);
  const handlersRef = useRef(handlers);
  handlersRef.current = handlers;

  useEffect(() => {
    if (!active) return;

    const onKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.code === "Escape" && modifiersOf(e).length === 0) {
        handlersRef.current.onCancel();
        return;
      }
      const hotkey = hotkeyFromEvent(e);
      if (hotkey) handlersRef.current.onCapture(hotkey);
      else handlersRef.current.onModifiers?.(modifiersOf(e));
    };

    setHotkeysPaused(true);
    document.addEventListener("keydown", onKeyDown, true);
    return () => {
      document.removeEventListener("keydown", onKeyDown, true);
      setHotkeysPaused(false);
    };
  }, [active, setHotkeysPaused]);
}
