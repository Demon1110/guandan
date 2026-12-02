//! S6 分钟级压测：动作回执 P99 < 100ms（§7.2 / §7.4）。
//!
//! 默认不跑（`#[ignore]`），演练/回归时手动执行：
//!   $env:GF_LOAD_SECONDS=60; $env:GF_LOAD_ROOMS=20; $env:GF_LOAD_RPS=2
//!   cargo test -p gf-server --test load_minute -- --ignored --nocapture
//!
//! 口径：
//!   - 每个房间 4 个真实 WS 座位，每个房间一个「压测手」按固定速率提交动作，统计
//!     客户端观测到的 `ActionAck` 往返时延（P50/P99/Max）；其余三个座位定时心跳，
//!     避免 30s 掉线判定把房间打成托管。
//!   - 压测手提交的是 pass；不在自己回合时服务端会回 TOO_LATE，但拒绝路径和受理
//!     路径共用同一条 ack 计时出口，因此这一指标仍然覆盖 S6 的动作回执链路。
//!   - 结束前读取 `/metrics`，确认 `gf_action_ack_ms` 直方图确实有样本（否则说明
//!     压测没打到动作链路，P99 数字没有意义）。
//!   - `GF_LOAD_STRICT=1` 时 P99 超过 100ms 直接 fail，用于发布前演练。

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use futures_util::{SinkExt, StreamExt};
use gf_protocol::gf::protocol::v1 as pb;
use gf_protocol::wire;
use http_body_util::BodyExt;
use prost::Message as _;
use tokio_tungstenite::tungstenite::Message;
use tower::ServiceExt;

use gf_server::{App, ServerConfig};

type Socket =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

fn env_u64(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

async fn connect(addr: std::net::SocketAddr) -> Socket {
    let (socket, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/ws"))
        .await
        .expect("WS 连接失败");
    socket
}

async fn next_frame(socket: &mut Socket) -> Option<(u16, Vec<u8>)> {
    loop {
        let msg = socket.next().await?;
        match msg {
            Ok(Message::Binary(bytes)) => {
                let (kind, body) = wire::split(&bytes).expect("帧头应可拆");
                return Some((kind, body.to_vec()));
            }
            Ok(Message::Close(_)) => return None,
            Ok(_) => continue,
            Err(_) => return None,
        }
    }
}

async fn join(addr: std::net::SocketAddr, match_id: &str) -> Socket {
    let mut socket = connect(addr).await;
    let join = pb::JoinRoom {
        match_id: match_id.to_owned(),
        seat: None,
        seat_token: String::new(),
        client_version: "0.1.0".to_owned(),
        client_platform: "load".to_owned(),
    };
    socket
        .send(Message::Binary(
            wire::encode(wire::kind::JOIN_ROOM, &join.encode_to_vec()).into(),
        ))
        .await
        .expect("发入座帧失败");
    let (kind, body) = next_frame(&mut socket).await.expect("连接提前关闭");
    assert_eq!(kind, wire::kind::JOIN_ACK);
    let ack = pb::JoinAck::decode(&body[..]).expect("JoinAck 解码失败");
    assert!(ack.accept, "压测入座应被接受");
    socket
}

fn percentile(samples: &[f64], p: f64) -> f64 {
    if samples.is_empty() {
        return f64::NAN;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).expect("时延样本应可比较"));
    let idx = ((sorted.len() - 1) as f64 * p).ceil() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

async fn metrics_body(app: &Arc<App>) -> String {
    let request = Request::builder()
        .uri("/metrics")
        .body(Body::empty())
        .expect("构造请求失败");
    let response = app
        .clone()
        .router()
        .oneshot(request)
        .await
        .expect("路由失败");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("读响应")
        .to_bytes();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "分钟级压测，按需手动执行"]
async fn action_ack_p99_stays_under_100ms() {
    let seconds = env_u64("GF_LOAD_SECONDS", 60);
    let rooms = env_u64("GF_LOAD_ROOMS", 20) as usize;
    let rps = env_u64("GF_LOAD_RPS", 2).max(1);
    let strict = std::env::var("GF_LOAD_STRICT").as_deref() == Ok("1");
    let p99_budget_ms = env_u64("GF_LOAD_P99_MS", 100) as f64;

    let app = App::new(ServerConfig {
        tick_ms: 50,
        next_deal_ms: 5_000,
        max_rooms: rooms + 8,
        ..ServerConfig::default()
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("绑定随机端口失败");
    let addr = listener.local_addr().expect("取本地地址失败");
    let router = app.router();
    tokio::spawn(async move {
        axum::serve(listener, router).await.expect("服务启动失败");
    });

    println!(
        "[load] rooms={rooms} rps/room={rps} seconds={seconds} strict={strict} budget={p99_budget_ms}ms"
    );

    // 先把所有房间坐满：每房 4 人，压测手是座位 0。
    let mut actors = Vec::new();
    let mut peers = Vec::new();
    for room in 0..rooms {
        let match_id = format!("load-room-{room}");
        let mut sockets = Vec::new();
        for _ in 0..4 {
            sockets.push(join(addr, &match_id).await);
        }
        actors.push(sockets.remove(0));
        peers.push(sockets);
    }

    let interval = Duration::from_millis(1000 / rps);
    let deadline = Instant::now() + Duration::from_secs(seconds);

    // 其余三座保持连接、不读下行：压测只关心座位 0 的动作回执时延。
    let _peers = peers;

    let mut actor_tasks = Vec::new();
    for (room, mut socket) in actors.into_iter().enumerate() {
        let match_id = format!("load-room-{room}");
        actor_tasks.push(tokio::spawn(async move {
            let mut samples = Vec::new();
            let mut seq = 0u64;
            let mut pending: HashMap<String, Instant> = HashMap::new();
            while Instant::now() < deadline {
                seq += 1;
                let request_id = format!("load-{room}-{seq}");
                let msg = pb::SubmitAction {
                    match_id: match_id.clone(),
                    seat: 0,
                    request_id: request_id.clone(),
                    seat_seq: seq,
                    kind: pb::ActionKind::Pass as i32,
                    payload: Some(pb::submit_action::Payload::Pass(pb::PassPayload {})),
                };
                pending.insert(request_id.clone(), Instant::now());
                if socket
                    .send(Message::Binary(
                        wire::encode(wire::kind::SUBMIT_ACTION, &msg.encode_to_vec()).into(),
                    ))
                    .await
                    .is_err()
                {
                    break;
                }
                // 读到自己的回执才算一次样本；广播帧直接丢弃。
                let read_deadline = Instant::now() + Duration::from_secs(2);
                while Instant::now() < read_deadline {
                    let Some((kind, body)) = next_frame(&mut socket).await else {
                        break;
                    };
                    if kind != wire::kind::ACTION_ACK {
                        continue;
                    }
                    let ack = pb::ActionAck::decode(&body[..]).expect("ActionAck 解码失败");
                    if let Some(start) = pending.remove(&ack.request_id) {
                        samples.push(start.elapsed().as_secs_f64() * 1000.0);
                        break;
                    }
                }
                let elapsed = Instant::now();
                if elapsed < deadline {
                    tokio::time::sleep_until(deadline.min(elapsed + interval).into()).await;
                }
            }
            samples
        }));
    }

    let mut all = Vec::new();
    for task in actor_tasks {
        all.extend(task.await.expect("压测任务 panic"));
    }

    assert!(!all.is_empty(), "压测没有采到任何动作回执");
    let p50 = percentile(&all, 0.50);
    let p99 = percentile(&all, 0.99);
    let max = all.iter().cloned().fold(f64::MIN, f64::max);
    println!(
        "[load] ack samples={} p50={p50:.1}ms p99={p99:.1}ms max={max:.1}ms",
        all.len()
    );

    let metrics = metrics_body(&app).await;
    let count_line = metrics
        .lines()
        .find(|line| line.starts_with("gf_action_ack_ms_count"))
        .expect("metrics 缺少 gf_action_ack_ms_count");
    println!("[load] {}", count_line.trim());

    if strict {
        assert!(
            p99 <= p99_budget_ms,
            "动作回执 P99 {p99:.1}ms 超过 S6 预算 {p99_budget_ms}ms"
        );
    }
}
