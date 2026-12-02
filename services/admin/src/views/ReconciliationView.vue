<script setup lang="ts">
import { onMounted, ref } from "vue";
import DataState from "../components/DataState.vue";
import { ApiError, adminApi } from "../api";
import { formatDateTime } from "../lib/format";
import type { ReconciliationReport } from "../types";

const data = ref<ReconciliationReport | null>(null);
const loading = ref(false);
const error = ref("");

async function load() {
  loading.value = true;
  error.value = "";
  try {
    data.value = await adminApi.reconciliation();
  } catch (err) {
    error.value = err instanceof ApiError ? err.message : "对账报表加载失败。";
    data.value = null;
  } finally {
    loading.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="page-stack">
    <section class="section-block">
      <div class="section-head">
        <div>
          <p class="eyebrow">RECONCILIATION</p>
          <h3>每日对账</h3>
          <p class="section-head__desc">
            按 §6.6 只比条数：已落库的结算事件应等于「局记录 + 未补写死信」。
            差异不为 0 只告警、不冻结对局；这里给出当前快照，差异持续存在请查死信队列。
          </p>
        </div>
        <div class="section-head__actions">
          <button class="btn btn--ghost btn--sm" type="button" :disabled="loading" @click="load">
            {{ loading ? "刷新中…" : "刷新" }}
          </button>
        </div>
      </div>

      <DataState v-if="loading" kind="loading" title="正在读取对账快照…" />
      <DataState v-else-if="error" kind="error" title="对账报表加载失败" :message="error" />

      <div v-if="data" class="panel recon-panel">
        <div class="recon-head">
          <div>
            <p class="eyebrow">BALANCE</p>
            <p class="recon-diff mono" :class="data.balanced ? 'recon-diff--ok' : 'recon-diff--bad'">
              {{ data.difference > 0 ? "+" : "" }}{{ data.difference }}
            </p>
            <p class="muted">
              {{ data.balanced ? "差异为 0，账对上了。" : "差异不为 0，请按死信与写入失败排查。" }}
            </p>
          </div>
          <span class="pill" :class="data.balanced ? 'pill--on' : 'pill--off'">
            {{ data.balanced ? "BALANCED" : "DIFF" }}
          </span>
        </div>

        <table class="table">
          <thead>
            <tr>
              <th>口径</th>
              <th class="num">条数</th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <td>结算事件（settlement_event）</td>
              <td class="num mono">{{ data.settlementEvents }}</td>
            </tr>
            <tr>
              <td>局记录（round_record）</td>
              <td class="num mono">{{ data.roundRecords }}</td>
            </tr>
            <tr>
              <td>未补写死信（settlement_dead_letter 未解决）</td>
              <td class="num mono">{{ data.deadLettersPending }}</td>
            </tr>
            <tr>
              <td>差异 = 结算事件 − 局记录 − 未补写死信</td>
              <td class="num mono">{{ data.difference }}</td>
            </tr>
          </tbody>
        </table>

        <p class="muted">报表生成于 {{ formatDateTime(data.generatedAtMs) }}。</p>
      </div>
    </section>
  </div>
</template>
