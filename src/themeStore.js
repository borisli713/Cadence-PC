import { createContext, useContext } from 'react';

export const THEME_STORAGE_KEY = 'cadence_theme_v1';

export function normalizeThemePreference(raw) {
  const cleaned = typeof raw === 'string' ? raw.trim().toLowerCase() : '';
  if (cleaned === 'light' || cleaned === 'dark') return cleaned;
  return 'system';
}

export function getMediaSystemTheme() {
  if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') return 'light';
  return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
}

export function readStoredThemePreference() {
  try {
    return normalizeThemePreference(localStorage.getItem(THEME_STORAGE_KEY));
  } catch {
    return 'system';
  }
}

export function resolveEffectiveTheme(preference, systemTheme) {
  const pref = normalizeThemePreference(preference);
  if (pref === 'light' || pref === 'dark') return pref;
  return systemTheme === 'dark' ? 'dark' : 'light';
}

export function applyThemeToDom(resolved) {
  if (typeof document === 'undefined') return;
  const isDark = resolved === 'dark';
  const root = document.documentElement;
  root.classList.toggle('dark', isDark);
  root.dataset.theme = isDark ? 'dark' : 'light';
  root.style.colorScheme = isDark ? 'dark' : 'light';
}

export const ThemeContext = createContext(null);

export function useTheme() {
  const ctx = useContext(ThemeContext);
  return (
    ctx ?? {
      themePreference: 'system',
      resolvedTheme: 'light',
      systemTheme: 'light',
      setThemePreference: async () => {},
    }
  );
}
