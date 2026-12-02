<script setup lang="ts">
import { onMounted, ref } from "vue";
import { ApiError, adminApi, downloadAdminReplay } from "../api";
import DataState from "../components/DataState.vue";
import PagerBar from "../components/PagerBar.vue";
import { endReasonLabel, formatDateTime, formatDuration, modeLabel } from "../lib/format";
import { toast } from "../lib/toast";
import type { AdminMatch, DeadLetter, DeadLetterPage, MatchPage } from "../types";

const pageSize = 20;
const page = ref(1);
const data = ref<MatchPage | null>(null);
const loading = ref(false);
const error = ref("");

const deadPageSize = 10;
const deadPage = ref(1);
const deadData = ref<DeadLetterPage | null>(null);
const deadLoading = ref(false);
const deadError = ref("");
const retryingId = ref("");
const exportingId = ref("");

async function load() {
  loading.value = true;
  error.value = "";
  try {
    data.value = await adminApi.matches(page.value, pageSize);
  } catch (err) {
    error.value = err instanceof ApiError ? err.message : "对局记录加载失败。";
  } finally {
    loading.value = false;
  }
}

async function loadDeadLetters() {
  deadLoading.value = true;
  deadError.value = "";
  try {
    deadData.value = await adminApi.deadLetters({
      includeResolved: false,
      page: deadPage.value,
      pageSize: deadPageSize,
    });
  } catch (err) {
    deadError.value = err instanceof ApiError ? err.message : "结算死信加载失败。";
  } finally {
    deadLoading.value = false;
  }
}

function changePage(next: number) {
  page.value = next;
  load();
}

function changeDeadPage(next: number) {
  deadPage.value = next;
  loadDeadLetters();
}

async function retry(letter: DeadLetter) {
  retryingId.value = letter.settlementId;
  try {
    const result = await adminApi.retryDeadLetter(letter.settlementId);
    toast(`死信 ${result.settlementId} 已补写，第 ${result.roundNo} 局落库。`);
    await Promise.all([loadDeadLetters(), load()]);
  } catch (err) {
    toast(err instanceof ApiError ? err.message : "死信重试失败。", "error");
  } finally {
    retryingId.value = "";
  }
}

function payloadText(letter: DeadLetter): string {
  return JSON.stringify(letter.payload, null, 2);
}

async function exportReplay(match: AdminMatch) {
  exportingId.value = match.matchId;
  try {
    await downloadAdminReplay(match.matchId);
    toast(`场次 ${match.matchId} 的回放包已开始下载。`);
  } catch (err) {
    toast(err instanceof ApiError ? err.message : "回放导出失败。", "error");
  } finally {
    exportingId.value = "";
  }
}

function duration(match: AdminMatch): string {
  if (!match.endedAtMs) return "进行中 / 未归档";
  return formatDuration(Math.max(0, match.endedAtMs - match.startedAtMs));
}

onMounted(() => {
  load();
  loadDeadLetters();
});
</script>

<template>
  <div class="page">
    <header class="page-head">
      <div>
        <p class="eyebrow">MATCHES</p>
        <h2>对局记录</h2>
        <p class="page-head__desc">读取 PG 的 <code>match_record</code>，按开始时间倒序。用于核对场次、胜方与结束原因。</p>
      </div>
      <div class="page-head__actions">
        <span v-if="data" class="muted">累计 {{ data.total }} 场</span>
        <button class="btn btn--ghost btn--sm" type="button" :disabled="loading" @click="load">
          {{ loading ? "刷新中…" : "刷新" }}
        </button>
      </div>
    </header>

    <DataState
      v-if="!data && loading"
      kind="loading"
      title="正在读取对局记录"
      message="没有配置 PostgreSQL 时，这里会保持为空。"
    />
    <DataState v-else-if="!data && error" kind="error" title="对局记录加载失败" :message="error">
      <button class="btn btn--primary btn--sm" type="button" @click="load">重新加载</button>
    </DataState>

    <template v-else-if="data">
      <div v-if="error" class="inline-alert inline-alert--error" role="alert">
        {{ error }}
        <button class="text-link" type="button" @click="load">重试</button>
      </div>

      <div v-if="data.items.length === 0" class="panel">
        <DataState
          kind="empty"
          title="还没有已归档的对局"
          message="服务端未接 PostgreSQL 时不会写入 match_record；接库并打完至少一局后，这里才有记录。"
        />
      </div>

      <div v-else class="table-card" :class="{ 'is-loading': loading }">
        <table class="data-table">
          <thead>
            <tr>
              <th>场次</th>
              <th>模式</th>
              <th>胜方</th>
              <th>结束原因</th>
              <th>开始时间</th>
              <th>时长</th>
              <th class="data-table__action">回放</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="match in data.items" :key="match.matchId">
              <td data-label="场次">
                <div class="stacked">
                  <strong class="mono">{{ match.matchId }}</strong>
                  <small class="muted">{{ match.gameId }} · {{ match.seatsCount }} 人</small>
                </div>
              </td>
              <td data-label="模式">{{ modeLabel(match.matchType) }}</td>
              <td data-label="胜方">
                <span v-if="match.winnerTeam !== null" class="team-tag">第 {{ match.winnerTeam }} 队</span>
                <span v-else class="muted">—</span>
              </td>
              <td data-label="结束原因">{{ endReasonLabel(match.endReason) }}</td>
              <td data-label="开始时间">{{ formatDateTime(match.startedAtMs) }}</td>
              <td data-label="时长"><span class="mono">{{ duration(match) }}</span></td>
              <td class="data-table__action" data-label="回放">
                <button
                  class="btn btn--ghost btn--sm"
                  type="button"
                  :disabled="exportingId === match.matchId"
                  title="导出 ZIP 回放包，导出动作会写审计"
                  @click="exportReplay(match)"
                >
                  {{ exportingId === match.matchId ? "导出中…" : "导出回放" }}
                </button>
              </td>
            </tr>
          </tbody>
        </table>

        <PagerBar :page="page" :page-size="pageSize" :total="data.total" @change="changePage" />
      </div>
    </template>

    <section class="section-block">
      <div class="section-head">
        <div>
          <p class="eyebrow">DEAD LETTERS</p>
          <h3>结算死信</h3>
          <p class="section-head__desc">
            一局结算三次写库失败后进入这里。补写会从 payload 重建局记录，成功即标记解决，不会重复出数。
          </p>
        </div>
        <div class="section-head__actions">
          <span v-if="deadData" class="muted">待处理 {{ deadData.total }} 条</span>
          <button class="btn btn--ghost btn--sm" type="button" :disabled="deadLoading" @click="loadDeadLetters">
            {{ deadLoading ? "刷新中…" : "刷新" }}
          </button>
        </div>
      </div>

      <DataState
        v-if="!deadData && deadLoading"
        kind="loading"
        title="正在读取结算死信"
        message="未接 PostgreSQL 时这里为空。"
      />
      <DataState
        v-else-if="!deadData && deadError"
        kind="error"
        title="结算死信加载失败"
        :message="deadError"
      >
        <button class="btn btn--primary btn--sm" type="button" @click="loadDeadLetters">重新加载</button>
      </DataState>

      <template v-else-if="deadData">
        <div v-if="deadError" class="inline-alert inline-alert--error" role="alert">
          {{ deadError }}
          <button class="text-link" type="button" @click="loadDeadLetters">重试</button>
        </div>

        <div v-if="deadData.items.length === 0" class="panel">
          <DataState
            kind="empty"
            title="没有待处理的结算死信"
            message="当前所有对局结算都已写库，或服务端尚未接 PostgreSQL。"
          />
        </div>

        <div v-else class="table-card" :class="{ 'is-loading': deadLoading }">
          <table class="data-table">
            <thead>
              <tr>
                <th>死信</th>
                <th>场次 / 局号</th>
                <th>重试</th>
                <th>失败时间</th>
                <th class="data-table__action">操作</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="letter in deadData.items" :key="letter.settlementId">
                <td data-label="死信">
                  <div class="stacked">
                    <strong class="mono">{{ letter.settlementId }}</strong>
                    <details>
                      <summary>查看 payload</summary>
                      <pre class="json-preview">{{ payloadText(letter) }}</pre>
                    </details>
                  </div>
                </td>
                <td data-label="场次 / 局号">
                  <div class="stacked">
                    <span class="mono">{{ letter.matchId }}</span>
                    <small class="muted">第 {{ letter.roundNo }} 局</small>
                  </div>
                </td>
                <td data-label="重试"><span class="mono">{{ letter.retries }}</span></td>
                <td data-label="失败时间">{{ formatDateTime(letter.failedAtMs) }}</td>
                <td class="data-table__action" data-label="操作">
                  <button
                    class="btn btn--primary btn--sm"
                    type="button"
                    :disabled="retryingId === letter.settlementId"
                    @click="retry(letter)"
                  >
                    {{ retryingId === letter.settlementId ? "补写中…" : "补写" }}
                  </button>
                </td>
              </tr>
            </tbody>
          </table>

          <PagerBar
            :page="deadPage"
            :page-size="deadPageSize"
            :total="deadData.total"
            @change="changeDeadPage"
          />
        </div>
      </template>
    </section>
  </div>
</template>
