import { useEffect, useMemo, useState } from 'react';
import {
  Bell,
  CalendarPlus,
  Clock,
  Download,
  Edit3,
  ExternalLink,
  Globe,
  LogOut,
  Palette,
  RefreshCw,
  Save,
  Sparkles,
  Trash2,
  User as UserIcon,
} from 'lucide-react';
import {
  DATE_PATTERN,
  DEFAULT_WEEK_SLOTS,
  ScheduleChangeType,
  ShiftStatus,
  TIME_PATTERN,
} from './constants';
import {
  addDaysIso,
  computeShiftHours,
  formatHours,
  formatIsoDate,
  getMondayIso,
  GITHUB_RELEASES_PAGE_URL,
  openGoogleCalendarForShift,
} from './utils';
import { isTauriDesktop, openExternalUrl, tryInvoke } from './bridge';
import { useI18n } from './i18nStore';
import { useTheme } from './themeStore';
import { SeasonalThemeSelector } from './seasonal';
import { useSeasonal } from './seasonalStore';
import { ModalShell, PlatformLinks, ShiftStatusChip, StatusChip, SupportLink, ThemeSelector } from './ui';

export function ProfileSettingsDialog({ open, profile, appVersion, updateResult, checkingUpdate, onClose, onSavePreferences, onCheckForUpdates, onOpenUpdateDialog, onSignOut }) {
  const { preference, languages, setLanguagePreference, t } = useI18n();
  const { themePreference, resolvedTheme } = useTheme();
  const { preference: seasonalPreference } = useSeasonal();
  const [displayName, setDisplayName] = useState(profile.displayName);
  const [department, setDepartment] = useState(profile.department);
  const [weeklyTarget, setWeeklyTarget] = useState(String(profile.weeklyHoursTarget));
  const [pushEnabled, setPushEnabled] = useState(profile.pushNotificationsEnabled);
  const [saving, setSaving] = useState(false);
  const [errorMsg, setErrorMsg] = useState(null);

  useEffect(() => {
    if (open) {
      setDisplayName(profile.displayName);
      setDepartment(profile.department);
      setWeeklyTarget(String(profile.weeklyHoursTarget));
      setPushEnabled(profile.pushNotificationsEnabled);
      setErrorMsg(null);
    }
  }, [open, profile]);

  const handleSave = async (e) => {
    e.preventDefault();
    const targetNum = Number.parseInt(weeklyTarget, 10);
    if (!displayName.trim()) return setErrorMsg(t('win_err_empty_display_name'));
    if (Number.isNaN(targetNum) || targetNum < 1 || targetNum > 80) return setErrorMsg(t('win_err_weekly_target_range'));
    setSaving(true);
    setErrorMsg(null);
    try {
      await onSavePreferences(displayName.trim(), department.trim() || t('default_dept_operations'), targetNum, pushEnabled);
      onClose();
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <ModalShell
      open={open}
      onClose={onClose}
      title={t('profile_settings')}
      subtitle={t('email_role_format', profile.email, profile.role === 'manager' ? t('role_manager') : t('role_staff'))}
      footer={
        <div className="w-full flex flex-wrap items-center justify-between gap-2">
          <button type="button" onClick={() => onSignOut()} className="c-btn px-3 py-2 text-rose-700 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/60"><LogOut className="w-3.5 h-3.5 shrink-0" /><span>{t('sign_out')}</span></button>
          <div className="flex items-center gap-2">
            <button type="button" onClick={onClose} className="c-btn c-btn-s">{t('cancel')}</button>
            <button type="submit" form="profile-settings-form" disabled={saving} className="c-btn c-btn-p"><Save className="w-3.5 h-3.5 shrink-0" /><span>{saving ? t('win_saving') : t('save')}</span></button>
          </div>
        </div>
      }
    >
      <form id="profile-settings-form" onSubmit={handleSave} className="space-y-4">
        {errorMsg && <div className="c-err">{errorMsg}</div>}
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
          <div>
            <label className="c-lbl">{t('display_name_label')}</label>
            <div className="relative">
              <UserIcon className="w-4 h-4 text-slate-400 dark:text-slate-500 absolute left-3 top-1/2 -translate-y-1/2" />
              <input type="text" value={displayName} onChange={(e) => setDisplayName(e.target.value)} maxLength={80} required className="c-in pl-9" />
            </div>
          </div>
          <div><label className="c-lbl">{t('department_label')}</label><input type="text" value={department} onChange={(e) => setDepartment(e.target.value)} maxLength={60} required className="c-in" /></div>
        </div>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3.5 items-end">
          <div><label className="c-lbl">{t('weekly_hours_target_label')}</label><input type="number" min={1} max={80} value={weeklyTarget} onChange={(e) => setWeeklyTarget(e.target.value)} className="c-in font-mono-tabular" /></div>
          <label className="flex items-center justify-between gap-3 p-2.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800/70 cursor-pointer">
            <span className="inline-flex items-center gap-2 text-xs font-semibold text-slate-800 dark:text-slate-200"><Bell className="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0" /><span>{t('enable_push_alerts')}</span></span>
            <input type="checkbox" checked={pushEnabled} onChange={(e) => setPushEnabled(e.target.checked)} className="w-4 h-4 rounded accent-blue-600 cursor-pointer" />
          </label>
        </div>
        <div className="pt-4 border-t border-slate-200/80 dark:border-slate-800 space-y-2.5">
          <div>
            <div className="inline-flex items-center gap-1.5 text-xs font-bold text-slate-900 dark:text-slate-100"><Palette className="w-3.5 h-3.5 text-blue-600 dark:text-blue-400 shrink-0" /><span>{t('theme_label')}</span></div>
            <p className="text-[11px] text-slate-500 dark:text-slate-400 mt-0.5 leading-snug">
              {themePreference === 'system'
                ? (resolvedTheme === 'dark' ? t('theme_system_active_dark') : t('theme_system_active_light'))
                : t('theme_subtitle')}
            </p>
          </div>
          <ThemeSelector variant="segmented" />
        </div>
        <div className="pt-4 border-t border-slate-200/80 dark:border-slate-800 space-y-2.5">
          <div>
            <div className="inline-flex items-center gap-1.5 text-xs font-bold text-slate-900 dark:text-slate-100"><Sparkles className="w-3.5 h-3.5 text-amber-500 dark:text-amber-400 shrink-0" /><span>Seasonal theme</span></div>
            <p className="text-[11px] text-slate-500 dark:text-slate-400 mt-0.5 leading-snug">
              {seasonalPreference === 'auto'
                ? 'Automatically switches on scheduled dates, or pick one anytime.'
                : seasonalPreference === 'off'
                  ? 'Seasonal decorations are currently turned off.'
                  : 'Manually activated — switch back to Auto anytime.'}
            </p>
          </div>
          <SeasonalThemeSelector />
        </div>
        <div className="pt-4 border-t border-slate-200/80 dark:border-slate-800 space-y-2">
          <div>
            <label htmlFor="cadence-lang-select" className="inline-flex items-center gap-1.5 text-xs font-bold text-slate-900 dark:text-slate-100"><Globe className="w-3.5 h-3.5 text-blue-600 dark:text-blue-400 shrink-0" /><span>{t('language_label')}</span></label>
            <p className="text-[11px] text-slate-500 dark:text-slate-400 mt-0.5 leading-snug">{t('language_picker_subtitle')}</p>
          </div>
          <select id="cadence-lang-select" value={preference} onChange={(e) => void setLanguagePreference(e.target.value)} className="c-in py-2 text-xs font-semibold text-slate-800 dark:text-slate-200 cursor-pointer">
            {languages.map((opt) => <option key={opt.code} value={opt.code}>{opt.code === 'system' ? t(opt.labelKey) : opt.nativeLabel === t(opt.labelKey) ? opt.nativeLabel : `${opt.nativeLabel} — ${t(opt.labelKey)}`}</option>)}
          </select>
        </div>
        <div className="pt-4 border-t border-slate-200/80 dark:border-slate-800 space-y-2.5">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <div className="text-xs font-bold text-slate-900 dark:text-slate-100">{t('win_current_win_ver')}</div>
              <div className="text-xs text-slate-500 dark:text-slate-400 mt-0.5 font-mono-tabular">v{appVersion} · {isTauriDesktop() ? t('win_windows_rust_desktop') : t('win_web_workspace_preview')}</div>
            </div>
            {updateResult?.updateAvailable ? <StatusChip label={t('win_version_avail_chip', updateResult.latest.versionName)} tone="success" /> : <StatusChip label={t('win_up_to_date')} tone="neutral" />}
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <button type="button" disabled={checkingUpdate} onClick={() => onCheckForUpdates()} className="c-btn c-btn-s py-1.5 rounded-md bg-white dark:bg-slate-800 hover:bg-slate-100 dark:hover:bg-slate-700">
              <RefreshCw className={`w-3.5 h-3.5 shrink-0 ${checkingUpdate ? 'animate-spin' : ''}`} /><span>{checkingUpdate ? t('checking_for_updates') : t('check_for_updates')}</span>
            </button>
            <SupportLink className="rounded-md border-slate-300 dark:border-slate-700" />
            {updateResult?.updateAvailable && (
              <button type="button" onClick={() => { onClose(); onOpenUpdateDialog(); }} className="c-btn c-btn-ok"><Download className="w-3.5 h-3.5 shrink-0" /><span>{t('win_view_release_format', updateResult.latest.versionName)}</span></button>
            )}
          </div>
        </div>
        <div className="pt-4 border-t border-slate-200/80 dark:border-slate-800 space-y-2.5">
          <div>
            <div className="text-xs font-bold text-slate-900 dark:text-slate-100">{t('platforms_section_title')}</div>
            <p className="text-[11px] text-slate-500 dark:text-slate-400 mt-0.5 leading-snug">{t('platforms_section_subtitle')}</p>
          </div>
          <PlatformLinks variant="cards" />
        </div>
      </form>
    </ModalShell>
  );
}

export function AppUpdateDialog({ open, updateResult, onClose }) {
  const { t } = useI18n();
  if (!updateResult) return null;
  const { currentVersion, latest, updateAvailable } = updateResult;
  return (
    <ModalShell
      open={open}
      onClose={onClose}
      title={updateAvailable ? t('win_update_avail_title_format', latest.versionName) : t('win_update_uptodate_title')}
      subtitle={t('win_update_subtitle_format', currentVersion, latest.versionName)}
      footer={
        <>
          <button type="button" onClick={onClose} className="c-btn c-btn-s">{t('update_later')}</button>
          <button type="button" onClick={() => openExternalUrl(latest.downloadPageUrl || GITHUB_RELEASES_PAGE_URL)} className="c-btn c-btn-s"><ExternalLink className="w-3.5 h-3.5 shrink-0" /><span>{t('update_open_github')}</span></button>
          {latest.windowsAssetUrl && (
            <button type="button" onClick={() => openExternalUrl(latest.windowsAssetUrl)} className="c-btn c-btn-p"><Download className="w-3.5 h-3.5 shrink-0" /><span>{t('win_download_installer_format', latest.windowsAssetName ?? t('win_win_installer'))}</span></button>
          )}
        </>
      }
    >
      <div className="space-y-3">
        <div className="flex items-center justify-between p-3 rounded-lg bg-slate-50 dark:bg-slate-800/70 border border-slate-200 dark:border-slate-700 text-xs">
          <span className="text-slate-600 dark:text-slate-300">{t('win_current_win_ver')}</span>
          <span className="font-mono-tabular font-semibold text-slate-900 dark:text-slate-100">v{currentVersion}</span>
        </div>
        <div className="flex items-center justify-between p-3 rounded-lg bg-slate-50 dark:bg-slate-800/70 border border-slate-200 dark:border-slate-700 text-xs">
          <span className="text-slate-600 dark:text-slate-300">{t('win_latest_win_rel')}</span>
          <span className="font-mono-tabular font-semibold text-blue-700 dark:text-blue-400">v{latest.versionName}</span>
        </div>
        <div>
          <div className="text-xs font-semibold text-slate-700 dark:text-slate-300 mb-1.5">{t('win_release_notes')}</div>
          <div className="p-3 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800/70 text-xs text-slate-700 dark:text-slate-300 whitespace-pre-wrap max-h-48 overflow-y-auto leading-relaxed">{latest.releaseNotes || t('win_release_notes_fallback')}</div>
        </div>
      </div>
    </ModalShell>
  );
}

export function ShiftDetailDialog({ shift, isManager, currentUid, onClose, onRequestChange, onEditShift, onDeleteShift }) {
  const { t } = useI18n();
  const [deleting, setDeleting] = useState(false);
  if (!shift) return null;
  const canStaffRequest = shift.status !== ShiftStatus.COMPLETED && (shift.status === ShiftStatus.OPEN || shift.assignedUid === currentUid);

  return (
    <ModalShell
      open={Boolean(shift)}
      onClose={onClose}
      title={shift.title}
      subtitle={`${shift.department} · ${shift.date} (${shift.startTime}–${shift.endTime})`}
      footer={
        <div className="w-full flex flex-wrap items-center justify-between gap-2">
          <div>
            {isManager && (
              <button type="button" disabled={deleting} onClick={async () => { setDeleting(true); try { await onDeleteShift(shift.id); onClose(); } finally { setDeleting(false); } }} className="c-btn px-3 py-2 text-rose-700 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/60">
                <Trash2 className="w-3.5 h-3.5 shrink-0" /><span>{deleting ? t('win_deleting') : t('btn_delete')}</span>
              </button>
            )}
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <button type="button" onClick={() => openGoogleCalendarForShift(shift)} className="c-btn c-btn-s"><CalendarPlus className="w-3.5 h-3.5 text-blue-600 dark:text-blue-400 shrink-0" /><span>{t('btn_google_calendar')}</span></button>
            {canStaffRequest && (
              <button type="button" onClick={() => { onClose(); onRequestChange(shift); }} className="c-btn px-3 py-2 bg-slate-900 dark:bg-slate-100 hover:bg-slate-800 dark:hover:bg-white text-white dark:text-slate-900"><Clock className="w-3.5 h-3.5 shrink-0" /><span>{shift.status === ShiftStatus.OPEN ? t('btn_claim_open_shift') : t('btn_request_change_swap')}</span></button>
            )}
            {isManager && (
              <button type="button" onClick={() => { onClose(); onEditShift(shift); }} className="c-btn c-btn-p"><Edit3 className="w-3.5 h-3.5 shrink-0" /><span>{t('btn_edit')}</span></button>
            )}
          </div>
        </div>
      }
    >
      <div className="space-y-3">
        <div className="flex items-center justify-between"><span className="text-xs text-slate-500 dark:text-slate-400">{t('win_status_label')}</span><ShiftStatusChip status={shift.status} /></div>
        <div className="grid grid-cols-2 gap-3 p-3.5 rounded-lg bg-slate-50 dark:bg-slate-800/70 border border-slate-200 dark:border-slate-700 text-xs">
          <div><div className="text-slate-500 dark:text-slate-400">{t('assigned_staff_label')}</div><div className="font-semibold text-slate-900 dark:text-slate-100 mt-0.5">{shift.assignedName.trim() || t('open_unassigned')}</div></div>
          <div><div className="text-slate-500 dark:text-slate-400">{t('win_duration_label')}</div><div className="font-mono-tabular font-semibold text-slate-900 dark:text-slate-100 mt-0.5">{t('duration_hours_format', formatHours(shift.durationHours))}</div></div>
          <div><div className="text-slate-500 dark:text-slate-400">{t('date_label')}</div><div className="font-mono-tabular font-semibold text-slate-900 dark:text-slate-100 mt-0.5">{shift.date}</div></div>
          <div><div className="text-slate-500 dark:text-slate-400">{t('win_window_label')}</div><div className="font-mono-tabular font-semibold text-slate-900 dark:text-slate-100 mt-0.5">{shift.startTime} – {shift.endTime}</div></div>
        </div>
        {shift.fairnessNote && <div className="p-3 rounded-lg bg-blue-50/70 dark:bg-blue-950/50 border border-blue-200 dark:border-blue-800/80 text-xs text-blue-900 dark:text-blue-200">{t('fairness_note_format', shift.fairnessNote)}</div>}
      </div>
    </ModalShell>
  );
}

export function AddShiftDialog({ open, defaultDate, staffDirectory, onClose, onCreate }) {
  const { t } = useI18n();
  const [title, setTitle] = useState(() => t('default_shift_morning'));
  const [department, setDepartment] = useState(() => t('default_dept_operations'));
  const [date, setDate] = useState(defaultDate);
  const [startTime, setStartTime] = useState('09:00');
  const [endTime, setEndTime] = useState('17:00');
  const [leaveOpen, setLeaveOpen] = useState(false);
  const [selectedCandidateUids, setSelectedCandidateUids] = useState([]);
  const [markAsOverlap, setMarkAsOverlap] = useState(false);
  const [saving, setSaving] = useState(false);
  const [errorMsg, setErrorMsg] = useState(null);

  useEffect(() => {
    if (open) {
      setTitle(t('default_shift_morning'));
      setDepartment(t('default_dept_operations'));
      setDate(defaultDate);
      setStartTime('09:00');
      setEndTime('17:00');
      setLeaveOpen(false);
      setSelectedCandidateUids(staffDirectory[0] ? [staffDirectory[0].uid] : []);
      setMarkAsOverlap(false);
      setErrorMsg(null);
    }
  }, [open, defaultDate, staffDirectory, t]);

  const toggleCandidate = (uid) => setSelectedCandidateUids((p) => (p.includes(uid) ? p.filter((id) => id !== uid) : [...p, uid]));

  const handleSubmit = async (e) => {
    e.preventDefault();
    if (!DATE_PATTERN.test(date)) return setErrorMsg(t('win_err_enter_date_format'));
    if (!TIME_PATTERN.test(startTime) || !TIME_PATTERN.test(endTime)) return setErrorMsg(t('win_err_enter_time_format'));
    const cands = selectedCandidateUids;
    const isOpen = leaveOpen || !cands.length;
    const isConflict = !isOpen && markAsOverlap && cands.length >= 2;
    const first = staffDirectory.find((s) => s.uid === cands[0]);
    const cleanTitle = title.trim() || t('default_shift_morning');
    const cleanDept = department.trim() || t('default_dept_operations');

    setSaving(true);
    setErrorMsg(null);
    try {
      const rustVal = await tryInvoke('validate_shift_cmd', { title: cleanTitle, department: cleanDept, date, startTime, endTime });
      if (rustVal && !rustVal.valid) return setErrorMsg(rustVal.errorMessage ?? t('win_err_enter_time_format'));
      await onCreate({
        title: cleanTitle,
        department: cleanDept,
        date,
        startTime,
        endTime,
        assignedUid: isOpen ? '' : first?.uid ?? '',
        assignedName: isOpen ? '' : first?.displayName ?? '',
        candidateUids: cands,
        status: isOpen ? ShiftStatus.OPEN : isConflict ? ShiftStatus.CONFLICT : ShiftStatus.SCHEDULED,
        fairnessNote: isConflict ? `${cands.length} overlapping candidates — ready for fairness arrange` : isOpen ? 'Open shift posted to team calendar' : `Assigned directly (${formatHours(computeShiftHours(startTime, endTime))}h)`,
      });
      onClose();
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <ModalShell open={open} onClose={onClose} title={t('dialog_create_shift')} subtitle={t('win_add_shift_subtitle')} footer={<><button type="button" onClick={onClose} className="c-btn c-btn-s">{t('cancel')}</button><button type="submit" form="add-shift-form" disabled={saving} className="c-btn c-btn-p">{saving ? t('win_saving') : t('win_create_shift')}</button></>}>
      <form id="add-shift-form" onSubmit={handleSubmit} className="space-y-3.5">
        {errorMsg && <div className="c-err">{errorMsg}</div>}
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <div><label className="c-lbl">{t('shift_title_label')}</label><input type="text" value={title} onChange={(e) => setTitle(e.target.value)} maxLength={120} required className="c-in" /></div>
          <div><label className="c-lbl">{t('department_label')}</label><input type="text" value={department} onChange={(e) => setDepartment(e.target.value)} maxLength={60} required className="c-in" /></div>
        </div>
        <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
          <div><label className="c-lbl">{t('date_label')}</label><input type="date" value={date} onChange={(e) => setDate(e.target.value)} required className="c-in font-mono-tabular" /></div>
          <div><label className="c-lbl">{t('start_label')}</label><input type="time" value={startTime} onChange={(e) => setStartTime(e.target.value)} required className="c-in font-mono-tabular" /></div>
          <div><label className="c-lbl">{t('end_label')}</label><input type="time" value={endTime} onChange={(e) => setEndTime(e.target.value)} required className="c-in font-mono-tabular" /></div>
        </div>
        <label className="flex items-center justify-between p-2.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800/70 cursor-pointer">
          <span className="text-xs font-semibold text-slate-800 dark:text-slate-200">{t('leave_open_blank')}</span>
          <input type="checkbox" checked={leaveOpen} onChange={(e) => setLeaveOpen(e.target.checked)} className="w-4 h-4 accent-blue-600 cursor-pointer" />
        </label>
        <div>
          <div className="flex items-center justify-between mb-1.5 gap-2">
            <span className="text-xs font-semibold text-slate-700 dark:text-slate-300">{t('candidate_staff_count', selectedCandidateUids.length)}</span>
            <span className="text-[11px] text-slate-500 dark:text-slate-400">{t('win_select_2_plus_hint')}</span>
          </div>
          <div className="max-h-40 overflow-y-auto cadence-scroll border border-slate-200 dark:border-slate-700 rounded-lg divide-y divide-slate-100 dark:divide-slate-800">
            {staffDirectory.map((m) => (
              <label key={m.uid} className="flex items-center justify-between px-3 py-2 hover:bg-slate-50 dark:hover:bg-slate-800/60 cursor-pointer text-xs">
                <div className="flex items-center gap-2.5 min-w-0">
                  <input type="checkbox" checked={selectedCandidateUids.includes(m.uid)} onChange={() => toggleCandidate(m.uid)} className="w-4 h-4 accent-blue-600 cursor-pointer" />
                  <span className="font-medium text-slate-900 dark:text-slate-100 truncate">{m.displayName}</span>
                  <span className="text-slate-400 dark:text-slate-500 truncate">{m.department}</span>
                </div>
                <span className="font-mono-tabular text-slate-500 dark:text-slate-400 shrink-0">{t('win_logged_hours_format', formatHours(m.totalHoursWorked))}</span>
              </label>
            ))}
          </div>
        </div>
        {!leaveOpen && selectedCandidateUids.length >= 2 && (
          <label className="flex items-center justify-between p-2.5 rounded-lg border border-amber-200 dark:border-amber-800/80 bg-amber-50 dark:bg-amber-950/50 cursor-pointer">
            <span className="text-xs font-semibold text-amber-900 dark:text-amber-200">{t('save_as_overlap_conflict')}</span>
            <input type="checkbox" checked={markAsOverlap} onChange={(e) => setMarkAsOverlap(e.target.checked)} className="w-4 h-4 accent-amber-600 cursor-pointer" />
          </label>
        )}
      </form>
    </ModalShell>
  );
}

export function EditShiftDialog({ shift, staffDirectory, onClose, onSave }) {
  const { t } = useI18n();
  const [title, setTitle] = useState('');
  const [department, setDepartment] = useState('');
  const [date, setDate] = useState('');
  const [startTime, setStartTime] = useState('09:00');
  const [endTime, setEndTime] = useState('17:00');
  const [assignedUid, setAssignedUid] = useState('');
  const [status, setStatus] = useState(ShiftStatus.SCHEDULED);
  const [fairnessNote, setFairnessNote] = useState('');
  const [saving, setSaving] = useState(false);
  const [errorMsg, setErrorMsg] = useState(null);

  useEffect(() => {
    if (shift) {
      setTitle(shift.title);
      setDepartment(shift.department);
      setDate(shift.date);
      setStartTime(shift.startTime);
      setEndTime(shift.endTime);
      setAssignedUid(shift.assignedUid);
      setStatus(shift.status);
      setFairnessNote(shift.fairnessNote);
      setErrorMsg(null);
    }
  }, [shift]);

  if (!shift) return null;

  const handleSubmit = async (e) => {
    e.preventDefault();
    if (!DATE_PATTERN.test(date) || !TIME_PATTERN.test(startTime) || !TIME_PATTERN.test(endTime)) return setErrorMsg(t('win_err_report_datetime'));
    const member = staffDirectory.find((m) => m.uid === assignedUid);
    const effectiveStatus = !assignedUid ? ShiftStatus.OPEN : status;
    const assignedName = member?.displayName ?? (assignedUid ? shift.assignedName : '');
    const cleanTitle = title.trim() || t('win_table_shift');
    const cleanDept = department.trim() || t('default_dept_operations');

    setSaving(true);
    setErrorMsg(null);
    try {
      const rustVal = await tryInvoke('validate_shift_cmd', { title: cleanTitle, department: cleanDept, date, startTime, endTime });
      if (rustVal && !rustVal.valid) return setErrorMsg(rustVal.errorMessage ?? t('win_err_report_datetime'));
      await onSave({
        shiftId: shift.id,
        title: cleanTitle,
        department: cleanDept,
        date,
        startTime,
        endTime,
        assignedUid: effectiveStatus === ShiftStatus.OPEN ? '' : assignedUid,
        assignedName: effectiveStatus === ShiftStatus.OPEN ? '' : assignedName,
        status: effectiveStatus,
        fairnessNote: fairnessNote.trim(),
      });
      onClose();
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <ModalShell open={Boolean(shift)} onClose={onClose} title={t('dialog_edit_shift')} subtitle={t('win_shift_id_format', shift.id)} footer={<><button type="button" onClick={onClose} className="c-btn c-btn-s">{t('cancel')}</button><button type="submit" form="edit-shift-form" disabled={saving} className="c-btn c-btn-p">{saving ? t('win_updating') : t('win_save_shift')}</button></>}>
      <form id="edit-shift-form" onSubmit={handleSubmit} className="space-y-3.5">
        {errorMsg && <div className="c-err">{errorMsg}</div>}
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <div><label className="c-lbl">{t('shift_title_label')}</label><input type="text" value={title} onChange={(e) => setTitle(e.target.value)} maxLength={120} required className="c-in" /></div>
          <div><label className="c-lbl">{t('department_label')}</label><input type="text" value={department} onChange={(e) => setDepartment(e.target.value)} maxLength={60} required className="c-in" /></div>
        </div>
        <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
          <div><label className="c-lbl">{t('date_label')}</label><input type="date" value={date} onChange={(e) => setDate(e.target.value)} required className="c-in font-mono-tabular" /></div>
          <div><label className="c-lbl">{t('start_label')}</label><input type="time" value={startTime} onChange={(e) => setStartTime(e.target.value)} required className="c-in font-mono-tabular" /></div>
          <div><label className="c-lbl">{t('end_label')}</label><input type="time" value={endTime} onChange={(e) => setEndTime(e.target.value)} required className="c-in font-mono-tabular" /></div>
        </div>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <div>
            <label className="c-lbl">{t('assigned_staff_label')}</label>
            <select value={assignedUid} onChange={(e) => { const v = e.target.value; setAssignedUid(v); if (!v) setStatus(ShiftStatus.OPEN); else if (status === ShiftStatus.OPEN) setStatus(ShiftStatus.SCHEDULED); }} className="c-in">
              <option value="">{t('open_unassigned')}</option>
              {staffDirectory.map((m) => <option key={m.uid} value={m.uid}>{t('staff_dept_option_format', m.displayName, m.department)}</option>)}
            </select>
          </div>
          <div>
            <label className="c-lbl">{t('win_status_label')}</label>
            <select value={status} onChange={(e) => setStatus(e.target.value)} className="c-in">
              {Object.values(ShiftStatus).map((st) => <option key={st} value={st}>{t(`status_${st}`)}</option>)}
            </select>
          </div>
        </div>
        <div><label className="c-lbl">{t('fairness_shift_note_label')}</label><textarea value={fairnessNote} onChange={(e) => setFairnessNote(e.target.value)} maxLength={300} rows={2} className="c-in" /></div>
      </form>
    </ModalShell>
  );
}

export function RequestChangeDialog({ open, preselectedShift, shifts, staffDirectory, currentUid, currentUserName, isManager, onClose, onSubmit }) {
  const { t } = useI18n();
  const eligibleShifts = useMemo(() => shifts.filter((s) => s.status !== ShiftStatus.COMPLETED && (isManager || s.status === ShiftStatus.OPEN || s.assignedUid === currentUid)), [shifts, isManager, currentUid]);
  const [shiftId, setShiftId] = useState('');
  const [changeType, setChangeType] = useState(ScheduleChangeType.TIME_CHANGE);
  const [proposedDate, setProposedDate] = useState('');
  const [proposedStart, setProposedStart] = useState('');
  const [proposedEnd, setProposedEnd] = useState('');
  const [swapUid, setSwapUid] = useState('');
  const [reason, setReason] = useState('');
  const [saving, setSaving] = useState(false);
  const [errorMsg, setErrorMsg] = useState(null);

  const selectedShift = useMemo(() => eligibleShifts.find((s) => s.id === shiftId) ?? eligibleShifts[0] ?? null, [eligibleShifts, shiftId]);

  useEffect(() => {
    if (!open) return;
    const init = preselectedShift && eligibleShifts.some((s) => s.id === preselectedShift.id) ? preselectedShift : eligibleShifts[0] ?? null;
    if (init) {
      setShiftId(init.id);
      setProposedDate(init.date);
      setProposedStart(init.startTime);
      setProposedEnd(init.endTime);
      setChangeType(init.status === ShiftStatus.OPEN ? ScheduleChangeType.CLAIM : ScheduleChangeType.TIME_CHANGE);
    } else setShiftId('');
    setSwapUid(staffDirectory.find((s) => s.uid !== currentUid)?.uid ?? '');
    setReason('');
    setErrorMsg(null);
  }, [open, preselectedShift, eligibleShifts, staffDirectory, currentUid]);

  const handleSelectShift = (newId) => {
    setShiftId(newId);
    const s = eligibleShifts.find((i) => i.id === newId);
    if (s) {
      setProposedDate(s.date);
      setProposedStart(s.startTime);
      setProposedEnd(s.endTime);
      setChangeType(s.status === ShiftStatus.OPEN ? ScheduleChangeType.CLAIM : ScheduleChangeType.TIME_CHANGE);
    }
  };

  const availableTypes = selectedShift
    ? selectedShift.status === ShiftStatus.OPEN ? [ScheduleChangeType.CLAIM] : [ScheduleChangeType.TIME_CHANGE, ScheduleChangeType.SWAP, ScheduleChangeType.DROP]
    : [];

  const handleSubmit = async (e) => {
    e.preventDefault();
    if (!selectedShift) return setErrorMsg(t('win_err_no_eligible_shift'));
    if (!DATE_PATTERN.test(proposedDate) || !TIME_PATTERN.test(proposedStart) || !TIME_PATTERN.test(proposedEnd)) return setErrorMsg(t('win_err_enter_time_format'));
    if (computeShiftHours(proposedStart, proposedEnd) < 0.25) return setErrorMsg(t('win_err_min_duration'));
    if (!reason.trim()) return setErrorMsg(t('win_err_enter_reason'));
    let proposedAssigneeUid = '';
    let proposedAssigneeName = '';
    if (changeType === ScheduleChangeType.CLAIM) {
      proposedAssigneeUid = currentUid;
      proposedAssigneeName = currentUserName;
    } else if (changeType === ScheduleChangeType.SWAP) {
      const target = staffDirectory.find((m) => m.uid === swapUid);
      if (!target) return setErrorMsg(t('win_err_select_teammate'));
      proposedAssigneeUid = target.uid;
      proposedAssigneeName = target.displayName;
    }
    setSaving(true);
    setErrorMsg(null);
    try {
      const rustVal = await tryInvoke('validate_schedule_change_cmd', { shift: selectedShift, requesterUid: currentUid, isManager, requestType: changeType, proposedDate, proposedStartTime: proposedStart, proposedEndTime: proposedEnd, proposedAssigneeUid, reason: reason.trim() });
      if (rustVal && !rustVal.valid) return setErrorMsg(rustVal.errorMessage ?? t('win_err_enter_time_format'));
      await onSubmit({ shift: selectedShift, type: changeType, proposedDate, proposedStartTime: proposedStart, proposedEndTime: proposedEnd, proposedAssigneeUid, proposedAssigneeName, reason: reason.trim() });
      onClose();
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <ModalShell open={open} onClose={onClose} title={t('dialog_request_change')} subtitle={t('win_req_change_subtitle')} footer={<><button type="button" onClick={onClose} className="c-btn c-btn-s">{t('cancel')}</button><button type="submit" form="request-change-form" disabled={saving || !selectedShift} className="c-btn c-btn-p">{saving ? t('win_submitting') : t('submit_request')}</button></>}>
      {eligibleShifts.length === 0 ? <p className="text-xs text-slate-600 dark:text-slate-300 py-2">{t('win_no_eligible_shifts')}</p> : (
        <form id="request-change-form" onSubmit={handleSubmit} className="space-y-3.5">
          {errorMsg && <div className="c-err">{errorMsg}</div>}
          <div>
            <label className="c-lbl">{t('select_shift_label')}</label>
            <select value={selectedShift?.id ?? ''} onChange={(e) => handleSelectShift(e.target.value)} className="c-in">
              {eligibleShifts.map((s) => <option key={s.id} value={s.id}>{s.date} · {s.title} ({s.startTime}–{s.endTime}) · {s.assignedName.trim() || t('win_open_short')}</option>)}
            </select>
          </div>
          <div>
            <label className="block text-xs font-semibold text-slate-700 dark:text-slate-300 mb-1.5">{t('win_req_type_label')}</label>
            <div className="flex flex-wrap gap-2">
              {availableTypes.map((opt) => (
                <button key={opt} type="button" onClick={() => setChangeType(opt)} className={`c-btn px-3 py-1.5 border ${changeType === opt ? 'bg-blue-600 border-blue-600 text-white' : 'bg-white dark:bg-slate-800 border-slate-300 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-50 dark:hover:bg-slate-700'}`}>{t(`change_type_${opt}`)}</button>
              ))}
            </div>
          </div>
          {changeType === ScheduleChangeType.TIME_CHANGE && (
            <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
              <div><label className="c-lbl">{t('proposed_date_iso')}</label><input type="date" value={proposedDate} onChange={(e) => setProposedDate(e.target.value)} required className="c-in font-mono-tabular" /></div>
              <div><label className="c-lbl">{t('win_proposed_start')}</label><input type="time" value={proposedStart} onChange={(e) => setProposedStart(e.target.value)} required className="c-in font-mono-tabular" /></div>
              <div><label className="c-lbl">{t('win_proposed_end')}</label><input type="time" value={proposedEnd} onChange={(e) => setProposedEnd(e.target.value)} required className="c-in font-mono-tabular" /></div>
            </div>
          )}
          {changeType === ScheduleChangeType.SWAP && (
            <div>
              <label className="c-lbl">{t('swap_with_label')}</label>
              <select value={swapUid} onChange={(e) => setSwapUid(e.target.value)} required className="c-in">
                <option value="">{t('select_swap_teammate')}</option>
                {staffDirectory.filter((m) => m.uid !== (selectedShift?.assignedUid || currentUid)).map((m) => <option key={m.uid} value={m.uid}>{m.displayName} ({m.department} · {t('win_logged_hours_format', formatHours(m.totalHoursWorked))})</option>)}
              </select>
            </div>
          )}
          <div><label className="c-lbl">{t('reason_label')}</label><textarea value={reason} onChange={(e) => setReason(e.target.value)} placeholder={t('reason_placeholder')} maxLength={400} rows={3} required className="c-in" /></div>
        </form>
      )}
    </ModalShell>
  );
}

export function SubmitAvailabilityDialog({ open, defaultDepartment, onClose, onSubmitBatch }) {
  const { bcp47Tag, t } = useI18n();
  const nextWeekMonday = useMemo(() => addDaysIso(getMondayIso(), 7), []);
  const weekDays = useMemo(() => Array.from({ length: 7 }, (_, i) => {
    const iso = addDaysIso(nextWeekMonday, i);
    const label = new Intl.DateTimeFormat(bcp47Tag || undefined, { weekday: 'short', month: 'short', day: 'numeric' }).format(new Date(`${iso}T12:00:00`));
    return { iso, label, isWeekday: i < 5 };
  }), [nextWeekMonday, bcp47Tag]);

  const [selectedDates, setSelectedDates] = useState([]);
  const [shiftTitle, setShiftTitle] = useState(() => t('default_avail_title'));
  const [department, setDepartment] = useState(defaultDepartment);
  const [startTime, setStartTime] = useState('07:00');
  const [endTime, setEndTime] = useState('15:00');
  const [notes, setNotes] = useState('');
  const [saving, setSaving] = useState(false);
  const [errorMsg, setErrorMsg] = useState(null);

  useEffect(() => {
    if (open) {
      setSelectedDates(weekDays.filter((d) => d.isWeekday).map((d) => d.iso));
      setShiftTitle(t('default_avail_title'));
      setDepartment(defaultDepartment);
      setStartTime('07:00');
      setEndTime('15:00');
      setNotes('');
      setErrorMsg(null);
    }
  }, [open, defaultDepartment, weekDays, t]);

  const toggleDate = (iso) => setSelectedDates((p) => (p.includes(iso) ? p.filter((d) => d !== iso) : [...p, iso]));

  const handleSubmit = async (e) => {
    e.preventDefault();
    if (!selectedDates.length) return setErrorMsg(t('win_err_select_avail_day'));
    if (!TIME_PATTERN.test(startTime) || !TIME_PATTERN.test(endTime)) return setErrorMsg(t('win_err_enter_time_format'));
    setSaving(true);
    setErrorMsg(null);
    try {
      await onSubmitBatch({ dates: selectedDates, startTime, endTime, shiftTitle: shiftTitle.trim() || t('availability_default_title'), department: department.trim() || t('default_dept_operations'), notes: notes.trim() });
      onClose();
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <ModalShell open={open} onClose={onClose} title={t('dialog_submit_availability')} subtitle={t('win_next_week_avail_sub_format', formatIsoDate(new Date(`${nextWeekMonday}T12:00:00`)))} footer={<><button type="button" onClick={onClose} className="c-btn c-btn-s">{t('cancel')}</button><button type="submit" form="availability-form" disabled={saving} className="c-btn c-btn-p">{saving ? t('win_submitting') : selectedDates.length === 1 ? t('win_submit_days_singular') : t('win_submit_days_plural', selectedDates.length)}</button></>}>
      <form id="availability-form" onSubmit={handleSubmit} className="space-y-3.5">
        {errorMsg && <div className="c-err">{errorMsg}</div>}
        <div className="flex flex-wrap items-center justify-between gap-2">
          <span className="text-xs font-semibold text-slate-700 dark:text-slate-300">{t('win_select_avail_days')}</span>
          <div className="flex items-center gap-2">
            <button type="button" onClick={() => setSelectedDates(weekDays.filter((d) => d.isWeekday).map((d) => d.iso))} className="c-btn px-2.5 py-1 rounded-md border border-slate-300 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 hover:bg-slate-100 dark:hover:bg-slate-700 text-[11px] text-slate-700 dark:text-slate-200">{t('next_mon_fri')}</button>
            <button type="button" onClick={() => setSelectedDates(weekDays.map((d) => d.iso))} className="c-btn px-2.5 py-1 rounded-md border border-slate-300 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 hover:bg-slate-100 dark:hover:bg-slate-700 text-[11px] text-slate-700 dark:text-slate-200">{t('next_7_days')}</button>
          </div>
        </div>
        <div className="grid grid-cols-2 sm:grid-cols-4 gap-2">
          {weekDays.map((day) => {
            const active = selectedDates.includes(day.iso);
            return (
              <button key={day.iso} type="button" onClick={() => toggleDate(day.iso)} className={`p-2 rounded-lg border text-left transition-colors cursor-pointer ${active ? 'bg-blue-600 border-blue-600 text-white' : 'bg-white dark:bg-slate-800 border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-50 dark:hover:bg-slate-700'}`}>
                <div className="text-xs font-semibold truncate">{day.label}</div>
                <div className={`text-[11px] font-mono-tabular ${active ? 'text-blue-100' : 'text-slate-400 dark:text-slate-500'}`}>{day.iso}</div>
              </button>
            );
          })}
        </div>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <div><label className="c-lbl">{t('preferred_role_title')}</label><input type="text" value={shiftTitle} onChange={(e) => setShiftTitle(e.target.value)} maxLength={120} required className="c-in" /></div>
          <div><label className="c-lbl">{t('department_label')}</label><input type="text" value={department} onChange={(e) => setDepartment(e.target.value)} maxLength={60} required className="c-in" /></div>
        </div>
        <div className="grid grid-cols-2 gap-3">
          <div><label className="c-lbl">{t('win_available_from')}</label><input type="time" value={startTime} onChange={(e) => setStartTime(e.target.value)} required className="c-in font-mono-tabular" /></div>
          <div><label className="c-lbl">{t('win_available_until')}</label><input type="time" value={endTime} onChange={(e) => setEndTime(e.target.value)} required className="c-in font-mono-tabular" /></div>
        </div>
        <div><label className="c-lbl">{t('notes_optional')}</label><input type="text" value={notes} onChange={(e) => setNotes(e.target.value)} maxLength={300} placeholder={t('win_avail_notes_placeholder')} className="c-in" /></div>
      </form>
    </ModalShell>
  );
}

export function WeekSlotsDialog({ open, slots, onClose, onSaveSlots }) {
  const { t } = useI18n();
  const [draft, setDraft] = useState(slots);
  useEffect(() => { if (open) setDraft(slots.map((s) => ({ ...s }))); }, [open, slots]);
  const updateSlot = (idx, field, value) => setDraft((p) => p.map((item, i) => (i === idx ? { ...item, [field]: value } : item)));

  return (
    <ModalShell
      open={open}
      onClose={onClose}
      title={t('dialog_week_slots')}
      subtitle={t('win_week_slots_subtitle')}
      maxWidthClass="max-w-2xl"
      footer={
        <div className="w-full flex items-center justify-between gap-2">
          <button type="button" onClick={() => setDraft(DEFAULT_WEEK_SLOTS.map((s) => ({ ...s })))} className="c-btn px-3 py-2 text-slate-600 dark:text-slate-300 hover:bg-slate-200 dark:hover:bg-slate-800">{t('win_reset_defaults')}</button>
          <div className="flex items-center gap-2">
            <button type="button" onClick={onClose} className="c-btn c-btn-s">{t('cancel')}</button>
            <button type="button" onClick={() => { onSaveSlots(draft); onClose(); }} className="c-btn c-btn-p">{t('save_templates')}</button>
          </div>
        </div>
      }
    >
      <div className="space-y-3">
        {draft.map((slot, idx) => (
          <div key={slot.id} className="p-3.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800/70 space-y-2.5">
            <div className="text-xs font-bold text-slate-900 dark:text-slate-100">{t('slot_label_format', slot.label)}</div>
            <div className="grid grid-cols-1 sm:grid-cols-4 gap-2.5">
              <div className="sm:col-span-2"><label className="block text-[11px] font-semibold text-slate-600 dark:text-slate-300 mb-1">{t('title_label')}</label><input type="text" value={slot.title} onChange={(e) => updateSlot(idx, 'title', e.target.value)} className="w-full px-2.5 py-1.5 rounded-md border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs text-slate-900 dark:text-slate-100" /></div>
              <div><label className="block text-[11px] font-semibold text-slate-600 dark:text-slate-300 mb-1">{t('department_label')}</label><input type="text" value={slot.department} onChange={(e) => updateSlot(idx, 'department', e.target.value)} className="w-full px-2.5 py-1.5 rounded-md border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs text-slate-900 dark:text-slate-100" /></div>
              <div className="grid grid-cols-2 gap-1.5">
                <div><label className="block text-[11px] font-semibold text-slate-600 dark:text-slate-300 mb-1">{t('start_label')}</label><input type="time" value={slot.startTime} onChange={(e) => updateSlot(idx, 'startTime', e.target.value)} className="w-full px-2 py-1.5 rounded-md border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 font-mono-tabular text-xs text-slate-900 dark:text-slate-100" /></div>
                <div><label className="block text-[11px] font-semibold text-slate-600 dark:text-slate-300 mb-1">{t('end_label')}</label><input type="time" value={slot.endTime} onChange={(e) => updateSlot(idx, 'endTime', e.target.value)} className="w-full px-2 py-1.5 rounded-md border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 font-mono-tabular text-xs text-slate-900 dark:text-slate-100" /></div>
              </div>
            </div>
          </div>
        ))}
      </div>
    </ModalShell>
  );
}
