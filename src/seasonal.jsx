import { useEffect, useMemo, useState } from 'react';
import {
  getSeasonalCountdownLabel,
  isSeasonalActiveAt,
  MAX_TIMEOUT_MS,
  SEASONAL_END_MS,
  SEASONAL_PEAK_START_MS,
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

export function SeasonalProvider({ children }) {
  const [nowMs, setNowMs] = useState(() => Date.now());
  const isActive = isSeasonalActiveAt(nowMs);

  useEffect(() => {
    if (typeof document !== 'undefined') {
      document.documentElement.classList.toggle('seasonal-active', isActive);
    }
    return () => {
      if (typeof document !== 'undefined') {
        document.documentElement.classList.remove('seasonal-active');
      }
    };
  }, [isActive]);

  useEffect(() => {
    if (!isActive) return undefined;

    let timerId = null;

    const scheduleNextCheck = () => {
      const current = Date.now();
      if (!isSeasonalActiveAt(current)) {
        setNowMs(current);
        return;
      }
      const nextBoundary = current < SEASONAL_PEAK_START_MS ? SEASONAL_PEAK_START_MS : SEASONAL_END_MS;
      const msToBoundary = Math.max(250, nextBoundary - current + 50);
      const delay = Math.min(msToBoundary, MAX_TIMEOUT_MS);
      timerId = window.setTimeout(() => {
        const tick = Date.now();
        setNowMs(tick);
        if (isSeasonalActiveAt(tick)) scheduleNextCheck();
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
  }, [isActive]);

  const value = useMemo(
    () => ({
      isActive,
      countdownLabel: isActive ? getSeasonalCountdownLabel(nowMs) : '',
    }),
    [isActive, nowMs],
  );

  return (
    <SeasonalContext.Provider value={value}>
      {isActive && <SeasonalSnowfall />}
      {children}
    </SeasonalContext.Provider>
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

export function SeasonalLights({ className = '' }) {
  const { isActive } = useSeasonal();
  if (!isActive) return null;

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
  const { isActive } = useSeasonal();

  return (
    <span className="relative inline-flex shrink-0">
      <img src={src} alt={alt} onError={onError} className={className} />
      {isActive && (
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

export function SeasonalGreetingBanner() {
  const { isActive, countdownLabel } = useSeasonal();
  if (!isActive) return null;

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
  const { isActive, countdownLabel } = useSeasonal();
  if (!isActive) return null;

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
  const { isActive, countdownLabel } = useSeasonal();
  if (!isActive) return null;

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
