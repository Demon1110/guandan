//! 回放包端到端：用真实经典规则集打完一局（到结算）→ 打包 zip → 校验包内容与重放自证。
//!
//! 手动执行：
//!   cargo test -p gf-server --test replay_e2e -- --ignored --nocapture
//! 产物：`target/replay-e2e.zip`，可直接拖进 `apps/web/replay.html`，或喂 `tools/replay-viewer`。

use std::sync::atomic::{AtomicU64, Ordering};

use gf_engine::engine::PHASE_SETTLE;
use gf_server::replay::{build, ClientInfo};
use gf_table_runtime::{PlayerKind, Room, RoomConfig};

const MATCH: &str = "replay-e2e";
const SEATS: u8 = 4;

#[test]
#[ignore = "端到端跑完一局，手动执行"]
fn exports_real_replay_package() {
    let yaml = include_str!("../../../crates/engine/tests/fixtures/guandan-classic/ruleset.yaml");
    let mut room = Room::new_with_ruleset_yaml(
        RoomConfig {
            match_id: MATCH.to_owned(),
            ruleset_version: "guandan-classic-1.0.0".to_owned(),
            seed: 0x51ED_0E2E,
            players: vec![PlayerKind::Human; SEATS as usize],
        },
        yaml,
        "guandan-classic-1.0.0",
    )
    .expect("建桌失败");
    room.start(0).expect("开局失败");

    let counter = AtomicU64::new(0);
    loop {
        let state = room.state().expect("有状态");
        if state.phase == PHASE_SETTLE {
            break;
        }
        let legal = room.legal_now().expect("合法动作枚举失败");
        let action = legal.first().cloned().expect("出牌阶段必有合法动作");
        let seat = state.turn_seat;
        counter.fetch_add(1, Ordering::Relaxed);
        room.submit(seat, action, 0).expect("提交失败");
        assert!(counter.load(Ordering::Relaxed) < 20_000, "动作数超上界");
    }
    println!(
        "[e2e] 一局结算完成，roomSeq={}，动作数 {}",
        room.room_seq(),
        counter.load(Ordering::Relaxed)
    );
    

    let clients = (0..SEATS)
        .map(|seat| ClientInfo {
            seat,
            client_version: "0.3.0".to_owned(),
            platform: "e2e-web".to_owned(),
            last_room_seq: room.room_seq(),
            last_seat_seq: room.seat_watermark(seat).unwrap_or(0),
        })
        .collect::<Vec<_>>();
    let package = build(&room, &clients).expect("打包失败");
    println!(
        "[e2e] zip {} 字节，steps={} verified={}",
        package.bytes.len(),
        package.steps,
        package.verified
    );
    assert!(package.verified, "服务端自证必须通过");

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/replay-e2e.zip");
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).expect("建目录失败");
    }
    std::fs::write(&out, &package.bytes).expect("写 zip 失败");
    println!("[e2e] 已写出 {}", out.display());

    // 包内容：manifest / logs / client_summary 都必须是真实内容，不是占位。
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&package.bytes)).expect("zip 不可读");
    let mut read = |name: &str| -> String {
        use std::io::Read as _;
        let mut file = archive.by_name(name).expect("缺少包内文件");
        let mut text = String::new();
        file.read_to_string(&mut text).expect("读包内文件失败");
        text
    };
    let manifest = read("manifest.json");
    let logs = read("logs.txt");
    let summary_text = read("client_summary.json");
    assert!(manifest.contains("\"verified\":true"), "{manifest}");
    assert!(!logs.contains("未按局切片"), "logs 仍是占位");
    assert!(logs.contains("roomSeq="), "logs 未按步切片：{logs}");
    let summary: serde_json::Value =
        serde_json::from_str(&summary_text).expect("client_summary 必须是 JSON");
    let seats = summary["seats"].as_array().expect("seats 数组");
    assert_eq!(seats.len(), 4);
    for seat in seats {
        assert_eq!(seat["clientVersion"], "0.3.0");
        assert_eq!(seat["platform"], "e2e-web");
        assert!(seat["lastRoomSeq"].as_u64().unwrap_or(0) > 0);
    }
}
