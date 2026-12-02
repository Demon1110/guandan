import { createRouter, createWebHashHistory } from "vue-router";
import { getToken } from "./api";
import AdminLayout from "./layouts/AdminLayout.vue";
import AccountsView from "./views/AccountsView.vue";
import AuditsView from "./views/AuditsView.vue";
import GamesView from "./views/GamesView.vue";
import InvitesView from "./views/InvitesView.vue";
import LoginView from "./views/LoginView.vue";
import MatchesView from "./views/MatchesView.vue";
import OverviewView from "./views/OverviewView.vue";
import ReconciliationView from "./views/ReconciliationView.vue";
import RulesView from "./views/RulesView.vue";
import UsersView from "./views/UsersView.vue";

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: "/login",
      name: "login",
      component: LoginView,
      meta: { public: true, title: "登录" },
    },
    {
      path: "/",
      component: AdminLayout,
      children: [
        {
          path: "",
          name: "overview",
          component: OverviewView,
          meta: { title: "总览" },
        },
        {
          path: "users",
          name: "users",
          component: UsersView,
          meta: { title: "用户管理" },
        },
        {
          path: "games",
          name: "games",
          component: GamesView,
          meta: { title: "玩法配置" },
        },
        {
          path: "rules",
          name: "rules",
          component: RulesView,
          meta: { title: "规则发布" },
        },
        {
          path: "matches",
          name: "matches",
          component: MatchesView,
          meta: { title: "对局记录" },
        },
        {
          path: "reconciliation",
          name: "reconciliation",
          component: ReconciliationView,
          meta: { title: "每日对账" },
        },
        {
          path: "audits",
          name: "audits",
          component: AuditsView,
          meta: { title: "审计日志" },
        },
        {
          path: "accounts",
          name: "accounts",
          component: AccountsView,
          meta: { title: "后台账号" },
        },
        {
          path: "invites",
          name: "invites",
          component: InvitesView,
          meta: { title: "手动发码" },
        },
      ],
    },
    { path: "/:pathMatch(.*)*", redirect: "/" },
  ],
});

router.beforeEach((to) => {
  const authed = Boolean(getToken());
  if (!authed && to.meta.public !== true) {
    return { name: "login", query: { redirect: to.fullPath } };
  }
  if (authed && to.name === "login") {
    return { name: "overview" };
  }
  return true;
});

router.afterEach((to) => {
  document.title = `${String(to.meta.title ?? "运营后台")} · 掼蛋`;
});

export default router;
