export const APP_DEFAULT_VERSION = '1.2.0';
export const CADENCE_SUPPORT_URL = 'https://support.ngnltet.org/';
export const CADENCE_HOME_URL = 'https://cadence.ngnltet.org/';
export const CADENCE_WEB_URL = 'https://cadence-web.ngnltet.org/';
export const CADENCE_VERSIONS_URL = 'https://cadence.ngnltet.org/versions';
export const CADENCE_WINDOWS_URL = 'https://borisli713.github.io/Cadence-PC/';
export const CADENCE_MOBILE_URL = 'https://borisli713.github.io/Cadence-Mobile/';
export const CADENCE_GITHUB_URL = 'https://github.com/borisli713/Cadence-PC';
export const BOOTSTRAPPED_ADMIN_EMAIL = 'yatheili713@gmail.com';

export const UserRole = { STAFF: 'staff', MANAGER: 'manager' };

export const ShiftStatus = {
  SCHEDULED: 'scheduled',
  OPEN: 'open',
  COMPLETED: 'completed',
  CONFLICT: 'conflict',
  PENDING_CHANGE: 'pending_change',
};

export const ScheduleChangeType = {
  TIME_CHANGE: 'time_change',
  SWAP: 'swap',
  DROP: 'drop',
  CLAIM: 'claim',
};

export const ApprovalStatus = {
  PENDING: 'pending',
  APPROVED: 'approved',
  DENIED: 'denied',
};

export const ShiftReportStatus = {
  SUBMITTED: 'submitted',
  VERIFIED: 'verified',
  FLAGGED: 'flagged',
};

export const NotificationCategory = {
  SHIFT_APPROVED: 'shift_approved',
  SHIFT_DENIED: 'shift_denied',
  FAIRNESS_REBALANCED: 'fairness_rebalanced',
  REPORT_VERIFIED: 'report_verified',
  SHIFT_ASSIGNED: 'shift_assigned',
  TIME_OFF_APPROVED: 'time_off_approved',
  TIME_OFF_DENIED: 'time_off_denied',
};

export const SubmissionStatus = { SUBMITTED: 'submitted', WITHDRAWN: 'withdrawn' };

export const CadenceTab = {
  OVERVIEW: 'overview',
  MY_SCHEDULE: 'my_schedule',
  SCHEDULE: 'schedule',
  REPORTS: 'reports',
  APPROVALS: 'approvals',
  HISTORY: 'history',
  TEAM: 'team',
  TIME_OFF: 'time_off',
  NOTIFICATIONS: 'notifications',
};

export const DATE_PATTERN = /^\d{4}-\d{2}-\d{2}$/;
export const TIME_PATTERN = /^\d{2}:\d{2}$/;

export const DEFAULT_WEEK_SLOTS = [
  { id: 'morning', label: 'Morning', title: 'Morning Operations', department: 'Operations', startTime: '07:00', endTime: '15:00' },
  { id: 'midday', label: 'Midday', title: 'Midday Floor Support', department: 'Support', startTime: '11:00', endTime: '19:00' },
  { id: 'closing', label: 'Closing', title: 'Closing Operations', department: 'Operations', startTime: '15:00', endTime: '23:00' },
];

const pickEnum = (raw, obj, fallback) =>
  typeof raw === 'string' && Object.values(obj).includes(raw) ? raw : fallback;

export const parseUserRole = (raw) => (raw === UserRole.MANAGER ? UserRole.MANAGER : UserRole.STAFF);
export const parseShiftStatus = (raw) => pickEnum(raw, ShiftStatus, ShiftStatus.SCHEDULED);
export const parseScheduleChangeType = (raw) => pickEnum(raw, ScheduleChangeType, ScheduleChangeType.TIME_CHANGE);
export const parseApprovalStatus = (raw) => pickEnum(raw, ApprovalStatus, ApprovalStatus.PENDING);
export const parseShiftReportStatus = (raw) => pickEnum(raw, ShiftReportStatus, ShiftReportStatus.SUBMITTED);
export const parseNotificationCategory = (raw) => pickEnum(raw, NotificationCategory, NotificationCategory.SHIFT_ASSIGNED);
export const parseSubmissionStatus = (raw) => pickEnum(raw, SubmissionStatus, SubmissionStatus.SUBMITTED);
