import { useEffect, useMemo, useState } from 'react';
import {
  Bell,
  BellRing,
  CalendarOff,
  Check,
  CheckCheck,
  CheckCircle2,
  Database,
  Download,
  FileText,
  History,
  Plus,
  Search,
  Send,
  Shield,
  ShieldOff,
  Trash2,
  UserPlus,
  Users,
  XCircle,
} from 'lucide-react';
import {
  ApprovalStatus,
  CadenceTab,
  DATE_PATTERN,
  UserRole,
} from './constants';
import {
  computeScheduledHoursByUid,
  escapeCsvCell,
  formatFirebaseTimestamp,
  formatHours,
  formatIsoDate,
  getNotificationPermissionState,
  parseIsoDate,
  requestOsNotificationPermission,
  triggerBlobDownload,
} from './utils';
import { isTauriDesktop, tryInvoke } from './bridge';
import { useI18n } from './i18nStore';
import {
  ApprovalStatusChip,
  EmptyStatePanel,
  KpiTile,
  ModalShell,
  NotificationCategoryChip,
  StaffHoursBalanceChart,
  StatusChip,
  SurfaceCard,
} from './ui';

export function ManagerApprovalsScreen({ data, onNavigate, onOpenNewRequest, onDecideChange, onAcceptAllPending, onShowFeedback }) {
  const { t } = useI18n();
  const isManager = data.profile.role === UserRole.MANAGER;
  const [filter, setFilter] = useState('pending');
  const [notesById, setNotesById] = useState({});
  const [busyId, setBusyId] = useState(null);
  const [acceptingAll, setAcceptingAll] = useState(false);

  const pendingList = useMemo(() => data.scheduleChanges.filter((c) => c.status === ApprovalStatus.PENDING), [data.scheduleChanges]);
  const filteredList = useMemo(() => (filter === 'all' ? data.scheduleChanges : data.scheduleChanges.filter((c) => c.status === filter)), [data.scheduleChanges, filter]);

  const handleAcceptAll = async () => {
    if (!pendingList.length) return;
    setAcceptingAll(true);
    try {
      const count = await onAcceptAllPending();
      onShowFeedback(t('vm_banner_accept_all_done', count));
    } finally {
      setAcceptingAll(false);
    }
  };

  const handleDecision = async (req, decision) => {
    setBusyId(req.id);
    try {
      await onDecideChange(req, decision, notesById[req.id] ?? '');
      onShowFeedback(decision === ApprovalStatus.APPROVED ? t('vm_banner_change_approved', req.requesterName) : t('vm_banner_change_denied', req.requesterName));
    } finally {
      setBusyId(null);
    }
  };

  return (
    <div className="space-y-5 @xl:space-y-6">
      <div className="flex flex-col @3xl:flex-row @3xl:items-start @3xl:justify-between gap-3 @xl:gap-4">
        <div className="min-w-0">
          <h1 className="text-xl @xl:text-2xl font-bold text-slate-900 dark:text-slate-100">{isManager ? t('approvals_title_manager') : t('approvals_title_staff')}</h1>
          <p className="text-xs @xl:text-sm text-slate-500 dark:text-slate-400 mt-1">{isManager ? t('approvals_subtitle_manager') : t('approvals_subtitle_staff')}</p>
        </div>
        <div className="flex flex-wrap items-center gap-2 shrink-0">
          {isManager && pendingList.length > 0 && <button type="button" disabled={acceptingAll} onClick={handleAcceptAll} className="c-btn c-btn-ok px-4 py-2 rounded-lg"><CheckCheck className="w-4 h-4" /><span>{acceptingAll ? t('win_accepting') : t('accept_all_count', pendingList.length)}</span></button>}
          <button type="button" onClick={onOpenNewRequest} className="c-btn c-btn-p px-3.5"><Plus className="w-4 h-4" /><span>{t('new_change_request')}</span></button>
          <button type="button" onClick={() => onNavigate(CadenceTab.HISTORY)} className="c-btn c-btn-s"><History className="w-4 h-4 text-slate-600 dark:text-slate-300" /><span>{t('nav_history')}</span></button>
        </div>
      </div>

      <div className="inline-flex items-center gap-1 max-w-full overflow-x-auto cadence-scroll bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-lg p-1">
        {[['pending', t('win_pending_count_format', pendingList.length)], ['approved', t('approval_approved')], ['denied', t('approval_denied')], ['all', t('win_all_count_format', data.scheduleChanges.length)]].map(([k, lbl]) => (
          <button key={k} type="button" onClick={() => setFilter(k)} className={`px-3 py-1.5 rounded-md text-xs font-semibold cursor-pointer whitespace-nowrap shrink-0 ${filter === k ? 'bg-blue-600 text-white' : 'text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800'}`}>{lbl}</button>
        ))}
      </div>

      {!filteredList.length ? <EmptyStatePanel icon={<CheckCircle2 className="w-5 h-5" />} title={t('empty_approvals_title')} subtitle={t('empty_approvals_subtitle')} /> : (
        <div className="grid grid-cols-1 @5xl:grid-cols-2 gap-4">
          {filteredList.map((req) => (
            <SurfaceCard key={req.id} className="space-y-3">
              <div className="flex flex-wrap items-start justify-between gap-3">
                <div className="min-w-0">
                  <div className="flex flex-wrap items-center gap-2">
                    <h3 className="text-sm font-bold text-slate-900 dark:text-slate-100">{req.shiftTitle}</h3>
                    <span className="text-xs font-semibold text-blue-700 dark:text-blue-300 bg-blue-50 dark:bg-blue-950/60 border border-blue-200 dark:border-blue-800 px-2 py-0.5 rounded-md">{t(`change_type_${req.type}`)}</span>
                  </div>
                  <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">{t('requested_by_type_format', req.requesterName, formatFirebaseTimestamp(req.createdAt))}</p>
                </div>
                <ApprovalStatusChip status={req.status} />
              </div>
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 p-3 rounded-lg bg-slate-50 dark:bg-slate-800/70 border border-slate-200 dark:border-slate-700 text-xs">
                <div><div className="text-[11px] font-semibold uppercase text-slate-400 dark:text-slate-500">{t('win_current_shift')}</div><div className="font-mono-tabular text-slate-800 dark:text-slate-200 mt-0.5">{req.currentDate} · {req.currentStartTime}–{req.currentEndTime}</div></div>
                <div><div className="text-[11px] font-semibold uppercase text-slate-400 dark:text-slate-500">{t('win_proposed_col')}</div><div className="font-mono-tabular font-semibold text-slate-900 dark:text-slate-100 mt-0.5">{req.proposedDate} · {req.proposedStartTime}–{req.proposedEndTime}{req.proposedAssigneeName ? ` · ${t('win_assignee_prefix', req.proposedAssigneeName)}` : ''}</div></div>
              </div>
              {req.reason && <p className="text-xs text-slate-700 dark:text-slate-300 leading-relaxed">{t('reason_line_format', req.reason)}</p>}
              {req.status === ApprovalStatus.PENDING && isManager ? (
                <div className="flex flex-wrap items-center gap-2 pt-2 border-t border-slate-100 dark:border-slate-800">
                  <input type="text" value={notesById[req.id] ?? ''} onChange={(e) => setNotesById((p) => ({ ...p, [req.id]: e.target.value }))} placeholder={t('optional_review_note')} maxLength={300} className="w-full @lg:flex-1 @lg:min-w-48 px-3 py-1.5 rounded-lg border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-950 text-xs text-slate-900 dark:text-slate-100 placeholder:text-slate-400 dark:placeholder:text-slate-500" />
                  <button type="button" disabled={busyId === req.id} onClick={() => handleDecision(req, ApprovalStatus.APPROVED)} className="c-btn c-btn-ok px-3.5 rounded-lg"><CheckCircle2 className="w-3.5 h-3.5" /><span>{t('btn_approve')}</span></button>
                  <button type="button" disabled={busyId === req.id} onClick={() => handleDecision(req, ApprovalStatus.DENIED)} className="c-btn c-btn-d px-3.5 rounded-lg"><XCircle className="w-3.5 h-3.5" /><span>{t('btn_deny')}</span></button>
                </div>
              ) : req.reviewedByName && (
                <div className="text-xs text-slate-500 dark:text-slate-400 pt-2 border-t border-slate-100 dark:border-slate-800">{req.reviewNote ? t('reviewed_by_note_format', req.reviewedByName, req.reviewNote) : t('reviewed_by_format', req.reviewedByName)}</div>
              )}
            </SurfaceCard>
          ))}
        </div>
      )}
    </div>
  );
}

export function ShiftHistoryScreen({ data }) {
  const { t } = useI18n();
  const isManager = data.profile.role === UserRole.MANAGER;
  const [filter, setFilter] = useState('all');
  const [searchQuery, setSearchQuery] = useState('');
  const [rustHistory, setRustHistory] = useState(null);

  useEffect(() => {
    let cancelled = false;
    void tryInvoke('filter_shift_history_cmd', { changes: data.scheduleChanges, filter, searchQuery }).then((res) => { if (!cancelled && res) setRustHistory(res); });
    return () => { cancelled = true; };
  }, [data.scheduleChanges, filter, searchQuery]);

  const resolvedRequests = useMemo(() => data.scheduleChanges.filter((c) => c.status === ApprovalStatus.APPROVED || c.status === ApprovalStatus.DENIED), [data.scheduleChanges]);
  const approvedCount = rustHistory?.approvedCount ?? resolvedRequests.filter((c) => c.status === ApprovalStatus.APPROVED).length;
  const rejectedCount = rustHistory?.rejectedCount ?? resolvedRequests.filter((c) => c.status === ApprovalStatus.DENIED).length;
  const totalResolved = rustHistory?.totalResolved ?? resolvedRequests.length;

  const filteredList = useMemo(() => {
    if (rustHistory) return rustHistory.items;
    const q = searchQuery.trim().toLowerCase();
    return resolvedRequests.filter((i) => {
      if (filter === 'approved' && i.status !== ApprovalStatus.APPROVED) return false;
      if (filter === 'rejected' && i.status !== ApprovalStatus.DENIED) return false;
      return !q || i.shiftTitle.toLowerCase().includes(q) || i.requesterName.toLowerCase().includes(q) || i.reviewedByName.toLowerCase().includes(q) || i.proposedDate.includes(q);
    });
  }, [rustHistory, resolvedRequests, filter, searchQuery]);

  const hasFilter = filter !== 'all' || searchQuery.trim().length > 0;

  return (
    <div className="space-y-5 @xl:space-y-6">
      <div>
        <h1 className="text-xl @xl:text-2xl font-bold text-slate-900 dark:text-slate-100">{t('nav_history')}</h1>
        <p className="text-xs @xl:text-sm text-slate-500 dark:text-slate-400 mt-1">{isManager ? t('history_subtitle_manager') : t('history_subtitle_staff')}</p>
      </div>
      <div className="grid grid-cols-1 @sm:grid-cols-2 gap-3 @xl:gap-4">
        <KpiTile label={t('kpi_approved_requests')} value={approvedCount} subtext={t('applied_to_schedule')} accentClass="text-emerald-700 dark:text-emerald-400" icon={<CheckCircle2 className="w-4 h-4" />} />
        <KpiTile label={t('kpi_rejected_requests')} value={rejectedCount} subtext={t('declined_by_manager')} accentClass="text-rose-700 dark:text-rose-400" icon={<XCircle className="w-4 h-4" />} />
      </div>
      <div className="flex flex-col @2xl:flex-row @2xl:items-center @2xl:justify-between gap-3">
        <div className="inline-flex items-center gap-1 max-w-full overflow-x-auto cadence-scroll bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-lg p-1">
          {[['all', t('win_all_count_format', totalResolved)], ['approved', t('win_approved_count_format', approvedCount)], ['rejected', t('win_rejected_count_format', rejectedCount)]].map(([k, lbl]) => (
            <button key={k} type="button" onClick={() => setFilter(k)} className={`px-3 py-1.5 rounded-md text-xs font-semibold cursor-pointer whitespace-nowrap shrink-0 ${filter === k ? 'bg-blue-600 text-white' : 'text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800'}`}>{lbl}</button>
          ))}
        </div>
        <div className="relative w-full @2xl:w-64 shrink-0">
          <Search className="w-4 h-4 text-slate-400 dark:text-slate-500 absolute left-3 top-1/2 -translate-y-1/2" />
          <input type="text" value={searchQuery} onChange={(e) => setSearchQuery(e.target.value)} placeholder={t('search_history_label')} className="c-in pl-9 text-xs" />
        </div>
      </div>
      {!filteredList.length ? <EmptyStatePanel icon={<History className="w-5 h-5" />} title={hasFilter ? t('empty_history_filtered_title') : t('empty_history_none_title')} subtitle={hasFilter ? t('empty_history_filtered_subtitle') : t('empty_history_none_subtitle')} /> : (
        <div className="grid grid-cols-1 @5xl:grid-cols-2 gap-3.5">
          {filteredList.map((item) => (
            <SurfaceCard key={item.id} className="space-y-3">
              <div className="flex flex-wrap items-start justify-between gap-3">
                <div className="min-w-0">
                  <div className="flex flex-wrap items-center gap-2">
                    <h3 className="text-sm font-bold text-slate-900 dark:text-slate-100">{item.shiftTitle}</h3>
                    <span className="text-xs font-semibold text-slate-700 dark:text-slate-300 bg-slate-100 dark:bg-slate-800 border border-slate-200 dark:border-slate-700 px-2 py-0.5 rounded-md">{t(`change_type_${item.type}`)}</span>
                  </div>
                  <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">{t('requested_by_format', item.requesterName)} · {t('submitted_time_format', formatFirebaseTimestamp(item.createdAt))} · {t('win_resolved_label', formatFirebaseTimestamp(item.updatedAt))}</p>
                </div>
                <ApprovalStatusChip status={item.status} />
              </div>
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 p-3 rounded-lg bg-slate-50 dark:bg-slate-800/70 border border-slate-200 dark:border-slate-700 text-xs">
                <div><div className="text-[11px] font-semibold uppercase text-slate-400 dark:text-slate-500">{t('win_original_slot')}</div><div className="font-mono-tabular text-slate-700 dark:text-slate-300 mt-0.5">{item.currentDate} · {item.currentStartTime}–{item.currentEndTime}</div></div>
                <div><div className="text-[11px] font-semibold uppercase text-slate-400 dark:text-slate-500">{t('win_requested_slot')}</div><div className="font-mono-tabular font-semibold text-slate-900 dark:text-slate-100 mt-0.5">{item.proposedDate} · {item.proposedStartTime}–{item.proposedEndTime}{item.proposedAssigneeName ? ` · ${item.proposedAssigneeName}` : ''}</div></div>
              </div>
              <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-600 dark:text-slate-300 pt-1">
                <span>{t('reason_line_format', item.reason || '—')}</span>
                <span>{item.reviewNote ? t('reviewed_by_note_format', item.reviewedByName || t('win_manager_fallback'), item.reviewNote) : t('reviewed_by_format', item.reviewedByName || t('win_manager_fallback'))}</span>
              </div>
            </SurfaceCard>
          ))}
        </div>
      )}
    </div>
  );
}

export function TeamHoursScreen({ data, onAddRosterStaff, onToggleManagerRole, onSeedSampleData, onShowFeedback }) {
  const { t } = useI18n();
  const isManager = data.profile.role === UserRole.MANAGER;
  const scheduledByUid = useMemo(() => computeScheduledHoursByUid(data.shifts), [data.shifts]);
  const sortedStaff = useMemo(() => [...data.staffDirectory].map((member) => {
    const scheduled = scheduledByUid[member.uid] ?? member.scheduledHoursThisWeek;
    const target = Math.max(1, member.weeklyHoursTarget);
    return { member, scheduled, target, ratio: (member.totalHoursWorked + scheduled) / target };
  }).sort((a, b) => a.ratio - b.ratio), [data.staffDirectory, scheduledByUid]);

  const [addOpen, setAddOpen] = useState(false);
  const [name, setName] = useState('');
  const [department, setDepartment] = useState(() => t('default_dept_operations'));
  const [targetHours, setTargetHours] = useState('40');
  const [role, setRole] = useState(UserRole.STAFF);
  const [saving, setSaving] = useState(false);
  const [seeding, setSeeding] = useState(false);
  const [togglingUid, setTogglingUid] = useState(null);
  const [errorMsg, setErrorMsg] = useState(null);

  const handleCreateMember = async (e) => {
    e.preventDefault();
    const parsedTarget = Number.parseInt(targetHours, 10);
    if (!name.trim()) return setErrorMsg(t('win_err_enter_member_name'));
    if (Number.isNaN(parsedTarget) || parsedTarget < 1 || parsedTarget > 80) return setErrorMsg(t('win_err_target_range'));
    setSaving(true);
    setErrorMsg(null);
    try {
      await onAddRosterStaff(name.trim(), department.trim() || t('default_dept_operations'), parsedTarget, role);
      setAddOpen(false); setName(''); setDepartment(t('default_dept_operations')); setTargetHours('40'); setRole(UserRole.STAFF);
      onShowFeedback(t('vm_banner_member_added'));
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  const handleExportCsv = async () => {
    const saved = await tryInvoke('save_team_hours_csv_cmd', { staffDirectory: data.staffDirectory, shifts: data.shifts, defaultFilename: 'cadence-team-hours.csv' });
    if (typeof saved === 'string') return onShowFeedback(t('win_saved_csv_format', saved));
    if (saved === null) {
      const csv = ['Name,Department,Role,LoggedHours,ScheduledHours,TargetHours,Utilization%', ...sortedStaff.map(({ member, scheduled, target, ratio }) => [escapeCsvCell(member.displayName), escapeCsvCell(member.department), escapeCsvCell(member.role), escapeCsvCell(member.totalHoursWorked.toFixed(2)), escapeCsvCell(scheduled.toFixed(2)), escapeCsvCell(target.toFixed(1)), escapeCsvCell(`${Math.round(ratio * 100)}%`)].join(','))].join('\n');
      triggerBlobDownload(csv, 'text/csv;charset=utf-8', 'cadence-team-hours.csv');
      onShowFeedback(t('win_exported_csv_notice'));
    }
  };

  return (
    <div className="space-y-5 @xl:space-y-6">
      <div className="flex flex-col @3xl:flex-row @3xl:items-start @3xl:justify-between gap-3 @xl:gap-4">
        <div className="min-w-0">
          <h1 className="text-xl @xl:text-2xl font-bold text-slate-900 dark:text-slate-100">{t('team_title')}</h1>
          <p className="text-xs @xl:text-sm text-slate-500 dark:text-slate-400 mt-1">{t('team_subtitle')}</p>
        </div>
        <div className="flex flex-wrap items-center gap-2 shrink-0">
          {data.staffDirectory.length > 0 && <button type="button" onClick={handleExportCsv} className="c-btn c-btn-s"><Download className="w-4 h-4 text-slate-600 dark:text-slate-300" /><span>{t('win_export_csv')}</span></button>}
          {data.staffDirectory.length > 0 && isTauriDesktop() && (
            <button type="button" onClick={async () => { const saved = await tryInvoke('save_payroll_summary_cmd', { workspaceName: t('win_workspace_label'), defaultFilename: 'cadence-payroll-summary.html' }); if (typeof saved === 'string') onShowFeedback(t('win_saved_html_format', saved)); }} className="c-btn c-btn-s"><FileText className="w-4 h-4 text-slate-600 dark:text-slate-300" /><span>{t('win_export_html')}</span></button>
          )}
          {isManager && (
            <>
              <button type="button" disabled={seeding} onClick={async () => { setSeeding(true); try { await onSeedSampleData(); onShowFeedback(t('vm_banner_sample_loaded')); } finally { setSeeding(false); } }} className="c-btn c-btn-s"><Database className="w-4 h-4 text-slate-600 dark:text-slate-300" /><span>{seeding ? t('win_seeding') : t('btn_load_sample_data')}</span></button>
              <button type="button" onClick={() => { setErrorMsg(null); setDepartment(t('default_dept_operations')); setAddOpen(true); }} className="c-btn c-btn-p"><UserPlus className="w-4 h-4" /><span>{t('btn_add_roster_staff')}</span></button>
            </>
          )}
        </div>
      </div>

      <StaffHoursBalanceChart staffDirectory={data.staffDirectory} shifts={data.shifts} rustRows={data.rustInsights?.staffChart} />

      {!sortedStaff.length ? <EmptyStatePanel icon={<Users className="w-5 h-5" />} title={t('empty_team_title')} subtitle={t('empty_team_subtitle')} /> : (
        <div className="grid grid-cols-1 @2xl:grid-cols-2 @6xl:grid-cols-3 gap-4">
          {sortedStaff.map(({ member, scheduled, target, ratio }) => {
            const pct = Math.round(ratio * 100);
            const canToggleRole = isManager && !member.isSampleRoster && !member.uid.startsWith('roster_') && member.uid !== data.profile.uid;
            return (
              <SurfaceCard key={member.uid} className="space-y-3">
                <div className="flex items-start justify-between gap-2">
                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-2">
                      <h3 className="text-sm font-bold text-slate-900 dark:text-slate-100 truncate">{member.displayName}</h3>
                      {member.uid === data.profile.uid && <StatusChip label={t('win_you_chip')} tone="info" />}
                      {member.isSampleRoster && <StatusChip label={t('win_sample_chip')} tone="neutral" />}
                    </div>
                    <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">{member.department} · {t('win_target_week_format', target)}</p>
                  </div>
                  <StatusChip label={member.role === UserRole.MANAGER ? t('role_manager') : t('role_staff')} tone={member.role === UserRole.MANAGER ? 'violet' : 'neutral'} />
                </div>
                <div className="grid grid-cols-3 gap-2 p-2.5 rounded-lg bg-slate-50 dark:bg-slate-800/70 border border-slate-200 dark:border-slate-700 text-xs">
                  <div><div className="text-[11px] text-slate-500 dark:text-slate-400">{t('win_logged_col')}</div><div className="font-mono-tabular font-semibold text-emerald-700 dark:text-emerald-400">{t('kpi_hours_value_format', formatHours(member.totalHoursWorked))}</div></div>
                  <div><div className="text-[11px] text-slate-500 dark:text-slate-400">{t('win_scheduled_col')}</div><div className="font-mono-tabular font-semibold text-blue-700 dark:text-blue-400">{t('kpi_hours_value_format', formatHours(scheduled))}</div></div>
                  <div><div className="text-[11px] text-slate-500 dark:text-slate-400">{t('win_utilization_col')}</div><div className="font-mono-tabular font-semibold text-slate-900 dark:text-slate-100">{pct}%</div></div>
                </div>
                {canToggleRole && (
                  <div className="pt-1 flex justify-end">
                    <button type="button" disabled={togglingUid === member.uid} onClick={async () => { setTogglingUid(member.uid); try { const grant = member.role !== UserRole.MANAGER; await onToggleManagerRole(member, grant); onShowFeedback(grant ? t('vm_banner_promoted_manager', member.displayName) : t('vm_banner_set_staff', member.displayName)); } finally { setTogglingUid(null); } }} className="c-btn px-3 py-1.5 rounded-md border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-800 hover:bg-slate-50 dark:hover:bg-slate-700 text-slate-800 dark:text-slate-200">
                      {member.role === UserRole.MANAGER ? <><ShieldOff className="w-3.5 h-3.5 text-slate-600 dark:text-slate-300" /><span>{t('btn_set_staff')}</span></> : <><Shield className="w-3.5 h-3.5 text-violet-600 dark:text-violet-400" /><span>{t('btn_promote_manager')}</span></>}
                    </button>
                  </div>
                )}
              </SurfaceCard>
            );
          })}
        </div>
      )}

      <ModalShell open={addOpen} onClose={() => setAddOpen(false)} title={t('dialog_add_roster_member')} subtitle={t('win_add_roster_subtitle')} footer={<><button type="button" onClick={() => setAddOpen(false)} className="c-btn c-btn-s">{t('cancel')}</button><button type="submit" form="add-roster-form" disabled={saving} className="c-btn c-btn-p">{saving ? t('win_adding') : t('btn_add_member')}</button></>}>
        <form id="add-roster-form" onSubmit={handleCreateMember} className="space-y-3.5">
          {errorMsg && <div className="c-err">{errorMsg}</div>}
          <div><label className="c-lbl">{t('full_name_label')}</label><input type="text" value={name} onChange={(e) => setName(e.target.value)} placeholder={t('win_placeholder_name')} maxLength={80} required className="c-in" /></div>
          <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
            <div><label className="c-lbl">{t('department_label')}</label><input type="text" value={department} onChange={(e) => setDepartment(e.target.value)} maxLength={60} required className="c-in" /></div>
            <div><label className="c-lbl">{t('win_target_hours_wk')}</label><input type="number" min={1} max={80} value={targetHours} onChange={(e) => setTargetHours(e.target.value)} className="c-in font-mono-tabular" /></div>
            <div>
              <label className="c-lbl">{t('win_role_label')}</label>
              <select value={role} onChange={(e) => setRole(e.target.value)} className="c-in">
                <option value={UserRole.STAFF}>{t('role_staff')}</option>
                <option value={UserRole.MANAGER}>{t('role_manager')}</option>
              </select>
            </div>
          </div>
        </form>
      </ModalShell>
    </div>
  );
}

function countDaysInclusive(startIso, endIso) {
  if (!DATE_PATTERN.test(startIso) || !DATE_PATTERN.test(endIso)) return 1;
  return Math.max(1, Math.round((parseIsoDate(endIso).getTime() - parseIsoDate(startIso).getTime()) / 86400000) + 1);
}

export function TimeOffRequestsScreen({ data, onCreateRequest, onWithdrawRequest, onDecideRequest, onShowFeedback }) {
  const { t } = useI18n();
  const isManager = data.profile.role === UserRole.MANAGER;
  const [filter, setFilter] = useState('pending');
  const [modalOpen, setModalOpen] = useState(false);
  const todayIso = formatIsoDate(new Date());
  const [startDate, setStartDate] = useState(todayIso);
  const [endDate, setEndDate] = useState(todayIso);
  const [reason, setReason] = useState('');
  const [saving, setSaving] = useState(false);
  const [errorMsg, setErrorMsg] = useState(null);
  const [reviewNotes, setReviewNotes] = useState({});
  const [busyId, setBusyId] = useState(null);

  const pendingCount = useMemo(() => data.timeOffRequests.filter((r) => r.status === ApprovalStatus.PENDING).length, [data.timeOffRequests]);
  const filteredRequests = useMemo(() => (filter === 'all' ? data.timeOffRequests : data.timeOffRequests.filter((r) => r.status === filter)), [data.timeOffRequests, filter]);

  const handleSubmit = async (e) => {
    e.preventDefault();
    if (!DATE_PATTERN.test(startDate) || !DATE_PATTERN.test(endDate)) return setErrorMsg(t('win_err_enter_date_format'));
    if (endDate < startDate) return setErrorMsg(t('win_err_end_before_start'));
    if (!reason.trim()) return setErrorMsg(t('win_err_enter_time_off_reason'));
    setSaving(true);
    setErrorMsg(null);
    try {
      await onCreateRequest(startDate, endDate, reason.trim());
      setModalOpen(false); setReason('');
      onShowFeedback(t('vm_banner_time_off_submitted'));
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  const durationDays = countDaysInclusive(startDate, endDate);

  return (
    <div className="space-y-5 @xl:space-y-6">
      <div className="flex flex-col @3xl:flex-row @3xl:items-start @3xl:justify-between gap-3 @xl:gap-4">
        <div className="min-w-0">
          <h1 className="text-xl @xl:text-2xl font-bold text-slate-900 dark:text-slate-100">{t('time_off_title')}</h1>
          <p className="text-xs @xl:text-sm text-slate-500 dark:text-slate-400 mt-1">{t('time_off_subtitle')}</p>
        </div>
        <button type="button" onClick={() => { setStartDate(todayIso); setEndDate(todayIso); setReason(''); setErrorMsg(null); setModalOpen(true); }} className="c-btn c-btn-p self-start"><Plus className="w-4 h-4" /><span>{t('btn_request')}</span></button>
      </div>

      <div className="inline-flex items-center gap-1 max-w-full overflow-x-auto cadence-scroll bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-lg p-1">
        {[['pending', t('win_pending_count_format', pendingCount)], ['approved', t('approval_approved')], ['denied', t('approval_denied')], ['all', t('win_all_count_format', data.timeOffRequests.length)]].map(([k, lbl]) => (
          <button key={k} type="button" onClick={() => setFilter(k)} className={`px-3 py-1.5 rounded-md text-xs font-semibold cursor-pointer whitespace-nowrap shrink-0 ${filter === k ? 'bg-blue-600 text-white' : 'text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800'}`}>{lbl}</button>
        ))}
      </div>

      {!filteredRequests.length ? <EmptyStatePanel icon={<CalendarOff className="w-5 h-5" />} title={t('empty_time_off_title')} subtitle={t('empty_time_off_subtitle')} /> : (
        <div className="grid grid-cols-1 @5xl:grid-cols-2 gap-3.5">
          {filteredRequests.map((req) => {
            const days = countDaysInclusive(req.startDate, req.endDate);
            const isOwner = req.staffUid === data.profile.uid;
            return (
              <SurfaceCard key={req.id} className="space-y-3">
                <div className="flex flex-wrap items-start justify-between gap-3">
                  <div>
                    <h3 className="text-sm font-bold text-slate-900 dark:text-slate-100">{req.staffName} <span className="font-normal text-slate-500 dark:text-slate-400">· {req.department}</span></h3>
                    <div className="text-xs font-mono-tabular text-slate-600 dark:text-slate-300 mt-0.5">{t(days === 1 ? 'time_off_dates_singular_format' : 'time_off_dates_plural_format', req.startDate, req.endDate, days)}</div>
                  </div>
                  <ApprovalStatusChip status={req.status} />
                </div>
                <p className="text-xs text-slate-700 dark:text-slate-300 leading-relaxed">{req.reason}</p>
                <div className="flex flex-wrap items-center justify-between gap-2 pt-2 border-t border-slate-100 dark:border-slate-800">
                  {req.status === ApprovalStatus.PENDING && isManager ? (
                    <div className="w-full flex flex-wrap items-center gap-2">
                      <input type="text" value={reviewNotes[req.id] ?? ''} onChange={(e) => setReviewNotes((p) => ({ ...p, [req.id]: e.target.value }))} placeholder={t('optional_review_note')} maxLength={300} className="w-full @lg:flex-1 @lg:min-w-44 px-3 py-1.5 rounded-lg border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-950 text-xs text-slate-900 dark:text-slate-100 placeholder:text-slate-400 dark:placeholder:text-slate-500" />
                      <button type="button" disabled={busyId === req.id} onClick={async () => { setBusyId(req.id); try { await onDecideRequest(req, ApprovalStatus.APPROVED, reviewNotes[req.id] ?? ''); onShowFeedback(t('vm_banner_time_off_approved', req.staffName)); } finally { setBusyId(null); } }} className="c-btn c-btn-ok"><CheckCircle2 className="w-3.5 h-3.5" /><span>{t('btn_approve')}</span></button>
                      <button type="button" disabled={busyId === req.id} onClick={async () => { setBusyId(req.id); try { await onDecideRequest(req, ApprovalStatus.DENIED, reviewNotes[req.id] ?? ''); onShowFeedback(t('vm_banner_time_off_denied', req.staffName)); } finally { setBusyId(null); } }} className="c-btn c-btn-d"><XCircle className="w-3.5 h-3.5" /><span>{t('btn_deny')}</span></button>
                    </div>
                  ) : (
                    <div className="text-xs text-slate-500 dark:text-slate-400">{req.reviewedByName ? (req.reviewNote ? t('reviewed_by_note_format', req.reviewedByName, req.reviewNote) : t('reviewed_by_format', req.reviewedByName)) : t('win_awaiting_decision')}</div>
                  )}
                  {req.status === ApprovalStatus.PENDING && isOwner && (
                    <button type="button" onClick={async () => { await onWithdrawRequest(req.id); onShowFeedback(t('vm_banner_time_off_withdrawn')); }} className="inline-flex items-center gap-1 text-xs font-semibold text-rose-700 dark:text-rose-400 hover:underline cursor-pointer whitespace-nowrap shrink-0"><Trash2 className="w-3.5 h-3.5" /><span>{t('btn_withdraw_request')}</span></button>
                  )}
                </div>
              </SurfaceCard>
            );
          })}
        </div>
      )}

      <ModalShell open={modalOpen} onClose={() => setModalOpen(false)} title={t('dialog_request_time_off')} subtitle={t('time_off_subtitle')} footer={<><button type="button" onClick={() => setModalOpen(false)} className="c-btn c-btn-s">{t('cancel')}</button><button type="submit" form="time-off-form" disabled={saving} className="c-btn c-btn-p">{saving ? t('win_submitting') : t('submit_request')}</button></>}>
        <form id="time-off-form" onSubmit={handleSubmit} className="space-y-3.5">
          {errorMsg && <div className="c-err">{errorMsg}</div>}
          <div className="grid grid-cols-2 gap-3">
            <div><label className="c-lbl">{t('start_date_iso')}</label><input type="date" value={startDate} onChange={(e) => setStartDate(e.target.value)} required className="c-in font-mono-tabular" /></div>
            <div><label className="c-lbl">{t('end_date_iso')}</label><input type="date" value={endDate} onChange={(e) => setEndDate(e.target.value)} required className="c-in font-mono-tabular" /></div>
          </div>
          <div className="text-xs text-slate-500 dark:text-slate-400 font-mono-tabular">{t('win_total_duration_format', durationDays, durationDays === 1 ? t('win_day_singular') : t('win_day_plural'))}</div>
          <div><label className="c-lbl">{t('reason_label')}</label><textarea value={reason} onChange={(e) => setReason(e.target.value)} maxLength={400} rows={3} required placeholder={t('win_time_off_placeholder')} className="c-in" /></div>
        </form>
      </ModalShell>
    </div>
  );
}

export function NotificationsScreen({ data, onMarkRead, onMarkAllRead, onSendTestAlert, onShowFeedback }) {
  const { t } = useI18n();
  const [permState, setPermState] = useState(getNotificationPermissionState);
  const [sendingTest, setSendingTest] = useState(false);
  const unreadCount = data.notifications.filter((n) => !n.isRead).length;

  return (
    <div className="space-y-5 @xl:space-y-6">
      <div className="flex flex-col @3xl:flex-row @3xl:items-start @3xl:justify-between gap-3 @xl:gap-4">
        <div className="min-w-0">
          <h1 className="text-xl @xl:text-2xl font-bold text-slate-900 dark:text-slate-100">{t('notifications_title')}</h1>
          <p className="text-xs @xl:text-sm text-slate-500 dark:text-slate-400 mt-1">{t('notifications_subtitle')}</p>
        </div>
        <div className="flex flex-wrap items-center gap-2 shrink-0">
          <button type="button" disabled={sendingTest} onClick={async () => { setSendingTest(true); try { await onSendTestAlert(); onShowFeedback(t('vm_banner_test_alert_sent')); } finally { setSendingTest(false); } }} className="c-btn c-btn-s"><Send className="w-3.5 h-3.5 text-blue-600 dark:text-blue-400" /><span>{sendingTest ? t('win_sending') : t('btn_test_alert')}</span></button>
          {unreadCount > 0 && <button type="button" onClick={async () => { await onMarkAllRead(); onShowFeedback(t('vm_banner_all_read')); }} className="c-btn c-btn-p px-3.5"><CheckCheck className="w-3.5 h-3.5" /><span>{t('btn_mark_all_read_count', unreadCount)}</span></button>}
        </div>
      </div>

      <SurfaceCard className="flex flex-wrap items-center justify-between gap-4">
        <div className="flex items-center gap-3 min-w-0">
          <div className="w-9 h-9 rounded-lg bg-blue-50 dark:bg-blue-950/60 border border-blue-200 dark:border-blue-800 text-blue-600 dark:text-blue-400 flex items-center justify-center shrink-0"><BellRing className="w-4 h-4" /></div>
          <div className="min-w-0">
            <div className="text-xs font-bold text-slate-900 dark:text-slate-100">{t('win_desktop_toast_title')}</div>
            <div className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">{t('win_status_label')}: <span className="font-semibold text-slate-800 dark:text-slate-200">{permState === 'tauri' ? t('win_status_native_windows') : permState === 'granted' ? t('win_status_enabled') : permState === 'denied' ? t('win_status_blocked') : t('win_status_perm_required')}</span></div>
          </div>
        </div>
        {permState !== 'tauri' && permState !== 'granted' && (
          <button type="button" onClick={async () => { const ok = await requestOsNotificationPermission(); setPermState(getNotificationPermissionState()); onShowFeedback(ok ? t('device_notifications_enabled_banner') : t('win_perm_blocked_notice')); }} className="c-btn px-3.5 py-2 bg-slate-900 hover:bg-slate-800 text-white dark:bg-slate-100 dark:hover:bg-white dark:text-slate-900">{t('btn_enable_device_alerts')}</button>
        )}
      </SurfaceCard>

      {!data.notifications.length ? <EmptyStatePanel icon={<Bell className="w-5 h-5" />} title={t('empty_notifications_title')} subtitle={t('empty_notifications_subtitle')} /> : (
        <div className="grid grid-cols-1 @5xl:grid-cols-2 gap-3.5">
          {data.notifications.map((n) => (
            <SurfaceCard key={n.id} className={`space-y-2 ${n.isRead ? 'opacity-80' : 'border-blue-300 dark:border-blue-700/80 bg-blue-50/20 dark:bg-blue-950/30'}`}>
              <div className="flex flex-wrap items-start justify-between gap-3">
                <div className="min-w-0 space-y-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <h3 className="text-sm font-bold text-slate-900 dark:text-slate-100">{n.title}</h3>
                    <NotificationCategoryChip category={n.category} />
                    {!n.isRead && <StatusChip label={t('badge_unread')} tone="info" />}
                  </div>
                  <p className="text-xs text-slate-700 dark:text-slate-300 leading-relaxed">{n.message}</p>
                  <div className="text-[11px] font-mono-tabular text-slate-400 dark:text-slate-500">{formatFirebaseTimestamp(n.createdAt)}</div>
                </div>
                <button type="button" onClick={() => onMarkRead(n.id, !n.isRead)} className="c-btn px-2.5 py-1.5 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 hover:bg-slate-50 dark:hover:bg-slate-700 text-slate-700 dark:text-slate-200"><Check className="w-3.5 h-3.5" /><span>{n.isRead ? t('btn_mark_unread') : t('btn_mark_read')}</span></button>
              </div>
            </SurfaceCard>
          ))}
        </div>
      )}
    </div>
  );
}
