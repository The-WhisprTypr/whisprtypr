import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { cn } from "@/lib/utils";
import { getAudioInputDevices, type AudioInputDevice } from "@/lib/voice-api";
import { useAppStore } from "@/store";
import { useCallback, useEffect, useState } from "react";

const SYSTEM_DEFAULT = "__default__";

/** Choose which microphone dictation records from. */
export function MicrophonePicker({ className }: { className?: string }) {
  const inputDeviceName = useAppStore((s) => s.settings.inputDeviceName);
  const updateSettings = useAppStore((s) => s.updateSettings);
  const [devices, setDevices] = useState<AudioInputDevice[]>([]);

  const refresh = useCallback(() => {
    getAudioInputDevices()
      // Some systems list the same device more than once.
      .then((found) =>
        setDevices(found.filter((d, i) => found.findIndex((o) => o.name === d.name) === i)),
      )
      .catch((error) => console.error("Failed to list microphones:", error));
  }, []);

  useEffect(refresh, [refresh]);

  const isMissing =
    inputDeviceName !== null && !devices.some((d) => d.name === inputDeviceName);
  const defaultName = devices.find((d) => d.is_default)?.name;

  return (
    <Select
      value={inputDeviceName ?? SYSTEM_DEFAULT}
      onValueChange={(value) =>
        updateSettings({ inputDeviceName: value === SYSTEM_DEFAULT ? null : value })
      }
      onOpenChange={(open) => open && refresh()}
    >
      <SelectTrigger
        aria-label="Microphone"
        className={cn("paper-input border border-hairline h-9 cursor-pointer", className)}
        style={{ background: "#ffffff", borderRadius: "8px" }}
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value={SYSTEM_DEFAULT}>
          System default{defaultName ? ` (${defaultName})` : ""}
        </SelectItem>
        {devices.map((device) => (
          <SelectItem key={device.name} value={device.name}>
            {device.name}
          </SelectItem>
        ))}
        {isMissing && (
          <SelectItem value={inputDeviceName}>{inputDeviceName} (not connected)</SelectItem>
        )}
      </SelectContent>
    </Select>
  );
}
