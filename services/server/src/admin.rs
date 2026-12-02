//! 运营后台（M2 最小管理台）。
//!
//! 鉴权用独立的 `GF_ADMIN_TOKEN`（Bearer），与玩家 access token 完全分离：
//! 后台令牌泄露也只影响管理接口，不会伪造玩家身份。令牌为空 = 后台关闭。
//!
//! 本轮交付：
//! - 概览（账号/对局/房间/存储状态）；
//! - 用户列表、按玩家 ID / 昵称 / 尾号检索、启用/禁用；
//! - 玩法配置（开关、模式、结算续局间隔），即时作用到新房间与匹配；
//! - 对局记录只读列表；
//! - 写操作审计（状态变更、配置变更）。
//!
//! 用户/对局数据优先读 PG；没接 PG 时用户列表退回 `Auth` 内存档案，
//! 对局列表为空。审计写 PG 失败只打日志，不阻断已经生效的管理动作。

use std::sync::atomic::{AtomicU64, Ordering};

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use gf_engine::contract::{Level, Validation};
use gf_engine::ruleset::{from_yaml, validate};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::{Mutex, RwLock};

use crate::auth::Profile;
use crate::lobby::Mode;
use crate::store::AdminAccount;
use crate::store::{DeadLetterRetryOutcome, RuleDeployRow, RuleVersionRow};
use crate::{now_unix_ms, App};

/// 玩法配置默认值（掼蛋 v1 只有这一款，game_id 固定）。
pub const DEFAULT_GAME_ID: &str = "guandan";

/// 运营可改的玩法配置。规则集版本、座位数来自编译产物，后台只读展示。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSetting {
    pub game_id: String,
    pub display_name: String,
    pub enabled: bool,
    /// `casual` / `ranked` / `mixed` 子集；空表在 enabled=true 时非法。
    pub modes: Vec<String>,
    /// 结算后自动开下一局的间隔（毫秒）。
    pub next_deal_ms: u64,
    pub updated_at_ms: u64,
}

impl Default for GameSetting {
    fn default() -> Self {
        Self {
            game_id: DEFAULT_GAME_ID.to_owned(),
            display_name: "掼蛋".to_owned(),
            enabled: true,
            modes: vec!["casual".to_owned(), "ranked".to_owned(), "mixed".to_owned()],
            next_deal_ms: 5_000,
            updated_at_ms: 0,
        }
    }
}

impl GameSetting {
    pub fn mode_enabled(&self, mode: Mode) -> bool {
        self.enabled && self.modes.iter().any(|m| m == mode.as_str())
    }
}

/// 已注册的规则集版本。
///
/// `source_yaml` 是草稿态源码（不含 `version` 键）；`validation` 是最近一次
/// 校验报告，`canaryEligible` 表示 L1–L4 全跑且零 finding，只有它为真才允许灰度。
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleVersion {
    pub version: String,
    pub ruleset_id: String,
    pub source_yaml: String,
    /// `draft` / `canary` / `full` / `retired`。
    pub status: String,
    pub canary_percent: u8,
    pub validation: Value,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
}

impl RuleVersion {
    pub fn canary_eligible(&self) -> bool {
        self.validation
            .get("canaryEligible")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
}

impl From<RuleVersionRow> for RuleVersion {
    fn from(row: RuleVersionRow) -> Self {
        let validation = serde_json::from_str(&row.validation_json).unwrap_or_else(|_| json!({}));
        Self {
            version: row.version,
            ruleset_id: row.ruleset_id,
            source_yaml: row.source_yaml,
            status: row.status,
            canary_percent: row.canary_percent.clamp(0, 100) as u8,
            validation,
            created_at_ms: row.created_at_ms,
            updated_at_ms: row.updated_at_ms,
        }
    }
}

/// 规则集发布态。`full_version = None` 表示沿用编译期内置经典规则集。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleDeploy {
    pub full_version: Option<String>,
    pub canary_version: Option<String>,
    pub canary_percent: u8,
    pub previous_full: Option<String>,
    pub updated_at_ms: u64,
}

impl From<RuleDeployRow> for RuleDeploy {
    fn from(row: RuleDeployRow) -> Self {
        Self {
            full_version: row.full_version,
            canary_version: row.canary_version,
            canary_percent: row.canary_percent.clamp(0, 100) as u8,
            previous_full: row.previous_full,
            updated_at_ms: row.updated_at_ms,
        }
    }
}

impl RuleDeploy {
    pub fn row(&self) -> RuleDeployRow {
        RuleDeployRow {
            full_version: self.full_version.clone(),
            canary_version: self.canary_version.clone(),
            canary_percent: self.canary_percent as i32,
            previous_full: self.previous_full.clone(),
            updated_at_ms: self.updated_at_ms,
        }
    }
}

/// 当前进程里参与分流的一条规则集；建桌时按灰度比例选它。
#[derive(Clone, Debug)]
pub struct ActiveRuleset {
    pub version: String,
    pub yaml: String,
}

/// 异步 dry-run 任务；L3 要跑 200 局，不能挂在 HTTP 请求里等。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DryRunJob {
    pub job_id: String,
    pub version: String,
    /// `running` / `done` / `failed`。
    pub status: String,
    pub started_at_ms: u64,
    pub finished_at_ms: Option<u64>,
    pub validation: Option<Value>,
    pub error: Option<String>,
}

/// 后台写操作审计。
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminAudit {
    pub audit_id: String,
    pub action: String,
    pub target: String,
    pub actor: String,
    pub detail: Value,
    pub created_at_ms: u64,
}

/// 后台角色（§8.1 三角色矩阵）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AdminRole {
    /// 管理员（产品负责人本人）：全部动作。
    Admin,
    /// 研发：可看、可编辑草稿、可导出回放，不可发布/运营处置。
    Researcher,
    /// 只读（外部审计/临时旁观）：只读，不导出回放。
    Readonly,
}

impl AdminRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Researcher => "researcher",
            Self::Readonly => "readonly",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "admin" => Some(Self::Admin),
            "researcher" => Some(Self::Researcher),
            "readonly" => Some(Self::Readonly),
            _ => None,
        }
    }

    /// 权限矩阵的唯一实现；前端隐藏按钮只是体验，判定必须在这里。
    pub fn allows(self, perm: AdminPerm) -> bool {
        match perm {
            AdminPerm::View => true,
            AdminPerm::EditRuleset | AdminPerm::ExportReplay => {
                matches!(self, Self::Admin | Self::Researcher)
            }
            AdminPerm::PublishRules
            | AdminPerm::ModeratePlayer
            | AdminPerm::IssueInvite
            | AdminPerm::ManageAccounts => self == Self::Admin,
        }
    }
}

/// 后台权限点；与 §8.1 动作逐条对应，不按端点另造语义。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdminPerm {
    /// 查看 RuleSet、房间、账号、对局、审计。
    View,
    /// 编辑 RuleSet 草稿、跑 dry-run。
    EditRuleset,
    /// 灰度 / 全量 / 回滚、玩法配置。
    PublishRules,
    /// 导出回放包（含他人手牌，属敏感导出）。
    ExportReplay,
    /// 踢人 / 封号 / 人工改分 / 死信补写。
    ModeratePlayer,
    /// 手动发码。
    IssueInvite,
    /// 管理后台账号。
    ManageAccounts,
}

/// 一次后台请求的身份：`name` 进审计，`role` 决定能做什么。
#[derive(Clone, Debug)]
pub struct AdminActor {
    pub name: String,
    pub role: AdminRole,
    /// 账号会话登录时带账号 id；引导令牌（`GF_ADMIN_TOKEN`）为 `None`。
    pub account_id: Option<String>,
}

/// 邀请码有效期：7 天（§6.7）。
pub const INVITE_CODE_TTL_MS: u64 = 7 * 24 * 60 * 60 * 1_000;

/// 8 位大写字母数字，去掉易混的 I/O/0/1；长度 32 与 256 整除，取模无偏。
const INVITE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// 后台会话有效期：8 小时（§8.2）。
pub const ADMIN_SESSION_TTL_MS: u64 = 8 * 60 * 60 * 1_000;

/// TOTP 时间步长：30 秒；允许前后各 1 步，容忍手机时钟漂移。
const TOTP_STEP_SECS: u64 = 30;
const TOTP_WINDOW_STEPS: u64 = 1;

const BASE32_ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// 生成 20 字节的 TOTP 密钥并编码为 base32（无填充，便于手抄进验证器）。
pub fn generate_totp_secret() -> String {
    use rand::RngCore;
    let mut bytes = [0u8; 20];
    rand::rng().fill_bytes(&mut bytes);
    base32_encode(&bytes)
}

fn base32_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(5) * 8);
    for chunk in bytes.chunks(5) {
        let mut buffer = [0u8; 5];
        buffer[..chunk.len()].copy_from_slice(chunk);
        let value = u64::from(buffer[0]) << 32
            | u64::from(buffer[1]) << 24
            | u64::from(buffer[2]) << 16
            | u64::from(buffer[3]) << 8
            | u64::from(buffer[4]);
        let chars = (chunk.len() * 8).div_ceil(5);
        for index in 0..chars {
            let shift = 35 - index * 5;
            let digit = ((value >> shift) & 0x1f) as usize;
            out.push(BASE32_ALPHABET[digit] as char);
        }
    }
    out
}

fn base32_decode(raw: &str) -> Option<Vec<u8>> {
    let cleaned: Vec<u8> = raw
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace() && *byte != b'=')
        .map(|byte| byte.to_ascii_uppercase())
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(cleaned.len() * 5 / 8);
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for byte in cleaned {
        let value = BASE32_ALPHABET
            .iter()
            .position(|candidate| *candidate == byte)? as u32;
        buffer = (buffer << 5) | value;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
        }
    }
    Some(out)
}

fn totp_at(key: &[u8], step: u64) -> Option<String> {
    use hmac::Mac as _;
    let mut mac = hmac::Hmac::<sha1::Sha1>::new_from_slice(key).ok()?;
    mac.update(&step.to_be_bytes());
    let digest = mac.finalize().into_bytes();
    let offset = usize::from(digest[19] & 0x0f);
    let binary = (u32::from(digest[offset]) & 0x7f) << 24
        | u32::from(digest[offset + 1]) << 16
        | u32::from(digest[offset + 2]) << 8
        | u32::from(digest[offset + 3]);
    Some(format!("{:06}", binary % 1_000_000))
}

/// 当前时刻的 6 位动态码；`secret` 为 base32（大小写、空格与 `=` 都容忍）。
pub fn totp_code(secret: &str, now_ms: u64) -> Option<String> {
    let key = base32_decode(secret)?;
    totp_at(&key, now_ms / 1_000 / TOTP_STEP_SECS)
}

/// 校验动态码：接受当前步与前后各一步，最多比对 3 次且都走定长比较。
fn verify_totp(secret: &str, code: &str, now_ms: u64) -> bool {
    let code = code.trim();
    if code.len() != 6 || !code.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    let Some(key) = base32_decode(secret) else {
        return false;
    };
    let step = now_ms / 1_000 / TOTP_STEP_SECS;
    (step.saturating_sub(TOTP_WINDOW_STEPS)..=step + TOTP_WINDOW_STEPS)
        .filter_map(|candidate| totp_at(&key, candidate))
        .any(|candidate| constant_eq(candidate.as_bytes(), code.as_bytes()))
}

/// 后台会话声明；签名密钥由管理令牌派生，令牌轮换即全端下线。
#[derive(Clone, Debug, Serialize, Deserialize)]
struct AdminSessionClaims {
    /// 账号 id（`acc_...`）。
    sub: String,
    name: String,
    role: AdminRole,
    /// 过期时刻（毫秒）。
    exp: u64,
}

fn admin_session_secret(app: &App) -> String {
    format!("gf-admin-session:{}", app.cfg.admin_token.trim())
}

fn issue_admin_session(app: &App, account: &AdminAccount, now_ms: u64) -> (String, u64) {
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use base64::Engine as _;
    use hmac::Mac as _;
    let exp = now_ms + ADMIN_SESSION_TTL_MS;
    let claims = AdminSessionClaims {
        sub: account.id.clone(),
        name: account.display_name.clone(),
        role: AdminRole::parse(&account.role).unwrap_or(AdminRole::Readonly),
        exp,
    };
    let payload = URL_SAFE_NO_PAD.encode(
        serde_json::to_string(&claims)
            .unwrap_or_else(|_| "{}".to_owned())
            .as_bytes(),
    );
    let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(admin_session_secret(app).as_bytes())
        .expect("HMAC 密钥长度无限制");
    mac.update(payload.as_bytes());
    let signature = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    (format!("{payload}.{signature}"), exp)
}

fn verify_admin_session(app: &App, token: &str) -> Option<AdminSessionClaims> {
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use base64::Engine as _;
    use hmac::Mac as _;
    let (payload, signature) = token.split_once('.')?;
    let signature = URL_SAFE_NO_PAD.decode(signature).ok()?;
    let mut mac =
        hmac::Hmac::<sha2::Sha256>::new_from_slice(admin_session_secret(app).as_bytes()).ok()?;
    mac.update(payload.as_bytes());
    if !constant_eq(mac.finalize().into_bytes().as_slice(), &signature) {
        return None;
    }
    let raw = URL_SAFE_NO_PAD.decode(payload).ok()?;
    let claims: AdminSessionClaims = serde_json::from_slice(&raw).ok()?;
    if claims.exp <= now_unix_ms() {
        return None;
    }
    Some(claims)
}
#[derive(Clone, Debug, Default)]
pub struct AdminStats {
    pub users_total: i64,
    pub users_active: i64,
    pub users_disabled: i64,
    pub users_recent: i64,
    pub matches_total: i64,
    pub matches_recent: i64,
    pub rounds_total: i64,
}

/// `match_record` 的后台只读行。
#[derive(Clone, Debug)]
pub struct AdminMatchRow {
    pub match_id: String,
    pub game_id: String,
    pub match_type: String,
    pub winner_team: Option<i16>,
    pub end_reason: Option<String>,
    pub seats_count: i16,
    pub started_at_ms: u64,
    pub ended_at_ms: Option<u64>,
}

/// 进程级后台状态：配置热缓存 + 审计内存副本 + 规则注册/发布态。
#[derive(Debug)]
pub struct AdminState {
    setting: RwLock<GameSetting>,
    audits: Mutex<Vec<AdminAudit>>,
    audit_seq: AtomicU64,
    rulesets: RwLock<Vec<RuleVersion>>,
    deploy: RwLock<RuleDeploy>,
    /// 建桌序号；灰度按 `seq % 100 < percent` 分流，避免每个房间抽样抖动。
    room_seq: AtomicU64,
    dry_runs: Mutex<Vec<DryRunJob>>,
    dry_seq: AtomicU64,
    /// 未接 PG 时的邀请码内存副本；接了 PG 就以表为准。
    invite_codes: Mutex<Vec<crate::store::InviteCodeRow>>,
    /// 后台账号镜像；启动时从 PG 恢复，增删改先写这里再落库。
    ///
    /// 用 `std::sync::RwLock`（而不是 tokio 的）是因为鉴权在同步路径上，
    /// 每次只取一把短锁读内存，绝不跨 await 持有。
    accounts: std::sync::RwLock<Vec<AdminAccount>>,
}

impl Default for AdminState {
    fn default() -> Self {
        Self {
            setting: RwLock::new(GameSetting::default()),
            audits: Mutex::new(Vec::new()),
            audit_seq: AtomicU64::new(1),
            rulesets: RwLock::new(Vec::new()),
            deploy: RwLock::new(RuleDeploy::default()),
            room_seq: AtomicU64::new(1),
            dry_runs: Mutex::new(Vec::new()),
            dry_seq: AtomicU64::new(1),
            invite_codes: Mutex::new(Vec::new()),
            accounts: std::sync::RwLock::new(Vec::new()),
        }
    }
}

impl AdminState {
    pub async fn setting(&self) -> GameSetting {
        self.setting.read().await.clone()
    }

    /// 玩法配置快照（大厅玩法列表读它，避免把内部锁露出去）。
    pub async fn game_setting(&self) -> GameSetting {
        self.setting.read().await.clone()
    }

    pub async fn game_enabled(&self) -> bool {
        self.setting.read().await.enabled
    }

    pub async fn mode_enabled(&self, mode: Mode) -> bool {
        self.setting.read().await.mode_enabled(mode)
    }

    /// 建房读取；配置写入口已经做过区间校验，这里再夹一次防脏库。
    pub async fn next_deal_ms(&self) -> u64 {
        self.setting.read().await.next_deal_ms.clamp(1_000, 600_000)
    }

    pub async fn replace_setting(&self, setting: GameSetting) {
        *self.setting.write().await = setting;
    }

    /// 启动时恢复规则注册表与发布态。
    pub async fn restore_rules(&self, rulesets: Vec<RuleVersion>, deploy: RuleDeploy) {
        *self.rulesets.write().await = rulesets;
        *self.deploy.write().await = deploy;
    }

    pub async fn rulesets(&self) -> Vec<RuleVersion> {
        self.rulesets.read().await.clone()
    }

    pub async fn deploy(&self) -> RuleDeploy {
        self.deploy.read().await.clone()
    }

    pub async fn rule(&self, version: &str) -> Option<RuleVersion> {
        self.rulesets
            .read()
            .await
            .iter()
            .find(|rule| rule.version == version)
            .cloned()
    }

    /// 注册/更新一条规则；调用方已完成去重与校验。
    pub async fn put_rule(&self, rule: RuleVersion) {
        let mut rules = self.rulesets.write().await;
        match rules.iter_mut().find(|item| item.version == rule.version) {
            Some(item) => *item = rule,
            None => rules.insert(0, rule),
        }
    }

    /// 只更新某条规则的校验结果与可选状态，避免整体覆盖调用方没读到的字段。
    pub async fn update_rule_validation(
        &self,
        version: &str,
        validation: Value,
        updated_at_ms: u64,
    ) -> Option<RuleVersion> {
        let mut rules = self.rulesets.write().await;
        let rule = rules.iter_mut().find(|item| item.version == version)?;
        rule.validation = validation;
        rule.updated_at_ms = updated_at_ms;
        Some(rule.clone())
    }

    pub async fn set_rule_status(
        &self,
        version: &str,
        status: &str,
        canary_percent: u8,
        updated_at_ms: u64,
    ) -> Option<RuleVersion> {
        let mut rules = self.rulesets.write().await;
        let rule = rules.iter_mut().find(|item| item.version == version)?;
        rule.status = status.to_owned();
        rule.canary_percent = canary_percent;
        rule.updated_at_ms = updated_at_ms;
        Some(rule.clone())
    }

    pub async fn replace_deploy(&self, deploy: RuleDeploy) {
        *self.deploy.write().await = deploy;
    }

    /// 为某个版本领取一个 dry-run 任务号；同一版本已有任务在跑时返回 `None`。
    pub async fn start_dry_run(&self, version: &str) -> Option<DryRunJob> {
        let mut jobs = self.dry_runs.lock().await;
        if jobs
            .iter()
            .any(|job| job.status == "running" && job.version == version)
        {
            return None;
        }
        let seq = self.dry_seq.fetch_add(1, Ordering::Relaxed);
        let job = DryRunJob {
            job_id: format!("dry-{}-{seq}", now_unix_ms()),
            version: version.to_owned(),
            status: "running".to_owned(),
            started_at_ms: now_unix_ms(),
            finished_at_ms: None,
            validation: None,
            error: None,
        };
        jobs.insert(0, job.clone());
        jobs.truncate(50);
        Some(job)
    }

    pub async fn finish_dry_run(
        &self,
        job_id: &str,
        validation: Option<Value>,
        error: Option<String>,
    ) {
        let mut jobs = self.dry_runs.lock().await;
        if let Some(job) = jobs.iter_mut().find(|job| job.job_id == job_id) {
            job.status = if error.is_some() { "failed" } else { "done" }.to_owned();
            job.finished_at_ms = Some(now_unix_ms());
            job.validation = validation;
            job.error = error;
        }
    }

    pub async fn dry_run_job(&self, job_id: &str) -> Option<DryRunJob> {
        self.dry_runs
            .lock()
            .await
            .iter()
            .find(|job| job.job_id == job_id)
            .cloned()
    }

    /// 建桌分流：灰度命中返回灰度版本，否则返回全量版本，都未配置则返回 `None`
    /// （调用方回落编译期内置经典规则集）。
    ///
    /// 分流键是进程内单调递增的建桌序号，房间创建一次只取一次，不在牌局中漂移。
    pub async fn pick_ruleset(&self) -> Option<ActiveRuleset> {
        let seq = self.room_seq.fetch_add(1, Ordering::Relaxed);
        let deploy = self.deploy.read().await.clone();
        let rules = self.rulesets.read().await;
        if let Some(version) = deploy.canary_version.as_deref() {
            if deploy.canary_percent > 0 && (seq % 100) < u64::from(deploy.canary_percent) {
                if let Some(rule) = rules.iter().find(|item| item.version == version) {
                    return Some(ActiveRuleset {
                        version: rule.version.clone(),
                        yaml: rule.source_yaml.clone(),
                    });
                }
            }
        }
        let version = deploy.full_version.as_deref()?;
        rules
            .iter()
            .find(|item| item.version == version)
            .map(|rule| ActiveRuleset {
                version: rule.version.clone(),
                yaml: rule.source_yaml.clone(),
            })
    }

    /// 启动时从 PG 恢复最近审计（DB 读失败时保持空表）。
    pub async fn restore_audits(&self, rows: Vec<AdminAudit>) {
        let mut audits = self.audits.lock().await;
        audits.clear();
        audits.extend(rows.into_iter().take(200));
    }

    pub async fn audits(&self, limit: usize) -> Vec<AdminAudit> {
        self.audits
            .lock()
            .await
            .iter()
            .take(limit.min(200))
            .cloned()
            .collect()
    }

    /// 未接 PG 时把邀请码写进内存副本（接了 PG 以表为准，内存也留一份给同进程读）。
    pub async fn push_invite_code(&self, row: crate::store::InviteCodeRow) {
        let mut list = self.invite_codes.lock().await;
        list.insert(0, row);
        list.truncate(500);
    }

    /// 邀请码列表；`status` 为 `None` 时不过滤。
    pub async fn invite_code_list(
        &self,
        status: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> Vec<crate::store::InviteCodeRow> {
        let list = self.invite_codes.lock().await;
        list.iter()
            .filter(|row| status.is_none_or(|s| row.status == s))
            .skip(offset)
            .take(limit)
            .cloned()
            .collect()
    }

    /// 内存模式的一码一用消费；接了 PG 时由 `store.redeem_invite_code` 负责。
    pub async fn take_invite_code(
        &self,
        code: &str,
        now_ms: u64,
        used_by: &str,
    ) -> crate::store::InviteRedeemOutcome {
        use crate::store::{InviteCodeRow, InviteRedeemOutcome};
        let mut list = self.invite_codes.lock().await;
        let Some(row) = list.iter_mut().find(|row| row.code == code) else {
            return InviteRedeemOutcome::Unknown;
        };
        if row.status != "active" {
            return InviteRedeemOutcome::Used {
                used_at_ms: row.used_at_ms,
            };
        }
        if row.expires_at_ms <= now_ms {
            return InviteRedeemOutcome::Expired {
                expires_at_ms: row.expires_at_ms,
            };
        }
        row.status = "used".to_owned();
        row.used_by = Some(used_by.to_owned());
        row.used_at_ms = Some(now_ms);
        let snapshot: InviteCodeRow = row.clone();
        InviteRedeemOutcome::Ok(snapshot)
    }

    /// 兑换失败时的回滚：把码退回 `active`（只允许退回自己刚占用的那一条）。
    pub async fn release_invite_code(&self, code: &str, used_by: &str) {
        let mut list = self.invite_codes.lock().await;
        if let Some(row) = list.iter_mut().find(|row| row.code == code) {
            if row.used_by.as_deref() == Some(used_by) && row.status == "used" {
                row.status = "active".to_owned();
                row.used_by = None;
                row.used_at_ms = None;
            }
        }
    }

    /// 启动时用 PG 里的账号覆盖内存镜像。
    pub fn restore_accounts(&self, rows: Vec<AdminAccount>) {
        match self.accounts.write() {
            Ok(mut guard) => *guard = rows,
            Err(poisoned) => *poisoned.into_inner() = rows,
        }
    }

    /// 后台账号列表（含已停用，供管理员核对）。
    pub fn accounts(&self) -> Vec<AdminAccount> {
        match self.accounts.read() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    pub fn find_account_by_id(&self, id: &str) -> Option<AdminAccount> {
        self.accounts().into_iter().find(|account| account.id == id)
    }

    pub fn find_account_by_phone_hash(&self, phone_hash: &str) -> Option<AdminAccount> {
        self.accounts()
            .into_iter()
            .find(|account| account.phone_hash == phone_hash)
    }

    pub fn add_account(&self, account: AdminAccount) {
        match self.accounts.write() {
            Ok(mut guard) => guard.push(account),
            Err(poisoned) => poisoned.into_inner().push(account),
        }
    }

    /// 按 id 覆盖内存镜像；返回是否找到。
    pub fn update_account(&self, account: AdminAccount) -> bool {
        let mut accounts = match self.accounts.write() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(slot) = accounts.iter_mut().find(|item| item.id == account.id) {
            *slot = account;
            true
        } else {
            false
        }
    }

    /// 除 `excluding` 外还有几个启用中的管理员；用于「不能删到没人」。
    pub fn active_admin_count_excluding(&self, excluding: Option<&str>) -> usize {
        self.accounts()
            .iter()
            .filter(|account| account.status == "active" && account.role == "admin")
            .filter(|account| Some(account.id.as_str()) != excluding)
            .count()
    }

    /// 记一条审计并放进内存；返回副本供 PG 持久化。
    pub async fn record_audit(
        &self,
        action: &str,
        target: &str,
        detail: Value,
        actor: &str,
    ) -> AdminAudit {
        let now = now_unix_ms();
        let seq = self.audit_seq.fetch_add(1, Ordering::Relaxed);
        let audit = AdminAudit {
            audit_id: format!("a-{now:x}-{seq:08x}"),
            action: action.to_owned(),
            target: target.to_owned(),
            actor: audit_actor(actor),
            detail,
            created_at_ms: now,
        };
        let mut audits = self.audits.lock().await;
        audits.insert(0, audit.clone());
        audits.truncate(200);
        audit
    }
}

/// 后台路由；由 `App::router` merge。
pub fn router() -> Router<std::sync::Arc<App>> {
    Router::new()
        .route("/api/admin/session", get(session))
        .route("/api/admin/overview", get(overview))
        .route("/api/admin/users", get(users))
        .route("/api/admin/users/{player_id}", patch(update_user))
        .route(
            "/api/admin/users/{player_id}/rating",
            post(adjust_user_rating),
        )
        .route("/api/admin/dead-letters", get(dead_letters))
        .route(
            "/api/admin/dead-letters/{settlement_id}/retry",
            post(retry_dead_letter),
        )
        .route("/api/admin/rooms", get(rooms))
        .route("/api/admin/games", get(games))
        .route("/api/admin/games/{game_id}", put(update_game))
        .route("/api/admin/matches", get(matches))
        .route("/api/admin/audits", get(audits))
        .route(
            "/api/admin/rulesets",
            get(list_rulesets).post(register_ruleset),
        )
        .route("/api/admin/rulesets/parse", post(parse_ruleset_source))
        .route("/api/admin/rulesets/{version}/dry-run", post(start_dry_run))
        .route("/api/admin/rulesets/dry-runs/{job_id}", get(get_dry_run))
        .route("/api/admin/rulesets/{version}/canary", post(canary_ruleset))
        .route(
            "/api/admin/rulesets/{version}/promote",
            post(promote_ruleset),
        )
        .route("/api/admin/rulesets/rollback", post(rollback_ruleset))
        .route(
            "/api/admin/invite-codes",
            get(list_invite_codes).post(create_invite_code),
        )
        .route("/api/admin/replays/{match_id}", get(export_replay))
        .route("/api/admin/reconciliation", get(reconciliation))
        .route("/api/admin/auth/login", post(admin_login))
        .route(
            "/api/admin/accounts",
            get(list_accounts).post(create_account),
        )
        .route(
            "/api/admin/accounts/{account_id}",
            patch(patch_admin_account).delete(delete_admin_account),
        )
}

/// 管理令牌校验：空令牌 = 后台关闭；缺失/不符统一 401。
///
/// 共享令牌等价于「管理员」角色，用于引导与本地联调；后台账号体系接通后，
/// 账号会话按自身角色走同一条 `require`。
fn admin_actor(app: &App, headers: &HeaderMap) -> Result<AdminActor, Box<Response>> {
    if app.cfg.admin_token.trim().is_empty() {
        return Err(Box::new(
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({"reason": "ADMIN_DISABLED"})),
            )
                .into_response(),
        ));
    }
    let provided = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| {
            v.strip_prefix("Bearer ")
                .or_else(|| v.strip_prefix("bearer "))
                .map(str::trim)
        })
        .filter(|v| !v.is_empty());
    let Some(provided) = provided else {
        return Err(Box::new(unauthorized("ADMIN_UNAUTHORIZED")));
    };
    if constant_eq(provided.as_bytes(), app.cfg.admin_token.trim().as_bytes()) {
        // 引导令牌：等价于管理员，供首台机器与本地联调使用。
        return Ok(AdminActor {
            name: actor_from_headers(headers),
            role: AdminRole::Admin,
            account_id: None,
        });
    }
    let Some(claims) = verify_admin_session(app, provided) else {
        return Err(Box::new(unauthorized("ADMIN_UNAUTHORIZED")));
    };
    let Some(account) = app.admin.find_account_by_id(&claims.sub) else {
        // 账号被删（或换了库）时，旧会话立即失效。
        return Err(Box::new(unauthorized("ADMIN_UNAUTHORIZED")));
    };
    if account.status != "active" {
        return Err(Box::new(unauthorized("ADMIN_ACCOUNT_DISABLED")));
    }
    let role = AdminRole::parse(&account.role)
        .ok_or_else(|| Box::new(unauthorized("ADMIN_ACCOUNT_DISABLED")))?;
    Ok(AdminActor {
        name: account.display_name,
        role,
        account_id: Some(account.id),
    })
}

/// 按权限点校验；越权统一 403 `ADMIN_FORBIDDEN`（不泄露端点是否存在）。
fn require(app: &App, headers: &HeaderMap, perm: AdminPerm) -> Result<AdminActor, Box<Response>> {
    let actor = admin_actor(app, headers)?;
    if !actor.role.allows(perm) {
        return Err(Box::new(
            (
                StatusCode::FORBIDDEN,
                Json(json!({"reason": "ADMIN_FORBIDDEN"})),
            )
                .into_response(),
        ));
    }
    Ok(actor)
}

fn unauthorized(reason: &str) -> Response {
    (StatusCode::UNAUTHORIZED, Json(json!({"reason": reason}))).into_response()
}

fn bad_request(reason: &str) -> Response {
    (StatusCode::BAD_REQUEST, Json(json!({"reason": reason}))).into_response()
}

fn not_found(reason: &str) -> Response {
    (StatusCode::NOT_FOUND, Json(json!({"reason": reason}))).into_response()
}

fn storage_unavailable() -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({"reason": "STORAGE_UNAVAILABLE"})),
    )
        .into_response()
}

async fn session(State(app): State<std::sync::Arc<App>>, headers: HeaderMap) -> Response {
    let actor = match require(&app, &headers, AdminPerm::View) {
        Ok(actor) => actor,
        Err(resp) => return *resp,
    };
    Json(json!({
        "ok": true,
        "gameId": DEFAULT_GAME_ID,
        "rulesetVersion": active_ruleset_version(&app).await,
        "serverTimeMs": now_unix_ms(),
        "actor": actor.name,
        "role": actor.role.as_str(),
        "accountId": actor.account_id,
    }))
    .into_response()
}

async fn overview(State(app): State<std::sync::Arc<App>>, headers: HeaderMap) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::View) {
        return *resp;
    }
    let now = now_unix_ms();
    let since = now.saturating_sub(24 * 60 * 60 * 1_000);
    let stats = match app.store().filter(|store| store.pg_enabled()) {
        Some(store) => match store.admin_stats(since).await {
            Ok(stats) => stats,
            Err(err) => {
                eprintln!("[admin] 概览统计失败：{err}");
                memory_stats(&app, since).await
            }
        },
        None => memory_stats(&app, since).await,
    };
    let setting = app.admin.setting().await;
    let rooms = app.rooms.read().await.len();
    Json(json!({
        "generatedAtMs": now,
        "users": {
            "total": stats.users_total,
            "active": stats.users_active,
            "disabled": stats.users_disabled,
            "recent24h": stats.users_recent,
        },
        "matches": {
            "total": stats.matches_total,
            "recent24h": stats.matches_recent,
            "rounds": stats.rounds_total,
            "activeRooms": rooms,
        },
        "game": {
            "gameId": setting.game_id,
            "displayName": setting.display_name,
            "enabled": setting.enabled,
            "modes": setting.modes,
            "nextDealMs": setting.next_deal_ms,
        },
        "storage": {
            "postgres": app.store().is_some_and(|store| store.pg_enabled()),
            "redis": app.store().is_some_and(|store| store.redis_enabled()),
        },
        "uptimeMs": app.started_at.elapsed().as_millis() as u64,
    }))
    .into_response()
}

/// 房间巡检：只读当前在册房间，按建房时间倒序；不含手牌与任何令牌。
async fn rooms(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Query(query): Query<PageQuery>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::View) {
        return *resp;
    }
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(20).clamp(1, 100);
    let mut handles = app.room_handles().await;
    handles.sort_by_key(|room| std::cmp::Reverse(room.created_at_ms()));
    let total = handles.len();
    let offset = ((page - 1) as usize).saturating_mul(page_size as usize);
    let selected = handles
        .into_iter()
        .skip(offset)
        .take(page_size as usize)
        .collect::<Vec<_>>();
    let mut items = Vec::with_capacity(selected.len());
    for handle in selected {
        let seats = handle.seat_directory().await;
        let online = handle.connected_seats().await;
        let meta = handle.snapshot_meta().await;
        let started = handle.started();
        let seated = seats.iter().filter(|(_, owner)| owner.is_some()).count();
        let item = json!({
            "matchId": handle.match_id(),
            "gameId": DEFAULT_GAME_ID,
            "mode": handle.mode().await,
            "phase": meta.as_ref().map(|m| m.3),
            "phaseLabel": if !started {
                "waiting"
            } else {
                meta.as_ref().map(|m| phase_label(m.3)).unwrap_or("unknown")
            },
            "roundNo": meta.as_ref().map(|m| m.1),
            "roomSeq": meta.as_ref().map(|m| m.0),
            "stateHash": meta.as_ref().map(|m| hex32(&m.2)),
            "seatsCount": crate::host::SEATS,
            "seated": seated,
            "online": online.len(),
            "closed": handle.closed(),
            "createdAtMs": handle.created_at_ms(),
            "uptimeMs": handle.now_ms(),
            "seats": seats.iter().map(|(seat, owner)| json!({
                "seat": seat,
                "playerId": owner,
                "online": online.contains(seat),
            })).collect::<Vec<_>>(),
        });
        items.push(item);
    }
    Json(json!({
        "items": items,
        "total": total,
        "page": page,
        "pageSize": page_size,
    }))
    .into_response()
}

fn phase_label(phase: u16) -> &'static str {
    match phase {
        0 => "deal",
        1 => "tribute",
        2 => "play",
        3 => "settle",
        _ => "unknown",
    }
}

fn hex32(bytes: &[u8; 32]) -> String {
    let mut out = String::with_capacity(64);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// 审计操作者：单令牌后台没有账号体系，允许运维在请求头 `X-Admin-Actor`
/// 里自报一个 1–32 字符的标识（中文名也可以）；缺省记 `admin`。
fn audit_actor(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 32 || trimmed.chars().any(|c| c.is_control())
    {
        return "admin".to_owned();
    }
    trimmed.to_owned()
}

fn actor_from_headers(headers: &HeaderMap) -> String {
    headers
        .get("x-admin-actor")
        .and_then(|value| std::str::from_utf8(value.as_bytes()).ok())
        .map(audit_actor)
        .unwrap_or_else(|| "admin".to_owned())
}

async fn memory_stats(app: &App, since: u64) -> AdminStats {
    let profiles = app.auth.profiles_snapshot();
    let users_total = profiles.len() as i64;
    let users_active = profiles.iter().filter(|p| p.status == "active").count() as i64;
    let users_recent = profiles.iter().filter(|p| p.created_at_ms >= since).count() as i64;
    AdminStats {
        users_total,
        users_active,
        users_disabled: users_total - users_active,
        users_recent,
        ..AdminStats::default()
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UsersQuery {
    #[serde(default)]
    keyword: String,
    #[serde(default)]
    status: String,
    page: Option<u32>,
    page_size: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UserView {
    player_id: String,
    nickname: String,
    phone_tail4: String,
    status: String,
    created_at_ms: u64,
}

impl From<&Profile> for UserView {
    fn from(profile: &Profile) -> Self {
        Self {
            player_id: profile.player_id.clone(),
            nickname: profile.nickname.clone(),
            phone_tail4: profile.phone_tail4.clone(),
            status: profile.status.clone(),
            created_at_ms: profile.created_at_ms,
        }
    }
}

async fn users(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Query(query): Query<UsersQuery>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::View) {
        return *resp;
    }
    let keyword = query.keyword.trim().to_lowercase();
    let status = query.status.trim().to_owned();
    if !matches!(status.as_str(), "" | "active" | "disabled") {
        return bad_request("USER_STATUS_INVALID");
    }
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(20).clamp(1, 50);
    let offset = u64::from((page - 1) * page_size);

    let (profiles, total) = match app.store().filter(|store| store.pg_enabled()) {
        Some(store) => match store
            .admin_list_users(&keyword, &status, i64::from(page_size), offset as i64)
            .await
        {
            Ok(pair) => pair,
            Err(err) => {
                eprintln!("[admin] 用户列表查询失败：{err}");
                return storage_unavailable();
            }
        },
        None => {
            let mut profiles = app.auth.profiles_snapshot();
            profiles.retain(|profile| {
                (status.is_empty() || profile.status == status)
                    && (keyword.is_empty()
                        || profile.player_id.to_lowercase().contains(&keyword)
                        || profile.nickname.to_lowercase().contains(&keyword)
                        || profile.phone_tail4.contains(&keyword))
            });
            profiles.sort_by_key(|profile| std::cmp::Reverse(profile.created_at_ms));
            let total = profiles.len();
            let page_rows = profiles
                .into_iter()
                .skip(offset as usize)
                .take(page_size as usize)
                .collect::<Vec<_>>();
            (page_rows, total as i64)
        }
    };

    let items: Vec<UserView> = profiles.iter().map(UserView::from).collect();
    Json(json!({
        "items": items,
        "total": total,
        "page": page,
        "pageSize": page_size,
    }))
    .into_response()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UserPatch {
    /// 省略表示只踢下线，不改启停状态。
    status: Option<String>,
    #[serde(default)]
    kick: bool,
    #[serde(default)]
    reason: String,
}

async fn update_user(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Path(player_id): Path<String>,
    Json(body): Json<UserPatch>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::ModeratePlayer) {
        return *resp;
    }
    if let Some(status) = body.status.as_deref() {
        if !matches!(status, "active" | "disabled") {
            return bad_request("USER_STATUS_INVALID");
        }
    }
    if body.status.is_none() && !body.kick {
        return bad_request("USER_PATCH_EMPTY");
    }
    let reason = body.reason.trim();
    if reason.chars().count() > 120 {
        return bad_request("USER_REASON_TOO_LONG");
    }
    let before = match app.store().filter(|store| store.pg_enabled()) {
        Some(store) => match store.find_profile_by_player_id(&player_id).await {
            Ok(Some(profile)) => profile,
            Ok(None) => return not_found("USER_NOT_FOUND"),
            Err(err) => {
                eprintln!("[admin] 读取用户失败：{err}");
                return storage_unavailable();
            }
        },
        None => match app.auth.profile(&player_id) {
            Some(profile) => profile,
            None => return not_found("USER_NOT_FOUND"),
        },
    };

    let from_status = before.status.clone();
    let target_status = body.status.clone().unwrap_or_else(|| from_status.clone());
    let status_changed = target_status != from_status;

    if status_changed {
        if let Some(store) = app.store().filter(|store| store.pg_enabled()) {
            match store
                .update_profile_status(&player_id, &target_status)
                .await
            {
                Ok(true) => {}
                Ok(false) => return not_found("USER_NOT_FOUND"),
                Err(err) => {
                    eprintln!("[admin] 更新用户状态失败：{err}");
                    return storage_unavailable();
                }
            }
        }
        if !app.auth.set_profile_status(&player_id, &target_status) {
            // PG 里有、内存缓存没有：补一条档案，避免管理端看到的状态与实际不一致。
            let mut profile = before.clone();
            profile.status = target_status.clone();
            app.auth.remember_profile(profile);
        }
    }

    let should_kick = body.kick || target_status == "disabled";
    if !status_changed && !should_kick {
        return bad_request("USER_PATCH_NOOP");
    }
    if should_kick {
        app.kick_player(&player_id).await;
    }

    let mut after = before;
    after.status = target_status;
    let actor = actor_from_headers(&headers);
    let audit = if status_changed {
        app.admin
            .record_audit(
                "user.status",
                &player_id,
                json!({
                    "from": from_status,
                    "to": after.status,
                    "kicked": should_kick,
                    "reason": reason,
                }),
                &actor,
            )
            .await
    } else {
        app.admin
            .record_audit(
                "user.kick",
                &player_id,
                json!({"reason": reason, "status": after.status}),
                &actor,
            )
            .await
    };
    persist_audit(&app, &audit).await;
    Json(json!({
        "ok": true,
        "user": UserView::from(&after),
        "kicked": should_kick,
        "kickEpoch": if should_kick { Some(app.kick_seq.load(Ordering::Relaxed)) } else { None },
    }))
    .into_response()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AdjustRatingRequest {
    delta: i32,
    #[serde(default)]
    game_id: Option<String>,
    reason: String,
}

/// 人工改分：只调 rating，不补场次；必须带理由，便于审计回溯。
async fn adjust_user_rating(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Path(player_id): Path<String>,
    Json(body): Json<AdjustRatingRequest>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::ModeratePlayer) {
        return *resp;
    }
    if body.delta == 0 || body.delta.unsigned_abs() > 1000 {
        return bad_request("USER_RATING_DELTA_INVALID");
    }
    let reason = body.reason.trim();
    if !(2..=120).contains(&reason.chars().count()) {
        return bad_request("USER_REASON_INVALID");
    }
    let game_id = body
        .game_id
        .as_deref()
        .unwrap_or(DEFAULT_GAME_ID)
        .trim()
        .to_owned();
    if game_id.is_empty()
        || game_id.len() > 32
        || !game_id
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-'))
    {
        return bad_request("GAME_ID_INVALID");
    }
    let Some(store) = app.store().filter(|store| store.pg_enabled()) else {
        return storage_unavailable();
    };
    match store.find_profile_by_player_id(&player_id).await {
        Ok(Some(_)) => {}
        Ok(None) => return not_found("USER_NOT_FOUND"),
        Err(err) => {
            eprintln!("[admin] 改分前读取用户失败：{err}");
            return storage_unavailable();
        }
    }
    let outcome = match store
        .adjust_player_rating(&player_id, &game_id, body.delta, now_unix_ms())
        .await
    {
        Ok(Some(outcome)) => outcome,
        Ok(None) => return storage_unavailable(),
        Err(err) => {
            eprintln!("[admin] 人工改分失败：{err}");
            return storage_unavailable();
        }
    };
    let (before, after) = outcome;
    let audit = app
        .admin
        .record_audit(
            "user.rating",
            &player_id,
            json!({
                "gameId": game_id,
                "delta": body.delta,
                "before": before,
                "after": after,
                "reason": reason,
            }),
            &actor_from_headers(&headers),
        )
        .await;
    persist_audit(&app, &audit).await;
    Json(json!({
        "ok": true,
        "playerId": player_id,
        "gameId": game_id,
        "previousRating": before,
        "rating": after,
        "delta": body.delta,
    }))
    .into_response()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeadLetterQuery {
    #[serde(default)]
    include_resolved: bool,
    page: Option<u32>,
    page_size: Option<u32>,
}

async fn dead_letters(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Query(query): Query<DeadLetterQuery>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::View) {
        return *resp;
    }
    let Some(store) = app.store().filter(|store| store.pg_enabled()) else {
        return storage_unavailable();
    };
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(20).clamp(1, 100);
    let offset = i64::from(page - 1) * i64::from(page_size);
    match store
        .admin_list_dead_letters(query.include_resolved, i64::from(page_size), offset)
        .await
    {
        Ok((items, total)) => Json(json!({
            "items": items.into_iter().map(|row| json!({
                "settlementId": row.settlement_id,
                "matchId": row.match_id,
                "roundNo": row.round_no,
                "retries": row.retries,
                "failedAtMs": row.failed_at_ms,
                "resolvedAtMs": row.resolved_at_ms,
                "payload": row.payload,
            })).collect::<Vec<_>>(),
            "total": total,
            "page": page,
            "pageSize": page_size,
        }))
        .into_response(),
        Err(err) => {
            eprintln!("[admin] 读取结算死信失败：{err}");
            storage_unavailable()
        }
    }
}

async fn reconciliation(State(app): State<std::sync::Arc<App>>, headers: HeaderMap) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::View) {
        return *resp;
    }
    let Some(store) = app.store().filter(|store| store.pg_enabled()) else {
        return storage_unavailable();
    };
    match store.reconciliation_report().await {
        Ok(report) => Json(report).into_response(),
        Err(err) => {
            eprintln!("[admin] 对账报表查询失败：{err}");
            storage_unavailable()
        }
    }
}

async fn retry_dead_letter(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Path(settlement_id): Path<String>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::ModeratePlayer) {
        return *resp;
    }
    let Some(store) = app.store().filter(|store| store.pg_enabled()) else {
        return storage_unavailable();
    };
    let now = now_unix_ms();
    match store.retry_dead_letter(&settlement_id, now).await {
        Ok(DeadLetterRetryOutcome::Retried { round_no }) => {
            let audit = app
                .admin
                .record_audit(
                    "dead_letter.retry",
                    &settlement_id,
                    json!({"roundNo": round_no, "resolvedAtMs": now}),
                    &actor_from_headers(&headers),
                )
                .await;
            persist_audit(&app, &audit).await;
            Json(json!({
                "ok": true,
                "settlementId": settlement_id,
                "roundNo": round_no,
                "resolvedAtMs": now,
            }))
            .into_response()
        }
        Ok(DeadLetterRetryOutcome::AlreadyResolved) => (
            StatusCode::CONFLICT,
            Json(json!({"reason": "DEAD_LETTER_ALREADY_RESOLVED"})),
        )
            .into_response(),
        Ok(DeadLetterRetryOutcome::NotFound) => not_found("DEAD_LETTER_NOT_FOUND"),
        Err(err) => {
            eprintln!("[admin] 死信重试失败 {settlement_id}：{err}");
            let audit = app
                .admin
                .record_audit(
                    "dead_letter.retry_failed",
                    &settlement_id,
                    json!({"error": err.to_string()}),
                    &actor_from_headers(&headers),
                )
                .await;
            persist_audit(&app, &audit).await;
            (
                StatusCode::CONFLICT,
                Json(json!({"reason": "DEAD_LETTER_RETRY_FAILED"})),
            )
                .into_response()
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct InviteCreateBody {
    /// 备注（给运营自己看，不进审计以外的任何判定），0–40 字。
    #[serde(default)]
    note: String,
}

/// 生成 8 位大写字母数字码；32 字符表与 256 整除，取模无偏。
fn generate_invite_code() -> String {
    use rand::RngCore;
    let mut bytes = [0u8; 8];
    rand::rng().fill_bytes(&mut bytes);
    bytes
        .iter()
        .map(|b| INVITE_ALPHABET[usize::from(*b) % INVITE_ALPHABET.len()] as char)
        .collect()
}

/// 发一个码：管理员专属，一码一用，7 天有效（§6.7）。
async fn create_invite_code(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Json(body): Json<InviteCreateBody>,
) -> Response {
    use crate::store::InviteCodeRow;
    let actor = match require(&app, &headers, AdminPerm::IssueInvite) {
        Ok(actor) => actor,
        Err(resp) => return *resp,
    };
    let note = body.note.trim();
    if note.chars().count() > 40 {
        return bad_request("INVITE_NOTE_TOO_LONG");
    }
    let now = now_unix_ms();
    let expires_at_ms = now + INVITE_CODE_TTL_MS;
    let store = app.store().filter(|store| store.pg_enabled());
    let mut created: Option<InviteCodeRow> = None;
    for _ in 0..8 {
        let row = InviteCodeRow {
            code: generate_invite_code(),
            created_by: actor.name.clone(),
            created_at_ms: now,
            used_by: None,
            used_at_ms: None,
            expires_at_ms,
            status: "active".to_owned(),
        };
        let in_memory = app
            .admin
            .invite_code_list(Some("active"), 500, 0)
            .await
            .iter()
            .any(|item| item.code == row.code);
        if in_memory {
            continue;
        }
        match store {
            Some(store) => match store.insert_invite_code(&row).await {
                Ok(()) => {
                    created = Some(row);
                    break;
                }
                Err(err) => {
                    // 唯一键撞车就换一个码；其余错误直接报存储不可用。
                    if err.to_string().contains("duplicate key") {
                        continue;
                    }
                    eprintln!("[admin] 邀请码落库失败：{err}");
                    return storage_unavailable();
                }
            },
            None => {
                created = Some(row);
                break;
            }
        }
    }
    let Some(row) = created else {
        return storage_unavailable();
    };
    app.admin.push_invite_code(row.clone()).await;
    let audit = app
        .admin
        .record_audit(
            "invite.create",
            &row.code,
            json!({"expiresAtMs": row.expires_at_ms, "note": note}),
            &actor.name,
        )
        .await;
    persist_audit(&app, &audit).await;
    Json(json!({
        "ok": true,
        "code": row.code,
        "createdAtMs": row.created_at_ms,
        "expiresAtMs": row.expires_at_ms,
        "createdBy": row.created_by,
    }))
    .into_response()
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct InviteListQuery {
    status: Option<String>,
    page: Option<u32>,
    page_size: Option<u32>,
}

/// 已发码列表；只作核对，不做批次管理。
async fn list_invite_codes(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Query(query): Query<InviteListQuery>,
) -> Response {
    use crate::store::InviteCodeRow;
    let actor = match require(&app, &headers, AdminPerm::IssueInvite) {
        Ok(actor) => actor,
        Err(resp) => return *resp,
    };
    let _ = actor;
    let status = match query.status.as_deref() {
        None | Some("") | Some("all") => None,
        Some("active") | Some("used") | Some("revoked") => query.status.as_deref(),
        Some(_) => return bad_request("INVITE_STATUS_INVALID"),
    };
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(20).clamp(1, 100);
    let offset = usize::try_from((page - 1).saturating_mul(page_size)).unwrap_or(0);
    let limit = usize::try_from(page_size).unwrap_or(20);
    let (items, total): (Vec<InviteCodeRow>, u64) =
        match app.store().filter(|store| store.pg_enabled()) {
            Some(store) => match store
                .list_invite_codes(status, limit as i64, offset as i64)
                .await
            {
                Ok((rows, total)) => (rows, total.max(0) as u64),
                Err(err) => {
                    eprintln!("[admin] 邀请码列表查询失败：{err}");
                    return storage_unavailable();
                }
            },
            None => {
                let all = app.admin.invite_code_list(status, 500, 0).await;
                let total = all.len() as u64;
                let items = all.into_iter().skip(offset).take(limit).collect();
                (items, total)
            }
        };
    Json(json!({
        "items": items,
        "total": total,
        "page": page,
        "pageSize": page_size,
    }))
    .into_response()
}

/// 后台导出回放包（§7.1 一键导出 / §8.3 仅管理员与研发可导）。
///
/// 与玩家侧 `GET /api/replays/{matchId}` 的区别：不要求是这桌的玩家，
/// 但要过后台权限与审计；包本身仍是同一份脱敏回放包。
async fn export_replay(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Path(match_id): Path<String>,
) -> Response {
    use axum::response::IntoResponse as _;
    let actor = match require(&app, &headers, AdminPerm::ExportReplay) {
        Ok(actor) => actor,
        Err(resp) => return *resp,
    };
    let Some(room) = app.room(&match_id).await else {
        return not_found("REPLAY_NOT_FOUND");
    };
    match room.export_replay().await {
        Ok(pkg) => {
            crate::metrics::Metrics::inc(&crate::metrics::global().replay_export_total);
            if !pkg.verified {
                eprintln!("[admin] {match_id} 重放末态与权威不一致，包仍导出待排查");
            }
            let audit = app
                .admin
                .record_audit(
                    "replay.export",
                    &match_id,
                    json!({
                        "verified": pkg.verified,
                        "steps": pkg.steps,
                        "finalHash": pkg.final_hash,
                        "bytes": pkg.bytes.len(),
                    }),
                    &actor.name,
                )
                .await;
            persist_audit(&app, &audit).await;
            let mut response = axum::body::Bytes::from(pkg.bytes).into_response();
            let resp_headers = response.headers_mut();
            resp_headers.insert(
                axum::http::header::CONTENT_TYPE,
                axum::http::HeaderValue::from_static("application/zip"),
            );
            if let Ok(value) = axum::http::HeaderValue::from_str(&format!(
                "attachment; filename=\"{}-replay.zip\"",
                match_id.replace(['"', '\\'], "")
            )) {
                resp_headers.insert(axum::http::header::CONTENT_DISPOSITION, value);
            }
            response
        }
        Err(crate::ReplayExportError::NotFinished) => (
            StatusCode::CONFLICT,
            Json(json!({"reason": "REPLAY_NOT_FINISHED"})),
        )
            .into_response(),
        Err(crate::ReplayExportError::Build(err)) => {
            eprintln!("[admin] {match_id} 回放导出失败：{err}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"reason": "REPLAY_FAILED"})),
            )
                .into_response()
        }
    }
}

#[cfg(test)]
mod totp_tests {
    use super::*;

    /// RFC 6238 附录 B 的 SHA-1 向量：T=59s 的 8 位结果 94287082，截 6 位为 287082。
    /// 这条用例保证我们算出的码和手机验证器 App 一致，而不是「自己跟自己一致」。
    #[test]
    fn matches_rfc6238_reference_vector() {
        let key = b"12345678901234567890";
        let secret = base32_encode(key);
        let code = totp_at(key, 59 / TOTP_STEP_SECS).expect("TOTP");
        assert_eq!(code, "287082");
        assert!(verify_totp(&secret, &code, 59_000));
        assert!(!verify_totp(&secret, "000000", 59_000));
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AdminLoginBody {
    phone: String,
    /// 6 位 TOTP 动态码。
    code: String,
}

/// `POST /api/admin/auth/login`：手机号 + 动态码换 8 小时后台会话。
///
/// 账号不存在与动态码错误统一回 `ADMIN_LOGIN_FAILED`，避免枚举管理员手机号。
async fn admin_login(
    State(app): State<std::sync::Arc<App>>,
    Json(body): Json<AdminLoginBody>,
) -> Response {
    let now = now_unix_ms();
    let Some(phone) = crate::auth::normalize_phone(&body.phone) else {
        return unauthorized("ADMIN_LOGIN_FAILED");
    };
    let Some(phone_hash) = app.auth.phone_hash(&phone) else {
        return unauthorized("ADMIN_LOGIN_FAILED");
    };
    let Some(mut account) = app.admin.find_account_by_phone_hash(&phone_hash) else {
        return unauthorized("ADMIN_LOGIN_FAILED");
    };
    if account.status != "active" {
        return unauthorized("ADMIN_ACCOUNT_DISABLED");
    }
    if !verify_totp(&account.totp_secret, &body.code, now) {
        return unauthorized("ADMIN_TOTP_INVALID");
    }

    account.last_login_at_ms = Some(now);
    let _ = app.admin.update_account(account.clone());
    if let Some(store) = app.store().filter(|store| store.pg_enabled()) {
        if let Err(err) = store.update_admin_account(&account).await {
            eprintln!("[admin] 记录登录时间失败：{err}");
        }
    }
    let (token, expires_at_ms) = issue_admin_session(&app, &account, now);
    let role = AdminRole::parse(&account.role).unwrap_or(AdminRole::Readonly);
    let audit = app
        .admin
        .record_audit(
            "account.login",
            &account.id,
            json!({"phoneTail4": account.phone_tail4, "role": role.as_str()}),
            &account.display_name,
        )
        .await;
    persist_audit(&app, &audit).await;
    Json(json!({
        "token": token,
        "expiresAtMs": expires_at_ms,
        "role": role.as_str(),
        "displayName": account.display_name,
        "phoneTail4": account.phone_tail4,
    }))
    .into_response()
}

/// 账号对外视图：绝不带 `totpSecret`，只给尾 4 位。
fn account_view(account: &AdminAccount) -> Value {
    json!({
        "id": account.id,
        "phoneTail4": account.phone_tail4,
        "displayName": account.display_name,
        "role": account.role,
        "status": account.status,
        "createdBy": account.created_by,
        "createdAtMs": account.created_at_ms,
        "lastLoginAtMs": account.last_login_at_ms,
    })
}

fn validate_display_name(raw: &str) -> Option<String> {
    let name = raw.trim();
    if name.is_empty() || name.chars().count() > 24 {
        return None;
    }
    Some(name.to_owned())
}

async fn list_accounts(State(app): State<std::sync::Arc<App>>, headers: HeaderMap) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::View) {
        return *resp;
    }
    let items: Vec<Value> = app.admin.accounts().iter().map(account_view).collect();
    Json(json!({"items": items})).into_response()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AdminAccountCreateBody {
    phone: String,
    display_name: String,
    role: String,
}

fn random_hex(bytes: usize) -> String {
    use rand::RngCore;
    let mut buf = vec![0u8; bytes];
    rand::rng().fill_bytes(&mut buf);
    buf.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// `POST /api/admin/accounts`：管理员建号，返回一次性的 TOTP secret。
async fn create_account(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Json(body): Json<AdminAccountCreateBody>,
) -> Response {
    let actor = match require(&app, &headers, AdminPerm::ManageAccounts) {
        Ok(actor) => actor,
        Err(resp) => return *resp,
    };
    let Some(phone) = crate::auth::normalize_phone(&body.phone) else {
        return bad_request("PHONE_INVALID");
    };
    let Some(phone_hash) = app.auth.phone_hash(&phone) else {
        return bad_request("PHONE_INVALID");
    };
    let phone_tail4: String = phone.chars().skip(phone.chars().count() - 4).collect();
    let Some(display_name) = validate_display_name(&body.display_name) else {
        return bad_request("ACCOUNT_NAME_INVALID");
    };
    let Some(role) = AdminRole::parse(&body.role) else {
        return bad_request("ACCOUNT_ROLE_INVALID");
    };
    if app.admin.find_account_by_phone_hash(&phone_hash).is_some() {
        return (
            StatusCode::CONFLICT,
            Json(json!({"reason": "ACCOUNT_PHONE_EXISTS"})),
        )
            .into_response();
    }

    let now = now_unix_ms();
    let secret = generate_totp_secret();
    let account = AdminAccount {
        id: format!("acc_{}", random_hex(8)),
        phone_hash,
        phone_tail4: phone_tail4.clone(),
        display_name: display_name.clone(),
        role: role.as_str().to_owned(),
        totp_secret: secret.clone(),
        status: "active".to_owned(),
        created_by: actor.name.clone(),
        created_at_ms: now,
        last_login_at_ms: None,
    };
    if let Some(store) = app.store().filter(|store| store.pg_enabled()) {
        if let Err(err) = store.insert_admin_account(&account).await {
            eprintln!("[admin] 后台账号落库失败：{err}");
            // 唯一索引撞车也走这里：并发建同一手机号时，后者失败是正确结果。
            if err.to_string().contains("duplicate key") {
                return (
                    StatusCode::CONFLICT,
                    Json(json!({"reason": "ACCOUNT_PHONE_EXISTS"})),
                )
                    .into_response();
            }
            return storage_unavailable();
        }
    }
    app.admin.add_account(account.clone());
    let audit = app
        .admin
        .record_audit(
            "account.create",
            &account.id,
            json!({
                "phoneTail4": phone_tail4,
                "role": role.as_str(),
                "displayName": display_name,
            }),
            &actor.name,
        )
        .await;
    persist_audit(&app, &audit).await;
    Json(json!({
        "ok": true,
        "account": account_view(&account),
        "totpSecret": secret,
        "otpauthUrl": format!(
            "otpauth://totp/gf-admin:{phone_tail4}?secret={secret}&issuer=gf-admin&period=30&digits=6"
        ),
    }))
    .into_response()
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct AdminAccountPatchBody {
    role: Option<String>,
    status: Option<String>,
    display_name: Option<String>,
    #[serde(default)]
    reset_totp: bool,
}

/// `PATCH /api/admin/accounts/{id}`：改角色 / 停启用 / 改名 / 重置动态码。
async fn patch_admin_account(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Path(account_id): Path<String>,
    Json(body): Json<AdminAccountPatchBody>,
) -> Response {
    let actor = match require(&app, &headers, AdminPerm::ManageAccounts) {
        Ok(actor) => actor,
        Err(resp) => return *resp,
    };
    let Some(mut account) = app.admin.find_account_by_id(&account_id) else {
        return not_found("ACCOUNT_NOT_FOUND");
    };

    let mut new_role: Option<AdminRole> = None;
    if let Some(raw) = body.role.as_deref() {
        let Some(role) = AdminRole::parse(raw) else {
            return bad_request("ACCOUNT_ROLE_INVALID");
        };
        new_role = Some(role);
    }
    let mut new_status: Option<String> = None;
    if let Some(raw) = body.status.as_deref() {
        match raw.trim().to_ascii_lowercase().as_str() {
            "active" | "disabled" => new_status = Some(raw.trim().to_ascii_lowercase()),
            _ => return bad_request("ACCOUNT_STATUS_INVALID"),
        }
    }
    let new_name = match body.display_name.as_deref() {
        Some(raw) => match validate_display_name(raw) {
            Some(name) => Some(name),
            None => return bad_request("ACCOUNT_NAME_INVALID"),
        },
        None => None,
    };

    // 不能把最后一个启用中的管理员降级或停用，否则后台再也进不去。
    let losing_admin = (new_role.is_some_and(|role| role != AdminRole::Admin)
        || new_status.as_deref() == Some("disabled"))
        && account.role == "admin"
        && account.status == "active";
    if losing_admin && app.admin.active_admin_count_excluding(Some(&account.id)) == 0 {
        return (
            StatusCode::CONFLICT,
            Json(json!({"reason": "LAST_ADMIN_PROTECTED"})),
        )
            .into_response();
    }

    if let Some(role) = new_role {
        account.role = role.as_str().to_owned();
    }
    if let Some(status) = new_status {
        account.status = status;
    }
    if let Some(name) = new_name {
        account.display_name = name;
    }
    if body.reset_totp {
        account.totp_secret = generate_totp_secret();
    }

    let _ = app.admin.update_account(account.clone());
    if let Some(store) = app.store().filter(|store| store.pg_enabled()) {
        if let Err(err) = store.update_admin_account(&account).await {
            eprintln!("[admin] 后台账号更新落库失败：{err}");
            return storage_unavailable();
        }
    }
    let audit = app
        .admin
        .record_audit(
            "account.update",
            &account.id,
            json!({
                "role": account.role,
                "status": account.status,
                "resetTotp": body.reset_totp,
            }),
            &actor.name,
        )
        .await;
    persist_audit(&app, &audit).await;
    let mut response = json!({"ok": true, "account": account_view(&account)});
    if body.reset_totp {
        response["totpSecret"] = json!(account.totp_secret);
        response["otpauthUrl"] = json!(format!(
            "otpauth://totp/gf-admin:{}?secret={}&issuer=gf-admin&period=30&digits=6",
            account.phone_tail4, account.totp_secret
        ));
    }
    Json(response).into_response()
}

/// `DELETE /api/admin/accounts/{id}`：软删（停用），保留行供审计追溯。
async fn delete_admin_account(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Path(account_id): Path<String>,
) -> Response {
    let actor = match require(&app, &headers, AdminPerm::ManageAccounts) {
        Ok(actor) => actor,
        Err(resp) => return *resp,
    };
    let Some(mut account) = app.admin.find_account_by_id(&account_id) else {
        return not_found("ACCOUNT_NOT_FOUND");
    };
    if account.role == "admin"
        && account.status == "active"
        && app.admin.active_admin_count_excluding(Some(&account.id)) == 0
    {
        return (
            StatusCode::CONFLICT,
            Json(json!({"reason": "LAST_ADMIN_PROTECTED"})),
        )
            .into_response();
    }
    account.status = "disabled".to_owned();
    let _ = app.admin.update_account(account.clone());
    if let Some(store) = app.store().filter(|store| store.pg_enabled()) {
        if let Err(err) = store.update_admin_account(&account).await {
            eprintln!("[admin] 后台账号停用落库失败：{err}");
            return storage_unavailable();
        }
    }
    let audit = app
        .admin
        .record_audit(
            "account.disable",
            &account.id,
            json!({"phoneTail4": account.phone_tail4}),
            &actor.name,
        )
        .await;
    persist_audit(&app, &audit).await;
    Json(json!({"ok": true, "account": account_view(&account)})).into_response()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GamesQuery {
    #[serde(default)]
    keyword: String,
}

async fn games(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Query(query): Query<GamesQuery>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::View) {
        return *resp;
    }
    let setting = app.admin.setting().await;
    let keyword = query.keyword.trim();
    if !keyword.is_empty()
        && !setting.game_id.contains(keyword)
        && !setting.display_name.contains(keyword)
    {
        return Json(json!({"items": []})).into_response();
    }
    Json(json!({"items": [game_view(&setting, &active_ruleset_version(&app).await)]}))
        .into_response()
}

fn game_view(setting: &GameSetting, ruleset_version: &str) -> Value {
    json!({
        "gameId": setting.game_id,
        "displayName": setting.display_name,
        "enabled": setting.enabled,
        "modes": setting.modes,
        "nextDealMs": setting.next_deal_ms,
        "rulesetVersion": ruleset_version,
        "seats": crate::host::SEATS,
        "updatedAtMs": setting.updated_at_ms,
    })
}

pub(crate) async fn active_ruleset_version(app: &App) -> String {
    app.admin
        .deploy()
        .await
        .full_version
        .unwrap_or_else(|| gf_table_runtime::DEFAULT_RULESET_VERSION.to_owned())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GamePatch {
    display_name: String,
    enabled: bool,
    modes: Vec<String>,
    next_deal_ms: u64,
}

async fn update_game(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Path(game_id): Path<String>,
    Json(body): Json<GamePatch>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::PublishRules) {
        return *resp;
    }
    if game_id != DEFAULT_GAME_ID {
        return not_found("GAME_NOT_FOUND");
    }
    let display_name = body.display_name.trim();
    if display_name.is_empty() || display_name.chars().count() > 24 {
        return bad_request("GAME_NAME_INVALID");
    }
    let mut modes = Vec::new();
    for mode in &body.modes {
        if !matches!(mode.as_str(), "casual" | "ranked" | "mixed") {
            return bad_request("GAME_MODE_INVALID");
        }
        if !modes.contains(mode) {
            modes.push(mode.clone());
        }
    }
    if body.enabled && modes.is_empty() {
        return bad_request("GAME_MODES_REQUIRED");
    }
    if !(1_000..=600_000).contains(&body.next_deal_ms) {
        return bad_request("NEXT_DEAL_INVALID");
    }

    let before = app.admin.setting().await;
    let setting = GameSetting {
        game_id: DEFAULT_GAME_ID.to_owned(),
        display_name: display_name.to_owned(),
        enabled: body.enabled,
        modes,
        next_deal_ms: body.next_deal_ms,
        updated_at_ms: now_unix_ms(),
    };
    if let Some(store) = app.store().filter(|store| store.pg_enabled()) {
        if let Err(err) = store.upsert_game_setting(&setting).await {
            eprintln!("[admin] 保存玩法配置失败：{err}");
            return storage_unavailable();
        }
    }
    app.admin.replace_setting(setting.clone()).await;
    let audit = app
        .admin
        .record_audit(
            "game.setting",
            DEFAULT_GAME_ID,
            json!({
                "from": {
                    "enabled": before.enabled,
                    "modes": before.modes,
                    "nextDealMs": before.next_deal_ms,
                },
                "to": {
                    "enabled": setting.enabled,
                    "modes": setting.modes,
                    "nextDealMs": setting.next_deal_ms,
                },
            }),
            &actor_from_headers(&headers),
        )
        .await;
    persist_audit(&app, &audit).await;
    Json(json!({"ok": true, "game": game_view(&setting, &active_ruleset_version(&app).await)}))
        .into_response()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageQuery {
    page: Option<u32>,
    page_size: Option<u32>,
}

async fn matches(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Query(query): Query<PageQuery>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::View) {
        return *resp;
    }
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(20).clamp(1, 50);
    let offset = u64::from((page - 1) * page_size);
    let (rows, total) = match app.store().filter(|store| store.pg_enabled()) {
        Some(store) => match store
            .admin_list_matches(i64::from(page_size), offset as i64)
            .await
        {
            Ok(pair) => pair,
            Err(err) => {
                eprintln!("[admin] 对局列表查询失败：{err}");
                return storage_unavailable();
            }
        },
        None => (Vec::new(), 0),
    };
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "matchId": row.match_id,
                "gameId": row.game_id,
                "matchType": row.match_type,
                "winnerTeam": row.winner_team,
                "endReason": row.end_reason,
                "seatsCount": row.seats_count,
                "startedAtMs": row.started_at_ms,
                "endedAtMs": row.ended_at_ms,
            })
        })
        .collect();
    Json(json!({"items": items, "total": total, "page": page, "pageSize": page_size}))
        .into_response()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RegisterRuleRequest {
    version: String,
    source_yaml: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CanaryRuleRequest {
    percent: u8,
}

async fn list_rulesets(State(app): State<std::sync::Arc<App>>, headers: HeaderMap) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::View) {
        return *resp;
    }
    let deploy = app.admin.deploy().await;
    let active_full = deploy
        .full_version
        .clone()
        .unwrap_or_else(|| gf_table_runtime::DEFAULT_RULESET_VERSION.to_owned());
    Json(json!({
        "items": app.admin.rulesets().await,
        "deploy": deploy,
        "builtinVersion": gf_table_runtime::DEFAULT_RULESET_VERSION,
        "activeFullVersion": active_full,
    }))
    .into_response()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParseRuleRequest {
    source_yaml: String,
}

/// 源码 → 积木：只做 YAML 语法解析 + L1/L2 校验，返回规范化 JSON 供前端恢复积木。
/// 前端不常驻第二套 YAML 解析器（D7）；注册仍走 `register_ruleset`。
async fn parse_ruleset_source(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Json(body): Json<ParseRuleRequest>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::EditRuleset) {
        return *resp;
    }
    let source_yaml = body.source_yaml.trim();
    if source_yaml.is_empty() || source_yaml.len() > 512 * 1024 {
        return bad_request("RULE_SOURCE_INVALID");
    }
    let value: serde_yaml::Value = match serde_yaml::from_str(source_yaml) {
        Ok(value) => value,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"reason": "RULE_YAML_SYNTAX", "detail": err.to_string()})),
            )
                .into_response();
        }
    };
    let parsed = match from_yaml(source_yaml) {
        Ok(parsed) => parsed,
        Err(err) => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({"reason": "RULE_YAML_INVALID", "detail": format!("{err:?}")})),
            )
                .into_response();
        }
    };
    let report = validation_report(&validate(&parsed, &[Level::L1, Level::L2]));
    let blocks = match serde_json::to_value(&value) {
        Ok(blocks) => blocks,
        Err(err) => {
            eprintln!("[admin] 规则源码转 JSON 失败：{err}");
            return bad_request("RULE_SOURCE_INVALID");
        }
    };
    Json(json!({
        "blocks": blocks,
        "rulesetId": parsed.ruleset_id,
        "validation": report,
    }))
    .into_response()
}

async fn register_ruleset(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Json(body): Json<RegisterRuleRequest>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::EditRuleset) {
        return *resp;
    }
    let version = body.version.trim();
    if version.is_empty() || version.len() > 64 {
        return bad_request("RULE_VERSION_INVALID");
    }
    if !version
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return bad_request("RULE_VERSION_INVALID");
    }
    let source_yaml = body.source_yaml.trim();
    if source_yaml.is_empty() || source_yaml.len() > 512 * 1024 {
        return bad_request("RULE_SOURCE_INVALID");
    }
    if app.admin.rule(version).await.is_some() {
        return (
            StatusCode::CONFLICT,
            Json(json!({"reason": "RULE_VERSION_EXISTS"})),
        )
            .into_response();
    }
    let parsed = match from_yaml(source_yaml) {
        Ok(parsed) => parsed,
        Err(err) => {
            let audit = app
                .admin
                .record_audit(
                    "ruleset.register_failed",
                    version,
                    json!({"stage": "parse", "detail": format!("{err:?}")}),
                    &actor_from_headers(&headers),
                )
                .await;
            persist_audit(&app, &audit).await;
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"reason": "RULE_YAML_INVALID", "detail": format!("{err:?}")})),
            )
                .into_response();
        }
    };
    if parsed.seats.count != crate::host::SEATS {
        return bad_request("RULESET_SEATS_MISMATCH");
    }

    // 注册只跑结构/引用/牌堆（L1+L2）；L3 可玩性与 L4 黄金回归留给显式 dry-run，
    // 避免每次粘贴源码都阻塞一次 200 局随机对局。
    let report = validation_report(&validate(&parsed, &[Level::L1, Level::L2]));
    if !report["ok"].as_bool().unwrap_or(false) {
        crate::metrics::Metrics::inc(&crate::metrics::global().ruleset_validation_fail_total);
        let audit = app
            .admin
            .record_audit(
                "ruleset.register_failed",
                version,
                json!({"stage": "validate", "validation": report}),
                &actor_from_headers(&headers),
            )
            .await;
        persist_audit(&app, &audit).await;
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"reason": "RULE_VALIDATION_FAILED", "validation": report})),
        )
            .into_response();
    }

    let now = now_unix_ms();
    let rule = RuleVersion {
        version: version.to_owned(),
        ruleset_id: parsed.ruleset_id.clone(),
        source_yaml: source_yaml.to_owned(),
        status: "draft".to_owned(),
        canary_percent: 0,
        validation: report.clone(),
        created_at_ms: now,
        updated_at_ms: now,
    };
    if persist_rule(&app, &rule).await.is_err() {
        return storage_unavailable();
    }
    app.admin.put_rule(rule.clone()).await;
    let audit = app
        .admin
        .record_audit(
            "ruleset.register",
            version,
            json!({
                "rulesetId": rule.ruleset_id,
                "ranLevels": report["ranLevels"],
                "sizeBytes": source_yaml.len(),
            }),
            &actor_from_headers(&headers),
        )
        .await;
    persist_audit(&app, &audit).await;
    Json(json!({"ok": true, "rule": rule})).into_response()
}

async fn start_dry_run(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Path(version): Path<String>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::EditRuleset) {
        return *resp;
    }
    let Some(rule) = app.admin.rule(&version).await else {
        return not_found("RULE_VERSION_NOT_FOUND");
    };
    let Some(job) = app.admin.start_dry_run(&version).await else {
        return (
            StatusCode::CONFLICT,
            Json(json!({"reason": "DRY_RUN_IN_PROGRESS"})),
        )
            .into_response();
    };

    let app_task = app.clone();
    let job_id = job.job_id.clone();
    let version_task = version.clone();
    let actor = actor_from_headers(&headers);
    let yaml = rule.source_yaml.clone();
    tokio::spawn(async move {
        // L1–L4 含 200 局随机对局，必须离开异步工作线程，否则会拖住其他 HTTP 请求。
        let outcome = tokio::task::spawn_blocking(move || {
            let parsed = from_yaml(&yaml).map_err(|err| format!("{err:?}"))?;
            let validation = validate(&parsed, &[Level::L1, Level::L2, Level::L3, Level::L4]);
            Ok::<Value, String>(validation_report(&validation))
        })
        .await;
        match outcome {
            Ok(Ok(report)) => complete_dry_run(app_task, job_id, version_task, actor, report).await,
            Ok(Err(err)) => {
                app_task
                    .admin
                    .finish_dry_run(&job_id, None, Some(err))
                    .await;
            }
            Err(err) => {
                app_task
                    .admin
                    .finish_dry_run(&job_id, None, Some(format!("dry-run 任务异常：{err}")))
                    .await;
            }
        }
    });

    (StatusCode::ACCEPTED, Json(json!({"ok": true, "job": job}))).into_response()
}

async fn complete_dry_run(
    app: std::sync::Arc<App>,
    job_id: String,
    version: String,
    actor: String,
    report: Value,
) {
    let now = now_unix_ms();
    let Some(updated) = app
        .admin
        .update_rule_validation(&version, report.clone(), now)
        .await
    else {
        app.admin
            .finish_dry_run(&job_id, None, Some("规则版本已被移除".to_owned()))
            .await;
        return;
    };
    if persist_rule(&app, &updated).await.is_err() {
        app.admin
            .finish_dry_run(&job_id, None, Some("规则校验报告落库失败".to_owned()))
            .await;
        return;
    }
    let audit = app
        .admin
        .record_audit(
            "ruleset.dry_run",
            &version,
            json!({
                "ok": report["ok"],
                "canaryEligible": report["canaryEligible"],
                "ranLevels": report["ranLevels"],
                "findings": report["findings"].as_array().map(|items| items.len()).unwrap_or(0),
            }),
            &actor,
        )
        .await;
    persist_audit(&app, &audit).await;
    app.admin.finish_dry_run(&job_id, Some(report), None).await;
}

async fn get_dry_run(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Path(job_id): Path<String>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::View) {
        return *resp;
    }
    match app.admin.dry_run_job(&job_id).await {
        Some(job) => Json(json!({"ok": true, "job": job})).into_response(),
        None => not_found("DRY_RUN_NOT_FOUND"),
    }
}

async fn canary_ruleset(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Path(version): Path<String>,
    Json(body): Json<CanaryRuleRequest>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::PublishRules) {
        return *resp;
    }
    if !(1..=50).contains(&body.percent) {
        return bad_request("CANARY_PERCENT_INVALID");
    }
    let Some(rule) = app.admin.rule(&version).await else {
        return not_found("RULE_VERSION_NOT_FOUND");
    };
    if !rule.canary_eligible() {
        return (
            StatusCode::CONFLICT,
            Json(json!({"reason": "RULE_GATE_NOT_PASSED", "hint": "先跑 L1–L4 dry-run"})),
        )
            .into_response();
    }
    if rule.status == "full" {
        return (
            StatusCode::CONFLICT,
            Json(json!({"reason": "RULE_ALREADY_FULL"})),
        )
            .into_response();
    }
    if rule.status == "retired" {
        return (
            StatusCode::CONFLICT,
            Json(json!({"reason": "RULE_RETIRED"})),
        )
            .into_response();
    }

    let mut deploy = app.admin.deploy().await;
    if let Some(previous) = deploy.canary_version.clone() {
        if previous != version {
            if let Some(demoted) = app
                .admin
                .set_rule_status(&previous, "draft", 0, now_unix_ms())
                .await
            {
                if persist_rule(&app, &demoted).await.is_err() {
                    return storage_unavailable();
                }
            }
        }
    }
    let now = now_unix_ms();
    let Some(updated) = app
        .admin
        .set_rule_status(&version, "canary", body.percent, now)
        .await
    else {
        return not_found("RULE_VERSION_NOT_FOUND");
    };
    if persist_rule(&app, &updated).await.is_err() {
        return storage_unavailable();
    }

    deploy.canary_version = Some(version.clone());
    deploy.canary_percent = body.percent;
    deploy.updated_at_ms = now;
    if persist_deploy(&app, &deploy).await.is_err() {
        return storage_unavailable();
    }
    app.admin.replace_deploy(deploy.clone()).await;

    let audit = app
        .admin
        .record_audit(
            "ruleset.canary",
            &version,
            json!({"percent": body.percent, "fullVersion": deploy.full_version}),
            &actor_from_headers(&headers),
        )
        .await;
    persist_audit(&app, &audit).await;
    Json(json!({"ok": true, "rule": updated, "deploy": deploy})).into_response()
}

async fn promote_ruleset(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Path(version): Path<String>,
) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::PublishRules) {
        return *resp;
    }
    let Some(rule) = app.admin.rule(&version).await else {
        return not_found("RULE_VERSION_NOT_FOUND");
    };
    if !rule.canary_eligible() {
        return (
            StatusCode::CONFLICT,
            Json(json!({"reason": "RULE_GATE_NOT_PASSED", "hint": "先跑 L1–L4 dry-run"})),
        )
            .into_response();
    }
    let mut deploy = app.admin.deploy().await;
    if deploy.full_version.as_deref() == Some(version.as_str()) {
        return (
            StatusCode::CONFLICT,
            Json(json!({"reason": "RULE_ALREADY_FULL"})),
        )
            .into_response();
    }
    if rule.status == "retired" {
        return (
            StatusCode::CONFLICT,
            Json(json!({"reason": "RULE_RETIRED"})),
        )
            .into_response();
    }
    let previous_full = deploy.full_version.clone();
    let previously_active = deploy.canary_version.clone();
    let now = now_unix_ms();

    if let Some(old) = previous_full.as_deref() {
        if old != version {
            if let Some(retired) = app.admin.set_rule_status(old, "retired", 0, now).await {
                if persist_rule(&app, &retired).await.is_err() {
                    return storage_unavailable();
                }
            }
        }
    }
    if let Some(old) = previously_active.as_deref() {
        if old != version && previous_full.as_deref() != Some(old) {
            if let Some(demoted) = app.admin.set_rule_status(old, "draft", 0, now).await {
                if persist_rule(&app, &demoted).await.is_err() {
                    return storage_unavailable();
                }
            }
        }
    }
    let Some(updated) = app.admin.set_rule_status(&version, "full", 0, now).await else {
        return not_found("RULE_VERSION_NOT_FOUND");
    };
    if persist_rule(&app, &updated).await.is_err() {
        return storage_unavailable();
    }

    deploy.full_version = Some(version.clone());
    deploy.canary_version = None;
    deploy.canary_percent = 0;
    deploy.previous_full = previous_full.clone();
    deploy.updated_at_ms = now;
    if persist_deploy(&app, &deploy).await.is_err() {
        return storage_unavailable();
    }
    app.admin.replace_deploy(deploy.clone()).await;

    let audit = app
        .admin
        .record_audit(
            "ruleset.promote",
            &version,
            json!({"from": previous_full, "previousFull": deploy.previous_full}),
            &actor_from_headers(&headers),
        )
        .await;
    persist_audit(&app, &audit).await;
    Json(json!({"ok": true, "rule": updated, "deploy": deploy})).into_response()
}

async fn rollback_ruleset(State(app): State<std::sync::Arc<App>>, headers: HeaderMap) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::PublishRules) {
        return *resp;
    }
    let mut deploy = app.admin.deploy().await;
    let Some(current) = deploy.full_version.clone() else {
        return (
            StatusCode::CONFLICT,
            Json(json!({"reason": "NOTHING_TO_ROLLBACK"})),
        )
            .into_response();
    };
    let target = deploy.previous_full.clone();
    let now = now_unix_ms();

    if let Some(retired) = app.admin.set_rule_status(&current, "retired", 0, now).await {
        if persist_rule(&app, &retired).await.is_err() {
            return storage_unavailable();
        }
    }
    if let Some(target_version) = target.as_deref() {
        if let Some(restored) = app
            .admin
            .set_rule_status(target_version, "full", 0, now)
            .await
        {
            if persist_rule(&app, &restored).await.is_err() {
                return storage_unavailable();
            }
        }
    }

    deploy.full_version = target.clone();
    deploy.canary_version = None;
    deploy.canary_percent = 0;
    deploy.previous_full = None;
    deploy.updated_at_ms = now;
    if persist_deploy(&app, &deploy).await.is_err() {
        return storage_unavailable();
    }
    app.admin.replace_deploy(deploy.clone()).await;

    let audit = app
        .admin
        .record_audit(
            "ruleset.rollback",
            target
                .as_deref()
                .unwrap_or(gf_table_runtime::DEFAULT_RULESET_VERSION),
            json!({"from": current, "to": target}),
            &actor_from_headers(&headers),
        )
        .await;
    persist_audit(&app, &audit).await;
    Json(json!({
        "ok": true,
        "deploy": deploy,
        "activeFullVersion": target.unwrap_or_else(|| gf_table_runtime::DEFAULT_RULESET_VERSION.to_owned()),
    }))
    .into_response()
}

fn validation_report(validation: &Validation) -> Value {
    let ran_levels: Vec<&str> = [Level::L1, Level::L2, Level::L3, Level::L4]
        .into_iter()
        .filter(|level| validation.ran_levels.contains(level))
        .map(|level| match level {
            Level::L1 => "L1",
            Level::L2 => "L2",
            Level::L3 => "L3",
            Level::L4 => "L4",
        })
        .collect();
    let findings: Vec<Value> = validation
        .findings
        .iter()
        .map(|finding| {
            json!({
                "level": match finding.level {
                    Level::L1 => "L1",
                    Level::L2 => "L2",
                    Level::L3 => "L3",
                    Level::L4 => "L4",
                },
                "code": format!("{:?}", finding.code),
                "severity": format!("{:?}", finding.severity),
                "location": finding.location,
                "message": finding.message,
            })
        })
        .collect();
    let ok = findings.is_empty();
    let canary_eligible = ok && ran_levels.len() == 4;
    json!({
        "ok": ok,
        "canaryEligible": canary_eligible,
        "ranLevels": ran_levels,
        "findings": findings,
        "ranAtMs": now_unix_ms(),
    })
}

fn rule_row(rule: &RuleVersion) -> RuleVersionRow {
    RuleVersionRow {
        version: rule.version.clone(),
        ruleset_id: rule.ruleset_id.clone(),
        source_yaml: rule.source_yaml.clone(),
        status: rule.status.clone(),
        canary_percent: i32::from(rule.canary_percent),
        validation_json: rule.validation.to_string(),
        created_at_ms: rule.created_at_ms,
        updated_at_ms: rule.updated_at_ms,
    }
}

async fn persist_rule(app: &App, rule: &RuleVersion) -> Result<(), ()> {
    let Some(store) = app.store().filter(|store| store.pg_enabled()) else {
        return Ok(());
    };
    store
        .upsert_rule_version(&rule_row(rule))
        .await
        .map_err(|err| {
            eprintln!("[admin] 规则注册表落库失败：{err}");
        })
}

async fn persist_deploy(app: &App, deploy: &RuleDeploy) -> Result<(), ()> {
    let Some(store) = app.store().filter(|store| store.pg_enabled()) else {
        return Ok(());
    };
    store.save_rule_deploy(&deploy.row()).await.map_err(|err| {
        eprintln!("[admin] 规则发布态落库失败：{err}");
    })
}

async fn audits(State(app): State<std::sync::Arc<App>>, headers: HeaderMap) -> Response {
    if let Err(resp) = require(&app, &headers, AdminPerm::View) {
        return *resp;
    }
    let items = app.admin.audits(100).await;
    Json(json!({"items": items})).into_response()
}

pub(crate) async fn persist_audit(app: &App, audit: &AdminAudit) {
    let Some(store) = app.store().filter(|store| store.pg_enabled()) else {
        return;
    };
    if let Err(err) = store.insert_admin_audit(audit).await {
        eprintln!("[admin] 审计落库失败（内存仍保留）：{err}");
    }
}

/// 定长比较，避免按字节提前返回泄露后台令牌前缀。
fn constant_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b) {
        diff |= x ^ y;
    }
    diff == 0
}
