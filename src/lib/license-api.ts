/**
 * The plan of this computer: free, the 7-day trial, or a license bought through Creem.
 */

import { invoke } from "@tauri-apps/api/core";

export type LicenseStatus =
  | "active"
  | "trial"
  | "trial_expired"
  | "not_activated"
  /** Paid for, but not confirmed online for 30 days. */
  | "unconfirmed"
  | "expired"
  | "disabled"
  | "revoked";

export interface LicenseData {
  status: LicenseStatus;
  plan: "Pro" | "Team" | null;
  /** Masked. The full key never reaches the interface. */
  license_key: string | null;
  customer_email: string | null;
  expires_at: string | null;
  checked_at: string | null;
  devices_used: number | null;
  device_limit: number | null;
  trial_days_remaining: number | null;
  device_label: string;
}

export const getLicense = () => invoke<LicenseData>("get_license");
export const activateLicense = (licenseKey: string) =>
  invoke<LicenseData>("activate_license", { licenseKey });
/** Ask the license server now instead of waiting for the next background check. */
export const checkLicense = () => invoke<LicenseData>("check_license");
/** Frees this computer, so that the key can be used on another one. */
export const deactivateLicense = () => invoke<void>("deactivate_license");
export const copyLicenseKey = () => invoke<void>("copy_license_key");
export const startTrial = () => invoke<LicenseData>("start_trial");

/** Whether this computer has Pro: a valid license or a running trial. Otherwise the free plan applies. */
export const canUseApp = () =>
  invoke<{
    canUse: boolean;
    reason: "licensed" | "trial" | "trial_expired" | "no_license";
    daysRemaining: number | null;
  }>("can_use_app");

export const hasPro = (status: LicenseStatus) => status === "active" || status === "trial";

/** One sentence for the License page. */
export function describeLicense(license: LicenseData): string {
  const days = license.trial_days_remaining ?? 0;
  switch (license.status) {
    case "active": {
      const until = license.expires_at
        ? ` until ${new Date(license.expires_at).toLocaleDateString()}`
        : "";
      return `Whisprtypr ${license.plan ?? "Pro"} is active on this computer${until}.`;
    }
    case "trial":
      return `You have everything in Pro for ${days} more ${days === 1 ? "day" : "days"}. After that you stay on the free plan.`;
    case "unconfirmed":
      return "Your license has not been checked for 30 days. Connect to the internet and press Check now.";
    case "expired":
      return "Your license has expired. Dictation with TinyASR stays free.";
    case "disabled":
      return "Your license was switched off, for example after a refund. If that is a mistake, write to hello@whisprtypr.app.";
    case "revoked":
      return "Your license was deactivated on this computer. Enter the key again to use it here.";
    default:
      return "Dictation with TinyASR is free, without a limit. Pro adds every model, live typing, recordings, voice commands, code dictation, translation and AI clean-up.";
  }
}
