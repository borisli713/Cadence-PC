import { useMemo, useState } from 'react';
import {
  AlertCircle,
  Bell,
  Calendar,
  CalendarCheck,
  CalendarOff,
  CheckCircle2,
  ClipboardCheck,
  Download,
  History,
  LayoutDashboard,
  LogOut,
  Menu,
  PanelLeftClose,
  PanelLeftOpen,
  Settings,
  Sparkles,
  Users,
  X,
} from 'lucide-react';
import {
  ApprovalStatus,
  CadenceTab,
  ShiftStatus,
  UserRole,
} from './constants';
import { formatIsoDate } from './utils';
import { useCadenceWorkspace } from './useWorkspace';
import { useI18n } from './i18nStore';
import { AuthScreen, GitHubLink, LoadingScreen, StatusChip, SupportLink, ThemeSelector } from './ui';
import { SeasonalBrandIcon, SeasonalLights, SeasonalSidebarNote } from './seasonal';
import {
  AddShiftDialog,
  AppUpdateDialog,
  EditShiftDialog,
  ProfileSettingsDialog,
  RequestChangeDialog,
  ShiftDetailDialog,
  SubmitAvailabilityDialog,
  WeekSlotsDialog,
} from './dialogs';
import {
  MyScheduleScreen,
  OverviewScreen,
  ScheduleFairnessScreen,
  ShiftReportsScreen,
} from './screensA';
import {
  ManagerApprovalsScreen,
  NotificationsScreen,
  ShiftHistoryScreen,
  TeamHoursScreen,
  TimeOffRequestsScreen,
} from './screensB';

export function App() {
  const {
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
    actions,
  } = useCadenceWorkspace();
  const { t } = useI18n();

  const [activeTab, setActiveTab] = useState(CadenceTab.OVERVIEW);
  const [mobileNavOpen, setMobileNavOpen] = useState(false);
  const [sidebarCollapsed, setSidebarCollapsed] = useState(() => {
    try { return localStorage.getItem('cadence_sidebar_collapsed') === 'true'; } catch { return false; }
  });

  const toggleSidebarCollapsed = () => setSidebarCollapsed((prev) => {
    const next = !prev;
    try { localStorage.setItem('cadence_sidebar_collapsed', String(next)); } catch { /* ignore */ }
    return next;
  });

  const [settingsOpen, setSettingsOpen] = useState(false);
  const [inspectedShift, setInspectedShift] = useState(null);
  const [editingShift, setEditingShift] = useState(null);
  const [addShiftDefaultDate, setAddShiftDefaultDate] = useState(null);
  const [changeReqShift, setChangeReqShift] = useState(null);
  const [changeReqOpen, setChangeReqOpen] = useState(false);
  const [availabilityOpen, setAvailabilityOpen] = useState(false);
  const [weekSlotsOpen, setWeekSlotsOpen] = useState(false);
  const [prelinkedReportShift, setPrelinkedReportShift] = useState(null);
  const [openReportModalOnNav, setOpenReportModalOnNav] = useState(false);

  const navItems = useMemo(() => {
    const pendingChanges = data?.scheduleChanges.filter((c) => c.status === ApprovalStatus.PENDING).length ?? 0;
    const pendingTimeOff = data?.timeOffRequests.filter((r) => r.status === ApprovalStatus.PENDING).length ?? 0;
    const unreadNotifs = data?.notifications.filter((n) => !n.isRead).length ?? 0;
    const overlaps = data?.shifts.filter((s) => s.status === ShiftStatus.CONFLICT || s.candidateUids.length > 1).length ?? 0;

    return [
      { id: CadenceTab.OVERVIEW, label: t('nav_overview'), icon: <LayoutDashboard className="w-4 h-4" /> },
      { id: CadenceTab.MY_SCHEDULE, label: t('nav_my_schedule'), icon: <CalendarCheck className="w-4 h-4" /> },
      { id: CadenceTab.SCHEDULE, label: t('nav_schedule'), icon: <Sparkles className="w-4 h-4" />, badge: overlaps || undefined },
      { id: CadenceTab.REPORTS, label: t('nav_reports'), icon: <ClipboardCheck className="w-4 h-4" /> },
      { id: CadenceTab.APPROVALS, label: t('nav_approvals'), icon: <CheckCircle2 className="w-4 h-4" />, badge: pendingChanges || undefined },
      { id: CadenceTab.HISTORY, label: t('nav_history'), icon: <History className="w-4 h-4" /> },
      { id: CadenceTab.TEAM, label: t('nav_team'), icon: <Users className="w-4 h-4" /> },
      { id: CadenceTab.TIME_OFF, label: t('nav_timeoff'), icon: <CalendarOff className="w-4 h-4" />, badge: pendingTimeOff || undefined },
      { id: CadenceTab.NOTIFICATIONS, label: t('nav_alerts'), icon: <Bell className="w-4 h-4" />, badge: unreadNotifs || undefined },
    ];
  }, [data, t]);

  if (!authReady) return <LoadingScreen stage="initializing" appVersion={appVersion} />;
  if (!authUser || !authUser.emailVerified) return <AuthScreen pendingUser={authUser} onVerifiedSuccess={refreshVerifiedUser} />;
  if (profileState.status === 'loading' || !data) return <LoadingScreen stage="syncing" appVersion={appVersion} userEmail={authUser.email} />;
  if (profileState.status === 'error') {
    return (
      <div className="min-h-screen bg-slate-50 dark:bg-slate-950 flex items-center justify-center p-6">
        <div className="max-w-md w-full bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-xl p-6 space-y-4">
          <div className="flex items-start gap-3">
            <AlertCircle className="w-5 h-5 text-rose-600 dark:text-rose-400 shrink-0 mt-0.5" />
            <div><h2 className="text-base font-bold text-slate-900 dark:text-slate-100">{t('win_profile_load_error')}</h2><p className="text-xs text-slate-600 dark:text-slate-300 mt-1">{profileState.message}</p></div>
          </div>
          <div className="flex items-center gap-2">
            <button type="button" onClick={refreshVerifiedUser} className="c-btn c-btn-p">{t('retry')}</button>
            <button type="button" onClick={() => actions.signOut()} className="c-btn c-btn-s">{t('sign_out')}</button>
          </div>
        </div>
      </div>
    );
  }

  const isManager = data.profile.role === UserRole.MANAGER;
  const openChangeRequestModal = (shift) => { setChangeReqShift(shift); setChangeReqOpen(true); };
  const openLogReport = (shift) => { setPrelinkedReportShift(shift); setOpenReportModalOnNav(true); setActiveTab(CadenceTab.REPORTS); };

  const renderSidebar = (compact, inDrawer = false) => (
    <div className="flex flex-col h-full bg-white dark:bg-slate-900 border-r border-slate-200 dark:border-slate-800 select-none">
      <div className={`${compact ? 'px-2.5 py-3.5 justify-center' : 'px-4 py-3.5 justify-between'} border-b border-slate-200 dark:border-slate-800 flex items-center gap-2 shrink-0`}>
        <div className={`flex items-center ${compact ? '' : 'gap-2.5 min-w-0'}`}>
          <SeasonalBrandIcon src="/cadence-icon.png" alt={t('app_name')} className="w-8 h-8 rounded-lg border border-slate-200 dark:border-slate-700 object-cover shrink-0" />
          {!compact && <div className="min-w-0"><div className="text-sm font-bold text-slate-900 dark:text-slate-100 truncate">{t('app_name')}</div><div className="text-[11px] font-mono-tabular text-slate-500 dark:text-slate-400">v{appVersion} · {t('win_windows')}</div></div>}
        </div>
        {inDrawer ? (
          <button type="button" onClick={() => setMobileNavOpen(false)} className="p-1.5 rounded-lg text-slate-400 dark:text-slate-400 hover:text-slate-700 dark:hover:text-slate-100 hover:bg-slate-100 dark:hover:bg-slate-800 cursor-pointer" aria-label={t('win_close_nav')}><X className="w-4 h-4" /></button>
        ) : !compact && (
          <button type="button" onClick={toggleSidebarCollapsed} title={t('win_collapse_sidebar')} aria-label={t('win_collapse_sidebar')} className="hidden lg:inline-flex p-1.5 rounded-lg text-slate-400 dark:text-slate-400 hover:text-slate-700 dark:hover:text-slate-100 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0"><PanelLeftClose className="w-4 h-4" /></button>
        )}
      </div>

      {compact && !inDrawer && (
        <div className="hidden lg:flex justify-center pt-2.5 px-2 shrink-0">
          <button type="button" onClick={toggleSidebarCollapsed} title={t('win_expand_sidebar')} aria-label={t('win_expand_sidebar')} className="p-1.5 rounded-lg text-slate-500 dark:text-slate-400 hover:text-slate-900 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"><PanelLeftOpen className="w-4 h-4" /></button>
        </div>
      )}

      <nav className="flex-1 min-h-0 overflow-y-auto cadence-scroll p-2.5 space-y-1">
        {navItems.map((item) => {
          const active = activeTab === item.id;
          return (
            <button key={item.id} type="button" title={compact ? item.label : undefined} aria-label={compact ? item.label : undefined} onClick={() => { setActiveTab(item.id); setMobileNavOpen(false); }} className={`relative w-full flex items-center ${compact ? 'justify-center px-2 py-2.5' : 'justify-between gap-2 px-3 py-2'} rounded-lg text-xs font-semibold transition-[background-color,border-color,color,transform] duration-150 ease-out active:scale-[0.985] cursor-pointer ${active ? 'bg-blue-50/90 dark:bg-blue-950/60 text-blue-700 dark:text-blue-300 border border-blue-200/90 dark:border-blue-800/80 shadow-[0_1px_2px_rgba(37,99,235,0.06)]' : 'text-slate-700 dark:text-slate-300 hover:bg-slate-100/80 dark:hover:bg-slate-800/80 hover:text-slate-900 dark:hover:text-white border border-transparent'}`}>
              <span className={`flex items-center ${compact ? 'justify-center' : 'gap-2.5 min-w-0'}`}>{item.icon}{!compact && <span className="truncate">{item.label}</span>}</span>
              {item.badge !== undefined && (compact ? <span className="absolute top-1 right-1 min-w-4 h-4 px-1 rounded-full bg-blue-600 text-white font-mono-tabular text-[10px] leading-4 text-center">{item.badge > 99 ? '99+' : item.badge}</span> : <span className={`font-mono-tabular text-[11px] px-1.5 py-0.5 rounded-md transition-colors ${active ? 'bg-blue-600 text-white' : 'bg-slate-200 dark:bg-slate-800 text-slate-700 dark:text-slate-200'}`}>{item.badge}</span>)}
            </button>
          );
        })}
      </nav>

      <div className="p-2.5 border-t border-slate-200 dark:border-slate-800 space-y-2 shrink-0">
        {updateResult?.updateAvailable && (compact ? (
          <button type="button" onClick={() => setUpdateDialogOpen(true)} title={t('win_update_badge_format', updateResult.latest.versionName)} aria-label={t('win_update_badge_format', updateResult.latest.versionName)} className="w-full flex items-center justify-center p-2 rounded-lg bg-emerald-50 dark:bg-emerald-950/60 border border-emerald-200 dark:border-emerald-800/80 text-emerald-700 dark:text-emerald-300 hover:bg-emerald-100 dark:hover:bg-emerald-900/60 cursor-pointer"><Download className="w-4 h-4" /></button>
        ) : (
          <button type="button" onClick={() => setUpdateDialogOpen(true)} className="w-full flex items-center justify-between gap-2 px-3 py-2 rounded-lg bg-emerald-50 dark:bg-emerald-950/60 border border-emerald-200 dark:border-emerald-800/80 text-emerald-800 dark:text-emerald-200 text-xs font-semibold cursor-pointer hover:bg-emerald-100 dark:hover:bg-emerald-900/60">
            <span className="flex items-center gap-1.5 truncate"><Download className="w-3.5 h-3.5 shrink-0" /><span className="truncate">{t('win_update_badge_format', updateResult.latest.versionName)}</span></span>
            <span className="whitespace-nowrap shrink-0">{t('win_view')}</span>
          </button>
        ))}

        {!compact && (
          <div className="p-2.5 rounded-lg bg-slate-50 dark:bg-slate-800/70 border border-slate-200 dark:border-slate-700">
            <div className="flex items-center justify-between gap-2">
              <div className="text-xs font-bold text-slate-900 dark:text-slate-100 truncate">{data.profile.displayName}</div>
              <StatusChip label={isManager ? t('role_manager') : t('role_staff')} tone={isManager ? 'violet' : 'neutral'} />
            </div>
            <div className="text-[11px] text-slate-500 dark:text-slate-400 truncate mt-0.5">{data.profile.department}</div>
          </div>
        )}

        <SeasonalSidebarNote compact={compact} />

        <ThemeSelector variant={compact ? 'icon' : 'compact'} className="w-full" />

        <div className={compact ? 'space-y-1.5' : 'grid grid-cols-2 gap-2'}>
          <SupportLink compact={compact} className={`w-full ${compact ? 'justify-center' : 'justify-between gap-2'}`} />
          <GitHubLink compact={compact} className={`w-full ${compact ? 'justify-center' : 'justify-between gap-2'}`} />
        </div>

        <div className={compact ? 'space-y-1.5' : 'grid grid-cols-2 gap-2'}>
          <button type="button" onClick={() => setSettingsOpen(true)} title={compact ? t('win_settings') : undefined} aria-label={t('win_settings')} className="c-btn w-full px-2.5 py-1.5 border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 hover:bg-slate-50 dark:hover:bg-slate-800 text-slate-700 dark:text-slate-200"><Settings className="w-3.5 h-3.5 shrink-0" />{!compact && <span className="truncate">{t('win_settings')}</span>}</button>
          <button type="button" onClick={() => actions.signOut()} title={compact ? t('sign_out') : undefined} aria-label={t('sign_out')} className="c-btn w-full px-2.5 py-1.5 border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 hover:bg-rose-50 dark:hover:bg-rose-950/60 hover:text-rose-700 dark:hover:text-rose-300 text-slate-700 dark:text-slate-200"><LogOut className="w-3.5 h-3.5 shrink-0" />{!compact && <span className="truncate">{t('sign_out')}</span>}</button>
        </div>
      </div>
    </div>
  );

  return (
    <div className="min-h-dvh cadence-workspace-surface flex">
      <aside className="hidden md:block lg:hidden w-[68px] shrink-0 sticky top-0 h-dvh">{renderSidebar(true)}</aside>
      <aside className={`hidden lg:block shrink-0 sticky top-0 h-dvh transition-[width] duration-200 ease-out ${sidebarCollapsed ? 'w-[68px]' : 'w-60 xl:w-64'}`}>{renderSidebar(sidebarCollapsed)}</aside>
      {mobileNavOpen && (
        <div className="fixed inset-0 z-40 md:hidden flex" onMouseDown={(e) => { if (e.target === e.currentTarget) setMobileNavOpen(false); }}>
          <div className="cadence-backdrop-in fixed inset-0 bg-slate-900/40 dark:bg-slate-950/75 backdrop-blur-[1px]" />
          <div className="cadence-drawer-enter relative z-10 w-64 max-w-[82vw] h-full">{renderSidebar(false, true)}</div>
        </div>
      )}

      <div className="flex-1 min-w-0 flex flex-col">
        <header className="md:hidden sticky top-0 z-30 bg-white/90 dark:bg-slate-900/90 backdrop-blur-md border-b border-slate-200/90 dark:border-slate-800 px-3.5 py-2.5 flex items-center justify-between gap-2.5">
          <button type="button" onClick={() => setMobileNavOpen(true)} className="p-1.5 rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0" aria-label={t('win_open_nav')}><Menu className="w-4 h-4" /></button>
          <div className="flex items-center gap-2 min-w-0">
            <Calendar className="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0" />
            <span className="text-sm font-bold text-slate-900 dark:text-slate-100 truncate">{navItems.find((i) => i.id === activeTab)?.label ?? t('app_name')}</span>
          </div>
          <div className="flex items-center gap-1.5 shrink-0">
            <ThemeSelector variant="icon" />
            <SupportLink iconOnly />
            <GitHubLink iconOnly />
            <button type="button" onClick={() => setSettingsOpen(true)} className="p-1.5 rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0" aria-label={t('win_settings')}><Settings className="w-4 h-4" /></button>
          </div>
        </header>

        <SeasonalLights className="shrink-0" />

        <main className="flex-1 min-w-0 @container w-full max-w-[1600px] mx-auto px-3.5 sm:px-5 lg:px-7 py-4 sm:py-6 space-y-5">
          {data.streamError && <div className="cadence-page-enter p-3.5 rounded-xl bg-rose-50 dark:bg-rose-950/60 border border-rose-200 dark:border-rose-800/80 text-xs text-rose-800 dark:text-rose-200 flex items-center gap-2"><AlertCircle className="w-4 h-4 shrink-0" /><span>{data.streamError}</span></div>}
          {feedbackMsg && (
            <div className="cadence-page-enter p-3.5 rounded-xl bg-emerald-50 dark:bg-emerald-950/60 border border-emerald-200 dark:border-emerald-800/80 text-xs font-medium text-emerald-900 dark:text-emerald-200 flex items-center justify-between gap-3 shadow-xs">
              <div className="flex items-center gap-2"><CheckCircle2 className="w-4 h-4 text-emerald-600 dark:text-emerald-400 shrink-0" /><span>{feedbackMsg}</span></div>
              <button type="button" onClick={() => showFeedback('')} className="text-emerald-700 dark:text-emerald-300 hover:text-emerald-950 dark:hover:text-white font-semibold cursor-pointer whitespace-nowrap shrink-0">{t('win_dismiss')}</button>
            </div>
          )}

          <div key={activeTab} className="cadence-page-enter space-y-5">
            {activeTab === CadenceTab.OVERVIEW && <OverviewScreen data={data} onNavigate={setActiveTab} onQuickLogReport={() => openLogReport(null)} onQuickRequestChange={() => openChangeRequestModal(null)} />}
            {activeTab === CadenceTab.MY_SCHEDULE && <MyScheduleScreen data={data} onNavigate={setActiveTab} onInspectShift={setInspectedShift} onRequestChange={openChangeRequestModal} onLogReportForShift={openLogReport} onShowFeedback={showFeedback} />}
            {activeTab === CadenceTab.SCHEDULE && <ScheduleFairnessScreen data={data} onNavigate={setActiveTab} onInspectShift={setInspectedShift} onOpenAddShift={setAddShiftDefaultDate} onOpenSubmitAvailability={() => setAvailabilityOpen(true)} onOpenWeekSlots={() => setWeekSlotsOpen(true)} onRequestChangeForShift={openChangeRequestModal} onCommitFairnessPlan={actions.commitFairnessPlan} onCommitOpenShiftPlan={actions.commitOpenShiftPlan} onGenerateWeeklySchedule={actions.generateWeeklySchedule} onWithdrawSubmission={actions.withdrawSubmission} onShowFeedback={showFeedback} />}
            {activeTab === CadenceTab.REPORTS && <ShiftReportsScreen data={data} prelinkedShift={prelinkedReportShift} openLogModalInitially={openReportModalOnNav} onConsumedInitialModal={() => setOpenReportModalOnNav(false)} onSubmitReport={actions.submitShiftReport} onVerifyOrFlag={actions.verifyOrFlagReport} onShowFeedback={showFeedback} />}
            {activeTab === CadenceTab.APPROVALS && <ManagerApprovalsScreen data={data} onNavigate={setActiveTab} onOpenNewRequest={() => openChangeRequestModal(null)} onDecideChange={actions.decideScheduleChange} onAcceptAllPending={actions.acceptAllPending} onShowFeedback={showFeedback} />}
            {activeTab === CadenceTab.HISTORY && <ShiftHistoryScreen data={data} />}
            {activeTab === CadenceTab.TEAM && <TeamHoursScreen data={data} onAddRosterStaff={actions.addRosterStaff} onToggleManagerRole={actions.toggleManagerRole} onSeedSampleData={actions.seedSampleData} onShowFeedback={showFeedback} />}
            {activeTab === CadenceTab.TIME_OFF && <TimeOffRequestsScreen data={data} onCreateRequest={actions.createTimeOffRequest} onWithdrawRequest={actions.withdrawTimeOffRequest} onDecideRequest={actions.decideTimeOffRequest} onShowFeedback={showFeedback} />}
            {activeTab === CadenceTab.NOTIFICATIONS && <NotificationsScreen data={data} onMarkRead={actions.markNotificationRead} onMarkAllRead={actions.markAllNotificationsRead} onSendTestAlert={actions.sendTestAlert} onShowFeedback={showFeedback} />}
          </div>
        </main>
      </div>

      <ProfileSettingsDialog open={settingsOpen} profile={data.profile} appVersion={appVersion} updateResult={updateResult} checkingUpdate={checkingUpdate} onClose={() => setSettingsOpen(false)} onSavePreferences={actions.savePreferences} onCheckForUpdates={async () => { const res = await runUpdateCheck(false); if (res?.updateAvailable) { setSettingsOpen(false); setUpdateDialogOpen(true); } else showFeedback(t('win_up_to_date_banner', appVersion)); }} onOpenUpdateDialog={() => setUpdateDialogOpen(true)} onSignOut={actions.signOut} />
      <AppUpdateDialog open={updateDialogOpen} updateResult={updateResult} onClose={() => setUpdateDialogOpen(false)} />
      <ShiftDetailDialog shift={inspectedShift} isManager={isManager} currentUid={data.profile.uid} onClose={() => setInspectedShift(null)} onRequestChange={openChangeRequestModal} onEditShift={setEditingShift} onDeleteShift={actions.deleteShift} />
      <AddShiftDialog open={addShiftDefaultDate !== null} defaultDate={addShiftDefaultDate ?? formatIsoDate(new Date())} staffDirectory={data.staffDirectory} onClose={() => setAddShiftDefaultDate(null)} onCreate={actions.createShift} />
      <EditShiftDialog shift={editingShift} staffDirectory={data.staffDirectory} onClose={() => setEditingShift(null)} onSave={actions.updateShift} />
      <RequestChangeDialog open={changeReqOpen} preselectedShift={changeReqShift} shifts={data.shifts} staffDirectory={data.staffDirectory} currentUid={data.profile.uid} currentUserName={data.profile.displayName} isManager={isManager} onClose={() => setChangeReqOpen(false)} onSubmit={actions.submitScheduleChange} />
      <SubmitAvailabilityDialog open={availabilityOpen} defaultDepartment={data.profile.department} onClose={() => setAvailabilityOpen(false)} onSubmitBatch={actions.submitAvailabilityBatch} />
      <WeekSlotsDialog open={weekSlotsOpen} slots={weekSlots} onClose={() => setWeekSlotsOpen(false)} onSaveSlots={saveWeekSlots} />
    </div>
  );
}

export default App;
