import type {
    AdjustRatingResult,
    AdminSession,
    AdminUser,
    AuditEntry,
    DeadLetterPage,
    DryRunJob,
    GameSetting,
    MatchPage,
    Overview,
    RuleDeploy,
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
    default:
      if (status === 401) return "登录已失效，请重新登录。";
      if (status === 503) return "服务暂不可用，请稍后重试。";
      return `请求失败（HTTP ${status}${reason ? ` · ${reason}` : ""}）。`;
  }
}

export const adminApi = {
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

  audits(): Promise<{ items: AuditEntry[] }> {
    return request("/admin/audits");
  },
};
