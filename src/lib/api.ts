import { invoke } from "@tauri-apps/api/core";

export type AccountMeta = {
  id: string;
  label: string | null;
  baseUrl: string;
  email: string;
  displayName: string;
  avatarUrl: string | null;
};
export type AccountsState = {
  activeId: string | null;
  accounts: AccountMeta[];
};

export type Person = { accountId: string; name: string; avatar: string | null };
export type Board = { id: number; name: string; project: string | null };
export type SprintInfo = { id: number; name: string; state: string; start: string | null; end: string | null };
export type Kpi = {
  hours: number;
  points: number;
  pointsDone: number;
  hoursPerPoint: number | null;
  issueCount: number;
  pointsWithoutTime: number | null;
};
export type PersonStats = { person: Person; hours: number; points: number; hoursPerPoint: number | null; issueCount: number };
export type SprintStats = { id: number; name: string; hours: number; points: number; pointsDone: number; hoursPerPoint: number | null };
export type Flag = "overrun" | "pointsNoTime" | "timeNoPoints";
export type IssueRow = {
  key: string;
  summary: string;
  status: string;
  done: boolean;
  sprint: string;
  assignee: Person | null;
  points: number | null;
  hours: number;
  hoursPerPoint: number | null;
  contributors: { person: Person; hours: number }[];
  flags: Flag[];
};
export type Dashboard = { kpi: Kpi; people: PersonStats[]; sprints: SprintStats[]; issues: IssueRow[] };

export const api = {
  listAccounts: () => invoke<AccountsState>("list_accounts"),
  addAccount: (baseUrl: string, email: string, token: string, label?: string | null) =>
    invoke<AccountsState>("add_account", { baseUrl, email, token, label: label ?? null }),
  switchAccount: (id: string) => invoke<AccountsState>("switch_account", { id }),
  renameAccount: (id: string, label: string | null) => invoke<AccountsState>("rename_account", { id, label }),
  removeAccount: (id: string) => invoke<AccountsState>("remove_account", { id }),
  listBoards: () => invoke<Board[]>("list_boards"),
  listSprints: (boardId: number) => invoke<SprintInfo[]>("list_sprints", { boardId }),
  loadDashboard: (sprintIds: number[], datesOnly: boolean, person: string | null) =>
    invoke<Dashboard>("load_dashboard", { sprintIds, datesOnly, person }),
  refresh: () => invoke<void>("refresh"),
};

export const isAuthError = (e: unknown) => String(e).startsWith("AUTH:");
export const formatAuthError = (e: unknown) => {
  const s = String(e);
  return s.startsWith("AUTH:") ? `${s.replace(/^AUTH:\s*/, "")}. Vérifie l'e-mail et le token.` : s;
};

export const formatHost = (url: string) => url.replace(/^https?:\/\//, "").replace(/\/+$/, "");

const num = new Intl.NumberFormat("fr-FR", { maximumFractionDigits: 1 });
export const fmt = (n: number | null | undefined) => (n == null ? "—" : num.format(n));
export const fmtHours = (h: number) => `${num.format(h)} h`;
const day = new Intl.DateTimeFormat("fr-FR", { day: "numeric", month: "short" });
export const fmtDay = (iso: string | null) => (iso ? day.format(new Date(iso)) : "…");
export const initials = (name: string) =>
  name
    .trim()
    .split(/\s+/)
    .map((w) => w[0] ?? "")
    .slice(0, 2)
    .join("")
    .toUpperCase() || "?";
