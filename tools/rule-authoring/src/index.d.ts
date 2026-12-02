// 类型声明：工具包是纯 ESM JavaScript，后台直接引 d.ts，避免第二套构建。
export interface ZoneBlock {
  id: string;
  scope: "private" | "shared";
  capacity: number;
}

export interface PatternBlock {
  id: string;
  primitiveId: string;
  /** JSON 文本，导出时解析成 params 对象。 */
  paramsText: string;
}

export interface ActionBlock {
  kind: "play" | "pass";
  primitive: string;
  legalFrom: string;
  paramsText: string;
}

export interface RuleBlocks {
  rulesetId: string;
  interpreter: string;
  seats: { count: number; teams: number[][] };
  deck: { copies: number; ranks: string[]; suits: string[]; jokers: number; exclude: string[] };
  zones: ZoneBlock[];
  naturalOrder: string[];
  levelInsert: string;
  patterns: PatternBlock[];
  compare: { ladder: string[]; bombOrder: string; flushRank: string };
  tribute: { enabled: boolean };
  actions: ActionBlock[];
  lifecycle: string[];
  flow: {
    deal: { zone: string; perSeat: number; reveal: boolean };
    turn: { direction: string; skipFinished: boolean; partnerLead: boolean; afterAllPass: string };
    score: { dimension: string };
    rng: { stream: number };
    assert: { minPlayers: number; cardCount: number };
  };
  settle: { algorithm: string };
  view: { schemaVersion: number; fields: string[] };
  residual: Record<string, unknown>;
}

export const KNOWN_TOP_LEVEL: string[];
export function defaultBlocks(): RuleBlocks;
export function blocksFromRuleSet(json: unknown): RuleBlocks;
export function blocksToRuleSet(blocks: RuleBlocks): Record<string, unknown>;
export function assertValidBlocks(blocks: RuleBlocks): void;
export function toYaml(value: unknown): string;
