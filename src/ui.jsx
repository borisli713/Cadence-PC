import React, { useEffect, useState } from 'react';
import {
  AlertTriangle,
  Calendar,
  Check,
  CheckCircle2,
  ExternalLink,
  Eye,
  EyeOff,
  Github,
  Globe,
  LifeBuoy,
  LogOut,
  MailCheck,
  Monitor,
  Moon,
  RefreshCw,
  ShieldCheck,
  Smartphone,
  Sun,
  X,
} from 'lucide-react';
import {
  ApprovalStatus,
  CADENCE_GITHUB_URL,
  CADENCE_MOBILE_URL,
  CADENCE_SUPPORT_URL,
  CADENCE_WEB_URL,
  CADENCE_WINDOWS_URL,
  NotificationCategory,
  ShiftReportStatus,
  ShiftStatus,
  SubmissionStatus,
} from './constants';
import { unwrapFirestoreErrorMessage } from './firebase';
import {
  cancelExternalGoogleLogin,
  reloadAndCheckVerified,
  resendVerificationEmail,
  sendPasswordReset,
  signInWithEmail,
  signInWithGoogle,
  signOutUser,
  signUpWithEmail,
} from './auth';
import { isTauriDesktop, openExternalUrl, tryInvoke } from './bridge';
import { computeScheduledHoursByUid, formatHours } from './utils';
import { useI18n } from './i18nStore';
import { useTheme } from './themeStore';
import { SeasonalAuthAccent, SeasonalBrandIcon, SeasonalLights } from './seasonal';

const TONE_CLS = {
  info: 'bg-blue-50 text-blue-700 border-blue-200 dark:bg-blue-950/60 dark:text-blue-300 dark:border-blue-800/70',
  success: 'bg-emerald-50 text-emerald-700 border-emerald-200 dark:bg-emerald-950/60 dark:text-emerald-300 dark:border-emerald-800/70',
  warning: 'bg-amber-50 text-amber-800 border-amber-200 dark:bg-amber-950/60 dark:text-amber-300 dark:border-amber-800/70',
  danger: 'bg-rose-50 text-rose-700 border-rose-200 dark:bg-rose-950/60 dark:text-rose-300 dark:border-rose-800/70',
  violet: 'bg-violet-50 text-violet-700 border-violet-200 dark:bg-violet-950/60 dark:text-violet-300 dark:border-violet-800/70',
  neutral: 'bg-slate-100 text-slate-700 border-slate-200 dark:bg-slate-800 dark:text-slate-300 dark:border-slate-700',
};

const SHIFT_TONE = {
  [ShiftStatus.SCHEDULED]: 'info',
  [ShiftStatus.OPEN]: 'violet',
  [ShiftStatus.COMPLETED]: 'success',
  [ShiftStatus.CONFLICT]: 'danger',
  [ShiftStatus.PENDING_CHANGE]: 'warning',
};

const NOTIF_TONE = {
  [NotificationCategory.SHIFT_APPROVED]: 'success',
  [NotificationCategory.REPORT_VERIFIED]: 'success',
  [NotificationCategory.TIME_OFF_APPROVED]: 'success',
  [NotificationCategory.SHIFT_DENIED]: 'danger',
  [NotificationCategory.TIME_OFF_DENIED]: 'danger',
  [NotificationCategory.FAIRNESS_REBALANCED]: 'violet',
};

function ExternalLinkControl({ url, title, ariaLabel, className = '', children }) {
  if (isTauriDesktop()) {
    return (
      <button
        type="button"
        title={title}
        aria-label={ariaLabel}
        onClick={() => void openExternalUrl(url)}
        className={`text-left cursor-pointer ${className}`}
      >
        {children}
      </button>
    );
  }
  return (
    <a
      href={url}
      target="_blank"
      rel="noopener noreferrer"
      title={title}
      aria-label={ariaLabel}
      className={className}
    >
      {children}
    </a>
  );
}

export function ThemeSelector({ variant = 'segmented', className = '' }) {
  const { themePreference, setThemePreference } = useTheme();
  const { t } = useI18n();
  const options = [
    { id: 'system', label: t('theme_system'), icon: Monitor },
    { id: 'light', label: t('theme_light'), icon: Sun },
    { id: 'dark', label: t('theme_dark'), icon: Moon },
  ];

  if (variant === 'icon') {
    const order = ['system', 'light', 'dark'];
    const nextId = order[(order.indexOf(themePreference) + 1) % order.length];
    const current = options.find((o) => o.id === themePreference) ?? options[0];
    const Icon = current.icon;
    const tip = `${t('theme_label')}: ${current.label}`;
    return (
      <button
        type="button"
        onClick={() => void setThemePreference(nextId)}
        title={tip}
        aria-label={tip}
        className={`inline-flex items-center justify-center p-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0 ${className}`}
      >
        <Icon className="w-4 h-4" />
      </button>
    );
  }

  if (variant === 'compact') {
    return (
      <div
        role="group"
        aria-label={t('theme_label')}
        className={`inline-grid grid-cols-3 items-center p-0.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 ${className}`}
      >
        {options.map(({ id, label, icon: Icon }) => {
          const active = themePreference === id;
          return (
            <button
              key={id}
              type="button"
              onClick={() => void setThemePreference(id)}
              title={`${t('theme_label')}: ${label}`}
              aria-label={`${t('theme_label')}: ${label}`}
              aria-pressed={active}
              className={`inline-flex items-center justify-center px-2 py-1 rounded-md text-xs font-semibold transition-colors cursor-pointer ${
                active
                  ? 'bg-slate-900 dark:bg-blue-600 text-white shadow-2xs'
                  : 'text-slate-500 dark:text-slate-400 hover:text-slate-900 dark:hover:text-slate-100 hover:bg-slate-100 dark:hover:bg-slate-800'
              }`}
            >
              <Icon className="w-3.5 h-3.5 shrink-0" />
            </button>
          );
        })}
      </div>
    );
  }

  return (
    <div
      role="group"
      aria-label={t('theme_label')}
      className={`grid grid-cols-3 gap-1.5 p-1 rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-100 dark:bg-slate-800/80 ${className}`}
    >
      {options.map(({ id, label, icon: Icon }) => {
        const active = themePreference === id;
        return (
          <button
            key={id}
            type="button"
            onClick={() => void setThemePreference(id)}
            aria-pressed={active}
            className={`inline-flex items-center justify-center gap-1.5 px-2.5 py-2 rounded-lg text-xs font-semibold transition-colors cursor-pointer min-w-0 ${
              active
                ? 'bg-white dark:bg-slate-900 text-slate-900 dark:text-slate-100 border border-slate-200 dark:border-slate-700 shadow-2xs'
                : 'text-slate-600 dark:text-slate-300 hover:text-slate-900 dark:hover:text-white border border-transparent'
            }`}
          >
            <Icon className={`w-3.5 h-3.5 shrink-0 ${active ? 'text-blue-600 dark:text-blue-400' : ''}`} />
            <span className="truncate">{label}</span>
          </button>
        );
      })}
    </div>
  );
}

export function SupportLink({ className = '', compact = false, iconOnly = false }) {
  const { t } = useI18n();
  if (iconOnly) {
    return (
      <ExternalLinkControl
        url={CADENCE_SUPPORT_URL}
        title={t('win_support')}
        ariaLabel={t('win_support')}
        className={`inline-flex items-center justify-center p-1.5 rounded-lg border border-slate-200 dark:border-slate-700 text-blue-600 dark:text-blue-400 hover:bg-blue-50 dark:hover:bg-blue-950/60 cursor-pointer shrink-0 ${className}`}
      >
        <LifeBuoy className="w-4 h-4" />
      </ExternalLinkControl>
    );
  }
  return (
    <ExternalLinkControl
      url={CADENCE_SUPPORT_URL}
      title={compact ? t('win_support') : undefined}
      ariaLabel={t('win_support')}
      className={`group c-btn border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 hover:bg-blue-50/70 dark:hover:bg-blue-950/50 hover:border-blue-200 dark:hover:border-blue-800 hover:text-blue-700 dark:hover:text-blue-300 text-slate-700 dark:text-slate-200 ${compact ? 'px-2 py-2' : 'px-3 py-1.5'} ${className}`}
    >
      <LifeBuoy className="w-3.5 h-3.5 text-blue-600 dark:text-blue-400 shrink-0" />
      {!compact && <span className="truncate">{t('win_support')}</span>}
      {!compact && <ExternalLink className="w-3 h-3 text-slate-400 dark:text-slate-500 group-hover:text-blue-600 dark:group-hover:text-blue-400 group-hover:translate-x-0.5 group-hover:-translate-y-0.5 transition-transform duration-150 shrink-0" />}
    </ExternalLinkControl>
  );
}

export function GitHubLink({ className = '', compact = false, iconOnly = false }) {
  const { t } = useI18n();
  if (iconOnly) {
    return (
      <ExternalLinkControl
        url={CADENCE_GITHUB_URL}
        title={t('platform_github_cd')}
        ariaLabel={t('platform_github_cd')}
        className={`inline-flex items-center justify-center p-1.5 rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0 ${className}`}
      >
        <Github className="w-4 h-4" />
      </ExternalLinkControl>
    );
  }
  return (
    <ExternalLinkControl
      url={CADENCE_GITHUB_URL}
      title={compact ? t('platform_github_cd') : t('platform_github_title')}
      ariaLabel={t('platform_github_cd')}
      className={`group c-btn border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 hover:bg-slate-50 dark:hover:bg-slate-800 hover:border-slate-300 dark:hover:border-slate-600 hover:text-slate-900 dark:hover:text-white text-slate-700 dark:text-slate-200 ${compact ? 'px-2 py-2' : 'px-3 py-1.5'} ${className}`}
    >
      <Github className="w-3.5 h-3.5 text-slate-700 dark:text-slate-200 shrink-0" />
      {!compact && <span className="truncate">{t('install_source_github')}</span>}
      {!compact && <ExternalLink className="w-3 h-3 text-slate-400 dark:text-slate-500 group-hover:text-slate-700 dark:group-hover:text-slate-200 group-hover:translate-x-0.5 group-hover:-translate-y-0.5 transition-transform duration-150 shrink-0" />}
    </ExternalLinkControl>
  );
}

export function PlatformLinks({ variant = 'cards', className = '' }) {
  const { t } = useI18n();
  const items = [
    {
      id: 'web',
      url: CADENCE_WEB_URL,
      title: t('platform_web_title'),
      subtitle: t('platform_web_subtitle'),
      aria: t('platform_web_cd'),
      icon: Globe,
    },
    {
      id: 'windows',
      url: CADENCE_WINDOWS_URL,
      title: t('platform_windows_title'),
      subtitle: t('platform_windows_subtitle'),
      aria: t('platform_windows_cd'),
      icon: Monitor,
    },
    {
      id: 'mobile',
      url: CADENCE_MOBILE_URL,
      title: 'Cadence Mobile',
      subtitle: 'borisli713.github.io/Cadence-Mobile',
      aria: 'Open Cadence Mobile',
      icon: Smartphone,
    },
    {
      id: 'github',
      url: CADENCE_GITHUB_URL,
      title: t('platform_github_title'),
      subtitle: 'github.com/borisli713/Cadence-PC',
      aria: t('platform_github_cd'),
      icon: Github,
    },
  ];

  if (variant === 'compact') {
    return (
      <div className={`flex flex-wrap items-center justify-center gap-1.5 ${className}`}>
        {items.map(({ id, url, title, aria, icon: Icon }) => (
          <ExternalLinkControl
            key={id}
            url={url}
            ariaLabel={aria}
            className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 hover:bg-slate-50 dark:hover:bg-slate-800 hover:border-slate-300 dark:hover:border-slate-600 text-xs font-medium text-slate-700 dark:text-slate-200 hover:text-slate-900 dark:hover:text-white transition-colors"
          >
            <Icon className="w-3.5 h-3.5 text-slate-500 dark:text-slate-400 shrink-0" />
            <span>{title}</span>
          </ExternalLinkControl>
        ))}
      </div>
    );
  }

  return (
    <div className={`grid grid-cols-1 sm:grid-cols-2 gap-2.5 ${className}`}>
      {items.map(({ id, url, title, subtitle, aria, icon: Icon }) => (
        <ExternalLinkControl
          key={id}
          url={url}
          ariaLabel={aria}
          className="group flex items-center justify-between gap-2.5 p-2.5 rounded-lg border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 hover:bg-slate-50/90 dark:hover:bg-slate-800/90 hover:border-blue-300 dark:hover:border-blue-700 hover:-translate-y-0.5 hover:shadow-xs active:scale-[0.99] transition-[background-color,border-color,transform,box-shadow] duration-150 ease-out min-w-0"
        >
          <div className="flex items-center gap-2.5 min-w-0">
            <span className="w-8 h-8 rounded-md bg-slate-100 dark:bg-slate-800 group-hover:bg-blue-50 dark:group-hover:bg-blue-950/60 border border-slate-200 dark:border-slate-700 group-hover:border-blue-200 dark:group-hover:border-blue-800 text-slate-600 dark:text-slate-300 group-hover:text-blue-600 dark:group-hover:text-blue-400 flex items-center justify-center shrink-0 transition-colors duration-150">
              <Icon className="w-4 h-4" />
            </span>
            <div className="min-w-0">
              <div className="text-xs font-semibold text-slate-900 dark:text-slate-100 truncate">{title}</div>
              <div className="text-[11px] font-mono-tabular text-slate-500 dark:text-slate-400 truncate">{subtitle}</div>
            </div>
          </div>
          <ExternalLink className="w-3.5 h-3.5 text-slate-400 dark:text-slate-500 group-hover:text-blue-600 dark:group-hover:text-blue-400 group-hover:translate-x-0.5 group-hover:-translate-y-0.5 transition-transform duration-150 shrink-0" />
        </ExternalLinkControl>
      ))}
    </div>
  );
}

export function StatusChip({ label, tone = 'neutral' }) {
  return (
    <span className={`inline-flex items-center px-2 py-0.5 rounded-md border text-xs font-semibold whitespace-nowrap shrink-0 ${TONE_CLS[tone] ?? TONE_CLS.neutral}`}>
      {label}
    </span>
  );
}

export function ShiftStatusChip({ status }) {
  const { t } = useI18n();
  return <StatusChip label={t(`status_${status}`)} tone={SHIFT_TONE[status] ?? 'neutral'} />;
}

export function ApprovalStatusChip({ status }) {
  const { t } = useI18n();
  const tone = status === ApprovalStatus.APPROVED ? 'success' : status === ApprovalStatus.DENIED ? 'danger' : 'warning';
  return <StatusChip label={t(`approval_${status}`)} tone={tone} />;
}

export function ReportStatusChip({ status }) {
  const { t } = useI18n();
  const tone = status === ShiftReportStatus.VERIFIED ? 'success' : status === ShiftReportStatus.FLAGGED ? 'danger' : 'info';
  return <StatusChip label={t(`report_status_${status}`)} tone={tone} />;
}

export function SubmissionStatusChip({ status }) {
  const { t } = useI18n();
  return <StatusChip label={t(`sub_status_${status}`)} tone={status === SubmissionStatus.SUBMITTED ? 'info' : 'neutral'} />;
}

export function NotificationCategoryChip({ category }) {
  const { t } = useI18n();
  return <StatusChip label={t(`notif_cat_${category}`)} tone={NOTIF_TONE[category] ?? 'info'} />;
}

export function SurfaceCard({ children, className = '', onClick }) {
  if (onClick) {
    return (
      <div
        role="button"
        tabIndex={0}
        onClick={onClick}
        onKeyDown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); onClick(); } }}
        className={`c-card hover:border-slate-300 dark:hover:border-slate-700 hover:shadow-sm hover:-translate-y-0.5 active:scale-[0.995] cursor-pointer ${className}`}
      >
        {children}
      </div>
    );
  }
  return <div className={`c-card ${className}`}>{children}</div>;
}

export function KpiTile({ label, value, subtext, accentClass = 'text-slate-900 dark:text-slate-100', icon }) {
  return (
    <div className="bg-white dark:bg-slate-900 border border-slate-200/90 dark:border-slate-800 rounded-xl p-3.5 sm:p-4 flex flex-col justify-between gap-2 min-w-0 shadow-[0_1px_2px_rgba(15,23,42,0.04)] hover:border-slate-300 dark:hover:border-slate-700 hover:shadow-xs transition-[border-color,box-shadow] duration-150">
      <div className="flex items-center justify-between gap-2 min-w-0">
        <span className="text-[11px] sm:text-xs font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400 truncate">{label}</span>
        {icon && <span className="w-7 h-7 rounded-lg bg-slate-50 dark:bg-slate-800 border border-slate-200/80 dark:border-slate-700 text-slate-500 dark:text-slate-400 flex items-center justify-center shrink-0">{icon}</span>}
      </div>
      <div className={`text-xl sm:text-2xl font-bold font-mono-tabular ${accentClass}`}>{value}</div>
      {subtext && <div className="text-xs text-slate-500 dark:text-slate-400 truncate">{subtext}</div>}
    </div>
  );
}

export function EmptyStatePanel({ icon, title, subtitle, action }) {
  return (
    <div className="bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-xl p-6 sm:p-8 text-center flex flex-col items-center justify-center gap-3">
      <div className="w-11 h-11 rounded-lg bg-slate-100 dark:bg-slate-800 border border-slate-200 dark:border-slate-700 text-slate-500 dark:text-slate-400 flex items-center justify-center">{icon}</div>
      <div className="space-y-1 max-w-md">
        <h3 className="text-sm font-bold text-slate-900 dark:text-slate-100">{title}</h3>
        <p className="text-xs text-slate-500 dark:text-slate-400 leading-relaxed">{subtitle}</p>
      </div>
      {action && <div className="pt-1">{action}</div>}
    </div>
  );
}

export function ModalShell({ open, title, subtitle, onClose, maxWidthClass = 'max-w-lg', children, footer }) {
  const { t } = useI18n();
  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e) => { if (e.key === 'Escape') onClose(); };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [open, onClose]);

  if (!open) return null;
  return (
    <div className="cadence-backdrop-in fixed inset-0 z-50 flex items-center justify-center p-2.5 sm:p-4 bg-slate-900/45 dark:bg-slate-950/75 backdrop-blur-[2px]" onMouseDown={(e) => { if (e.target === e.currentTarget) onClose(); }}>
      <div role="dialog" aria-modal="true" className={`cadence-modal-enter w-full ${maxWidthClass} bg-white dark:bg-slate-900 border border-slate-200/90 dark:border-slate-800 rounded-xl shadow-2xl flex flex-col max-h-[92dvh] overflow-hidden`}>
        <div className="px-4 sm:px-5 py-3.5 sm:py-4 border-b border-slate-200 dark:border-slate-800 flex items-start justify-between gap-3 shrink-0">
          <div className="min-w-0">
            <h2 className="text-base font-bold text-slate-900 dark:text-slate-100 truncate">{title}</h2>
            {subtitle && <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5 truncate">{subtitle}</p>}
          </div>
          <button type="button" onClick={onClose} aria-label={t('close')} className="p-1.5 rounded-lg text-slate-400 dark:text-slate-400 hover:text-slate-700 dark:hover:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0">
            <X className="w-4 h-4" />
          </button>
        </div>
        <div className="p-4 sm:p-5 overflow-y-auto cadence-scroll space-y-4 text-sm text-slate-700 dark:text-slate-200">{children}</div>
        {footer && <div className="px-4 sm:px-5 py-3 sm:py-3.5 border-t border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-slate-950/60 flex flex-wrap items-center justify-end gap-2 shrink-0">{footer}</div>}
      </div>
    </div>
  );
}

function ErrorFallbackView({ message, onRetry, onSignOut }) {
  const { t } = useI18n();
  return (
    <div className="min-h-dvh bg-slate-50 dark:bg-slate-950 flex flex-col items-center px-4 py-6 sm:p-6 overflow-y-auto cadence-scroll">
      <div className="max-w-lg w-full bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-xl p-5 sm:p-6 shadow-sm space-y-4 my-auto">
        <div className="flex items-start gap-3">
          <div className="w-10 h-10 rounded-lg bg-rose-50 dark:bg-rose-950/60 border border-rose-200 dark:border-rose-800/80 text-rose-600 dark:text-rose-400 flex items-center justify-center shrink-0">
            <AlertTriangle className="w-5 h-5" />
          </div>
          <div className="min-w-0">
            <h2 className="text-lg font-bold text-slate-900 dark:text-slate-100">{t('win_err_boundary_title')}</h2>
            <p className="text-sm text-slate-600 dark:text-slate-300 mt-1 break-words">{message || t('win_err_boundary_fallback')}</p>
          </div>
        </div>
        <div className="flex flex-wrap items-center gap-3 pt-2 border-t border-slate-100 dark:border-slate-800">
          <button type="button" onClick={onRetry} className="c-btn c-btn-p text-sm">
            <RefreshCw className="w-4 h-4" /><span>{t('win_retry_workspace')}</span>
          </button>
          {onSignOut && (
            <button type="button" onClick={onSignOut} className="c-btn px-4 py-2 bg-slate-100 dark:bg-slate-800 hover:bg-slate-200 dark:hover:bg-slate-700 text-slate-800 dark:text-slate-200 text-sm">
              <LogOut className="w-4 h-4" /><span>{t('sign_out')}</span>
            </button>
          )}
        </div>
      </div>
    </div>
  );
}

export class ErrorBoundary extends React.Component {
  constructor(props) {
    super(props);
    this.state = { hasError: false, message: '' };
  }
  static getDerivedStateFromError(error) {
    return { hasError: true, message: unwrapFirestoreErrorMessage(error) };
  }
  handleRetry = () => this.setState({ hasError: false, message: '' });
  render() {
    return this.state.hasError
      ? <ErrorFallbackView message={this.state.message} onRetry={this.handleRetry} onSignOut={this.props.onSignOut} />
      : this.props.children;
  }
}

export function LoadingScreen({ stage, appVersion, userEmail }) {
  const { t } = useI18n();
  const [iconError, setIconError] = useState(false);
  const heading = stage === 'initializing' ? t('win_loading_preparing') : t('win_loading_syncing_title');
  const description = stage === 'initializing' ? t('win_loading_preparing_desc') : t('win_loading_syncing_desc');
  const steps = [
    { label: t('win_step_session'), state: stage === 'syncing' ? 'done' : 'active' },
    { label: t('win_step_profile'), state: stage === 'syncing' ? 'active' : 'pending' },
    { label: t('win_step_streams'), state: 'pending' },
  ];

  return (
    <div className="min-h-dvh w-full cadence-launch-surface flex flex-col items-center overflow-y-auto cadence-scroll" role="status" aria-live="polite" aria-label={heading}>
      <SeasonalLights className="shrink-0" />
      <div className="w-full max-w-md space-y-6 my-auto px-4 py-6 sm:px-6 sm:py-10">
        <div className="flex items-center gap-3.5">
          {iconError ? (
            <div className="w-11 h-11 rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 shadow-xs flex items-center justify-center text-blue-600 dark:text-blue-400 shrink-0"><Calendar className="w-5 h-5" /></div>
          ) : (
            <SeasonalBrandIcon src="/cadence-icon.png" alt={t('app_name')} onError={() => setIconError(true)} className="w-11 h-11 rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 shadow-xs object-cover shrink-0" />
          )}
          <div className="min-w-0">
            <div className="text-xl font-bold text-slate-900 dark:text-slate-100 leading-tight tracking-tight">{t('app_name')}</div>
            <div className="text-xs text-slate-500 dark:text-slate-400 truncate">{t('tagline')}</div>
          </div>
        </div>
        <div className="bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-2xl shadow-sm p-7 space-y-6">
          <div className="space-y-1.5">
            <h1 className="text-lg font-bold text-slate-900 dark:text-slate-100 leading-snug">{heading}</h1>
            <p className="text-xs text-slate-600 dark:text-slate-300 leading-relaxed">{description}</p>
            {userEmail && <p className="text-xs font-medium text-slate-700 dark:text-slate-300 pt-1 truncate">{userEmail}</p>}
          </div>
          <div className="h-1.5 w-full rounded-full bg-slate-100 dark:bg-slate-800 overflow-hidden" aria-hidden="true">
            <div className="h-full w-2/5 rounded-full bg-blue-600 cadence-progress-bar" />
          </div>
          <div className="divide-y divide-slate-100 dark:divide-slate-800 border-t border-slate-100 dark:border-slate-800">
            {steps.map((step) => (
              <div key={step.label} className="py-3 first:pt-3.5 last:pb-0 flex items-center gap-3">
                {step.state === 'done' && <span className="w-5 h-5 rounded-full bg-emerald-50 dark:bg-emerald-950/60 border border-emerald-200 dark:border-emerald-800/70 text-emerald-600 dark:text-emerald-400 flex items-center justify-center shrink-0"><Check className="w-3 h-3 stroke-[2.5]" /></span>}
                {step.state === 'active' && <span className="w-5 h-5 rounded-full border-2 border-slate-200 dark:border-slate-700 border-t-blue-600 dark:border-t-blue-400 animate-spin shrink-0" aria-hidden="true" />}
                {step.state === 'pending' && <span className="w-5 h-5 rounded-full border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 shrink-0" aria-hidden="true" />}
                <span className={`text-xs ${step.state === 'active' ? 'font-semibold text-slate-900 dark:text-slate-100' : step.state === 'done' ? 'font-medium text-slate-700 dark:text-slate-300' : 'font-normal text-slate-400 dark:text-slate-500'}`}>{step.label}</span>
              </div>
            ))}
          </div>
        </div>
        <div className="flex items-center justify-between text-[11px] text-slate-500 dark:text-slate-400 px-1">
          <span>{isTauriDesktop() ? t('win_desktop_windows') : t('win_workspace_label')}</span>
          <span className="font-mono-tabular">v{appVersion}</span>
        </div>
      </div>
    </div>
  );
}

export function AuthScreen({ pendingUser, onVerifiedSuccess }) {
  const { preference, languages, setLanguagePreference, t } = useI18n();
  const [mode, setMode] = useState('signin');
  const [fullName, setFullName] = useState('');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const [showPassword, setShowPassword] = useState(false);
  const [busy, setBusy] = useState(false);
  const [externalBrowserPending, setExternalBrowserPending] = useState(false);
  const [errorMsg, setErrorMsg] = useState(null);
  const [infoMsg, setInfoMsg] = useState(null);

  useEffect(() => () => { if (externalBrowserPending) void cancelExternalGoogleLogin(); }, [externalBrowserPending]);

  const handleSubmit = async (e) => {
    e.preventDefault();
    setErrorMsg(null);
    setInfoMsg(null);
    if (mode === 'signup') {
      if (!fullName.trim()) return setErrorMsg(t('auth_err_enter_full_name'));
      if (password !== confirmPassword) return setErrorMsg(t('err_passwords_mismatch'));
    }
    setBusy(true);
    try {
      if (mode === 'signin') {
        const u = await signInWithEmail(email, password);
        if (u.emailVerified) onVerifiedSuccess();
      } else {
        const { sentVerification } = await signUpWithEmail(fullName, email, password);
        setInfoMsg(sentVerification ? t('info_verification_sent', email.trim()) : t('info_account_created_verify'));
      }
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleGoogleSignIn = async () => {
    setErrorMsg(null);
    setInfoMsg(null);
    setBusy(true);
    if (isTauriDesktop()) setExternalBrowserPending(true);
    try {
      const u = await signInWithGoogle();
      if (u.emailVerified) onVerifiedSuccess();
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setExternalBrowserPending(false);
      setBusy(false);
    }
  };

  const handleCancelExternalGoogle = async () => {
    await cancelExternalGoogleLogin();
    setExternalBrowserPending(false);
    setBusy(false);
  };

  const handleForgotPassword = async () => {
    setErrorMsg(null);
    setInfoMsg(null);
    if (!email.trim()) return setErrorMsg(t('auth_err_enter_reset_email'));
    setBusy(true);
    try {
      await sendPasswordReset(email);
      setInfoMsg(t('info_reset_link_sent', email.trim()));
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleCheckVerified = async () => {
    setErrorMsg(null);
    setInfoMsg(null);
    setBusy(true);
    try {
      if (await reloadAndCheckVerified()) onVerifiedSuccess();
      else setErrorMsg(t('err_email_not_verified_yet'));
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleResendVerification = async () => {
    setErrorMsg(null);
    setInfoMsg(null);
    setBusy(true);
    try {
      await resendVerificationEmail();
      setInfoMsg(t('info_fresh_verification_sent', pendingUser?.email ?? ''));
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="min-h-dvh cadence-launch-surface flex flex-col items-center overflow-y-auto cadence-scroll">
      <SeasonalLights className="shrink-0" />
      <div className="cadence-page-enter w-full max-w-md space-y-5 my-auto px-4 py-6 sm:p-6">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-3 min-w-0">
            <SeasonalBrandIcon src="/cadence-icon.png" alt={t('app_name')} className="w-11 h-11 rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 object-cover shrink-0" />
            <div className="min-w-0">
              <h1 className="text-xl font-bold text-slate-900 dark:text-slate-100 leading-tight truncate">{t('app_name')}</h1>
              <p className="text-xs text-slate-500 dark:text-slate-400 truncate">{t('tagline')}</p>
            </div>
          </div>
          <div className="flex items-center gap-1.5 shrink-0">
            <ThemeSelector variant="compact" />
            <div className="relative shrink-0">
              <Globe className="w-3.5 h-3.5 text-slate-500 dark:text-slate-400 absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
              <select aria-label={t('language_label')} value={preference} onChange={(e) => void setLanguagePreference(e.target.value)} className="pl-7 pr-2.5 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 hover:bg-slate-50 dark:hover:bg-slate-800 text-xs font-semibold text-slate-700 dark:text-slate-200 cursor-pointer focus:outline-none focus:ring-2 focus:ring-blue-500/30 focus:border-blue-600 max-w-[140px]">
                {languages.map((opt) => <option key={opt.code} value={opt.code}>{opt.code === 'system' ? t(opt.labelKey) : opt.nativeLabel}</option>)}
              </select>
            </div>
          </div>
        </div>

        {pendingUser && !pendingUser.emailVerified ? (
          <div className="bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-xl p-6 shadow-xs space-y-4">
            <div className="flex items-start gap-3">
              <div className="w-10 h-10 rounded-lg bg-blue-50 dark:bg-blue-950/60 border border-blue-200 dark:border-blue-800/70 text-blue-600 dark:text-blue-400 flex items-center justify-center shrink-0"><MailCheck className="w-5 h-5" /></div>
              <div className="min-w-0">
                <h2 className="text-base font-bold text-slate-900 dark:text-slate-100">{t('verify_email_title')}</h2>
                <p className="text-xs text-slate-600 dark:text-slate-300 mt-1 break-words leading-relaxed">{t('verify_email_sent_body', pendingUser.email ?? '')}</p>
              </div>
            </div>
            {errorMsg && <div className="c-err">{errorMsg}</div>}
            {infoMsg && <div className="c-ok">{infoMsg}</div>}
            <div className="space-y-2.5 pt-1">
              <button type="button" disabled={busy} onClick={handleCheckVerified} className="c-btn c-btn-p w-full py-2.5 text-sm"><CheckCircle2 className="w-4 h-4 shrink-0" /><span>{t('verify_email_check_button')}</span></button>
              <button type="button" disabled={busy} onClick={handleResendVerification} className="c-btn w-full py-2.5 bg-slate-100 dark:bg-slate-800 hover:bg-slate-200 dark:hover:bg-slate-700 text-slate-800 dark:text-slate-200 text-sm"><RefreshCw className="w-4 h-4 shrink-0" /><span>{t('verify_email_resend_button')}</span></button>
              <button type="button" disabled={busy} onClick={() => signOutUser()} className="c-btn w-full py-2 text-slate-600 dark:text-slate-300 hover:text-slate-900 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800"><LogOut className="w-3.5 h-3.5 shrink-0" /><span>{t('use_another_account')}</span></button>
            </div>
          </div>
        ) : (
          <div className="bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 rounded-xl p-6 shadow-xs space-y-5">
            <div className="grid grid-cols-2 p-1 bg-slate-100 dark:bg-slate-800 rounded-lg border border-slate-200 dark:border-slate-700">
              {[['signin', t('auth_mode_sign_in')], ['signup', t('auth_mode_sign_up')]].map(([m, lbl]) => (
                <button key={m} type="button" onClick={() => { setMode(m); setErrorMsg(null); setInfoMsg(null); }} className={`py-1.5 text-xs font-semibold rounded-md transition-colors cursor-pointer whitespace-nowrap truncate px-2 ${mode === m ? 'bg-white dark:bg-slate-900 text-slate-900 dark:text-slate-100 shadow-2xs' : 'text-slate-600 dark:text-slate-300 hover:text-slate-900 dark:hover:text-white'}`}>{lbl}</button>
              ))}
            </div>
            {errorMsg && <div className="c-err">{errorMsg}</div>}
            {infoMsg && <div className="c-ok">{infoMsg}</div>}
            <form onSubmit={handleSubmit} className="space-y-3.5">
              {mode === 'signup' && (
                <div><label className="c-lbl">{t('full_name_label')}</label><input type="text" value={fullName} onChange={(e) => setFullName(e.target.value)} placeholder={t('win_placeholder_name')} maxLength={80} required className="c-in" /></div>
              )}
              <div><label className="c-lbl">{t('email_address_label')}</label><input type="email" value={email} onChange={(e) => setEmail(e.target.value)} placeholder={t('win_placeholder_email')} required className="c-in" /></div>
              <div>
                <div className="flex items-center justify-between mb-1 gap-2">
                  <label className="block text-xs font-semibold text-slate-700 dark:text-slate-300">{t('password_label')}</label>
                  {mode === 'signin' && <button type="button" onClick={handleForgotPassword} className="text-xs font-semibold text-blue-600 dark:text-blue-400 hover:text-blue-700 dark:hover:text-blue-300 cursor-pointer whitespace-nowrap shrink-0">{t('forgot_password')}</button>}
                </div>
                <div className="relative">
                  <input type={showPassword ? 'text' : 'password'} value={password} onChange={(e) => setPassword(e.target.value)} placeholder={t('min_6_chars')} required className="c-in pr-10" />
                  <button type="button" onClick={() => setShowPassword((v) => !v)} aria-label={showPassword ? t('hide_password') : t('show_password')} className="absolute right-2.5 top-1/2 -translate-y-1/2 text-slate-400 dark:text-slate-500 hover:text-slate-700 dark:hover:text-slate-200 cursor-pointer">
                    {showPassword ? <EyeOff className="w-4 h-4" /> : <Eye className="w-4 h-4" />}
                  </button>
                </div>
              </div>
              {mode === 'signup' && (
                <div><label className="c-lbl">{t('confirm_password_label')}</label><input type={showPassword ? 'text' : 'password'} value={confirmPassword} onChange={(e) => setConfirmPassword(e.target.value)} placeholder={t('win_reenter_password')} required className="c-in" /></div>
              )}
              <button type="submit" disabled={busy} className="c-btn c-btn-p w-full py-2.5 text-sm">{busy ? t('win_please_wait') : mode === 'signin' ? t('sign_in_with_email') : t('sign_up_with_email')}</button>
            </form>
            <div className="relative flex items-center justify-center">
              <div className="border-t border-slate-200 dark:border-slate-700 w-full" />
              <span className="bg-white dark:bg-slate-900 px-2.5 text-[11px] font-medium text-slate-400 dark:text-slate-500 uppercase tracking-wider shrink-0">{t('or_continue_with')}</span>
              <div className="border-t border-slate-200 dark:border-slate-700 w-full" />
            </div>
            {externalBrowserPending ? (
              <div className="p-3.5 rounded-lg bg-blue-50 dark:bg-blue-950/50 border border-blue-200 dark:border-blue-800/80 space-y-2.5">
                <div className="flex items-start gap-2.5">
                  <ExternalLink className="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0 mt-0.5" />
                  <div className="min-w-0">
                    <div className="text-xs font-bold text-slate-900 dark:text-slate-100">{t('win_browser_signin_title')}</div>
                    <p className="text-[11px] text-slate-600 dark:text-slate-300 mt-0.5 leading-relaxed">{t('win_browser_signin_desc')}</p>
                  </div>
                </div>
                <button type="button" onClick={handleCancelExternalGoogle} className="c-btn c-btn-s w-full py-1.5 rounded-md"><X className="w-3.5 h-3.5 shrink-0" /><span>{t('win_cancel_browser_signin')}</span></button>
              </div>
            ) : (
              <button type="button" disabled={busy} onClick={handleGoogleSignIn} className="c-btn c-btn-s w-full py-2.5 text-sm">
                <ShieldCheck className="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0" /><span>{isTauriDesktop() ? t('win_google_external') : t('win_google_account')}</span>
              </button>
            )}
          </div>
        )}
        <div className="space-y-2.5 pt-1">
          <SeasonalAuthAccent />
          <div className="flex flex-wrap items-center justify-center gap-2">
            <SupportLink />
            <GitHubLink />
          </div>
          <PlatformLinks variant="compact" />
        </div>
      </div>
    </div>
  );
}

export function StaffHoursBalanceChart({ staffDirectory, shifts, rustRows, title }) {
  const { t } = useI18n();
  const [fetchedRows, setFetchedRows] = useState(null);

  useEffect(() => {
    if (rustRows || !staffDirectory.length) return;
    let cancelled = false;
    void tryInvoke('compute_staff_chart_cmd', { staffDirectory, shifts }).then((res) => { if (!cancelled && res) setFetchedRows(res); });
    return () => { cancelled = true; };
  }, [rustRows, staffDirectory, shifts]);

  if (!staffDirectory.length) return null;
  const activeRows = rustRows ?? fetchedRows;
  const scheduledByUid = computeScheduledHoursByUid(shifts);
  const rows = activeRows
    ? activeRows.map((r) => ({ uid: r.uid, name: r.displayName, department: r.department, logged: r.loggedHours, scheduled: r.scheduledHours, target: r.targetHours, combined: r.combinedHours, ratio: r.utilizationRatio }))
    : staffDirectory.map((m) => {
        const logged = Math.max(0, m.totalHoursWorked);
        const scheduled = Math.max(0, scheduledByUid[m.uid] ?? m.scheduledHoursThisWeek);
        const target = Math.max(1, m.weeklyHoursTarget);
        const combined = logged + scheduled;
        return { uid: m.uid, name: m.displayName, department: m.department, logged, scheduled, target, combined, ratio: combined / target };
      }).sort((a, b) => a.ratio - b.ratio);

  const maxAxis = Math.max(45, ...rows.map((r) => Math.max(r.combined, r.target) * 1.1));
  const barW = 640;

  return (
    <SurfaceCard className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h3 className="text-sm font-bold text-slate-900 dark:text-slate-100">{title ?? t('chart_title')}</h3>
          <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">{t('win_chart_subtitle')}</p>
        </div>
        <div className="flex flex-wrap items-center gap-3 @xl:gap-4 text-xs text-slate-600 dark:text-slate-300">
          <span className="inline-flex items-center gap-1.5"><span className="w-2.5 h-2.5 rounded-xs bg-emerald-600 dark:bg-emerald-500 inline-block" />{t('win_chart_verified')}</span>
          <span className="inline-flex items-center gap-1.5"><span className="w-2.5 h-2.5 rounded-xs bg-blue-600 dark:bg-blue-500 inline-block" />{t('win_chart_scheduled')}</span>
          <span className="inline-flex items-center gap-1.5"><span className="w-0.5 h-3 bg-slate-900 dark:bg-slate-200 inline-block" />{t('win_chart_target')}</span>
        </div>
      </div>
      <div className="space-y-3">
        {rows.map((row) => {
          const loggedW = Math.min(barW, (row.logged / maxAxis) * barW);
          const schedW = Math.min(Math.max(0, barW - loggedW), (row.scheduled / maxAxis) * barW);
          const targetX = Math.min(barW - 1, Math.max(2, (row.target / maxAxis) * barW));
          const pct = Math.round(row.ratio * 100);
          return (
            <div key={row.uid} className="grid grid-cols-1 @xl:grid-cols-[164px_1fr_148px] @4xl:grid-cols-[190px_1fr_160px] items-stretch @xl:items-center gap-1.5 @xl:gap-4 rounded-lg px-2 -mx-2 py-1 hover:bg-slate-50/90 dark:hover:bg-slate-800/60 transition-colors duration-150">
              <div className="flex items-baseline justify-between gap-2 @xl:block min-w-0">
                <div className="text-xs font-semibold text-slate-900 dark:text-slate-100 truncate">{row.name}</div>
                <div className="text-[11px] text-slate-500 dark:text-slate-400 truncate">{row.department}</div>
              </div>
              <svg viewBox={`0 0 ${barW} 20`} preserveAspectRatio="xMinYMid meet" className="w-full h-5 overflow-visible" role="img" aria-label={`${row.name}: ${t('chart_hours_format', formatHours(row.logged), formatHours(row.scheduled), row.target)}`}>
                <rect x={0} y={3} width={barW} height={14} rx={4} className="fill-slate-100 dark:fill-slate-800" />
                {loggedW > 0 && <rect x={0} y={3} width={loggedW} height={14} rx={schedW > 0 ? 0 : 4} className="fill-emerald-600 dark:fill-emerald-500 cadence-bar-animate" />}
                {schedW > 0 && <rect x={loggedW} y={3} width={schedW} height={14} rx={2} className="fill-blue-600 dark:fill-blue-500 cadence-bar-animate" />}
                <line x1={targetX} y1={0} x2={targetX} y2={20} strokeWidth={2} className="stroke-slate-900 dark:stroke-slate-200" />
              </svg>
              <div className="flex items-center justify-between @xl:justify-end gap-2 text-xs font-mono-tabular text-slate-700 dark:text-slate-300 whitespace-nowrap">
                <span>{t('chart_hours_format', formatHours(row.logged), formatHours(row.scheduled), row.target)}</span>
                <span className={`font-semibold ${pct >= 100 ? 'text-amber-700 dark:text-amber-300' : pct <= 60 ? 'text-emerald-700 dark:text-emerald-300' : 'text-slate-700 dark:text-slate-300'}`}>{pct}%</span>
              </div>
            </div>
          );
        })}
      </div>
    </SurfaceCard>
  );
}
