//! AI-L3 行为测试：记牌升级（合成牌力/级牌）与队友配合。
//! 所有用例只喂 view 字节 + 合法集 + BotContext，不读 State、不看别人手牌。

use gf_ai::{shape, L3Bot};
use gf_engine::contract::Action;
use gf_table_runtime::{BotContext, BotPolicy};

fn play(cards: Vec<u16>) -> Action {
    Action::Play { cards }
}

// ---------- 合成牌力映射（L3 记牌的地基） ----------

#[test]
fn synth_rank_matches_engine_above_a_level_insert() {
    // 无级牌：自然位 +1（2→1 … A→13，小王 14，大王 15）。
    assert_eq!(shape::synth_rank(0, None), 1);
    assert_eq!(shape::synth_rank(12, None), 13);
    assert_eq!(shape::synth_rank(13, None), 14);
    assert_eq!(shape::synth_rank(14, None), 15);
    // 打 7（level=5，rank_idx=5）：7 升到 A 之上（位 13），8..A 位不变，2..6 各 +1。
    assert_eq!(shape::synth_rank(5, Some(5)), 13);
    assert_eq!(shape::synth_rank(6, Some(5)), 6);
    assert_eq!(shape::synth_rank(12, Some(5)), 12);
    assert_eq!(shape::synth_rank(4, Some(5)), 5);
    // 打 2（level=0）：2 顶到 A 之上，3 是合成序最低位。
    assert_eq!(shape::synth_rank(0, Some(0)), 13);
    assert_eq!(shape::synth_rank(1, Some(0)), 1);
    // 打 A（level=12）：A 升到顶，其余 2..K 不变。
    assert_eq!(shape::synth_rank(12, Some(12)), 13);
    assert_eq!(shape::synth_rank(11, Some(12)), 12);
}

#[test]
fn synth_remaining_bigger_counts_level_as_high() {
    // 打 A（level=12）：A 是最高普通牌。手上无牌、弃牌空时，A 之上只剩两王 4 张。
    let (discarded, hand) = (vec![], vec![]);
    assert_eq!(shape::remaining_bigger_synth(&discarded, &hand, 13, Some(12)), 4);
    // 打 2（level=0）：2 合成位 13，其上同样只剩两王 4 张——L2 按自然点数会误判为 12 张。
    assert_eq!(shape::remaining_bigger_synth(&discarded, &hand, 13, Some(0)), 4);
    let big_natural = shape::remaining_bigger(&discarded, &hand, 0);
    assert_eq!(big_natural, 100, "L2 自然点数口径把 2 当最小，误判 100 张更大");
}

// ---------- 队友配合 ----------

#[test]
fn l3_yields_to_partner_controlling_play() {
    let bot = L3Bot::new();
    // 打 A：搭档出单张大王（控制牌，无人能压），我手上有同型可压牌也应让牌权。
    let view = br#"{"hand":{"cards":[0,1,2,3,4,5,6,7,8,9,10,11]},"seat.levels":[12,12],"discard":{"cards":[]},"lastPlay":{"seat":2,"patternId":"single","cards":[107]},"round.level":12}"#;
    let ctx = BotContext {
        partner: Some(2),
        partner_hand: Some(15),
        own_hand: 12,
        hand_counts: [0; 4],
    };
    let legal = vec![Action::Pass, play(vec![106])];
    assert_eq!(
        bot.decide_with_ctx(view, 0, &legal, &ctx),
        Action::Pass,
        "搭档控制牌必须让牌权"
    );
}

#[test]
fn l3_yields_when_partner_is_closer_to_finish() {
    let bot = L3Bot::new();
    // 搭档只剩 3 张、我 12 张：搭档更接近走完，让牌权帮其冲头游。
    let view = br#"{"hand":{"cards":[0,1,2,3,4,5,6,7,8,9,10,11]},"seat.levels":[5,5],"discard":{"cards":[]},"lastPlay":{"seat":2,"patternId":"pair","cards":[30,31]},"round.level":5}"#;
    let ctx = BotContext {
        partner: Some(2),
        partner_hand: Some(3),
        own_hand: 12,
        hand_counts: [0; 4],
    };
    let legal = vec![Action::Pass, play(vec![40, 41])];
    assert_eq!(
        bot.decide_with_ctx(view, 0, &legal, &ctx),
        Action::Pass,
        "搭档报牌更少时应让牌权"
    );
}

#[test]
fn l3_takes_over_in_endgame_when_partner_hand_is_thick() {
    let bot = L3Bot::new();
    // 我已进收尾区（8 张），搭档牌更厚（15 张）且出的不是控制牌：用最小同型反压冲线。
    let view = br#"{"hand":{"cards":[0,2,4,6,8,10,12,14]},"seat.levels":[5,5],"discard":{"cards":[]},"lastPlay":{"seat":2,"patternId":"pair","cards":[30,31]},"round.level":5}"#;
    let ctx = BotContext {
        partner: Some(2),
        partner_hand: Some(15),
        own_hand: 8,
        hand_counts: [0; 4],
    };
    let legal = vec![Action::Pass, play(vec![40, 41]), play(vec![42, 43])];
    assert_eq!(
        bot.decide_with_ctx(view, 0, &legal, &ctx),
        play(vec![40, 41]),
        "残局且搭档牌更厚时廉价反压"
    );
}

#[test]
fn l3_finishes_in_one_shot_regardless_of_partner() {
    let bot = L3Bot::new();
    // 能一把走完永远优先（先走为赢，不被配合逻辑拦住）。
    let view = br#"{"hand":{"cards":[40,41]},"seat.levels":[5,5],"discard":{"cards":[]},"lastPlay":{"seat":2,"patternId":"pair","cards":[30,31]},"round.level":5}"#;
    let ctx = BotContext {
        partner: Some(2),
        partner_hand: Some(3),
        own_hand: 2,
        hand_counts: [0; 4],
    };
    let legal = vec![Action::Pass, play(vec![40, 41])];
    assert_eq!(bot.decide_with_ctx(view, 0, &legal, &ctx), play(vec![40, 41]));
}

// ---------- 炸弹时机（实战口诀：枪不打四 / 炸七不炸八 / 报牌必拦） ----------

// 我 seat0，手牌 = 四张9(炸弹) + 六张不同点数的散牌（无同型非炸牌可跟对子），
// 对手 seat1 出一对4；此时唯一能压的是炸弹——正好检验「该不该炸」。
const BOMB_TIMING_VIEW: &[u8] = br#"{"hand":{"cards":[14,40,66,92,2,4,6,8,10,12]},"seat.levels":[0,0],"discard":{"cards":[]},"lastPlay":{"seat":1,"patternId":"pair","cards":[30,31]},"round.level":0}"#;
const BOMB_ACTION: [u16; 4] = [14, 40, 66, 92];

fn timing_ctx(foe_count: usize) -> BotContext {
    BotContext {
        partner: Some(2),
        partner_hand: Some(20),
        own_hand: 10,
        hand_counts: [0, foe_count, 0, 0],
    }
}

#[test]
fn l3_gun_does_not_fire_at_four() {
    // 枪不打四：对手剩 4 张，很可能一手走完，炸弹留着别急着丢。
    let bot = L3Bot::new();
    let legal = vec![Action::Pass, play(BOMB_ACTION.to_vec())];
    assert_eq!(
        bot.decide_with_ctx(BOMB_TIMING_VIEW, 0, &legal, &timing_ctx(4)),
        Action::Pass,
        "对手剩 4 张不该开炸"
    );
}

#[test]
fn l3_bombs_when_opponent_reports_three() {
    // 对手报牌 ≤3：必须卡住，炸弹该出就出。
    let bot = L3Bot::new();
    let legal = vec![Action::Pass, play(BOMB_ACTION.to_vec())];
    assert_eq!(
        bot.decide_with_ctx(BOMB_TIMING_VIEW, 0, &legal, &timing_ctx(3)),
        play(BOMB_ACTION.to_vec()),
        "对手剩 3 张必须压"
    );
}

#[test]
fn l3_bomb_seven_but_not_eight() {
    // 炸七不炸八：7 张常见「三张+一炸」该炸；8 张结构未明再等。
    let bot = L3Bot::new();
    let legal = vec![Action::Pass, play(BOMB_ACTION.to_vec())];
    assert_eq!(
        bot.decide_with_ctx(BOMB_TIMING_VIEW, 0, &legal, &timing_ctx(7)),
        play(BOMB_ACTION.to_vec()),
        "对手剩 7 张该炸"
    );
    assert_eq!(
        bot.decide_with_ctx(BOMB_TIMING_VIEW, 0, &legal, &timing_ctx(8)),
        Action::Pass,
        "对手剩 8 张再等等"
    );
}
