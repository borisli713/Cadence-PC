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

export async function openExternalUrl(url) {
  if (isTauriDesktop()) {
    try {
      const { open } = await import('@tauri-apps/plugin-shell');
      await open(url);
      return;
    } catch {
      // Fallback to DOM anchor
    }
  }
  const a = document.createElement('a');
  a.href = url;
  a.target = '_blank';
  a.rel = 'noopener noreferrer';
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
}
