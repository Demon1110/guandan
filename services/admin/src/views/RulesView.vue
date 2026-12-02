<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { ApiError, adminApi } from "../api";
import ConfirmDialog from "../components/ConfirmDialog.vue";
import DataState from "../components/DataState.vue";
import RuleBlocksEditor from "../components/RuleBlocksEditor.vue";
import StatusPill from "../components/StatusPill.vue";
import { blocksFromRuleSet, blocksToRuleSet, defaultBlocks, toYaml } from "../../../../tools/rule-authoring/src/index.js";
import type { RuleBlocks } from "../../../../tools/rule-authoring/src/index.js";
import { formatDateTime, formatRelative } from "../lib/format";
import { toast } from "../lib/toast";
import type { RuleDeploy, RuleFinding, RuleValidation, RuleVersion } from "../types";

const data = ref<RuleVersion[]>([]);
const deploy = ref<RuleDeploy | null>(null);
const builtinVersion = ref("");
const activeFullVersion = ref("");
const loading = ref(false);
const error = ref("");

const version = ref("");
const sourceYaml = ref("");
const registering = ref(false);
const registerError = ref("");
const registerFindings = ref<RuleFinding[]>([]);
/** 积木是主视图；源码只是高级视图，切换时走服务端解析，不在前端造 YAML 解析器。 */
const editorMode = ref<"blocks" | "source">("blocks");
const blocks = ref<RuleBlocks>(defaultBlocks());
const blocksError = ref("");
const switching = ref(false);

const canRegister = computed(() => {
  if (!version.value.trim()) return false;
  if (editorMode.value === "source") return sourceYaml.value.trim() !== "";
  return true;
});

function syncSourceFromBlocks(): boolean {
  try {
    sourceYaml.value = toYaml(blocksToRuleSet(blocks.value));
    blocksError.value = "";
    return true;
  } catch (err) {
    blocksError.value = (err as Error).message;
    return false;
  }
}

async function switchMode(next: "blocks" | "source") {
  if (next === editorMode.value) return;
  if (next === "source") {
    editorMode.value = "source";
    if (!sourceYaml.value.trim() && !syncSourceFromBlocks()) return;
    return;
  }
  switching.value = true;
  try {
    if (sourceYaml.value.trim()) {
      const parsed = await adminApi.parseRuleSource(sourceYaml.value);
      blocks.value = blocksFromRuleSet(parsed.blocks);
      registerFindings.value = parsed.validation.findings ?? [];
    } else {
      blocks.value = defaultBlocks();
    }
    editorMode.value = "blocks";
    blocksError.value = "";
  } catch (err) {
    registerError.value = err instanceof ApiError ? err.message : "源码解析失败。";
    toast(registerError.value, "error");
  } finally {
    switching.value = false;
  }
}

const canaryPercent = ref(10);
const busyVersion = ref("");
const rollbackBusy = ref(false);

type ConfirmKind = "promote" | "rollback" | "";
const confirmState = reactive({ visible: false, kind: "" as ConfirmKind, version: "" });
const confirmBusy = ref(false);

const title = computed(() => {
  if (confirmState.kind === "promote") return `全量发布 ${confirmState.version}`;
  return "回滚规则集发布态";
});

const confirmMessage = computed(() => {
  if (confirmState.kind === "promote") {
    return `全量发布后，所有新建房间都会直接使用 ${confirmState.version}；已在跑的房间保持建桌时的规则，不受影响。发布前的全量版本会保留一层，可一键回滚。`;
  }
  const target = deploy.value?.previousFull || builtinVersion.value;
  return `回滚会把全量版本从 ${deploy.value?.fullVersion ?? "当前版本"} 切回 ${target}，并清空灰度状态。回滚只影响之后新建的房间。`;
});

function statusLabel(status: RuleVersion["status"]): string {
  switch (status) {
    case "draft":
      return "草稿";
    case "canary":
      return "灰度中";
    case "full":
      return "全量";
    default:
      return "已下线";
  }
}

function statusTone(status: RuleVersion["status"]): "active" | "on" | "neutral" | "off" {
  switch (status) {
    case "full":
      return "on";
    case "canary":
      return "active";
    case "draft":
      return "neutral";
    default:
      return "off";
  }
}

function validationOf(rule: RuleVersion): RuleValidation {
  return rule.validation ?? {
    ok: false,
    canaryEligible: false,
    ranLevels: [],
    findings: [],
    ranAtMs: 0,
  };
}

function levelChipClass(level: string, validation: RuleValidation): string {
  const ran = validation.ranLevels.includes(level);
  return ran ? "level-chip level-chip--ran" : "level-chip";
}

async function load() {
  loading.value = true;
  error.value = "";
  try {
    const response = await adminApi.rulesets();
    data.value = response.items;
    deploy.value = response.deploy;
    builtinVersion.value = response.builtinVersion;
    activeFullVersion.value = response.activeFullVersion;
  } catch (err) {
    error.value = err instanceof ApiError ? err.message : "规则集加载失败。";
  } finally {
    loading.value = false;
  }
}

function applyRule(rule: RuleVersion) {
  const index = data.value.findIndex((item) => item.version === rule.version);
  if (index >= 0) {
    data.value[index] = rule;
  } else {
    data.value.unshift(rule);
  }
}

async function register() {
  registerError.value = "";
  registerFindings.value = [];
  const trimmedVersion = version.value.trim();
  if (!trimmedVersion) {
    registerError.value = "请先填写版本号。";
    return;
  }
  if (editorMode.value === "blocks" && !syncSourceFromBlocks()) {
    registerError.value = `积木还不完整，先修正：${blocksError.value}`;
    return;
  }
  if (!sourceYaml.value.trim()) {
    registerError.value = "请粘贴规则集 YAML。";
    return;
  }
  registering.value = true;
  try {
    const response = await adminApi.registerRule(trimmedVersion, sourceYaml.value);
    applyRule(response.rule);
    version.value = "";
    sourceYaml.value = "";
    blocks.value = defaultBlocks();
    toast(`规则集 ${response.rule.version} 已注册，下一步跑 L1–L4 dry-run。`);
  } catch (err) {
    if (err instanceof ApiError) {
      registerError.value = err.message;
      const payload = err.payload as { validation?: RuleValidation } | null;
      registerFindings.value = payload?.validation?.findings ?? [];
    } else {
      registerError.value = "注册失败。";
    }
    toast(registerError.value, "error");
  } finally {
    registering.value = false;
  }
}

async function dryRun(rule: RuleVersion) {
  busyVersion.value = rule.version;
  try {
    const started = await adminApi.dryRunRule(rule.version);
    toast(`${rule.version} 开始 dry-run：L1–L4，L3 要跑 200 局，通常需要十几秒。`);
    let job = started.job;
    const deadline = Date.now() + 180_000;
    while (job.status === "running") {
      if (Date.now() > deadline) {
        throw new ApiError(0, "TIMEOUT", "dry-run 超过 3 分钟仍未返回，请刷新后确认任务状态。");
      }
      await new Promise((resolve) => window.setTimeout(resolve, 2_000));
      job = (await adminApi.dryRunJob(started.job.jobId)).job;
    }
    if (job.status === "failed") {
      throw new ApiError(0, "DRY_RUN_FAILED", job.error || "dry-run 失败。");
    }
    await load();
    if (job.validation?.canaryEligible) {
      toast(`${rule.version} 已通过 L1–L4，可以灰度或全量发布。`);
    } else {
      const count = job.validation?.findings.length ?? 0;
      toast(`${rule.version} 未通过 dry-run：${count} 条 finding。`, "error");
    }
  } catch (err) {
    toast(err instanceof ApiError ? err.message : "dry-run 失败。", "error");
  } finally {
    busyVersion.value = "";
  }
}

async function canary(rule: RuleVersion) {
  const percent = Math.round(canaryPercent.value);
  if (!Number.isFinite(percent) || percent < 1 || percent > 50) {
    toast("灰度比例需在 1%–50% 之间。", "error");
    return;
  }
  busyVersion.value = rule.version;
  try {
    const response = await adminApi.canaryRule(rule.version, percent);
    applyRule(response.rule);
    deploy.value = response.deploy;
    toast(`${rule.version} 已进入灰度，新房间按 ${percent}% 分流。`);
  } catch (err) {
    toast(err instanceof ApiError ? err.message : "灰度发布失败。", "error");
  } finally {
    busyVersion.value = "";
  }
}

function askPromote(rule: RuleVersion) {
  confirmState.kind = "promote";
  confirmState.version = rule.version;
  confirmState.visible = true;
}

function askRollback() {
  confirmState.kind = "rollback";
  confirmState.version = "";
  confirmState.visible = true;
}

async function confirmAction() {
  confirmBusy.value = true;
  try {
    if (confirmState.kind === "promote") {
      const response = await adminApi.promoteRule(confirmState.version);
      applyRule(response.rule);
      deploy.value = response.deploy;
      toast(`${confirmState.version} 已全量发布，新房间即时生效。`);
    } else if (confirmState.kind === "rollback") {
      const response = await adminApi.rollbackRules();
      deploy.value = response.deploy;
      activeFullVersion.value = response.activeFullVersion;
      toast(`已回滚到 ${response.activeFullVersion}。`);
      await load();
    }
    confirmState.visible = false;
  } catch (err) {
    toast(err instanceof ApiError ? err.message : "操作失败。", "error");
  } finally {
    confirmBusy.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="page">
    <header class="page-head">
      <div>
        <p class="eyebrow">RULESET RELEASE</p>
        <h2>规则发布</h2>
        <p class="page-head__desc">
          注册规则集源码，先跑 L1–L4 dry-run，通过后按比例灰度，再全量；发布态保留一层回滚。
          所有动作写 <code>ruleset.*</code> 审计。
        </p>
      </div>
      <div class="page-head__actions">
        <span v-if="deploy" class="muted">发布态更新 {{ formatRelative(deploy.updatedAtMs) }}</span>
        <button class="btn btn--ghost btn--sm" type="button" :disabled="loading" @click="load">
          {{ loading ? "刷新中…" : "刷新" }}
        </button>
      </div>
    </header>

    <DataState v-if="!deploy && loading" kind="loading" title="正在读取规则注册表" />
    <DataState v-else-if="!deploy && error" kind="error" title="规则注册表加载失败" :message="error">
      <button class="btn btn--primary btn--sm" type="button" @click="load">重新加载</button>
    </DataState>

    <template v-else-if="deploy">
      <section class="deploy-strip">
        <div class="deploy-cell">
          <p class="eyebrow">FULL</p>
          <strong class="deploy-value mono">{{ activeFullVersion }}</strong>
          <span class="deploy-note">
            {{ deploy.fullVersion ? "后台注册版本" : `内置经典 · ${builtinVersion}` }}
          </span>
        </div>
        <div class="deploy-cell">
          <p class="eyebrow">CANARY</p>
          <strong class="deploy-value mono">
            {{ deploy.canaryVersion ?? "未开启" }}
          </strong>
          <span class="deploy-note">
            {{ deploy.canaryVersion ? `新房间 ${deploy.canaryPercent}% 命中` : "全量直出，不做分流" }}
          </span>
        </div>
        <div class="deploy-cell">
          <p class="eyebrow">PREVIOUS</p>
          <strong class="deploy-value mono">{{ deploy.previousFull ?? "内置经典" }}</strong>
          <span class="deploy-note">保留一层，用于一键回滚</span>
        </div>
        <div class="deploy-actions">
          <label class="canary-control">
            <span>灰度比例</span>
            <input
              v-model.number="canaryPercent"
              class="input input--number"
              type="number"
              min="1"
              max="50"
              step="1"
              :disabled="Boolean(busyVersion)"
            />
            <span class="muted">%</span>
          </label>
          <button
            class="btn btn--danger-ghost btn--sm"
            type="button"
            :disabled="!deploy.fullVersion || rollbackBusy"
            @click="askRollback"
          >
            {{ deploy.previousFull ? `回滚到 ${deploy.previousFull}` : "回滚到内置经典" }}
          </button>
        </div>
      </section>

      <div v-if="error" class="inline-alert inline-alert--error" role="alert">
        {{ error }}
        <button class="text-link" type="button" @click="load">重试</button>
      </div>

      <div class="rules-layout">
        <section class="panel register-panel">
          <header class="panel__head">
            <div>
              <p class="eyebrow">REGISTER</p>
              <h3>注册新版本</h3>
            </div>
            <StatusPill tone="neutral" label="L1 + L2 即时校验" />
          </header>
          <div class="form-stack">
            <label class="field">
              <span class="field__label">版本号</span>
              <input
                v-model="version"
                class="input input--mono"
                type="text"
                maxlength="64"
                placeholder="guandan-2026.11.28"
                :disabled="registering"
              />
              <span class="field__hint">
                1–64 位，只允许字母、数字、点、下划线与短横线。注册后不可覆盖，改规则请换新版本号。
              </span>
            </label>

            <div class="field">
              <div class="rule-mode-tabs" role="tablist" aria-label="规则编辑视图">
                <button
                  type="button"
                  class="rule-mode-tab"
                  :class="{ 'rule-mode-tab--active': editorMode === 'blocks' }"
                  :aria-selected="editorMode === 'blocks'"
                  :disabled="registering || switching"
                  @click="switchMode('blocks')"
                >
                  积木编辑（主）
                </button>
                <button
                  type="button"
                  class="rule-mode-tab"
                  :class="{ 'rule-mode-tab--active': editorMode === 'source' }"
                  :aria-selected="editorMode === 'source'"
                  :disabled="registering || switching"
                  @click="switchMode('source')"
                >
                  源码编辑（高级）
                </button>
                <span class="field__hint">
                  两种视图读写同一份 RuleSet；不承诺无损往返，源码只保证字段级等价。
                </span>
              </div>

              <RuleBlocksEditor
                v-if="editorMode === 'blocks'"
                v-model="blocks"
                :error="blocksError"
              />
              <template v-else>
                <span class="field__label">规则集 YAML</span>
                <textarea
                  v-model="sourceYaml"
                  class="input rule-editor"
                  spellcheck="false"
                  placeholder="rulesetId: guandan&#10;interpreter: guandan-v1&#10;seats: ..."
                  :disabled="registering"
                />
                <span class="field__hint">
                  只填草稿态本体，不要写发布态的 <code>version</code> 键；服务端会在建桌时独立锁定版本。
                  切回积木视图会调用服务端解析并保留未覆盖字段。
                </span>
              </template>
            </div>

            <p v-if="registerError" class="form-error" role="alert">{{ registerError }}</p>
            <ul v-if="registerFindings.length" class="finding-list">
              <li v-for="(item, index) in registerFindings" :key="index">
                <span class="finding-level">{{ item.level }}</span>
                <span class="finding-loc mono">{{ item.location }}</span>
                <span>{{ item.message }}</span>
              </li>
            </ul>

            <div class="form-actions">
              <button
                class="btn btn--primary"
                type="button"
                :disabled="registering || !canRegister"
                @click="register"
              >
                <span v-if="registering" class="spinner spinner--inline" aria-hidden="true" />
                {{ registering ? "校验中…" : "校验并注册" }}
              </button>
            </div>
          </div>
        </section>

        <section class="rule-list">
          <div v-if="data.length === 0" class="panel">
            <DataState
              kind="empty"
              title="还没有注册规则集"
              message="左侧粘贴一份草稿态 YAML 即可注册；灰度与全量都要求先通过 L1–L4 dry-run。"
            />
          </div>

          <article v-for="rule in data" :key="rule.version" class="panel panel--tight rule-card">
            <header class="rule-card__head">
              <div>
                <h3 class="mono">{{ rule.version }}</h3>
                <p class="rule-card__meta">
                  {{ rule.rulesetId }} · 注册 {{ formatDateTime(rule.createdAtMs) }}
                  <span v-if="rule.canaryPercent"> · 灰度 {{ rule.canaryPercent }}%</span>
                </p>
              </div>
              <div class="rule-card__side">
                <StatusPill :tone="statusTone(rule.status)" :label="statusLabel(rule.status)" dot />
              </div>
            </header>

            <div class="rule-card__validation">
              <div class="level-row">
                <span
                  v-for="level in ['L1', 'L2', 'L3', 'L4']"
                  :key="level"
                  :class="levelChipClass(level, validationOf(rule))"
                >
                  {{ level }}
                </span>
                <span class="muted validation-time">
                  最近校验 {{ formatRelative(validationOf(rule).ranAtMs) }}
                </span>
              </div>
              <p v-if="validationOf(rule).ranAtMs === 0" class="rule-card__hint">
                还没有跑过校验报告，先点“dry-run”。
              </p>
              <p v-else-if="validationOf(rule).canaryEligible" class="rule-card__hint rule-card__hint--ok">
                L1–L4 全通过，零 finding，允许灰度与全量。
              </p>
              <p v-else class="rule-card__hint rule-card__hint--warn">
                {{
                  validationOf(rule).findings.length
                    ? `${validationOf(rule).findings.length} 条 finding 未关闭`
                    : "只完成了 L1/L2，需要 L1–L4 dry-run 才放行"
                }}
              </p>
              <ul v-if="validationOf(rule).findings.length" class="finding-list finding-list--compact">
                <li v-for="(item, index) in validationOf(rule).findings.slice(0, 3)" :key="index">
                  <span class="finding-level">{{ item.level }}</span>
                  <span class="finding-loc mono">{{ item.location }}</span>
                  <span>{{ item.message }}</span>
                </li>
              </ul>
            </div>

            <footer class="rule-card__actions">
              <button
                class="btn btn--ghost btn--sm"
                type="button"
                :disabled="busyVersion === rule.version || rule.status === 'retired'"
                @click="dryRun(rule)"
              >
                {{ busyVersion === rule.version ? "跑局中…" : "dry-run L1–L4" }}
              </button>
              <button
                class="btn btn--ghost btn--sm"
                type="button"
                :disabled="
                  busyVersion === rule.version ||
                  !validationOf(rule).canaryEligible ||
                  rule.status === 'full' ||
                  rule.status === 'retired'
                "
                @click="canary(rule)"
              >
                灰度 {{ canaryPercent }}%
              </button>
              <button
                class="btn btn--primary btn--sm"
                type="button"
                :disabled="
                  busyVersion === rule.version ||
                  !validationOf(rule).canaryEligible ||
                  rule.status === 'full' ||
                  rule.status === 'retired'
                "
                @click="askPromote(rule)"
              >
                全量发布
              </button>
            </footer>
          </article>
        </section>
      </div>
    </template>

    <ConfirmDialog
      :visible="confirmState.visible"
      :title="title"
      :message="confirmMessage"
      :confirm-text="confirmState.kind === 'promote' ? '确认全量发布' : '确认回滚'"
      :danger="confirmState.kind === 'rollback'"
      :busy="confirmBusy"
      @close="confirmState.visible = false"
      @confirm="confirmAction"
    />
  </div>
</template>

<style scoped>
.deploy-strip {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr)) auto;
  gap: 18px;
  align-items: center;
  padding: 18px 20px;
  margin-bottom: 18px;
  background: var(--surface);
  border: 1px solid var(--line);
  border-radius: var(--radius);
  box-shadow: var(--shadow-sm);
}

.deploy-cell {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.deploy-value {
  font-size: 17px;
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.deploy-note {
  color: var(--muted);
  font-size: 12px;
}

.deploy-actions {
  display: flex;
  flex-direction: column;
  gap: 8px;
  align-items: flex-end;
}

.canary-control {
  display: flex;
  align-items: center;
  gap: 6px;
  color: var(--ink-soft);
  font-size: 12px;
}

.canary-control .input {
  width: 72px;
  padding: 6px 8px;
}

.rules-layout {
  display: grid;
  grid-template-columns: minmax(320px, 0.9fr) minmax(0, 1.4fr);
  gap: 18px;
  align-items: start;
}

.register-panel {
  position: sticky;
  top: 14px;
}

.rule-editor {
  min-height: 360px;
  padding: 12px 14px;
  font-family: var(--font-mono);
  font-size: 12.5px;
  line-height: 1.65;
  resize: vertical;
  tab-size: 2;
  white-space: pre;
}

.rule-list {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.rule-card {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.rule-card__head {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  align-items: flex-start;
}

.rule-card__head h3 {
  margin: 0;
  font-size: 16px;
  letter-spacing: 0.02em;
}

.rule-card__meta {
  margin: 4px 0 0;
  color: var(--muted);
  font-size: 12px;
}

.rule-card__validation {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.level-row {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}

.level-chip {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 32px;
  padding: 2px 8px;
  border-radius: 999px;
  border: 1px solid var(--line-strong);
  color: var(--muted);
  background: var(--surface-soft);
  font-family: var(--font-mono);
  font-size: 11px;
}

.level-chip--ran {
  border-color: var(--accent);
  color: var(--accent-strong);
  background: var(--accent-soft);
  font-weight: 600;
}

.validation-time {
  margin-left: auto;
  font-size: 11px;
}

.rule-card__hint {
  margin: 0;
  color: var(--muted);
  font-size: 12.5px;
}

.rule-card__hint--ok {
  color: var(--accent-strong);
}

.rule-card__hint--warn {
  color: var(--warn);
}

.finding-list {
  margin: 0;
  padding: 10px 12px;
  list-style: none;
  display: flex;
  flex-direction: column;
  gap: 6px;
  border-radius: var(--radius-sm);
  background: var(--danger-soft);
  color: var(--danger);
  font-size: 12px;
}

.finding-list--compact {
  max-height: 132px;
  overflow: auto;
}

.finding-list li {
  display: flex;
  gap: 8px;
  align-items: baseline;
}

.finding-level {
  flex: 0 0 auto;
  font-family: var(--font-mono);
  font-weight: 600;
}

.finding-loc {
  flex: 0 0 auto;
  color: var(--ink-soft);
  font-size: 11px;
}

.rule-card__actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  justify-content: flex-end;
  padding-top: 12px;
  border-top: 1px solid var(--line);
}

@media (max-width: 1100px) {
  .deploy-strip {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .deploy-actions {
    grid-column: 1 / -1;
    align-items: flex-start;
  }

  .rules-layout {
    grid-template-columns: 1fr;
  }

  .register-panel {
    position: static;
  }
}
</style>
