import { useCallback, useEffect, useMemo, useState } from 'react';
import { isTauriDesktop, tryInvoke } from './bridge';
import {
  applyThemeToDom,
  getMediaSystemTheme,
  normalizeThemePreference,
  readStoredThemePreference,
  resolveEffectiveTheme,
  THEME_STORAGE_KEY,
  ThemeContext,
} from './themeStore';

export function ThemeProvider({ children }) {
  const [themePreference, setThemePrefState] = useState(readStoredThemePreference);
  const [systemTheme, setSystemTheme] = useState(getMediaSystemTheme);

  const resolvedTheme = resolveEffectiveTheme(themePreference, systemTheme);

  useEffect(() => {
    applyThemeToDom(resolvedTheme);
  }, [resolvedTheme]);

  useEffect(() => {
    if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') return undefined;
    const mq = window.matchMedia('(prefers-color-scheme: dark)');
    const syncMedia = () => {
      setSystemTheme(mq.matches ? 'dark' : 'light');
    };
    syncMedia();
    if (typeof mq.addEventListener === 'function') {
      mq.addEventListener('change', syncMedia);
      return () => mq.removeEventListener('change', syncMedia);
    }
    if (typeof mq.addListener === 'function') {
      mq.addListener(syncMedia);
      return () => mq.removeListener(syncMedia);
    }
    return undefined;
  }, []);

  useEffect(() => {
    if (!isTauriDesktop()) return undefined;
    let cancelled = false;
    let unlisten = null;
    const localPref = readStoredThemePreference();
    const clientHint = getMediaSystemTheme();

    const syncFromRust = async (prefOverride) => {
      const res = await tryInvoke('get_theme_preference_cmd', {
        preference: prefOverride,
        clientHint,
      });
      if (!cancelled && res) {
        const nextPref = normalizeThemePreference(res.preference);
        try {
          localStorage.setItem(THEME_STORAGE_KEY, nextPref);
        } catch {
          // ignore storage errors
        }
        setThemePrefState(nextPref);
        if (res.systemTheme === 'dark' || res.systemTheme === 'light') {
          setSystemTheme(res.systemTheme);
        }
      }
    };

    void syncFromRust(localPref === 'system' ? null : localPref);

    void import('@tauri-apps/api/window')
      .then(({ getCurrentWindow }) =>
        getCurrentWindow().onThemeChanged(({ payload }) => {
          if (!cancelled && (payload === 'dark' || payload === 'light')) {
            setSystemTheme(payload);
          }
        }),
      )
      .then((fn) => {
        if (cancelled) fn();
        else unlisten = fn;
      })
      .catch(() => {
        // Ignore if window theme event listener is unavailable
      });

    const onWindowFocus = () => {
      if (readStoredThemePreference() === 'system') {
        void syncFromRust('system');
      }
    };
    window.addEventListener('focus', onWindowFocus);

    return () => {
      cancelled = true;
      window.removeEventListener('focus', onWindowFocus);
      if (unlisten) unlisten();
    };
  }, []);

  const setThemePreference = useCallback(async (next) => {
    const normalized = normalizeThemePreference(next);
    setThemePrefState(normalized);
    try {
      localStorage.setItem(THEME_STORAGE_KEY, normalized);
    } catch {
      // ignore storage errors
    }

    if (isTauriDesktop()) {
      const res = await tryInvoke('save_theme_preference_cmd', {
        theme: normalized,
        clientHint: getMediaSystemTheme(),
      });
      if (res && (res.systemTheme === 'dark' || res.systemTheme === 'light')) {
        setSystemTheme(res.systemTheme);
      }
    }
  }, []);

  const value = useMemo(
    () => ({
      themePreference,
      resolvedTheme,
      systemTheme,
      setThemePreference,
    }),
    [themePreference, resolvedTheme, systemTheme, setThemePreference],
  );

  return <ThemeContext.Provider value={value}>{children}</ThemeContext.Provider>;
}
