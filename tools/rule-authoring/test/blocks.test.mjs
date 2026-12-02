import assert from "node:assert/strict";
import test from "node:test";

import {
  blocksFromRuleSet,
  blocksToRuleSet,
  defaultBlocks,
  toYaml,
} from "../src/index.js";

test("默认积木能导出可解析的 RuleSet 文本", () => {
  const blocks = defaultBlocks();
  const ruleset = blocksToRuleSet(blocks);
  const yaml = toYaml(ruleset);
  assert.match(yaml, /rulesetId: custom-minimal/);
  assert.match(yaml, /seats: \{ count: 4, teams: \[\[0, 2\], \[1, 3\]\] \}/);
  assert.match(yaml, /interpreter: ">=1.2,<2"/, "含特殊字符的解释器约束必须转义");
  assert.match(yaml, /patterns:/);
  assert.match(yaml, /params: \{ count: 1 \}/);
});

test("服务端 JSON → 积木 → 导出保留未覆盖字段", () => {
  const source = {
    rulesetId: "guandan-classic",
    interpreter: ">=1.2,<2",
    seats: { count: 4, teams: [[0, 2], [1, 3]] },
    deck: { copies: 2, ranks: ["2", "A"], suits: ["S"], jokers: 2, exclude: [] },
    zones: [{ id: "hand", scope: "private", capacity: 27 }],
    naturalOrder: ["2", "A"],
    levelInsert: "above-A",
    patterns: [{ id: "single", primitiveId: "pattern.same-rank", params: { count: 1 } }],
    compare: { ladder: ["single"], bombOrder: "count-then-rank", flushRank: "above-bomb-5" },
    tribute: { enabled: false },
    actions: [{ kind: "play", primitive: "action.require-legal", legalFrom: "patterns", params: {} }],
    lifecycle: ["deal", "play", "settle"],
    flow: { deal: { zone: "hand", perSeat: 27, reveal: false } },
    settle: { algorithm: "score-only" },
    view: { schemaVersion: 1, fields: ["hand"] },
    // 积木没覆盖的字段：必须原样带回，不能被静默丢掉。
    wildcard: { mode: "level" },
    timing: { turnMs: 30000 },
  };
  const blocks = blocksFromRuleSet(source);
  assert.equal(blocks.rulesetId, "guandan-classic");
  const back = blocksToRuleSet(blocks);
  assert.deepEqual(back.wildcard, { mode: "level" });
  assert.deepEqual(back.timing, { turnMs: 30000 });
  assert.equal(back.flow.deal.perSeat, 27, "缺省的 turn/score/rng 用默认值补齐");
});

test("非法结构在导出前被拦住", () => {
  const blocks = defaultBlocks();
  blocks.patterns = [{ id: "single", primitiveId: "pattern.same-rank", paramsText: "{}" }];
  blocks.compare.ladder = ["pair"];
  assert.throws(() => blocksToRuleSet(blocks), /引用了不存在的 pattern/);

  const broken = defaultBlocks();
  broken.seats.count = 4;
  broken.seats.teams = [[0, 4], [1, 3]];
  assert.throws(() => blocksToRuleSet(broken), /座位号必须落在 0..count-1/);

  const badParams = defaultBlocks();
  badParams.patterns[0].paramsText = "{oops";
  assert.throws(() => blocksToRuleSet(badParams), /params 不是合法 JSON/);
});

test("源码里的字符串转义覆盖 YAML 关键字", () => {
  const yaml = toYaml({ a: "true", b: "yes", c: "1.5", d: "plain-value", e: "" });
  assert.match(yaml, /a: "true"/);
  assert.match(yaml, /b: "yes"/);
  assert.match(yaml, /c: "1.5"/);
  assert.match(yaml, /d: plain-value/);
  assert.match(yaml, /e: ""/);
});
