import { APP_DEFAULT_VERSION } from './constants';

export const isTauriDesktop = () =>
  typeof window !== 'undefined' && typeof window.__TAURI_INTERNALS__ !== 'undefined';

export async function tauriInvoke(cmd, args) {
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke(cmd, args);
}

export async function tryInvoke(cmd, args) {
  if (!isTauriDesktop()) return null;
  try {
    return await tauriInvoke(cmd, args);
  } catch {
    return null;
  }
}

export const getDesktopAppVersion = async () =>
  (await tryInvoke('get_app_version')) ?? APP_DEFAULT_VERSION;

const RECENT_OPEN_WINDOW_MS = 750;
const recentOpenedUrls = new Map();

export async function openExternalUrl(url) {
  let parsed;
  try {
    parsed = new URL(url);
  } catch {
    return;
  }
  if (parsed.protocol !== 'https:' && parsed.protocol !== 'http:') {
    return;
  }

  const normalized = parsed.toString();
  const now = Date.now();
  const last = recentOpenedUrls.get(normalized) ?? 0;
  if (now - last < RECENT_OPEN_WINDOW_MS) {
    return;
  }
  recentOpenedUrls.set(normalized, now);

  if (isTauriDesktop()) {
    try {
      const { open } = await import('@tauri-apps/plugin-shell');
      await open(normalized);
    } catch {
      // Avoid falling back to a target="_blank" anchor in WebView2 so links never double-open
    }
    return;
  }

  const a = document.createElement('a');
  a.href = normalized;
  a.target = '_blank';
  a.rel = 'noopener noreferrer';
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
}
