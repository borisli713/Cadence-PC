import { useCallback, useEffect, useMemo, useState } from 'react';
import { Ban, CalendarClock, Snowflake, Sparkles } from 'lucide-react';
import {
  getNextSeasonalBoundary,
  getSeasonalCountdownLabel,
  MAX_TIMEOUT_MS,
  normalizeSeasonalPreference,
  readStoredSeasonalPreference,
  resolveSeasonalTheme,
  SEASONAL_PREF_STORAGE_KEY,
  SeasonalContext,
  useSeasonal,
} from './seasonalStore';

const SNOWFLAKES = [
  { id: 1, left: '3%', size: 8, opacity: 0.55, dur: '16s', delay: '-2s', drift: '18px', crystal: true },
  { id: 2, left: '9%', size: 5, opacity: 0.45, dur: '19s', delay: '-11s', drift: '-14px', crystal: false },
  { id: 3, left: '15%', size: 10, opacity: 0.5, dur: '22s', delay: '-5s', drift: '22px', crystal: true },
  { id: 4, left: '21%', size: 4, opacity: 0.4, dur: '14s', delay: '-8s', drift: '-12px', crystal: false },
  { id: 5, left: '28%', size: 7, opacity: 0.5, dur: '18s', delay: '-15s', drift: '16px', crystal: true },
  { id: 6, left: '34%', size: 5, opacity: 0.38, dur: '21s', delay: '-3s', drift: '-20px', crystal: false },
  { id: 7, left: '41%', size: 9, opacity: 0.48, dur: '17s', delay: '-13s', drift: '14px', crystal: true },
  { id: 8, left: '48%', size: 4, opacity: 0.42, dur: '15s', delay: '-7s', drift: '-16px', crystal: false },
  { id: 9, left: '54%', size: 10, opacity: 0.46, dur: '23s', delay: '-1s', drift: '20px', crystal: true },
  { id: 10, left: '61%', size: 5, opacity: 0.42, dur: '16s', delay: '-10s', drift: '-18px', crystal: false },
  { id: 11, left: '67%', size: 8, opacity: 0.52, dur: '20s', delay: '-4s', drift: '15px', crystal: true },
  { id: 12, left: '73%', size: 4, opacity: 0.38, dur: '15s', delay: '-12s', drift: '-14px', crystal: false },
  { id: 13, left: '79%', size: 9, opacity: 0.5, dur: '21s', delay: '-6s', drift: '18px', crystal: true },
  { id: 14, left: '85%', size: 5, opacity: 0.45, dur: '17s', delay: '-14s', drift: '-16px', crystal: false },
  { id: 15, left: '91%', size: 8, opacity: 0.52, dur: '19s', delay: '-9s', drift: '14px', crystal: true },
  { id: 16, left: '96%', size: 4, opacity: 0.4, dur: '14s', delay: '-3s', drift: '-12px', crystal: false },
  { id: 17, left: '12%', size: 6, opacity: 0.35, dur: '24s', delay: '-17s', drift: '24px', crystal: false },
  { id: 18, left: '38%', size: 6, opacity: 0.35, dur: '25s', delay: '-19s', drift: '-22px', crystal: false },
  { id: 19, left: '64%', size: 6, opacity: 0.38, dur: '23s', delay: '-16s', drift: '20px', crystal: false },
  { id: 20, left: '88%', size: 7, opacity: 0.4, dur: '22s', delay: '-18s', drift: '-18px', crystal: true },
];

const BULB_PALETTE = [
  { fill: '#ef4444', glow: 'rgba(239, 68, 68, 0.55)' },
  { fill: '#10b981', glow: 'rgba(16, 185, 129, 0.55)' },
  { fill: '#f59e0b', glow: 'rgba(245, 158, 11, 0.6)' },
  { fill: '#38bdf8', glow: 'rgba(56, 189, 248, 0.55)' },
];

const NEW_YEAR_CONFETTI = [
  { id: 1, left: '4%', size: 8, color: '#f59e0b', shape: 'ribbon', dur: '13s', delay: '-1s', drift: '20px', opacity: 0.72 },
  { id: 2, left: '10%', size: 7, color: '#818cf8', shape: 'diamond', dur: '16s', delay: '-7s', drift: '-16px', opacity: 0.65 },
  { id: 3, left: '17%', size: 10, color: '#fbbf24', shape: 'star', dur: '15s', delay: '-4s', drift: '18px', opacity: 0.75 },
  { id: 4, left: '23%', size: 6, color: '#cbd5e1', shape: 'ribbon', dur: '14s', delay: '-10s', drift: '-14px', opacity: 0.62 },
  { id: 5, left: '30%', size: 8, color: '#eab308', shape: 'diamond', dur: '17s', delay: '-2s', drift: '22px', opacity: 0.7 },
  { id: 6, left: '37%', size: 9, color: '#a78bfa', shape: 'ribbon', dur: '15s', delay: '-12s', drift: '-20px', opacity: 0.65 },
  { id: 7, left: '44%', size: 11, color: '#f59e0b', shape: 'star', dur: '18s', delay: '-6s', drift: '15px', opacity: 0.72 },
  { id: 8, left: '51%', size: 7, color: '#fde68a', shape: 'diamond', dur: '13s', delay: '-9s', drift: '-18px', opacity: 0.72 },
  { id: 9, left: '58%', size: 8, color: '#6366f1', shape: 'ribbon', dur: '16s', delay: '-3s', drift: '19px', opacity: 0.64 },
  { id: 10, left: '65%', size: 10, color: '#fbbf24', shape: 'star', dur: '14s', delay: '-11s', drift: '-15px', opacity: 0.74 },
  { id: 11, left: '72%', size: 6, color: '#e2e8f0', shape: 'ribbon', dur: '17s', delay: '-5s', drift: '16px', opacity: 0.64 },
  { id: 12, left: '78%', size: 8, color: '#f59e0b', shape: 'diamond', dur: '15s', delay: '-13s', drift: '-19px', opacity: 0.7 },
  { id: 13, left: '85%', size: 9, color: '#818cf8', shape: 'ribbon', dur: '16s', delay: '-2s', drift: '14px', opacity: 0.66 },
  { id: 14, left: '92%', size: 10, color: '#fde047', shape: 'star', dur: '14s', delay: '-8s', drift: '-16px', opacity: 0.74 },
  { id: 15, left: '14%', size: 6, color: '#c4b5fd', shape: 'diamond', dur: '19s', delay: '-14s', drift: '22px', opacity: 0.58 },
  { id: 16, left: '48%', size: 7, color: '#fcd34d', shape: 'ribbon', dur: '18s', delay: '-15s', drift: '-20px', opacity: 0.6 },
  { id: 17, left: '74%', size: 8, color: '#f59e0b', shape: 'star', dur: '17s', delay: '-6s', drift: '18px', opacity: 0.62 },
  { id: 18, left: '96%', size: 6, color: '#a5b4fc', shape: 'diamond', dur: '15s', delay: '-9s', drift: '-12px', opacity: 0.6 },
];

const NEW_YEAR_SPARK_PALETTE = [
  { fill: '#f59e0b', glow: 'rgba(245, 158, 11, 0.6)' },
  { fill: '#fde047', glow: 'rgba(253, 224, 71, 0.62)' },
  { fill: '#818cf8', glow: 'rgba(129, 140, 248, 0.58)' },
  { fill: '#e2e8f0', glow: 'rgba(226, 232, 240, 0.55)' },
];

export function SeasonalProvider({ children }) {
  const [preference, setPreferenceState] = useState(readStoredSeasonalPreference);
  const [nowMs, setNowMs] = useState(() => Date.now());
  const theme = resolveSeasonalTheme(preference, nowMs);
  const isActive = theme !== null;

  const setSeasonalPreference = useCallback((next) => {
    const normalized = normalizeSeasonalPreference(next);
    setPreferenceState(normalized);
    setNowMs(Date.now());
    try {
      localStorage.setItem(SEASONAL_PREF_STORAGE_KEY, normalized);
    } catch {
      // ignore storage errors
    }
  }, []);

  useEffect(() => {
    if (typeof document !== 'undefined') {
      document.documentElement.classList.toggle('seasonal-active', theme === 'christmas');
      document.documentElement.classList.toggle('seasonal-newyear-active', theme === 'newyear2027');
    }
    return () => {
      if (typeof document !== 'undefined') {
        document.documentElement.classList.remove('seasonal-active');
        document.documentElement.classList.remove('seasonal-newyear-active');
      }
    };
  }, [theme]);

  useEffect(() => {
    let timerId = null;

    const scheduleNextCheck = () => {
      const current = Date.now();
      const nextBoundary = getNextSeasonalBoundary(current);
      if (nextBoundary === null) return;
      const msToBoundary = Math.max(250, nextBoundary - current + 50);
      const delay = Math.min(msToBoundary, MAX_TIMEOUT_MS);
      timerId = window.setTimeout(() => {
        const tick = Date.now();
        setNowMs(tick);
        if (getNextSeasonalBoundary(tick) !== null) scheduleNextCheck();
      }, delay);
    };

    scheduleNextCheck();

    const syncNow = () => {
      const current = Date.now();
      setNowMs(current);
    };

    window.addEventListener('focus', syncNow);
    document.addEventListener('visibilitychange', syncNow);

    return () => {
      if (timerId !== null) window.clearTimeout(timerId);
      window.removeEventListener('focus', syncNow);
      document.removeEventListener('visibilitychange', syncNow);
    };
  }, []);

  const value = useMemo(
    () => ({
      isActive,
      theme,
      preference,
      countdownLabel: isActive ? getSeasonalCountdownLabel(nowMs, theme) : '',
      setSeasonalPreference,
    }),
    [isActive, theme, preference, nowMs, setSeasonalPreference],
  );

  return (
    <SeasonalContext.Provider value={value}>
      {theme === 'christmas' && <SeasonalSnowfall />}
      {theme === 'newyear2027' && <NewYearConfettiLayer />}
      {children}
    </SeasonalContext.Provider>
  );
}

export function SeasonalThemeSelector({ className = '' }) {
  const { preference, setSeasonalPreference } = useSeasonal();
  const options = [
    { id: 'auto', label: 'Auto', icon: CalendarClock, activeCls: 'bg-white dark:bg-slate-900 text-blue-700 dark:text-blue-400 shadow-2xs ring-1 ring-slate-200/80 dark:ring-slate-700' },
    { id: 'christmas', label: 'Christmas', icon: Snowflake, activeCls: 'bg-white dark:bg-slate-900 text-emerald-700 dark:text-emerald-400 shadow-2xs ring-1 ring-emerald-200/90 dark:ring-emerald-800' },
    { id: 'newyear2027', label: 'New Year', icon: Sparkles, activeCls: 'bg-white dark:bg-slate-900 text-amber-700 dark:text-amber-300 shadow-2xs ring-1 ring-amber-300/90 dark:ring-amber-700' },
    { id: 'off', label: 'Off', icon: Ban, activeCls: 'bg-white dark:bg-slate-900 text-slate-900 dark:text-slate-100 shadow-2xs ring-1 ring-slate-200/80 dark:ring-slate-700' },
  ];

  return (
    <div
      role="radiogroup"
      aria-label="Seasonal theme"
      className={`grid grid-cols-2 sm:grid-cols-4 p-1 bg-slate-100 dark:bg-slate-800 rounded-lg border border-slate-200 dark:border-slate-700 gap-1 ${className}`}
    >
      {options.map(({ id, label, icon: Icon, activeCls }) => {
        const active = preference === id;
        return (
          <button
            key={id}
            type="button"
            role="radio"
            aria-checked={active}
            onClick={() => setSeasonalPreference(id)}
            className={`inline-flex items-center justify-center gap-1.5 py-1.5 px-2.5 rounded-md text-xs font-semibold transition-[background-color,color,box-shadow] duration-150 cursor-pointer whitespace-nowrap ${
              active
                ? activeCls
                : 'text-slate-600 dark:text-slate-300 hover:text-slate-900 dark:hover:text-white'
            }`}
          >
            <Icon className="w-3.5 h-3.5 shrink-0" />
            <span>{label}</span>
          </button>
        );
      })}
    </div>
  );
}

function SnowflakeGlyph({ size }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.1" strokeLinecap="round" aria-hidden="true">
      <line x1="12" y1="2" x2="12" y2="22" />
      <line x1="2" y1="12" x2="22" y2="12" />
      <line x1="4.9" y1="4.9" x2="19.1" y2="19.1" />
      <line x1="19.1" y1="4.9" x2="4.9" y2="19.1" />
    </svg>
  );
}

export function SeasonalSnowfall() {
  return (
    <div className="seasonal-snow-layer" aria-hidden="true">
      {SNOWFLAKES.map((flake) => (
        <span
          key={flake.id}
          className="seasonal-flake"
          style={{
            left: flake.left,
            opacity: flake.opacity,
            animationDuration: flake.dur,
            animationDelay: flake.delay,
            '--flake-drift': flake.drift,
          }}
        >
          {flake.crystal ? (
            <SnowflakeGlyph size={flake.size + 3} />
          ) : (
            <span
              className="block rounded-full bg-current"
              style={{ width: flake.size, height: flake.size }}
            />
          )}
        </span>
      ))}
    </div>
  );
}

function StarburstGlyph({ size = 12, className = '' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" className={className}>
      <path d="M12 1.5L14.5 9.5L22.5 12L14.5 14.5L12 22.5L9.5 14.5L1.5 12L9.5 9.5L12 1.5Z" />
    </svg>
  );
}

export function NewYearConfettiLayer() {
  return (
    <div className="seasonal-confetti-layer" aria-hidden="true">
      {NEW_YEAR_CONFETTI.map((piece) => (
        <span
          key={piece.id}
          className="seasonal-confetti"
          style={{
            left: piece.left,
            opacity: piece.opacity,
            color: piece.color,
            animationDuration: piece.dur,
            animationDelay: piece.delay,
            '--flake-drift': piece.drift,
          }}
        >
          {piece.shape === 'star' ? (
            <StarburstGlyph size={piece.size + 1} />
          ) : piece.shape === 'diamond' ? (
            <span
              className="block rotate-45 rounded-[1px]"
              style={{ width: piece.size, height: piece.size, backgroundColor: piece.color }}
            />
          ) : (
            <span
              className="block rounded-full"
              style={{ width: Math.max(3, Math.round(piece.size * 0.42)), height: piece.size + 4, backgroundColor: piece.color }}
            />
          )}
        </span>
      ))}
    </div>
  );
}

export function SeasonalLights({ className = '' }) {
  const { theme } = useSeasonal();
  if (!theme) return null;

  if (theme === 'newyear2027') {
    const sparks = Array.from({ length: 16 }, (_, i) => {
      const x = 42 + i * 74;
      const y = i % 2 === 0 ? 10 : 14;
      const palette = NEW_YEAR_SPARK_PALETTE[i % NEW_YEAR_SPARK_PALETTE.length];
      return { id: i, x, y, palette, delay: `${(i % 4) * 0.45}s`, large: i % 3 === 0 };
    });

    return (
      <div className={`seasonal-lights-bar ${className}`} aria-hidden="true">
        <svg viewBox="0 0 1200 24" preserveAspectRatio="xMidYMin slice" className="w-full h-5 block">
          <path
            d="M0 5 Q 74 18 148 5 T 296 5 T 444 5 T 592 5 T 740 5 T 888 5 T 1036 5 T 1200 5"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.2"
            className="text-amber-500/45 dark:text-amber-400/40"
          />
          {sparks.map((s) => (
            <g
              key={s.id}
              transform={`translate(${s.x}, ${s.y})`}
              className="seasonal-sparkle"
              style={{ animationDelay: s.delay, filter: `drop-shadow(0 0 4px ${s.palette.glow})` }}
            >
              {s.large ? (
                <path d="M0 -5 L1.4 -1.4 L5 0 L1.4 1.4 L0 5 L-1.4 1.4 L-5 0 L-1.4 -1.4 Z" fill={s.palette.fill} />
              ) : (
                <circle r="2.6" fill={s.palette.fill} />
              )}
            </g>
          ))}
        </svg>
      </div>
    );
  }

  const bulbs = Array.from({ length: 18 }, (_, i) => {
    const x = 35 + i * 66;
    const waveY = i % 2 === 0 ? 11 : 15;
    const palette = BULB_PALETTE[i % BULB_PALETTE.length];
    return { id: i, x, y: waveY, palette, delay: `${(i % 4) * 0.55}s` };
  });

  return (
    <div className={`seasonal-lights-bar ${className}`} aria-hidden="true">
      <svg viewBox="0 0 1200 26" preserveAspectRatio="xMidYMin slice" className="w-full h-5 block">
        <path
          d="M0 4 Q 66 20 132 6 T 264 6 T 396 6 T 528 6 T 660 6 T 792 6 T 924 6 T 1056 6 T 1200 6"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.5"
          className="text-emerald-800/55 dark:text-emerald-400/45"
        />
        {bulbs.map((b) => (
          <g key={b.id}>
            <rect x={b.x - 1.5} y={b.y - 5} width="3" height="3.5" rx="0.7" className="fill-slate-600 dark:fill-slate-400" />
            <circle
              cx={b.x}
              cy={b.y + 1}
              r="3.2"
              fill={b.palette.fill}
              className="seasonal-bulb"
              style={{ animationDelay: b.delay, filter: `drop-shadow(0 0 4px ${b.palette.glow})` }}
            />
          </g>
        ))}
      </svg>
    </div>
  );
}

export function SeasonalBrandIcon({ src, alt, className = 'w-8 h-8 rounded-lg', onError }) {
  const { theme } = useSeasonal();

  return (
    <span className="relative inline-flex shrink-0">
      <img src={src} alt={alt} onError={onError} className={className} />
      {theme === 'christmas' && (
        <svg
          viewBox="0 0 36 28"
          aria-hidden="true"
          className="pointer-events-none absolute -top-2.5 -right-2.5 w-7 h-6 drop-shadow-[0_1px_2px_rgba(15,23,42,0.28)] rotate-12"
        >
          <path d="M5 20 C7 8, 17 2, 28 11 L29 15 C22 14, 15 16, 10 21 Z" fill="#dc2626" />
          <path d="M8 14 C12 7, 19 4, 26 9 C20 8, 14 11, 10 17 Z" fill="#ef4444" opacity="0.6" />
          <rect x="3" y="18.5" width="21" height="5.5" rx="2.75" fill="#f8fafc" stroke="#e2e8f0" strokeWidth="0.9" />
          <circle cx="30" cy="14" r="3.4" fill="#f8fafc" stroke="#e2e8f0" strokeWidth="0.9" />
        </svg>
      )}
      {theme === 'newyear2027' && (
        <span
          aria-hidden="true"
          className="pointer-events-none absolute -top-2 -right-2 w-5 h-5 flex items-center justify-center text-amber-500 dark:text-amber-300 drop-shadow-[0_0_5px_rgba(245,158,11,0.55)] seasonal-sparkle"
        >
          <StarburstGlyph size={18} />
        </span>
      )}
    </span>
  );
}

function HollySprigIcon({ className = 'w-6 h-6' }) {
  return (
    <svg viewBox="0 0 36 32" aria-hidden="true" className={className}>
      <path d="M17 17 C11 10, 4 11, 2 18 C7 21, 12 21, 17 17 Z" fill="#059669" />
      <path d="M17 17 C12 13, 8 15, 5 18" stroke="#34d399" strokeWidth="1" fill="none" opacity="0.65" />
      <path d="M19 17 C25 10, 32 11, 34 18 C29 21, 24 21, 19 17 Z" fill="#047857" />
      <path d="M19 17 C24 13, 28 15, 31 18" stroke="#34d399" strokeWidth="1" fill="none" opacity="0.65" />
      <path d="M18 17 C15 8, 18 3, 18 3 C18 3, 21 8, 18 17 Z" fill="#10b981" />
      <circle cx="15" cy="19" r="3.2" fill="#dc2626" />
      <circle cx="21" cy="19" r="3.2" fill="#b91c1c" />
      <circle cx="18" cy="23.5" r="3.2" fill="#ef4444" />
      <circle cx="14.1" cy="18" r="0.9" fill="#fecaca" opacity="0.85" />
      <circle cx="20.1" cy="18" r="0.9" fill="#fecaca" opacity="0.85" />
      <circle cx="17.1" cy="22.5" r="0.9" fill="#fecaca" opacity="0.85" />
    </svg>
  );
}

function MiniPineTreeIcon({ className = 'w-5 h-5' }) {
  return (
    <svg viewBox="0 0 28 32" aria-hidden="true" className={className}>
      <path d="M14 2 L15.4 5.2 L18.8 5.5 L16.2 7.7 L17 11 L14 9.2 L11 11 L11.8 7.7 L9.2 5.5 L12.6 5.2 Z" fill="#f59e0b" />
      <path d="M14 8 L7 18 H10.5 L5.5 26 H22.5 L17.5 18 H21 Z" fill="#059669" />
      <path d="M14 8 L10.5 18 H14 V26 H22.5 L17.5 18 H21 Z" fill="#047857" opacity="0.55" />
      <rect x="12" y="26" width="4" height="4" rx="1" fill="#78350f" />
      <circle cx="11.5" cy="20.5" r="1.4" fill="#ef4444" />
      <circle cx="16.8" cy="22.2" r="1.4" fill="#fbbf24" />
      <circle cx="14.2" cy="15.2" r="1.2" fill="#38bdf8" />
    </svg>
  );
}

function FireworkBurstIcon({ className = 'w-6 h-6' }) {
  return (
    <svg viewBox="0 0 36 36" aria-hidden="true" className={className}>
      <g strokeLinecap="round" strokeWidth="2">
        <line x1="18" y1="3" x2="18" y2="9" stroke="#f59e0b" />
        <line x1="18" y1="27" x2="18" y2="33" stroke="#f59e0b" />
        <line x1="3" y1="18" x2="9" y2="18" stroke="#6366f1" />
        <line x1="27" y1="18" x2="33" y2="18" stroke="#6366f1" />
        <line x1="7.5" y1="7.5" x2="12" y2="12" stroke="#fbbf24" />
        <line x1="24" y1="24" x2="28.5" y2="28.5" stroke="#fbbf24" />
        <line x1="28.5" y1="7.5" x2="24" y2="12" stroke="#818cf8" />
        <line x1="12" y1="24" x2="7.5" y2="28.5" stroke="#818cf8" />
      </g>
      <circle cx="18" cy="18" r="3.2" fill="#f59e0b" />
      <circle cx="18" cy="18" r="1.4" fill="#fef3c7" />
      <circle cx="18" cy="6" r="1.2" fill="#fde047" />
      <circle cx="30" cy="18" r="1.2" fill="#a5b4fc" />
      <circle cx="6" cy="18" r="1.2" fill="#a5b4fc" />
      <circle cx="18" cy="30" r="1.2" fill="#fde047" />
    </svg>
  );
}

export function SeasonalGreetingBanner() {
  const { theme, countdownLabel } = useSeasonal();
  if (!theme) return null;

  if (theme === 'newyear2027') {
    return (
      <div className="seasonal-newyear-banner rounded-xl px-4 py-3 flex flex-wrap items-center justify-between gap-3 border border-amber-300/80 dark:border-amber-700/60">
        <div className="flex items-center gap-3 min-w-0">
          <span className="w-9 h-9 rounded-lg bg-white/90 dark:bg-slate-900/80 border border-amber-200/80 dark:border-amber-700/60 flex items-center justify-center shrink-0">
            <FireworkBurstIcon className="w-6 h-6" />
          </span>
          <div className="min-w-0">
            <div className="text-sm font-bold text-slate-900 dark:text-slate-100 leading-snug flex flex-wrap items-center gap-2">
              <span>Happy New Year 2027</span>
            </div>
            <div className="text-xs text-slate-600 dark:text-slate-300 mt-0.5 flex flex-wrap items-center gap-1.5">
              <span>Cheers to a bright, balanced year ahead for the entire team</span>
              {countdownLabel && (
                <>
                  <span aria-hidden="true" className="text-slate-400 dark:text-slate-500">·</span>
                  <span className="font-semibold text-amber-700 dark:text-amber-300 font-mono-tabular">{countdownLabel}</span>
                </>
              )}
            </div>
          </div>
        </div>
        <div className="hidden sm:flex items-center gap-1.5 shrink-0" aria-hidden="true">
          <span className="font-mono-tabular text-sm font-extrabold tracking-tight text-amber-700 dark:text-amber-300">2027</span>
          <StarburstGlyph size={16} className="text-indigo-500 dark:text-indigo-300 seasonal-sparkle" />
        </div>
      </div>
    );
  }

  return (
    <div className="seasonal-banner rounded-xl px-4 py-3 flex flex-wrap items-center justify-between gap-3 border border-emerald-200/80 dark:border-emerald-800/70">
      <div className="flex items-center gap-3 min-w-0">
        <span className="w-9 h-9 rounded-lg bg-white/85 dark:bg-slate-900/75 border border-emerald-200/70 dark:border-emerald-700/60 flex items-center justify-center shrink-0">
          <HollySprigIcon className="w-6 h-6" />
        </span>
        <div className="min-w-0">
          <div className="text-sm font-bold text-slate-900 dark:text-slate-100 leading-snug">
            Merry Christmas &amp; Happy Holidays
          </div>
          <div className="text-xs text-slate-600 dark:text-slate-300 mt-0.5 flex flex-wrap items-center gap-1.5">
            <span>Wishing the entire team a joyful holiday season</span>
            {countdownLabel && (
              <>
                <span aria-hidden="true" className="text-slate-400 dark:text-slate-500">·</span>
                <span className="font-semibold text-red-700 dark:text-rose-300 font-mono-tabular">{countdownLabel}</span>
              </>
            )}
          </div>
        </div>
      </div>
      <div className="hidden sm:flex items-center gap-1.5 shrink-0" aria-hidden="true">
        <MiniPineTreeIcon className="w-6 h-6" />
      </div>
    </div>
  );
}

export function SeasonalSidebarNote({ compact = false }) {
  const { theme, countdownLabel } = useSeasonal();
  if (!theme) return null;

  if (theme === 'newyear2027') {
    if (compact) {
      return (
        <div className="flex justify-center py-1" title="Happy New Year 2027" aria-hidden="true">
          <FireworkBurstIcon className="w-5 h-5" />
        </div>
      );
    }

    return (
      <div className="seasonal-newyear-sidebar px-2.5 py-2 rounded-lg border border-amber-300/75 dark:border-amber-700/60 flex items-center gap-2">
        <FireworkBurstIcon className="w-5 h-5 shrink-0" />
        <div className="min-w-0">
          <div className="text-[11px] font-bold text-amber-800 dark:text-amber-200 truncate leading-tight">Happy New Year</div>
          <div className="text-[10px] font-mono-tabular text-indigo-700 dark:text-indigo-300 truncate">2027</div>
        </div>
      </div>
    );
  }

  if (compact) {
    return (
      <div className="flex justify-center py-1" title={`Merry Christmas · ${countdownLabel}`} aria-hidden="true">
        <MiniPineTreeIcon className="w-5 h-5" />
      </div>
    );
  }

  return (
    <div className="seasonal-sidebar-card px-2.5 py-2 rounded-lg border border-red-200/75 dark:border-rose-900/60 flex items-center gap-2">
      <MiniPineTreeIcon className="w-5 h-5 shrink-0" />
      <div className="min-w-0">
        <div className="text-[11px] font-bold text-red-800 dark:text-rose-200 truncate leading-tight">Season&apos;s Greetings</div>
        {countdownLabel && (
          <div className="text-[10px] font-mono-tabular text-emerald-800 dark:text-emerald-300 truncate">{countdownLabel}</div>
        )}
      </div>
    </div>
  );
}

export function SeasonalAuthAccent() {
  const { theme, countdownLabel } = useSeasonal();
  if (!theme) return null;

  if (theme === 'newyear2027') {
    return (
      <div className="flex items-center justify-center gap-2 text-xs text-slate-600 dark:text-slate-300">
        <FireworkBurstIcon className="w-5 h-5 shrink-0" />
        <span className="font-semibold text-amber-700 dark:text-amber-300">Happy New Year</span>
        <span aria-hidden="true" className="text-slate-400 dark:text-slate-500">·</span>
        <span className="font-mono-tabular font-semibold text-indigo-700 dark:text-indigo-300">2027</span>
      </div>
    );
  }

  return (
    <div className="flex items-center justify-center gap-2 text-xs text-slate-600 dark:text-slate-300">
      <HollySprigIcon className="w-5 h-5 shrink-0" />
      <span className="font-semibold text-red-700 dark:text-rose-300">Merry Christmas</span>
      {countdownLabel && (
        <>
          <span aria-hidden="true" className="text-slate-400 dark:text-slate-500">·</span>
          <span className="font-mono-tabular text-emerald-700 dark:text-emerald-400">{countdownLabel}</span>
        </>
      )}
    </div>
  );
}
