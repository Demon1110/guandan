//! AI-L3（`expert` 档）：在 L1 取舍之上补两块「像真人」的能力。
//!
//! 相对 L2 的差别只在**在合法集里怎么挑**（输入仍是 view 字节 + 合法集 + 搭档状态 + 推荐拆分，
//! 不看别人手牌、不读 State、不改判定）：
//!
//! 1. **记牌升级**（`memory`）：按引擎合成牌力（`levelInsert=above-A`，级牌升到 A 之上、
//!    红桃级牌是百搭）判断控制牌与剩余大牌，修掉 L2「级牌当小牌、百搭不统计」的盲点。
//!    用 `Mutex<L3Memory>` 跨步记住已出现的牌（`view.discard` 增量合并），不额外读状态。
//! 2. **队友配合**（`cooperate`）：搭档领出/出牌时按「谁更接近走完」决定让牌还是接管；
//!    自己残局且搭档报牌少时用控制牌卡位、给搭档送牌权；搭档已是控制牌时无条件让。
//!
//! 炸弹时机沿用 L2 的「按手上炸弹数定门槛」，但门槛比较改用合成牌力。
//! 决策仍是确定性整数判断（有状态仅用于记忆公开牌，不接时钟、不随机）。

use std::cmp::Reverse;
use std::sync::Mutex;

use gf_engine::contract::Action;
use gf_table_runtime::{BotContext, BotPolicy, HandPlan};

use crate::l0::L0Bot;
use crate::shape::{
    bomb_count_in_hand, cards_key_of, count_of, is_bomb_shape, rank_of, synth_rank, top_rank_of,
};
use crate::view_scan;

/// 跨步记忆：只记「公开可见的牌」（`discard` + 每手 `lastPlay`），不做私有状态推断。
#[derive(Debug, Default)]
struct L3Memory {
    /// 已见过的牌 id（去重）。由 view.discard 增量合并，跨步只增不减。
    seen: Vec<u16>,
}

impl L3Memory {
    /// 把当前 view 的公共弃牌堆并入记忆，返回合并后的「已见牌」切片。
    fn observe(&mut self, view: &[u8]) -> Vec<u16> {
        let discard = view_scan::discard_cards(view);
        if discard.len() > self.seen.len() {
            // discard 单调增长；补入尾部新增的牌（canonical 视图内牌 id 升序）。
            for &card in &discard[self.seen.len()..] {
                if !self.seen.contains(&card) {
                    self.seen.push(card);
                }
            }
        }
        self.seen.clone()
    }
}

/// AI-L3 有状态 bot（内部记忆公开牌，跨线程可移动）。
#[derive(Debug, Default)]
pub struct L3Bot {
    memory: Mutex<L3Memory>,
}

impl L3Bot {
    pub fn new() -> Self {
        Self::default()
    }
}

impl BotPolicy for L3Bot {
    fn decide(&self, view_bytes: &[u8], seat: u8) -> Action {
        L0Bot.decide(view_bytes, seat)
    }

    fn decide_with_legal(&self, view_bytes: &[u8], seat: u8, legal: &[Action]) -> Action {
        choose(
            view_bytes,
            seat,
            legal,
            &BotContext::default(),
            None,
            &self.memory,
        )
    }

    fn decide_with_ctx(
        &self,
        view_bytes: &[u8],
        seat: u8,
        legal: &[Action],
        ctx: &BotContext,
    ) -> Action {
        choose(view_bytes, seat, legal, ctx, None, &self.memory)
    }

    fn decide_with_plan(
        &self,
        view_bytes: &[u8],
        seat: u8,
        legal: &[Action],
        ctx: &BotContext,
        plan: Option<&HandPlan>,
    ) -> Action {
        choose(view_bytes, seat, legal, ctx, plan, &self.memory)
    }
}

/// 记牌升级 + 队友配合的核心取舍。
fn choose(
    view: &[u8],
    seat: u8,
    legal: &[Action],
    ctx: &BotContext,
    plan: Option<&HandPlan>,
    memory: &Mutex<L3Memory>,
) -> Action {
    let hand = match view_scan::try_hand_cards(view) {
        Ok(h) => h,
        Err(_) => {
            return legal
                .iter()
                .filter(|a| count_of(a) > 0)
                .min_by_key(|a| (top_rank_of(a), cards_key_of(a)))
                .cloned()
                .unwrap_or(Action::Pass);
        }
    };
    let hand_len = hand.len();
    let plays: Vec<&Action> = legal.iter().filter(|a| count_of(a) > 0).collect();
    if plays.is_empty() {
        return Action::Pass;
    }
    let level = view_scan::round_level(view);
    // 记牌升级：合并公开弃牌堆，用合成牌力判断控制牌。
    let seen = memory.lock().map_or_else(|_| Vec::new(), |mut m| m.observe(view));

    // ① 能一次出完就直接出完（同张数多条取牌力最小）——先走为赢，队友配合不让位于此。
    if let Some(finish) = plays
        .iter()
        .filter(|a| count_of(a) == hand_len)
        .min_by_key(|a| (synth_top(a, level), cards_key_of(a)))
    {
        return (*finish).clone();
    }

    let following = view_scan::is_following(view, seat);
    if !following {
        // 领出：照推荐拆分最小组走；记牌把「出手即无人能压」的控制牌留到收尾。
        if let Some(action) = plan.and_then(crate::plan::lead_from_plan) {
            return action;
        }
        return lead(&plays, &seen, &hand, level);
    }

    let last_seat = view_scan::last_play_seat(view);
    let last_cards = view_scan::last_play_cards(view);
    let last_is_bomb = view_scan::last_play_pattern_id(view)
        .map(|id| id.starts_with("bomb") || id == "joker-bomb")
        .unwrap_or(false);

    // ② 队友配合：搭档这手牌权，按「谁更接近走完 + 是否为控制牌」决定让/接管。
    if let Some(partner) = ctx.partner {
        if last_seat == Some(partner) {
            if let Some(action) = cooperate(
                &plays, &seen, &hand, ctx, &last_cards, last_is_bomb, level, plan,
            ) {
                return action;
            }
        }
    }

    // ③ 跟牌：同张数、不拆组的候选里取合成牌力最小；必要时才按炸弹数门槛开炸。
    follow(
        &plays,
        &seen,
        &hand,
        &last_cards,
        last_is_bomb,
        level,
        plan,
        ctx,
        seat,
    )
}

/// 动作顶牌的合成点数位。
fn synth_top(action: &Action, level: Option<u8>) -> u16 {
    crate::shape::cards_of(action)
        .iter()
        .copied()
        .map(|c| synth_rank(rank_of(c), level))
        .max()
        .unwrap_or(0)
}

/// 领出：优先多张牌型清手；记牌档把控制牌留后（先出能被压的，控制牌留作收尾牌权）。
fn lead(plays: &[&Action], seen: &[u16], hand: &[u16], level: Option<u8>) -> Action {
    let normal: Vec<&Action> = plays.iter().copied().filter(|a| !is_bomb_shape(a)).collect();
    let pool: Vec<&Action> = if normal.is_empty() {
        plays.to_vec()
    } else {
        normal
    };
    if let Some(best) = pool
        .iter()
        .copied()
        .filter(|a| !crate::shape::is_controller_synth(seen, hand, a, level))
        .min_by_key(|a| (Reverse(count_of(a)), synth_top(a, level), cards_key_of(a)))
    {
        return best.clone();
    }
    pool.into_iter()
        .min_by_key(|a| (Reverse(count_of(a)), synth_top(a, level), cards_key_of(a)))
        .cloned()
        .unwrap_or(Action::Pass)
}

/// 队友配合：搭档出牌时的让牌/接管。返回 `None` 表示"不特殊处理，走普通跟牌"。
fn cooperate(
    plays: &[&Action],
    seen: &[u16],
    hand: &[u16],
    ctx: &BotContext,
    last_cards: &[u16],
    last_is_bomb: bool,
    level: Option<u8>,
    plan: Option<&HandPlan>,
) -> Option<Action> {
    let hand_len = hand.len();
    // 搭档一手就走完的牌在自己手里能接走时，不必抢——但搭档已锁定名次时不压。
    let partner_lead = Action::Play {
        cards: last_cards.to_vec(),
    };
    let partner_controls = crate::shape::is_controller_synth(seen, hand, &partner_lead, level);
    let partner_hand = ctx.partner_hand.unwrap_or(27);

    // 搭档已控制这手（无人能压）：无条件让牌权，不用自己的大牌去蹭。
    if partner_controls {
        return Some(Action::Pass);
    }

    // 搭档比自己更接近走完（报牌更少）：让牌权，帮搭档冲头游/二游。
    if partner_hand <= hand_len {
        return Some(Action::Pass);
    }

    // 搭档出的是炸弹收尾：让，别用更大的炸弹压自己人。
    if last_is_bomb {
        return Some(Action::Pass);
    }

    // 自己已进收尾区（≤8 张）且搭档牌更厚：用最小同型非炸牌廉价反压，把牌权拿回来冲线。
    if hand_len <= 8 {
        let cheap = same_shape(plays, last_cards.len(), plan)
            .into_iter()
            .filter(|a| !is_bomb_shape(a))
            .min_by_key(|a| (synth_top(a, level), cards_key_of(a)))
            .cloned();
        return Some(cheap.unwrap_or(Action::Pass));
    }

    None
}

/// 跟牌：同张数、不拆组的候选里取合成牌力最小；炸弹按实战口诀择机而动。
fn follow(
    plays: &[&Action],
    seen: &[u16],
    hand: &[u16],
    last_cards: &[u16],
    last_is_bomb: bool,
    level: Option<u8>,
    plan: Option<&HandPlan>,
    ctx: &BotContext,
    seat: u8,
) -> Action {
    let candidates = same_shape(plays, last_cards.len(), plan);
    let last_top = last_cards
        .iter()
        .copied()
        .map(|c| synth_rank(rank_of(c), level))
        .max()
        .unwrap_or(0);

    if !last_is_bomb {
        if let Some(best) = candidates
            .iter()
            .copied()
            .min_by_key(|a| (synth_top(a, level), cards_key_of(a)))
        {
            // 残局（≤10 张）：优先用「无人能压」的控制牌锁牌权收尾。
            if hand.len() <= 10 {
                if let Some(ctrl) = candidates
                    .iter()
                    .copied()
                    .filter(|a| crate::shape::is_controller_synth(seen, hand, a, level))
                    .min_by_key(|a| (synth_top(a, level), cards_key_of(a)))
                {
                    return ctrl.clone();
                }
            }
            return best.clone();
        }
        // follow_single 与 legal 在"王压王"等边界上口径可能不一致，先在 legal 里核对。
        if let Some(action) = plan.and_then(crate::plan::follow_single_from_plan) {
            if plays.iter().any(|p| **p == action) {
                return action;
            }
        }
    } else if let Some(best) = candidates
        .iter()
        .copied()
        .min_by_key(|a| (synth_top(a, level), cards_key_of(a)))
    {
        return best.clone();
    }

    // 炸弹时机：实战口诀（枪不打四 / 炸七不炸八 / 对手报牌必拦）+ 炸弹牌力保留。
    let bombs = bomb_count_in_hand(hand);
    let worth_bomb = crate::bomb_timing::worth_bomb(
        ctx,
        seat,
        hand.len(),
        bombs,
        last_is_bomb,
        last_top,
        crate::bomb_timing::BombTiming::Full,
    );
    if worth_bomb {
        if let Some(bomb) = plays
            .iter()
            .filter(|a| is_bomb_shape(a))
            .min_by_key(|a| (synth_top(a, level), count_of(a), cards_key_of(a)))
        {
            return (*bomb).clone();
        }
    }
    Action::Pass
}

/// 同张数的非炸弹候选；给了推荐拆分就优先留「整组出」的，全被拆组时退回全量。
fn same_shape<'a>(plays: &[&'a Action], need: usize, plan: Option<&HandPlan>) -> Vec<&'a Action> {
    let all: Vec<&Action> = plays
        .iter()
        .copied()
        .filter(|a| count_of(a) == need && !is_bomb_shape(a))
        .collect();
    match plan {
        Some(p) => {
            let kept: Vec<&Action> = all
                .iter()
                .copied()
                .filter(|a| !crate::plan::splits_plan(crate::plan::action_cards(a), p))
                .collect();
            if kept.is_empty() { all } else { kept }
        }
        None => all,
    }
}
