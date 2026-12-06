import { useCallback, useEffect, useMemo, useState } from 'react';
import {
  BCP47_MAP,
  fetchJsonLocale,
  formatPositionalTemplate,
  getBrowserLocaleHint,
  getFallbackSnapshot,
  I18nContext,
  LANGUAGE_STORAGE_KEY,
  normalizeConcreteLanguage,
  normalizeLanguagePreference,
  readStoredLanguagePreference,
  resolveEffectiveLanguage,
  setI18nSnapshots,
  SUPPORTED_LANGUAGES,
} from './i18nStore';
import { isTauriDesktop, tryInvoke } from './bridge';

export function I18nProvider({ children }) {
  const [preference, setPreference] = useState(readStoredLanguagePreference);
  const [resolvedLanguage, setResolvedLanguage] = useState(() => resolveEffectiveLanguage(readStoredLanguagePreference()));
  const [strings, setStrings] = useState({});
  const [fallbackStrings, setFallbackStrings] = useState({});
  const [ready, setReady] = useState(false);

  const applyResolvedBundle = useCallback((pref, resolved, nextStrings, nextFallback) => {
    const bcp47 = BCP47_MAP[resolved] ?? 'en-US';
    setI18nSnapshots(nextStrings, nextFallback, bcp47);
    setPreference(pref);
    setResolvedLanguage(resolved);
    setStrings(nextStrings);
    setFallbackStrings(nextFallback);
    setReady(true);

    const tagline = nextStrings.tagline ?? nextFallback.tagline;
    if (typeof document !== 'undefined') {
      document.documentElement.lang = bcp47;
      if (tagline) document.title = `Cadence — ${tagline}`;
    }
    if (isTauriDesktop() && tagline) {
      void import('@tauri-apps/api/window').then(({ getCurrentWindow }) => void getCurrentWindow().setTitle(`Cadence — ${tagline}`));
    }
  }, []);

  useEffect(() => {
    let cancelled = false;
    const hint = getBrowserLocaleHint();
    const initialPref = readStoredLanguagePreference();

    void (async () => {
      if (isTauriDesktop()) {
        const bundle = await tryInvoke('get_i18n_bundle_cmd', { preference: initialPref === 'system' ? null : initialPref, clientHint: hint });
        if (!cancelled && bundle) {
          const pref = normalizeLanguagePreference(bundle.preference);
          const resolved = normalizeConcreteLanguage(bundle.resolvedLanguage);
          try {
            localStorage.setItem(LANGUAGE_STORAGE_KEY, pref);
          } catch {
            // ignore storage errors
          }
          applyResolvedBundle(pref, resolved, bundle.strings, bundle.fallbackStrings);
          return;
        }
      }
      const targetLang = resolveEffectiveLanguage(initialPref);
      const [enDict, targetDict] = await Promise.all([
        fetchJsonLocale('en'),
        targetLang === 'en' ? fetchJsonLocale('en') : fetchJsonLocale(targetLang),
      ]);
      if (!cancelled) {
        applyResolvedBundle(initialPref, targetLang, Object.keys(targetDict).length > 0 ? targetDict : enDict, enDict);
      }
    })();

    return () => { cancelled = true; };
  }, [applyResolvedBundle]);

  const setLanguagePreference = useCallback(async (next) => {
    try {
      localStorage.setItem(LANGUAGE_STORAGE_KEY, next);
    } catch {
      // ignore storage errors
    }
    const hint = getBrowserLocaleHint();
    if (isTauriDesktop()) {
      const bundle = await tryInvoke('save_language_preference_cmd', { language: next, clientHint: hint });
      if (bundle) {
        applyResolvedBundle(normalizeLanguagePreference(bundle.preference), normalizeConcreteLanguage(bundle.resolvedLanguage), bundle.strings, bundle.fallbackStrings);
        return;
      }
    }
    const targetLang = resolveEffectiveLanguage(next);
    const prevFallback = getFallbackSnapshot();
    const [enDict, targetDict] = await Promise.all([
      Object.keys(prevFallback).length > 0 ? Promise.resolve(prevFallback) : fetchJsonLocale('en'),
      targetLang === 'en' ? fetchJsonLocale('en') : fetchJsonLocale(targetLang),
    ]);
    applyResolvedBundle(next, targetLang, Object.keys(targetDict).length > 0 ? targetDict : enDict, enDict);
  }, [applyResolvedBundle]);

  const t = useCallback((key, ...args) => formatPositionalTemplate(strings[key] ?? fallbackStrings[key] ?? key, args), [strings, fallbackStrings]);

  const value = useMemo(() => ({
    preference,
    resolvedLanguage,
    bcp47Tag: BCP47_MAP[resolvedLanguage] ?? 'en-US',
    languages: SUPPORTED_LANGUAGES,
    ready,
    setLanguagePreference,
    t,
  }), [preference, resolvedLanguage, ready, setLanguagePreference, t]);

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}
