<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { ApiError, adminApi } from "../api";
import ConfirmDialog from "../components/ConfirmDialog.vue";
import DataState from "../components/DataState.vue";
import PagerBar from "../components/PagerBar.vue";
import StatusPill from "../components/StatusPill.vue";
import { formatDateTime, formatRelative } from "../lib/format";
import { toast } from "../lib/toast";
import type { AdminUser, UserPage, UserStatus } from "../types";

const pageSize = 20;
const keyword = ref("");
const status = ref<UserStatus | "">("");
const page = ref(1);
const data = ref<UserPage | null>(null);
const loading = ref(false);
const error = ref("");

const pendingUser = ref<AdminUser | null>(null);
const pendingMode = ref<"toggle" | "kick">("toggle");
const actionBusy = ref(false);

const ratingUser = ref<AdminUser | null>(null);
const ratingDelta = ref(0);
const ratingReason = ref("");
const ratingBusy = ref(false);
const ratingError = ref("");

const statusTabs: { value: UserStatus | ""; label: string }[] = [
  { value: "", label: "全部" },
  { value: "active", label: "启用" },
  { value: "disabled", label: "禁用" },
];

const confirmVisible = computed(() => pendingUser.value !== null);
const confirmDanger = computed(
  () => pendingMode.value === "toggle" && pendingUser.value?.status === "active",
);
const confirmTitle = computed(() => {
  if (pendingMode.value === "kick") return "立即踢下线？";
  return confirmDanger.value ? "禁用这个账号？" : "恢复这个账号？";
});
const confirmMessage = computed(() => {
  const user = pendingUser.value;
  if (!user) return "";
  if (pendingMode.value === "kick") {
    return `将断开 ${user.nickname}（${user.playerId}）当前所有在线连接；账号状态不变，玩家可以重新登录。`;
  }
  return confirmDanger.value
    ? `禁用后 ${user.nickname}（${user.playerId}）的在线连接立即断开，旧 access token 失效，且无法再登录或刷新令牌。`
    : `解禁后 ${user.nickname}（${user.playerId}）可以重新登录，已有 access token 在未撤销时恢复可用。`;
});

async function load() {
  loading.value = true;
  error.value = "";
  try {
    data.value = await adminApi.users({
      keyword: keyword.value.trim(),
      status: status.value,
      page: page.value,
      pageSize,
    });
  } catch (err) {
    error.value = err instanceof ApiError ? err.message : "用户列表加载失败。";
  } finally {
    loading.value = false;
  }
}

function search() {
  page.value = 1;
  load();
}

function switchStatus(value: UserStatus | "") {
  if (status.value === value) return;
  status.value = value;
  page.value = 1;
  load();
}

function changePage(next: number) {
  page.value = next;
  load();
}

function askToggle(user: AdminUser) {
  pendingMode.value = "toggle";
  pendingUser.value = user;
}

function askKick(user: AdminUser) {
  pendingMode.value = "kick";
  pendingUser.value = user;
}

async function confirmAction() {
  const user = pendingUser.value;
  if (!user) return;
  actionBusy.value = true;
  try {
    if (pendingMode.value === "kick") {
      await adminApi.updateUser(user.playerId, { kick: true, reason: "后台手动踢下线" });
      toast("已发送踢下线信号，在线连接会被服务端断开。");
    } else {
      const target: UserStatus = user.status === "active" ? "disabled" : "active";
      await adminApi.updateUser(user.playerId, { status: target });
      toast(target === "disabled" ? "账号已禁用，在线连接已断开。" : "账号已恢复启用。");
    }
    pendingUser.value = null;
    await load();
  } catch (err) {
    toast(err instanceof ApiError ? err.message : "操作失败。", "error");
  } finally {
    actionBusy.value = false;
  }
}

function askRating(user: AdminUser) {
  ratingUser.value = user;
  ratingDelta.value = 0;
  ratingReason.value = "";
  ratingError.value = "";
}

function closeRating() {
  if (ratingBusy.value) return;
  ratingUser.value = null;
}

async function submitRating() {
  const user = ratingUser.value;
  if (!user) return;
  const delta = Number(ratingDelta.value);
  if (!Number.isInteger(delta) || delta === 0 || Math.abs(delta) > 1000) {
    ratingError.value = "积分增量需为 -1000 到 1000 之间的非零整数。";
    return;
  }
  if (ratingReason.value.trim().length < 2) {
    ratingError.value = "请填写至少 2 个字的改分理由。";
    return;
  }
  ratingBusy.value = true;
  ratingError.value = "";
  try {
    const result = await adminApi.adjustUserRating(user.playerId, delta, ratingReason.value.trim());
    toast(`${user.nickname} 的段位分已从 ${result.previousRating ?? 0} 调整为 ${result.rating}。`);
    ratingUser.value = null;
  } catch (err) {
    ratingError.value = err instanceof ApiError ? err.message : "改分失败。";
  } finally {
    ratingBusy.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="page">
    <header class="page-head">
      <div>
        <p class="eyebrow">ACCOUNTS</p>
        <h2>用户管理</h2>
        <p class="page-head__desc">按玩家 ID、昵称或手机尾号检索。启停状态即时生效，并自动写入审计。</p>
      </div>
      <div class="page-head__actions">
        <span v-if="data" class="muted">共 {{ data.total }} 个匹配账号</span>
      </div>
    </header>

    <section class="toolbar">
      <form class="search-box" @submit.prevent="search">
        <span class="search-box__icon" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none">
            <circle cx="10.5" cy="10.5" r="6" />
            <path d="M15.2 15.2 20 20" />
          </svg>
        </span>
        <input
          v-model="keyword"
          class="input input--flush"
          type="search"
          placeholder="玩家 ID / 昵称 / 手机尾号"
          aria-label="搜索用户"
        />
        <button class="btn btn--primary btn--sm" type="submit" :disabled="loading">检索</button>
      </form>

      <div class="segmented" role="tablist" aria-label="按状态筛选">
        <button
          v-for="tab in statusTabs"
          :key="tab.value || 'all'"
          class="segmented__item"
          :class="{ 'segmented__item--active': status === tab.value }"
          type="button"
          role="tab"
          :aria-selected="status === tab.value"
          @click="switchStatus(tab.value)"
        >
          {{ tab.label }}
        </button>
      </div>
    </section>

    <DataState
      v-if="!data && loading"
      kind="loading"
      title="正在读取账号"
      message="没有 PG 时读取的是服务端内存档案，重启后仍会保留已恢复的部分。"
    />
    <DataState v-else-if="!data && error" kind="error" title="账号列表加载失败" :message="error">
      <button class="btn btn--primary btn--sm" type="button" @click="load">重新加载</button>
    </DataState>

    <template v-else-if="data">
      <div v-if="error" class="inline-alert inline-alert--error" role="alert">
        {{ error }}
        <button class="text-link" type="button" @click="load">重试</button>
      </div>

      <div v-if="data.items.length === 0" class="panel">
        <DataState kind="empty" title="没有匹配的账号" message="换一个关键词，或切换状态筛选再试。">
          <button class="btn btn--ghost btn--sm" type="button" @click="keyword = ''; status = ''; search()">
            清空条件
          </button>
        </DataState>
      </div>

      <div v-else class="table-card" :class="{ 'is-loading': loading }">
        <table class="data-table">
          <thead>
            <tr>
              <th>玩家</th>
              <th>手机尾号</th>
              <th>状态</th>
              <th>注册时间</th>
              <th class="data-table__action">操作</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="user in data.items" :key="user.playerId">
              <td data-label="玩家">
                <div class="user-cell">
                  <span class="avatar">{{ user.nickname.slice(0, 1) }}</span>
                  <div>
                    <strong>{{ user.nickname }}</strong>
                    <small class="mono">{{ user.playerId }}</small>
                  </div>
                </div>
              </td>
              <td data-label="手机尾号"><span class="mono">****{{ user.phoneTail4 }}</span></td>
              <td data-label="状态">
                <StatusPill
                  :tone="user.status === 'active' ? 'active' : 'disabled'"
                  :label="user.status === 'active' ? '启用' : '禁用'"
                  dot
                />
              </td>
              <td data-label="注册时间">
                <div class="stacked">
                  <span>{{ formatDateTime(user.createdAtMs) }}</span>
                  <small class="muted">{{ formatRelative(user.createdAtMs) }}</small>
                </div>
              </td>
              <td class="data-table__action" data-label="操作">
                <div class="table-actions">
                  <button class="btn btn--ghost btn--sm" type="button" @click="askRating(user)">
                    改分
                  </button>
                  <button
                    v-if="user.status === 'active'"
                    class="btn btn--ghost btn--sm"
                    type="button"
                    @click="askKick(user)"
                  >
                    踢下线
                  </button>
                  <button
                    class="btn btn--sm"
                    :class="user.status === 'active' ? 'btn--danger-ghost' : 'btn--ghost'"
                    type="button"
                    @click="askToggle(user)"
                  >
                    {{ user.status === "active" ? "禁用" : "启用" }}
                  </button>
                </div>
              </td>
            </tr>
          </tbody>
        </table>

        <PagerBar :page="page" :page-size="pageSize" :total="data.total" @change="changePage" />
      </div>
    </template>

    <ConfirmDialog
      :visible="confirmVisible"
      :title="confirmTitle"
      :message="confirmMessage"
      :confirm-text="pendingMode === 'kick' ? '确认踢下线' : confirmDanger ? '确认禁用' : '恢复启用'"
      :danger="confirmDanger"
      :busy="actionBusy"
      @close="pendingUser = null"
      @confirm="confirmAction"
    />

    <Teleport to="body">
      <Transition name="modal">
        <div
          v-if="ratingUser"
          class="modal-root"
          role="dialog"
          aria-modal="true"
          aria-label="人工改分"
        >
          <div class="modal-mask" @click="closeRating" />
          <div class="modal-card">
            <div class="modal-card__head">
              <span class="modal-card__icon">±</span>
              <h3>人工改分</h3>
            </div>
            <p class="modal-card__body">
              {{ ratingUser.nickname }}（{{ ratingUser.playerId }}）<br />
              只调整排位积分，不增加场次或胜场；本次操作会写入审计。
            </p>
            <form class="rating-form" @submit.prevent="submitRating">
              <label class="field">
                <span class="field__label">积分增量</span>
                <input
                  v-model.number="ratingDelta"
                  class="input"
                  type="number"
                  min="-1000"
                  max="1000"
                  step="1"
                  placeholder="例如 +30 或 -15"
                />
                <span class="field__hint">范围 -1000 到 1000，不能为 0。</span>
              </label>
              <label class="field">
                <span class="field__label">改分理由</span>
                <input
                  v-model="ratingReason"
                  class="input"
                  type="text"
                  maxlength="120"
                  placeholder="例如：补偿第 3 局结算失败"
                />
              </label>
              <p v-if="ratingError" class="form-error" role="alert">{{ ratingError }}</p>
              <div class="modal-card__actions">
                <button class="btn btn--ghost" type="button" :disabled="ratingBusy" @click="closeRating">
                  取消
                </button>
                <button class="btn btn--primary" type="submit" :disabled="ratingBusy">
                  {{ ratingBusy ? "提交中…" : "确认改分" }}
                </button>
              </div>
            </form>
          </div>
        </div>
      </Transition>
    </Teleport>
  </div>
</template>
