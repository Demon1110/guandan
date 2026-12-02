export type UserStatus = "active" | "disabled";

export type InviteCodeStatus = "active" | "used" | "revoked";

export interface InviteCode {
  code: string;
  createdBy: string;
  createdAtMs: number;
  usedBy: string | null;
  usedAtMs: number | null;
  expiresAtMs: number;
  status: InviteCodeStatus;
}

export interface InviteCodePage {
  items: InviteCode[];
  total: number;
  page: number;
  pageSize: number;
}

export interface InviteCreateResult {
  ok: boolean;
  code: string;
  createdAtMs: number;
  expiresAtMs: number;
  createdBy: string;
}

export interface AdminSession {
  ok: boolean;
  gameId: string;
  rulesetVersion: string;
  serverTimeMs: number;
  actor: string;
  role: AdminRole;
  accountId: string | null;
}

export type AdminRole = "admin" | "researcher" | "readonly";

export interface AdminAccount {
  id: string;
  phoneTail4: string;
  displayName: string;
  role: AdminRole;
  status: "active" | "disabled";
  createdBy: string;
  createdAtMs: number;
  lastLoginAtMs: number | null;
}

export interface AdminAccountList {
  items: AdminAccount[];
}

export interface AdminAccountCreateResult {
  ok: boolean;
  account: AdminAccount;
  totpSecret: string;
  otpauthUrl: string;
}

export interface AdminLoginResult {
  token: string;
  expiresAtMs: number;
  role: AdminRole;
  displayName: string;
  phoneTail4: string;
}

export interface Overview {
  generatedAtMs: number;
  users: {
    total: number;
    active: number;
    disabled: number;
    recent24h: number;
  };
  matches: {
    total: number;
    recent24h: number;
    rounds: number;
    activeRooms: number;
  };
  game: {
    gameId: string;
    displayName: string;
    enabled: boolean;
    modes: string[];
    nextDealMs: number;
  };
  storage: {
    postgres: boolean;
    redis: boolean;
  };
  uptimeMs: number;
}

export interface AdminUser {
  playerId: string;
  nickname: string;
  phoneTail4: string;
  status: UserStatus;
  createdAtMs: number;
}

export interface UserPage {
  items: AdminUser[];
  total: number;
  page: number;
  pageSize: number;
}

export interface AdjustRatingResult {
  ok: boolean;
  playerId: string;
  gameId: string;
  previousRating: number | null;
  rating: number;
  delta: number;
}

export interface DeadLetter {
  settlementId: string;
  matchId: string;
  roundNo: number;
  retries: number;
  failedAtMs: number;
  resolvedAtMs: number | null;
  payload: Record<string, unknown>;
}

export interface DeadLetterPage {
  items: DeadLetter[];
  total: number;
  page: number;
  pageSize: number;
}

export interface GameSetting {
  gameId: string;
  displayName: string;
  enabled: boolean;
  modes: string[];
  nextDealMs: number;
  rulesetVersion: string;
  seats: number;
  updatedAtMs: number;
}

export interface AdminMatch {
  matchId: string;
  gameId: string;
  matchType: string;
  winnerTeam: number | null;
  endReason: string | null;
  seatsCount: number;
  startedAtMs: number;
  endedAtMs: number | null;
}

export interface MatchPage {
  items: AdminMatch[];
  total: number;
  page: number;
  pageSize: number;
}

export interface RuleFinding {
  level: string;
  code: string;
  severity: string;
  location: string;
  message: string;
}

export interface RuleValidation {
  ok: boolean;
  canaryEligible: boolean;
  ranLevels: string[];
  findings: RuleFinding[];
  ranAtMs: number;
}

/** 服务端 `/admin/rulesets/parse` 的返回：规范化 JSON + L1/L2 结论。 */
export interface RuleParseResult {
  blocks: Record<string, unknown>;
  rulesetId: string;
  validation: RuleValidation;
}

export interface RuleVersion {
  version: string;
  rulesetId: string;
  sourceYaml: string;
  status: "draft" | "canary" | "full" | "retired";
  canaryPercent: number;
  validation: RuleValidation;
  createdAtMs: number;
  updatedAtMs: number;
}

export interface DryRunJob {
  jobId: string;
  version: string;
  status: "running" | "done" | "failed";
  startedAtMs: number;
  finishedAtMs: number | null;
  validation: RuleValidation | null;
  error: string | null;
}

export interface RuleDeploy {
  fullVersion: string | null;
  canaryVersion: string | null;
  canaryPercent: number;
  previousFull: string | null;
  updatedAtMs: number;
}

export interface RulesPage {
  items: RuleVersion[];
  deploy: RuleDeploy;
  builtinVersion: string;
  activeFullVersion: string;
}

export interface AuditEntry {
  auditId: string;
  action: string;
  target: string;
  actor: string;
  detail: Record<string, unknown>;
  createdAtMs: number;
}

/** §6.6 对账报表：三类表条数与差异，只比条数、不做业务勾兑。 */
export interface ReconciliationReport {
  settlementEvents: number;
  roundRecords: number;
  deadLettersPending: number;
  difference: number;
  balanced: boolean;
  generatedAtMs: number;
}
