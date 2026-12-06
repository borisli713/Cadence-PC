import {
  collection,
  doc,
  getDoc,
  onSnapshot,
  query,
  runTransaction,
  serverTimestamp,
  Timestamp,
  where,
  writeBatch,
} from 'firebase/firestore';
import { auth, db, handleFirestoreError, OperationType } from './firebase';
import {
  ApprovalStatus,
  BOOTSTRAPPED_ADMIN_EMAIL,
  NotificationCategory,
  parseApprovalStatus,
  parseNotificationCategory,
  parseScheduleChangeType,
  parseShiftReportStatus,
  parseShiftStatus,
  parseSubmissionStatus,
  parseUserRole,
  ScheduleChangeType,
  ShiftReportStatus,
  ShiftStatus,
  SubmissionStatus,
  UserRole,
} from './constants';
import {
  addDaysIso,
  buildFairnessArrangementPlan,
  buildOpenShiftAssignmentPlan,
  computeShiftHours,
  formatHours,
  generateWeeklyFairnessSchedule,
  getMondayIso,
} from './utils';
import { isTauriDesktop, tauriInvoke } from './bridge';

const CHUNK_SIZE = 400;

function requireUserId() {
  const uid = auth.currentUser?.uid;
  if (!uid) throw new Error('User must be signed in before accessing Firestore.');
  return uid;
}

async function requireDesktopToken() {
  if (!isTauriDesktop()) return null;
  const current = auth.currentUser;
  if (!current) throw new Error('User must be signed in before accessing Firestore.');
  return { uid: current.uid, idToken: await current.getIdToken() };
}

function newId(prefix) {
  const cryptoApi = globalThis.crypto;
  if (cryptoApi && typeof cryptoApi.randomUUID === 'function') {
    return `${prefix}_${cryptoApi.randomUUID().replace(/-/g, '').slice(0, 16)}`;
  }
  if (cryptoApi && typeof cryptoApi.getRandomValues === 'function') {
    const bytes = new Uint8Array(8);
    cryptoApi.getRandomValues(bytes);
    const rand = Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
    return `${prefix}_${rand}`;
  }
  throw new Error('Cryptographically secure random generator is unavailable.');
}

const round2 = (v) => Math.round(v * 100) / 100;
const asTimestamp = (v) => (v instanceof Timestamp ? v : null);
const asStr = (v, fb = '') => (typeof v === 'string' ? v : fb);
const asNum = (v, fb = 0) => (typeof v === 'number' && Number.isFinite(v) ? v : fb);
const asBool = (v, fb = false) => (typeof v === 'boolean' ? v : fb);
const tsSec = (ts) => (ts ? ts.seconds : 0);

async function commitOps(ops, errorOp, errorPath) {
  if (!ops.length) return;
  try {
    for (let i = 0; i < ops.length; i += CHUNK_SIZE) {
      const batch = writeBatch(db);
      for (const op of ops.slice(i, i + CHUNK_SIZE)) {
        if (op.kind === 'set') batch.set(op.ref, op.data);
        else if (op.kind === 'update') batch.update(op.ref, op.data);
        else batch.delete(op.ref);
      }
      await batch.commit();
    }
  } catch (e) {
    handleFirestoreError(e, errorOp, errorPath);
  }
}

function makeNotifOp(recipientUid, title, message, category, relatedShiftId, actorUid) {
  const id = newId('ntf');
  return {
    kind: 'set',
    ref: doc(db, 'notifications', id),
    data: {
      id,
      recipientUid,
      title,
      message: message.slice(0, 400),
      category,
      relatedShiftId,
      isRead: false,
      actorUid,
      createdAt: serverTimestamp(),
      updatedAt: serverTimestamp(),
    },
  };
}

function makeShiftData(p) {
  const isOpen = p.status === ShiftStatus.OPEN;
  const base = {
    title: (p.title.trim() || 'Assigned Shift').slice(0, 120),
    department: p.department.trim().slice(0, 60),
    date: p.date,
    startTime: p.startTime,
    endTime: p.endTime,
    durationHours: p.durationHours,
    assignedUid: isOpen ? '' : p.assignedUid,
    assignedName: isOpen ? '' : p.assignedName,
    status: p.status,
    fairnessNote: p.fairnessNote.slice(0, 300),
    updatedAt: serverTimestamp(),
  };
  if (p.includeCreatedAt) {
    base.id = p.id;
    base.candidateUids = p.candidateUids.slice(0, 20);
    base.visibility = 'team';
    base.createdBy = p.createdBy;
    base.createdAt = serverTimestamp();
  }
  return base;
}

function mapUserProfile(id, d) {
  if (!d) return null;
  return {
    uid: asStr(d.uid, id),
    email: asStr(d.email),
    displayName: asStr(d.displayName, 'Team Member'),
    role: parseUserRole(d.role),
    department: asStr(d.department, 'Operations'),
    weeklyHoursTarget: asNum(d.weeklyHoursTarget, 40),
    pushNotificationsEnabled: asBool(d.pushNotificationsEnabled, true),
    createdAt: asTimestamp(d.createdAt),
    updatedAt: asTimestamp(d.updatedAt),
  };
}

const mapStaffEntry = (snap) => {
  const d = snap.data();
  return {
    uid: asStr(d.uid, snap.id),
    displayName: asStr(d.displayName, 'Team Member'),
    role: parseUserRole(d.role),
    department: asStr(d.department, 'Operations'),
    totalHoursWorked: asNum(d.totalHoursWorked, 0),
    scheduledHoursThisWeek: asNum(d.scheduledHoursThisWeek, 0),
    weeklyHoursTarget: asNum(d.weeklyHoursTarget, 40),
    lastAssignedAt: asStr(d.lastAssignedAt),
    isSampleRoster: asBool(d.isSampleRoster, false),
    updatedAt: asTimestamp(d.updatedAt),
  };
};

const mapShift = (snap) => {
  const d = snap.data();
  return {
    id: asStr(d.id, snap.id),
    title: asStr(d.title, 'Shift'),
    department: asStr(d.department, 'Operations'),
    date: asStr(d.date),
    startTime: asStr(d.startTime, '09:00'),
    endTime: asStr(d.endTime, '17:00'),
    durationHours: asNum(d.durationHours, 8),
    assignedUid: asStr(d.assignedUid),
    assignedName: asStr(d.assignedName),
    candidateUids: Array.isArray(d.candidateUids) ? d.candidateUids.filter((x) => typeof x === 'string') : [],
    status: parseShiftStatus(d.status),
    visibility: asStr(d.visibility, 'team'),
    fairnessNote: asStr(d.fairnessNote),
    createdBy: asStr(d.createdBy),
    createdAt: asTimestamp(d.createdAt),
    updatedAt: asTimestamp(d.updatedAt),
  };
};

const mapScheduleChange = (snap) => {
  const d = snap.data();
  return {
    id: asStr(d.id, snap.id),
    shiftId: asStr(d.shiftId),
    shiftTitle: asStr(d.shiftTitle, 'Shift'),
    requesterUid: asStr(d.requesterUid),
    requesterName: asStr(d.requesterName),
    type: parseScheduleChangeType(d.type),
    currentDate: asStr(d.currentDate),
    currentStartTime: asStr(d.currentStartTime),
    currentEndTime: asStr(d.currentEndTime),
    proposedDate: asStr(d.proposedDate),
    proposedStartTime: asStr(d.proposedStartTime),
    proposedEndTime: asStr(d.proposedEndTime),
    proposedAssigneeUid: asStr(d.proposedAssigneeUid),
    proposedAssigneeName: asStr(d.proposedAssigneeName),
    reason: asStr(d.reason),
    status: parseApprovalStatus(d.status),
    reviewedByUid: asStr(d.reviewedByUid),
    reviewedByName: asStr(d.reviewedByName),
    reviewNote: asStr(d.reviewNote),
    createdAt: asTimestamp(d.createdAt),
    updatedAt: asTimestamp(d.updatedAt),
  };
};

const mapShiftReport = (snap) => {
  const d = snap.data();
  return {
    id: asStr(d.id, snap.id),
    shiftId: asStr(d.shiftId),
    shiftTitle: asStr(d.shiftTitle, 'Shift Report'),
    staffUid: asStr(d.staffUid),
    staffName: asStr(d.staffName),
    department: asStr(d.department, 'Operations'),
    date: asStr(d.date),
    actualStartTime: asStr(d.actualStartTime),
    actualEndTime: asStr(d.actualEndTime),
    breakMinutes: asNum(d.breakMinutes, 0),
    workedHours: asNum(d.workedHours, 0),
    handoffNotes: asStr(d.handoffNotes),
    status: parseShiftReportStatus(d.status),
    verifiedByUid: asStr(d.verifiedByUid),
    createdAt: asTimestamp(d.createdAt),
    updatedAt: asTimestamp(d.updatedAt),
  };
};

const mapSubmission = (snap) => {
  const d = snap.data();
  return {
    id: asStr(d.id, snap.id),
    staffUid: asStr(d.staffUid),
    staffName: asStr(d.staffName),
    department: asStr(d.department, 'Operations'),
    date: asStr(d.date),
    startTime: asStr(d.startTime),
    endTime: asStr(d.endTime),
    shiftTitle: asStr(d.shiftTitle),
    notes: asStr(d.notes),
    status: parseSubmissionStatus(d.status),
    createdAt: asTimestamp(d.createdAt),
    updatedAt: asTimestamp(d.updatedAt),
  };
};

const mapTimeOff = (snap) => {
  const d = snap.data();
  return {
    id: asStr(d.id, snap.id),
    staffUid: asStr(d.staffUid),
    staffName: asStr(d.staffName),
    department: asStr(d.department, 'Operations'),
    startDate: asStr(d.startDate),
    endDate: asStr(d.endDate),
    reason: asStr(d.reason),
    status: parseApprovalStatus(d.status),
    reviewedByUid: asStr(d.reviewedByUid),
    reviewedByName: asStr(d.reviewedByName),
    reviewNote: asStr(d.reviewNote),
    createdAt: asTimestamp(d.createdAt),
    updatedAt: asTimestamp(d.updatedAt),
  };
};

const mapNotification = (snap) => {
  const d = snap.data();
  return {
    id: asStr(d.id, snap.id),
    recipientUid: asStr(d.recipientUid),
    title: asStr(d.title),
    message: asStr(d.message),
    category: parseNotificationCategory(d.category),
    relatedShiftId: asStr(d.relatedShiftId),
    isRead: asBool(d.isRead, false),
    actorUid: asStr(d.actorUid),
    createdAt: asTimestamp(d.createdAt),
    updatedAt: asTimestamp(d.updatedAt),
  };
};

function subscribeCol(q, path, mapper, sorter, onData, onError) {
  return onSnapshot(
    q,
    (snap) => onData(snap.docs.map(mapper).sort(sorter)),
    (err) => {
      try {
        handleFirestoreError(err, OperationType.LIST, path);
      } catch (e) {
        onError(e);
      }
    },
  );
}

export const subscribeStaffDirectory = (onData, onError) =>
  subscribeCol(
    query(collection(db, 'staffDirectory'), where('role', 'in', ['staff', 'manager'])),
    'staffDirectory',
    mapStaffEntry,
    (a, b) => a.displayName.toLowerCase().localeCompare(b.displayName.toLowerCase()),
    onData,
    onError,
  );

export function subscribeShifts(uid, onData, onError) {
  const teamMap = new Map();
  const assignedMap = new Map();
  const emit = () => {
    const merged = new Map([...teamMap, ...assignedMap]);
    onData(Array.from(merged.values()).sort((a, b) => (a.date !== b.date ? a.date.localeCompare(b.date) : a.startTime.localeCompare(b.startTime))));
  };
  const onErr = (err) => {
    try {
      handleFirestoreError(err, OperationType.LIST, 'shifts');
    } catch (e) {
      onError(e);
    }
  };
  const u1 = onSnapshot(query(collection(db, 'shifts'), where('visibility', '==', 'team')), (snap) => {
    teamMap.clear();
    snap.docs.forEach((d) => { const s = mapShift(d); teamMap.set(s.id, s); });
    emit();
  }, onErr);
  const u2 = onSnapshot(query(collection(db, 'shifts'), where('assignedUid', '==', uid)), (snap) => {
    assignedMap.clear();
    snap.docs.forEach((d) => { const s = mapShift(d); assignedMap.set(s.id, s); });
    emit();
  }, onErr);
  return () => { u1(); u2(); };
}

export function subscribeScheduleChanges(uid, isManager, onData, onError) {
  const byDesc = (a, b) => tsSec(b.updatedAt ?? b.createdAt) - tsSec(a.updatedAt ?? a.createdAt);
  if (isManager) return subscribeCol(collection(db, 'scheduleChanges'), 'scheduleChanges', mapScheduleChange, byDesc, onData, onError);
  const reqMap = new Map();
  const swapMap = new Map();
  const emit = () => onData(Array.from(new Map([...reqMap, ...swapMap]).values()).sort(byDesc));
  const onErr = (err) => {
    try {
      handleFirestoreError(err, OperationType.LIST, 'scheduleChanges');
    } catch (e) {
      onError(e);
    }
  };
  const u1 = onSnapshot(query(collection(db, 'scheduleChanges'), where('requesterUid', '==', uid)), (snap) => {
    reqMap.clear();
    snap.docs.forEach((d) => { const i = mapScheduleChange(d); reqMap.set(i.id, i); });
    emit();
  }, onErr);
  const u2 = onSnapshot(query(collection(db, 'scheduleChanges'), where('proposedAssigneeUid', '==', uid)), (snap) => {
    swapMap.clear();
    snap.docs.forEach((d) => { const i = mapScheduleChange(d); swapMap.set(i.id, i); });
    emit();
  }, onErr);
  return () => { u1(); u2(); };
}

export const subscribeShiftReports = (uid, isManager, onData, onError) =>
  subscribeCol(
    isManager ? collection(db, 'shiftReports') : query(collection(db, 'shiftReports'), where('staffUid', '==', uid)),
    'shiftReports',
    mapShiftReport,
    (a, b) => b.date.localeCompare(a.date),
    onData,
    onError,
  );

export const subscribeShiftSubmissions = (uid, isManager, onData, onError) =>
  subscribeCol(
    isManager ? collection(db, 'shiftSubmissions') : query(collection(db, 'shiftSubmissions'), where('staffUid', '==', uid)),
    'shiftSubmissions',
    mapSubmission,
    (a, b) => (a.date !== b.date ? a.date.localeCompare(b.date) : a.startTime.localeCompare(b.startTime)),
    onData,
    onError,
  );

export const subscribeTimeOffRequests = (uid, isManager, onData, onError) =>
  subscribeCol(
    isManager ? collection(db, 'timeOffRequests') : query(collection(db, 'timeOffRequests'), where('staffUid', '==', uid)),
    'timeOffRequests',
    mapTimeOff,
    (a, b) => tsSec(b.createdAt) - tsSec(a.createdAt),
    onData,
    onError,
  );

export const subscribeNotifications = (uid, isManager, onData, onError) =>
  subscribeCol(
    isManager ? collection(db, 'notifications') : query(collection(db, 'notifications'), where('recipientUid', '==', uid)),
    'notifications',
    mapNotification,
    (a, b) => tsSec(b.createdAt) - tsSec(a.createdAt),
    onData,
    onError,
  );

export function subscribeUserProfile(uid, email, initialProfile, onData, onWarning) {
  const isAdmin = email.trim().toLowerCase() === BOOTSTRAPPED_ADMIN_EMAIL;
  let latest = initialProfile;
  let hasMgr = false;
  const emit = () => onData({ ...latest, role: isAdmin || hasMgr ? UserRole.MANAGER : latest.role });
  const u1 = onSnapshot(doc(db, 'users', uid), (s) => { const p = mapUserProfile(uid, s.data()); if (p) latest = p; emit(); }, (e) => onWarning?.(e));
  const u2 = onSnapshot(doc(db, 'managers', uid), (s) => { hasMgr = s.exists(); emit(); }, (e) => onWarning?.(e));
  return () => { u1(); u2(); };
}

export async function ensureVerifiedUserProvisioned(user) {
  const email = (user.email ?? 'staff@cadence.app').trim();
  if (isTauriDesktop()) {
    const idToken = await user.getIdToken();
    const rustProfile = await tauriInvoke('repo_ensure_verified_user_provisioned_cmd', { idToken, uid: user.uid, email, displayName: user.displayName ?? '' });
    return { ...rustProfile, createdAt: null, updatedAt: null };
  }
  const uid = user.uid;
  const userRef = doc(db, 'users', uid);
  const staffRef = doc(db, 'staffDirectory', uid);
  let userSnap;
  try {
    userSnap = await getDoc(userRef);
  } catch (e) {
    handleFirestoreError(e, OperationType.GET, `users/${uid}`);
  }
  let managerExists = false;
  try {
    managerExists = (await getDoc(doc(db, 'managers', uid))).exists();
  } catch {
    managerExists = false;
  }
  const existing = userSnap.exists() ? mapUserProfile(uid, userSnap.data()) : null;
  const effectiveRole = email.toLowerCase() === BOOTSTRAPPED_ADMIN_EMAIL || managerExists ? UserRole.MANAGER : (existing?.role ?? UserRole.STAFF);
  const cleanName = (existing?.displayName?.trim() || user.displayName?.trim() || email.split('@')[0]?.trim() || 'Team Member').slice(0, 80);

  let profile;
  if (!existing) {
    await commitOps([{ kind: 'set', ref: userRef, data: { uid, email, displayName: cleanName, role: effectiveRole, department: 'Operations', weeklyHoursTarget: 40, pushNotificationsEnabled: true, createdAt: serverTimestamp(), updatedAt: serverTimestamp() } }], OperationType.CREATE, `users/${uid}`);
    profile = { uid, email, displayName: cleanName, role: effectiveRole, department: 'Operations', weeklyHoursTarget: 40, pushNotificationsEnabled: true, createdAt: null, updatedAt: null };
  } else {
    if (existing.role !== effectiveRole) {
      await commitOps([{ kind: 'update', ref: userRef, data: { role: effectiveRole, updatedAt: serverTimestamp() } }], OperationType.UPDATE, `users/${uid}`);
    }
    profile = { ...existing, role: effectiveRole };
  }

  let staffSnap;
  try {
    staffSnap = await getDoc(staffRef);
  } catch (e) {
    handleFirestoreError(e, OperationType.GET, `staffDirectory/${uid}`);
  }
  if (!staffSnap.exists()) {
    await commitOps([{ kind: 'set', ref: staffRef, data: { uid, displayName: profile.displayName, role: effectiveRole, department: profile.department, totalHoursWorked: 0, scheduledHoursThisWeek: 0, weeklyHoursTarget: profile.weeklyHoursTarget, lastAssignedAt: '', isSampleRoster: false, updatedAt: serverTimestamp() } }], OperationType.CREATE, `staffDirectory/${uid}`);
  } else if (parseUserRole(staffSnap.data()?.role) !== effectiveRole) {
    try {
      const b = writeBatch(db);
      b.update(staffRef, { role: effectiveRole, updatedAt: serverTimestamp() });
      await b.commit();
    } catch {
      // Non-manager staff cannot mutate role directly
    }
  }
  return profile;
}

export async function updateUserPreferences(uid, displayName, department, weeklyHoursTarget, pushNotificationsEnabled) {
  const dt = await requireDesktopToken();
  if (dt) {
    await tauriInvoke('repo_update_user_preferences_cmd', { idToken: dt.idToken, actorUid: dt.uid, uid, displayName, department, weeklyHoursTarget, pushNotificationsEnabled });
    return;
  }
  if (requireUserId() !== uid) throw new Error('Cannot update another user preferences.');
  const cleanName = displayName.trim().slice(0, 80);
  const cleanDept = department.trim().slice(0, 60);
  const target = Math.min(80, Math.max(1, weeklyHoursTarget));
  await commitOps([
    { kind: 'update', ref: doc(db, 'users', uid), data: { displayName: cleanName, department: cleanDept, weeklyHoursTarget: target, pushNotificationsEnabled, updatedAt: serverTimestamp() } },
    { kind: 'update', ref: doc(db, 'staffDirectory', uid), data: { displayName: cleanName, department: cleanDept, weeklyHoursTarget: target, updatedAt: serverTimestamp() } },
  ], OperationType.UPDATE, `users/${uid}`);
}

export async function createShift(title, department, date, startTime, endTime, assignedUid, assignedName, candidateUids, status, fairnessNote, createdBy) {
  const dt = await requireDesktopToken();
  if (dt) {
    return tauriInvoke('repo_create_shift_cmd', { idToken: dt.idToken, actorUid: dt.uid, title, department, date, startTime, endTime, assignedUid, assignedName, candidateUids, status, fairnessNote, createdBy });
  }
  const actorUid = requireUserId();
  const id = newId('shift');
  const cleanTitle = (title.trim() || 'Assigned Shift').slice(0, 120);
  const effectiveUid = status === ShiftStatus.OPEN ? '' : assignedUid;
  const ops = [{ kind: 'set', ref: doc(db, 'shifts', id), data: makeShiftData({ id, title: cleanTitle, department, date, startTime, endTime, durationHours: computeShiftHours(startTime, endTime), assignedUid, assignedName, candidateUids, status, fairnessNote, createdBy: createdBy || actorUid, includeCreatedAt: true }) }];
  if (effectiveUid && effectiveUid !== actorUid && status !== ShiftStatus.OPEN) {
    ops.push(makeNotifOp(effectiveUid, 'New Shift Assigned', `${cleanTitle} on ${date} (${startTime}-${endTime}) was assigned to you.`, NotificationCategory.SHIFT_ASSIGNED, id, actorUid));
  }
  await commitOps(ops, OperationType.CREATE, `shifts/${id}`);
  return id;
}

export async function updateShift(shiftId, title, department, date, startTime, endTime, assignedUid, assignedName, status, fairnessNote) {
  const dt = await requireDesktopToken();
  if (dt) {
    await tauriInvoke('repo_update_shift_cmd', { idToken: dt.idToken, actorUid: dt.uid, shiftId, title, department, date, startTime, endTime, assignedUid, assignedName, status, fairnessNote });
    return;
  }
  const actorUid = requireUserId();
  const docRef = doc(db, 'shifts', shiftId);
  let prev = null;
  try {
    const prevSnap = await getDoc(docRef);
    if (prevSnap.exists()) prev = mapShift(prevSnap);
  } catch {
    prev = null;
  }
  const effectiveUid = status === ShiftStatus.OPEN ? '' : assignedUid;
  const cleanTitle = (title.trim() || 'Assigned Shift').slice(0, 120);
  const ops = [{ kind: 'update', ref: docRef, data: makeShiftData({ id: shiftId, title: cleanTitle, department, date, startTime, endTime, durationHours: computeShiftHours(startTime, endTime), assignedUid, assignedName, candidateUids: [], status, fairnessNote, createdBy: actorUid, includeCreatedAt: false }) }];
  if (effectiveUid && effectiveUid !== actorUid && status !== ShiftStatus.OPEN) {
    const isNew = !prev || prev.assignedUid !== effectiveUid || prev.status === ShiftStatus.OPEN;
    const changed = Boolean(prev && (prev.date !== date || prev.startTime !== startTime || prev.endTime !== endTime || prev.title !== cleanTitle));
    if (isNew || changed) {
      ops.push(makeNotifOp(effectiveUid, isNew ? 'New Shift Assigned' : 'Shift Schedule Updated', isNew ? `${cleanTitle} on ${date} (${startTime}-${endTime}) was assigned to you.` : `Your shift ${cleanTitle} was updated to ${date} (${startTime}-${endTime}).`, NotificationCategory.SHIFT_ASSIGNED, shiftId, actorUid));
    }
  }
  await commitOps(ops, OperationType.UPDATE, `shifts/${shiftId}`);
}

export async function deleteShift(shiftId) {
  const dt = await requireDesktopToken();
  if (dt) {
    await tauriInvoke('repo_delete_shift_cmd', { idToken: dt.idToken, shiftId });
    return;
  }
  requireUserId();
  await commitOps([{ kind: 'delete', ref: doc(db, 'shifts', shiftId) }], OperationType.DELETE, `shifts/${shiftId}`);
}

export async function submitScheduleChangeRequest(shift, requesterUid, requesterName, type, proposedDate, proposedStartTime, proposedEndTime, proposedAssigneeUid, proposedAssigneeName, reason, isManager = false) {
  const dt = await requireDesktopToken();
  if (dt) {
    return tauriInvoke('repo_submit_schedule_change_cmd', { idToken: dt.idToken, shift, requesterUid, requesterName, isManager, requestType: type, proposedDate, proposedStartTime, proposedEndTime, proposedAssigneeUid, proposedAssigneeName, reason });
  }
  requireUserId();
  const id = newId('chg');
  const ops = [{ kind: 'set', ref: doc(db, 'scheduleChanges', id), data: { id, shiftId: shift.id, shiftTitle: shift.title, requesterUid, requesterName, type, currentDate: shift.date, currentStartTime: shift.startTime, currentEndTime: shift.endTime, proposedDate, proposedStartTime, proposedEndTime, proposedAssigneeUid, proposedAssigneeName, reason: reason.trim().slice(0, 400), status: ApprovalStatus.PENDING, reviewedByUid: '', reviewedByName: '', reviewNote: '', createdAt: serverTimestamp(), updatedAt: serverTimestamp() } }];
  if (type !== ScheduleChangeType.CLAIM && shift.assignedUid === requesterUid) {
    ops.push({ kind: 'update', ref: doc(db, 'shifts', shift.id), data: { status: ShiftStatus.PENDING_CHANGE, updatedAt: serverTimestamp() } });
  }
  await commitOps(ops, OperationType.CREATE, `scheduleChanges/${id}`);
  return id;
}

function buildShiftApprovalUpdates(req, shift) {
  const durationHours = computeShiftHours(req.proposedStartTime, req.proposedEndTime);
  if (req.type === ScheduleChangeType.DROP) {
    return { status: ShiftStatus.OPEN, assignedUid: '', assignedName: '', fairnessNote: 'Opened via approved drop request', updatedAt: serverTimestamp() };
  }
  if (req.proposedAssigneeUid && req.proposedAssigneeName) {
    return { date: req.proposedDate, startTime: req.proposedStartTime, endTime: req.proposedEndTime, durationHours, assignedUid: req.proposedAssigneeUid, assignedName: req.proposedAssigneeName, status: ShiftStatus.SCHEDULED, fairnessNote: `Updated via approved ${req.type.replace('_', ' ')}`, updatedAt: serverTimestamp() };
  }
  return { date: req.proposedDate, startTime: req.proposedStartTime, endTime: req.proposedEndTime, durationHours, status: ShiftStatus.SCHEDULED, fairnessNote: `Time updated via approved request (was ${shift?.startTime ?? req.currentStartTime}-${shift?.endTime ?? req.currentEndTime})`, updatedAt: serverTimestamp() };
}

export async function decideScheduleChange(req, shift, decision, reviewerUid, reviewerName, reviewNote) {
  const dt = await requireDesktopToken();
  if (dt) {
    await tauriInvoke('repo_decide_schedule_change_cmd', { idToken: dt.idToken, req, linkedShift: shift ?? null, decision, reviewerUid, reviewerName, reviewNote });
    return;
  }
  requireUserId();
  const isApproved = decision === ApprovalStatus.APPROVED;
  try {
    await runTransaction(db, async (tx) => {
      const reqRef = doc(db, 'scheduleChanges', req.id);
      const reqSnap = await tx.get(reqRef);
      if (!reqSnap.exists()) throw new Error('Schedule change request no longer exists.');
      const rd = reqSnap.data();
      if (parseApprovalStatus(rd.status) !== ApprovalStatus.PENDING) throw new Error('This schedule change request has already been resolved.');
      const liveReq = { ...req, shiftId: asStr(rd.shiftId, req.shiftId), shiftTitle: asStr(rd.shiftTitle, req.shiftTitle), requesterUid: asStr(rd.requesterUid, req.requesterUid), requesterName: asStr(rd.requesterName, req.requesterName), type: parseScheduleChangeType(rd.type), currentDate: asStr(rd.currentDate, req.currentDate), currentStartTime: asStr(rd.currentStartTime, req.currentStartTime), currentEndTime: asStr(rd.currentEndTime, req.currentEndTime), proposedDate: asStr(rd.proposedDate, req.proposedDate), proposedStartTime: asStr(rd.proposedStartTime, req.proposedStartTime), proposedEndTime: asStr(rd.proposedEndTime, req.proposedEndTime), proposedAssigneeUid: asStr(rd.proposedAssigneeUid, req.proposedAssigneeUid), proposedAssigneeName: asStr(rd.proposedAssigneeName, req.proposedAssigneeName) };
      const shiftRef = liveReq.shiftId ? doc(db, 'shifts', liveReq.shiftId) : null;
      const shiftSnap = shiftRef ? await tx.get(shiftRef) : null;
      const sd = shiftSnap?.exists() ? shiftSnap.data() : null;
      const liveShift = sd ? { ...(shift ?? {}), id: liveReq.shiftId, date: asStr(sd.date, liveReq.currentDate), startTime: asStr(sd.startTime, liveReq.currentStartTime), endTime: asStr(sd.endTime, liveReq.currentEndTime), assignedUid: asStr(sd.assignedUid), assignedName: asStr(sd.assignedName), status: parseShiftStatus(sd.status) } : null;

      if (isApproved) {
        if (!liveShift) throw new Error('The linked shift for this request no longer exists.');
        if (liveShift.status === ShiftStatus.COMPLETED) throw new Error('Completed shifts cannot be modified by schedule change approvals.');
        if (liveReq.type === ScheduleChangeType.CLAIM) {
          if (liveShift.status !== ShiftStatus.OPEN || liveShift.assignedUid.trim()) throw new Error('This open shift was already claimed or assigned concurrently.');
        } else if (liveShift.assignedUid.trim() && liveShift.assignedUid !== liveReq.requesterUid) {
          throw new Error('Shift assignment changed since this request was submitted.');
        }
      }

      const typeLabel = liveReq.type.replace('_', ' ');
      tx.update(reqRef, { status: decision, reviewedByUid: reviewerUid, reviewedByName: reviewerName, reviewNote: reviewNote.trim().slice(0, 300), updatedAt: serverTimestamp() });
      if (shiftRef && liveShift) {
        tx.update(shiftRef, isApproved ? buildShiftApprovalUpdates(liveReq, liveShift) : { status: liveShift.assignedUid.trim() ? ShiftStatus.SCHEDULED : ShiftStatus.OPEN, updatedAt: serverTimestamp() });
      }
      const reqNotif = makeNotifOp(liveReq.requesterUid, isApproved ? 'Schedule Change Approved' : 'Schedule Change Denied', isApproved ? `Your ${typeLabel} for ${liveReq.shiftTitle} (${liveReq.proposedDate} ${liveReq.proposedStartTime}-${liveReq.proposedEndTime}) was approved by ${reviewerName}.` : `Your ${typeLabel} for ${liveReq.shiftTitle} was denied by ${reviewerName}.${reviewNote.trim() ? ` Note: ${reviewNote.trim()}` : ''}`, isApproved ? NotificationCategory.SHIFT_APPROVED : NotificationCategory.SHIFT_DENIED, liveReq.shiftId, reviewerUid);
      tx.set(reqNotif.ref, reqNotif.data);
      if (isApproved && liveReq.proposedAssigneeUid && liveReq.proposedAssigneeUid !== liveReq.requesterUid) {
        const asgNotif = makeNotifOp(liveReq.proposedAssigneeUid, 'Shift Reassigned to You', `${liveReq.shiftTitle} on ${liveReq.proposedDate} (${liveReq.proposedStartTime}-${liveReq.proposedEndTime}) was approved for you by ${reviewerName}.`, NotificationCategory.SHIFT_ASSIGNED, liveReq.shiftId, reviewerUid);
        tx.set(asgNotif.ref, asgNotif.data);
      }
    });
  } catch (e) {
    handleFirestoreError(e, OperationType.WRITE, `scheduleChanges/${req.id}`);
  }
}

export async function acceptAllPendingChanges(pendingRequests, shifts, reviewerUid, reviewerName) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_accept_all_pending_cmd', { idToken: dt.idToken, pendingRequests, shifts, reviewerUid, reviewerName });
  requireUserId();
  if (!pendingRequests.length) return 0;
  const byId = new Map(shifts.map((s) => [s.id, s]));
  let count = 0;
  const touched = new Set();
  for (const req of pendingRequests) {
    if (touched.has(req.shiftId)) continue;
    try {
      await decideScheduleChange(req, byId.get(req.shiftId), ApprovalStatus.APPROVED, reviewerUid, reviewerName, 'Approved via Accept All');
      touched.add(req.shiftId);
      count++;
    } catch {
      // Skip items concurrently resolved or already taken
    }
  }
  return count;
}

export async function submitShiftReport(shiftId, shiftTitle, staffUid, staffName, department, date, actualStartTime, actualEndTime, breakMinutes, handoffNotes) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_submit_shift_report_cmd', { idToken: dt.idToken, shiftId, shiftTitle, staffUid, staffName, department, date, actualStartTime, actualEndTime, breakMinutes, handoffNotes });
  requireUserId();
  const id = newId('rep');
  const clampedBreak = Math.min(180, Math.max(0, Math.round(breakMinutes)));
  await commitOps([{ kind: 'set', ref: doc(db, 'shiftReports', id), data: { id, shiftId, shiftTitle: shiftTitle.trim().slice(0, 120), staffUid, staffName, department: department.trim().slice(0, 60), date, actualStartTime, actualEndTime, breakMinutes: clampedBreak, workedHours: computeShiftHours(actualStartTime, actualEndTime, clampedBreak), handoffNotes: handoffNotes.trim().slice(0, 600), status: ShiftReportStatus.SUBMITTED, verifiedByUid: '', createdAt: serverTimestamp(), updatedAt: serverTimestamp() } }], OperationType.CREATE, `shiftReports/${id}`);
  return id;
}

export async function verifyOrFlagShiftReport(report, status, verifierUid, staffEntry, linkedShift) {
  const dt = await requireDesktopToken();
  if (dt) {
    await tauriInvoke('repo_verify_or_flag_report_cmd', { idToken: dt.idToken, report, status, verifierUid, staffEntry: staffEntry ?? null, linkedShift: linkedShift ?? null });
    return;
  }
  requireUserId();
  try {
    await runTransaction(db, async (tx) => {
      const repRef = doc(db, 'shiftReports', report.id);
      const repSnap = await tx.get(repRef);
      if (!repSnap.exists()) throw new Error('Shift report no longer exists.');
      const rd = repSnap.data();
      const liveStatus = parseShiftReportStatus(rd.status);
      if (liveStatus === status) throw new Error('This shift report has already been marked with the requested status.');
      const staffUid = asStr(rd.staffUid, report.staffUid);
      const shiftId = asStr(rd.shiftId, report.shiftId);
      const workedHours = asNum(rd.workedHours, report.workedHours);
      const shiftTitle = asStr(rd.shiftTitle, report.shiftTitle);
      const date = asStr(rd.date, report.date);
      const staffRef = staffUid ? doc(db, 'staffDirectory', staffUid) : null;
      const shiftRef = shiftId ? doc(db, 'shifts', shiftId) : null;
      const staffSnap = staffRef ? await tx.get(staffRef) : null;
      const shiftSnap = shiftRef ? await tx.get(shiftRef) : null;
      const wasVerified = liveStatus === ShiftReportStatus.VERIFIED;
      const becomesVerified = status === ShiftReportStatus.VERIFIED;
      const delta = !wasVerified && becomesVerified ? workedHours : wasVerified && !becomesVerified ? -workedHours : 0;

      tx.update(repRef, { status, verifiedByUid: verifierUid, updatedAt: serverTimestamp() });
      if (Math.abs(delta) > 0.001 && staffRef && staffSnap?.exists()) {
        const cur = asNum(staffSnap.data().totalHoursWorked, staffEntry?.totalHoursWorked ?? 0);
        tx.update(staffRef, { totalHoursWorked: Math.min(10000, Math.max(0, round2(cur + delta))), updatedAt: serverTimestamp() });
      }
      if (becomesVerified && shiftRef && shiftSnap?.exists() && parseShiftStatus(shiftSnap.data().status) !== ShiftStatus.COMPLETED) {
        tx.update(shiftRef, { status: ShiftStatus.COMPLETED, updatedAt: serverTimestamp() });
      }
      const notif = makeNotifOp(staffUid, becomesVerified ? 'Shift Report Verified' : 'Shift Report Flagged', becomesVerified ? `Your ${formatHours(workedHours)}h shift report for ${shiftTitle} (${date}) was verified.` : `Your shift report for ${shiftTitle} (${date}) was flagged for review.`, NotificationCategory.REPORT_VERIFIED, shiftId, verifierUid);
      tx.set(notif.ref, notif.data);
    });
  } catch (e) {
    handleFirestoreError(e, OperationType.UPDATE, `shiftReports/${report.id}`);
  }
}

export async function markNotificationRead(notificationId, isRead) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_mark_notification_read_cmd', { idToken: dt.idToken, notificationId, isRead });
  requireUserId();
  await commitOps([{ kind: 'update', ref: doc(db, 'notifications', notificationId), data: { isRead, updatedAt: serverTimestamp() } }], OperationType.UPDATE, `notifications/${notificationId}`);
}

export async function markAllNotificationsRead(notifications) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_mark_all_notifications_read_cmd', { idToken: dt.idToken, notifications });
  requireUserId();
  await commitOps(notifications.filter((n) => !n.isRead).map((n) => ({ kind: 'update', ref: doc(db, 'notifications', n.id), data: { isRead: true, updatedAt: serverTimestamp() } })), OperationType.UPDATE, 'notifications');
}

export async function sendTestPushNotification(uid, displayName) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_send_test_notification_cmd', { idToken: dt.idToken, actorUid: dt.uid, recipientUid: uid, displayName });
  const actorUid = requireUserId();
  await commitOps([makeNotifOp(uid, 'Cadence Alert Test', `Real-time notification channel active for ${displayName}.`, NotificationCategory.SHIFT_ASSIGNED, '', actorUid)], OperationType.CREATE, 'notifications');
}

async function commitAssignmentPlan(items, actorUid, title, category, buildMsg) {
  requireUserId();
  if (!items.length) return 0;
  const nowIso = new Date().toISOString();
  const ops = [];
  for (const item of items) {
    ops.push(
      { kind: 'update', ref: doc(db, 'shifts', item.shift.id), data: { assignedUid: item.chosenUid, assignedName: item.chosenName, status: ShiftStatus.SCHEDULED, fairnessNote: item.reason.slice(0, 300), updatedAt: serverTimestamp() } },
      { kind: 'update', ref: doc(db, 'staffDirectory', item.chosenUid), data: { lastAssignedAt: nowIso, updatedAt: serverTimestamp() } },
      makeNotifOp(item.chosenUid, title, buildMsg(item), category, item.shift.id, actorUid),
    );
  }
  await commitOps(ops, OperationType.WRITE, 'shifts');
  return items.length;
}

export async function commitFairnessPlanInRust(shifts, staffDirectory, timeOffRequests, actorUid) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_commit_fairness_plan_cmd', { idToken: dt.idToken, actorUid: dt.uid, shifts, staffDirectory, timeOffRequests });
  return commitAssignmentPlan(buildFairnessArrangementPlan(shifts, staffDirectory, timeOffRequests), actorUid, 'Overlap Resolved by Fairness', NotificationCategory.FAIRNESS_REBALANCED, (i) => `${i.shift.title} (${i.shift.date} ${i.shift.startTime}-${i.shift.endTime}) assigned to you. ${i.reason}`);
}

export async function commitOpenShiftPlanInRust(shifts, staffDirectory, submissions, timeOffRequests, requireExplicitSubmission, actorUid) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_commit_open_shift_plan_cmd', { idToken: dt.idToken, actorUid: dt.uid, shifts, staffDirectory, submissions, timeOffRequests, requireExplicitSubmission });
  return commitAssignmentPlan(buildOpenShiftAssignmentPlan(shifts, staffDirectory, submissions, timeOffRequests, requireExplicitSubmission), actorUid, 'Open Shift Assigned', NotificationCategory.SHIFT_ASSIGNED, (i) => `${i.shift.title} on ${i.shift.date} (${i.shift.startTime}-${i.shift.endTime}) assigned to you.`);
}

export async function generateWeeklyScheduleInRust(mondayIso, slots, staffDirectory, existingShifts, submissions, timeOffRequests, actorUid) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_generate_weekly_schedule_cmd', { idToken: dt.idToken, actorUid: dt.uid, mondayIso, slots, staffDirectory, existingShifts, submissions, timeOffRequests });
  const planned = generateWeeklyFairnessSchedule(mondayIso, slots, staffDirectory, existingShifts, submissions, timeOffRequests);
  requireUserId();
  if (!planned.length) return { assigned: 0, open: 0 };
  const nowIso = new Date().toISOString();
  const ops = [];
  let assigned = 0;
  let open = 0;
  const touched = new Set();
  for (const spec of planned) {
    const shiftId = newId('shift');
    const hasAssignee = spec.status !== ShiftStatus.OPEN && spec.assignedUid.trim().length > 0;
    if (hasAssignee) assigned++; else open++;
    ops.push({ kind: 'set', ref: doc(db, 'shifts', shiftId), data: makeShiftData({ ...spec, id: shiftId, createdBy: actorUid, includeCreatedAt: true }) });
    if (hasAssignee) {
      touched.add(spec.assignedUid);
      ops.push(makeNotifOp(spec.assignedUid, 'Weekly Schedule Published', `You were scheduled for ${spec.title} on ${spec.date} (${spec.startTime}-${spec.endTime}).`, NotificationCategory.SHIFT_ASSIGNED, shiftId, actorUid));
    }
  }
  for (const uid of touched) ops.push({ kind: 'update', ref: doc(db, 'staffDirectory', uid), data: { lastAssignedAt: nowIso, updatedAt: serverTimestamp() } });
  await commitOps(ops, OperationType.WRITE, 'shifts');
  return { assigned, open };
}

export async function submitShiftAvailabilityBatch(staffUid, staffName, department, dates, startTime, endTime, shiftTitle, notes) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_submit_availability_batch_cmd', { idToken: dt.idToken, staffUid, staffName, department, dates, startTime, endTime, shiftTitle, notes });
  requireUserId();
  const uniqueDates = [...new Set(dates)];
  await commitOps(uniqueDates.map((d) => {
    const id = newId('sub');
    return { kind: 'set', ref: doc(db, 'shiftSubmissions', id), data: { id, staffUid, staffName, department: department.trim().slice(0, 60), date: d, startTime, endTime, shiftTitle: shiftTitle.trim().slice(0, 120), notes: notes.trim().slice(0, 300), status: SubmissionStatus.SUBMITTED, createdAt: serverTimestamp(), updatedAt: serverTimestamp() } };
  }), OperationType.CREATE, 'shiftSubmissions');
  return uniqueDates.length;
}

export async function withdrawShiftSubmission(submissionId) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_withdraw_submission_cmd', { idToken: dt.idToken, submissionId });
  requireUserId();
  await commitOps([{ kind: 'update', ref: doc(db, 'shiftSubmissions', submissionId), data: { status: SubmissionStatus.WITHDRAWN, updatedAt: serverTimestamp() } }], OperationType.UPDATE, `shiftSubmissions/${submissionId}`);
}

export async function createTimeOffRequest(staffUid, staffName, department, startDate, endDate, reason) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_create_time_off_cmd', { idToken: dt.idToken, staffUid, staffName, department, startDate, endDate, reason });
  requireUserId();
  const id = newId('to');
  await commitOps([{ kind: 'set', ref: doc(db, 'timeOffRequests', id), data: { id, staffUid, staffName, department: department.trim().slice(0, 60), startDate, endDate, reason: reason.trim().slice(0, 400), status: ApprovalStatus.PENDING, reviewedByUid: '', reviewedByName: '', reviewNote: '', createdAt: serverTimestamp(), updatedAt: serverTimestamp() } }], OperationType.CREATE, `timeOffRequests/${id}`);
  return id;
}

export async function withdrawTimeOffRequest(requestId) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_withdraw_time_off_cmd', { idToken: dt.idToken, requestId });
  requireUserId();
  await commitOps([{ kind: 'delete', ref: doc(db, 'timeOffRequests', requestId) }], OperationType.DELETE, `timeOffRequests/${requestId}`);
}

export async function decideTimeOffRequest(req, decision, reviewerUid, reviewerName, reviewNote) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_decide_time_off_cmd', { idToken: dt.idToken, req, decision, reviewerUid, reviewerName, reviewNote });
  requireUserId();
  const isApproved = decision === ApprovalStatus.APPROVED;
  try {
    await runTransaction(db, async (tx) => {
      const reqRef = doc(db, 'timeOffRequests', req.id);
      const reqSnap = await tx.get(reqRef);
      if (!reqSnap.exists()) throw new Error('Time off request no longer exists.');
      const d = reqSnap.data();
      if (parseApprovalStatus(d.status) !== ApprovalStatus.PENDING) throw new Error('This time off request has already been resolved.');
      const staffUid = asStr(d.staffUid, req.staffUid);
      const startDate = asStr(d.startDate, req.startDate);
      const endDate = asStr(d.endDate, req.endDate);
      tx.update(reqRef, { status: decision, reviewedByUid: reviewerUid, reviewedByName: reviewerName, reviewNote: reviewNote.trim().slice(0, 300), updatedAt: serverTimestamp() });
      const notif = makeNotifOp(staffUid, isApproved ? 'Time Off Approved' : 'Time Off Denied', isApproved ? `Your time off request (${startDate} to ${endDate}) was approved by ${reviewerName}.` : `Your time off request (${startDate} to ${endDate}) was denied by ${reviewerName}.${reviewNote.trim() ? ` Note: ${reviewNote.trim()}` : ''}`, isApproved ? NotificationCategory.TIME_OFF_APPROVED : NotificationCategory.TIME_OFF_DENIED, '', reviewerUid);
      tx.set(notif.ref, notif.data);
    });
  } catch (e) {
    handleFirestoreError(e, OperationType.UPDATE, `timeOffRequests/${req.id}`);
  }
}

export async function addRosterStaffMember(displayName, department, weeklyHoursTarget, role) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_add_roster_staff_cmd', { idToken: dt.idToken, displayName, department, weeklyHoursTarget, role });
  requireUserId();
  const uid = newId('roster');
  await commitOps([{ kind: 'set', ref: doc(db, 'staffDirectory', uid), data: { uid, displayName: displayName.trim().slice(0, 80), role, department: department.trim().slice(0, 60), totalHoursWorked: 0, scheduledHoursThisWeek: 0, weeklyHoursTarget: Math.min(80, Math.max(1, weeklyHoursTarget)), lastAssignedAt: '', isSampleRoster: false, updatedAt: serverTimestamp() } }], OperationType.CREATE, `staffDirectory/${uid}`);
  return uid;
}

export async function toggleManagerRole(targetEntry, grantManager, actorUid) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_toggle_manager_role_cmd', { idToken: dt.idToken, targetEntry, grantManager, actorUid });
  requireUserId();
  const newRole = grantManager ? UserRole.MANAGER : UserRole.STAFF;
  const ops = [
    grantManager ? { kind: 'set', ref: doc(db, 'managers', targetEntry.uid), data: { uid: targetEntry.uid, grantedBy: actorUid, createdAt: serverTimestamp() } } : { kind: 'delete', ref: doc(db, 'managers', targetEntry.uid) },
    { kind: 'update', ref: doc(db, 'staffDirectory', targetEntry.uid), data: { role: newRole, updatedAt: serverTimestamp() } },
  ];
  try {
    if ((await getDoc(doc(db, 'users', targetEntry.uid))).exists()) ops.push({ kind: 'update', ref: doc(db, 'users', targetEntry.uid), data: { role: newRole, updatedAt: serverTimestamp() } });
  } catch {
    // Non-fatal if user profile isn't readable
  }
  await commitOps(ops, OperationType.WRITE, `staffDirectory/${targetEntry.uid}`);
}

export async function seedSampleWorkspaceData(actorUid, actorName) {
  const dt = await requireDesktopToken();
  if (dt) return tauriInvoke('repo_seed_sample_workspace_cmd', { idToken: dt.idToken, actorUid: dt.uid, actorName });
  requireUserId();
  const day0 = getMondayIso();
  const day1 = addDaysIso(day0, 1);
  const day2 = addDaysIso(day0, 2);
  const day3 = addDaysIso(day0, 3);
  const ops = [
    ...[['sample_maya_patel', 'Maya Patel', 'Operations', 18, 8, 40, '2026-10-01T08:00:00Z'], ['sample_liam_brooks', 'Liam Brooks', 'Support', 36, 16, 40, '2026-11-10T08:00:00Z'], ['sample_noah_kim', 'Noah Kim', 'Operations', 24.5, 8, 32, '2026-11-05T08:00:00Z']].map(([uid, displayName, department, totalHoursWorked, scheduledHoursThisWeek, weeklyHoursTarget, lastAssignedAt]) => ({ kind: 'set', ref: doc(db, 'staffDirectory', uid), data: { uid, displayName, role: 'staff', department, totalHoursWorked, scheduledHoursThisWeek, weeklyHoursTarget, lastAssignedAt, isSampleRoster: true, updatedAt: serverTimestamp() } })),
    { kind: 'set', ref: doc(db, 'shifts', 'sample_shift_overlap_1'), data: makeShiftData({ id: 'sample_shift_overlap_1', title: 'Morning Operations Lead', department: 'Operations', date: day1, startTime: '07:00', endTime: '15:00', durationHours: 8, assignedUid: 'sample_liam_brooks', assignedName: 'Liam Brooks', candidateUids: ['sample_liam_brooks', 'sample_maya_patel'], status: ShiftStatus.CONFLICT, fairnessNote: '2 overlapping candidates — ready for fairness arrange', createdBy: actorUid, includeCreatedAt: true }) },
    { kind: 'set', ref: doc(db, 'shifts', 'sample_shift_open_slot'), data: makeShiftData({ id: 'sample_shift_open_slot', title: 'Evening Dispatch', department: 'Operations', date: day3, startTime: '15:00', endTime: '23:00', durationHours: 8, assignedUid: '', assignedName: '', candidateUids: ['sample_maya_patel', 'sample_noah_kim'], status: ShiftStatus.OPEN, fairnessNote: 'Open shift awaiting fairness assignment', createdBy: actorUid, includeCreatedAt: true }) },
    { kind: 'set', ref: doc(db, 'scheduleChanges', 'sample_change_req_2'), data: { id: 'sample_change_req_2', shiftId: 'sample_shift_overlap_1', shiftTitle: 'Morning Operations Lead', requesterUid: 'sample_liam_brooks', requesterName: 'Liam Brooks', type: ScheduleChangeType.TIME_CHANGE, currentDate: day1, currentStartTime: '07:00', currentEndTime: '15:00', proposedDate: day2, proposedStartTime: '08:00', proposedEndTime: '16:00', proposedAssigneeUid: '', proposedAssigneeName: '', reason: 'Transit schedule starts 1 hour later.', status: ApprovalStatus.PENDING, reviewedByUid: '', reviewedByName: '', reviewNote: '', createdAt: serverTimestamp(), updatedAt: serverTimestamp() } },
    { kind: 'set', ref: doc(db, 'shiftReports', 'sample_report_1'), data: { id: 'sample_report_1', shiftId: '', shiftTitle: 'Morning Operations Lead', staffUid: actorUid, staffName: actorName, department: 'Operations', date: day0, actualStartTime: '07:00', actualEndTime: '15:30', breakMinutes: 30, workedHours: 8, handoffNotes: 'Checklist complete; inventory restocked for midday team.', status: ShiftReportStatus.SUBMITTED, verifiedByUid: '', createdAt: serverTimestamp(), updatedAt: serverTimestamp() } },
  ];
  await commitOps(ops, OperationType.WRITE, 'staffDirectory');
}
