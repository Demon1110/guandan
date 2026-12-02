//! 落库的实库冒烟：只有给了 `GF_TEST_DATABASE_URL` / `GF_TEST_REDIS_URL` 才跑。
//!
//! 本机与 CI 默认都没有 PG/Redis，所以这里必须「缺环境即跳过」，不能变成
//! 一条只能靠人工记忆的 `#[ignore]`。跑法：
//!
//! ```powershell
//! $env:GF_TEST_DATABASE_URL="postgres://gf:gf@127.0.0.1:5432/gf"
//! $env:GF_TEST_REDIS_URL="redis://127.0.0.1:6379"
//! cargo test --test store_live -- --nocapture
//! ```

use gf_server::store::{RuleDeployRow, RuleVersionRow};
use gf_server::Store;

fn pg_url() -> Option<String> {
    std::env::var("GF_TEST_DATABASE_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
}

fn redis_url() -> Option<String> {
    std::env::var("GF_TEST_REDIS_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
}

#[tokio::test]
async fn settlement_lands_in_pg_and_redis_when_configured() {
    let Some(pg) = pg_url() else {
        eprintln!("跳过：未设置 GF_TEST_DATABASE_URL");
        return;
    };
    let store = Store::connect(Some(&pg), redis_url().as_deref()).await;
    assert!(store.enabled(), "给了连接串却两侧都没连上");

    let match_id = format!("m-test-{}", std::process::id());
    store
        .insert_match(&match_id, "guandan", "human-casual", 4, 1_700_000_000_000)
        .await;

    let row = gf_server::RoundRow {
        match_id: match_id.clone(),
        round_no: 1,
        players: vec![
            gf_server::RoundPlayerRow {
                seat: 0,
                player_id: Some("p-1".to_owned()),
                rank: 1,
                team: 0,
            },
            gf_server::RoundPlayerRow {
                seat: 1,
                player_id: None,
                rank: 2,
                team: 1,
            },
            gf_server::RoundPlayerRow {
                seat: 2,
                player_id: Some("p-2".to_owned()),
                rank: 3,
                team: 0,
            },
            gf_server::RoundPlayerRow {
                seat: 3,
                player_id: None,
                rank: 4,
                team: 1,
            },
        ],
        ranks: vec![0, 1, 2, 3],
        result_json: r#"{"roundNo":1}"#.to_owned(),
        levels_after: vec![2, 2],
        ruleset_version: "guandan-classic-1.0.0".to_owned(),
        started_at_ms: 1_700_000_000_000,
        ended_at_ms: 1_700_000_120_000,
    };
    let actions = vec!["{\"kind\":\"pass\"}".to_owned()];
    // 直接走 `Store` 的公开方法与 App 的事件路径同构，避免测试复制一遍补玩家的逻辑。
    store.insert_round(&row).await;
    store.append_actions(&match_id, &actions).await;
    store.put_snapshot(&match_id, r#"{"roomSeq":3}"#).await;
    store.queue_upsert("guandan", "casual", "t-1", 1).await;
    store.queue_remove("guandan", "casual", "t-1").await;

    // 读回：`round_record` 与 `settlement_event` 必须成对出现。
    let pool = sqlx::PgPool::connect(&pg).await.expect("回读连接失败");
    let rounds: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM round_record WHERE match_id = $1 AND round_no = 1",
    )
    .bind(&match_id)
    .fetch_one(&pool)
    .await
    .expect("查 round_record 失败");
    assert_eq!(rounds, 1, "一局应恰好落一行");
    let events: i64 =
        sqlx::query_scalar("SELECT count(*) FROM settlement_event WHERE settlement_id = $1")
            .bind(format!("{match_id}:1"))
            .fetch_one(&pool)
            .await
            .expect("查 settlement_event 失败");
    assert_eq!(events, 1, "结算事件应与战绩同事务写入");
    // 幂等：再写一次不应多出行。
    store.insert_round(&row).await;
    let rounds_again: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM round_record WHERE match_id = $1 AND round_no = 1",
    )
    .bind(&match_id)
    .fetch_one(&pool)
    .await
    .expect("复查 round_record 失败");
    assert_eq!(rounds_again, 1, "重复落库必须被 ON CONFLICT 吃掉");
    // jsonb 直接解到 `serde_json::Value` 要 sqlx 的 `json` feature；这里取 text 再解析，
    // 既少一个 feature，也顺便验证「库里存的确实是合法 JSON 文本」。
    let players_text: String = sqlx::query_scalar(
        "SELECT players::text FROM round_record WHERE match_id = $1 AND round_no = 1",
    )
    .bind(&match_id)
    .fetch_one(&pool)
    .await
    .expect("查 players 失败");
    let players: serde_json::Value =
        serde_json::from_str(&players_text).expect("players 必须是合法 JSON");
    assert_eq!(players.as_array().map(Vec::len), Some(4));
    assert_eq!(players[0]["rank"], 1);

    // 测试库是共享的，按本场 ID 收尾，避免每跑一次留一份假战绩。
    let _ = sqlx::query("DELETE FROM settlement_event WHERE settlement_id = $1")
        .bind(format!("{match_id}:1"))
        .execute(&pool)
        .await;
    let _ = sqlx::query("DELETE FROM round_record WHERE match_id = $1")
        .bind(&match_id)
        .execute(&pool)
        .await;
    let _ = sqlx::query("DELETE FROM match_record WHERE match_id = $1")
        .bind(&match_id)
        .execute(&pool)
        .await;
}

/// 账号主数据与会话表：建档幂等、显式注册冲突、refresh 轮换、撤销表回读。
#[tokio::test]
async fn account_state_roundtrips_through_pg_when_configured() {
    let Some(pg) = pg_url() else {
        eprintln!("跳过：未设置 GF_TEST_DATABASE_URL");
        return;
    };
    let store = Store::connect(Some(&pg), None).await;
    assert!(store.pg_enabled(), "给了连接串却没连上 PG");
    let now = 1_700_000_000_000u64;
    let tag = format!("{}", std::process::id());
    let phone_a = format!("live-a-{tag}");
    let phone_b = format!("live-b-{tag}");

    let first = store
        .find_or_create_profile(&phone_a, "1234", now, "p-00000001")
        .await
        .expect("首登建档");
    assert_eq!(first.player_id, "p-00000001");
    let again = store
        .find_or_create_profile(&phone_a, "1234", now + 1, "p-00000002")
        .await
        .expect("重复登录");
    assert_eq!(again.player_id, first.player_id, "同一手机号必须复用档案");

    let conflict = store
        .create_profile(&phone_a, "1234", now, "p-00000003")
        .await
        .expect("冲突查询");
    assert!(conflict.is_none(), "已注册手机号显式注册必须返回冲突");
    let created = store
        .create_profile(&phone_b, "5678", now, "p-00000004")
        .await
        .expect("显式注册")
        .expect("新手机号必须建档");
    assert_eq!(created.player_id, "p-00000004");

    let old_hash = format!("refresh-old-{tag}");
    let new_hash = format!("refresh-new-{tag}");
    store
        .insert_refresh_token(&old_hash, &first.player_id, now + 1_000, now)
        .await
        .expect("写 refresh");
    store
        .rotate_refresh_token(
            &old_hash,
            &new_hash,
            &first.player_id,
            now + 20_000,
            now + 1,
        )
        .await
        .expect("轮换 refresh");
    let tokens = store
        .load_refresh_tokens(now + 2)
        .await
        .expect("读 refresh");
    assert!(tokens
        .iter()
        .any(|(hash, player_id, _)| hash == &new_hash && player_id == &first.player_id));
    assert!(
        !tokens.iter().any(|(hash, _, _)| hash == &old_hash),
        "轮换后旧行必须删除"
    );
    assert!(
        store
            .rotate_refresh_token(&old_hash, "x", &first.player_id, now + 3_000, now + 2)
            .await
            .is_err(),
        "旧 refresh 不能再轮换"
    );

    store
        .insert_access_revocation(&format!("access-{tag}"), now + 100)
        .await
        .expect("写撤销");
    let revoked = store.load_access_revocations(now).await.expect("读撤销");
    assert!(revoked
        .iter()
        .any(|(hash, _)| hash == &format!("access-{tag}")));
    assert!(
        !store
            .load_access_revocations(now + 200)
            .await
            .expect("读过期撤销")
            .iter()
            .any(|(hash, _)| hash == &format!("access-{tag}")),
        "过期撤销不应回灌"
    );

    // 收尾，避免测试库累积行（失败也不影响其它断言）。
    let pool = sqlx::PgPool::connect(&pg).await.expect("清理连接失败");
    let _ = sqlx::query("DELETE FROM player_refresh_token WHERE player_id = $1")
        .bind(&first.player_id)
        .execute(&pool)
        .await;
    for phone in [&phone_a, &phone_b] {
        let _ = sqlx::query("DELETE FROM player_profile WHERE phone_hash = $1")
            .bind(phone)
            .execute(&pool)
            .await;
    }
    let _ = sqlx::query("DELETE FROM access_revocation WHERE token_hash = $1")
        .bind(format!("access-{tag}"))
        .execute(&pool)
        .await;
}

/// 规则表与排位结算：在独立 schema 里跑，避免碰测试库的 `ruleset_deploy` 单例。
#[tokio::test]
async fn rules_and_ranked_settlement_roundtrip_in_isolated_schema() {
    let Some(pg) = pg_url() else {
        eprintln!("跳过：未设置 GF_TEST_DATABASE_URL");
        return;
    };
    let tag = format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("系统时间早于 1970")
            .as_millis()
    );
    let schema = format!("gf_live_{}", tag.replace('-', "_"));
    let admin = sqlx::PgPool::connect(&pg)
        .await
        .expect("建 schema 连接失败");
    sqlx::query(&format!("CREATE SCHEMA {schema}"))
        .execute(&admin)
        .await
        .expect("建隔离 schema 失败");
    let sep = if pg.contains('?') { '&' } else { '?' };
    let scoped = format!("{pg}{sep}options=-c%20search_path%3D{schema}");
    let store = Store::connect(Some(&scoped), None).await;
    assert!(store.pg_enabled(), "隔离 schema 下建表失败");

    let pool = store.pg_pool().expect("PG 句柄");
    let registry: Option<String> =
        sqlx::query_scalar("SELECT to_regclass('ruleset_registry')::text")
            .fetch_one(&pool)
            .await
            .expect("查 ruleset_registry 失败");
    assert_eq!(registry.as_deref(), Some("ruleset_registry"));
    let deploy_table: Option<String> =
        sqlx::query_scalar("SELECT to_regclass('ruleset_deploy')::text")
            .fetch_one(&pool)
            .await
            .expect("查 ruleset_deploy 失败");
    assert_eq!(deploy_table.as_deref(), Some("ruleset_deploy"));

    let now = 1_700_000_000_000u64;
    let player_a = format!("p-live-a-{tag}");
    let player_b = format!("p-live-b-{tag}");
    store
        .create_profile(&format!("live-a-{tag}"), "8001", now, &player_a)
        .await
        .expect("建档 A")
        .expect("A 应新建");
    store
        .create_profile(&format!("live-b-{tag}"), "8002", now, &player_b)
        .await
        .expect("建档 B")
        .expect("B 应新建");

    let match_id = format!("m-live-ranked-{tag}");
    store
        .insert_match(&match_id, "guandan", "human-ranked", 4, now)
        .await;
    let row = gf_server::RoundRow {
        match_id: match_id.clone(),
        round_no: 1,
        players: vec![
            gf_server::RoundPlayerRow {
                seat: 0,
                player_id: Some(player_a.clone()),
                rank: 1,
                team: 0,
            },
            gf_server::RoundPlayerRow {
                seat: 1,
                player_id: Some(player_b.clone()),
                rank: 2,
                team: 1,
            },
            gf_server::RoundPlayerRow {
                seat: 2,
                player_id: None,
                rank: 3,
                team: 0,
            },
            gf_server::RoundPlayerRow {
                seat: 3,
                player_id: None,
                rank: 4,
                team: 1,
            },
        ],
        ranks: vec![0, 1, 2, 3],
        result_json: r#"{"roundNo":1}"#.to_owned(),
        levels_after: vec![2, 2],
        ruleset_version: "guandan-classic-1.0.0".to_owned(),
        started_at_ms: now,
        ended_at_ms: now + 120_000,
    };
    store.insert_round(&row).await;
    let players_snapshot = vec![
        (0, Some(player_a.clone()), 0),
        (1, Some(player_b.clone()), 1),
        (2, None, 0),
        (3, None, 1),
    ];
    store
        .finish_match(
            &match_id,
            Some(0),
            "finished",
            now + 120_000,
            &players_snapshot,
        )
        .await;

    let stats_a = store.player_stats(&player_a).await.expect("读 A 统计");
    assert_eq!(stats_a.len(), 1);
    assert_eq!(stats_a[0].rating, 1, "胜方 rating +1");
    assert_eq!(stats_a[0].rating_games, 1);
    assert_eq!(stats_a[0].rounds_total, 1);
    assert_eq!(stats_a[0].wins, 1);
    let stats_b = store.player_stats(&player_b).await.expect("读 B 统计");
    assert_eq!(stats_b[0].rating, -1, "负方 rating -1");
    assert_eq!(stats_b[0].wins, 0);

    let board = store.leaderboard("guandan", 10).await.expect("读排行榜");
    assert_eq!(board.len(), 2);
    assert_eq!(board[0].player_id, player_a, "胜方应排在首位");
    assert_eq!(board[0].rating, 1);
    assert_eq!(board[0].rating_games, 1);

    let (matches, total) = store
        .player_matches(&player_a, 10, 0)
        .await
        .expect("读战绩");
    assert_eq!(total, 1);
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].match_id, match_id);
    assert_eq!(matches[0].winner_team, Some(0));
    assert_eq!(matches[0].player_team, Some(0), "JSONB 子查询要能解出队伍");
    assert_eq!(matches[0].rounds, 1);
    assert_eq!(matches[0].end_reason.as_deref(), Some("finished"));

    // 重复 MatchEnded 必须被 ended_at 幂等挡住，rating/局数不能再涨。
    store
        .finish_match(
            &match_id,
            Some(0),
            "finished",
            now + 121_000,
            &players_snapshot,
        )
        .await;
    let stats_again = store.player_stats(&player_a).await.expect("复查 A 统计");
    assert_eq!(stats_again[0].rating, 1);
    assert_eq!(stats_again[0].rating_games, 1);
    assert_eq!(stats_again[0].rounds_total, 1);
    assert_eq!(stats_again[0].wins, 1);

    // 中止的排位场只落场次，不改段位。
    let aborted = format!("m-live-aborted-{tag}");
    store
        .insert_match(&aborted, "guandan", "human-ranked", 4, now + 200_000)
        .await;
    store
        .finish_match(&aborted, None, "aborted", now + 201_000, &players_snapshot)
        .await;
    let stats_after_abort = store.player_stats(&player_a).await.expect("读中止后统计");
    assert_eq!(stats_after_abort[0].rating, 1);
    assert_eq!(stats_after_abort[0].rating_games, 1);

    let version = format!("live-rules-{tag}");
    let created = now + 300_000;
    let rule = RuleVersionRow {
        version: version.clone(),
        ruleset_id: "guandan".to_owned(),
        source_yaml: "rulesetId: guandan\nseats: ...\n".to_owned(),
        status: "draft".to_owned(),
        canary_percent: 0,
        validation_json: serde_json::json!({
            "ranLevels": [1, 2],
            "findings": [],
            "canaryEligible": false
        })
        .to_string(),
        created_at_ms: created,
        updated_at_ms: created,
    };
    store.upsert_rule_version(&rule).await.expect("写规则草稿");
    let versions = store.load_rule_versions().await.expect("读规则列表");
    assert_eq!(versions.len(), 1);
    assert_eq!(versions[0].version, version);
    assert_eq!(versions[0].status, "draft");
    assert_eq!(versions[0].created_at_ms, created);

    // 更新不回写 created_at；灰度比例和状态要原样落库。
    let updated = RuleVersionRow {
        status: "canary".to_owned(),
        canary_percent: 10,
        source_yaml: "rulesetId: guandan\nseats: ...\n# v2\n".to_owned(),
        validation_json: serde_json::json!({
            "ranLevels": [1, 2, 3, 4],
            "findings": [],
            "canaryEligible": true
        })
        .to_string(),
        updated_at_ms: created + 1,
        ..rule
    };
    store
        .upsert_rule_version(&updated)
        .await
        .expect("更新规则状态");
    let versions = store.load_rule_versions().await.expect("复查规则列表");
    assert_eq!(versions[0].status, "canary");
    assert_eq!(versions[0].canary_percent, 10);
    assert_eq!(versions[0].created_at_ms, created, "created_at 不能被覆盖");
    assert_eq!(versions[0].updated_at_ms, created + 1);

    let deploy = RuleDeployRow {
        full_version: Some(version.clone()),
        canary_version: Some(version.clone()),
        canary_percent: 10,
        previous_full: Some("guandan-classic-1.0.0".to_owned()),
        updated_at_ms: created + 2,
    };
    store.save_rule_deploy(&deploy).await.expect("写发布态");
    let loaded = store
        .load_rule_deploy()
        .await
        .expect("读发布态")
        .expect("发布态应存在");
    assert_eq!(loaded.full_version.as_deref(), Some(version.as_str()));
    assert_eq!(loaded.canary_version.as_deref(), Some(version.as_str()));
    assert_eq!(loaded.canary_percent, 10);
    assert_eq!(
        loaded.previous_full.as_deref(),
        Some("guandan-classic-1.0.0")
    );

    let cleared = RuleDeployRow {
        updated_at_ms: created + 3,
        ..RuleDeployRow::default()
    };
    store.save_rule_deploy(&cleared).await.expect("清空发布态");
    let loaded = store
        .load_rule_deploy()
        .await
        .expect("复查发布态")
        .expect("固定行应仍在");
    assert_eq!(loaded.full_version, None);
    assert_eq!(loaded.canary_version, None);
    assert_eq!(loaded.canary_percent, 0);
    assert_eq!(loaded.previous_full, None);

    // 审计详情是 JSONB，真实库里要能原样解回对象。
    let audit = gf_server::admin::AdminAudit {
        audit_id: format!("audit-live-{tag}"),
        action: "ruleset.promote".to_owned(),
        target: version.clone(),
        actor: "live-test".to_owned(),
        detail: serde_json::json!({
            "version": version,
            "from": "canary",
            "to": "full",
            "canaryPercent": 10
        }),
        created_at_ms: created + 4,
    };
    store.insert_admin_audit(&audit).await.expect("写审计");
    let audits = store.load_admin_audits(10).await.expect("读审计");
    let saved = audits
        .iter()
        .find(|row| row.audit_id == audit.audit_id)
        .expect("审计应能读回");
    assert_eq!(saved.action, "ruleset.promote");
    assert_eq!(saved.detail["from"], "canary");
    assert_eq!(saved.detail["to"], "full");

    // 人工改分只动 rating；场次、胜场保持原值。
    let adjusted = store
        .adjust_player_rating(&player_a, "guandan", 30, created + 5)
        .await
        .expect("人工改分")
        .expect("接了 PG 应返回结果");
    assert_eq!(adjusted.0, Some(1), "改前应读到排位结算后的 1 分");
    assert_eq!(adjusted.1, 31);
    let stats_adjusted = store.player_stats(&player_a).await.expect("读改分后统计");
    assert_eq!(stats_adjusted[0].rating, 31);
    assert_eq!(stats_adjusted[0].rating_games, 1, "人工改分不能伪造场次");
    assert_eq!(stats_adjusted[0].wins, 1, "人工改分不能改胜场");

    // 没有统计行的账号可以按 0 分起算补一条。
    let player_c = format!("p-live-c-{tag}");
    store
        .create_profile(&format!("live-c-{tag}"), "8003", now, &player_c)
        .await
        .expect("建档 C")
        .expect("C 应新建");
    let inserted = store
        .adjust_player_rating(&player_c, "guandan", 5, created + 6)
        .await
        .expect("无统计行改分")
        .expect("接了 PG 应返回结果");
    assert_eq!(inserted.0, None);
    assert_eq!(inserted.1, 5);
    let stats_c = store.player_stats(&player_c).await.expect("读 C 统计");
    assert_eq!(stats_c[0].rating, 5);
    assert_eq!(stats_c[0].rating_games, 0);

    // 死信：直接造一条 payload，重试应重建 round_record 并标记 resolved_at。
    let dead_id = format!("{match_id}:2");
    let dead_payload = serde_json::json!({
        "matchId": match_id.clone(),
        "roundNo": 2,
        "players": [
            {"seat": 0, "player_id": player_a.clone(), "rank": 1, "team": 0},
            {"seat": 1, "player_id": player_b.clone(), "rank": 2, "team": 1},
            {"seat": 2, "player_id": null, "rank": 3, "team": 0},
            {"seat": 3, "player_id": null, "rank": 4, "team": 1}
        ],
        "ranks": [0, 1, 2, 3],
        "result": "{\"roundNo\":2}",
        "levelsAfter": [2, 2],
        "rulesetVersion": "guandan-classic-1.0.0",
        "startedAt": now + 120_000,
        "endedAt": now + 240_000
    });
    sqlx::query(
        "INSERT INTO settlement_dead_letter \
         (settlement_id, match_id, round_no, payload, failed_at, retries) \
         VALUES ($1, $2, 2, $3::jsonb, $4, 3)",
    )
    .bind(&dead_id)
    .bind(&match_id)
    .bind(dead_payload.to_string())
    .bind((now + 240_000) as i64)
    .execute(&pool)
    .await
    .expect("造死信");

    let (dead_items, dead_total) = store
        .admin_list_dead_letters(false, 20, 0)
        .await
        .expect("列死信");
    assert_eq!(dead_total, 1);
    assert_eq!(dead_items.len(), 1);
    assert_eq!(dead_items[0].settlement_id, dead_id);
    assert_eq!(dead_items[0].payload["roundNo"], 2);

    let retried = store
        .retry_dead_letter(&dead_id, now + 250_000)
        .await
        .expect("重试死信");
    assert_eq!(
        retried,
        gf_server::store::DeadLetterRetryOutcome::Retried { round_no: 2 }
    );
    let resolved: Option<i64> = sqlx::query_scalar(
        "SELECT resolved_at FROM settlement_dead_letter WHERE settlement_id = $1",
    )
    .bind(&dead_id)
    .fetch_one(&pool)
    .await
    .expect("读死信状态");
    assert!(resolved.is_some(), "成功后必须写 resolved_at");
    let rounds_now: i64 =
        sqlx::query_scalar("SELECT count(*) FROM round_record WHERE match_id = $1")
            .bind(&match_id)
            .fetch_one(&pool)
            .await
            .expect("读局记录数");
    assert_eq!(rounds_now, 2, "死信重试应补出第 2 局");

    let again = store
        .retry_dead_letter(&dead_id, now + 260_000)
        .await
        .expect("再次重试");
    assert_eq!(
        again,
        gf_server::store::DeadLetterRetryOutcome::AlreadyResolved,
        "已解决死信不能重复补写"
    );

    drop(pool);
    drop(store);
    sqlx::query(&format!("DROP SCHEMA {schema} CASCADE"))
        .execute(&admin)
        .await
        .expect("清理隔离 schema 失败");
    let remaining: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_namespace WHERE nspname = $1")
        .bind(&schema)
        .fetch_one(&admin)
        .await
        .expect("复查 schema 失败");
    assert_eq!(remaining, 0, "隔离 schema 必须清理干净");
}
