//! 持久化：PostgreSQL（战绩/账号）与 Redis（房间快照、动作流、匹配队列镜像）。
//!
//! 设计口径见 §5.8（表结构）与 §6.5（Redis 三类键）。本切片的取舍：
//! - PG/Redis 连接串从环境变量给（`GF_DATABASE_URL` / `GF_REDIS_URL`），缺省即关闭；
//!   关闭时全部方法退化为 no-op，联机对局不受影响（不因存储不可用而拒客）。
//! - 写失败不冒泡（不阻塞对局），但结算/场次/快照均带短退避重试；结算三次仍失败
//!   转 `settlement_dead_letter`，不再只打日志丢数据。
//! - 匹配队列以内存为准，Redis 里是镜像（`match:queue:{gameId}` zset），
//!   多实例共享队列要等网关粘性路由落地后再把内存态整个换掉。

use crate::config::{DatabaseConfig, RedisConfig};
use gf_engine::contract::Action;
use gf_table_runtime::ActionRecord;
use redis::aio::MultiplexedConnection;
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};

use crate::admin::{AdminAudit, AdminMatchRow, AdminStats, GameSetting};
use crate::auth::Profile;

/// 房间快照的兜底 TTL（配置缺省时用；设计口径 §6.5 是 60 秒）。
pub const SNAPSHOT_TTL_MS: u64 = 60_000;

/// 初始化表结构（幂等）。文件随二进制编译进来，部署不额外拷 SQL。
const SCHEMA_SQL: &str = concat!(
    include_str!("../migrations/0001_init.sql"),
    "\n",
    include_str!("../migrations/0002_auth.sql"),
    "\n",
    include_str!("../migrations/0003_admin.sql"),
    "\n",
    include_str!("../migrations/0004_ruleset.sql"),
    "\n",
    include_str!("../migrations/0005_invite_code.sql"),
    "\n",
    include_str!("../migrations/0006_admin_account.sql")
);

/// `admin_account` 行 → 内存结构（`totp_secret` 只在后台内部流转，接口不返回）。
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminAccount {
    pub id: String,
    pub phone_hash: String,
    pub phone_tail4: String,
    pub display_name: String,
    /// `admin` / `researcher` / `readonly`，解析在 `admin` 模块做。
    pub role: String,
    pub totp_secret: String,
    /// `active` / `disabled`。
    pub status: String,
    pub created_by: String,
    pub created_at_ms: u64,
    pub last_login_at_ms: Option<u64>,
}

/// `admin_account` 行 → 内存结构。
fn row_to_admin_account(row: &sqlx::postgres::PgRow) -> AdminAccount {
    AdminAccount {
        id: row.get("id"),
        phone_hash: row.get("phone_hash"),
        phone_tail4: row.get("phone_tail4"),
        display_name: row.get("display_name"),
        role: row.get("role"),
        totp_secret: row.get("totp_secret"),
        status: row.get("status"),
        created_by: row.get("created_by"),
        created_at_ms: row.get::<i64, _>("created_at") as u64,
        last_login_at_ms: row.get::<Option<i64>, _>("last_login_at").map(|v| v as u64),
    }
}

/// `invite_code` 行 → 内存结构。
fn row_to_invite(row: &sqlx::postgres::PgRow) -> InviteCodeRow {
    InviteCodeRow {
        code: row.get("code"),
        created_by: row.get("created_by"),
        created_at_ms: row.get::<i64, _>("created_at") as u64,
        used_by: row.get("used_by"),
        used_at_ms: row.get::<Option<i64>, _>("used_at").map(|v| v as u64),
        expires_at_ms: row.get::<i64, _>("expires_at") as u64,
        status: row.get("status"),
    }
}

/// 一局里单个座位的落库行（`round_record.players` 的元素）。
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct RoundPlayerRow {
    pub seat: u8,
    /// `None` 表示匿名入座。
    pub player_id: Option<String>,
    /// 本局名次，1 起。
    pub rank: u8,
    /// 本局所属队伍下标，按 RuleSet `seats.teams` 顺序。
    pub team: u8,
}

/// 一局的落库行（§5.8 `round_record`）。
#[derive(Clone, Debug)]
pub struct RoundRow {
    pub match_id: String,
    pub round_no: u16,
    /// 座位、账号、名次与队伍；旧场次可能只有前三项。
    pub players: Vec<RoundPlayerRow>,
    /// 名次顺序的座位表（`SettleSummary.ranks`），用于回填 `players`。
    pub ranks: Vec<u8>,
    /// `SettleResult.result` 的 canonical JSON 原样入库。
    pub result_json: String,
    pub levels_after: Vec<u8>,
    pub ruleset_version: String,
    pub started_at_ms: u64,
    pub ended_at_ms: u64,
}

/// `player_stat` 的一行；`rank_level` / `placement_left` 在 v1 保持 0。
#[derive(Clone, Debug)]
pub struct PlayerStatRow {
    pub game_id: String,
    pub rating: i32,
    pub rating_games: i32,
    pub placement_left: i32,
    pub rank_level: i32,
    pub rounds_total: i32,
    pub wins: i32,
    pub updated_at_ms: u64,
}

/// 排行榜一行；只取仍在 active 的账号。
#[derive(Clone, Debug)]
pub struct LeaderboardRow {
    pub player_id: String,
    pub nickname: String,
    pub rating: i32,
    pub rating_games: i32,
    pub rank_level: i32,
}

/// 玩家战绩摘要（`GET /api/history/matches`）。
#[derive(Clone, Debug)]
pub struct PlayerMatchRow {
    pub match_id: String,
    pub game_id: String,
    pub match_type: String,
    pub winner_team: Option<i16>,
    /// 该玩家在这场的队伍；早期 `round_record.players` 没写 team 时为 `None`。
    pub player_team: Option<i16>,
    pub end_reason: Option<String>,
    pub started_at_ms: u64,
    pub ended_at_ms: Option<u64>,
    pub rounds: i64,
}

/// 规则集注册表一行（`ruleset_registry`）。
#[derive(Clone, Debug)]
pub struct RuleVersionRow {
    pub version: String,
    pub ruleset_id: String,
    pub source_yaml: String,
    pub status: String,
    pub canary_percent: i32,
    pub validation_json: String,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
}

/// 规则集发布态（`ruleset_deploy`，固定一行）。
#[derive(Clone, Debug, Default)]
pub struct RuleDeployRow {
    pub full_version: Option<String>,
    pub canary_version: Option<String>,
    pub canary_percent: i32,
    pub previous_full: Option<String>,
    pub updated_at_ms: u64,
}

/// 后台死信列表的一行；`payload` 保留原始现场，便于运营核对。
#[derive(Clone, Debug)]
pub struct AdminDeadLetterRow {
    pub settlement_id: String,
    pub match_id: String,
    pub round_no: i32,
    pub retries: i32,
    pub failed_at_ms: u64,
    pub resolved_at_ms: Option<u64>,
    pub payload: serde_json::Value,
}

/// 死信重试结果；调用方按它映射 404 / 409 / 200。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeadLetterRetryOutcome {
    NotFound,
    AlreadyResolved,
    Retried { round_no: u16 },
}

/// §6.6 对账报表（按表条数）。
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReconciliationRow {
    pub settlement_events: i64,
    pub round_records: i64,
    pub dead_letters_pending: i64,
    /// `settlement_events - round_records - dead_letters_pending`，0 才算对上。
    pub difference: i64,
    pub balanced: bool,
    pub generated_at_ms: u64,
}

impl ReconciliationRow {
    /// 按三类条数算出差异；差异为 0 才 balanced（§6.6 只比条数）。
    pub fn from_counts(
        settlement_events: i64,
        round_records: i64,
        dead_letters_pending: i64,
        generated_at_ms: u64,
    ) -> Self {
        let difference = settlement_events - round_records - dead_letters_pending;
        Self {
            settlement_events,
            round_records,
            dead_letters_pending,
            difference,
            balanced: difference == 0,
            generated_at_ms,
        }
    }
}

/// 邀请码行（§5.8 `invite_code`）：一码一用、7 天有效，无批次字段。
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InviteCodeRow {
    pub code: String,
    pub created_by: String,
    pub created_at_ms: u64,
    pub used_by: Option<String>,
    pub used_at_ms: Option<u64>,
    pub expires_at_ms: u64,
    /// `active` / `used` / `revoked`。
    pub status: String,
}

/// 邀请码兑换结果；调用方按它映射 404 / 410 / 200。
#[derive(Clone, Debug)]
pub enum InviteRedeemOutcome {
    Ok(InviteCodeRow),
    /// 从未发放。
    Unknown,
    /// 已过期，`expires_at_ms` 供客户端提示重发。
    Expired {
        expires_at_ms: u64,
    },
    /// 已被使用，`used_at_ms` 供运营核对。
    Used {
        used_at_ms: Option<u64>,
    },
}

/// 存档事件：房间把「不可丢的事实」投给持久化任务，避免在房间锁里 await 数据库。
#[derive(Clone, Debug)]
pub enum StorageEvent {
    RoundSettled {
        match_id: String,
        row: RoundRow,
        /// 本局动作（`ActionRecord` 同构，写入 Redis Stream）。
        actions: Vec<ActionRecord>,
    },
    MatchEnded {
        match_id: String,
        winner_team: Option<u8>,
        end_reason: &'static str,
        ended_at_ms: u64,
        /// 场次结束时的 `(seat, player_id, team)` 快照。房间会被回收，不能靠事后再查。
        players: Vec<(u8, Option<String>, u8)>,
    },
}

/// 存储句柄；PG 与 Redis 各自可独立缺席。
pub struct Store {
    pg: Option<PgPool>,
    redis: Option<MultiplexedConnection>,
    snapshot_ttl_ms: u64,
    actions_max_len: u64,
}

impl Store {
    /// 不落库（单测与本地联调默认走这条）。
    pub fn disabled() -> Self {
        Self {
            pg: None,
            redis: None,
            snapshot_ttl_ms: SNAPSHOT_TTL_MS,
            actions_max_len: 4_096,
        }
    }

    /// 按配置文件里的 `[database]` / `[redis]` 建连；任一失败只降级该半边。
    pub async fn connect_with(db: &DatabaseConfig, cache: &RedisConfig) -> Self {
        let pg = match db.url.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(url) => {
                let options = PgPoolOptions::new()
                    .max_connections(db.max_connections.max(1))
                    .acquire_timeout(std::time::Duration::from_millis(
                        db.connect_timeout_ms.max(100),
                    ));
                match options.connect(url).await {
                    Ok(pool) => {
                        if let Err(err) = apply_schema(&pool).await {
                            eprintln!("[store] 建表失败（已降级为不落库）：{err}");
                            None
                        } else {
                            println!("[store] PostgreSQL 已连接");
                            Some(pool)
                        }
                    }
                    Err(err) => {
                        eprintln!("[store] PostgreSQL 连接失败（已降级为不落库）：{err}");
                        None
                    }
                }
            }
            None => None,
        };
        let redis = match cache
            .url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(url) => match redis::Client::open(url) {
                Ok(client) => match client.get_multiplexed_tokio_connection().await {
                    Ok(conn) => {
                        println!("[store] Redis 已连接");
                        Some(conn)
                    }
                    Err(err) => {
                        eprintln!("[store] Redis 连接失败（已降级为不写缓存）：{err}");
                        None
                    }
                },
                Err(err) => {
                    eprintln!("[store] Redis 连接串非法（已降级为不写缓存）：{err}");
                    None
                }
            },
            None => None,
        };
        Self {
            pg,
            redis,
            snapshot_ttl_ms: cache.snapshot_ttl_ms,
            actions_max_len: cache.actions_max_len,
        }
    }

    /// 只用连接串建连（测试/旧调用点），其余参数取默认值。
    pub async fn connect(pg_url: Option<&str>, redis_url: Option<&str>) -> Self {
        let db = DatabaseConfig {
            url: pg_url.map(str::to_owned),
            ..DatabaseConfig::default()
        };
        let cache = RedisConfig {
            url: redis_url.map(str::to_owned),
            ..RedisConfig::default()
        };
        Self::connect_with(&db, &cache).await
    }

    pub fn enabled(&self) -> bool {
        self.pg.is_some() || self.redis.is_some()
    }

    pub fn redis_enabled(&self) -> bool {
        self.redis.is_some()
    }

    /// PG 是否可用；账号持久化只在 PG 在场时启用。
    pub fn pg_enabled(&self) -> bool {
        self.pg.is_some()
    }

    /// 给账号缓存做启动恢复用；连接句柄 clone 一次即可。
    pub fn pg_pool(&self) -> Option<PgPool> {
        self.pg.clone()
    }

    /// 账号建档（`player_profile`）。保留给旧调用点；新登录路径走
    /// [`Self::find_or_create_profile`]，返回值带 `status` 且失败会上抛。
    pub async fn upsert_profile(&self, profile: &Profile) {
        let Some(pg) = &self.pg else { return };
        let sql = "INSERT INTO player_profile \
             (player_id, phone_hash, phone_tail4, nickname, created_at, status) \
             VALUES ($1, $2, $3, $4, $5, 'active') \
             ON CONFLICT (phone_hash) DO UPDATE SET phone_tail4 = EXCLUDED.phone_tail4";
        if let Err(err) = sqlx::query(sql)
            .bind(&profile.player_id)
            .bind(&profile.phone_hash)
            .bind(&profile.phone_tail4)
            .bind(&profile.nickname)
            .bind(profile.created_at_ms as i64)
            .execute(pg)
            .await
        {
            eprintln!("[store] 写 player_profile 失败：{err}");
        }
    }

    /// 按手机号哈希查档案（不含创建）。
    pub async fn find_profile_by_phone(
        &self,
        phone_hash: &str,
    ) -> Result<Option<Profile>, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(None);
        };
        let row = sqlx::query(
            "SELECT player_id, phone_hash, phone_tail4, nickname, created_at, status \
             FROM player_profile WHERE phone_hash = $1",
        )
        .bind(phone_hash)
        .fetch_optional(pg)
        .await?;
        Ok(row.as_ref().map(profile_from_row))
    }

    /// 登录用「有则返回、无则建档」：手机号哈希唯一，并发首登只有一行会活下来。
    pub async fn find_or_create_profile(
        &self,
        phone_hash: &str,
        phone_tail4: &str,
        now_ms: u64,
        new_player_id: &str,
    ) -> Result<Profile, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Err(sqlx::Error::RowNotFound);
        };
        let row = sqlx::query(
            "INSERT INTO player_profile \
             (player_id, phone_hash, phone_tail4, nickname, created_at, status) \
             VALUES ($1, $2, $3, $4, $5, 'active') \
             ON CONFLICT (phone_hash) DO UPDATE SET phone_tail4 = EXCLUDED.phone_tail4 \
             RETURNING player_id, phone_hash, phone_tail4, nickname, created_at, status",
        )
        .bind(new_player_id)
        .bind(phone_hash)
        .bind(phone_tail4)
        .bind(format!("掼友{phone_tail4}"))
        .bind(now_ms as i64)
        .fetch_one(pg)
        .await?;
        Ok(profile_from_row(&row))
    }

    /// 显式注册用「只新建」：手机号已存在时返回 `Ok(None)`，由上层映射冲突。
    pub async fn create_profile(
        &self,
        phone_hash: &str,
        phone_tail4: &str,
        now_ms: u64,
        new_player_id: &str,
    ) -> Result<Option<Profile>, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(None);
        };
        let row = sqlx::query(
            "INSERT INTO player_profile \
             (player_id, phone_hash, phone_tail4, nickname, created_at, status) \
             VALUES ($1, $2, $3, $4, $5, 'active') \
             ON CONFLICT (phone_hash) DO NOTHING \
             RETURNING player_id, phone_hash, phone_tail4, nickname, created_at, status",
        )
        .bind(new_player_id)
        .bind(phone_hash)
        .bind(phone_tail4)
        .bind(format!("掼友{phone_tail4}"))
        .bind(now_ms as i64)
        .fetch_optional(pg)
        .await?;
        Ok(row.as_ref().map(profile_from_row))
    }

    /// 启动恢复：一次性把全部档案灌进 `Auth` 内存索引。
    pub async fn load_profiles(&self) -> Result<Vec<Profile>, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(Vec::new());
        };
        let rows = sqlx::query(
            "SELECT player_id, phone_hash, phone_tail4, nickname, created_at, status \
             FROM player_profile",
        )
        .fetch_all(pg)
        .await?;
        Ok(rows.iter().map(profile_from_row).collect())
    }

    /// 新会话的 refresh token（只存哈希）。
    pub async fn insert_refresh_token(
        &self,
        token_hash: &str,
        player_id: &str,
        expires_at_ms: u64,
        created_at_ms: u64,
    ) -> Result<(), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(());
        };
        sqlx::query(
            "INSERT INTO player_refresh_token \
             (token_hash, player_id, expires_at, created_at) VALUES ($1, $2, $3, $4)",
        )
        .bind(token_hash)
        .bind(player_id)
        .bind(expires_at_ms as i64)
        .bind(created_at_ms as i64)
        .execute(pg)
        .await?;
        Ok(())
    }

    /// 登出/轮换时删一条 refresh；不存在也不报错。
    pub async fn delete_refresh_token(&self, token_hash: &str) -> Result<(), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(());
        };
        sqlx::query("DELETE FROM player_refresh_token WHERE token_hash = $1")
            .bind(token_hash)
            .execute(pg)
            .await?;
        Ok(())
    }

    /// refresh 轮换事务：旧行必须还在且未过期，删旧 + 插新同事务提交。
    ///
    /// 返回 `RowNotFound` 表示旧 refresh 已不在服务端权威表里（过期、
    /// 已被别的端轮换或登出），调用方按 `AUTH_INVALID` 处理。
    pub async fn rotate_refresh_token(
        &self,
        old_hash: &str,
        new_hash: &str,
        player_id: &str,
        expires_at_ms: u64,
        now_ms: u64,
    ) -> Result<(), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(());
        };
        let mut tx = pg.begin().await?;
        let deleted = sqlx::query(
            "DELETE FROM player_refresh_token \
             WHERE token_hash = $1 AND expires_at > $2",
        )
        .bind(old_hash)
        .bind(now_ms as i64)
        .execute(&mut *tx)
        .await?;
        if deleted.rows_affected() == 0 {
            tx.rollback().await?;
            return Err(sqlx::Error::RowNotFound);
        }
        sqlx::query(
            "INSERT INTO player_refresh_token \
             (token_hash, player_id, expires_at, created_at) VALUES ($1, $2, $3, $4)",
        )
        .bind(new_hash)
        .bind(player_id)
        .bind(expires_at_ms as i64)
        .bind(now_ms as i64)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// 启动恢复：只加载未过期 refresh。
    pub async fn load_refresh_tokens(
        &self,
        now_ms: u64,
    ) -> Result<Vec<(String, String, u64)>, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(Vec::new());
        };
        let rows = sqlx::query(
            "SELECT token_hash, player_id, expires_at FROM player_refresh_token \
             WHERE expires_at > $1",
        )
        .bind(now_ms as i64)
        .fetch_all(pg)
        .await?;
        Ok(rows
            .iter()
            .map(|row| {
                (
                    row.get::<String, _>("token_hash"),
                    row.get::<String, _>("player_id"),
                    row.get::<i64, _>("expires_at") as u64,
                )
            })
            .collect())
    }

    /// 登出撤销 access：落库后重启仍生效。
    pub async fn insert_access_revocation(
        &self,
        token_hash: &str,
        expires_at_ms: u64,
    ) -> Result<(), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(());
        };
        sqlx::query(
            "INSERT INTO access_revocation (token_hash, expires_at) VALUES ($1, $2) \
             ON CONFLICT (token_hash) DO UPDATE SET expires_at = EXCLUDED.expires_at",
        )
        .bind(token_hash)
        .bind(expires_at_ms as i64)
        .execute(pg)
        .await?;
        Ok(())
    }

    /// 启动恢复：只加载未过期撤销项。
    pub async fn load_access_revocations(
        &self,
        now_ms: u64,
    ) -> Result<Vec<(String, u64)>, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(Vec::new());
        };
        let rows = sqlx::query(
            "SELECT token_hash, expires_at FROM access_revocation WHERE expires_at > $1",
        )
        .bind(now_ms as i64)
        .fetch_all(pg)
        .await?;
        Ok(rows
            .iter()
            .map(|row| {
                (
                    row.get::<String, _>("token_hash"),
                    row.get::<i64, _>("expires_at") as u64,
                )
            })
            .collect())
    }

    pub async fn find_profile_by_player_id(
        &self,
        player_id: &str,
    ) -> Result<Option<Profile>, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(None);
        };
        let row = sqlx::query(
            "SELECT player_id, phone_hash, phone_tail4, nickname, created_at, status \
             FROM player_profile WHERE player_id = $1",
        )
        .bind(player_id)
        .fetch_optional(pg)
        .await?;
        Ok(row.as_ref().map(profile_from_row))
    }

    /// 后台用户列表：关键词匹配玩家 ID / 昵称 / 尾号，状态精确过滤。
    pub async fn admin_list_users(
        &self,
        keyword: &str,
        status: &str,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<Profile>, i64), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok((Vec::new(), 0));
        };
        const FILTER: &str = "($1 = '' OR player_id ILIKE '%' || $1 || '%' \
             OR nickname ILIKE '%' || $1 || '%' OR phone_tail4::text LIKE '%' || $1 || '%') \
             AND ($2 = '' OR status = $2)";
        let rows = sqlx::query(&format!(
            "SELECT player_id, phone_hash, phone_tail4, nickname, created_at, status \
             FROM player_profile WHERE {FILTER} \
             ORDER BY created_at DESC LIMIT $3 OFFSET $4"
        ))
        .bind(keyword)
        .bind(status)
        .bind(limit)
        .bind(offset)
        .fetch_all(pg)
        .await?;
        let total: i64 = sqlx::query_scalar(&format!(
            "SELECT count(*) FROM player_profile WHERE {FILTER}"
        ))
        .bind(keyword)
        .bind(status)
        .fetch_one(pg)
        .await?;
        Ok((rows.iter().map(profile_from_row).collect(), total))
    }

    pub async fn update_profile_status(
        &self,
        player_id: &str,
        status: &str,
    ) -> Result<bool, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(false);
        };
        let result = sqlx::query("UPDATE player_profile SET status = $2 WHERE player_id = $1")
            .bind(player_id)
            .bind(status)
            .execute(pg)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    /// 人工改分：只改 `player_stat.rating`，不伪造 `rating_games` / 场次。
    ///
    /// 返回 `(改前积分, 改后积分)`；`None` 表示进程没接 PG。没有统计行时按
    /// 0 分起算插入一条，保证人工补偿不因“从未打过排位”而失败。
    pub async fn adjust_player_rating(
        &self,
        player_id: &str,
        game_id: &str,
        delta: i32,
        now_ms: u64,
    ) -> Result<Option<(Option<i32>, i32)>, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(None);
        };
        let mut tx = pg.begin().await?;
        let before: Option<i32> = sqlx::query_scalar(
            "SELECT rating FROM player_stat \
             WHERE player_id = $1 AND game_id = $2 FOR UPDATE",
        )
        .bind(player_id)
        .bind(game_id)
        .fetch_optional(&mut *tx)
        .await?;
        let after = before.unwrap_or(0).saturating_add(delta);
        sqlx::query(
            "INSERT INTO player_stat (player_id, game_id, rating, updated_at) \
             VALUES ($1, $2, $3, $4) \
             ON CONFLICT (player_id, game_id) DO UPDATE SET \
               rating = EXCLUDED.rating, updated_at = EXCLUDED.updated_at",
        )
        .bind(player_id)
        .bind(game_id)
        .bind(after)
        .bind(now_ms as i64)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(Some((before, after)))
    }

    /// 后台死信列表；默认只看未解决，`include_resolved=true` 时看全部。
    pub async fn admin_list_dead_letters(
        &self,
        include_resolved: bool,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<AdminDeadLetterRow>, i64), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok((Vec::new(), 0));
        };
        let rows = sqlx::query(
            "SELECT settlement_id, match_id, round_no, retries, failed_at, resolved_at, \
                    payload::text AS payload_text \
             FROM settlement_dead_letter \
             WHERE $1 OR resolved_at IS NULL \
             ORDER BY failed_at DESC LIMIT $2 OFFSET $3",
        )
        .bind(include_resolved)
        .bind(limit)
        .bind(offset)
        .fetch_all(pg)
        .await?;
        let total: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM settlement_dead_letter \
             WHERE $1 OR resolved_at IS NULL",
        )
        .bind(include_resolved)
        .fetch_one(pg)
        .await?;
        let items = rows
            .iter()
            .map(|row| {
                let payload_text: String = row.get("payload_text");
                AdminDeadLetterRow {
                    settlement_id: row.get("settlement_id"),
                    match_id: row.get("match_id"),
                    round_no: row.get("round_no"),
                    retries: row.get("retries"),
                    failed_at_ms: row.get::<i64, _>("failed_at") as u64,
                    resolved_at_ms: row.get::<Option<i64>, _>("resolved_at").map(|v| v as u64),
                    payload: serde_json::from_str(&payload_text)
                        .unwrap_or(serde_json::Value::String(payload_text)),
                }
            })
            .collect();
        Ok((items, total))
    }

    /// 从死信 payload 重建 `RoundRow` 并重放落库；成功后写 `resolved_at`。
    ///
    /// 失败时保留死信并累加 `retries`，由后台再次触发；写入本身是幂等的，
    /// 即使上一次已落库但没来得及标记 resolved，重试也不会重复出数。
    pub async fn retry_dead_letter(
        &self,
        settlement_id: &str,
        now_ms: u64,
    ) -> Result<DeadLetterRetryOutcome, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(DeadLetterRetryOutcome::NotFound);
        };
        let row = sqlx::query(
            "SELECT match_id, round_no, payload::text AS payload_text, resolved_at \
             FROM settlement_dead_letter WHERE settlement_id = $1",
        )
        .bind(settlement_id)
        .fetch_optional(pg)
        .await?;
        let Some(row) = row else {
            return Ok(DeadLetterRetryOutcome::NotFound);
        };
        if row.get::<Option<i64>, _>("resolved_at").is_some() {
            return Ok(DeadLetterRetryOutcome::AlreadyResolved);
        }
        let match_id: String = row.get("match_id");
        let round_no: i32 = row.get("round_no");
        let round_no = u16::try_from(round_no)
            .map_err(|_| sqlx::Error::Protocol("死信局号越界".to_owned()))?;
        let payload_text: String = row.get("payload_text");
        let payload: serde_json::Value = serde_json::from_str(&payload_text)
            .map_err(|err| sqlx::Error::Protocol(format!("死信 payload 非法：{err}")))?;
        let players: Vec<RoundPlayerRow> = serde_json::from_value(
            payload
                .get("players")
                .cloned()
                .ok_or_else(|| sqlx::Error::Protocol("死信 payload 缺 players".to_owned()))?,
        )
        .map_err(|err| sqlx::Error::Protocol(format!("死信 players 非法：{err}")))?;
        let ranks: Vec<u8> = serde_json::from_value(
            payload
                .get("ranks")
                .cloned()
                .ok_or_else(|| sqlx::Error::Protocol("死信 payload 缺 ranks".to_owned()))?,
        )
        .map_err(|err| sqlx::Error::Protocol(format!("死信 ranks 非法：{err}")))?;
        let levels_after: Vec<u8> = serde_json::from_value(
            payload
                .get("levelsAfter")
                .cloned()
                .ok_or_else(|| sqlx::Error::Protocol("死信 payload 缺 levelsAfter".to_owned()))?,
        )
        .map_err(|err| sqlx::Error::Protocol(format!("死信 levelsAfter 非法：{err}")))?;
        let result_json = payload
            .get("result")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| {
                payload
                    .get("result")
                    .cloned()
                    .unwrap_or_default()
                    .to_string()
            });
        let ruleset_version = payload
            .get("rulesetVersion")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let started_at_ms = payload
            .get("startedAt")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0);
        let ended_at_ms = payload
            .get("endedAt")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(now_ms);
        let round = RoundRow {
            match_id,
            round_no,
            players,
            ranks,
            result_json,
            levels_after,
            ruleset_version,
            started_at_ms,
            ended_at_ms,
        };
        if let Err(err) = Self::write_round(pg, &round).await {
            let _ = sqlx::query(
                "UPDATE settlement_dead_letter \
                 SET retries = retries + 1, failed_at = $2 WHERE settlement_id = $1",
            )
            .bind(settlement_id)
            .bind(now_ms as i64)
            .execute(pg)
            .await;
            return Err(err);
        }
        sqlx::query(
            "UPDATE settlement_dead_letter \
             SET resolved_at = $2, retries = retries + 1 WHERE settlement_id = $1",
        )
        .bind(settlement_id)
        .bind(now_ms as i64)
        .execute(pg)
        .await?;
        Ok(DeadLetterRetryOutcome::Retried { round_no })
    }

    /// 邀请码入库；`code` 主键冲突时返回错误，由调用方换码重试。
    pub async fn insert_invite_code(&self, row: &InviteCodeRow) -> Result<(), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(());
        };
        sqlx::query(
            "INSERT INTO invite_code \
             (code, created_by, created_at, used_by, used_at, expires_at, status) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(&row.code)
        .bind(&row.created_by)
        .bind(row.created_at_ms as i64)
        .bind(row.used_by.as_deref())
        .bind(row.used_at_ms.map(|v| v as i64))
        .bind(row.expires_at_ms as i64)
        .bind(&row.status)
        .execute(pg)
        .await?;
        Ok(())
    }

    /// 后台邀请码列表；`status` 为 `None` 时不过滤。
    pub async fn list_invite_codes(
        &self,
        status: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<InviteCodeRow>, i64), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok((Vec::new(), 0));
        };
        let rows = sqlx::query(
            "SELECT code, created_by, created_at, used_by, used_at, expires_at, status \
             FROM invite_code \
             WHERE $1::text IS NULL OR status = $1 \
             ORDER BY created_at DESC LIMIT $2 OFFSET $3",
        )
        .bind(status)
        .bind(limit)
        .bind(offset)
        .fetch_all(pg)
        .await?;
        let total: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM invite_code WHERE $1::text IS NULL OR status = $1",
        )
        .bind(status)
        .fetch_one(pg)
        .await?;
        let items = rows.iter().map(row_to_invite).collect();
        Ok((items, total))
    }

    /// 一码一用兑换：只有 `active` 且未过期才能占用，成功即写 `used_by`/`used_at`。
    pub async fn redeem_invite_code(
        &self,
        code: &str,
        now_ms: u64,
        used_by: &str,
    ) -> Result<InviteRedeemOutcome, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(InviteRedeemOutcome::Unknown);
        };
        let updated = sqlx::query(
            "UPDATE invite_code SET status = 'used', used_by = $2, used_at = $3 \
             WHERE code = $1 AND status = 'active' AND expires_at > $3 \
             RETURNING code, created_by, created_at, used_by, used_at, expires_at, status",
        )
        .bind(code)
        .bind(used_by)
        .bind(now_ms as i64)
        .fetch_optional(pg)
        .await?;
        if let Some(row) = updated {
            return Ok(InviteRedeemOutcome::Ok(row_to_invite(&row)));
        }
        let existing = sqlx::query(
            "SELECT code, created_by, created_at, used_by, used_at, expires_at, status \
             FROM invite_code WHERE code = $1",
        )
        .bind(code)
        .fetch_optional(pg)
        .await?;
        let Some(row) = existing else {
            return Ok(InviteRedeemOutcome::Unknown);
        };
        let row = row_to_invite(&row);
        if row.status != "active" {
            return Ok(InviteRedeemOutcome::Used {
                used_at_ms: row.used_at_ms,
            });
        }
        Ok(InviteRedeemOutcome::Expired {
            expires_at_ms: row.expires_at_ms,
        })
    }

    /// 兑换失败回滚：把刚占用的码退回 `active`。
    pub async fn release_invite_code(&self, code: &str, used_by: &str) -> Result<(), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(());
        };
        sqlx::query(
            "UPDATE invite_code SET status = 'active', used_by = NULL, used_at = NULL \
             WHERE code = $1 AND used_by = $2 AND status = 'used'",
        )
        .bind(code)
        .bind(used_by)
        .execute(pg)
        .await?;
        Ok(())
    }

    /// 后台账号入库；同一手机号只允许一个账号。
    pub async fn insert_admin_account(&self, account: &AdminAccount) -> Result<(), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(());
        };
        sqlx::query(
            "INSERT INTO admin_account \
             (id, phone_hash, phone_tail4, display_name, role, totp_secret, status, \
              created_by, created_at, last_login_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(&account.id)
        .bind(&account.phone_hash)
        .bind(&account.phone_tail4)
        .bind(&account.display_name)
        .bind(&account.role)
        .bind(&account.totp_secret)
        .bind(&account.status)
        .bind(&account.created_by)
        .bind(account.created_at_ms as i64)
        .bind(account.last_login_at_ms.map(|v| v as i64))
        .execute(pg)
        .await?;
        Ok(())
    }

    /// 启动时恢复全部后台账号（含已停用，方便后台列表核对）。
    pub async fn list_admin_accounts(&self) -> Result<Vec<AdminAccount>, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(Vec::new());
        };
        let rows = sqlx::query(
            "SELECT id, phone_hash, phone_tail4, display_name, role, totp_secret, status, \
                    created_by, created_at, last_login_at \
             FROM admin_account ORDER BY created_at ASC",
        )
        .fetch_all(pg)
        .await?;
        Ok(rows.iter().map(row_to_admin_account).collect())
    }

    /// 改角色 / 停用 / 重置 TOTP / 记最近登录，一次写全。
    pub async fn update_admin_account(&self, account: &AdminAccount) -> Result<(), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(());
        };
        sqlx::query(
            "UPDATE admin_account SET display_name = $2, role = $3, status = $4, \
                    totp_secret = $5, last_login_at = $6 \
             WHERE id = $1",
        )
        .bind(&account.id)
        .bind(&account.display_name)
        .bind(&account.role)
        .bind(&account.status)
        .bind(&account.totp_secret)
        .bind(account.last_login_at_ms.map(|v| v as i64))
        .execute(pg)
        .await?;
        Ok(())
    }

    /// 后台概览统计；`since_ms` 用于「近 24h」。
    pub async fn admin_stats(&self, since_ms: u64) -> Result<AdminStats, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(AdminStats::default());
        };
        let row = sqlx::query(
            "SELECT \
             (SELECT count(*) FROM player_profile) AS users_total, \
             (SELECT count(*) FROM player_profile WHERE status = 'active') AS users_active, \
             (SELECT count(*) FROM player_profile WHERE status <> 'active') AS users_disabled, \
             (SELECT count(*) FROM player_profile WHERE created_at >= $1) AS users_recent, \
             (SELECT count(*) FROM match_record) AS matches_total, \
             (SELECT count(*) FROM match_record WHERE started_at >= $1) AS matches_recent, \
             (SELECT count(*) FROM round_record) AS rounds_total",
        )
        .bind(since_ms as i64)
        .fetch_one(pg)
        .await?;
        Ok(AdminStats {
            users_total: row.get::<i64, _>("users_total"),
            users_active: row.get::<i64, _>("users_active"),
            users_disabled: row.get::<i64, _>("users_disabled"),
            users_recent: row.get::<i64, _>("users_recent"),
            matches_total: row.get::<i64, _>("matches_total"),
            matches_recent: row.get::<i64, _>("matches_recent"),
            rounds_total: row.get::<i64, _>("rounds_total"),
        })
    }

    /// §6.6 每日对账：`round_record` 成功条数 + 未补写死信条数 = `settlement_event` 条数。
    ///
    /// 只比条数、不冻结任何写入；差异非 0 由告警层按 P1 上报。
    pub async fn reconciliation_report(&self) -> Result<ReconciliationRow, sqlx::Error> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let Some(pg) = &self.pg else {
            // 不落库时三类表都不存在，0 = 0 = 0 属于“无数据可对”，不是“对上了”。
            return Ok(ReconciliationRow::from_counts(0, 0, 0, now));
        };
        let row = sqlx::query(
            "SELECT \
             (SELECT count(*) FROM settlement_event) AS settlement_events, \
             (SELECT count(*) FROM round_record) AS round_records, \
             (SELECT count(*) FROM settlement_dead_letter WHERE resolved_at IS NULL) \
                 AS dead_letters_pending",
        )
        .fetch_one(pg)
        .await?;
        Ok(ReconciliationRow::from_counts(
            row.get::<i64, _>("settlement_events"),
            row.get::<i64, _>("round_records"),
            row.get::<i64, _>("dead_letters_pending"),
            now,
        ))
    }

    /// 后台对局列表，按开始时间倒序。
    pub async fn admin_list_matches(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<AdminMatchRow>, i64), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok((Vec::new(), 0));
        };
        let rows = sqlx::query(
            "SELECT match_id, game_id, match_type, winner_team, end_reason, seats_count, \
                    started_at, ended_at \
             FROM match_record ORDER BY started_at DESC LIMIT $1 OFFSET $2",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(pg)
        .await?;
        let total: i64 = sqlx::query_scalar("SELECT count(*) FROM match_record")
            .fetch_one(pg)
            .await?;
        let items = rows
            .iter()
            .map(|row| AdminMatchRow {
                match_id: row.get("match_id"),
                game_id: row.get("game_id"),
                match_type: row.get("match_type"),
                winner_team: row.get("winner_team"),
                end_reason: row.get("end_reason"),
                seats_count: row.get("seats_count"),
                started_at_ms: row.get::<i64, _>("started_at") as u64,
                ended_at_ms: row.get::<Option<i64>, _>("ended_at").map(|v| v as u64),
            })
            .collect();
        Ok((items, total))
    }

    /// 玩家统计；PG 未接时返回空表，`profile.stats` 保持契约里的空数组。
    pub async fn player_stats(&self, player_id: &str) -> Result<Vec<PlayerStatRow>, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(Vec::new());
        };
        let rows = sqlx::query(
            "SELECT game_id, rating, rating_games, placement_left, rank_level, \
                    rounds_total, wins, updated_at \
             FROM player_stat WHERE player_id = $1 ORDER BY game_id",
        )
        .bind(player_id)
        .fetch_all(pg)
        .await?;
        Ok(rows
            .iter()
            .map(|row| PlayerStatRow {
                game_id: row.get("game_id"),
                rating: row.get("rating"),
                rating_games: row.get("rating_games"),
                placement_left: row.get("placement_left"),
                rank_level: row.get("rank_level"),
                rounds_total: row.get("rounds_total"),
                wins: row.get("wins"),
                updated_at_ms: row.get::<i64, _>("updated_at") as u64,
            })
            .collect())
    }

    /// 排行榜：按 `(rating, rating_games)` 降序，积分相同时玩家 ID 升序稳定。
    pub async fn leaderboard(
        &self,
        game_id: &str,
        limit: i64,
    ) -> Result<Vec<LeaderboardRow>, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(Vec::new());
        };
        let rows = sqlx::query(
            "SELECT s.player_id, p.nickname, s.rating, s.rating_games, s.rank_level \
             FROM player_stat s JOIN player_profile p ON p.player_id = s.player_id \
             WHERE s.game_id = $1 AND s.rating_games > 0 AND p.status = 'active' \
             ORDER BY s.rating DESC, s.rating_games DESC, s.player_id ASC LIMIT $2",
        )
        .bind(game_id)
        .bind(limit)
        .fetch_all(pg)
        .await?;
        Ok(rows
            .iter()
            .map(|row| LeaderboardRow {
                player_id: row.get("player_id"),
                nickname: row.get("nickname"),
                rating: row.get("rating"),
                rating_games: row.get("rating_games"),
                rank_level: row.get("rank_level"),
            })
            .collect())
    }

    /// 玩家战绩摘要；按 `round_record.players` 里的 `player_id` 反查场次。
    pub async fn player_matches(
        &self,
        player_id: &str,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<PlayerMatchRow>, i64), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok((Vec::new(), 0));
        };
        const FILTER: &str = "EXISTS (SELECT 1 FROM round_record r \
             WHERE r.match_id = m.match_id \
               AND EXISTS (SELECT 1 FROM jsonb_array_elements(r.players) p \
                           WHERE p->>'player_id' = $1))";
        let rows = sqlx::query(&format!(
            "SELECT m.match_id, m.game_id, m.match_type, m.winner_team, m.end_reason, \
                    m.started_at, m.ended_at, \
                    (SELECT count(*) FROM round_record r2 WHERE r2.match_id = m.match_id) AS rounds, \
                    (SELECT (p->>'team')::smallint FROM round_record r3 \
                      CROSS JOIN LATERAL jsonb_array_elements(r3.players) p \
                      WHERE r3.match_id = m.match_id AND p->>'player_id' = $1 LIMIT 1) AS player_team \
             FROM match_record m WHERE {FILTER} \
             ORDER BY m.started_at DESC LIMIT $2 OFFSET $3"
        ))
        .bind(player_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pg)
        .await?;
        let total: i64 = sqlx::query_scalar(&format!(
            "SELECT count(*) FROM match_record m WHERE {FILTER}"
        ))
        .bind(player_id)
        .fetch_one(pg)
        .await?;
        let items = rows
            .iter()
            .map(|row| PlayerMatchRow {
                match_id: row.get("match_id"),
                game_id: row.get("game_id"),
                match_type: row.get("match_type"),
                winner_team: row.get("winner_team"),
                player_team: row.get("player_team"),
                end_reason: row.get("end_reason"),
                started_at_ms: row.get::<i64, _>("started_at") as u64,
                ended_at_ms: row.get::<Option<i64>, _>("ended_at").map(|v| v as u64),
                rounds: row.get("rounds"),
            })
            .collect();
        Ok((items, total))
    }

    pub async fn load_game_setting(&self) -> Result<Option<GameSetting>, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(None);
        };
        let row = sqlx::query(
            "SELECT game_id, display_name, enabled, modes::text AS modes_text, \
                    next_deal_ms, updated_at \
             FROM game_setting WHERE game_id = $1",
        )
        .bind(crate::admin::DEFAULT_GAME_ID)
        .fetch_optional(pg)
        .await?;
        Ok(row.map(|row| {
            let modes_text: String = row.get("modes_text");
            GameSetting {
                game_id: row.get("game_id"),
                display_name: row.get("display_name"),
                enabled: row.get("enabled"),
                modes: serde_json::from_str(&modes_text).unwrap_or_else(|_| {
                    vec!["casual".to_owned(), "ranked".to_owned(), "mixed".to_owned()]
                }),
                next_deal_ms: row.get::<i64, _>("next_deal_ms") as u64,
                updated_at_ms: row.get::<i64, _>("updated_at") as u64,
            }
        }))
    }

    pub async fn upsert_game_setting(&self, setting: &GameSetting) -> Result<(), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(());
        };
        let modes = serde_json::to_string(&setting.modes).unwrap_or_else(|_| "[]".to_owned());
        sqlx::query(
            "INSERT INTO game_setting \
             (game_id, display_name, enabled, modes, next_deal_ms, updated_at) \
             VALUES ($1, $2, $3, $4::text::jsonb, $5, $6) \
             ON CONFLICT (game_id) DO UPDATE SET \
               display_name = EXCLUDED.display_name, enabled = EXCLUDED.enabled, \
               modes = EXCLUDED.modes, next_deal_ms = EXCLUDED.next_deal_ms, \
               updated_at = EXCLUDED.updated_at",
        )
        .bind(&setting.game_id)
        .bind(&setting.display_name)
        .bind(setting.enabled)
        .bind(&modes)
        .bind(setting.next_deal_ms as i64)
        .bind(setting.updated_at_ms as i64)
        .execute(pg)
        .await?;
        Ok(())
    }

    pub async fn upsert_rule_version(&self, row: &RuleVersionRow) -> Result<(), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(());
        };
        sqlx::query(
            "INSERT INTO ruleset_registry \
             (version, ruleset_id, source_yaml, status, canary_percent, validation_json, \
              created_at_ms, updated_at_ms) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
             ON CONFLICT (version) DO UPDATE SET \
               ruleset_id = EXCLUDED.ruleset_id, source_yaml = EXCLUDED.source_yaml, \
               status = EXCLUDED.status, canary_percent = EXCLUDED.canary_percent, \
               validation_json = EXCLUDED.validation_json, \
               updated_at_ms = EXCLUDED.updated_at_ms",
        )
        .bind(&row.version)
        .bind(&row.ruleset_id)
        .bind(&row.source_yaml)
        .bind(&row.status)
        .bind(row.canary_percent)
        .bind(&row.validation_json)
        .bind(row.created_at_ms as i64)
        .bind(row.updated_at_ms as i64)
        .execute(pg)
        .await?;
        Ok(())
    }

    pub async fn load_rule_versions(&self) -> Result<Vec<RuleVersionRow>, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(Vec::new());
        };
        let rows = sqlx::query(
            "SELECT version, ruleset_id, source_yaml, status, canary_percent, \
                    validation_json, created_at_ms, updated_at_ms \
             FROM ruleset_registry \
             ORDER BY created_at_ms DESC, version ASC",
        )
        .fetch_all(pg)
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| RuleVersionRow {
                version: row.get("version"),
                ruleset_id: row.get("ruleset_id"),
                source_yaml: row.get("source_yaml"),
                status: row.get("status"),
                canary_percent: row.get::<i32, _>("canary_percent"),
                validation_json: row.get("validation_json"),
                created_at_ms: row.get::<i64, _>("created_at_ms") as u64,
                updated_at_ms: row.get::<i64, _>("updated_at_ms") as u64,
            })
            .collect())
    }

    pub async fn save_rule_deploy(&self, row: &RuleDeployRow) -> Result<(), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(());
        };
        sqlx::query(
            "INSERT INTO ruleset_deploy \
             (id, full_version, canary_version, canary_percent, previous_full, updated_at_ms) \
             VALUES ('current', $1, $2, $3, $4, $5) \
             ON CONFLICT (id) DO UPDATE SET \
               full_version = EXCLUDED.full_version, \
               canary_version = EXCLUDED.canary_version, \
               canary_percent = EXCLUDED.canary_percent, \
               previous_full = EXCLUDED.previous_full, \
               updated_at_ms = EXCLUDED.updated_at_ms",
        )
        .bind(&row.full_version)
        .bind(&row.canary_version)
        .bind(row.canary_percent)
        .bind(&row.previous_full)
        .bind(row.updated_at_ms as i64)
        .execute(pg)
        .await?;
        Ok(())
    }

    pub async fn load_rule_deploy(&self) -> Result<Option<RuleDeployRow>, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(None);
        };
        let row = sqlx::query(
            "SELECT full_version, canary_version, canary_percent, previous_full, updated_at_ms \
             FROM ruleset_deploy WHERE id = 'current'",
        )
        .fetch_optional(pg)
        .await?;
        Ok(row.map(|row| RuleDeployRow {
            full_version: row.get("full_version"),
            canary_version: row.get("canary_version"),
            canary_percent: row.get::<i32, _>("canary_percent"),
            previous_full: row.get("previous_full"),
            updated_at_ms: row.get::<i64, _>("updated_at_ms") as u64,
        }))
    }

    pub async fn insert_admin_audit(&self, audit: &AdminAudit) -> Result<(), sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(());
        };
        let detail = audit.detail.to_string();
        sqlx::query(
            "INSERT INTO admin_audit (audit_id, action, target, detail, actor, created_at) \
             VALUES ($1, $2, $3, $4::text::jsonb, $5, $6) \
             ON CONFLICT (audit_id) DO NOTHING",
        )
        .bind(&audit.audit_id)
        .bind(&audit.action)
        .bind(&audit.target)
        .bind(&detail)
        .bind(&audit.actor)
        .bind(audit.created_at_ms as i64)
        .execute(pg)
        .await?;
        Ok(())
    }

    pub async fn load_admin_audits(&self, limit: i64) -> Result<Vec<AdminAudit>, sqlx::Error> {
        let Some(pg) = &self.pg else {
            return Ok(Vec::new());
        };
        let rows = sqlx::query(
            "SELECT audit_id, action, target, detail::text AS detail_text, actor, created_at \
             FROM admin_audit ORDER BY created_at DESC LIMIT $1",
        )
        .bind(limit)
        .fetch_all(pg)
        .await?;
        Ok(rows
            .iter()
            .map(|row| {
                let detail_text: String = row.get("detail_text");
                AdminAudit {
                    audit_id: row.get("audit_id"),
                    action: row.get("action"),
                    target: row.get("target"),
                    actor: row.get("actor"),
                    detail: serde_json::from_str(&detail_text)
                        .unwrap_or_else(|_| serde_json::json!({})),
                    created_at_ms: row.get::<i64, _>("created_at") as u64,
                }
            })
            .collect())
    }

    /// 场次开始（`match_record`）。
    pub async fn insert_match(
        &self,
        match_id: &str,
        game_id: &str,
        match_type: &str,
        seats_count: u8,
        started_at_ms: u64,
    ) {
        let Some(pg) = &self.pg else { return };
        let sql = "INSERT INTO match_record \
             (match_id, game_id, match_type, seats_count, started_at) \
             VALUES ($1, $2, $3, $4, $5) \
             ON CONFLICT (match_id) DO NOTHING";
        if let Err(err) = sqlx::query(sql)
            .bind(match_id)
            .bind(game_id)
            .bind(match_type)
            .bind(i16::from(seats_count))
            .bind(started_at_ms as i64)
            .execute(pg)
            .await
        {
            eprintln!("[store] 写 match_record 失败：{err}");
        }
    }

    /// 场次终止（过 A / 安全上限 / 中止）。
    ///
    /// `players` 是 `(seat, player_id, team)` 快照。`human-ranked` 且不是 `aborted` 时，
    /// 同一事务里按 §5.13 v1 最小口径写 `player_stat`：胜方 `rating +1`、负方 `-1`，
    /// 平局不动 rating；所有登录座位 `rating_games +1`，胜方 `wins +1`，
    /// `rounds_total` 累加本场局数。`rank_level` / `placement_left` 在 v1 固定保持 0。
    pub async fn finish_match(
        &self,
        match_id: &str,
        winner_team: Option<u8>,
        end_reason: &str,
        ended_at_ms: u64,
        players: &[(u8, Option<String>, u8)],
    ) {
        let Some(pg) = &self.pg else { return };
        let mut last_err = None;
        for attempt in 1..=3u32 {
            match Self::write_match_end(pg, match_id, winner_team, end_reason, ended_at_ms, players)
                .await
            {
                Ok(()) => return,
                Err(err) => {
                    eprintln!("[store] 结束场次失败（第 {attempt}/3 次）：{err}");
                    last_err = Some(err);
                    if attempt < 3 {
                        tokio::time::sleep(std::time::Duration::from_millis(
                            50 * u64::from(attempt),
                        ))
                        .await;
                    }
                }
            }
        }
        eprintln!(
            "[store] 结束场次失败（已用尽重试，段位未更新）：{}",
            last_err.map(|e| e.to_string()).unwrap_or_default()
        );
    }

    async fn write_match_end(
        pg: &PgPool,
        match_id: &str,
        winner_team: Option<u8>,
        end_reason: &str,
        ended_at_ms: u64,
        players: &[(u8, Option<String>, u8)],
    ) -> Result<(), sqlx::Error> {
        let mut tx = pg.begin().await?;
        // 锁住场次行：重复的 MatchEnded（含提交结果不明的重试）看到 `ended_at`
        // 已落库就直接提交，避免 rating 被重复加减。
        let row = sqlx::query(
            "SELECT match_type, ended_at FROM match_record WHERE match_id = $1 FOR UPDATE",
        )
        .bind(match_id)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(row) = row else {
            tx.commit().await?;
            return Ok(());
        };
        let match_type: String = row.get("match_type");
        let already_ended: Option<i64> = row.get("ended_at");
        if already_ended.is_some() {
            tx.commit().await?;
            return Ok(());
        }
        sqlx::query(
            "UPDATE match_record \
             SET winner_team = $2, end_reason = $3, ended_at = $4 \
             WHERE match_id = $1",
        )
        .bind(match_id)
        .bind(winner_team.map(i16::from))
        .bind(end_reason)
        .bind(ended_at_ms as i64)
        .execute(&mut *tx)
        .await?;
        // 中止场次不写段位；只有排位真人场进统计。
        if match_type != "human-ranked" || end_reason == "aborted" {
            tx.commit().await?;
            return Ok(());
        }
        let rounds: i64 =
            sqlx::query_scalar("SELECT count(*) FROM round_record WHERE match_id = $1")
                .bind(match_id)
                .fetch_one(&mut *tx)
                .await?;
        let stat_sql = "INSERT INTO player_stat \
             (player_id, game_id, rating, rating_games, placement_left, rank_level, \
              rounds_total, wins, updated_at) \
             VALUES ($1, $2, $3, 1, 0, 0, $4, $5, $6) \
             ON CONFLICT (player_id, game_id) DO UPDATE SET \
              rating = player_stat.rating + EXCLUDED.rating, \
              rating_games = player_stat.rating_games + 1, \
              rounds_total = player_stat.rounds_total + EXCLUDED.rounds_total, \
              wins = player_stat.wins + EXCLUDED.wins, \
              updated_at = EXCLUDED.updated_at";
        for (_seat, player_id, team) in players {
            let Some(player_id) = player_id else { continue };
            let delta = rating_delta(winner_team, *team);
            let win = i32::from(winner_team == Some(*team));
            sqlx::query(stat_sql)
                .bind(player_id)
                .bind(crate::admin::DEFAULT_GAME_ID)
                .bind(delta)
                .bind(rounds)
                .bind(win)
                .bind(ended_at_ms as i64)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await
    }

    /// 一局落库：`settlement_event` 先插（结算事件计数，§6.6），再写 `round_record`，
    /// 两条在同一事务里，避免「有事件无战绩」的单边状态。
    pub async fn insert_round(&self, row: &RoundRow) {
        let Some(pg) = &self.pg else { return };
        let mut last_err = None;
        for attempt in 1..=3u32 {
            match Self::write_round(pg, row).await {
                Ok(()) => return,
                Err(err) => {
                    eprintln!("[store] 写结算记录失败（第 {attempt}/3 次）：{err}");
                    last_err = Some(err);
                    if attempt < 3 {
                        tokio::time::sleep(std::time::Duration::from_millis(
                            50 * u64::from(attempt),
                        ))
                        .await;
                    }
                }
            }
        }
        if let Err(err) = Self::dead_letter_round(pg, row).await {
            eprintln!(
                "[store] 死信写入失败（战绩将丢失，需要人工补偿）：{err}；原始错误：{}",
                last_err.map(|e| e.to_string()).unwrap_or_default()
            );
        }
    }

    async fn write_round(pg: &PgPool, row: &RoundRow) -> Result<(), sqlx::Error> {
        let settlement_id = settlement_id(&row.match_id, row.round_no);
        let players = players_json(&row.players);
        let levels = levels_json(&row.levels_after);
        let mut tx = pg.begin().await?;
        let event_sql = "INSERT INTO settlement_event \
             (settlement_id, match_id, round_no, created_at) VALUES ($1, $2, $3, $4) \
             ON CONFLICT (settlement_id) DO NOTHING";
        let round_sql = "INSERT INTO round_record \
             (match_id, round_no, players, result, levels_after, ruleset_version, \
              engine_version, interpreter_version, started_at, ended_at) \
             VALUES ($1, $2, $3::text::jsonb, $4::text::jsonb, $5::text::jsonb, $6, $7, $8, $9, $10) \
             ON CONFLICT (match_id, round_no) DO NOTHING";
        sqlx::query(event_sql)
            .bind(&settlement_id)
            .bind(&row.match_id)
            .bind(i32::from(row.round_no))
            .bind(row.ended_at_ms as i64)
            .execute(&mut *tx)
            .await?;
        sqlx::query(round_sql)
            .bind(&row.match_id)
            .bind(i32::from(row.round_no))
            .bind(players)
            .bind(&row.result_json)
            .bind(levels)
            .bind(&row.ruleset_version)
            .bind("")
            .bind("")
            .bind(row.started_at_ms as i64)
            .bind(row.ended_at_ms as i64)
            .execute(&mut *tx)
            .await?;
        tx.commit().await
    }

    async fn dead_letter_round(pg: &PgPool, row: &RoundRow) -> Result<(), sqlx::Error> {
        let settlement_id = settlement_id(&row.match_id, row.round_no);
        let payload = serde_json::json!({
            "matchId": row.match_id,
            "roundNo": row.round_no,
            "players": row.players,
            "ranks": row.ranks,
            "result": row.result_json,
            "levelsAfter": row.levels_after,
            "rulesetVersion": row.ruleset_version,
            "startedAt": row.started_at_ms,
            "endedAt": row.ended_at_ms,
        });
        let sql = "INSERT INTO settlement_dead_letter \
             (settlement_id, match_id, round_no, payload, failed_at, retries) \
             VALUES ($1, $2, $3, $4::text::jsonb, $5, 1) \
             ON CONFLICT (settlement_id) DO UPDATE SET \
              payload = EXCLUDED.payload, failed_at = EXCLUDED.failed_at, \
              retries = settlement_dead_letter.retries + 1, resolved_at = NULL";
        sqlx::query(sql)
            .bind(&settlement_id)
            .bind(&row.match_id)
            .bind(i32::from(row.round_no))
            .bind(payload.to_string())
            .bind(row.ended_at_ms as i64)
            .execute(pg)
            .await?;
        eprintln!("[store] 结算已转死信：{settlement_id}（等待补偿巡检）");
        Ok(())
    }

    /// 动作流落 Redis（`room:{matchId}:actions` Stream，§6.5）。
    pub async fn append_actions(&self, match_id: &str, lines: &[String]) {
        let Some(mut conn) = self.redis.clone() else {
            return;
        };
        let key = actions_key(match_id);

        for line in lines {
            let result = redis::cmd("XADD")
                .arg(&key)
                .arg("MAXLEN")
                .arg("~")
                .arg(self.actions_max_len)
                .arg("*")
                .arg("line")
                .arg(line)
                .query_async::<()>(&mut conn)
                .await;
            if let Err(err) = result {
                eprintln!("[store] 写动作流失败：{err}");
                return;
            }
        }
    }

    /// 房间快照（`room:{matchId}:snapshot`，带 TTL）。
    pub async fn put_snapshot(&self, match_id: &str, snapshot_json: &str) {
        let Some(mut conn) = self.redis.clone() else {
            return;
        };
        let key = snapshot_key(match_id);

        for attempt in 1..=3u32 {
            let result = redis::cmd("SET")
                .arg(&key)
                .arg(snapshot_json)
                .arg("PX")
                .arg(self.snapshot_ttl_ms as i64)
                .query_async::<()>(&mut conn)
                .await;
            match result {
                Ok(()) => return,
                Err(err) if attempt < 3 => {
                    eprintln!("[store] 写房间快照失败（第 {attempt}/3 次，将重试）：{err}");
                    tokio::time::sleep(std::time::Duration::from_millis(50 * u64::from(attempt)))
                        .await;
                }
                Err(err) => {
                    eprintln!("[store] 写房间快照失败（已用尽重试）：{err}");
                    return;
                }
            }
        }
    }

    /// 匹配队列镜像：入队/刷新分数（`match:queue:{gameId}` zset）。
    pub async fn queue_upsert(&self, game_id: &str, mode: &str, ticket: &str, now_ms: u64) {
        let Some(mut conn) = self.redis.clone() else {
            return;
        };
        let key = queue_key(game_id);
        let member = format!("{mode}:{ticket}");

        let result = redis::cmd("ZADD")
            .arg(&key)
            .arg(now_ms as i64)
            .arg(&member)
            .query_async::<()>(&mut conn)
            .await;
        if let Err(err) = result {
            eprintln!("[store] 写匹配队列失败：{err}");
        }
    }

    /// 出队（取消 / 已撮合）。
    pub async fn queue_remove(&self, game_id: &str, mode: &str, ticket: &str) {
        let Some(mut conn) = self.redis.clone() else {
            return;
        };
        let key = queue_key(game_id);
        let member = format!("{mode}:{ticket}");

        let result = redis::cmd("ZREM")
            .arg(&key)
            .arg(&member)
            .query_async::<()>(&mut conn)
            .await;
        if let Err(err) = result {
            eprintln!("[store] 清匹配队列失败：{err}");
        }
    }
}

async fn apply_schema(pool: &PgPool) -> Result<(), sqlx::Error> {
    // `CREATE TABLE IF NOT EXISTS` 本身不是并发安全的：两个进程同时首启时，
    // 会撞 `pg_type_typname_nsp_index`，后到的那个直接降级成不落库。
    // 用事务级 advisory lock 把建表串行化，锁随 commit/rollback 自动释放。
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(0x6766_5F73_6368_6D65_i64)
        .execute(&mut *tx)
        .await?;
    for statement in SCHEMA_SQL.split(';') {
        let statement = statement.trim();
        // 只有注释的片段（文件头的说明）直接跳过；带注释的正文交给 PG 自己吃掉。
        let comment_only = statement
            .lines()
            .all(|line| line.trim().is_empty() || line.trim_start().starts_with("--"));
        if statement.is_empty() || comment_only {
            continue;
        }
        sqlx::query(statement).execute(&mut *tx).await?;
    }
    tx.commit().await
}

fn profile_from_row(row: &sqlx::postgres::PgRow) -> Profile {
    Profile {
        player_id: row.get("player_id"),
        phone_hash: row.get("phone_hash"),
        phone_tail4: row.get("phone_tail4"),
        nickname: row.get("nickname"),
        created_at_ms: row.get::<i64, _>("created_at") as u64,
        status: row.get("status"),
    }
}

/// `settlement_event.settlement_id`：`{matchId}:{roundNo}` 足够唯一且可人工核对。
pub fn settlement_id(match_id: &str, round_no: u16) -> String {
    format!("{match_id}:{round_no}")
}

/// `round_record.players`：`[{seat, player_id, rank, team}]`，未登录座位 `player_id` 为 null。
pub fn players_json(players: &[RoundPlayerRow]) -> String {
    let items: Vec<String> = players
        .iter()
        .map(|player| {
            let player_id = match &player.player_id {
                Some(id) => serde_json::Value::String(id.clone()).to_string(),
                None => "null".to_owned(),
            };
            format!(
                "{{\"seat\":{},\"player_id\":{player_id},\"rank\":{},\"team\":{}}}",
                player.seat, player.rank, player.team
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

/// `levels_after`：按队伍序号升序的 u8 数组（§5.8）。
pub fn levels_json(levels: &[u8]) -> String {
    let items: Vec<String> = levels.iter().map(u8::to_string).collect();
    format!("[{}]", items.join(","))
}

/// 动作流一行：字段与回放包 `actions.jsonl` 同构（`tsMs` 用房间虚拟时钟）。
pub fn action_line(match_id: &str, record: &ActionRecord) -> String {
    let (kind, payload) = match &record.action {
        Action::Play { cards } => {
            let cards: Vec<String> = cards.iter().map(u16::to_string).collect();
            ("play", format!("{{\"cards\":[{}]}}", cards.join(",")))
        }
        Action::Pass => ("pass", "{}".to_owned()),
        Action::TributeReturn { card } => ("tribute-return", format!("{{\"card\":{card}}}")),
    };
    format!(
        "{{\"matchId\":{},\"seatSeq\":{},\"roomSeq\":{},\"roundNo\":{},\"seat\":{},\
         \"requestId\":\"{}\",\"kind\":\"{kind}\",\"payload\":{payload},\"tsMs\":{}}}",
        serde_json::Value::String(match_id.to_owned()),
        record.seat_seq,
        record.room_seq,
        record.round_no,
        record.seat,
        record.request_id,
        record.ts_ms
    )
}

pub fn snapshot_key(match_id: &str) -> String {
    format!("room:{match_id}:snapshot")
}

pub fn actions_key(match_id: &str) -> String {
    format!("room:{match_id}:actions")
}

pub fn queue_key(game_id: &str) -> String {
    format!("match:queue:{game_id}")
}

/// v1 最小段位口径（§5.13）：胜方 +1、负方 -1，平局 0。
pub fn rating_delta(winner_team: Option<u8>, team: u8) -> i32 {
    match winner_team {
        Some(winner) if winner == team => 1,
        Some(_) => -1,
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rating_moves_one_point_for_decided_match_only() {
        assert_eq!(rating_delta(Some(0), 0), 1);
        assert_eq!(rating_delta(Some(0), 1), -1);
        assert_eq!(rating_delta(None, 0), 0);
        assert_eq!(rating_delta(None, 1), 0);
    }

    fn record(room_seq: u64, action: Action) -> ActionRecord {
        ActionRecord {
            seat_seq: 3,
            room_seq,
            round_no: 2,
            seat: 1,
            request_id: 42,
            action,
            ts_ms: 1234,
        }
    }

    #[test]
    fn settlement_id_is_match_plus_round() {
        assert_eq!(settlement_id("m-1", 3), "m-1:3");
    }

    #[test]
    fn players_json_keeps_null_for_anonymous_seat() {
        let rows = [
            RoundPlayerRow {
                seat: 0,
                player_id: Some("p-1".to_owned()),
                rank: 1,
                team: 0,
            },
            RoundPlayerRow {
                seat: 2,
                player_id: None,
                rank: 4,
                team: 0,
            },
        ];
        let json = players_json(&rows);
        assert_eq!(
            json,
            r#"[{"seat":0,"player_id":"p-1","rank":1,"team":0},{"seat":2,"player_id":null,"rank":4,"team":0}]"#
        );
        assert!(serde_json::from_str::<serde_json::Value>(&json).is_ok());
    }

    #[test]
    fn action_line_matches_replay_package_shape() {
        let line = action_line("m-1", &record(9, Action::Play { cards: vec![3, 7] }));
        let value: serde_json::Value = serde_json::from_str(&line).expect("必须是合法 JSON");
        assert_eq!(value["matchId"], "m-1");
        assert_eq!(value["roomSeq"], 9);
        assert_eq!(value["roundNo"], 2);
        assert_eq!(value["seat"], 1);
        assert_eq!(value["requestId"], "42");
        assert_eq!(value["kind"], "play");
        assert_eq!(value["payload"]["cards"], serde_json::json!([3, 7]));
        assert_eq!(value["tsMs"], 1234);

        let pass = action_line("m-1", &record(10, Action::Pass));
        let value: serde_json::Value = serde_json::from_str(&pass).unwrap();
        assert_eq!(value["kind"], "pass");
        assert_eq!(value["payload"], serde_json::json!({}));
    }

    #[test]
    fn redis_keys_follow_design() {
        assert_eq!(snapshot_key("m-9"), "room:m-9:snapshot");
        assert_eq!(actions_key("m-9"), "room:m-9:actions");
        assert_eq!(queue_key("guandan"), "match:queue:guandan");
        assert_eq!(levels_json(&[2, 5]), "[2,5]");
    }

    #[test]
    fn disabled_store_is_noop() {
        let store = Store::disabled();
        assert!(!store.enabled());
    }

    #[test]
    fn reconciliation_balances_counts_and_reports_difference() {
        let ok = ReconciliationRow::from_counts(10, 9, 1, 1);
        assert_eq!(ok.difference, 0);
        assert!(ok.balanced, "成功 9 + 待补死信 1 = 事件 10 应视为对上");

        let missing = ReconciliationRow::from_counts(10, 8, 1, 1);
        assert_eq!(missing.difference, 1);
        assert!(!missing.balanced, "少一局必须报差异，不能四舍五入放过");

        let duplicate = ReconciliationRow::from_counts(9, 10, 0, 1);
        assert_eq!(duplicate.difference, -1);
        assert!(!duplicate.balanced, "多写一局同样是差异");
    }
}
