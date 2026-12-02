import type {
    AdjustRatingResult,
    AdminAccount,
    AdminAccountCreateResult,
    AdminAccountList,
    AdminLoginResult,
    AdminRole,
    AdminSession,
    AdminUser,
    AuditEntry,
    DeadLetterPage,
    DryRunJob,
    GameSetting,
    InviteCodePage,
    InviteCodeStatus,
    InviteCreateResult,
    MatchPage,
    Overview,
    ReconciliationReport,
    RuleDeploy,
    RuleParseResult,
    RulesPage,
    RuleVersion,
    UserPage,
    UserStatus,
} from "./types";

const TOKEN_KEY = "gf.admin.token";
const API_BASE = (import.meta.env.VITE_API_BASE ?? "/api").replace(/\/$/, "");

export class ApiError extends Error {
  readonly status: number;
  readonly reason: string;
  readonly payload: unknown;

  constructor(status: number, reason: string, message: string, payload: unknown = null) {
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.reason = reason;
    this.payload = payload;
  }
}

export function getToken(): string {
  return sessionStorage.getItem(TOKEN_KEY) ?? "";
}

export function setToken(token: string): void {
  sessionStorage.setItem(TOKEN_KEY, token);
}

export function clearToken(): void {
  sessionStorage.removeItem(TOKEN_KEY);
}

interface RequestOptions {
  method?: "GET" | "POST" | "PATCH" | "PUT" | "DELETE";
  body?: unknown;
  query?: Record<string, string | number | undefined>;
}

async function request<T>(path: string, options: RequestOptions = {}): Promise<T> {
  const token = getToken();
  const url = new URL(API_BASE + path, window.location.origin);
  for (const [key, value] of Object.entries(options.query ?? {})) {
    if (value !== undefined && value !== "") {
      url.searchParams.set(key, String(value));
    }
  }

  let response: Response;
  try {
    response = await fetch(url.toString(), {
      method: options.method ?? "GET",
      headers: {
        ...(options.body === undefined ? {} : { "content-type": "application/json" }),
        ...(token ? { authorization: `Bearer ${token}` } : {}),
      },
      body: options.body === undefined ? undefined : JSON.stringify(options.body),
    });
  } catch {
    throw new ApiError(0, "NETWORK", "连接不到服务端，请确认接口服务已启动。");
  }

  const text = await response.text();
  let payload: unknown = null;
  if (text) {
    try {
      payload = JSON.parse(text);
    } catch {
      payload = null;
    }
  }

  if (!response.ok) {
    const reason =
      payload && typeof payload === "object" && "reason" in payload
        ? String((payload as { reason: unknown }).reason)
        : "";
    if (response.status === 401 && reason === "ADMIN_UNAUTHORIZED") {
      clearToken();
      window.dispatchEvent(new CustomEvent("gf-admin-unauthorized"));
    }
    throw new ApiError(response.status, reason, describeError(response.status, reason), payload);
  }
  return payload as T;
}

function describeError(status: number, reason: string): string {
  switch (reason) {
    case "ADMIN_DISABLED":
      return "服务端未配置运营后台令牌（GF_ADMIN_TOKEN），后台接口处于关闭状态。";
    case "ADMIN_UNAUTHORIZED":
      return "管理令牌无效或已变更，请重新登录。";
    case "USER_NOT_FOUND":
      return "玩家不存在，可能已被删除或数据已刷新。";
    case "USER_STATUS_INVALID":
      return "用户状态不合法，仅支持启用 / 禁用。";
    case "GAME_NAME_INVALID":
      return "玩法名称需为 1–24 个字符。";
    case "GAME_MODE_INVALID":
      return "模式取值不合法，仅支持休闲、排位、混合。";
    case "GAME_MODES_REQUIRED":
      return "启用玩法时至少要保留一个模式。";
    case "NEXT_DEAL_INVALID":
      return "续局间隔需在 1 秒到 10 分钟之间。";
    case "GAME_NOT_FOUND":
      return "玩法不存在。";
    case "STORAGE_UNAVAILABLE":
      return "存储层暂时不可用，请稍后重试。";
    case "RULE_VERSION_INVALID":
      return "版本号需为 1–64 位，只允许字母、数字、点、下划线与短横线。";
    case "RULE_VERSION_EXISTS":
      return "该版本号已注册，请换一个版本号后重新提交。";
    case "RULE_YAML_INVALID":
      return "规则集 YAML 解析失败，请检查结构或字段拼写。";
    case "RULE_SOURCE_INVALID":
      return "规则集源码为空或超过 512 KB。";
    case "RULESET_SEATS_MISMATCH":
      return "规则集座位数必须与服务端四人桌一致。";
    case "RULE_VALIDATION_FAILED":
      return "规则集未通过 L1/L2 校验，已拒绝注册。";
    case "RULE_VERSION_NOT_FOUND":
      return "规则集版本不存在，可能已被其他操作改变。";
    case "RULE_GATE_NOT_PASSED":
      return "该版本尚未通过 L1–L4 dry-run，不能灰度或全量。";
    case "RULE_ALREADY_FULL":
      return "该版本已经是当前全量版本。";
    case "RULE_RETIRED":
      return "该版本已下线，不能再灰度或全量；请基于它注册新版本。";
    case "CANARY_PERCENT_INVALID":
      return "灰度比例需在 1%–50% 之间。";
    case "NOTHING_TO_ROLLBACK":
      return "当前没有可回滚的规则集发布记录。";
    case "DRY_RUN_IN_PROGRESS":
      return "该版本已有 dry-run 在跑，请等它结束。";
    case "DRY_RUN_NOT_FOUND":
      return "dry-run 任务不存在或服务端已重启，报告已丢失。";
    case "INVITE_NOTE_TOO_LONG":
      return "备注最多 40 字。";
    case "INVITE_STATUS_INVALID":
      return "邀请码状态取值不合法。";
    case "INVITE_CODE_UNKNOWN":
      return "邀请码不存在，请核对后重试。";
    case "INVITE_CODE_EXPIRED":
      return "邀请码已过期（有效期 7 天），请让运营重新发一个。";
    case "INVITE_CODE_USED":
      return "邀请码已被使用；一码一用，请换一个。";
    case "ADMIN_FORBIDDEN":
      return "当前角色没有该操作权限。";
    case "REPLAY_NOT_FOUND":
      return "没有这桌的回放：场次不存在或服务端已重启、房间已释放。";
    case "REPLAY_NOT_FINISHED":
      return "这局还没结束，结束后才能导出回放。";
    case "REPLAY_FAILED":
      return "回放包构建失败，请让研发看服务端日志。";
    case "ADMIN_LOGIN_FAILED":
      return "手机号或动态码不正确。";
    case "ADMIN_TOTP_INVALID":
      return "动态码不正确或已过期，请用验证器重新取一个。";
    case "ADMIN_ACCOUNT_DISABLED":
      return "该后台账号已被停用，请联系管理员。";
    case "ACCOUNT_PHONE_EXISTS":
      return "这个手机号已经有后台账号了；一个手机号只能建一个。";
    case "ACCOUNT_ROLE_INVALID":
      return "角色只能是管理员、研发或只读。";
    case "ACCOUNT_STATUS_INVALID":
      return "账号状态只能是启用或停用。";
    case "ACCOUNT_NAME_INVALID":
      return "显示名需为 1–24 个字符。";
    case "ACCOUNT_NOT_FOUND":
      return "账号不存在，可能已被移除。";
    case "LAST_ADMIN_PROTECTED":
      return "这是最后一个启用中的管理员，不能再停用或降级。";
    default:
      if (status === 401) return "登录已失效，请重新登录。";
      if (status === 503) return "服务暂不可用，请稍后重试。";
      return `请求失败（HTTP ${status}${reason ? ` · ${reason}` : ""}）。`;
  }
}

/**
 * 下载后台回放包：`fetch` 直接取二进制，因为 zip 不能走 JSON 那条 `request`。
 * 失败时仍按统一 reason 文案报错，401 与页面其它地方一样清令牌。
 */
export async function downloadAdminReplay(matchId: string): Promise<void> {
  const token = getToken();
  const url = `${API_BASE}/admin/replays/${encodeURIComponent(matchId)}`;
  let response: Response;
  try {
    response = await fetch(url, {
      headers: token ? { authorization: `Bearer ${token}` } : {},
    });
  } catch {
    throw new ApiError(0, "NETWORK", "连接不到服务端，请确认接口服务已启动。");
  }
  if (!response.ok) {
    let reason = "";
    let payload: unknown = null;
    try {
      payload = await response.json();
      if (payload && typeof payload === "object" && "reason" in payload) {
        reason = String((payload as { reason: unknown }).reason);
      }
    } catch {
      reason = "";
    }
    if (response.status === 401) {
      clearToken();
      window.dispatchEvent(new CustomEvent("gf-admin-unauthorized"));
    }
    throw new ApiError(response.status, reason, describeError(response.status, reason), payload);
  }
  const blob = await response.blob();
  const objectUrl = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = objectUrl;
  link.download = `${matchId}-replay.zip`;
  document.body.append(link);
  link.click();
  link.remove();
  URL.revokeObjectURL(objectUrl);
}

export const adminApi = {
  login(phone: string, code: string): Promise<AdminLoginResult> {
    return request<AdminLoginResult>("/admin/auth/login", {
      method: "POST",
      body: { phone, code },
    });
  },

  accounts(): Promise<AdminAccountList> {
    return request<AdminAccountList>("/admin/accounts");
  },

  createAccount(body: {
    phone: string;
    displayName: string;
    role: AdminRole;
  }): Promise<AdminAccountCreateResult> {
    return request<AdminAccountCreateResult>("/admin/accounts", {
      method: "POST",
      body,
    });
  },

  patchAccount(
    accountId: string,
    patch: {
      role?: AdminRole;
      status?: "active" | "disabled";
      displayName?: string;
      resetTotp?: boolean;
    },
  ): Promise<{
    ok: boolean;
    account: AdminAccount;
    totpSecret?: string;
    otpauthUrl?: string;
  }> {
    return request(`/admin/accounts/${encodeURIComponent(accountId)}`, {
      method: "PATCH",
      body: patch,
    });
  },

  deleteAccount(accountId: string): Promise<{ ok: boolean; account: AdminAccount }> {
    return request(`/admin/accounts/${encodeURIComponent(accountId)}`, {
      method: "DELETE",
    });
  },

  session(): Promise<AdminSession> {
    return request<AdminSession>("/admin/session");
  },

  overview(): Promise<Overview> {
    return request<Overview>("/admin/overview");
  },

  users(params: {
    keyword: string;
    status: UserStatus | "";
    page: number;
    pageSize: number;
  }): Promise<UserPage> {
    return request<UserPage>("/admin/users", { query: params });
  },

  updateUser(
    playerId: string,
    patch: { status?: UserStatus; kick?: boolean; reason?: string },
  ): Promise<{ ok: boolean; user: AdminUser; kicked: boolean; kickEpoch: number | null }> {
    return request(`/admin/users/${encodeURIComponent(playerId)}`, {
      method: "PATCH",
      body: patch,
    });
  },

  adjustUserRating(
    playerId: string,
    delta: number,
    reason: string,
  ): Promise<AdjustRatingResult> {
    return request(`/admin/users/${encodeURIComponent(playerId)}/rating`, {
      method: "POST",
      body: { delta, reason },
    });
  },

  deadLetters(params: {
    includeResolved: boolean;
    page: number;
    pageSize: number;
  }): Promise<DeadLetterPage> {
    return request<DeadLetterPage>("/admin/dead-letters", {
      query: {
        includeResolved: params.includeResolved ? "true" : "false",
        page: params.page,
        pageSize: params.pageSize,
      },
    });
  },

  retryDeadLetter(
    settlementId: string,
  ): Promise<{ ok: boolean; settlementId: string; roundNo: number; resolvedAtMs: number }> {
    return request(
      `/admin/dead-letters/${encodeURIComponent(settlementId)}/retry`,
      { method: "POST" },
    );
  },

  createInviteCode(note: string): Promise<InviteCreateResult> {
    return request<InviteCreateResult>("/admin/invite-codes", {
      method: "POST",
      body: { note },
    });
  },

  inviteCodes(params: {
    status: InviteCodeStatus | "all";
    page: number;
    pageSize: number;
  }): Promise<InviteCodePage> {
    return request<InviteCodePage>("/admin/invite-codes", { query: params });
  },

  games(): Promise<{ items: GameSetting[] }> {
    return request("/admin/games");
  },

  saveGame(
    gameId: string,
    payload: Pick<GameSetting, "displayName" | "enabled" | "modes" | "nextDealMs">,
  ): Promise<{ ok: boolean; game: GameSetting }> {
    return request(`/admin/games/${encodeURIComponent(gameId)}`, {
      method: "PUT",
      body: payload,
    });
  },

  matches(page: number, pageSize: number): Promise<MatchPage> {
    return request("/admin/matches", { query: { page, pageSize } });
  },

  rulesets(): Promise<RulesPage> {
    return request("/admin/rulesets");
  },

  registerRule(
    version: string,
    sourceYaml: string,
  ): Promise<{ ok: boolean; rule: RuleVersion }> {
    return request("/admin/rulesets", {
      method: "POST",
      body: { version, sourceYaml },
    });
  },

  /** 源码 → 积木：服务端解析 YAML 并跑 L1/L2，前端不常驻 YAML 解析器。 */
  parseRuleSource(sourceYaml: string): Promise<RuleParseResult> {
    return request("/admin/rulesets/parse", {
      method: "POST",
      body: { sourceYaml },
    });
  },

  dryRunRule(version: string): Promise<{ ok: boolean; job: DryRunJob }> {
    return request(`/admin/rulesets/${encodeURIComponent(version)}/dry-run`, {
      method: "POST",
    });
  },

  dryRunJob(jobId: string): Promise<{ ok: boolean; job: DryRunJob }> {
    return request(`/admin/rulesets/dry-runs/${encodeURIComponent(jobId)}`);
  },

  canaryRule(
    version: string,
    percent: number,
  ): Promise<{ ok: boolean; rule: RuleVersion; deploy: RuleDeploy }> {
    return request(`/admin/rulesets/${encodeURIComponent(version)}/canary`, {
      method: "POST",
      body: { percent },
    });
  },

  promoteRule(
    version: string,
  ): Promise<{ ok: boolean; rule: RuleVersion; deploy: RuleDeploy }> {
    return request(`/admin/rulesets/${encodeURIComponent(version)}/promote`, {
      method: "POST",
    });
  },

  rollbackRules(): Promise<{ ok: boolean; deploy: RuleDeploy; activeFullVersion: string }> {
    return request("/admin/rulesets/rollback", { method: "POST" });
  },

  reconciliation(): Promise<ReconciliationReport> {
    return request("/admin/reconciliation");
  },

  audits(): Promise<{ items: AuditEntry[] }> {
    return request("/admin/audits");
  },
};
