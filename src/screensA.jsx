import { useEffect, useMemo, useState } from 'react';
import {
  AlertTriangle,
  ArrowRight,
  Calendar,
  CalendarClock,
  CalendarOff,
  CalendarPlus,
  CheckCircle2,
  ChevronLeft,
  ChevronRight,
  ClipboardCheck,
  Download,
  Flag,
  History,
  Plus,
  Search,
  Settings2,
  Sparkles,
  Trash2,
  UserCheck,
} from 'lucide-react';
import {
  ApprovalStatus,
  CadenceTab,
  DATE_PATTERN,
  ShiftReportStatus,
  ShiftStatus,
  SubmissionStatus,
  TIME_PATTERN,
  UserRole,
} from './constants';
import {
  addDaysIso,
  addMonthsIso,
  computeShiftHours,
  escapeCsvCell,
  exportIcsFile,
  formatHours,
  formatIsoDate,
  formatRelativeDayBadge,
  getMondayIso,
  openGoogleCalendarForShift,
  triggerBlobDownload,
} from './utils';
import { tryInvoke } from './bridge';
import { useI18n } from './i18nStore';
import {
  ApprovalStatusChip,
  EmptyStatePanel,
  KpiTile,
  ModalShell,
  PlatformLinks,
  ReportStatusChip,
  ShiftStatusChip,
  StaffHoursBalanceChart,
  StatusChip,
  SubmissionStatusChip,
  SurfaceCard,
} from './ui';
import { SeasonalGreetingBanner } from './seasonal';

export function OverviewScreen({ data, onNavigate, onQuickLogReport, onQuickRequestChange }) {
  const { t } = useI18n();
  const { profile, shifts, scheduleChanges, shiftReports, timeOffRequests } = data;
  const isManager = profile.role === UserRole.MANAGER;
  const [rustKpis, setRustKpis] = useState(null);

  const myShifts = shifts.filter((s) => s.assignedUid === profile.uid && s.status !== ShiftStatus.OPEN);
  const myUpcoming = myShifts.filter((s) => s.status !== ShiftStatus.COMPLETED).slice(0, 4);
  const fbPendingApprovals = scheduleChanges.filter((c) => c.status === ApprovalStatus.PENDING).length;
  const fbPendingTimeOff = timeOffRequests.filter((r) => r.status === ApprovalStatus.PENDING).length;
  const fbConflictShifts = shifts.filter((s) => s.status === ShiftStatus.CONFLICT || s.candidateUids.length > 1).length;
  const preKpis = data.rustInsights?.kpis ?? null;

  useEffect(() => {
    if (preKpis) return;
    let cancelled = false;
    void tryInvoke('compute_dashboard_kpis_cmd', { uid: profile.uid, weeklyHoursTarget: profile.weeklyHoursTarget, shifts, scheduleChangesPending: fbPendingApprovals, timeOffRequests, staffDirectory: data.staffDirectory }).then((res) => { if (!cancelled && res) setRustKpis(res); });
    return () => { cancelled = true; };
  }, [preKpis, profile.uid, profile.weeklyHoursTarget, shifts, fbPendingApprovals, timeOffRequests, data.staffDirectory]);

  const kpis = preKpis ?? rustKpis;
  const staffEntry = data.staffDirectory.find((s) => s.uid === profile.uid);
  const myShiftsCount = kpis?.myShiftsCount ?? myShifts.length;
  const pendingApprovalsCount = kpis?.pendingApprovalsCount ?? fbPendingApprovals;
  const pendingTimeOffCount = kpis?.pendingTimeOffCount ?? fbPendingTimeOff;
  const conflictShiftsCount = kpis?.conflictShiftsCount ?? fbConflictShifts;
  const totalLoggedHours = kpis?.myVerifiedHours ?? staffEntry?.totalHoursWorked ?? 0;

  return (
    <div className="space-y-5 @xl:space-y-6">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div className="min-w-0">
          <h1 className="text-xl @xl:text-2xl font-bold text-slate-900 dark:text-slate-100">{t('welcome_back_format', profile.displayName)}</h1>
          <p className="text-xs @xl:text-sm text-slate-500 dark:text-slate-400 mt-1">{profile.department} · {isManager ? t('manager_workspace') : t('staff_member')} · {t('win_target_week_format', profile.weeklyHoursTarget)}</p>
        </div>
      </div>

      <SeasonalGreetingBanner />

      <SurfaceCard className="space-y-3">
        <div className="text-xs font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">{t('win_quick_actions')}</div>
        <div className="flex flex-wrap items-center gap-2.5">
          <button type="button" onClick={onQuickLogReport} className="c-btn c-btn-p px-3.5"><ClipboardCheck className="w-4 h-4 shrink-0" /><span>{t('btn_log_shift_report')}</span></button>
          {isManager && <button type="button" onClick={() => onNavigate(CadenceTab.APPROVALS)} className="c-btn px-3.5 py-2 bg-slate-900 hover:bg-slate-800 text-white dark:bg-slate-100 dark:hover:bg-white dark:text-slate-900"><CheckCircle2 className="w-4 h-4 shrink-0" /><span>{t('btn_review_approvals_format', pendingApprovalsCount)}</span></button>}
          <button type="button" onClick={onQuickRequestChange} className="c-btn c-btn-s"><CalendarClock className="w-4 h-4 text-slate-600 dark:text-slate-300 shrink-0" /><span>{t('btn_request_shift_change')}</span></button>
          <button type="button" onClick={() => onNavigate(CadenceTab.MY_SCHEDULE)} className="c-btn c-btn-s"><Calendar className="w-4 h-4 text-slate-600 dark:text-slate-300 shrink-0" /><span>{t('nav_my_schedule')}</span></button>
          <button type="button" onClick={() => onNavigate(CadenceTab.SCHEDULE)} className="c-btn c-btn-s"><Sparkles className="w-4 h-4 text-slate-600 dark:text-slate-300 shrink-0" /><span>{t('nav_schedule')}</span></button>
          <button type="button" onClick={() => onNavigate(CadenceTab.TIME_OFF)} className="c-btn c-btn-s"><CalendarOff className="w-4 h-4 text-slate-600 dark:text-slate-300 shrink-0" /><span>{t('btn_time_off_count', pendingTimeOffCount)}</span></button>
          <button type="button" onClick={() => onNavigate(CadenceTab.HISTORY)} className="c-btn c-btn-s"><History className="w-4 h-4 text-slate-600 dark:text-slate-300 shrink-0" /><span>{t('nav_history')}</span></button>
        </div>
      </SurfaceCard>

      <div className="grid grid-cols-1 @sm:grid-cols-2 @4xl:grid-cols-4 gap-3 @xl:gap-4">
        <KpiTile label={t('win_kpi_my_shifts')} value={myShiftsCount} subtext={t('win_kpi_upcoming_active_format', myUpcoming.length)} accentClass="text-blue-700 dark:text-blue-400" icon={<Calendar className="w-4 h-4" />} />
        <KpiTile label={t('kpi_pending_changes')} value={pendingApprovalsCount} subtext={t('win_kpi_pending_time_off_format', pendingTimeOffCount)} accentClass={pendingApprovalsCount > 0 ? 'text-amber-700 dark:text-amber-400' : 'text-slate-900 dark:text-slate-100'} icon={<CheckCircle2 className="w-4 h-4" />} />
        <KpiTile label={t('kpi_overlap_conflicts')} value={conflictShiftsCount} subtext={conflictShiftsCount > 0 ? t('kpi_tap_schedule_resolve') : t('kpi_zero_overlaps')} accentClass={conflictShiftsCount > 0 ? 'text-rose-700 dark:text-rose-400' : 'text-emerald-700 dark:text-emerald-400'} icon={<AlertTriangle className="w-4 h-4" />} />
        <KpiTile label={t('kpi_my_hours_target')} value={t('kpi_hours_value_format', formatHours(totalLoggedHours))} subtext={t('win_target_week_format', profile.weeklyHoursTarget)} accentClass="text-emerald-700 dark:text-emerald-400" icon={<ClipboardCheck className="w-4 h-4" />} />
      </div>

      <div className="grid grid-cols-1 @3xl:grid-cols-2 gap-4 @xl:gap-5">
        <SurfaceCard className="space-y-4">
          <div className="flex items-center justify-between gap-2">
            <h2 className="text-sm font-bold text-slate-900 dark:text-slate-100 truncate">{t('section_my_assigned_shifts')}</h2>
            <button type="button" onClick={() => onNavigate(CadenceTab.MY_SCHEDULE)} className="inline-flex items-center gap-1 text-xs font-semibold text-blue-600 dark:text-blue-400 hover:text-blue-700 dark:hover:text-blue-300 cursor-pointer whitespace-nowrap shrink-0"><span>{t('btn_view_all_count', myShiftsCount)}</span><ArrowRight className="w-3.5 h-3.5 shrink-0" /></button>
          </div>
          {!myUpcoming.length ? <EmptyStatePanel icon={<Calendar className="w-5 h-5" />} title={t('empty_my_shifts_title')} subtitle={t('empty_my_shifts_subtitle')} /> : (
            <div className="divide-y divide-slate-100 dark:divide-slate-800">
              {myUpcoming.map((s) => (
                <div key={s.id} className="py-2.5 flex items-center justify-between gap-3">
                  <div className="min-w-0">
                    <div className="text-xs font-semibold text-slate-900 dark:text-slate-100 truncate">{s.title}</div>
                    <div className="text-[11px] text-slate-500 dark:text-slate-400 font-mono-tabular mt-0.5 truncate">{s.date} · {s.startTime}–{s.endTime} · {s.department}</div>
                  </div>
                  <ShiftStatusChip status={s.status} />
                </div>
              ))}
            </div>
          )}
        </SurfaceCard>

        <SurfaceCard className="space-y-4">
          <div className="flex items-center justify-between gap-2">
            <h2 className="text-sm font-bold text-slate-900 dark:text-slate-100 truncate">{t('section_active_team_schedule')}</h2>
            <button type="button" onClick={() => onNavigate(CadenceTab.SCHEDULE)} className="inline-flex items-center gap-1 text-xs font-semibold text-blue-600 dark:text-blue-400 hover:text-blue-700 dark:hover:text-blue-300 cursor-pointer whitespace-nowrap shrink-0"><span>{t('win_open_calendar')}</span><ArrowRight className="w-3.5 h-3.5 shrink-0" /></button>
          </div>
          {!shifts.length ? <EmptyStatePanel icon={<Sparkles className="w-5 h-5" />} title={t('empty_no_shifts_title')} subtitle={isManager ? t('empty_no_shifts_manager') : t('empty_no_shifts_staff')} /> : (
            <div className="divide-y divide-slate-100 dark:divide-slate-800">
              {shifts.slice(0, 5).map((s) => (
                <div key={s.id} className="py-2.5 flex items-center justify-between gap-3">
                  <div className="min-w-0">
                    <div className="text-xs font-semibold text-slate-900 dark:text-slate-100 truncate">{s.title}</div>
                    <div className="text-[11px] text-slate-500 dark:text-slate-400 mt-0.5 truncate">{s.assignedName.trim() || t('win_open_slot')} · <span className="font-mono-tabular">{s.date} {s.startTime}–{s.endTime}</span></div>
                  </div>
                  <ShiftStatusChip status={s.status} />
                </div>
              ))}
            </div>
          )}
        </SurfaceCard>

        <SurfaceCard className="space-y-4">
          <div className="flex items-center justify-between gap-2">
            <h2 className="text-sm font-bold text-slate-900 dark:text-slate-100 truncate">{t('section_recent_status_updates')}</h2>
            <button type="button" onClick={() => onNavigate(CadenceTab.APPROVALS)} className="inline-flex items-center gap-1 text-xs font-semibold text-blue-600 dark:text-blue-400 hover:text-blue-700 dark:hover:text-blue-300 cursor-pointer whitespace-nowrap shrink-0"><span>{t('nav_approvals')}</span><ArrowRight className="w-3.5 h-3.5 shrink-0" /></button>
          </div>
          {!scheduleChanges.length ? <EmptyStatePanel icon={<CalendarClock className="w-5 h-5" />} title={t('empty_no_notifs_title')} subtitle={t('empty_no_notifs_subtitle')} /> : (
            <div className="divide-y divide-slate-100 dark:divide-slate-800">
              {scheduleChanges.slice(0, 4).map((r) => (
                <div key={r.id} className="py-2.5 flex items-center justify-between gap-3">
                  <div className="min-w-0">
                    <div className="text-xs font-semibold text-slate-900 dark:text-slate-100 truncate">{r.shiftTitle}</div>
                    <div className="text-[11px] text-slate-500 dark:text-slate-400 mt-0.5 truncate">{r.requesterName} · {t(`change_type_${r.type}`)} · <span className="font-mono-tabular">{r.proposedDate} {r.proposedStartTime}–{r.proposedEndTime}</span></div>
                  </div>
                  <ApprovalStatusChip status={r.status} />
                </div>
              ))}
            </div>
          )}
        </SurfaceCard>

        <SurfaceCard className="space-y-4">
          <div className="flex items-center justify-between gap-2">
            <h2 className="text-sm font-bold text-slate-900 dark:text-slate-100 truncate">{t('section_latest_shift_reports')}</h2>
            <button type="button" onClick={() => onNavigate(CadenceTab.REPORTS)} className="inline-flex items-center gap-1 text-xs font-semibold text-blue-600 dark:text-blue-400 hover:text-blue-700 dark:hover:text-blue-300 cursor-pointer whitespace-nowrap shrink-0"><span>{t('win_all_reports')}</span><ArrowRight className="w-3.5 h-3.5 shrink-0" /></button>
          </div>
          {!shiftReports.length ? <EmptyStatePanel icon={<ClipboardCheck className="w-5 h-5" />} title={t('empty_no_reports_title')} subtitle={t('empty_no_reports_subtitle')} /> : (
            <div className="divide-y divide-slate-100 dark:divide-slate-800">
              {shiftReports.slice(0, 4).map((rep) => (
                <div key={rep.id} className="py-2.5 flex items-center justify-between gap-3">
                  <div className="min-w-0">
                    <div className="text-xs font-semibold text-slate-900 dark:text-slate-100 truncate">{rep.shiftTitle}</div>
                    <div className="text-[11px] text-slate-500 dark:text-slate-400 mt-0.5 truncate">{rep.staffName} · <span className="font-mono-tabular">{rep.date} · {t('win_hours_net_format', formatHours(rep.workedHours))}</span></div>
                  </div>
                  <ReportStatusChip status={rep.status} />
                </div>
              ))}
            </div>
          )}
        </SurfaceCard>
      </div>

      <SurfaceCard className="space-y-3">
        <div>
          <h2 className="text-sm font-bold text-slate-900 dark:text-slate-100">{t('platforms_section_title')}</h2>
          <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">{t('platforms_section_subtitle')}</p>
        </div>
        <PlatformLinks variant="cards" className="@3xl:grid-cols-4" />
      </SurfaceCard>
    </div>
  );
}

export function MyScheduleScreen({ data, onNavigate, onInspectShift, onRequestChange, onLogReportForShift, onShowFeedback }) {
  const { t } = useI18n();
  const [filter, setFilter] = useState('upcoming');
  const [searchQuery, setSearchQuery] = useState('');
  const todayIso = formatIsoDate(new Date());

  const myShifts = useMemo(() => data.shifts.filter((s) => s.assignedUid === data.profile.uid && s.status !== ShiftStatus.OPEN).sort((a, b) => (a.date !== b.date ? a.date.localeCompare(b.date) : a.startTime.localeCompare(b.startTime))), [data.shifts, data.profile.uid]);
  const upcomingShifts = useMemo(() => myShifts.filter((s) => s.status !== ShiftStatus.COMPLETED && s.date >= todayIso), [myShifts, todayIso]);
  const nextShift = upcomingShifts[0] ?? null;

  const filteredShifts = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    return myShifts.filter((s) => {
      if (filter === 'upcoming' && s.status === ShiftStatus.COMPLETED) return false;
      if (filter === 'pending_change' && s.status !== ShiftStatus.PENDING_CHANGE) return false;
      if (filter === 'completed' && s.status !== ShiftStatus.COMPLETED) return false;
      return !q || s.title.toLowerCase().includes(q) || s.department.toLowerCase().includes(q) || s.date.includes(q);
    });
  }, [myShifts, filter, searchQuery]);

  const totalScheduledHours = upcomingShifts.reduce((sum, s) => sum + s.durationHours, 0);

  const handleExportMyIcs = async () => {
    if (!myShifts.length) return onShowFeedback(t('win_no_shifts_export'));
    const saved = await exportIcsFile(myShifts, 'my-cadence-shifts.ics');
    if (saved) onShowFeedback(t('win_exported_shifts_format', myShifts.length, saved));
  };

  return (
    <div className="space-y-5 @xl:space-y-6">
      <div className="flex flex-col @3xl:flex-row @3xl:items-start @3xl:justify-between gap-3 @xl:gap-4">
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="text-xl @xl:text-2xl font-bold text-slate-900 dark:text-slate-100">{t('my_schedule_title')}</h1>
            <StatusChip label={t('live_sync')} tone="success" />
          </div>
          <p className="text-xs @xl:text-sm text-slate-500 dark:text-slate-400 mt-1">{t('win_my_schedule_subtitle')}</p>
        </div>
        <div className="flex flex-wrap items-center gap-2.5 shrink-0">
          <button type="button" onClick={handleExportMyIcs} className="c-btn c-btn-s"><Download className="w-4 h-4 text-slate-600 dark:text-slate-300 shrink-0" /><span>{t('export_my_ics')}</span></button>
          <button type="button" onClick={() => onNavigate(CadenceTab.SCHEDULE)} className="c-btn px-3.5 py-2 bg-slate-900 hover:bg-slate-800 text-white dark:bg-slate-100 dark:hover:bg-white dark:text-slate-900"><Calendar className="w-4 h-4 shrink-0" /><span>{t('full_team_schedule')}</span></button>
        </div>
      </div>

      {nextShift && (
        <SurfaceCard className="bg-blue-50/40 dark:bg-blue-950/35 border-blue-200 dark:border-blue-800/80 space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <span className="text-xs font-bold uppercase tracking-wider text-blue-700 dark:text-blue-300">{t('next_upcoming_shift')}</span>
              <StatusChip label={formatRelativeDayBadge(nextShift.date)} tone="info" />
            </div>
            <ShiftStatusChip status={nextShift.status} />
          </div>
          <div className="flex flex-wrap items-center justify-between gap-4">
            <div className="min-w-0">
              <h2 className="text-lg font-bold text-slate-900 dark:text-slate-100">{nextShift.title}</h2>
              <p className="text-xs text-slate-600 dark:text-slate-300 mt-0.5 font-mono-tabular">{nextShift.date} · {nextShift.startTime}–{nextShift.endTime} ({formatHours(nextShift.durationHours)}h) · {nextShift.department}</p>
            </div>
            <div className="flex flex-wrap items-center gap-2 shrink-0">
              <button type="button" onClick={() => openGoogleCalendarForShift(nextShift)} className="c-btn c-btn-s px-3"><CalendarPlus className="w-3.5 h-3.5 text-blue-600 dark:text-blue-400 shrink-0" /><span>{t('btn_add_to_google_calendar')}</span></button>
              <button type="button" onClick={() => onRequestChange(nextShift)} className="c-btn c-btn-p px-3"><CalendarClock className="w-3.5 h-3.5 shrink-0" /><span>{t('btn_request_change')}</span></button>
            </div>
          </div>
        </SurfaceCard>
      )}

      <div className="grid grid-cols-1 @sm:grid-cols-2 gap-3 @xl:gap-4">
        <KpiTile label={t('kpi_upcoming_shifts')} value={upcomingShifts.length} subtext={t('win_total_assigned_format', myShifts.length)} accentClass="text-blue-700 dark:text-blue-400" icon={<Calendar className="w-4 h-4" />} />
        <KpiTile label={t('win_scheduled_upcoming_hours')} value={t('kpi_hours_value_format', formatHours(totalScheduledHours))} subtext={t('win_target_week_format', data.profile.weeklyHoursTarget)} accentClass="text-emerald-700 dark:text-emerald-400" icon={<CheckCircle2 className="w-4 h-4" />} />
      </div>

      <div className="flex flex-col @2xl:flex-row @2xl:items-center @2xl:justify-between gap-3">
        <div className="inline-flex items-center gap-1 max-w-full overflow-x-auto cadence-scroll bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-lg p-1">
          {[['upcoming', t('filter_upcoming')], ['all', t('filter_all_assigned')], ['pending_change', t('status_pending_change')], ['completed', t('status_completed')]].map(([key, label]) => (
            <button key={key} type="button" onClick={() => setFilter(key)} className={`px-3 py-1.5 rounded-md text-xs font-semibold cursor-pointer transition-colors whitespace-nowrap shrink-0 ${filter === key ? 'bg-blue-600 text-white' : 'text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800'}`}>{label}</button>
          ))}
        </div>
        <div className="relative w-full @2xl:w-64 shrink-0">
          <Search className="w-4 h-4 text-slate-400 dark:text-slate-500 absolute left-3 top-1/2 -translate-y-1/2" />
          <input type="text" value={searchQuery} onChange={(e) => setSearchQuery(e.target.value)} placeholder={t('search_my_shifts_label')} className="c-in pl-9 text-xs" />
        </div>
      </div>

      {!filteredShifts.length ? <EmptyStatePanel icon={<Calendar className="w-5 h-5" />} title={t('empty_my_schedule_filtered_title')} subtitle={t('empty_my_schedule_filtered_subtitle')} /> : (
        <div className="grid grid-cols-1 @2xl:grid-cols-2 @6xl:grid-cols-3 gap-4">
          {filteredShifts.map((shift) => (
            <SurfaceCard key={shift.id} onClick={() => onInspectShift(shift)} className="space-y-3">
              <div className="flex items-start justify-between gap-2">
                <div className="min-w-0">
                  <div className="flex items-center gap-2">
                    <h3 className="text-sm font-bold text-slate-900 dark:text-slate-100 truncate">{shift.title}</h3>
                    <StatusChip label={formatRelativeDayBadge(shift.date)} tone="neutral" />
                  </div>
                  <div className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">{shift.department} · <span className="font-mono-tabular">{shift.date} {shift.startTime}–{shift.endTime} ({formatHours(shift.durationHours)}h)</span></div>
                </div>
                <ShiftStatusChip status={shift.status} />
              </div>
              {shift.fairnessNote && <p className="text-xs text-slate-600 dark:text-slate-300 line-clamp-2">{shift.fairnessNote}</p>}
              <div className="flex flex-wrap items-center gap-2 pt-2 border-t border-slate-100 dark:border-slate-800" onClick={(e) => e.stopPropagation()}>
                <button type="button" onClick={() => openGoogleCalendarForShift(shift)} className="c-btn px-2.5 py-1.5 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 hover:bg-slate-50 dark:hover:bg-slate-700 text-slate-700 dark:text-slate-200"><CalendarPlus className="w-3.5 h-3.5 text-blue-600 dark:text-blue-400 shrink-0" /><span>{t('btn_calendar')}</span></button>
                {shift.status !== ShiftStatus.COMPLETED && <button type="button" onClick={() => onRequestChange(shift)} className="c-btn px-2.5 py-1.5 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 hover:bg-slate-50 dark:hover:bg-slate-700 text-slate-700 dark:text-slate-200"><CalendarClock className="w-3.5 h-3.5 text-amber-600 dark:text-amber-400 shrink-0" /><span>{t('btn_request_change')}</span></button>}
                <button type="button" onClick={() => onLogReportForShift(shift)} className="c-btn px-2.5 py-1.5 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 hover:bg-slate-50 dark:hover:bg-slate-700 text-slate-700 dark:text-slate-200"><ClipboardCheck className="w-3.5 h-3.5 text-emerald-600 dark:text-emerald-400 shrink-0" /><span>{t('btn_log_report')}</span></button>
                {data.profile.role === UserRole.MANAGER && <button type="button" onClick={() => onInspectShift(shift)} className="ml-auto text-xs font-semibold text-blue-600 dark:text-blue-400 hover:underline cursor-pointer whitespace-nowrap shrink-0">{t('win_details')}</button>}
              </div>
            </SurfaceCard>
          ))}
        </div>
      )}
    </div>
  );
}

export function ScheduleFairnessScreen({ data, onNavigate, onInspectShift, onOpenAddShift, onOpenSubmitAvailability, onOpenWeekSlots, onRequestChangeForShift, onCommitFairnessPlan, onCommitOpenShiftPlan, onGenerateWeeklySchedule, onWithdrawSubmission, onShowFeedback }) {
  const { bcp47Tag, t } = useI18n();
  const [subTab, setSubTab] = useState('calendar');
  const [calendarMode, setCalendarMode] = useState('week');
  const [anchorDate, setAnchorDate] = useState(getMondayIso());
  const [myShiftsOnly, setMyShiftsOnly] = useState(false);
  const [tableFilter, setTableFilter] = useState('all');
  const [searchQuery, setSearchQuery] = useState('');
  const [busyAction, setBusyAction] = useState(null);

  const isManager = data.profile.role === UserRole.MANAGER;
  const todayIso = formatIsoDate(new Date());
  const conflictCount = useMemo(() => data.shifts.filter((s) => s.status === ShiftStatus.CONFLICT || s.candidateUids.length > 1).length, [data.shifts]);
  const openCount = useMemo(() => data.shifts.filter((s) => s.status === ShiftStatus.OPEN).length, [data.shifts]);
  const visibleCalendarShifts = useMemo(() => (myShiftsOnly ? data.shifts.filter((s) => s.assignedUid === data.profile.uid) : data.shifts), [data.shifts, myShiftsOnly, data.profile.uid]);

  const weekDays = useMemo(() => {
    const [y, m, d] = anchorDate.split('-').map((n) => Number.parseInt(n, 10));
    const baseMonday = getMondayIso(y && m && d ? new Date(y, m - 1, d) : new Date());
    return Array.from({ length: 7 }, (_, i) => addDaysIso(baseMonday, i));
  }, [anchorDate]);

  const monthGridDays = useMemo(() => {
    const [y, m] = anchorDate.split('-').map((n) => Number.parseInt(n, 10));
    const first = new Date(y || 2026, (m || 1) - 1, 1);
    const gridStart = getMondayIso(first);
    return Array.from({ length: 35 }, (_, i) => {
      const iso = addDaysIso(gridStart, i);
      return { iso, inCurrentMonth: Number.parseInt(iso.split('-')[1] ?? '0', 10) === first.getMonth() + 1 };
    });
  }, [anchorDate]);

  const tableShifts = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    return data.shifts.filter((s) => {
      if (tableFilter === 'mine' && s.assignedUid !== data.profile.uid) return false;
      if (tableFilter === 'open' && s.status !== ShiftStatus.OPEN) return false;
      if (tableFilter === 'overlaps' && !(s.status === ShiftStatus.CONFLICT || s.candidateUids.length > 1)) return false;
      if (tableFilter === 'completed' && s.status !== ShiftStatus.COMPLETED) return false;
      return !q || s.title.toLowerCase().includes(q) || s.department.toLowerCase().includes(q) || s.assignedName.toLowerCase().includes(q) || s.date.includes(q);
    });
  }, [data.shifts, data.profile.uid, tableFilter, searchQuery]);

  const activeSubmissions = useMemo(() => data.shiftSubmissions.filter((s) => isManager || s.staffUid === data.profile.uid), [data.shiftSubmissions, isManager, data.profile.uid]);

  const runAction = async (key, fn) => { setBusyAction(key); try { await fn(); } finally { setBusyAction(null); } };

  const handleExportTeamIcs = async () => {
    if (!visibleCalendarShifts.length) return onShowFeedback(t('win_no_shifts_export'));
    const saved = await exportIcsFile(visibleCalendarShifts, 'cadence-team-schedule.ics');
    if (saved) onShowFeedback(t('win_exported_shifts_format', visibleCalendarShifts.length, saved));
  };

  const monthHeaders = [t('win_mon'), t('win_tue'), t('win_wed'), t('win_thu'), t('win_fri'), t('win_sat'), t('win_sun')];

  return (
    <div className="space-y-5 @xl:space-y-6">
      <div className="flex flex-col @3xl:flex-row @3xl:items-start @3xl:justify-between gap-3 @xl:gap-4">
        <div className="min-w-0">
          <h1 className="text-xl @xl:text-2xl font-bold text-slate-900 dark:text-slate-100">{t('schedule_fairness_title')}</h1>
          <p className="text-xs @xl:text-sm text-slate-500 dark:text-slate-400 mt-1">{t('schedule_fairness_subtitle')}</p>
        </div>
        <div className="flex flex-wrap items-center gap-2 shrink-0">
          <button type="button" onClick={onOpenSubmitAvailability} className="c-btn c-btn-p px-3"><CalendarPlus className="w-3.5 h-3.5 shrink-0" /><span>{t('btn_submit_availability')}</span></button>
          <button type="button" onClick={() => onNavigate(CadenceTab.MY_SCHEDULE)} className="c-btn c-btn-s px-3"><Calendar className="w-3.5 h-3.5 text-slate-600 dark:text-slate-300 shrink-0" /><span>{t('nav_my_schedule')}</span></button>
          <button type="button" onClick={handleExportTeamIcs} className="c-btn c-btn-s px-3"><Download className="w-3.5 h-3.5 text-slate-600 dark:text-slate-300 shrink-0" /><span>{t('btn_export_ics')}</span></button>
        </div>
      </div>

      {isManager && (
        <SurfaceCard className="space-y-3">
          <div className="text-xs font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">{t('win_manager_fairness_automation')}</div>
          <div className="flex flex-wrap items-center gap-2.5">
            <button type="button" disabled={busyAction !== null} onClick={() => runAction('generate', async () => { const res = await onGenerateWeeklySchedule(addDaysIso(getMondayIso(), 7)); onShowFeedback(res.assigned === 0 && res.open === 0 ? t('vm_banner_week_populated') : t('vm_banner_week_generated', res.assigned, res.open, 0)); })} className="c-btn px-3.5 py-2 bg-slate-900 hover:bg-slate-800 text-white dark:bg-slate-100 dark:hover:bg-white dark:text-slate-900"><Sparkles className="w-3.5 h-3.5 shrink-0" /><span>{busyAction === 'generate' ? t('win_generating') : t('btn_generate_week')}</span></button>
            <button type="button" disabled={busyAction !== null} onClick={() => runAction('arrange', async () => { const c = await onCommitFairnessPlan(); onShowFeedback(c === 0 ? t('vm_banner_no_overlaps') : t('vm_banner_overlaps_arranged', c)); })} className="c-btn px-3.5 py-2 bg-amber-600 hover:bg-amber-700 text-white"><Sparkles className="w-3.5 h-3.5 shrink-0" /><span>{busyAction === 'arrange' ? t('win_arranging') : t('btn_arrange_overlaps_count', conflictCount)}</span></button>
            <button type="button" disabled={busyAction !== null} onClick={() => runAction('open', async () => { const c = await onCommitOpenShiftPlan(); onShowFeedback(c === 0 ? t('vm_banner_no_open_eligible') : t('vm_banner_open_assigned', c)); })} className="c-btn px-3.5 py-2 bg-violet-600 hover:bg-violet-700 text-white"><UserCheck className="w-3.5 h-3.5 shrink-0" /><span>{busyAction === 'open' ? t('win_assigning') : t('btn_assign_open_count', openCount)}</span></button>
            <button type="button" onClick={() => onOpenAddShift(todayIso)} className="c-btn c-btn-s"><Plus className="w-3.5 h-3.5 shrink-0" /><span>{t('btn_add_shift')}</span></button>
            <button type="button" onClick={onOpenWeekSlots} className="c-btn c-btn-s"><Settings2 className="w-3.5 h-3.5 shrink-0" /><span>{t('btn_week_slots')}</span></button>
          </div>
        </SurfaceCard>
      )}

      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="inline-flex items-center gap-1 max-w-full overflow-x-auto cadence-scroll bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-lg p-1">
          {[['calendar', t('subtab_calendar')], ['table', t('subtab_shift_table')], ['submissions', t('filter_count_format', t('subtab_submissions'), activeSubmissions.length)]].map(([k, lbl]) => (
            <button key={k} type="button" onClick={() => setSubTab(k)} className={`px-3.5 py-1.5 rounded-md text-xs font-semibold cursor-pointer transition-colors whitespace-nowrap shrink-0 ${subTab === k ? 'bg-blue-600 text-white' : 'text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800'}`}>{lbl}</button>
          ))}
        </div>
        {subTab === 'calendar' && (
          <div className="flex flex-wrap items-center gap-2">
            <label className="inline-flex items-center gap-2 px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 text-xs font-semibold text-slate-700 dark:text-slate-200 cursor-pointer whitespace-nowrap">
              <input type="checkbox" checked={myShiftsOnly} onChange={(e) => setMyShiftsOnly(e.target.checked)} className="w-3.5 h-3.5 accent-blue-600 cursor-pointer" /><span>{t('win_my_shifts_only')}</span>
            </label>
            <div className="inline-flex items-center bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-lg p-0.5">
              {[['week', t('week_label')], ['month', t('month_label')]].map(([m, lbl]) => (
                <button key={m} type="button" onClick={() => setCalendarMode(m)} className={`px-2.5 py-1 rounded-md text-xs font-semibold cursor-pointer whitespace-nowrap ${calendarMode === m ? 'bg-slate-900 text-white dark:bg-slate-100 dark:text-slate-900' : 'text-slate-600 dark:text-slate-300'}`}>{lbl}</button>
              ))}
            </div>
            <div className="inline-flex items-center gap-1 bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-lg p-0.5">
              <button type="button" onClick={() => setAnchorDate((p) => (calendarMode === 'week' ? addDaysIso(p, -7) : addMonthsIso(p, -1)))} aria-label={t('cd_previous_period')} className="p-1.5 rounded-md hover:bg-slate-100 dark:hover:bg-slate-800 text-slate-700 dark:text-slate-300 cursor-pointer"><ChevronLeft className="w-4 h-4" /></button>
              <button type="button" onClick={() => setAnchorDate(getMondayIso())} className="px-2.5 py-1 rounded-md hover:bg-slate-100 dark:hover:bg-slate-800 text-xs font-semibold text-slate-800 dark:text-slate-200 cursor-pointer whitespace-nowrap">{t('today_label')}</button>
              <button type="button" onClick={() => setAnchorDate((p) => (calendarMode === 'week' ? addDaysIso(p, 7) : addMonthsIso(p, 1)))} aria-label={t('cd_next_period')} className="p-1.5 rounded-md hover:bg-slate-100 dark:hover:bg-slate-800 text-slate-700 dark:text-slate-300 cursor-pointer"><ChevronRight className="w-4 h-4" /></button>
            </div>
          </div>
        )}
      </div>

      {subTab === 'calendar' && calendarMode === 'week' && (
        <div className="grid grid-cols-1 @lg:grid-cols-2 @3xl:grid-cols-3 @5xl:grid-cols-7 gap-3">
          {weekDays.map((dayIso) => {
            const dayShifts = visibleCalendarShifts.filter((s) => s.date === dayIso);
            const dt = new Date(`${dayIso}T12:00:00`);
            const weekday = new Intl.DateTimeFormat(bcp47Tag || undefined, { weekday: 'short' }).format(dt);
            const dateShort = new Intl.DateTimeFormat(bcp47Tag || undefined, { month: 'short', day: 'numeric' }).format(dt);
            const isToday = dayIso === todayIso;
            return (
              <div key={dayIso} className={`bg-white dark:bg-slate-900 border rounded-xl p-3 flex flex-col gap-2.5 min-w-0 min-h-36 @5xl:min-h-48 ${isToday ? 'border-blue-400 dark:border-blue-500 ring-1 ring-blue-100 dark:ring-blue-900/60' : 'border-slate-200 dark:border-slate-800'}`}>
                <div className="flex items-center justify-between border-b border-slate-100 dark:border-slate-800 pb-2">
                  <div>
                    <div className={`text-xs font-bold ${isToday ? 'text-blue-700 dark:text-blue-400' : 'text-slate-900 dark:text-slate-100'}`}>{weekday}</div>
                    <div className="text-[11px] font-mono-tabular text-slate-500 dark:text-slate-400">{dateShort}</div>
                  </div>
                  {isManager && <button type="button" onClick={() => onOpenAddShift(dayIso)} aria-label={`${t('btn_add_shift')} ${dayIso}`} className="p-1 rounded-md text-slate-400 dark:text-slate-500 hover:text-blue-600 dark:hover:text-blue-400 hover:bg-blue-50 dark:hover:bg-blue-950/60 cursor-pointer"><Plus className="w-3.5 h-3.5" /></button>}
                </div>
                {!dayShifts.length ? <div className="text-[11px] text-slate-400 dark:text-slate-500 py-4 text-center">{t('win_no_shifts')}</div> : (
                  <div className="space-y-2">
                    {dayShifts.map((s) => (
                      <button key={s.id} type="button" onClick={() => onInspectShift(s)} className="w-full text-left p-2 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800/70 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer space-y-1">
                        <div className="text-xs font-semibold text-slate-900 dark:text-slate-100 truncate">{s.title}</div>
                        <div className="text-[11px] font-mono-tabular text-slate-600 dark:text-slate-300">{s.startTime}–{s.endTime}</div>
                        <div className="text-[11px] text-slate-600 dark:text-slate-400 truncate">{s.assignedName.trim() || t('win_open_slot')}</div>
                        <ShiftStatusChip status={s.status} />
                      </button>
                    ))}
                  </div>
                )}
              </div>
            );
          })}
        </div>
      )}

      {subTab === 'calendar' && calendarMode === 'month' && (
        <div className="bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-xl overflow-x-auto cadence-scroll">
          <div className="min-w-[680px]">
            <div className="grid grid-cols-7 border-b border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-slate-800/70 text-[11px] font-bold uppercase text-slate-500 dark:text-slate-400">
              {monthHeaders.map((d, idx) => <div key={idx} className="px-2.5 @3xl:px-3 py-2">{d}</div>)}
            </div>
            <div className="grid grid-cols-7 divide-x divide-y divide-slate-200 dark:divide-slate-800">
              {monthGridDays.map(({ iso, inCurrentMonth }) => {
                const dayShifts = visibleCalendarShifts.filter((s) => s.date === iso);
                const isToday = iso === todayIso;
                return (
                  <div key={iso} className={`min-h-24 @5xl:min-h-28 p-1.5 @3xl:p-2 space-y-1.5 min-w-0 ${inCurrentMonth ? 'bg-white dark:bg-slate-900' : 'bg-slate-50/70 dark:bg-slate-950/60'}`}>
                    <div className="flex items-center justify-between">
                      <span className={`text-xs font-mono-tabular font-semibold px-1.5 py-0.5 rounded ${isToday ? 'bg-blue-600 text-white' : inCurrentMonth ? 'text-slate-900 dark:text-slate-100' : 'text-slate-400 dark:text-slate-500'}`}>{iso.split('-')[2]}</span>
                      {isManager && <button type="button" onClick={() => onOpenAddShift(iso)} aria-label={`${t('btn_add_shift')} ${iso}`} className="text-slate-400 dark:text-slate-500 hover:text-blue-600 dark:hover:text-blue-400 cursor-pointer"><Plus className="w-3 h-3" /></button>}
                    </div>
                    <div className="space-y-1">
                      {dayShifts.slice(0, 3).map((s) => (
                        <button key={s.id} type="button" onClick={() => onInspectShift(s)} className="w-full text-left px-1.5 py-1 rounded bg-slate-100 dark:bg-slate-800 hover:bg-blue-50 dark:hover:bg-blue-950/60 text-[11px] text-slate-800 dark:text-slate-200 truncate cursor-pointer block">
                          <span className="font-mono-tabular font-semibold">{s.startTime}</span> {s.assignedName.trim() || t('win_open_short')}
                        </button>
                      ))}
                      {dayShifts.length > 3 && <div className="text-[10px] font-semibold text-slate-500 dark:text-slate-400 px-1">{t('win_more_format', dayShifts.length - 3)}</div>}
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      )}

      {subTab === 'table' && (
        <div className="space-y-4">
          <div className="flex flex-col @2xl:flex-row @2xl:items-center @2xl:justify-between gap-3">
            <div className="inline-flex items-center gap-1 max-w-full overflow-x-auto cadence-scroll bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-lg p-1">
              {[['all', t('filter_all')], ['mine', t('filter_mine')], ['open', t('filter_count_format', t('filter_open'), openCount)], ['overlaps', t('filter_count_format', t('filter_overlaps'), conflictCount)], ['completed', t('status_completed')]].map(([k, lbl]) => (
                <button key={k} type="button" onClick={() => setTableFilter(k)} className={`px-3 py-1.5 rounded-md text-xs font-semibold cursor-pointer whitespace-nowrap shrink-0 ${tableFilter === k ? 'bg-blue-600 text-white' : 'text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800'}`}>{lbl}</button>
              ))}
            </div>
            <div className="relative w-full @2xl:w-64 shrink-0">
              <Search className="w-4 h-4 text-slate-400 dark:text-slate-500 absolute left-3 top-1/2 -translate-y-1/2" />
              <input type="text" value={searchQuery} onChange={(e) => setSearchQuery(e.target.value)} placeholder={t('search_team_shifts_label')} className="c-in pl-9 text-xs" />
            </div>
          </div>
          {!tableShifts.length ? <EmptyStatePanel icon={<Calendar className="w-5 h-5" />} title={t('empty_shifts_filter_title')} subtitle={t('empty_shifts_filter_subtitle')} /> : (
            <div className="bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-xl overflow-x-auto cadence-scroll">
              <table className="w-full min-w-[620px] text-left border-collapse">
                <thead>
                  <tr className="border-b border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-slate-800/70 text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
                    <th className="py-3 px-4">{t('win_table_shift')}</th><th className="py-3 px-4">{t('win_table_date_window')}</th><th className="py-3 px-4">{t('win_table_assignee')}</th><th className="py-3 px-4">{t('win_table_status')}</th><th className="py-3 px-4 text-right">{t('win_table_action')}</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-100 dark:divide-slate-800 text-xs">
                  {tableShifts.map((s) => {
                    const canClaim = s.status !== ShiftStatus.COMPLETED && (s.status === ShiftStatus.OPEN || s.assignedUid === data.profile.uid);
                    return (
                      <tr key={s.id} onClick={() => onInspectShift(s)} className="hover:bg-slate-50 dark:hover:bg-slate-800/50 cursor-pointer">
                        <td className="py-3 px-4"><div className="font-semibold text-slate-900 dark:text-slate-100">{s.title}</div><div className="text-[11px] text-slate-500 dark:text-slate-400">{s.department}</div></td>
                        <td className="py-3 px-4 font-mono-tabular text-slate-700 dark:text-slate-300 whitespace-nowrap">{s.date} · {s.startTime}–{s.endTime} ({formatHours(s.durationHours)}h)</td>
                        <td className="py-3 px-4 text-slate-800 dark:text-slate-200">{s.assignedName.trim() || t('open_unassigned')}</td>
                        <td className="py-3 px-4"><ShiftStatusChip status={s.status} /></td>
                        <td className="py-3 px-4 text-right whitespace-nowrap" onClick={(e) => e.stopPropagation()}>
                          {canClaim ? <button type="button" onClick={() => onRequestChangeForShift(s)} className="text-xs font-semibold text-blue-600 dark:text-blue-400 hover:underline cursor-pointer whitespace-nowrap">{s.status === ShiftStatus.OPEN ? t('win_claim') : t('btn_request_change')}</button> : <button type="button" onClick={() => onInspectShift(s)} className="text-xs font-semibold text-slate-600 dark:text-slate-300 hover:underline cursor-pointer whitespace-nowrap">{t('win_inspect')}</button>}
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            </div>
          )}
        </div>
      )}

      {subTab === 'submissions' && (
        <div className="space-y-3">
          {!activeSubmissions.length ? (
            <EmptyStatePanel icon={<CalendarPlus className="w-5 h-5" />} title={t('empty_submissions_title')} subtitle={t('empty_submissions_subtitle')} action={<button type="button" onClick={onOpenSubmitAvailability} className="c-btn c-btn-p px-3.5">{t('btn_submit_availability')}</button>} />
          ) : (
            <div className="grid grid-cols-1 @2xl:grid-cols-2 @6xl:grid-cols-3 gap-3">
              {activeSubmissions.map((sub) => (
                <SurfaceCard key={sub.id} className="space-y-2.5">
                  <div className="flex items-start justify-between gap-2">
                    <div className="min-w-0">
                      <div className="text-xs font-bold text-slate-900 dark:text-slate-100 truncate">{sub.staffName} · {sub.shiftTitle}</div>
                      <div className="text-xs text-slate-500 dark:text-slate-400 font-mono-tabular mt-0.5">{sub.date} · {sub.startTime}–{sub.endTime} · {sub.department}</div>
                    </div>
                    <SubmissionStatusChip status={sub.status} />
                  </div>
                  {sub.notes && <p className="text-xs text-slate-600 dark:text-slate-300">{sub.notes}</p>}
                  {sub.status === SubmissionStatus.SUBMITTED && (sub.staffUid === data.profile.uid || isManager) && (
                    <div className="pt-1 flex justify-end">
                      <button type="button" onClick={async () => { await onWithdrawSubmission(sub.id); onShowFeedback(t('vm_banner_availability_withdrawn')); }} className="inline-flex items-center gap-1 text-xs font-semibold text-rose-700 dark:text-rose-400 hover:underline cursor-pointer whitespace-nowrap"><Trash2 className="w-3.5 h-3.5 shrink-0" /><span>{t('btn_withdraw_submission')}</span></button>
                    </div>
                  )}
                </SurfaceCard>
              ))}
            </div>
          )}
        </div>
      )}

      <StaffHoursBalanceChart staffDirectory={data.staffDirectory} shifts={data.shifts} rustRows={data.rustInsights?.staffChart} />
    </div>
  );
}

export function ShiftReportsScreen({ data, prelinkedShift, openLogModalInitially, onConsumedInitialModal, onSubmitReport, onVerifyOrFlag, onShowFeedback }) {
  const { t } = useI18n();
  const isManager = data.profile.role === UserRole.MANAGER;
  const [filter, setFilter] = useState('all');
  const [modalOpen, setModalOpen] = useState(false);
  const myLinkableShifts = useMemo(() => data.shifts.filter((s) => s.assignedUid === data.profile.uid), [data.shifts, data.profile.uid]);

  const [linkedShiftId, setLinkedShiftId] = useState('');
  const [title, setTitle] = useState(() => t('default_shift_morning'));
  const [department, setDepartment] = useState(data.profile.department);
  const [date, setDate] = useState(formatIsoDate(new Date()));
  const [startTime, setStartTime] = useState('09:00');
  const [endTime, setEndTime] = useState('17:00');
  const [breakMinutes, setBreakMinutes] = useState('30');
  const [handoffNotes, setHandoffNotes] = useState('');
  const [saving, setSaving] = useState(false);
  const [errorMsg, setErrorMsg] = useState(null);

  useEffect(() => {
    if (!openLogModalInitially) return;
    if (prelinkedShift) {
      setLinkedShiftId(prelinkedShift.id);
      setTitle(prelinkedShift.title);
      setDepartment(prelinkedShift.department);
      setDate(prelinkedShift.date);
      setStartTime(prelinkedShift.startTime);
      setEndTime(prelinkedShift.endTime);
    } else {
      setLinkedShiftId('');
      setTitle(t('default_shift_morning'));
      setDepartment(data.profile.department);
      setDate(formatIsoDate(new Date()));
      setStartTime('09:00');
      setEndTime('17:00');
    }
    setBreakMinutes('30');
    setHandoffNotes('');
    setErrorMsg(null);
    setModalOpen(true);
    onConsumedInitialModal();
  }, [openLogModalInitially, prelinkedShift, data.profile.department, onConsumedInitialModal, t]);

  const handleLinkShiftChange = (id) => {
    setLinkedShiftId(id);
    const f = myLinkableShifts.find((s) => s.id === id);
    if (f) { setTitle(f.title); setDepartment(f.department); setDate(f.date); setStartTime(f.startTime); setEndTime(f.endTime); }
  };

  const parsedBreak = Math.min(180, Math.max(0, Number.parseInt(breakMinutes, 10) || 0));
  const computedHours = useMemo(() => (TIME_PATTERN.test(startTime) && TIME_PATTERN.test(endTime) ? computeShiftHours(startTime, endTime, parsedBreak) : 0), [startTime, endTime, parsedBreak]);
  const filteredReports = useMemo(() => (filter === 'all' ? data.shiftReports : data.shiftReports.filter((r) => r.status === filter)), [data.shiftReports, filter]);

  const handleSubmit = async (e) => {
    e.preventDefault();
    if (!DATE_PATTERN.test(date) || !TIME_PATTERN.test(startTime) || !TIME_PATTERN.test(endTime)) return setErrorMsg(t('win_err_report_datetime'));
    if (!title.trim()) return setErrorMsg(t('win_err_enter_shift_title'));
    setSaving(true);
    setErrorMsg(null);
    try {
      await onSubmitReport({ shiftId: linkedShiftId, shiftTitle: title.trim(), department: department.trim() || t('default_dept_operations'), date, actualStartTime: startTime, actualEndTime: endTime, breakMinutes: parsedBreak, handoffNotes: handoffNotes.trim() });
      setModalOpen(false);
      onShowFeedback(t('vm_banner_report_submitted'));
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  const handleExportCsv = async () => {
    const saved = await tryInvoke('save_reports_csv_cmd', { reports: filteredReports, defaultFilename: 'cadence-shift-reports.csv' });
    if (typeof saved === 'string') return onShowFeedback(t('win_saved_csv_format', saved));
    if (saved === null) {
      const csv = ['Date,Staff,Department,Shift,Start,End,BreakMin,WorkedHours,Status', ...filteredReports.map((r) => [escapeCsvCell(r.date), escapeCsvCell(r.staffName), escapeCsvCell(r.department), escapeCsvCell(r.shiftTitle), escapeCsvCell(r.actualStartTime), escapeCsvCell(r.actualEndTime), escapeCsvCell(r.breakMinutes), escapeCsvCell(r.workedHours.toFixed(2)), escapeCsvCell(r.status)].join(','))].join('\n');
      triggerBlobDownload(csv, 'text/csv;charset=utf-8', 'cadence-shift-reports.csv');
      onShowFeedback(t('win_exported_csv_notice'));
    }
  };

  return (
    <div className="space-y-5 @xl:space-y-6">
      <div className="flex flex-col @3xl:flex-row @3xl:items-start @3xl:justify-between gap-3 @xl:gap-4">
        <div className="min-w-0">
          <h1 className="text-xl @xl:text-2xl font-bold text-slate-900 dark:text-slate-100">{t('shift_reports_title')}</h1>
          <p className="text-xs @xl:text-sm text-slate-500 dark:text-slate-400 mt-1">{t('shift_reports_subtitle')}</p>
        </div>
        <div className="flex flex-wrap items-center gap-2 shrink-0">
          {filteredReports.length > 0 && <button type="button" onClick={handleExportCsv} className="c-btn c-btn-s"><Download className="w-4 h-4 text-slate-600 dark:text-slate-300 shrink-0" /><span>{t('win_export_csv')}</span></button>}
          <button type="button" onClick={() => { setLinkedShiftId(''); setTitle(t('default_shift_morning')); setDepartment(data.profile.department); setDate(formatIsoDate(new Date())); setStartTime('09:00'); setEndTime('17:00'); setBreakMinutes('30'); setHandoffNotes(''); setErrorMsg(null); setModalOpen(true); }} className="c-btn c-btn-p"><Plus className="w-4 h-4 shrink-0" /><span>{t('btn_log_report_short')}</span></button>
        </div>
      </div>

      <div className="inline-flex items-center gap-1 max-w-full overflow-x-auto cadence-scroll bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-lg p-1">
        {[['all', t('win_all_count_format', data.shiftReports.length)], [ShiftReportStatus.SUBMITTED, t('report_status_submitted')], [ShiftReportStatus.VERIFIED, t('report_status_verified')], [ShiftReportStatus.FLAGGED, t('report_status_flagged')]].map(([k, lbl]) => (
          <button key={k} type="button" onClick={() => setFilter(k)} className={`px-3 py-1.5 rounded-md text-xs font-semibold cursor-pointer whitespace-nowrap shrink-0 ${filter === k ? 'bg-blue-600 text-white' : 'text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800'}`}>{lbl}</button>
        ))}
      </div>

      {!filteredReports.length ? <EmptyStatePanel icon={<ClipboardCheck className="w-5 h-5" />} title={t('empty_reports_title')} subtitle={t('empty_reports_subtitle')} /> : (
        <div className="grid grid-cols-1 @2xl:grid-cols-2 @6xl:grid-cols-3 gap-4">
          {filteredReports.map((rep) => (
            <SurfaceCard key={rep.id} className="space-y-3">
              <div className="flex items-start justify-between gap-3">
                <div className="min-w-0">
                  <h3 className="text-sm font-bold text-slate-900 dark:text-slate-100 truncate">{rep.shiftTitle}</h3>
                  <div className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">{rep.staffName} · {rep.department}</div>
                </div>
                <ReportStatusChip status={rep.status} />
              </div>
              <div className="grid grid-cols-3 gap-2 p-2.5 rounded-lg bg-slate-50 dark:bg-slate-800/70 border border-slate-200 dark:border-slate-700 text-xs">
                <div><div className="text-[11px] text-slate-500 dark:text-slate-400">{t('win_date_col')}</div><div className="font-mono-tabular font-semibold text-slate-900 dark:text-slate-100">{rep.date}</div></div>
                <div><div className="text-[11px] text-slate-500 dark:text-slate-400">{t('win_clock_col')}</div><div className="font-mono-tabular font-semibold text-slate-900 dark:text-slate-100">{rep.actualStartTime}–{rep.actualEndTime}</div></div>
                <div><div className="text-[11px] text-slate-500 dark:text-slate-400">{t('win_net_worked_col')}</div><div className="font-mono-tabular font-semibold text-emerald-700 dark:text-emerald-400">{formatHours(rep.workedHours)}h ({t('win_break_short_format', rep.breakMinutes)})</div></div>
              </div>
              {rep.handoffNotes && <p className="text-xs text-slate-600 dark:text-slate-300 leading-relaxed">{rep.handoffNotes}</p>}
              {isManager && rep.status === ShiftReportStatus.SUBMITTED && (
                <div className="flex items-center gap-2 pt-2 border-t border-slate-100 dark:border-slate-800">
                  <button type="button" onClick={async () => { await onVerifyOrFlag(rep, ShiftReportStatus.VERIFIED); onShowFeedback(t('vm_banner_report_verified', rep.staffName, formatHours(rep.workedHours))); }} className="c-btn c-btn-ok"><CheckCircle2 className="w-3.5 h-3.5 shrink-0" /><span>{t('btn_verify_hours_format', formatHours(rep.workedHours))}</span></button>
                  <button type="button" onClick={async () => { await onVerifyOrFlag(rep, ShiftReportStatus.FLAGGED); onShowFeedback(t('vm_banner_report_flagged', rep.staffName)); }} className="c-btn c-btn-d"><Flag className="w-3.5 h-3.5 shrink-0" /><span>{t('btn_flag')}</span></button>
                </div>
              )}
            </SurfaceCard>
          ))}
        </div>
      )}

      <ModalShell open={modalOpen} onClose={() => setModalOpen(false)} title={t('dialog_log_report')} subtitle={t('shift_reports_subtitle')} footer={<><button type="button" onClick={() => setModalOpen(false)} className="c-btn c-btn-s">{t('cancel')}</button><button type="submit" form="log-shift-report-form" disabled={saving} className="c-btn c-btn-p">{saving ? t('win_submitting') : t('submit_report')}</button></>}>
        <form id="log-shift-report-form" onSubmit={handleSubmit} className="space-y-3.5">
          {errorMsg && <div className="c-err">{errorMsg}</div>}
          {myLinkableShifts.length > 0 && (
            <div>
              <label className="c-lbl">{t('link_scheduled_shift_optional')}</label>
              <select value={linkedShiftId} onChange={(e) => handleLinkShiftChange(e.target.value)} className="c-in">
                <option value="">{t('custom_unlinked_shift')}</option>
                {myLinkableShifts.map((s) => <option key={s.id} value={s.id}>{s.date} · {s.title} ({s.startTime}–{s.endTime})</option>)}
              </select>
            </div>
          )}
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div><label className="c-lbl">{t('shift_title_label')}</label><input type="text" value={title} onChange={(e) => setTitle(e.target.value)} maxLength={120} required className="c-in" /></div>
            <div><label className="c-lbl">{t('department_label')}</label><input type="text" value={department} onChange={(e) => setDepartment(e.target.value)} maxLength={60} required className="c-in" /></div>
          </div>
          <div className="grid grid-cols-1 sm:grid-cols-4 gap-3">
            <div><label className="c-lbl">{t('date_label')}</label><input type="date" value={date} onChange={(e) => setDate(e.target.value)} required className="c-in font-mono-tabular" /></div>
            <div><label className="c-lbl">{t('clock_in_hhmm')}</label><input type="time" value={startTime} onChange={(e) => setStartTime(e.target.value)} required className="c-in font-mono-tabular" /></div>
            <div><label className="c-lbl">{t('clock_out_hhmm')}</label><input type="time" value={endTime} onChange={(e) => setEndTime(e.target.value)} required className="c-in font-mono-tabular" /></div>
            <div><label className="c-lbl">{t('break_minutes_range')}</label><input type="number" min={0} max={180} value={breakMinutes} onChange={(e) => setBreakMinutes(e.target.value)} className="c-in font-mono-tabular" /></div>
          </div>
          <div className="p-3 rounded-lg bg-emerald-50 dark:bg-emerald-950/50 border border-emerald-200 dark:border-emerald-800/80 flex items-center justify-between text-xs">
            <span className="font-semibold text-emerald-900 dark:text-emerald-200">{t('computed_net_hours_format', formatHours(computedHours))}</span>
            <span className="font-mono-tabular font-bold text-emerald-700 dark:text-emerald-300 text-sm">{formatHours(computedHours)}h</span>
          </div>
          <div><label className="c-lbl">{t('handoff_notes_label')}</label><textarea value={handoffNotes} onChange={(e) => setHandoffNotes(e.target.value)} maxLength={600} rows={3} placeholder={t('win_handoff_placeholder')} className="c-in" /></div>
        </form>
      </ModalShell>
    </div>
  );
}
