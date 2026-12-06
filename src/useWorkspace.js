import { useCallback, useEffect, useState } from 'react';
import { onAuthStateChanged } from 'firebase/auth';
import { auth, unwrapFirestoreErrorMessage } from './firebase';
import {
  APP_DEFAULT_VERSION,
  ApprovalStatus,
  DEFAULT_WEEK_SLOTS,
  UserRole,
} from './constants';
import { signOutUser } from './auth';
import {
  acceptAllPendingChanges,
  addRosterStaffMember,
  commitFairnessPlanInRust,
  commitOpenShiftPlanInRust,
  createShift,
  createTimeOffRequest,
  decideScheduleChange,
  decideTimeOffRequest,
  deleteShift,
  ensureVerifiedUserProvisioned,
  generateWeeklyScheduleInRust,
  markAllNotificationsRead,
  markNotificationRead,
  seedSampleWorkspaceData,
  sendTestPushNotification,
  submitScheduleChangeRequest,
  submitShiftAvailabilityBatch,
  submitShiftReport,
  subscribeNotifications,
  subscribeScheduleChanges,
  subscribeShiftReports,
  subscribeShifts,
  subscribeShiftSubmissions,
  subscribeStaffDirectory,
  subscribeTimeOffRequests,
  subscribeUserProfile,
  toggleManagerRole,
  updateShift,
  updateUserPreferences,
  verifyOrFlagShiftReport,
  withdrawShiftSubmission,
  withdrawTimeOffRequest,
} from './repo';
import {
  buildManagerWorkPayloads,
  checkForGitHubUpdate,
  dispatchOsNotification,
  filterNewManagerWorkAlertsWithRust,
  filterUnnotifiedAlertsWithRust,
} from './utils';
import { getDesktopAppVersion, isTauriDesktop, tryInvoke } from './bridge';
import { translateStatic } from './i18nStore';

const WEEK_SLOTS_KEY = 'cadence_week_slots_v1';

function loadSavedWeekSlots() {
  try {
    const parsed = JSON.parse(localStorage.getItem(WEEK_SLOTS_KEY) || 'null');
    if (Array.isArray(parsed) && parsed.length > 0) return parsed;
  } catch {
    // Fallback to default templates
  }
  return DEFAULT_WEEK_SLOTS;
}

export function useCadenceWorkspace() {
  const [authReady, setAuthReady] = useState(false);
  const [authUser, setAuthUser] = useState(null);
  const [authRevision, setAuthRevision] = useState(0);
  const [profileState, setProfileState] = useState({ status: 'loading' });
  const [staffDirectory, setStaffDirectory] = useState([]);
  const [shifts, setShifts] = useState([]);
  const [scheduleChanges, setScheduleChanges] = useState([]);
  const [shiftReports, setShiftReports] = useState([]);
  const [shiftSubmissions, setShiftSubmissions] = useState([]);
  const [timeOffRequests, setTimeOffRequests] = useState([]);
  const [notifications, setNotifications] = useState([]);
  const [rustInsights, setRustInsights] = useState(null);
  const [streamError, setStreamError] = useState(null);

  const [appVersion, setAppVersion] = useState(APP_DEFAULT_VERSION);
  const [updateResult, setUpdateResult] = useState(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [updateDialogOpen, setUpdateDialogOpen] = useState(false);
  const [weekSlots, setWeekSlots] = useState(loadSavedWeekSlots);
  const [feedbackMsg, setFeedbackMsg] = useState(null);

  const showFeedback = useCallback((msg) => setFeedbackMsg(msg), []);

  useEffect(() => {
    if (!feedbackMsg) return;
    const t = window.setTimeout(() => setFeedbackMsg(null), 4500);
    return () => window.clearTimeout(t);
  }, [feedbackMsg]);

  useEffect(() => {
    return onAuthStateChanged(auth, (user) => {
      setAuthUser(user);
      setAuthReady(true);
      if (!user || !user.emailVerified) {
        setProfileState({ status: 'loading' });
        setStaffDirectory([]);
        setShifts([]);
        setScheduleChanges([]);
        setShiftReports([]);
        setShiftSubmissions([]);
        setTimeOffRequests([]);
        setNotifications([]);
        setRustInsights(null);
        setStreamError(null);
      }
    });
  }, []);

  useEffect(() => {
    if (!authUser || !authUser.emailVerified) return;
    let cancelled = false;
    let unsubProfile = null;
    setProfileState({ status: 'loading' });

    ensureVerifiedUserProvisioned(authUser)
      .then((initialProfile) => {
        if (cancelled) return;
        setProfileState({ status: 'ready', profile: initialProfile });
        unsubProfile = subscribeUserProfile(
          authUser.uid,
          authUser.email ?? '',
          initialProfile,
          (updated) => !cancelled && setProfileState({ status: 'ready', profile: updated }),
          (err) => !cancelled && setStreamError(unwrapFirestoreErrorMessage(err)),
        );
      })
      .catch((err) => !cancelled && setProfileState({ status: 'error', message: unwrapFirestoreErrorMessage(err) }));

    return () => {
      cancelled = true;
      unsubProfile?.();
    };
  }, [authUser, authRevision]);

  const activeProfile = profileState.status === 'ready' ? profileState.profile : null;
  const activeUid = activeProfile?.uid ?? null;
  const isManager = activeProfile?.role === UserRole.MANAGER;

  useEffect(() => {
    if (!authUser || !authUser.emailVerified || !activeUid) return;
    const onErr = (err) => setStreamError(unwrapFirestoreErrorMessage(err));
    const unsubs = [
      subscribeStaffDirectory(setStaffDirectory, onErr),
      subscribeShifts(activeUid, setShifts, onErr),
      subscribeScheduleChanges(activeUid, isManager, setScheduleChanges, onErr),
      subscribeShiftReports(activeUid, isManager, setShiftReports, onErr),
      subscribeShiftSubmissions(activeUid, isManager, setShiftSubmissions, onErr),
      subscribeTimeOffRequests(activeUid, isManager, setTimeOffRequests, onErr),
      subscribeNotifications(activeUid, isManager, setNotifications, onErr),
    ];
    return () => unsubs.forEach((fn) => fn());
  }, [authUser, activeUid, isManager]);

  useEffect(() => {
    if (!activeProfile || !isTauriDesktop()) {
      setRustInsights(null);
      return;
    }
    let cancelled = false;
    void tryInvoke('sync_workspace_snapshot_cmd', {
      snapshot: { profile: activeProfile, staffDirectory, shifts, scheduleChanges, shiftReports, shiftSubmissions, timeOffRequests, notifications },
    }).then((derived) => {
      if (!cancelled && derived) setRustInsights(derived);
    });
    return () => { cancelled = true; };
  }, [activeProfile, staffDirectory, shifts, scheduleChanges, shiftReports, shiftSubmissions, timeOffRequests, notifications]);

  useEffect(() => {
    if (!activeProfile) return;
    let cancelled = false;
    void filterUnnotifiedAlertsWithRust(activeProfile.uid, notifications, activeProfile.pushNotificationsEnabled).then((fresh) => {
      if (!cancelled) fresh.slice(0, 3).forEach((item) => void dispatchOsNotification(item.title, item.message));
    });
    return () => { cancelled = true; };
  }, [notifications, activeProfile]);

  useEffect(() => {
    if (!activeProfile || activeProfile.role !== UserRole.MANAGER) return;
    let cancelled = false;
    void (async () => {
      const rustPayloads = await tryInvoke('build_manager_work_payloads_cmd', { managerUid: activeProfile.uid, scheduleChanges, timeOffRequests, shiftReports });
      if (cancelled) return;
      const payloads = rustPayloads ?? buildManagerWorkPayloads(activeProfile.uid, scheduleChanges, timeOffRequests, shiftReports);
      const fresh = await filterNewManagerWorkAlertsWithRust(activeProfile.uid, payloads, activeProfile.pushNotificationsEnabled);
      if (!cancelled) fresh.slice(0, 3).forEach((item) => void dispatchOsNotification(item.title, item.message));
    })();
    return () => { cancelled = true; };
  }, [activeProfile, scheduleChanges, timeOffRequests, shiftReports]);

  const runUpdateCheck = useCallback(async (openIfUpdateFound = false) => {
    setCheckingUpdate(true);
    try {
      const res = await checkForGitHubUpdate();
      if (res) {
        setUpdateResult(res);
        if (openIfUpdateFound && res.updateAvailable) setUpdateDialogOpen(true);
      }
      return res;
    } finally {
      setCheckingUpdate(false);
    }
  }, []);

  useEffect(() => {
    void getDesktopAppVersion().then(setAppVersion);
    if (isTauriDesktop()) {
      void tryInvoke('load_week_slots_cmd').then((loaded) => {
        if (Array.isArray(loaded) && loaded.length > 0) setWeekSlots(loaded);
      });
    }
    void runUpdateCheck(true);

    let unlisten = null;
    if (isTauriDesktop()) {
      void import('@tauri-apps/api/event').then(async ({ listen }) => {
        unlisten = await listen('cadence://check-updates', () => {
          void runUpdateCheck(true).then((res) => {
            if (res && !res.updateAvailable) setUpdateDialogOpen(true);
          });
        });
      });
    }
    return () => unlisten?.();
  }, [runUpdateCheck]);

  const refreshVerifiedUser = useCallback(() => {
    setAuthUser(auth.currentUser);
    setAuthRevision((r) => r + 1);
  }, []);

  const saveWeekSlots = useCallback(async (slots) => {
    try {
      const persisted = (isTauriDesktop() ? await tryInvoke('save_week_slots_cmd', { slots }) : null) ?? slots;
      setWeekSlots(persisted);
      try {
        localStorage.setItem(WEEK_SLOTS_KEY, JSON.stringify(persisted));
      } catch {
        // Storage unavailable
      }
      showFeedback(translateStatic('vm_banner_slots_updated'));
    } catch (err) {
      showFeedback(unwrapFirestoreErrorMessage(err));
    }
  }, [showFeedback]);

  const data = activeProfile ? { profile: activeProfile, staffDirectory, shifts, scheduleChanges, shiftReports, shiftSubmissions, timeOffRequests, notifications, rustInsights, streamError } : null;

  return {
    authReady,
    authUser,
    profileState,
    data,
    appVersion,
    updateResult,
    checkingUpdate,
    updateDialogOpen,
    setUpdateDialogOpen,
    weekSlots,
    feedbackMsg,
    showFeedback,
    refreshVerifiedUser,
    saveWeekSlots,
    runUpdateCheck,
    actions: {
      signOut: signOutUser,
      savePreferences: async (displayName, department, weeklyHoursTarget, pushNotificationsEnabled) => {
        if (!activeProfile) return;
        await updateUserPreferences(activeProfile.uid, displayName, department, weeklyHoursTarget, pushNotificationsEnabled);
        showFeedback(translateStatic('vm_banner_prefs_saved'));
      },
      createShift: async (p) => {
        if (!activeProfile) return;
        await createShift(p.title, p.department, p.date, p.startTime, p.endTime, p.assignedUid, p.assignedName, p.candidateUids, p.status, p.fairnessNote, activeProfile.uid);
        showFeedback(translateStatic('vm_banner_shift_scheduled', p.title));
      },
      updateShift: async (p) => {
        await updateShift(p.shiftId, p.title, p.department, p.date, p.startTime, p.endTime, p.assignedUid, p.assignedName, p.status, p.fairnessNote);
        showFeedback(translateStatic('vm_banner_shift_updated', p.title));
      },
      deleteShift: async (shiftId) => {
        await deleteShift(shiftId);
        showFeedback(translateStatic('vm_banner_shift_removed'));
      },
      submitScheduleChange: async (p) => {
        if (!activeProfile) return;
        await submitScheduleChangeRequest(p.shift, activeProfile.uid, activeProfile.displayName, p.type, p.proposedDate, p.proposedStartTime, p.proposedEndTime, p.proposedAssigneeUid, p.proposedAssigneeName, p.reason, activeProfile.role === UserRole.MANAGER);
        showFeedback(translateStatic('vm_banner_change_submitted'));
      },
      decideScheduleChange: async (req, decision, reviewNote) => {
        if (!activeProfile) return;
        await decideScheduleChange(req, shifts.find((s) => s.id === req.shiftId), decision, activeProfile.uid, activeProfile.displayName, reviewNote);
      },
      acceptAllPending: async () => {
        if (!activeProfile) return 0;
        return acceptAllPendingChanges(scheduleChanges.filter((c) => c.status === ApprovalStatus.PENDING), shifts, activeProfile.uid, activeProfile.displayName);
      },
      submitShiftReport: async (p) => {
        if (!activeProfile) return;
        await submitShiftReport(p.shiftId, p.shiftTitle, activeProfile.uid, activeProfile.displayName, p.department, p.date, p.actualStartTime, p.actualEndTime, p.breakMinutes, p.handoffNotes);
      },
      verifyOrFlagReport: async (report, status) => {
        if (!activeProfile) return;
        await verifyOrFlagShiftReport(report, status, activeProfile.uid, staffDirectory.find((s) => s.uid === report.staffUid), shifts.find((s) => s.id === report.shiftId));
      },
      markNotificationRead,
      markAllNotificationsRead: () => markAllNotificationsRead(notifications),
      sendTestAlert: async () => activeProfile && sendTestPushNotification(activeProfile.uid, activeProfile.displayName),
      commitFairnessPlan: async () => (activeProfile ? commitFairnessPlanInRust(shifts, staffDirectory, timeOffRequests, activeProfile.uid) : 0),
      commitOpenShiftPlan: async () => (activeProfile ? commitOpenShiftPlanInRust(shifts, staffDirectory, shiftSubmissions, timeOffRequests, false, activeProfile.uid) : 0),
      generateWeeklySchedule: async (mondayIso) => (activeProfile ? generateWeeklyScheduleInRust(mondayIso, weekSlots, staffDirectory, shifts, shiftSubmissions, timeOffRequests, activeProfile.uid) : { assigned: 0, open: 0 }),
      submitAvailabilityBatch: async (p) => {
        if (!activeProfile) return;
        const count = await submitShiftAvailabilityBatch(activeProfile.uid, activeProfile.displayName, p.department, p.dates, p.startTime, p.endTime, p.shiftTitle, p.notes);
        showFeedback(translateStatic('vm_banner_availability_submitted', count));
      },
      withdrawSubmission: withdrawShiftSubmission,
      createTimeOffRequest: async (startDate, endDate, reason) => activeProfile && createTimeOffRequest(activeProfile.uid, activeProfile.displayName, activeProfile.department, startDate, endDate, reason),
      withdrawTimeOffRequest,
      decideTimeOffRequest: async (req, decision, reviewNote) => activeProfile && decideTimeOffRequest(req, decision, activeProfile.uid, activeProfile.displayName, reviewNote),
      addRosterStaff: addRosterStaffMember,
      toggleManagerRole: async (member, grantManager) => activeProfile && toggleManagerRole(member, grantManager, activeProfile.uid),
      seedSampleData: async () => activeProfile && seedSampleWorkspaceData(activeProfile.uid, activeProfile.displayName),
    },
  };
}
