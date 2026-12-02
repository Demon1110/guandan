//! 运营后台接口的最小 HTTP 行为测试：令牌鉴权、用户启停、玩法配置。
//!
//! 不依赖 PG：用户列表走 `Auth` 内存档案，配置走 `AdminState` 热缓存。

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use gf_server::{App, ServerConfig, SmsConfig};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

const PHONE_A: &str = "13800138000";
const PHONE_B: &str = "13900139000";
const TEST_CODE: &str = "123456";
const ADMIN_TOKEN: &str = "gf-dev-admin-token";

fn make_app(admin_token: &str) -> Arc<App> {
    App::new(ServerConfig {
        admin_token: admin_token.to_owned(),
        sms: SmsConfig {
            test_whitelist: vec![PHONE_A.to_owned(), PHONE_B.to_owned()],
            test_code: TEST_CODE.to_owned(),
            ..SmsConfig::default()
        },
        ..ServerConfig::default()
    })
}

async fn call(
    app: &Arc<App>,
    method: &str,
    uri: &str,
    bearer: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = bearer {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let request = match body {
        Some(body) => builder
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("请求构造失败"),
        None => builder.body(Body::empty()).expect("请求构造失败"),
    };
    let response = app
        .clone()
        .router()
        .oneshot(request)
        .await
        .expect("路由失败");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("读响应")
        .to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn admin(
    app: &Arc<App>,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, method, uri, Some(ADMIN_TOKEN), body).await
}

async fn request_sms(app: &Arc<App>, phone: &str) {
    let (status, body) = call(
        app,
        "POST",
        "/api/auth/sms",
        None,
        Some(json!({"phone": phone})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "发码失败：{body}");
}

async fn login(app: &Arc<App>, phone: &str) -> (StatusCode, Value) {
    call(
        app,
        "POST",
        "/api/auth/login",
        None,
        Some(json!({"phone": phone, "code": TEST_CODE, "clientVersion": "0.1.0"})),
    )
    .await
}

#[tokio::test]
async fn admin_is_off_when_token_empty() {
    let app = make_app("");
    let (status, body) = admin(&app, "GET", "/api/admin/session", None).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["reason"], "ADMIN_DISABLED");
}

#[tokio::test]
async fn admin_rejects_missing_or_wrong_token() {
    let app = make_app(ADMIN_TOKEN);
    let (status, body) = call(&app, "GET", "/api/admin/session", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["reason"], "ADMIN_UNAUTHORIZED");

    let (status, _) = call(&app, "GET", "/api/admin/session", Some("wrong-token"), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, body) = admin(&app, "GET", "/api/admin/session", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["gameId"], "guandan");
}

#[tokio::test]
async fn admin_users_can_be_disabled_and_reenabled() {
    let app = make_app(ADMIN_TOKEN);
    request_sms(&app, PHONE_A).await;
    let (status, a) = login(&app, PHONE_A).await;
    assert_eq!(status, StatusCode::OK);
    request_sms(&app, PHONE_B).await;
    let (status, b) = login(&app, PHONE_B).await;
    assert_eq!(status, StatusCode::OK);
    let player_a = a["playerId"].as_str().expect("playerId").to_owned();
    let token_a = a["token"].as_str().expect("token").to_owned();
    assert_ne!(player_a, b["playerId"].as_str().expect("playerId"));

    let (status, body) = admin(&app, "GET", "/api/admin/users", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 2);
    assert_eq!(body["items"].as_array().expect("items").len(), 2);

    let (status, body) = admin(
        &app,
        "GET",
        &format!("/api/admin/users?keyword={player_a}&status=active"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 1);

    let (status, body) = admin(
        &app,
        "PATCH",
        &format!("/api/admin/users/{player_a}"),
        Some(json!({"status": "disabled"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["status"], "disabled");
    assert_eq!(body["kicked"], true);

    // 禁用后旧 access 立刻失效。
    let (status, _) = call(&app, "GET", "/api/profile", Some(&token_a), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, body) = admin(
        &app,
        "PATCH",
        &format!("/api/admin/users/{player_a}"),
        Some(json!({"status": "active"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["status"], "active");
    // 同一条 access 在解禁后恢复可用（未走登出撤销）。
    let (status, _) = call(&app, "GET", "/api/profile", Some(&token_a), None).await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = admin(&app, "GET", "/api/admin/audits", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["items"].as_array().expect("items").len(), 2);
}

#[tokio::test]
async fn admin_can_kick_without_changing_status() {
    let app = make_app(ADMIN_TOKEN);
    request_sms(&app, PHONE_A).await;
    let (_, login_body) = login(&app, PHONE_A).await;
    let player_id = login_body["playerId"]
        .as_str()
        .expect("playerId")
        .to_owned();

    let (status, body) = admin(
        &app,
        "PATCH",
        &format!("/api/admin/users/{player_id}"),
        Some(json!({"kick": true, "reason": "测试踢下线"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["status"], "active");
    assert_eq!(body["kicked"], true);
    assert!(body["kickEpoch"].as_u64().is_some());

    let (status, body) = admin(&app, "GET", "/api/admin/audits", None).await;
    assert_eq!(status, StatusCode::OK);
    let item = body["items"]
        .as_array()
        .expect("items")
        .first()
        .expect("审计");
    assert_eq!(item["action"], "user.kick");
}

#[tokio::test]
async fn admin_rating_and_dead_letters_need_postgres() {
    let app = make_app(ADMIN_TOKEN);
    request_sms(&app, PHONE_A).await;
    let (_, login_body) = login(&app, PHONE_A).await;
    let player_id = login_body["playerId"]
        .as_str()
        .expect("playerId")
        .to_owned();

    let (status, body) = admin(
        &app,
        "POST",
        &format!("/api/admin/users/{player_id}/rating"),
        Some(json!({"delta": 0, "reason": "测试"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason"], "USER_RATING_DELTA_INVALID");

    let (status, body) = admin(
        &app,
        "POST",
        &format!("/api/admin/users/{player_id}/rating"),
        Some(json!({"delta": 30, "reason": "测试补偿"})),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["reason"], "STORAGE_UNAVAILABLE");

    let (status, body) = admin(&app, "GET", "/api/admin/dead-letters", None).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["reason"], "STORAGE_UNAVAILABLE");
}

#[tokio::test]
async fn admin_lists_rooms_with_mode_and_seats() {
    let app = make_app(ADMIN_TOKEN);
    request_sms(&app, PHONE_A).await;
    let (_, login_body) = login(&app, PHONE_A).await;
    let player_token = login_body["token"].as_str().unwrap().to_owned();

    let (status, body) = call(
        &app,
        "POST",
        "/api/room/create",
        Some(&player_token),
        Some(json!({"mode": "casual"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "建房失败：{body}");
    let match_id = body["matchId"].as_str().expect("matchId").to_owned();

    let (status, body) = admin(&app, "GET", "/api/admin/rooms", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 1);
    let room = &body["items"][0];
    assert_eq!(room["matchId"], match_id);
    assert_eq!(room["mode"], "casual");
    assert_eq!(room["seatsCount"], 4);
    assert_eq!(room["seated"], 0);
    assert_eq!(room["online"], 0);
    assert_eq!(room["phaseLabel"], "waiting");
    assert_eq!(room["seats"].as_array().expect("seats").len(), 4);
    assert!(room["stateHash"].is_null());

    let (status, body) = admin(&app, "GET", "/api/admin/rooms?page=2&pageSize=1", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 1);
    assert_eq!(body["items"].as_array().expect("items").len(), 0);
}

#[tokio::test]
async fn admin_audit_records_operator_header() {
    let app = make_app(ADMIN_TOKEN);
    request_sms(&app, PHONE_A).await;
    let (_, login_body) = login(&app, PHONE_A).await;
    let player_id = login_body["playerId"].as_str().unwrap().to_owned();

    let request = Request::builder()
        .method("PATCH")
        .uri(format!("/api/admin/users/{player_id}"))
        .header("authorization", format!("Bearer {ADMIN_TOKEN}"))
        .header("x-admin-actor", "张三")
        .header("content-type", "application/json")
        .body(Body::from(json!({"status": "disabled"}).to_string()))
        .expect("请求构造失败");
    let response = app
        .clone()
        .router()
        .oneshot(request)
        .await
        .expect("路由失败");
    assert_eq!(response.status(), StatusCode::OK);

    let (status, body) = admin(&app, "GET", "/api/admin/audits", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["items"][0]["actor"], "张三");
}

#[tokio::test]
async fn games_list_stays_visible_when_client_is_too_old() {
    let app = App::new(ServerConfig {
        min_client_version: "1.10.0".to_owned(),
        ..ServerConfig::default()
    });

    let (status, body) = call(&app, "GET", "/api/games?clientVersion=1.9.0", None, None).await;
    assert_eq!(status, StatusCode::OK, "旧客户端也要能看到玩法列表：{body}");
    assert_eq!(body["compatible"], false);
    assert_eq!(body["upgrade"]["required"], true);
    assert_eq!(body["upgrade"]["reason"], "CLIENT_TOO_OLD");
    assert_eq!(body["minClientVersion"], "1.10.0");
    let game = &body["items"][0];
    assert_eq!(game["gameId"], "guandan");
    assert_eq!(game["seatsCount"], 4);
    assert_eq!(game["modes"].as_array().expect("modes").len(), 3);

    let (status, body) = call(&app, "GET", "/api/games?clientVersion=1.10.0", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["compatible"], true);
    assert!(body["upgrade"].is_null());

    // 没上报版本按旧客户端处理，但仍然返回列表。
    let (status, body) = call(&app, "GET", "/api/games", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["compatible"], false);
    assert_eq!(body["items"].as_array().expect("items").len(), 1);
}

#[tokio::test]
async fn admin_game_switch_is_reflected_in_public_games_list() {
    let app = make_app(ADMIN_TOKEN);
    let (status, _) = admin(
        &app,
        "PUT",
        "/api/admin/games/guandan",
        Some(json!({
            "displayName": "掼蛋",
            "enabled": false,
            "modes": ["casual"],
            "nextDealMs": 5000,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = call(&app, "GET", "/api/games", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["items"][0]["enabled"], false);
    let modes = body["items"][0]["modes"].as_array().expect("modes");
    assert!(modes.iter().all(|mode| mode["enabled"] == false));
}

#[tokio::test]
async fn admin_game_setting_validates_and_gates_room_create() {
    let app = make_app(ADMIN_TOKEN);
    request_sms(&app, PHONE_A).await;
    let (_, login_body) = login(&app, PHONE_A).await;
    let player_token = login_body["token"].as_str().unwrap().to_owned();

    let (status, body) = admin(&app, "GET", "/api/admin/games", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["items"][0]["enabled"], true);
    assert_eq!(body["items"][0]["rulesetVersion"], "guandan-classic-1.0.0");

    let (status, body) = admin(
        &app,
        "PUT",
        "/api/admin/games/guandan",
        Some(json!({
            "displayName": "掼蛋·测试",
            "enabled": true,
            "modes": ["ranked", "unknown"],
            "nextDealMs": 5_000,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason"], "GAME_MODE_INVALID");

    let (status, _) = admin(
        &app,
        "PUT",
        "/api/admin/games/guandan",
        Some(json!({
            "displayName": "掼蛋·测试",
            "enabled": true,
            "modes": ["ranked"],
            "nextDealMs": 5_000,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = call(
        &app,
        "POST",
        "/api/room/create",
        Some(&player_token),
        Some(json!({"mode": "casual"})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["reason"], "GAME_MODE_DISABLED");

    let (status, _) = admin(
        &app,
        "PUT",
        "/api/admin/games/guandan",
        Some(json!({
            "displayName": "掼蛋·测试",
            "enabled": false,
            "modes": ["casual", "ranked"],
            "nextDealMs": 5_000,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = call(
        &app,
        "POST",
        "/api/room/create",
        Some(&player_token),
        Some(json!({"mode": "ranked"})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["reason"], "GAME_MODE_DISABLED");
}

const CLASSIC_RULESET: &str =
    include_str!("../../../crates/engine/tests/fixtures/guandan-classic/ruleset.yaml");

#[tokio::test]
async fn ruleset_registry_gates_canary_and_blocks_bad_yaml() {
    let app = make_app(ADMIN_TOKEN);

    // 无令牌不能看注册表。
    let (status, body) = call(&app, "GET", "/api/admin/rulesets", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");

    // 解析失败直接 400，不落注册表。
    let (status, body) = admin(
        &app,
        "POST",
        "/api/admin/rulesets",
        Some(json!({"version": "bad-yaml", "sourceYaml": "rulesetId: [oops"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["reason"], "RULE_YAML_INVALID");

    // 结构合法但 L1 不过：422，且带 findings。
    let broken = CLASSIC_RULESET.replace("deck: { copies: 2", "deck: { copies: 0");
    let (status, body) = admin(
        &app,
        "POST",
        "/api/admin/rulesets",
        Some(json!({"version": "bad-deck", "sourceYaml": broken})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["reason"], "RULE_VALIDATION_FAILED");
    assert!(body["validation"]["findings"]
        .as_array()
        .is_some_and(|v| !v.is_empty()));

    // 经典规则集通过 L1/L2 注册，但还不能灰度。
    let (status, body) = admin(
        &app,
        "POST",
        "/api/admin/rulesets",
        Some(json!({"version": "test-2026.11.28", "sourceYaml": CLASSIC_RULESET})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["rule"]["status"], "draft");
    assert_eq!(body["rule"]["validation"]["ok"], true);
    assert_eq!(body["rule"]["validation"]["canaryEligible"], false);

    // 重复版本号拒绝覆盖。
    let (status, body) = admin(
        &app,
        "POST",
        "/api/admin/rulesets",
        Some(json!({"version": "test-2026.11.28", "sourceYaml": CLASSIC_RULESET})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["reason"], "RULE_VERSION_EXISTS");

    // 未跑 L1–L4 不能灰度；没有全量版本也不能回滚。
    let (status, body) = admin(
        &app,
        "POST",
        "/api/admin/rulesets/test-2026.11.28/canary",
        Some(json!({"percent": 10})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["reason"], "RULE_GATE_NOT_PASSED");

    let (status, body) = admin(&app, "POST", "/api/admin/rulesets/rollback", None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["reason"], "NOTHING_TO_ROLLBACK");

    let (status, body) = admin(&app, "GET", "/api/admin/rulesets", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(body["activeFullVersion"], "guandan-classic-1.0.0");
    assert_eq!(body["deploy"]["fullVersion"], Value::Null);
}

#[tokio::test]
async fn ruleset_dry_run_then_canary_promote_and_rollback() {
    let app = make_app(ADMIN_TOKEN);
    let (status, body) = admin(
        &app,
        "POST",
        "/api/admin/rulesets",
        Some(json!({"version": "lifecycle-1", "sourceYaml": CLASSIC_RULESET})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // L1–L4 全跑：经典规则集应过黄金回归，拿到灰度资格。任务异步执行，轮询到完成为止。
    let (status, body) = admin(
        &app,
        "POST",
        "/api/admin/rulesets/lifecycle-1/dry-run",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    let job_id = body["job"]["jobId"]
        .as_str()
        .expect("缺少 jobId")
        .to_owned();
    assert_eq!(body["job"]["status"], "running");

    let mut job = body["job"].clone();
    for _ in 0..120 {
        if job["status"] != "running" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
        let (status, body) = admin(
            &app,
            "GET",
            &format!("/api/admin/rulesets/dry-runs/{job_id}"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        job = body["job"].clone();
    }
    assert_eq!(job["status"], "done", "{job}");
    assert_eq!(job["validation"]["canaryEligible"], true, "{job}");
    assert_eq!(
        job["validation"]["ranLevels"]
            .as_array()
            .map(|items| items.len()),
        Some(4)
    );

    let (status, body) = admin(
        &app,
        "POST",
        "/api/admin/rulesets/lifecycle-1/canary",
        Some(json!({"percent": 10})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["deploy"]["canaryVersion"], "lifecycle-1");
    assert_eq!(body["deploy"]["canaryPercent"], 10);

    // 灰度命中：首个新建房间锁定灰度版本，而不是只改后台标签。
    let room = app
        .create_room("ruleset-room-canary")
        .await
        .expect("灰度建房失败");
    assert_eq!(room.locked_ruleset_version(), "lifecycle-1");

    let (status, body) = admin(
        &app,
        "POST",
        "/api/admin/rulesets/lifecycle-1/promote",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["deploy"]["fullVersion"], "lifecycle-1");
    assert_eq!(body["deploy"]["canaryVersion"], Value::Null);
    assert_eq!(body["deploy"]["previousFull"], Value::Null);

    let (status, body) = admin(&app, "POST", "/api/admin/rulesets/rollback", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["deploy"]["fullVersion"], Value::Null);
    assert_eq!(body["activeFullVersion"], "guandan-classic-1.0.0");

    // 回滚后新建房间回到内置经典；老房间不受影响（上一间仍是 lifecycle-1）。
    let room = app
        .create_room("ruleset-room-rolled-back")
        .await
        .expect("回滚后建房失败");
    assert_eq!(room.locked_ruleset_version(), "guandan-classic-1.0.0");

    // 回滚后没有第二层可回。
    let (status, body) = admin(&app, "POST", "/api/admin/rulesets/rollback", None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["reason"], "NOTHING_TO_ROLLBACK");

    // 全链路每步都留审计。
    let (status, body) = admin(&app, "GET", "/api/admin/audits", None).await;
    assert_eq!(status, StatusCode::OK);
    let actions: Vec<&str> = body["items"]
        .as_array()
        .expect("审计列表")
        .iter()
        .filter_map(|item| item["action"].as_str())
        .collect();
    for action in [
        "ruleset.register",
        "ruleset.dry_run",
        "ruleset.canary",
        "ruleset.promote",
        "ruleset.rollback",
    ] {
        assert!(actions.contains(&action), "缺少审计 {action}: {actions:?}");
    }
}

#[tokio::test]
async fn invite_code_is_eight_chars_and_redeemable_once() {
    let app = make_app(ADMIN_TOKEN);

    // 发码：8 位大写字母数字，创建人进响应，写审计。
    let (status, body) = admin(
        &app,
        "POST",
        "/api/admin/invite-codes",
        Some(json!({"note": "内测第 1 批试用"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let code = body["code"].as_str().expect("邀请码").to_owned();
    assert_eq!(code.chars().count(), 8, "邀请码应为 8 位：{code}");
    assert!(code
        .chars()
        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()));
    assert_eq!(body["createdBy"], "admin");
    let expires = body["expiresAtMs"].as_u64().expect("有效期");
    assert!(expires > body["createdAtMs"].as_u64().expect("创建时间"));

    // 列表能看到这一张，且状态为 active。
    let (status, list) = admin(
        &app,
        "GET",
        "/api/admin/invite-codes?status=active&page=1&pageSize=10",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["total"], 1);
    assert_eq!(list["items"][0]["code"], code);

    // 兑换不依赖短信：码本身就是凭证。
    let (status, session) = call(
        &app,
        "POST",
        "/api/auth/invite",
        None,
        Some(json!({
            "inviteCode": code,
            "phone": PHONE_A,
            "clientVersion": "0.1.0",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{session}");
    assert!(
        session["token"]
            .as_str()
            .expect("access token")
            .split('.')
            .count()
            == 3
    );

    // 一码一用：换手机号也不能复用。
    let (status, body) = call(
        &app,
        "POST",
        "/api/auth/invite",
        None,
        Some(json!({
            "inviteCode": code,
            "phone": PHONE_B,
            "clientVersion": "0.1.0",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["reason"], "INVITE_CODE_USED");

    // 未知码直接 404，不建账号。
    let (status, body) = call(
        &app,
        "POST",
        "/api/auth/invite",
        None,
        Some(json!({
            "inviteCode": "ZZZZZZZZ",
            "phone": PHONE_B,
            "clientVersion": "0.1.0",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["reason"], "INVITE_CODE_UNKNOWN");

    // 发码与兑换各留一条审计。
    let (status, audits) = admin(&app, "GET", "/api/admin/audits", None).await;
    assert_eq!(status, StatusCode::OK);
    let actions: Vec<&str> = audits["items"]
        .as_array()
        .expect("审计列表")
        .iter()
        .filter_map(|item| item["action"].as_str())
        .collect();
    assert!(
        actions.contains(&"invite.create"),
        "缺少发码审计：{actions:?}"
    );
    assert!(
        actions.contains(&"invite.redeem"),
        "缺少兑换审计：{actions:?}"
    );
}

#[tokio::test]
async fn admin_replay_export_requires_token_and_a_finished_room() {
    let app = make_app(ADMIN_TOKEN);
    let (status, _) = call(&app, "GET", "/api/admin/replays/m-none", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "后台导出必须先过令牌");

    let (status, body) = admin(&app, "GET", "/api/admin/replays/m-none", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["reason"], "REPLAY_NOT_FOUND");

    app.create_room("m-unfinished").await.expect("建房");
    let (status, body) = admin(&app, "GET", "/api/admin/replays/m-unfinished", None).await;
    assert_eq!(status, StatusCode::CONFLICT, "未结束的局不能导出");
    assert_eq!(body["reason"], "REPLAY_NOT_FINISHED");
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("系统时间")
        .as_millis() as u64
}

/// 建一个后台账号并返回 (id, totpSecret)。
async fn create_account(app: &Arc<App>, phone: &str, name: &str, role: &str) -> (String, String) {
    let (status, body) = admin(
        app,
        "POST",
        "/api/admin/accounts",
        Some(json!({"phone": phone, "displayName": name, "role": role})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "建号失败：{body}");
    (
        body["account"]["id"].as_str().expect("账号 id").to_owned(),
        body["totpSecret"].as_str().expect("TOTP secret").to_owned(),
    )
}

async fn account_login(app: &Arc<App>, phone: &str, secret: &str) -> (StatusCode, Value) {
    let code = gf_server::admin::totp_code(secret, now_ms()).expect("TOTP 码");
    call(
        app,
        "POST",
        "/api/admin/auth/login",
        None,
        Some(json!({"phone": phone, "code": code})),
    )
    .await
}

#[tokio::test]
async fn admin_account_roles_are_enforced_and_last_admin_is_protected() {
    let app = make_app(ADMIN_TOKEN);

    // 建号即返回一次性 secret；手机号重复要 409。
    let (researcher_id, researcher_secret) =
        create_account(&app, PHONE_A, "研发小张", "researcher").await;
    let (readonly_id, readonly_secret) =
        create_account(&app, PHONE_B, "外部审计", "readonly").await;
    let (admin_account_id, admin_secret) =
        create_account(&app, "13700137000", "产品负责人", "admin").await;
    let (status, body) = admin(
        &app,
        "POST",
        "/api/admin/accounts",
        Some(json!({"phone": PHONE_A, "displayName": "重复号", "role": "readonly"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["reason"], "ACCOUNT_PHONE_EXISTS");

    // 动态码错误：401，且不给「账号存不存在」的区分。
    let (status, body) = call(
        &app,
        "POST",
        "/api/admin/auth/login",
        None,
        Some(json!({"phone": PHONE_A, "code": "000000"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["reason"], "ADMIN_TOTP_INVALID");

    // 研发登录：能看用户，不能发码、不能处置玩家。
    let (status, session) = account_login(&app, PHONE_A, &researcher_secret).await;
    assert_eq!(status, StatusCode::OK, "{session}");
    let token = session["token"].as_str().expect("会话 token").to_owned();
    let (status, me) = call(&app, "GET", "/api/admin/session", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["role"], "researcher");
    assert_eq!(me["actor"], "研发小张");

    let (status, _) = call(
        &app,
        "GET",
        "/api/admin/users?page=1&pageSize=10",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "研发可以看账号列表");

    let (status, body) = call(
        &app,
        "POST",
        "/api/admin/invite-codes",
        Some(&token),
        Some(json!({"note": ""})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["reason"], "ADMIN_FORBIDDEN");

    let (status, _) = call(
        &app,
        "POST",
        "/api/admin/dead-letters/x/retry",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "研发不能补写死信");

    // 研发可以导出回放（§8.1：管理员 + 研发）。
    let (status, _) = call(&app, "GET", "/api/admin/replays/m-none", Some(&token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "权限通过后才轮到找不到场次");

    // 只读：能看，不能导出回放。
    let (status, session) = account_login(&app, PHONE_B, &readonly_secret).await;
    assert_eq!(status, StatusCode::OK);
    let readonly_token = session["token"].as_str().expect("只读 token").to_owned();
    let (status, _) = call(
        &app,
        "GET",
        "/api/admin/replays/m-none",
        Some(&readonly_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // 停用研发：旧会话立即失效。
    let (status, _) = admin(
        &app,
        "DELETE",
        &format!("/api/admin/accounts/{researcher_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = call(&app, "GET", "/api/admin/session", Some(&token), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["reason"], "ADMIN_ACCOUNT_DISABLED");

    // 只剩一个管理员时，不允许再停用/降级它。
    let (status, body) = admin(&app, "DELETE", "/api/admin/accounts/x", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "不存在的账号走 404");
    assert_eq!(body["reason"], "ACCOUNT_NOT_FOUND");

    let (status, body) = admin(
        &app,
        "DELETE",
        &format!("/api/admin/accounts/{admin_account_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["reason"], "LAST_ADMIN_PROTECTED");

    // 只读账号停用后也不影响审计里的账号动作。
    let (status, _) = admin(
        &app,
        "DELETE",
        &format!("/api/admin/accounts/{readonly_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let _ = (admin_secret, admin_account_id);
    let (status, audits) = admin(&app, "GET", "/api/admin/audits", None).await;
    assert_eq!(status, StatusCode::OK);
    let actions: Vec<&str> = audits["items"]
        .as_array()
        .expect("审计列表")
        .iter()
        .filter_map(|item| item["action"].as_str())
        .collect();
    for action in ["account.create", "account.login", "account.disable"] {
        assert!(actions.contains(&action), "缺少审计 {action}: {actions:?}");
    }
}

const MINIMAL_RULESET: &str = r##"
rulesetId: m0-minimal
interpreter: ">=1.2,<2"
seats: { count: 4, teams: [[0,2],[1,3]] }
deck: { copies: 2, ranks: ["2","3","4","5","6","7","8","9","10","J","Q","K","A"], suits: [S,H,D,C], jokers: 2, exclude: [] }
zones:
  - { id: hand, scope: private, capacity: 27 }
  - { id: discard, scope: shared, capacity: -1 }
naturalOrder: ["2","3","4","5","6","7","8","9","10","J","Q","K","A",little-joker,big-joker]
levelInsert: above-A
patterns:
  - { id: single, primitiveId: pattern.same-rank, params: { count: 1 } }
compare:
  ladder: [single]
  bombOrder: count-then-rank
  flushRank: above-bomb-5
tribute: { enabled: false }
actions:
  - { kind: play, primitive: action.require-legal, legalFrom: patterns, params: { force: true, consume: hand } }
  - { kind: pass, primitive: action.pass, legalFrom: play, params: {} }
lifecycle: [deal, tribute, play, settle]
flow:
  deal:   { zone: hand, perSeat: 27, reveal: false }
  turn:   { direction: clockwise, skipFinished: true, partnerLead: true, afterAllPass: last-player }
  score:  { dimension: team }
  rng:    { stream: 0 }
  assert: { minPlayers: 4, cardCount: 108 }
settle: { algorithm: score-only }
view: { schemaVersion: 1, fields: [hand, lastPlay] }
"##;

#[tokio::test]
async fn ruleset_source_parses_into_blocks_with_validation() {
    let app = make_app(ADMIN_TOKEN);

    // 未带令牌：后台接口一律 401。
    let (status, _) = call(
        &app,
        "POST",
        "/api/admin/rulesets/parse",
        None,
        Some(json!({ "sourceYaml": MINIMAL_RULESET })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, body) = call(
        &app,
        "POST",
        "/api/admin/rulesets/parse",
        Some(ADMIN_TOKEN),
        Some(json!({ "sourceYaml": MINIMAL_RULESET })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["rulesetId"], "m0-minimal");
    assert_eq!(body["blocks"]["seats"]["count"], 4);
    assert_eq!(body["validation"]["ok"], true, "夹具必须过 L1/L2");

    // YAML 语法错与结构错分开报，前端好给不同提示。
    let (status, body) = call(
        &app,
        "POST",
        "/api/admin/rulesets/parse",
        Some(ADMIN_TOKEN),
        Some(json!({ "sourceYaml": "seats: [unclosed" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason"], "RULE_YAML_SYNTAX");

    let (status, body) = call(
        &app,
        "POST",
        "/api/admin/rulesets/parse",
        Some(ADMIN_TOKEN),
        Some(json!({ "sourceYaml": "rulesetId: broken\ninterpreter: x\n" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["reason"], "RULE_YAML_INVALID");
}
