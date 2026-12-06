import {
  APP_DEFAULT_VERSION,
  ApprovalStatus,
  DEFAULT_WEEK_SLOTS,
  ShiftReportStatus,
  ShiftStatus,
  SubmissionStatus,
} from './constants';
import {
  getCurrentBcp47Tag,
  translateStatic,
} from './i18nStore';
import {
  getDesktopAppVersion,
  isTauriDesktop,
  openExternalUrl,
  tryInvoke,
} from './bridge';

// --- Time, Date & Fairness Engine ---

export function parseTimeToMinutes(hhmm) {
  const parts = String(hhmm || '').trim().split(':');
  const h = Number.parseInt(parts[0] ?? '0', 10);
  const m = Number.parseInt(parts[1] ?? '0', 10);
  return Number.isNaN(h) || Number.isNaN(m) ? 0 : h * 60 + m;
}

export function computeShiftHours(startTime, endTime, breakMinutes = 0) {
  const s = parseTimeToMinutes(startTime);
  let e = parseTimeToMinutes(endTime);
  if (e <= s) e += 24 * 60;
  return Math.round((Math.max(15, e - s - breakMinutes) / 60) * 100) / 100;
}

export function shiftsTimeOverlap(dateA, startA, endA, dateB, startB, endB) {
  if (dateA !== dateB) return false;
  const sA = parseTimeToMinutes(startA);
  let eA = parseTimeToMinutes(endA);
  if (eA <= sA) eA += 24 * 60;
  const sB = parseTimeToMinutes(startB);
  let eB = parseTimeToMinutes(endB);
  if (eB <= sB) eB += 24 * 60;
  return sA < eB && sB < eA;
}

export function findStaffConflicts(shifts, targetUid, date, startTime, endTime, excludeShiftId = null) {
  if (!targetUid.trim()) return [];
  return shifts.filter(
    (s) =>
      s.id !== excludeShiftId &&
      s.status !== ShiftStatus.OPEN &&
      s.assignedUid === targetUid &&
      shiftsTimeOverlap(s.date, s.startTime, s.endTime, date, startTime, endTime),
  );
}

export function isStaffOnApprovedTimeOff(staffUid, date, timeOffRequests) {
  if (!staffUid.trim() || !date.trim() || !timeOffRequests.length) {
    return { hasTimeOff: false, reason: null };
  }
  const match = timeOffRequests.find(
    (r) => r.staffUid === staffUid && r.status === ApprovalStatus.APPROVED && date >= r.startDate && date <= r.endDate,
  );
  return match ? { hasTimeOff: true, reason: match.reason } : { hasTimeOff: false, reason: null };
}

export function computeScheduledHoursByUid(shifts) {
  const map = {};
  for (const s of shifts) {
    if (s.assignedUid.trim() && s.status !== ShiftStatus.OPEN) {
      map[s.assignedUid] = (map[s.assignedUid] ?? 0) + s.durationHours;
    }
  }
  return map;
}

export function formatHours(value) {
  const rounded = Math.round(value * 10) / 10;
  return Number.isInteger(rounded) ? `${rounded}` : rounded.toFixed(1);
}

export function rankCandidatesByFairness(
  candidateUids,
  staffDirectory,
  allShifts,
  targetDate,
  startTime,
  endTime,
  excludeShiftId = null,
  timeOffRequests = [],
) {
  const scheduledByUid = computeScheduledHoursByUid(allShifts);
  const countByUid = {};
  for (const s of allShifts) {
    if (s.assignedUid.trim() && s.status !== ShiftStatus.OPEN) {
      countByUid[s.assignedUid] = (countByUid[s.assignedUid] ?? 0) + 1;
    }
  }
  const candidateSet = new Set(candidateUids);
  const pool = candidateUids.length > 0 ? staffDirectory.filter((s) => candidateSet.has(s.uid)) : staffDirectory;

  return pool
    .map((staff) => {
      const scheduled = scheduledByUid[staff.uid] ?? staff.scheduledHoursThisWeek;
      const target = Math.max(1, staff.weeklyHoursTarget);
      const hasConflict = findStaffConflicts(allShifts, staff.uid, targetDate, startTime, endTime, excludeShiftId).length > 0;
      const timeOff = isStaffOnApprovedTimeOff(staff.uid, targetDate, timeOffRequests);
      return {
        uid: staff.uid,
        displayName: staff.displayName,
        department: staff.department,
        totalHoursWorked: staff.totalHoursWorked,
        scheduledHoursThisWeek: Math.round(scheduled * 10) / 10,
        weeklyHoursTarget: target,
        utilizationRatio: (staff.totalHoursWorked + scheduled) / target,
        shiftsThisWeekCount: countByUid[staff.uid] ?? 0,
        lastAssignedAt: staff.lastAssignedAt,
        hasConflict,
        hasApprovedTimeOff: timeOff.hasTimeOff,
        timeOffReason: timeOff.reason,
      };
    })
    .sort((a, b) => {
      const aBlocked = a.hasConflict || a.hasApprovedTimeOff ? 1 : 0;
      const bBlocked = b.hasConflict || b.hasApprovedTimeOff ? 1 : 0;
      if (aBlocked !== bBlocked) return aBlocked - bBlocked;
      if (Math.abs(a.utilizationRatio - b.utilizationRatio) > 0.001) return a.utilizationRatio - b.utilizationRatio;
      if (a.shiftsThisWeekCount !== b.shiftsThisWeekCount) return a.shiftsThisWeekCount - b.shiftsThisWeekCount;
      if (Math.abs(a.totalHoursWorked - b.totalHoursWorked) > 0.001) return a.totalHoursWorked - b.totalHoursWorked;
      const aTime = a.lastAssignedAt.trim() || '0000';
      const bTime = b.lastAssignedAt.trim() || '0000';
      return aTime !== bTime ? aTime.localeCompare(bTime) : a.displayName.localeCompare(b.displayName);
    });
}

function bumpSimulatedStaff(dir, uid, hours) {
  const idx = dir.findIndex((m) => m.uid === uid);
  if (idx >= 0) {
    dir[idx] = {
      ...dir[idx],
      totalHoursWorked: dir[idx].totalHoursWorked + hours,
      scheduledHoursThisWeek: dir[idx].scheduledHoursThisWeek + hours,
    };
  }
}

export function buildFairnessArrangementPlan(shifts, staffDirectory, timeOffRequests = []) {
  const simDir = staffDirectory.map((s) => ({ ...s }));
  const plan = [];
  for (const shift of shifts) {
    if (!(shift.status === ShiftStatus.CONFLICT || shift.candidateUids.length > 1)) continue;
    const ranked = rankCandidatesByFairness(shift.candidateUids, simDir, shifts, shift.date, shift.startTime, shift.endTime, shift.id, timeOffRequests);
    const best = ranked.find((i) => !i.hasConflict && !i.hasApprovedTimeOff) ?? ranked[0];
    if (!best) continue;
    bumpSimulatedStaff(simDir, best.uid, shift.durationHours);
    plan.push({
      shift,
      previousUid: shift.assignedUid,
      previousName: shift.assignedName,
      chosenUid: best.uid,
      chosenName: best.displayName,
      reason: `Assigned to ${best.displayName} (${formatHours(best.totalHoursWorked)}h logged, ${best.shiftsThisWeekCount} shifts, ${Math.round(best.utilizationRatio * 100)}% target ratio)`,
    });
  }
  return plan;
}

export function buildOpenShiftAssignmentPlan(shifts, staffDirectory, submissions = [], timeOffRequests = [], requireExplicitSubmission = false) {
  if (!staffDirectory.length) return [];
  const openShifts = shifts.filter((s) => s.status === ShiftStatus.OPEN);
  if (!openShifts.length) return [];
  const simDir = staffDirectory.map((s) => ({ ...s }));
  const simShifts = shifts.map((s) => ({ ...s }));
  const plan = [];
  const activeSubs = submissions.filter((s) => s.status === SubmissionStatus.SUBMITTED);

  for (const shift of openShifts) {
    const submittedUids = [...new Set(activeSubs.filter((sub) => sub.date === shift.date && shiftsTimeOverlap(sub.date, sub.startTime, sub.endTime, shift.date, shift.startTime, shift.endTime)).map((s) => s.staffUid))];
    if (requireExplicitSubmission && !submittedUids.length) continue;
    const pool = submittedUids.length ? submittedUids : shift.candidateUids.length ? shift.candidateUids : simDir.map((m) => m.uid);
    const ranked = rankCandidatesByFairness(pool, simDir, simShifts, shift.date, shift.startTime, shift.endTime, shift.id, timeOffRequests);
    const best = ranked.find((i) => !i.hasConflict && !i.hasApprovedTimeOff);
    if (!best) continue;
    bumpSimulatedStaff(simDir, best.uid, shift.durationHours);
    const sIdx = simShifts.findIndex((s) => s.id === shift.id);
    if (sIdx >= 0) simShifts[sIdx] = { ...simShifts[sIdx], assignedUid: best.uid, assignedName: best.displayName, status: ShiftStatus.SCHEDULED };
    const subNote = submittedUids.length ? 'Matched staff shift submission • ' : '';
    plan.push({
      shift,
      chosenUid: best.uid,
      chosenName: best.displayName,
      reason: `${subNote}Assigned to ${best.displayName} (${formatHours(best.totalHoursWorked)}h logged, ${best.shiftsThisWeekCount} shifts, ${Math.round(best.utilizationRatio * 100)}% target ratio)`,
    });
  }
  return plan;
}

export function parseIsoDate(iso) {
  const [y, m, d] = iso.split('-').map((n) => Number.parseInt(n, 10));
  return !y || !m || !d ? new Date() : new Date(y, m - 1, d);
}

export function formatIsoDate(date) {
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
}

export function addDaysIso(iso, days) {
  const d = parseIsoDate(iso);
  d.setDate(d.getDate() + days);
  return formatIsoDate(d);
}

export function addMonthsIso(iso, months) {
  const d = parseIsoDate(iso);
  d.setMonth(d.getMonth() + months);
  return formatIsoDate(d);
}

export function getMondayOfWeek(date = new Date()) {
  const copy = new Date(date.getFullYear(), date.getMonth(), date.getDate());
  const day = copy.getDay();
  copy.setDate(copy.getDate() + (day === 0 ? -6 : 1 - day));
  return copy;
}

export const getMondayIso = (date = new Date()) => formatIsoDate(getMondayOfWeek(date));

export function generateWeeklyFairnessSchedule(weekStartDate, slots = DEFAULT_WEEK_SLOTS, staffDirectory, existingShifts, submissions, timeOffRequests) {
  const baseMonday = /^\d{4}-\d{2}-\d{2}$/.test(weekStartDate) ? weekStartDate : getMondayIso();
  const activeSubs = submissions.filter((s) => s.status === SubmissionStatus.SUBMITTED);
  const simDir = staffDirectory.map((s) => ({ ...s }));
  const simShifts = existingShifts.map((s) => ({ ...s }));
  const planned = [];

  for (let dayOffset = 0; dayOffset < 7; dayOffset++) {
    const dateStr = addDaysIso(baseMonday, dayOffset);
    for (const slot of slots) {
      if (simShifts.some((s) => s.date === dateStr && s.startTime === slot.startTime && s.endTime === slot.endTime && s.title.toLowerCase() === slot.title.toLowerCase())) {
        continue;
      }
      const durationHours = computeShiftHours(slot.startTime, slot.endTime);
      const matchingSubs = activeSubs.filter((sub) => sub.date === dateStr && shiftsTimeOverlap(sub.date, sub.startTime, sub.endTime, dateStr, slot.startTime, slot.endTime));
      const submittedUids = [...new Set(matchingSubs.map((s) => s.staffUid))];
      const ranked = submittedUids.length ? rankCandidatesByFairness(submittedUids, simDir, simShifts, dateStr, slot.startTime, slot.endTime, null, timeOffRequests) : [];
      const best = ranked.find((i) => !i.hasConflict && !i.hasApprovedTimeOff);

      const matchedSub = best ? matchingSubs.find((s) => s.staffUid === best.uid) : null;
      const noteSuffix = matchedSub?.notes?.trim() ? ` — "${matchedSub.notes.trim()}"` : '';
      const spec = best
        ? {
            title: slot.title,
            department: slot.department,
            date: dateStr,
            startTime: slot.startTime,
            endTime: slot.endTime,
            durationHours,
            assignedUid: best.uid,
            assignedName: best.displayName,
            candidateUids: submittedUids,
            status: ShiftStatus.SCHEDULED,
            fairnessNote: `Matched submission • Assigned to ${best.displayName} (${formatHours(best.totalHoursWorked)}h logged, ${Math.round(best.utilizationRatio * 100)}% target ratio)${noteSuffix}`,
          }
        : {
            title: slot.title,
            department: slot.department,
            date: dateStr,
            startTime: slot.startTime,
            endTime: slot.endTime,
            durationHours,
            assignedUid: '',
            assignedName: '',
            candidateUids: submittedUids,
            status: ShiftStatus.OPEN,
            fairnessNote: submittedUids.length === 0 ? 'No staff shift submissions received for this slot; left open.' : 'All submitting candidates had shift conflicts or approved time off; left open.',
          };

      if (best) bumpSimulatedStaff(simDir, best.uid, durationHours);
      planned.push(spec);
      simShifts.push({ id: `sim_${dateStr}_${slot.id}`, ...spec, visibility: 'team', createdBy: 'planner', createdAt: null, updatedAt: null });
    }
  }
  return planned;
}

// --- Date Formatting ---

export function formatFirebaseTimestamp(ts) {
  if (!ts) return translateStatic('win_just_now');
  try {
    return new Intl.DateTimeFormat(getCurrentBcp47Tag(), { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' }).format(ts.toDate());
  } catch {
    return translateStatic('win_recent');
  }
}

export function dayDiffFromToday(isoDate) {
  const parts = isoDate.split('-').map((n) => Number.parseInt(n, 10));
  if (parts.length !== 3 || parts.some((n) => Number.isNaN(n))) return 0;
  const target = new Date(parts[0], parts[1] - 1, parts[2]);
  const now = new Date();
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  return Math.round((target.getTime() - today.getTime()) / 86400000);
}

export function formatRelativeDayBadge(isoDate) {
  const diff = dayDiffFromToday(isoDate);
  if (diff === 0) return translateStatic('rel_today');
  if (diff === 1) return translateStatic('rel_tomorrow');
  if (diff > 1) return translateStatic('rel_in_days_format', diff);
  if (diff === -1) return translateStatic('win_rel_yesterday');
  return translateStatic('win_rel_days_ago_format', Math.abs(diff));
}

// --- CSV Neutralization & Download ---

const FORMULA_PREFIX_RE = /^[ \t\r\n]*[=+\-@]/;
const CONTROL_PREFIX_RE = /^[\t\r\n]/;

export function sanitizeCsvFormula(value) {
  const raw = value == null ? '' : String(value);
  return FORMULA_PREFIX_RE.test(raw) || CONTROL_PREFIX_RE.test(raw) ? `'${raw}` : raw;
}

export function escapeCsvCell(value) {
  const safe = sanitizeCsvFormula(value).replace(/"/g, '""');
  return safe.includes(',') || safe.includes('"') || safe.includes('\n') || safe.includes('\r') || safe.startsWith("'") ? `"${safe}"` : safe;
}

export function triggerBlobDownload(content, mime, filename) {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}

// --- ICS & Google Calendar Export ---

const toIcsTimestamp = (dateIso, hhmm) => {
  const [h = '09', m = '00'] = hhmm.split(':');
  return `${dateIso.replace(/-/g, '')}T${h.padStart(2, '0')}${m.padStart(2, '0')}00`;
};

const escapeIcsText = (v) =>
  v.replace(/\\/g, '\\\\').replace(/\n/g, '\\n').replace(/,/g, '\\,').replace(/;/g, '\\;');

export function generateIcsContent(shifts) {
  const lines = ['BEGIN:VCALENDAR', 'VERSION:2.0', 'PRODID:-//Cadence//Shift Operations Windows//EN', 'CALSCALE:GREGORIAN', 'METHOD:PUBLISH'];
  for (const s of shifts) {
    const endDate = parseTimeToMinutes(s.endTime) <= parseTimeToMinutes(s.startTime) ? addDaysIso(s.date, 1) : s.date;
    const assignee = s.assignedName.trim() || 'Open / Unassigned';
    const desc = [`Department: ${s.department}`, `Assigned: ${assignee}`, `Status: ${s.status}`, s.fairnessNote ? `Fairness: ${s.fairnessNote}` : ''].filter(Boolean).join(' | ');
    lines.push('BEGIN:VEVENT', `UID:${s.id}@cadence.shifts`, `DTSTART:${toIcsTimestamp(s.date, s.startTime)}`, `DTEND:${toIcsTimestamp(endDate, s.endTime)}`, `SUMMARY:${escapeIcsText(`${s.title} — ${assignee}`)}`, `DESCRIPTION:${escapeIcsText(desc)}`, `LOCATION:${escapeIcsText(s.department)}`, 'END:VEVENT');
  }
  lines.push('END:VCALENDAR');
  return `${lines.join('\r\n')}\r\n`;
}

export async function exportIcsFile(shifts, filename = 'cadence-shifts.ics') {
  if (!shifts.length) return null;
  if (isTauriDesktop()) {
    const { tauriInvoke } = await import('./bridge');
    return tauriInvoke('save_ics_file_cmd', { shifts, defaultFilename: filename });
  }
  const content = (await tryInvoke('generate_ics_cmd', { shifts })) ?? generateIcsContent(shifts);
  triggerBlobDownload(content, 'text/calendar;charset=utf-8', filename);
  return filename;
}

export async function openGoogleCalendarForShift(shift) {
  const endDate = parseTimeToMinutes(shift.endTime) <= parseTimeToMinutes(shift.startTime) ? addDaysIso(shift.date, 1) : shift.date;
  const params = new URLSearchParams({
    action: 'TEMPLATE',
    text: `Cadence Shift: ${shift.title}`,
    dates: `${toIcsTimestamp(shift.date, shift.startTime)}/${toIcsTimestamp(endDate, shift.endTime)}`,
    details: [`Department: ${shift.department}`, `Assigned: ${shift.assignedName.trim() || 'Open Shift'}`, shift.fairnessNote].filter(Boolean).join('\n'),
    location: shift.department,
  });
  await openExternalUrl(`https://calendar.google.com/calendar/render?${params.toString()}`);
}

// --- Notifications & Alert Deduplication ---

function readSet(key) {
  try {
    const parsed = JSON.parse(localStorage.getItem(key) || '[]');
    return Array.isArray(parsed) ? new Set(parsed.filter((v) => typeof v === 'string')) : new Set();
  } catch {
    return new Set();
  }
}

function writeSet(key, items) {
  try {
    localStorage.setItem(key, JSON.stringify([...items].slice(-200)));
  } catch {
    // Storage unavailable
  }
}

export function getNotificationPermissionState() {
  if (isTauriDesktop()) return 'tauri';
  return typeof Notification === 'undefined' ? 'denied' : Notification.permission;
}

export async function requestOsNotificationPermission() {
  if (isTauriDesktop()) {
    try {
      const p = await import('@tauri-apps/plugin-notification');
      if (await p.isPermissionGranted()) return true;
      return (await p.requestPermission()) === 'granted';
    } catch {
      return true;
    }
  }
  if (typeof Notification === 'undefined') return false;
  if (Notification.permission === 'granted') return true;
  return (await Notification.requestPermission()) === 'granted';
}

export async function dispatchOsNotification(title, body) {
  if (isTauriDesktop()) {
    await tryInvoke('send_native_notification_cmd', { title, body });
    return;
  }
  if (typeof Notification !== 'undefined' && Notification.permission === 'granted') {
    new Notification(title, { body, icon: '/cadence-icon.png' });
  }
}

export async function filterUnnotifiedAlertsWithRust(uid, notifications, pushEnabled) {
  if (!pushEnabled) return [];
  const rustFresh = await tryInvoke('filter_unnotified_alerts_cmd', { uid, notifications, pushEnabled });
  if (rustFresh !== null) return rustFresh;
  const key = `cadence_notified_ids_v1_${uid}`;
  const seen = readSet(key);
  const fresh = notifications.filter((n) => !n.isRead && !seen.has(n.id));
  if (fresh.length) {
    fresh.forEach((n) => seen.add(n.id));
    writeSet(key, seen);
  }
  return fresh;
}

export function buildManagerWorkPayloads(managerUid, scheduleChanges, timeOffRequests, shiftReports) {
  const out = [];
  for (const r of scheduleChanges) {
    if (r.status === ApprovalStatus.PENDING && r.requesterUid !== managerUid) {
      out.push({ key: `chg_${r.id}`, title: translateStatic('notif_mgr_shift_req_title'), message: translateStatic('notif_mgr_shift_req_body', r.requesterName, translateStatic(`change_type_${r.type}`), r.shiftTitle, r.proposedDate) });
    }
  }
  for (const to of timeOffRequests) {
    if (to.status === ApprovalStatus.PENDING && to.staffUid !== managerUid) {
      out.push({ key: `to_${to.id}`, title: translateStatic('notif_mgr_time_off_title'), message: translateStatic('notif_mgr_time_off_body', to.staffName, to.startDate, to.endDate) });
    }
  }
  for (const rep of shiftReports) {
    if (rep.status === ShiftReportStatus.SUBMITTED && rep.staffUid !== managerUid) {
      out.push({ key: `rep_${rep.id}`, title: translateStatic('notif_mgr_report_title'), message: translateStatic('notif_mgr_report_body', rep.staffName, formatHours(rep.workedHours), rep.shiftTitle, rep.date) });
    }
  }
  return out;
}

export async function filterNewManagerWorkAlertsWithRust(uid, items, pushEnabled) {
  if (!pushEnabled) return [];
  const rustFresh = await tryInvoke('filter_new_manager_work_alerts_cmd', { uid, items, pushEnabled });
  if (rustFresh !== null) return rustFresh;
  const key = `cadence_notified_mgr_keys_v1_${uid}`;
  const seen = readSet(key);
  const fresh = items.filter((i) => !seen.has(i.key));
  if (fresh.length) {
    fresh.forEach((i) => seen.add(i.key));
    writeSet(key, seen);
  }
  return fresh;
}

// --- GitHub Release Updater ---

const GITHUB_REPO = import.meta?.env?.VITE_GITHUB_REPO?.trim() || 'borisli713/Cadence-PC';
export const GITHUB_RELEASES_API_URL = `https://api.github.com/repos/${GITHUB_REPO}/releases?per_page=30`;
export const GITHUB_RELEASES_PAGE_URL = `https://github.com/${GITHUB_REPO}/releases`;

const normalizeTagVersion = (raw) => String(raw || '').trim().replace(/^(windows-v?|win-v?|v)/i, '').trim();

const parseSemver = (raw) =>
  normalizeTagVersion(raw).split(/[.-]/).slice(0, 3).map((p) => Number.parseInt(p || '0', 10) || 0);

export function isNewerVersion(remote, current) {
  const [rMaj, rMin, rPat] = parseSemver(remote);
  const [cMaj, cMin, cPat] = parseSemver(current);
  return rMaj !== cMaj ? rMaj > cMaj : rMin !== cMin ? rMin > cMin : rPat > cPat;
}

function isWindowsRelease(rel) {
  if (rel.draft || rel.prerelease) return false;
  const tag = (rel.tag_name ?? rel.name ?? '').trim().toLowerCase();
  const assets = Array.isArray(rel.assets) ? rel.assets : [];
  const hasWin = assets.some((a) => /\.(exe|msi)$/i.test(a.name ?? ''));
  const hasApkOnly = !hasWin && assets.some((a) => /\.apk$/i.test(a.name ?? ''));
  return !hasApkOnly && (tag.startsWith('windows-') || tag.startsWith('win-') || hasWin);
}

export async function checkForGitHubUpdate() {
  if (isTauriDesktop()) {
    const desktopResult = await tryInvoke('check_github_update_cmd');
    if (desktopResult) return desktopResult;
  }
  const currentVersion = await getDesktopAppVersion().catch(() => APP_DEFAULT_VERSION);
  try {
    const res = await fetch(GITHUB_RELEASES_API_URL, { headers: { Accept: 'application/vnd.github+json' } });
    if (!res.ok) return null;
    const all = await res.json();
    const winReleases = (Array.isArray(all) ? all : []).filter(isWindowsRelease);
    if (!winReleases.length) {
      return {
        currentVersion,
        latest: { versionName: currentVersion, releaseNotes: translateStatic('win_release_notes_fallback'), downloadPageUrl: GITHUB_RELEASES_PAGE_URL, windowsAssetUrl: null, windowsAssetName: null },
        updateAvailable: false,
      };
    }
    winReleases.sort((a, b) => {
      const va = normalizeTagVersion(a.tag_name ?? a.name ?? '');
      const vb = normalizeTagVersion(b.tag_name ?? b.name ?? '');
      return isNewerVersion(va, vb) ? -1 : isNewerVersion(vb, va) ? 1 : 0;
    });
    const rel = winReleases[0];
    const versionName = normalizeTagVersion(rel.tag_name ?? rel.name ?? '') || currentVersion;
    const assets = Array.isArray(rel.assets) ? rel.assets : [];
    const winAsset = assets.find((a) => /-setup\.exe$/i.test(a.name ?? '')) ?? assets.find((a) => /\.msi$/i.test(a.name ?? '')) ?? assets.find((a) => /\.exe$/i.test(a.name ?? ''));
    return {
      currentVersion,
      latest: { versionName, releaseNotes: (rel.body ?? '').trim(), downloadPageUrl: rel.html_url ?? GITHUB_RELEASES_PAGE_URL, windowsAssetUrl: winAsset?.browser_download_url ?? null, windowsAssetName: winAsset?.name ?? null },
      updateAvailable: isNewerVersion(versionName, currentVersion),
    };
  } catch {
    return null;
  }
}
