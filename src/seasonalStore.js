import { createContext, useContext } from 'react';

// Exact disappearance cutoff: 26/12/2026 00:00:00 GMT+8 (UTC+8)
export const SEASONAL_END_ISO = '2026-12-26T00:00:00+08:00';
export const SEASONAL_END_MS = Date.UTC(2026, 11, 25, 16, 0, 0);
export const SEASONAL_PEAK_START_MS = Date.UTC(2026, 11, 24, 16, 0, 0);

// Exact 2027 New Year window: whole day of 01/01/2027 GMT+8 (UTC+8) only
export const NEW_YEAR_2027_START_ISO = '2027-01-01T00:00:00+08:00';
export const NEW_YEAR_2027_END_ISO = '2027-01-02T00:00:00+08:00';
export const NEW_YEAR_2027_START_MS = Date.UTC(2026, 11, 31, 16, 0, 0);
export const NEW_YEAR_2027_END_MS = Date.UTC(2027, 0, 1, 16, 0, 0);

export const SEASONAL_PREF_STORAGE_KEY = 'cadence_seasonal_theme_v1';
export const MAX_TIMEOUT_MS = 2147483647;

export function normalizeSeasonalPreference(raw) {
  const cleaned = typeof raw === 'string' ? raw.trim().toLowerCase() : '';
  if (cleaned === 'christmas' || cleaned === 'newyear2027' || cleaned === 'off') return cleaned;
  return 'auto';
}

export function readStoredSeasonalPreference() {
  try {
    return normalizeSeasonalPreference(localStorage.getItem(SEASONAL_PREF_STORAGE_KEY));
  } catch {
    return 'auto';
  }
}

export function isSeasonalActiveAt(nowMs = Date.now()) {
  return Number.isFinite(nowMs) && nowMs < SEASONAL_END_MS;
}

export function isNewYear2027ActiveAt(nowMs = Date.now()) {
  return Number.isFinite(nowMs) && nowMs >= NEW_YEAR_2027_START_MS && nowMs < NEW_YEAR_2027_END_MS;
}

export function getSeasonalTheme(nowMs = Date.now()) {
  if (isSeasonalActiveAt(nowMs)) return 'christmas';
  if (isNewYear2027ActiveAt(nowMs)) return 'newyear2027';
  return null;
}

export function resolveSeasonalTheme(preference = 'auto', nowMs = Date.now()) {
  const pref = normalizeSeasonalPreference(preference);
  if (pref === 'off') return null;
  if (pref === 'christmas') return 'christmas';
  if (pref === 'newyear2027') return 'newyear2027';
  return getSeasonalTheme(nowMs);
}

export function getNextSeasonalBoundary(nowMs = Date.now()) {
  if (!Number.isFinite(nowMs)) return null;
  if (nowMs < SEASONAL_PEAK_START_MS) return SEASONAL_PEAK_START_MS;
  if (nowMs < SEASONAL_END_MS) return SEASONAL_END_MS;
  if (nowMs < NEW_YEAR_2027_START_MS) return NEW_YEAR_2027_START_MS;
  if (nowMs < NEW_YEAR_2027_END_MS) return NEW_YEAR_2027_END_MS;
  return null;
}

export function getSeasonalCountdownLabel(nowMs = Date.now(), themeOverride = undefined) {
  const theme = themeOverride === undefined ? getSeasonalTheme(nowMs) : themeOverride;
  if (theme === 'christmas') {
    if (nowMs >= SEASONAL_END_MS) return 'Merry Christmas!';
    if (nowMs >= SEASONAL_PEAK_START_MS) return 'Merry Christmas!';
    const msUntilDay = SEASONAL_PEAK_START_MS - nowMs;
    const days = Math.max(1, Math.ceil(msUntilDay / 86400000));
    return days === 1 ? '1 day until Dec 25' : `${days} days until Dec 25`;
  }
  if (theme === 'newyear2027') {
    return 'January 1, 2027';
  }
  return '';
}

export const SeasonalContext = createContext({
  isActive: false,
  theme: null,
  preference: 'auto',
  countdownLabel: '',
  setSeasonalPreference: () => {},
});

export function useSeasonal() {
  return useContext(SeasonalContext);
}
