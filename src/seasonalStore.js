import { createContext, useContext } from 'react';

// Exact disappearance cutoff: 26/12/2026 00:00:00 GMT+8 (UTC+8)
export const SEASONAL_END_ISO = '2026-12-26T00:00:00+08:00';
export const SEASONAL_END_MS = Date.UTC(2026, 11, 25, 16, 0, 0);
export const SEASONAL_PEAK_START_MS = Date.UTC(2026, 11, 24, 16, 0, 0);
export const MAX_TIMEOUT_MS = 2147483647;

export function isSeasonalActiveAt(nowMs = Date.now()) {
  return Number.isFinite(nowMs) && nowMs < SEASONAL_END_MS;
}

export function getSeasonalCountdownLabel(nowMs = Date.now()) {
  if (!isSeasonalActiveAt(nowMs)) return '';
  if (nowMs >= SEASONAL_PEAK_START_MS) return 'Merry Christmas!';
  const msUntilDay = SEASONAL_PEAK_START_MS - nowMs;
  const days = Math.max(1, Math.ceil(msUntilDay / 86400000));
  return days === 1 ? '1 day until Dec 25' : `${days} days until Dec 25`;
}

export const SeasonalContext = createContext({
  isActive: false,
  countdownLabel: '',
});

export function useSeasonal() {
  return useContext(SeasonalContext);
}
