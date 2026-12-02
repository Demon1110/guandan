<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import DataState from "../components/DataState.vue";
import { ApiError, adminApi } from "../api";
import { formatDateTime } from "../lib/format";
import { toast } from "../lib/toast";
import type { AdminAccount, AdminRole } from "../types";

const accounts = ref<AdminAccount[]>([]);
const loading = ref(false);
const error = ref("");

const roleOptions: Array<{ value: AdminRole; label: string; hint: string }> = [
  { value: "admin", label: "管理员", hint: "全部动作：发布、处置、发码、管号" },
  { value: "researcher", label: "研发", hint: "可看、可编辑规则草稿、可导出回放" },
  { value: "readonly", label: "只读", hint: "只能查看，不导出回放" },
];

const roleLabels: Record<AdminRole, string> = {
  admin: "管理员",
  researcher: "研发",
  readonly: "只读",
};

const form = reactive({
  phone: "",
  displayName: "",
  role: "researcher" as AdminRole,
});
const creating = ref(false);

const credential = ref<{
  title: string;
  secret: string;
  otpauthUrl: string;
} | null>(null);
const copied = ref("");

const activeCount = computed(
  () => accounts.value.filter((item) => item.status === "active").length,
);

async function load() {
  loading.value = true;
  error.value = "";
  try {
    const result = await adminApi.accounts();
    accounts.value = result.items;
  } catch (err) {
    error.value = err instanceof ApiError ? err.message : "账号列表加载失败。";
  } finally {
    loading.value = false;
  }
}

async function createAccount() {
  const phone = form.phone.trim();
  const name = form.displayName.trim();
  if (!/^1\d{10}$/.test(phone)) {
    toast("请输入 11 位手机号。", "error");
    return;
  }
  if (!name) {
    toast("请填写显示名。", "error");
    return;
  }
  creating.value = true;
  try {
    const result = await adminApi.createAccount({
      phone,
      displayName: name,
      role: form.role,
    });
    credential.value = {
      title: `${result.account.displayName}（尾号 ${result.account.phoneTail4}）`,
      secret: result.totpSecret,
      otpauthUrl: result.otpauthUrl,
    };
    form.phone = "";
    form.displayName = "";
    toast("账号已创建，请把动态码密钥交给本人绑定验证器。");
    await load();
  } catch (err) {
    toast(err instanceof ApiError ? err.message : "建号失败。", "error");
  } finally {
    creating.value = false;
  }
}

async function changeRole(account: AdminAccount, role: AdminRole) {
  if (role === account.role) return;
  try {
    const result = await adminApi.patchAccount(account.id, { role });
    toast(`${account.displayName} 已改为「${roleLabels[result.account.role]}」。`);
    await load();
  } catch (err) {
    toast(err instanceof ApiError ? err.message : "改角色失败。", "error");
  }
}

async function toggleStatus(account: AdminAccount) {
  const next = account.status === "active" ? "disabled" : "active";
  try {
    await adminApi.patchAccount(account.id, { status: next });
    toast(
      next === "disabled"
        ? `${account.displayName} 已停用，旧会话立即失效。`
        : `${account.displayName} 已恢复启用。`,
    );
    await load();
  } catch (err) {
    toast(err instanceof ApiError ? err.message : "状态更新失败。", "error");
  }
}

async function resetTotp(account: AdminAccount) {
  try {
    const result = await adminApi.patchAccount(account.id, { resetTotp: true });
    if (result.totpSecret && result.otpauthUrl) {
      credential.value = {
        title: `${result.account.displayName}（尾号 ${result.account.phoneTail4}）`,
        secret: result.totpSecret,
        otpauthUrl: result.otpauthUrl,
      };
    }
    toast("动态码密钥已重置，请让本人重新绑定验证器。");
    await load();
  } catch (err) {
    toast(err instanceof ApiError ? err.message : "重置动态码失败。", "error");
  }
}

async function copy(text: string, key: string) {
  try {
    await navigator.clipboard.writeText(text);
    copied.value = key;
    setTimeout(() => (copied.value = ""), 2000);
  } catch {
    toast("复制失败，请手动选中复制。", "error");
  }
}

onMounted(load);
</script>

<template>
  <div class="page-stack">
    <section class="section-block">
      <div class="section-head">
        <div>
          <p class="eyebrow">ADMIN ACCOUNTS</p>
          <h3>后台账号</h3>
          <p class="section-head__desc">
            手机号 + 验证器动态码登录，会话 8 小时。三种角色按 §8.1 矩阵执行：管理员全权、研发可编辑草稿与导出回放、只读仅查看。
            建号时返回一次动态码密钥，之后只能重置，不在列表里展示。
          </p>
        </div>
        <div class="section-head__actions">
          <span v-if="!loading" class="muted">启用中 {{ activeCount }} / {{ accounts.length }}</span>
          <button class="btn btn--ghost btn--sm" type="button" :disabled="loading" @click="load">
            {{ loading ? "刷新中…" : "刷新" }}
          </button>
        </div>
      </div>

      <div class="panel account-form">
        <label class="field account-form__field">
          <span class="field__label">手机号</span>
          <input
            v-model="form.phone"
            class="input input--mono"
            type="tel"
            inputmode="numeric"
            maxlength="11"
            placeholder="13800138000"
            :disabled="creating"
          />
        </label>
        <label class="field account-form__field">
          <span class="field__label">显示名</span>
          <input
            v-model="form.displayName"
            class="input"
            type="text"
            maxlength="24"
            placeholder="研发小张"
            :disabled="creating"
          />
        </label>
        <label class="field account-form__field">
          <span class="field__label">角色</span>
          <select v-model="form.role" class="input" :disabled="creating">
            <option v-for="item in roleOptions" :key="item.value" :value="item.value">
              {{ item.label }}
            </option>
          </select>
          <span class="field__hint">{{ roleOptions.find((item) => item.value === form.role)?.hint }}</span>
        </label>
        <button class="btn btn--primary" type="button" :disabled="creating" @click="createAccount">
          {{ creating ? "建号中…" : "建号并生成密钥" }}
        </button>
      </div>

      <div v-if="credential" class="panel invite-ticket">
        <div>
          <p class="eyebrow">TOTP SECRET · 只展示这一次</p>
          <p class="muted">{{ credential.title }}</p>
          <p class="invite-ticket__code mono">{{ credential.secret }}</p>
          <p class="muted">
            验证器里选手动输入密钥；或把下面的链接生成二维码扫一下。密钥不再落前端存储。
          </p>
          <p class="mono muted account-form__url">{{ credential.otpauthUrl }}</p>
        </div>
        <div class="account-form__actions">
          <button class="btn btn--ghost btn--sm" type="button" @click="copy(credential.secret, 'secret')">
            {{ copied === "secret" ? "已复制密钥" : "复制密钥" }}
          </button>
          <button
            class="btn btn--ghost btn--sm"
            type="button"
            @click="copy(credential.otpauthUrl, 'url')"
          >
            {{ copied === "url" ? "已复制链接" : "复制 otpauth 链接" }}
          </button>
          <button class="btn btn--quiet btn--sm" type="button" @click="credential = null">收起</button>
        </div>
      </div>
    </section>

    <section class="section-block">
      <div class="section-head">
        <div>
          <p class="eyebrow">ROSTER</p>
          <h3>账号清单</h3>
        </div>
      </div>

      <DataState
        v-if="!accounts.length && loading"
        kind="loading"
        title="正在读取后台账号"
        message="账号存在服务端内存镜像；接 PG 时随启动恢复。"
      />
      <DataState
        v-else-if="!accounts.length && error"
        kind="error"
        title="账号加载失败"
        :message="error"
      >
        <button class="btn btn--primary btn--sm" type="button" @click="load">重新加载</button>
      </DataState>
      <div v-else-if="!accounts.length" class="panel">
        <DataState
          kind="empty"
          title="还没有后台账号"
          message="现在仍可用引导令牌登录；建议先建一个管理员账号，再让其他人按角色入座。"
        />
      </div>

      <div v-else class="table-card" :class="{ 'is-loading': loading }">
        <table class="data-table">
          <thead>
            <tr>
              <th>账号</th>
              <th>角色</th>
              <th>状态</th>
              <th>创建</th>
              <th>最近登录</th>
              <th class="data-table__action">操作</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="account in accounts" :key="account.id">
              <td data-label="账号">
                <div class="stacked">
                  <strong>{{ account.displayName }}</strong>
                  <small class="muted mono">尾号 {{ account.phoneTail4 }} · {{ account.id }}</small>
                </div>
              </td>
              <td data-label="角色">
                <select
                  class="input input--compact"
                  :value="account.role"
                  :disabled="account.status === 'disabled'"
                  @change="changeRole(account, ($event.target as HTMLSelectElement).value as AdminRole)"
                >
                  <option v-for="item in roleOptions" :key="item.value" :value="item.value">
                    {{ item.label }}
                  </option>
                </select>
              </td>
              <td data-label="状态">
                <span class="pill" :class="account.status === 'active' ? 'pill--on' : 'pill--off'">
                  {{ account.status === "active" ? "启用" : "停用" }}
                </span>
              </td>
              <td data-label="创建">
                <div class="stacked">
                  <span>{{ formatDateTime(account.createdAtMs) }}</span>
                  <small class="muted">{{ account.createdBy }}</small>
                </div>
              </td>
              <td data-label="最近登录">
                <span v-if="account.lastLoginAtMs">{{ formatDateTime(account.lastLoginAtMs) }}</span>
                <span v-else class="muted">从未登录</span>
              </td>
              <td class="data-table__action" data-label="操作">
                <div class="account-form__actions">
                  <button
                    class="btn btn--ghost btn--sm"
                    type="button"
                    title="重置后旧动态码立即失效"
                    @click="resetTotp(account)"
                  >
                    重置动态码
                  </button>
                  <button
                    class="btn btn--quiet btn--sm"
                    type="button"
                    @click="toggleStatus(account)"
                  >
                    {{ account.status === "active" ? "停用" : "启用" }}
                  </button>
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>
  </div>
</template>
