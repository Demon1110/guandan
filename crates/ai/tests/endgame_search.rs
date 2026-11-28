//! 残局精确搜索测试：判定口径一致、确定性、算力可控、决策合理。

use gf_ai::endgame::{enumerate_plays, search_actions, SearchConfig};
use gf_engine::contract::Action;
use gf_table_runtime::classic_judge;

#[test]
fn enumerate_plays_covers_all_legal_shapes() {
    // 打 2（level=0）。手牌：对3、三张5、顺子 6-7-8-9-10、炸弹 K×4、小王、大王。
    let judge = classic_judge(Some(0));
    let hand: Vec<u16> = vec![
        2, 3, // 3
        8, 9, 10, // 5
        12, 14, 16, 18, 20, // 6..10
        44, 45, 46, 47, // K 四张（rank=11: 11*2=22..；这里用 rank 11 = id 22..29）
        104, 106,
    ];
    let plays = enumerate_plays(&hand, None, &judge);
    assert!(plays.len() >= 8, "应枚举出多种牌型：{}", plays.len());
    // 单张必在。
    assert!(plays.iter().any(|p| p == &[104]));
    // 对子必在。
    assert!(plays.iter().any(|p| p == &[2, 3]));
    // 顺子 6-10 必在（id 12,14,16,18,20）。
    assert!(plays.iter().any(|p| p == &[12, 14, 16, 18, 20]));
    // 所有候选都是升序去重。
    for p in &plays {
        assert!(p.windows(2).all(|w| w[0] < w[1]), "候选牌须升序去重: {p:?}");
    }
}

#[test]
fn enumerate_plays_respects_beating_last() {
    let judge = classic_judge(Some(0));
    let hand: Vec<u16> = vec![2, 3, 8, 9, 20, 22]; // 对3、对5、单10、单J
    let last = judge.recognize(&[6, 7]).expect("对4 合法"); // 上家对4
    let plays = enumerate_plays(&hand, Some(&last), &judge);
    // 对5 能压对4；对3 不能。
    assert!(plays.iter().any(|p| p == &[8, 9]), "对5 应能压对4");
    assert!(!plays.iter().any(|p| p == &[2, 3]), "对3 不能压对4");
    // 单张不能压对子。
    assert!(!plays.iter().any(|p| p.len() == 1), "单张不能压对子");
}

#[test]
fn search_is_deterministic() {
    let hand: Vec<u16> = vec![2, 3, 8, 9, 12, 14, 16];
    let discarded: Vec<u16> = vec![30, 31, 40, 41, 50, 51, 104, 105];
    let legal: Vec<Action> = vec![
        Action::Pass,
        Action::Play { cards: vec![2, 3] },
        Action::Play { cards: vec![8, 9] },
        Action::Play { cards: vec![12, 14, 16] },
    ];
    let cfg = SearchConfig { samples: 4, max_depth: 4, node_budget: 4000, ..Default::default() };
    let a = search_actions(&hand, &discarded, Some(0), 0, 2, 7, &legal, &cfg);
    let b = search_actions(&hand, &discarded, Some(0), 0, 2, 7, &legal, &cfg);
    assert_eq!(a, b, "同输入必须同输出（确定性）");
    assert!(!a.is_empty());
    assert!(a[0].score >= a[a.len() - 1].score, "结果按分数降序");
}

#[test]
fn search_prefers_finishing_hand() {
    // 我手牌只剩一个对子，且 legal 里有"一把出完"的选项——搜索应给它最高分。
    let hand: Vec<u16> = vec![2, 3];
    let discarded: Vec<u16> = vec![104, 105, 106, 107];
    let finish = vec![2, 3];
    let legal: Vec<Action> = vec![
        Action::Play { cards: finish.clone() },
        Action::Play { cards: vec![2] },
    ];
    let cfg = SearchConfig { samples: 4, max_depth: 4, node_budget: 4000, ..Default::default() };
    let out = search_actions(&hand, &discarded, Some(0), 0, 2, 20, &legal, &cfg);
    assert_eq!(out[0].cards, finish, "能一把走完应得最高分");
}

#[test]
fn search_budget_keeps_it_bounded() {
    // 大残局 + 高预算也不应爆炸：节点预算封顶后快速返回。
    let hand: Vec<u16> = (0..12).map(|i| i * 2).collect();
    let discarded: Vec<u16> = vec![];
    let legal: Vec<Action> = hand.iter().map(|&c| Action::Play { cards: vec![c] }).collect();
    let cfg = SearchConfig { samples: 2, max_depth: 3, node_budget: 200, ..Default::default() };
    let out = search_actions(&hand, &discarded, Some(0), 0, 2, 12, &legal, &cfg);
    assert_eq!(out.len(), legal.len());
}
