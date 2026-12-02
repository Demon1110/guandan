/**
 * 积木树 ↔ RuleSet 源码（§2.1 / C9 / A17 / D7）。
 *
 * 设计口径：
 * - 积木是主视图，源码是高级视图，读写同一份 RuleSet；
 * - **不承诺无损往返**：本模块只保证“积木覆盖的字段”字段级等价，
 *   未覆盖的顶层键原样放进 `residual`，导出时原样带回（避免静默丢字段）；
 * - 非法结构在积木层造不出来：`assertValidBlocks` 在导出前逐项拦截；
 * - 源码 → 积木不在前端做 YAML 解析，走服务端 `POST /api/admin/rulesets/parse`。
 */

/** @typedef {'above-A'|'below-A'|string} LevelInsert */

export const KNOWN_TOP_LEVEL = [
  "rulesetId",
  "interpreter",
  "seats",
  "deck",
  "zones",
  "naturalOrder",
  "levelInsert",
  "patterns",
  "compare",
  "tribute",
  "actions",
  "lifecycle",
  "settle",
  "view",
  "flow",
];

const PHASES = ["deal", "tribute", "play", "settle"];
const ACTION_KINDS = ["play", "pass"];
const ZONE_SCOPES = ["private", "shared"];
const TURN_DIRECTIONS = ["clockwise", "counter-clockwise"];
const AFTER_ALL_PASS = ["last-player", "partner", "leader"];

/** 默认积木：能过 L1/L2 的最小结构，避免用户从空白开始就撞校验。 */
export function defaultBlocks() {
  return {
    rulesetId: "custom-minimal",
    interpreter: ">=1.2,<2",
    seats: { count: 4, teams: [[0, 2], [1, 3]] },
    deck: {
      copies: 2,
      ranks: ["2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K", "A"],
      suits: ["S", "H", "D", "C"],
      jokers: 2,
      exclude: [],
    },
    zones: [
      { id: "hand", scope: "private", capacity: 27 },
      { id: "discard", scope: "shared", capacity: -1 },
    ],
    naturalOrder: ["2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K", "A", "little-joker", "big-joker"],
    levelInsert: "above-A",
    patterns: [{ id: "single", primitiveId: "pattern.same-rank", paramsText: '{"count":1}' }],
    compare: { ladder: ["single"], bombOrder: "count-then-rank", flushRank: "above-bomb-5" },
    tribute: { enabled: false },
    actions: [
      { kind: "play", primitive: "action.require-legal", legalFrom: "patterns", paramsText: '{"force":true,"consume":"hand"}' },
      { kind: "pass", primitive: "action.pass", legalFrom: "play", paramsText: "{}" },
    ],
    lifecycle: ["deal", "tribute", "play", "settle"],
    flow: {
      deal: { zone: "hand", perSeat: 27, reveal: false },
      turn: { direction: "clockwise", skipFinished: true, partnerLead: true, afterAllPass: "last-player" },
      score: { dimension: "team" },
      rng: { stream: 0 },
      assert: { minPlayers: 4, cardCount: 108 },
    },
    settle: { algorithm: "score-only" },
    view: { schemaVersion: 1, fields: ["hand", "lastPlay"] },
    /** 积木未覆盖的顶层键，原样带回；编辑时不允许改这里。 */
    residual: {},
  };
}

/** 服务端解析出的 RuleSet JSON → 积木树。 */
export function blocksFromRuleSet(json) {
  const base = defaultBlocks();
  const source = json && typeof json === "object" ? json : {};
  const residual = {};
  for (const key of Object.keys(source)) {
    if (!KNOWN_TOP_LEVEL.includes(key)) residual[key] = source[key];
  }
  const flow = { ...base.flow, ...(source.flow || {}) };
  const paramsText = (value) => JSON.stringify(value ?? {}, null, 0);
  return {
    rulesetId: String(source.rulesetId ?? base.rulesetId),
    interpreter: String(source.interpreter ?? base.interpreter),
    seats: {
      count: Number(source.seats?.count ?? base.seats.count),
      teams: clone(source.seats?.teams ?? base.seats.teams),
    },
    deck: {
      copies: Number(source.deck?.copies ?? base.deck.copies),
      ranks: clone(source.deck?.ranks ?? base.deck.ranks),
      suits: clone(source.deck?.suits ?? base.deck.suits),
      jokers: Number(source.deck?.jokers ?? base.deck.jokers),
      exclude: clone(source.deck?.exclude ?? []),
    },
    zones: clone(source.zones ?? base.zones),
    naturalOrder: clone(source.naturalOrder ?? base.naturalOrder),
    levelInsert: source.levelInsert ?? base.levelInsert,
    patterns: (source.patterns ?? base.patterns).map((pattern) => ({
      id: String(pattern.id),
      primitiveId: String(pattern.primitiveId),
      paramsText: paramsText(pattern.params),
    })),
    compare: {
      ladder: clone(source.compare?.ladder ?? base.compare.ladder),
      bombOrder: String(source.compare?.bombOrder ?? base.compare.bombOrder),
      flushRank: String(source.compare?.flushRank ?? base.compare.flushRank),
    },
    tribute: { enabled: Boolean(source.tribute?.enabled ?? base.tribute.enabled) },
    actions: (source.actions ?? base.actions).map((action) => ({
      kind: String(action.kind),
      primitive: String(action.primitive),
      legalFrom: action.legalFrom == null ? "" : String(action.legalFrom),
      paramsText: paramsText(action.params),
    })),
    lifecycle: clone(source.lifecycle ?? base.lifecycle),
    flow: {
      deal: {
        zone: String(flow.deal?.zone ?? "hand"),
        perSeat: Number(flow.deal?.perSeat ?? 27),
        reveal: Boolean(flow.deal?.reveal ?? false),
      },
      turn: {
        direction: String(flow.turn?.direction ?? "clockwise"),
        skipFinished: Boolean(flow.turn?.skipFinished ?? true),
        partnerLead: Boolean(flow.turn?.partnerLead ?? true),
        afterAllPass: String(flow.turn?.afterAllPass ?? "last-player"),
      },
      score: { dimension: String(flow.score?.dimension ?? "team") },
      rng: { stream: Number(flow.rng?.stream ?? 0) },
      assert: {
        minPlayers: Number(flow.assert?.minPlayers ?? 4),
        cardCount: Number(flow.assert?.cardCount ?? 108),
      },
    },
    settle: { algorithm: String(source.settle?.algorithm ?? base.settle.algorithm) },
    view: {
      schemaVersion: Number(source.view?.schemaVersion ?? base.view.schemaVersion),
      fields: clone(source.view?.fields ?? base.view.fields),
    },
    residual: clone(residual),
  };
}

/** 积木树 → RuleSet 普通对象（字段名与 YAML 源码一致）。 */
export function blocksToRuleSet(blocks) {
  assertValidBlocks(blocks);
  const parsedParams = (text, where) => {
    const trimmed = String(text || "").trim();
    if (!trimmed) return {};
    let value;
    try {
      value = JSON.parse(trimmed);
    } catch (err) {
      throw new Error(`${where} 的 params 不是合法 JSON：${err.message}`);
    }
    if (!value || typeof value !== "object" || Array.isArray(value)) {
      throw new Error(`${where} 的 params 必须是 JSON 对象`);
    }
    return value;
  };
  return {
    rulesetId: blocks.rulesetId.trim(),
    interpreter: blocks.interpreter.trim(),
    seats: { count: blocks.seats.count, teams: blocks.seats.teams.map((team) => [...team]) },
    deck: {
      copies: blocks.deck.copies,
      ranks: [...blocks.deck.ranks],
      suits: [...blocks.deck.suits],
      jokers: blocks.deck.jokers,
      exclude: [...blocks.deck.exclude],
    },
    zones: blocks.zones.map((zone) => ({ id: zone.id, scope: zone.scope, capacity: zone.capacity })),
    naturalOrder: [...blocks.naturalOrder],
    levelInsert: blocks.levelInsert,
    patterns: blocks.patterns.map((pattern) => ({
      id: pattern.id,
      primitiveId: pattern.primitiveId,
      params: parsedParams(pattern.paramsText, `pattern ${pattern.id}`),
    })),
    compare: {
      ladder: [...blocks.compare.ladder],
      bombOrder: blocks.compare.bombOrder,
      flushRank: blocks.compare.flushRank,
    },
    tribute: { enabled: blocks.tribute.enabled },
    actions: blocks.actions.map((action) => {
      const out = { kind: action.kind, primitive: action.primitive };
      if (action.legalFrom) out.legalFrom = action.legalFrom;
      out.params = parsedParams(action.paramsText, `action ${action.kind}`);
      return out;
    }),
    lifecycle: [...blocks.lifecycle],
    flow: clone(blocks.flow),
    settle: { algorithm: blocks.settle.algorithm },
    view: { schemaVersion: blocks.view.schemaVersion, fields: [...blocks.view.fields] },
    ...clone(blocks.residual || {}),
  };
}

/** 导出前拦截：这些错误在积木 UI 里也必须可解释。 */
export function assertValidBlocks(blocks) {
  const problems = [];
  if (!blocks.rulesetId || !/^[a-z0-9][a-z0-9-]{1,31}$/.test(blocks.rulesetId)) {
    problems.push("rulesetId 只允许 2-32 位小写字母/数字/连字符");
  }
  if (!blocks.interpreter || !blocks.interpreter.trim()) problems.push("interpreter 不能为空");
  const seats = Number(blocks.seats.count);
  if (!Number.isInteger(seats) || seats < 2 || seats > 8) problems.push("seats.count 必须是 2..8 的整数");
  if (!Array.isArray(blocks.seats.teams) || blocks.seats.teams.length < 1) problems.push("seats.teams 至少一组");
  for (const team of blocks.seats.teams) {
    if (!Array.isArray(team) || team.some((seat) => !Number.isInteger(seat) || seat < 0 || seat >= seats)) {
      problems.push("seats.teams 里的座位号必须落在 0..count-1");
      break;
    }
  }
  if (blocks.deck.copies < 1) problems.push("deck.copies 至少 1");
  if (blocks.deck.ranks.length === 0) problems.push("deck.ranks 不能为空");
  if (blocks.naturalOrder.length === 0) problems.push("naturalOrder 不能为空");
  for (const zone of blocks.zones) {
    if (!zone.id) problems.push("zone 必须有 id");
    if (!ZONE_SCOPES.includes(zone.scope)) problems.push(`zone ${zone.id} 的 scope 只能是 private/shared`);
    if (!Number.isInteger(zone.capacity) || zone.capacity < -1) problems.push(`zone ${zone.id} 的 capacity 必须 >= -1`);
  }
  const ids = new Set();
  for (const pattern of blocks.patterns) {
    if (!pattern.id) problems.push("pattern 必须有 id");
    if (ids.has(pattern.id)) problems.push(`pattern id 重复：${pattern.id}`);
    ids.add(pattern.id);
  }
  for (const id of blocks.compare.ladder) {
    if (!ids.has(id)) problems.push(`compare.ladder 引用了不存在的 pattern：${id}`);
  }
  for (const action of blocks.actions) {
    if (!ACTION_KINDS.includes(action.kind)) problems.push(`action.kind 只能是 ${ACTION_KINDS.join("/")}`);
    if (!action.primitive.trim()) problems.push(`action ${action.kind} 缺少 primitive`);
  }
  for (const phase of blocks.lifecycle) {
    if (!PHASES.includes(phase)) problems.push(`lifecycle 含未知阶段：${phase}`);
  }
  if (!TURN_DIRECTIONS.includes(blocks.flow.turn.direction)) problems.push("flow.turn.direction 取值非法");
  if (!AFTER_ALL_PASS.includes(blocks.flow.turn.afterAllPass)) problems.push("flow.turn.afterAllPass 取值非法");
  if (problems.length) throw new Error(problems.join("；"));
}

/** 简易 YAML 发射器：只输出 RuleSet 用到的对象/数组/标量。 */
export function toYaml(value) {
  const lines = [];
  emit(value, 0, lines, false);
  return `${lines.join("\n")}\n`;
}

function emit(value, indent, lines, inline) {
  const pad = " ".repeat(indent);
  if (Array.isArray(value)) {
    if (value.length === 0) {
      lines.push(`${pad}[]`);
      return;
    }
    const allScalar = value.every((item) => isScalar(item));
    const allInline = value.every((item) => isScalar(item) || isInlineArray(item));
    if (inline || allInline) {
      lines.push(`${pad}[${value.map((item) => (isInlineArray(item) ? `[${item.map(scalar).join(", ")}]` : scalar(item))).join(", ")}]`);
      return;
    }
    for (const item of value) {
      if (isScalar(item)) {
        lines.push(`${pad}- ${scalar(item)}`);
      } else if (Array.isArray(item)) {
        lines.push(`${pad}- [${item.map(scalar).join(", ")}]`);
      } else {
        const child = [];
        emitObjectInline(item, child, indent + 2);
        if (child.length === 0) {
          lines.push(`${pad}- {}`);
        } else {
          lines.push(`${pad}- ${child[0].trimStart()}`);
          lines.push(...child.slice(1));
        }
      }
    }
    return;
  }
  if (isScalar(value)) {
    lines.push(`${pad}${scalar(value)}`);
    return;
  }
  if (inline) {
    const parts = Object.entries(value).map(([key, item]) => `${key}: ${scalarOrInline(item)}`);
    lines.push(`${pad}{ ${parts.join(", ")} }`);
    return;
  }
  emitObjectInline(value, lines, indent);
}

function emitObjectInline(object, lines, indent) {
  const pad = " ".repeat(indent);
  for (const [key, value] of Object.entries(object)) {
    if (value === undefined) continue;
    if (isScalar(value)) {
      lines.push(`${pad}${key}: ${scalar(value)}`);
    } else if (Array.isArray(value)) {
      if (value.length === 0) {
        lines.push(`${pad}${key}: []`);
      } else if (isInlineArray(value)) {
        lines.push(`${pad}${key}: [${value.map((item) => (isInlineArray(item) ? `[${item.map(scalar).join(", ")}]` : scalar(item))).join(", ")}]`);
      } else {
        lines.push(`${pad}${key}:`);
        emit(value, indent + 2, lines, false);
      }
    } else {
      const keys = Object.keys(value);
      if (keys.length === 0) {
        lines.push(`${pad}${key}: {}`);
      } else if (keys.every((inner) => isScalar(value[inner]) || isInlineArray(value[inner]))) {
        const parts = keys.map((inner) => `${inner}: ${
          isInlineArray(value[inner])
            ? `[${value[inner].map((item) => (isInlineArray(item) ? `[${item.map(scalar).join(", ")}]` : scalar(item))).join(", ")}]`
            : scalar(value[inner])
        }`);
        lines.push(`${pad}${key}: { ${parts.join(", ")} }`);
      } else {
        lines.push(`${pad}${key}:`);
        emitObjectInline(value, lines, indent + 2);
      }
    }
  }
}

function scalarOrInline(value) {
  if (isScalar(value)) return scalar(value);
  if (Array.isArray(value)) return `[${value.map(scalar).join(", ")}]`;
  return "{ }";
}

function isScalar(value) {
  return value === null || ["string", "number", "boolean"].includes(typeof value);
}

/** 元素全为标量的数组，或元素全为“标量数组”的数组，可以单行写。 */
function isInlineArray(value) {
  return Array.isArray(value) && value.every((item) => isScalar(item) || (Array.isArray(item) && item.every(isScalar)));
}

function scalar(value) {
  if (value === null) return "null";
  if (typeof value === "number" || typeof value === "boolean") return String(value);
  const text = String(value);
  if (text === "") return '""';
  const plain = /^[A-Za-z0-9_./-]+$/.test(text);
  const looksTyped = /^(true|false|null|yes|no|on|off|~|[-+]?\d+(\.\d+)?)$/i.test(text);
  if (plain && !looksTyped) return text;
  return JSON.stringify(text);
}

function clone(value) {
  return JSON.parse(JSON.stringify(value));
}
