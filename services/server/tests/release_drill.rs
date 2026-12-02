//! 发布链演练（§7.6）：把引擎侧的非法夹具逐个注入后台注册入口，确认「非法 RuleSet 必被拦」。
//!
//! 可复跑：
//!   cargo test -p gf-server --test release_drill -- --nocapture
//! 演练口径：
//!   1. 每个非法夹具都必须被 4xx 拒绝，且不允许出现「先落草稿、后校验失败」的半截状态；
//!   2. 注册表条数保持 0，全量版本与灰度态完全不变（演练不产生任何发布副作用）；
//!   3. 每次拒绝都写 `ruleset.register_failed` 审计，便于事后对账。

use std::path::PathBuf;

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use gf_server::{App, ServerConfig};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

const ADMIN_TOKEN: &str = "drill-admin-token";

fn make_app() -> Arc<App> {
    App::new(ServerConfig {
        admin_token: ADMIN_TOKEN.to_owned(),
        ..ServerConfig::default()
    })
}

async fn call(app: &Arc<App>, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {ADMIN_TOKEN}"));
    let request = match body {
        Some(body) => builder
            .header("content-type", "application/json")
            .body(Body::from(body.to_string())),
        None => {
            builder = builder.header("content-length", "0");
            builder.body(Body::empty())
        }
    }
    .expect("构造请求失败");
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
        .expect("读响应体失败")
        .to_bytes();
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, value)
}

fn invalid_fixtures() -> Vec<(String, String)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/engine/tests/fixtures/invalid");
    let mut fixtures = Vec::new();
    for entry in std::fs::read_dir(&root).expect("找不到非法夹具目录") {
        let entry = entry.expect("读夹具失败");
        let path = entry.path().join("ruleset.yaml");
        if !path.exists() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        fixtures.push((name, std::fs::read_to_string(&path).expect("读夹具失败")));
    }
    fixtures.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(fixtures.len(), 5, "非法夹具数量变了：{fixtures:?}");
    fixtures
}

#[tokio::test]
async fn illegal_rulesets_are_rejected_without_side_effects() {
    let app = make_app();
    let fixtures = invalid_fixtures();

    for (name, yaml) in &fixtures {
        let version = format!("drill-invalid-{name}");
        let (status, body) = call(
            &app,
            "POST",
            "/api/admin/rulesets",
            Some(json!({ "version": version, "sourceYaml": yaml })),
        )
        .await;
        assert!(
            status == StatusCode::BAD_REQUEST || status == StatusCode::UNPROCESSABLE_ENTITY,
            "夹具 {name} 应被拦下，实际 {status} {body}"
        );
        let reason = body["reason"].as_str().unwrap_or_default();
        assert!(
            reason == "RULE_YAML_INVALID" || reason == "RULE_VALIDATION_FAILED",
            "夹具 {name} 拒绝原因异常：{reason}"
        );
        println!("[drill] {name} -> {status} {reason}");
    }

    // 五次拒绝之后：注册表必须还是空的，发布态没有任何变化。
    let (status, body) = call(&app, "GET", "/api/admin/rulesets", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["items"].as_array().map(Vec::len),
        Some(0),
        "非法夹具不得留下草稿：{body}"
    );
    assert_eq!(body["activeFullVersion"], "guandan-classic-1.0.0");
    assert_eq!(body["deploy"]["fullVersion"], Value::Null);
    assert_eq!(body["deploy"]["canaryVersion"], Value::Null);

    // 拒绝必须留痕，且每次一条。
    let (status, audits) = call(&app, "GET", "/api/admin/audits", None).await;
    assert_eq!(status, StatusCode::OK);
    let failed = audits["items"]
        .as_array()
        .expect("审计列表")
        .iter()
        .filter(|item| item["action"] == "ruleset.register_failed")
        .count();
    assert_eq!(failed, fixtures.len(), "拒绝次数与审计条数不一致");

    // 非法夹具之后，合法夹具仍应正常注册 —— 演练没有把发布链弄坏。
    let valid = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../crates/engine/tests/fixtures/guandan-classic/ruleset.yaml"),
    )
    .expect("读经典夹具失败");
    let (status, body) = call(
        &app,
        "POST",
        "/api/admin/rulesets",
        Some(json!({ "version": "drill-valid-1", "sourceYaml": valid })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["rule"]["status"], "draft");
    assert_eq!(body["rule"]["validation"]["ok"], true);
}
