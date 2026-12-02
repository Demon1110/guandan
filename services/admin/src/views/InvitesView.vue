<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import PagerBar from "../components/PagerBar.vue";
import DataState from "../components/DataState.vue";
import { ApiError, adminApi } from "../api";
import { formatDateTime } from "../lib/format";
import { toast } from "../lib/toast";
import type { InviteCode, InviteCodePage, InviteCodeStatus } from "../types";

const pageSize = 10;
const note = ref("");
const issuing = ref(false);
const latest = ref<{ code: string; expiresAtMs: number } | null>(null);

const status = ref<InviteCodeStatus | "all">("all");
const page = ref(1);
const data = ref<InviteCodePage | null>(null);
const loading = ref(false);
const error = ref("");

const statusOptions: Array<{ value: InviteCodeStatus | "all"; label: string }> = [
  { value: "all", label: "全部" },
  { value: "active", label: "可用" },
  { value: "used", label: "已使用" },
];

const copied = ref(false);
const latestText = computed(() => latest.value?.code ?? "");

async function load() {
  loading.value = true;
  error.value = "";
  try {
    data.value = await adminApi.inviteCodes({
      status: status.value,
      page: page.value,
      pageSize,
    });
  } catch (err) {
    error.value = err instanceof ApiError ? err.message : "邀请码列表加载失败。";
  } finally {
    loading.value = false;
  }
}

async function issue() {
  issuing.value = true;
  try {
    const result = await adminApi.createInviteCode(note.value.trim());
    latest.value = { code: result.code, expiresAtMs: result.expiresAtMs };
    copied.value = false;
    note.value = "";
    toast(`已生成邀请码 ${result.code}，7 天内有效。`);
    page.value = 1;
    await load();
  } catch (err) {
    toast(err instanceof ApiError ? err.message : "发码失败。", "error");
  } finally {
    issuing.value = false;
  }
}

async function copyCode() {
  if (!latest.value) return;
  try {
    await navigator.clipboard.writeText(latest.value.code);
    copied.value = true;
    setTimeout(() => (copied.value = false), 2000);
  } catch {
    toast("复制失败，请手动选中复制。", "error");
  }
}

function changeStatus(value: InviteCodeStatus | "all") {
  status.value = value;
  page.value = 1;
  load();
}

function changePage(next: number) {
  page.value = next;
  load();
}

function statusLabel(item: InviteCode) {
  if (item.status === "used") return "已使用";
  if (item.status === "revoked") return "已作废";
  return item.expiresAtMs <= Date.now() ? "已过期" : "可用";
}

function statusTone(item: InviteCode) {
  if (item.status === "used") return "pill--neutral";
  if (item.status === "revoked" || item.expiresAtMs <= Date.now()) return "pill--off";
  return "pill--on";
}

onMounted(load);
</script>

<template>
  <div class="page-stack">
    <section class="section-block">
      <div class="section-head">
        <div>
          <p class="eyebrow">INVITE CODES</p>
          <h3>手动发码</h3>
          <p class="section-head__desc">
            短信通道故障时的兜底入口：8 位大写字母数字、一码一用、7 天有效。兑换时绑定手机号并写审计，不做批量与批次管理。
          </p>
        </div>
        <div class="section-head__actions">
          <input
            v-model="note"
            class="input"
            type="text"
            maxlength="40"
            placeholder="备注（可选，最多 40 字）"
          />
          <button class="btn btn--primary" type="button" :disabled="issuing" @click="issue">
            {{ issuing ? "生成中…" : "发一个码" }}
          </button>
        </div>
      </div>

      <div v-if="latest" class="panel invite-ticket">
        <div>
          <p class="eyebrow">NEW CODE</p>
          <p class="invite-ticket__code mono">{{ latestText }}</p>
          <p class="muted">有效期至 {{ formatDateTime(latest.expiresAtMs) }}；只可兑换一次。</p>
        </div>
        <button class="btn btn--ghost btn--sm" type="button" @click="copyCode">
          {{ copied ? "已复制" : "复制" }}
        </button>
      </div>
    </section>

    <section class="section-block">
      <div class="section-head">
        <div>
          <p class="eyebrow">ISSUED</p>
          <h3>已发的码</h3>
        </div>
        <div class="section-head__actions">
          <div class="segmented" role="group" aria-label="按状态筛选">
            <button
              v-for="item in statusOptions"
              :key="item.value"
              class="segmented__item"
              :class="{ 'segmented__item--active': status === item.value }"
              type="button"
              @click="changeStatus(item.value)"
            >
              {{ item.label }}
            </button>
          </div>
          <button class="btn btn--ghost btn--sm" type="button" :disabled="loading" @click="load">
            {{ loading ? "刷新中…" : "刷新" }}
          </button>
        </div>
      </div>

      <DataState
        v-if="!data && loading"
        kind="loading"
        title="正在读取邀请码"
        message="未接 PostgreSQL 时只看本进程发出的码。"
      />
      <DataState
        v-else-if="!data && error"
        kind="error"
        title="邀请码加载失败"
        :message="error"
      >
        <button class="btn btn--primary btn--sm" type="button" @click="load">重新加载</button>
      </DataState>

      <template v-else-if="data">
        <div v-if="data.items.length === 0" class="panel">
          <DataState
            kind="empty"
            title="还没有发出过邀请码"
            message="点右上角「发一个码」，生成后让它一码一用。"
          />
        </div>

        <div v-else class="table-card" :class="{ 'is-loading': loading }">
          <table class="data-table">
            <thead>
              <tr>
                <th>邀请码</th>
                <th>状态</th>
                <th>创建</th>
                <th>有效期至</th>
                <th>使用</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="item in data.items" :key="item.code">
                <td data-label="邀请码"><span class="mono">{{ item.code }}</span></td>
                <td data-label="状态">
                  <span class="pill" :class="statusTone(item)">{{ statusLabel(item) }}</span>
                </td>
                <td data-label="创建">
                  <div class="stacked">
                    <span>{{ formatDateTime(item.createdAtMs) }}</span>
                    <small class="muted">{{ item.createdBy }}</small>
                  </div>
                </td>
                <td data-label="有效期至">{{ formatDateTime(item.expiresAtMs) }}</td>
                <td data-label="使用">
                  <div v-if="item.usedAtMs" class="stacked">
                    <span>{{ formatDateTime(item.usedAtMs) }}</span>
                    <small class="muted mono">{{ item.usedBy }}</small>
                  </div>
                  <span v-else class="muted">未使用</span>
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <PagerBar
          :page="data.page"
          :page-size="data.pageSize"
          :total="data.total"
          @change="changePage"
        />
      </template>
    </section>
  </div>
</template>
