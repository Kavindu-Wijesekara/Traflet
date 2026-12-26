export interface XY { x: number; y: number }

/** Tangents for a monotone cubic: smooth, and never beyond the readings. */
export function tangents(p: XY[]): number[] {
  const n = p.length;
  if (n < 2) return p.map(() => 0);
  const slope: number[] = [];
  for (let i = 0; i < n - 1; i++) {
    const dx = p[i + 1].x - p[i].x;
    slope.push(dx > 0 ? (p[i + 1].y - p[i].y) / dx : 0);
  }
  const m = [slope[0]];
  for (let i = 1; i < n - 1; i++) {
    const a = slope[i - 1];
    const b = slope[i];
    m.push(a * b <= 0 ? 0 : (2 * a * b) / (a + b));
  }
  m.push(slope[n - 2]);
  return m;
}

/** Height of the curve at `x`, clamped to its ends. */
export function valueAt(p: XY[], m: number[], x: number): number {
  if (!p.length) return 0;
  if (x <= p[0].x) return p[0].y;
  const last = p.length - 1;
  if (x >= p[last].x) return p[last].y;
  let i = 0;
  while (p[i + 1].x < x) i++;
  const h = p[i + 1].x - p[i].x;
  const t = (x - p[i].x) / h;
  const t2 = t * t;
  const t3 = t2 * t;
  return (
    (2 * t3 - 3 * t2 + 1) * p[i].y + (t3 - 2 * t2 + t) * h * m[i] +
    (-2 * t3 + 3 * t2) * p[i + 1].y + (t3 - t2) * h * m[i + 1]
  );
}

/** Byte range above and below the baseline. One scale for both, and the
 *  smaller side always keeps a visible strip. */
export function extents(down: number, up: number, floor: number): { down: number; up: number } {
  const d = Math.max(down, floor);
  const u = Math.max(up, d * 0.22);
  return { down: Math.max(d, u * 0.22), up: u };
}
