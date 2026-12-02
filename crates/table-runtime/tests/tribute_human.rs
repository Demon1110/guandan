//! 第 2 局还贡：真人可选牌提交；15 秒超时按兜底口径自动还贡。
//! 对应 2026-12-02 裁定（decision_record M3-10）。

use gf_engine::contract::Action;
use gf_engine::engine::PHASE_SETTLE;
use gf_table_runtime::room::{AutoReason, Room, RoomConfig, StepOutcome, TRIBUTE_WINDOW_MS};
use gf_table_runtime::PlayerKind;

const YAML: &str =
    include_str!("../../../crates/engine/tests/fixtures/guandan-classic/ruleset.yaml");

fn second_round_room() -> Room {
    let mut room = Room::new_with_ruleset_yaml(
        RoomConfig {
            match_id: "tribute-human".to_owned(),
            ruleset_version: "guandan-classic-1.0.0".to_owned(),
            seed: 0x51ED_0E2E,
            players: vec![PlayerKind::Human; 4],
        },
        YAML,
        "guandan-classic-1.0.0",
    )
    .expect("建桌失败");
    room.start(0).expect("开局失败");
    for _ in 0..20_000 {
        let state = room.state().expect("有状态");
        if state.phase == PHASE_SETTLE {
            break;
        }
        let action = room
            .legal_now()
            .expect("合法动作枚举失败")
            .into_iter()
            .next()
            .expect("行动相位必有合法动作");
        let seat = state.turn_seat;
        room.submit(seat, action, 0).expect("首局提交失败");
    }
    room.next_round(0).expect("续第二局失败");
    room
}

#[test]
fn human_return_tribute_submits_selected_card() {
    let mut room = second_round_room();
    let state = room.state().expect("有状态");
    assert_eq!(
        state.phase,
        gf_engine::engine::PHASE_TRIBUTE,
        "第二局应先还贡"
    );
    let deadline = room.turn_deadline_ms().expect("还贡窗口已开");
    assert_eq!(deadline, TRIBUTE_WINDOW_MS, "还贡窗口固定 15 秒");

    let seat = state.turn_seat;
    let candidates: Vec<u16> = room
        .legal_now()
        .expect("还贡候选")
        .into_iter()
        .filter_map(|a| match a {
            Action::TributeReturn { card } => Some(card),
            _ => None,
        })
        .collect();
    assert!(!candidates.is_empty(), "受贡方必须至少有一张可还牌");
    let picked = candidates[candidates.len() / 2];

    let outcome = room
        .submit(seat, Action::TributeReturn { card: picked }, 1_000)
        .expect("真人还贡被拒");
    assert!(matches!(outcome, StepOutcome::Applied { .. }));
    let state = room.state().expect("有状态");
    let last = state.tribute_events.last().expect("应记录还贡事件");
    assert!(last.is_return, "事件应标记为还贡");
    assert_eq!((last.from, last.to, last.card), (seat, last.to, picked));
}

#[test]
fn timeout_return_uses_default_card() {
    let mut room = second_round_room();
    let state = room.state().expect("有状态");
    assert_eq!(state.phase, gf_engine::engine::PHASE_TRIBUTE);
    let seat = state.turn_seat;
    let expected = room
        .engine()
        .tribute_return_default(state)
        .expect("应有默认还贡牌");

    let outcome = room.step(TRIBUTE_WINDOW_MS + 1).expect("超时托管失败");
    match outcome {
        StepOutcome::Applied {
            seat: acted,
            action,
            auto,
        } => {
            assert_eq!(acted, seat);
            match action {
                Action::TributeReturn { card } => assert_eq!(card, expected, "超时应还兜底牌"),
                other => panic!("期望还贡动作，实际 {other:?}"),
            }
            assert_eq!(auto, Some(AutoReason::Timeout));
        }
        other => panic!("期望自动还贡，实际 {other:?}"),
    }
}
