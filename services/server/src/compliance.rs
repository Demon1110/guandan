//! 合规适配层（§2.1 / U12）：实名与防沉迷的唯一接口，当前只做占位。
//!
//! 开关关闭时按设计稿恒返回 `{verified:true, minor:false, dailyMinutesLeft:-1}`，
//! 不读任何账号数据；开关打开但适配器尚未实现时明确回 501，避免“看起来在管、
//! 实际没管”。U12 答复为“要接”后再由真实适配器填充。

use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;

use crate::App;

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ComplianceQuery {
    /// 设计稿的入参是 `{playerId}`；留空时按登录态取本人。
    pub player_id: Option<String>,
}

/// 占位值：成年人、已实名、不限额。
const STUB_VERIFIED: bool = true;
const STUB_MINOR: bool = false;
const STUB_DAILY_MINUTES_LEFT: i32 = -1;

pub async fn status(
    State(app): State<std::sync::Arc<App>>,
    headers: HeaderMap,
    Query(query): Query<ComplianceQuery>,
) -> Response {
    if !app.cfg.compliance_enabled {
        return Json(json!({
            "verified": STUB_VERIFIED,
            "minor": STUB_MINOR,
            "dailyMinutesLeft": STUB_DAILY_MINUTES_LEFT,
        }))
        .into_response();
    }

    // 打开开关就意味着“要接真实适配器”。没有实现就明确失败，不假装已实名。
    if app.cfg.compliance_provider.trim() != "stub" {
        return (
            StatusCode::NOT_IMPLEMENTED,
            Json(json!({"reason": "COMPLIANCE_ADAPTER_MISSING"})),
        )
            .into_response();
    }

    let player_id = match app.authenticate(&headers) {
        Ok(Some(player)) => player,
        Ok(None) => {
            let Some(player) = query
                .player_id
                .as_deref()
                .map(str::trim)
                .filter(|id| !id.is_empty())
            else {
                return (
                    StatusCode::UNAUTHORIZED,
                    Json(json!({"reason": "AUTH_INVALID"})),
                )
                    .into_response();
            };
            player.to_owned()
        }
        Err(resp) => return *resp,
    };

    // stub 适配器：已登录即视为已实名；未成年标记与剩余时长保持占位。
    let verified = app.auth.profile(&player_id).is_some();
    Json(json!({
        "verified": verified,
        "minor": STUB_MINOR,
        "dailyMinutesLeft": STUB_DAILY_MINUTES_LEFT,
    }))
    .into_response()
}
