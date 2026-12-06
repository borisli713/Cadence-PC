import {
  createUserWithEmailAndPassword,
  GoogleAuthProvider,
  sendEmailVerification,
  sendPasswordResetEmail,
  signInWithCredential,
  signInWithEmailAndPassword,
  signInWithPopup,
  signOut as firebaseSignOut,
  updateProfile,
} from 'firebase/auth';
import { translateStatic } from './i18nStore';
import { auth } from './firebase';
import { isTauriDesktop, tauriInvoke, tryInvoke } from './bridge';

const AUTH_ERROR_KEYS = {
  'auth/invalid-email': 'auth_fb_invalid_email',
  'auth/user-disabled': 'auth_fb_user_disabled',
  'auth/user-not-found': 'auth_fb_invalid_credential',
  'auth/wrong-password': 'auth_fb_invalid_credential',
  'auth/invalid-credential': 'auth_fb_invalid_credential',
  'auth/email-already-in-use': 'auth_fb_email_in_use',
  'auth/weak-password': 'auth_fb_weak_password',
  'auth/too-many-requests': 'auth_fb_too_many_requests',
  'auth/popup-closed-by-user': 'win_auth_popup_closed',
  'auth/popup-blocked': 'win_auth_popup_blocked',
  'auth/network-request-failed': 'auth_fb_network',
};

export function mapAuthError(err) {
  const code = err && typeof err === 'object' && 'code' in err ? String(err.code) : '';
  if (AUTH_ERROR_KEYS[code]) return translateStatic(AUTH_ERROR_KEYS[code]);
  return (err instanceof Error ? err.message : String(err ?? '')) || translateStatic('win_auth_generic_fail');
}

export async function signInWithEmail(email, password) {
  const cleanEmail = email.trim();
  if (!cleanEmail) throw new Error(translateStatic('auth_err_invalid_email'));
  if (!password) throw new Error(translateStatic('auth_err_enter_password'));
  try {
    return (await signInWithEmailAndPassword(auth, cleanEmail, password)).user;
  } catch (err) {
    throw new Error(mapAuthError(err));
  }
}

export async function signUpWithEmail(fullName, email, password) {
  const cleanName = fullName.trim();
  const cleanEmail = email.trim();
  if (!cleanName) throw new Error(translateStatic('auth_err_enter_full_name'));
  if (!cleanEmail) throw new Error(translateStatic('auth_err_invalid_email'));
  if (password.length < 6) throw new Error(translateStatic('auth_err_password_min_6'));
  try {
    const cred = await createUserWithEmailAndPassword(auth, cleanEmail, password);
    await updateProfile(cred.user, { displayName: cleanName.slice(0, 80) });
    let sentVerification = false;
    try {
      await sendEmailVerification(cred.user);
      sentVerification = true;
    } catch {
      sentVerification = false;
    }
    return { user: cred.user, sentVerification };
  } catch (err) {
    throw new Error(mapAuthError(err));
  }
}

export const cancelExternalGoogleLogin = async () => {
  await tryInvoke('cancel_external_google_login_cmd');
};

export async function signInWithGoogle() {
  if (isTauriDesktop()) {
    try {
      const oauth = await tauriInvoke('start_external_google_login_cmd');
      return (await signInWithCredential(auth, GoogleAuthProvider.credential(oauth.idToken, oauth.accessToken ?? undefined))).user;
    } catch (err) {
      throw new Error(mapAuthError(err));
    }
  }
  const provider = new GoogleAuthProvider();
  provider.setCustomParameters({ prompt: 'select_account' });
  try {
    return (await signInWithPopup(auth, provider)).user;
  } catch (err) {
    throw new Error(mapAuthError(err));
  }
}

export async function sendPasswordReset(email) {
  const cleanEmail = email.trim();
  if (!cleanEmail) throw new Error(translateStatic('auth_err_enter_reset_email'));
  try {
    await sendPasswordResetEmail(auth, cleanEmail);
  } catch (err) {
    throw new Error(mapAuthError(err));
  }
}

export async function resendVerificationEmail() {
  const user = auth.currentUser;
  if (!user) throw new Error(translateStatic('auth_err_no_user_session'));
  try {
    await sendEmailVerification(user);
  } catch (err) {
    throw new Error(mapAuthError(err));
  }
}

export async function reloadAndCheckVerified() {
  const user = auth.currentUser;
  if (!user) return false;
  try {
    await user.reload();
    await user.getIdToken(true);
    return Boolean(auth.currentUser?.emailVerified);
  } catch (err) {
    throw new Error(mapAuthError(err));
  }
}

export const signOutUser = () => firebaseSignOut(auth);
