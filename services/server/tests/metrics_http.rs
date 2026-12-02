//! `/metrics` 契约：文本格式、关键序列齐全、可选令牌。
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use gf_server::{App, ServerConfig};
use http_body_util::BodyExt;
use tower::ServiceExt;

async fn fetch(app: &Arc<App>, token: Option<&str>) -> (StatusCode, String) {
    let mut builder = Request::builder().uri("/metrics");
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
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("读响应")
        .to_bytes();
    (
        status,
        String::from_utf8(bytes.to_vec()).unwrap_or_default(),
    )
}

#[tokio::test]
async fn metrics_exposes_contract_series() {
    let app = App::new(ServerConfig::default());
    let (status, body) = fetch(&app, None).await;
    assert_eq!(status, StatusCode::OK);

    for series in [
        "gf_statehash_mismatch_total",
        "gf_viewhash_mismatch_total",
        "gf_action_illegal_total",
        "gf_action_cpu_overrun_total",
        "gf_action_quota_exceeded_total",
        "gf_room_panic_total",
        "gf_room_active",
        "gf_action_ack_ms_bucket",
        "gf_action_ack_ms_count",
        "gf_ruleset_validation_fail_total",
        "gf_settlement_dead_letter_total",
        "gf_replay_export_total",
    ] {
        assert!(body.contains(series), "缺指标 {series}");
    }
    assert!(
        body.contains("gf_action_ack_ms_bucket{le=\"100\"}"),
        "S6 的 100ms 基线桶必须存在"
    );
}

#[tokio::test]
async fn metrics_token_is_enforced_when_configured() {
    let app = App::new(ServerConfig {
        metrics_token: "metrics-secret".to_owned(),
        ..ServerConfig::default()
    });
    let (status, _) = fetch(&app, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = fetch(&app, Some("wrong")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, body) = fetch(&app, Some("metrics-secret")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("gf_room_active"));
}
