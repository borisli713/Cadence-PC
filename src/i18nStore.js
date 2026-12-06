import { createContext, useContext } from 'react';

export const LANGUAGE_STORAGE_KEY = 'cadence_language_v1';

export const SUPPORTED_LANGUAGES = [
  { code: 'system', nativeLabel: 'System Default', labelKey: 'lang_system_default', bcp47Tag: '' },
  { code: 'en', nativeLabel: 'English', labelKey: 'lang_english', bcp47Tag: 'en-US' },
  { code: 'zh-Hant', nativeLabel: '繁體中文', labelKey: 'lang_zh_hant', bcp47Tag: 'zh-Hant' },
  { code: 'zh-Hans', nativeLabel: '简体中文', labelKey: 'lang_zh_hans', bcp47Tag: 'zh-Hans' },
  { code: 'ja', nativeLabel: '日本語', labelKey: 'lang_japanese', bcp47Tag: 'ja-JP' },
  { code: 'ko', nativeLabel: '한국어', labelKey: 'lang_korean', bcp47Tag: 'ko-KR' },
  { code: 'es', nativeLabel: 'Español', labelKey: 'lang_spanish', bcp47Tag: 'es-ES' },
  { code: 'de', nativeLabel: 'Deutsch', labelKey: 'lang_german', bcp47Tag: 'de-DE' },
  { code: 'fr', nativeLabel: 'Français', labelKey: 'lang_french', bcp47Tag: 'fr-FR' },
  { code: 'pt', nativeLabel: 'Português', labelKey: 'lang_portuguese', bcp47Tag: 'pt-BR' },
  { code: 'it', nativeLabel: 'Italiano', labelKey: 'lang_italian', bcp47Tag: 'it-IT' },
  { code: 'vi', nativeLabel: 'Tiếng Việt', labelKey: 'lang_vietnamese', bcp47Tag: 'vi-VN' },
  { code: 'th', nativeLabel: 'ไทย', labelKey: 'lang_thai', bcp47Tag: 'th-TH' },
  { code: 'id', nativeLabel: 'Bahasa Indonesia', labelKey: 'lang_indonesian', bcp47Tag: 'id-ID' },
];

export const BCP47_MAP = {
  en: 'en-US',
  'zh-Hant': 'zh-Hant',
  'zh-Hans': 'zh-Hans',
  ja: 'ja-JP',
  ko: 'ko-KR',
  es: 'es-ES',
  de: 'de-DE',
  fr: 'fr-FR',
  pt: 'pt-BR',
  it: 'it-IT',
  vi: 'vi-VN',
  th: 'th-TH',
  id: 'id-ID',
};

const LANG_ALIAS = { 'zh-hant': 'zh-Hant', 'zh-hans': 'zh-Hans', ja: 'ja', jp: 'ja', ko: 'ko', kr: 'ko', es: 'es', de: 'de', fr: 'fr', pt: 'pt', it: 'it', vi: 'vi', th: 'th', id: 'id', in: 'id' };

export function normalizeConcreteLanguage(raw) {
  if (!raw) return 'en';
  const cleaned = raw.trim().replace(/_/g, '-').toLowerCase();
  if (cleaned.startsWith('zh')) {
    return cleaned.includes('hant') || cleaned.includes('-tw') || cleaned.includes('-hk') || cleaned.includes('-mo')
      ? 'zh-Hant'
      : 'zh-Hans';
  }
  const primary = cleaned.split(/[-.]/)[0];
  return LANG_ALIAS[primary] ?? 'en';
}

export function normalizeLanguagePreference(raw) {
  if (!raw) return 'system';
  const cleaned = raw.trim().replace(/_/g, '-').toLowerCase();
  if (!cleaned || cleaned === 'system' || cleaned === 'default') return 'system';
  return normalizeConcreteLanguage(cleaned);
}

export function getBrowserLocaleHint() {
  if (typeof navigator === 'undefined') return 'en-US';
  return (navigator.languages && navigator.languages[0]) || navigator.language || 'en-US';
}

export function resolveEffectiveLanguage(pref) {
  return pref !== 'system' ? pref : normalizeConcreteLanguage(getBrowserLocaleHint());
}

export function formatPositionalTemplate(template, args) {
  if (!args.length) return template;
  let out = template;
  args.forEach((val, idx) => {
    const pos = idx + 1;
    const str = String(val);
    out = out.replaceAll(`%${pos}$s`, str).replaceAll(`%${pos}$d`, str);
  });
  return out;
}

const catalogCache = new Map();
let activeStringsSnapshot = {};
let fallbackStringsSnapshot = {};
let activeBcp47Tag = 'en-US';

export async function fetchJsonLocale(lang) {
  const cached = catalogCache.get(lang);
  if (cached) return cached;
  try {
    const res = await fetch(`/locales/${encodeURIComponent(lang)}.json`);
    if (!res.ok) return {};
    const parsed = await res.json();
    catalogCache.set(lang, parsed);
    return parsed;
  } catch {
    return {};
  }
}

export function setI18nSnapshots(nextStrings, nextFallback, bcp47) {
  activeStringsSnapshot = nextStrings;
  fallbackStringsSnapshot = nextFallback;
  activeBcp47Tag = bcp47;
}

export const getFallbackSnapshot = () => fallbackStringsSnapshot;

export const translateStatic = (key, ...args) =>
  formatPositionalTemplate(activeStringsSnapshot[key] ?? fallbackStringsSnapshot[key] ?? key, args);

export const getCurrentBcp47Tag = () => activeBcp47Tag;

export function readStoredLanguagePreference() {
  try {
    return normalizeLanguagePreference(localStorage.getItem(LANGUAGE_STORAGE_KEY));
  } catch {
    return 'system';
  }
}

export const I18nContext = createContext(null);

export function useI18n() {
  const ctx = useContext(I18nContext);
  return ctx ?? {
    preference: 'system',
    resolvedLanguage: 'en',
    bcp47Tag: 'en-US',
    languages: SUPPORTED_LANGUAGES,
    ready: false,
    setLanguagePreference: async () => {},
    t: translateStatic,
  };
}
