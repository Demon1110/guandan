//! 炸弹时机实战口诀在 L0/L1/L2/L3 各档的一致性验证。
//! 只喂 view 字节 + 合法集 + BotContext（公开报牌张数），不读 State、不看手牌内容。

use gf_ai::{L0Bot, L1Bot, L2Bot, L3Bot};
use gf_engine::contract::Action;
use gf_table_runtime::{BotContext, BotPolicy, HandPlan, HandPlanCard, HandPlanGroup};

fn play(cards: Vec<u16>) -> Action {
    Action::Play { cards }
}

// 我 seat0：四张9(炸弹) + 六张不同点数散牌（无同型非炸牌可跟对子），
// 对手 seat1 出一对4；唯一能压的是炸弹——正好检验「该不该炸」。
const VIEW: &[u8] = br#"{"hand":{"cards":[14,40,66,92,2,4,6,8,10,12]},"seat.levels":[0,0],"discard":{"cards":[]},"lastPlay":{"seat":1,"patternId":"pair","cards":[30,31]},"round.level":0}"#;
const BOMB: [u16; 4] = [14, 40, 66, 92];

fn ctx(foe_count: usize) -> BotContext {
    BotContext {
        partner: Some(2),
        partner_hand: Some(20),
        own_hand: 10,
        hand_counts: [0, foe_count, 0, 0],
    }
}

// 静态 plan：把六张散牌标为散张、四张9标成一个炸弹组，跟牌不允许拆组。
fn plan() -> HandPlan {
    HandPlan {
        groups: vec![HandPlanGroup {
            pattern_id: "bomb-4".to_owned(),
            cards: BOMB.to_vec(),
            power: 11,
        }],
        singles: [2u16, 4, 6, 8, 10, 12]
            .into_iter()
            .map(|card| HandPlanCard { card, power: card as u32 })
            .collect(),
        single_count: 6,
        follow_single: None,
    }
}

// ---------- L1 / L2 / L3：完整口诀 ----------

#[test]
fn l1_l2_l3_gun_does_not_fire_at_four() {
    let legal = vec![Action::Pass, play(BOMB.to_vec())];
    assert_eq!(L1Bot.decide_with_ctx(VIEW, 0, &legal, &ctx(4)), Action::Pass, "L1 枪不打四");
    assert_eq!(L2Bot.decide_with_ctx(VIEW, 0, &legal, &ctx(4)), Action::Pass, "L2 枪不打四");
    assert_eq!(L3Bot::new().decide_with_ctx(VIEW, 0, &legal, &ctx(4)), Action::Pass, "L3 枪不打四");
}

#[test]
fn l1_l2_l3_bomb_when_opponent_reports_three() {
    let legal = vec![Action::Pass, play(BOMB.to_vec())];
    assert_eq!(L1Bot.decide_with_ctx(VIEW, 0, &legal, &ctx(3)), play(BOMB.to_vec()), "L1 报牌必拦");
    assert_eq!(L2Bot.decide_with_ctx(VIEW, 0, &legal, &ctx(3)), play(BOMB.to_vec()), "L2 报牌必拦");
    assert_eq!(
        L3Bot::new().decide_with_ctx(VIEW, 0, &legal, &ctx(3)),
        play(BOMB.to_vec()),
        "L3 报牌必拦"
    );
}

#[test]
fn l1_l2_l3_bomb_seven_but_not_eight() {
    let legal = vec![Action::Pass, play(BOMB.to_vec())];
    for (label, bot3) in [("L3", Some(L3Bot::new()))] {
        assert_eq!(
            L1Bot.decide_with_ctx(VIEW, 0, &legal, &ctx(7)),
            play(BOMB.to_vec()),
            "{label} 炸七（L1）"
        );
        assert_eq!(
            L1Bot.decide_with_ctx(VIEW, 0, &legal, &ctx(8)),
            Action::Pass,
            "{label} 不炸八（L1）"
        );
        if let Some(bot) = bot3 {
            assert_eq!(
                bot.decide_with_ctx(VIEW, 0, &legal, &ctx(7)),
                play(BOMB.to_vec()),
                "{label} 炸七"
            );
            assert_eq!(
                bot.decide_with_ctx(VIEW, 0, &legal, &ctx(8)),
                Action::Pass,
                "{label} 不炸八"
            );
        }
    }
    assert_eq!(L2Bot.decide_with_ctx(VIEW, 0, &legal, &ctx(7)), play(BOMB.to_vec()), "L2 炸七");
    assert_eq!(L2Bot.decide_with_ctx(VIEW, 0, &legal, &ctx(8)), Action::Pass, "L2 不炸八");
}

// ---------- L0：基础口诀（只在 plan 路径放行炸弹） ----------

#[test]
fn l0_basic_bomb_timing_via_plan() {
    let legal = vec![Action::Pass, play(BOMB.to_vec())];
    let p = plan();
    // 对手报牌 ≤3、剩 7：基础口诀放行炸弹。
    assert_eq!(
        L0Bot.decide_with_plan(VIEW, 0, &legal, &ctx(3), Some(&p)),
        play(BOMB.to_vec()),
        "L0 报牌必拦"
    );
    assert_eq!(
        L0Bot.decide_with_plan(VIEW, 0, &legal, &ctx(7), Some(&p)),
        play(BOMB.to_vec()),
        "L0 炸七"
    );
    // 剩 4 / 8：保持简单档"不主动炸"的定位。
    assert_eq!(
        L0Bot.decide_with_plan(VIEW, 0, &legal, &ctx(4), Some(&p)),
        Action::Pass,
        "L0 枪不打四"
    );
    assert_eq!(
        L0Bot.decide_with_plan(VIEW, 0, &legal, &ctx(8), Some(&p)),
        Action::Pass,
        "L0 不炸八"
    );
}

#[test]
fn l0_without_ctx_keeps_legacy_no_bomb() {
    // 旧入口（BotContext::default，hand_counts 全 0）：退化为原来的"跟牌不用炸弹"。
    let legal = vec![Action::Pass, play(BOMB.to_vec())];
    assert_eq!(
        L0Bot.decide_with_plan(VIEW, 0, &legal, &BotContext::default(), Some(&plan())),
        Action::Pass
    );
}
