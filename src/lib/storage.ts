//! Per-account scoped localStorage helpers.
//! Purely UI convenience (selected board, sprints, filters) — never stores secrets.

const prefix = (accountId: string) => `jilog:v2:${accountId}:`;

export function rememberFor(accountId: string, key: string, value: unknown): void {
  try {
    localStorage.setItem(`${prefix(accountId)}${key}`, JSON.stringify(value));
  } catch {
    // Storage may be unavailable or full; ignore gracefully.
  }
}

export function recallFor<T>(accountId: string, key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(`${prefix(accountId)}${key}`);
    if (raw == null) return fallback;
    const parsed = JSON.parse(raw);
    return parsed ?? fallback;
  } catch {
    return fallback;
  }
}

export function clearAccountStorage(accountId: string): void {
  try {
    const p = prefix(accountId);
    const toRemove: string[] = [];
    for (let i = 0; i < localStorage.length; i++) {
      const k = localStorage.key(i);
      if (k && k.startsWith(p)) toRemove.push(k);
    }
    for (const k of toRemove) localStorage.removeItem(k);
  } catch {
    // Ignore storage errors.
  }
}
