import type { HistoryTimes } from "$lib/types/vault";
import type { I18nKey } from "$lib/i18n";

const labels: Record<keyof HistoryTimes, I18nKey> = {
  created: "detail.created",
  modified: "detail.modified",
  accessed: "history.accessed",
  expiry: "history.expiryDate",
  expiresEnabled: "history.expiryEnabled",
  usageCount: "history.usageCount",
  locationChanged: "history.locationChanged",
};

/** No timestamps, flags or counts are invented for a legacy/absent payload.
 * Compare the native pair literally, preserving absent vs false/zero. */
export function historyTimeRows(times?: HistoryTimes, current?: HistoryTimes) {
  if (!times || !current) return [];
  return (Object.keys(labels) as (keyof HistoryTimes)[]).map((key) => ({
    key,
    label: labels[key],
    value: times[key],
    currentValue: current[key],
    changed: times[key] !== current[key],
    date: key !== "expiresEnabled" && key !== "usageCount",
  }));
}
