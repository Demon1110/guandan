<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import { ApiError, adminApi, clearToken, getToken, setToken } from "../api";

const router = useRouter();
const route = useRoute();

const mode = ref<"account" | "token">("account");
const phone = ref("");
const code = ref("");
const token = ref("");
const loading = ref(false);
const error = ref("");
const expired = computed(() => route.query.expired === "1");

onMounted(() => {
  // 已经有令牌时由路由守卫直接放行，这里只把残留值带进输入框，避免误导。
  token.value = getToken();
});

function redirectTarget(): string {
  const redirect = typeof route.query.redirect === "string" ? route.query.redirect : "/";
  // 只接受站内路径，避免把登录页当开放跳板。
  return redirect.startsWith("/") && !redirect.startsWith("//") ? redirect : "/";
}

async function enter() {
  await router.replace(redirectTarget());
}

async function submitAccount() {
  const trimmedPhone = phone.value.trim();
  const trimmedCode = code.value.trim();
  if (!/^1\d{10}$/.test(trimmedPhone)) {
    error.value = "请输入 11 位手机号。";
    return;
  }
  if (!/^\d{6}$/.test(trimmedCode)) {
    error.value = "请输入验证器里的 6 位动态码。";
    return;
  }
  loading.value = true;
  error.value = "";
  try {
    const result = await adminApi.login(trimmedPhone, trimmedCode);
    setToken(result.token);
    await enter();
  } catch (err) {
    error.value = err instanceof ApiError ? err.message : "登录失败，请稍后重试。";
  } finally {
    loading.value = false;
  }
}

async function submitToken() {
  const value = token.value.trim();
  if (!value) {
    error.value = "请填写运营后台管理令牌。";
    return;
  }
  loading.value = true;
  error.value = "";
  setToken(value);
  try {
    await adminApi.session();
    await enter();
  } catch (err) {
    clearToken();
    error.value = err instanceof ApiError ? err.message : "登录失败，请稍后重试。";
  } finally {
    loading.value = false;
  }
}

function switchMode(next: "account" | "token") {
  mode.value = next;
  error.value = "";
}
</script>

<template>
  <main class="login-page">
    <section class="login-brand">
      <div class="login-brand__glow" aria-hidden="true" />
      <div class="brand-lockup">
        <span class="brand-mark">掼</span>
        <div>
          <p class="brand-lockup__name">掼蛋 · 运营后台</p>
          <p class="brand-lockup__sub">GUANDAN OPS CONSOLE</p>
        </div>
      </div>

      <div class="login-brand__copy">
        <p class="eyebrow">M3 · 角色与会话</p>
        <h1>把牌桌之外的事，<br />收进一个安静的界面。</h1>
        <p class="login-brand__desc">
          管理员、研发、只读三种账号按权限各司其职；登录用手机号 + 验证器动态码，会话 8 小时自动失效。
          所有写操作留痕。
        </p>
      </div>

      <ul class="login-brand__points">
        <li><span>01</span>账号启停与状态巡检</li>
        <li><span>02</span>玩法模式与续局节奏</li>
        <li><span>03</span>规则发布与回放导出</li>
      </ul>

      <p class="login-brand__foot">内网管理入口 · 后台会话独立于玩家登录态</p>
    </section>

    <section class="login-panel">
      <div class="login-card">
        <header class="login-card__head">
          <p class="eyebrow">ADMIN ACCESS</p>
          <h2>进入运营后台</h2>
          <p>账号登录需要管理员事先建号并绑定验证器。</p>
        </header>

        <div class="segmented login-card__tabs" role="group" aria-label="登录方式">
          <button
            class="segmented__item"
            :class="{ 'segmented__item--active': mode === 'account' }"
            type="button"
            @click="switchMode('account')"
          >
            账号登录
          </button>
          <button
            class="segmented__item"
            :class="{ 'segmented__item--active': mode === 'token' }"
            type="button"
            @click="switchMode('token')"
          >
            管理令牌
          </button>
        </div>

        <div v-if="expired" class="inline-alert inline-alert--warn" role="status">
          登录状态已失效，请重新登录。
        </div>

        <form v-if="mode === 'account'" class="login-form" @submit.prevent="submitAccount">
          <label class="field">
            <span class="field__label">手机号</span>
            <div class="input-wrap">
              <input
                v-model="phone"
                class="input input--mono"
                type="tel"
                name="phone"
                inputmode="numeric"
                maxlength="11"
                autocomplete="username"
                placeholder="13800138000"
                :disabled="loading"
              />
            </div>
          </label>

          <label class="field">
            <span class="field__label">6 位动态码</span>
            <div class="input-wrap">
              <input
                v-model="code"
                class="input input--mono"
                type="text"
                name="totp"
                inputmode="numeric"
                maxlength="6"
                autocomplete="one-time-code"
                spellcheck="false"
                placeholder="123456"
                :disabled="loading"
              />
            </div>
            <span class="field__hint">打开验证器 App，输入「掼蛋运营台」的当前 6 位数字。</span>
          </label>

          <p v-if="error" class="form-error" role="alert">{{ error }}</p>

          <button class="btn btn--primary btn--block" type="submit" :disabled="loading">
            <span v-if="loading" class="spinner spinner--inline" aria-hidden="true" />
            {{ loading ? "校验动态码…" : "进入后台" }}
          </button>
        </form>

        <form v-else class="login-form" @submit.prevent="submitToken">
          <label class="field">
            <span class="field__label">管理令牌</span>
            <div class="input-wrap">
              <input
                v-model="token"
                class="input input--mono"
                type="password"
                name="adminToken"
                autocomplete="off"
                spellcheck="false"
                placeholder="gf-dev-admin-token"
                :disabled="loading"
              />
            </div>
            <span class="field__hint">
              引导令牌等价于管理员，适合首台机器与本地联调；日常请改用账号登录。
            </span>
          </label>

          <p v-if="error" class="form-error" role="alert">{{ error }}</p>

          <button class="btn btn--primary btn--block" type="submit" :disabled="loading">
            <span v-if="loading" class="spinner spinner--inline" aria-hidden="true" />
            {{ loading ? "校验令牌…" : "进入后台" }}
          </button>
        </form>

        <footer class="login-card__foot">
          <span class="dot-sep" aria-hidden="true" />
          会话令牌仅保存在当前浏览器的 sessionStorage，8 小时后或关闭标签页即失效。
        </footer>
      </div>
    </section>
  </main>
</template>
