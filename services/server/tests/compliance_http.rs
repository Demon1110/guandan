//! 合规适配层占位接口的契约测试（§2.1 / U12）。
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use gf_server::{App, ServerConfig};
use serde_json::{json, Value};
use tower::ServiceExt;

fn make_app(enabled: bool, provider: &str) -> Arc<App> {
    App::new(ServerConfig {
        compliance_enabled: enabled,
        compliance_provider: provider.to_owned(),
        ..ServerConfig::default()
    })
}

async fn get(app: &Arc<App>, uri: &str, token: Option<&str>) -> (StatusCode, Value) {
    let mut builder = Request::builder().method("GET").uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let response = app
        .clone()
        .router()
        .oneshot(builder.body(Body::empty()).expect("请求构造"))
        .await
        .expect("路由");
    let status = response.status();
    let bytes = http_body_util::BodyExt::collect(response.into_body())
        .await
        .expect("读响应")
        .to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn switch_off_returns_the_stub_and_ignores_tokens() {
    let app = make_app(false, "missing-provider");
    let (status, body) = get(&app, "/api/compliance/status", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({
            "verified": true,
            "minor": false,
            "dailyMinutesLeft": -1,
        })
    );

    // 开关关着时坏 token 也不影响：这个接口此刻不消费任何身份。
    let (status, body) = get(&app, "/api/compliance/status", Some("bad-token")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["verified"], true);
}

#[tokio::test]
async fn switch_on_without_adapter_fails_loudly() {
    let app = make_app(true, "not-implemented-yet");
    let (status, body) = get(&app, "/api/compliance/status", None).await;
    assert_eq!(status, StatusCode::NOT_IMPLEMENTED);
    assert_eq!(body["reason"], "COMPLIANCE_ADAPTER_MISSING");
}

#[tokio::test]
async fn stub_adapter_reports_verified_only_for_known_players() {
    let app = make_app(true, "stub");
    // 没有登录态也没有 playerId：拒绝，避免匿名调用被当成“已实名成年人”。
    let (status, body) = get(&app, "/api/compliance/status", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["reason"], "AUTH_INVALID");

    // stub 适配器不允许伪造玩家的实名结论：不存在的 playerId 回 verified=false。
    let (status, body) = get(
        &app,
        "/api/compliance/status?playerId=p-does-not-exist",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["verified"], false);
    assert_eq!(body["minor"], false);
    assert_eq!(body["dailyMinutesLeft"], -1);
}
