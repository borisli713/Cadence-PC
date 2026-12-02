const FORMULA_PREFIX_RE = /^[ \t\r\n]*[=+\-@]/;
const CONTROL_PREFIX_RE = /^[\t\r\n]/;

export function sanitizeCsvFormula(value: unknown): string {
  const raw = value == null ? '' : String(value);
  if (FORMULA_PREFIX_RE.test(raw) || CONTROL_PREFIX_RE.test(raw)) {
    return `'${raw}`;
  }
  return raw;
}

export function escapeCsvCell(value: unknown): string {
  const neutralized = sanitizeCsvFormula(value);
  const safe = neutralized.replace(/"/g, '""');
  if (
    safe.includes(',') ||
    safe.includes('"') ||
    safe.includes('\n') ||
    safe.includes('\r') ||
    safe.startsWith("'")
  ) {
    return `"${safe}"`;
  }
  return safe;
}
