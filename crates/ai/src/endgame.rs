//! 残局精确搜索（路线 B）：信息集采样 + 完美信息 DFS。
//!
//! 信息隔离纪律：bot 只能看 `view(seat)` 与公开弃牌堆。残局时「未见牌」= 全牌 -
//! 弃牌堆 - 自己手牌，按各座位剩余张数采样分配到假想手牌（信息集蒙特卡洛），
//! 在每副假想局里用引擎口径做完美信息搜索，统计各候选动作的期望名次。
//!
//! - 判定全部走 `gf_engine::endgame::PatternJudge`（复用 recognize/beats，口径唯一）；
//! - 采样用确定性伪随机（种子来自公开牌集合），**不接时钟、不用线程随机**，同输入同输出；
//! - 只在残局（各家手牌数 ≤ 阈值）启用，采样副数与搜索深度有上限，单次决策可控。

use gf_engine::contract::Action;
use gf_engine::endgame::{PatternInfo, PatternJudge};

use crate::shape::{cards_of, rank_of};

/// 搜索配置：残局阈值与算力上限。
#[derive(Clone, Copy, Debug)]
pub struct SearchConfig {
    /// 每家手牌数都 ≤ 此值时启用残局搜索。
    pub max_hand: usize,
    /// 信息集采样副数。
    pub samples: usize,
    /// 完美信息 DFS 最大深度（层数）。
    pub max_depth: usize,
    /// 单次决策的节点上限（防组合爆炸，超出降级）。
    pub node_budget: usize,
}

impl Default for SearchConfig {
    fn default() -> Self {
        Self {
            max_hand: 12,
            samples: 4,
            max_depth: 5,
            node_budget: 8_000,
        }
    }
}

/// 确定性 xorshift32：种子取自公开牌集合，不使用系统时钟/线程随机。
struct Rng(u32);

impl Rng {
    fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }

    fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    /// Fisher–Yates 洗牌（原地，确定性）。
    fn shuffle<T>(&mut self, xs: &mut [T]) {
        for i in (1..xs.len()).rev() {
            let j = (self.next_u32() as usize) % (i + 1);
            xs.swap(i, j);
        }
    }
}

/// 由公开牌集合派生稳定种子（与顺序无关的异或 + 加权，避免只换序就变采样）。
fn seed_from_cards(cards: &[u16], level: Option<u8>) -> u32 {
    // wrapping_mul：level 较大时普通乘法在 debug 下会溢出 panic（wrapping 语义更稳）。
    let mut s = 0x9e37_79b9u32 ^ (level.unwrap_or(0) as u32).wrapping_mul(0x85eb_ca6b);
    for &c in cards {
        let v = (c as u32).wrapping_mul(0x27d4_eb2d);
        s ^= v ^ (v >> 15);
    }
    s.max(1)
}

/// 一副完整牌：两副牌 = 108 张（普通牌 id 0..103 + 王 104..107）。
fn full_deck() -> Vec<u16> {
    (0u16..108).collect()
}

/// 从其座位视角不可见的牌：全牌 - 弃牌堆 - 自己手牌。
fn unseen_cards(discarded: &[u16], hand: &[u16]) -> Vec<u16> {
    let mut unseen = full_deck();
    unseen.retain(|c| !discarded.contains(c) && !hand.contains(c));
    unseen
}

/// 采样一副假想局面：把未见牌按各座位剩余张数分配。
/// `seat`=自己、`partner`=搭档，其余两座为对手；返回四家的假想手牌。
///
/// 张数来源：`view` 只给自己手牌数与弃牌堆；搭档数来自 `BotContext.partner_hand`；
/// 对手数用「未见牌总数 - 搭档数」按两家均分（信息集采样的合理假设），不读真实 State。
fn sample_deal(
    unseen: &[u16],
    my_hand: &[u16],
    my_seat: u8,
    partner: u8,
    partner_hand: usize,
    rng: &mut Rng,
) -> [Vec<u16>; 4] {
    let mut pool = unseen.to_vec();
    rng.shuffle(&mut pool);
    let opponents: Vec<u8> = (0u8..4)
        .filter(|s| *s != my_seat && *s != partner)
        .collect();
    // 搭档拿 partner_hand 张；未见牌剩下的由两个对手均分。
    let partner_n = partner_hand.min(pool.len());
    let rest = pool.len() - partner_n;
    let (o0_n, o1_n) = (rest / 2, rest - rest / 2);

    let mut tables: [Vec<u16>; 4] = [vec![], vec![], vec![], vec![]];
    tables[my_seat as usize] = my_hand.to_vec();
    let mut cur = 0usize;
    let take = |pool: &[u16], cur: &mut usize, n: usize| -> Vec<u16> {
        let end = (*cur + n).min(pool.len());
        let v = pool[*cur..end].to_vec();
        *cur = end;
        v
    };
    tables[partner as usize] = take(&pool, &mut cur, partner_n);
    if let Some(&s) = opponents.first() {
        tables[s as usize] = take(&pool, &mut cur, o0_n);
    }
    if let Some(&s) = opponents.get(1) {
        tables[s as usize] = take(&pool, &mut cur, o1_n);
    }
    tables
}

/// 枚举一家手牌里所有「能压过 last」的合法出牌（残局手牌小，组合可控）。
/// 只生成引擎已声明牌型的候选，判定全交给 judge（口径唯一）。
/// 返回去重后的候选（牌 id 升序），含 Pass 之外的所有可出牌组。
pub fn enumerate_plays(hand: &[u16], last: Option<&PatternInfo>, judge: &PatternJudge) -> Vec<Vec<u16>> {
    let mut out: Vec<Vec<u16>> = Vec::new();
    let mut seen: std::collections::BTreeSet<Vec<u16>> = std::collections::BTreeSet::new();

    let mut push = |cards: &mut Vec<u16>| {
        cards.sort_unstable();
        cards.dedup();
        if seen.contains(cards) {
            return;
        }
        if judge.can_play(cards, last).is_some() {
            seen.insert(cards.clone());
            out.push(cards.clone());
        }
    };

    // 单张。
    for &c in hand {
        push(&mut vec![c]);
    }
    // 同点数 2..8 张（对/三/炸弹）；王单列一组。
    let mut by_rank: std::collections::BTreeMap<u16, Vec<u16>> = std::collections::BTreeMap::new();
    for &c in hand {
        by_rank.entry(rank_of(c)).or_default().push(c);
    }
    for ids in by_rank.values() {
        for k in 2..=ids.len().min(8) {
            // 同点数内取前 k 张（同点数牌等价，无需枚举全部组合）。
            push(&mut ids[..k].to_vec());
        }
    }
    // 连续牌型：按 rank 窗口，每点取一张代表，生成顺子/同花顺/连对/钢板的候选形状；
    // 具体花色组合由 recognize 任取其一即可（同型同点等价）。
    let ranks: Vec<u16> = by_rank.keys().copied().filter(|r| *r < 13).collect();
    for window in ranks.windows(5) {
        let mut one_each = Vec::new();
        let mut same_suit: [Option<u16>; 4] = [None; 4];
        let mut ok = true;
        for &r in window {
            let Some(ids) = by_rank.get(&r) else { ok = false; break; };
            one_each.push(ids[0]);
            for &c in ids {
                let suit = if c >= 104 { 4 } else { (c / 26) as usize };
                if suit < 4 { same_suit[suit] = Some(c); }
            }
        }
        if !ok { continue; }
        push(&mut one_each); // 顺子（含可能的同花顺，judge 会识别）
        for s in 0..4 {
            let group: Vec<u16> = same_suit[s].into_iter().collect();
            if !group.is_empty() { push(&mut group.clone()); }
        }
    }
    for window in ranks.windows(3) {
        if window.iter().all(|r| by_rank.get(r).is_some_and(|v| v.len() >= 2)) {
            let mut g = Vec::new();
            for &r in window { g.extend_from_slice(&by_rank[&r][..2]); }
            push(&mut g); // 三连对 plate-3
        }
    }
    for window in ranks.windows(2) {
        if window.iter().all(|r| by_rank.get(r).is_some_and(|v| v.len() >= 3)) {
            let mut g = Vec::new();
            for &r in window { g.extend_from_slice(&by_rank[&r][..3]); }
            push(&mut g); // 钢板 steel-2
        }
    }
    // 王炸：任意 2 大 + 2 小的组合（judge 认 joker-bomb）。
    let jokers: Vec<u16> = hand.iter().copied().filter(|c| *c >= 104).collect();
    if jokers.len() >= 4 {
        push(&mut jokers[..4].to_vec());
    }
    out
}

/// 局面节点（假想局）：四家手牌、当前行动座位、本墩最后一手。
#[derive(Clone)]
struct Node {
    hands: [Vec<u16>; 4],
    turn: u8,
    last: Option<PatternInfo>,
    last_seat: Option<u8>,
    /// 连续过牌数（达到 3 家过牌清墩，重新领出）。
    passes: u8,
}

/// 评估终局：返回「我方队」的得分（越大越好）。
/// 名次串里越靠前越好：头游 100、二游 70、三游 40、末游 10；搭档也在前二额外加成。
fn score_finish(finish_order: &[u8], my_seat: u8, partner: u8) -> i32 {
    let rank_of_seat = |s: u8| finish_order.iter().position(|&x| x == s).map(|p| p + 1);
    let mine = rank_of_seat(my_seat).unwrap_or(4);
    let mate = rank_of_seat(partner).unwrap_or(4);
    let base = match mine { 1 => 100, 2 => 70, 3 => 40, _ => 10 };
    let bonus = if mate <= 2 { 15 } else if mate == 3 { 5 } else { 0 };
    base + bonus
}

/// 完美信息 DFS（minimax）。我方队取 max、对手队取 min。
fn search(
    node: &Node,
    depth: usize,
    my_seat: u8,
    partner: u8,
    judge: &PatternJudge,
    cfg: &SearchConfig,
    budget: &mut usize,
    finish: &mut Vec<u8>,
) -> i32 {
    if *budget == 0 || depth == 0 || finish.len() >= 4 {
        return score_finish(finish, my_seat, partner);
    }
    // 当前座位已出完 → 找下一个未出完的座位行动。
    let mut turn = node.turn;
    if node.hands[turn as usize].is_empty() {
        let Some(next) = (0..4u8).find(|s| !node.hands[*s as usize].is_empty()) else {
            return score_finish(finish, my_seat, partner);
        };
        turn = next;
    }
    *budget = budget.saturating_sub(1);

    let hand = &node.hands[turn as usize];
    let mut plays = enumerate_plays(hand, node.last.as_ref(), judge);
    // 只有跟牌态（last 存在且非自己出的）可过；领出态必须出牌。空 Vec = Pass。
    let can_pass = node.last.is_some() && node.last_seat != Some(turn);
    if can_pass {
        plays.push(Vec::new());
    }
    if plays.is_empty() {
        return score_finish(finish, my_seat, partner);
    }

    let friendly = turn == my_seat || turn == partner;
    let mut best = if friendly { i32::MIN / 4 } else { i32::MAX / 4 };

    for cards in plays {
        let (next_last, next_seat, next_passes) = if cards.is_empty() {
            // Pass：本墩过牌记录，达到三家过则清墩。
            let p = node.passes + 1;
            if p >= 3 {
                (None, None, 0)
            } else {
                (node.last.clone(), node.last_seat, p)
            }
        } else {
            let info = judge.recognize(&cards);
            (info, Some(turn), 0)
        };
        let mut hands = node.hands.clone();
        if !cards.is_empty() {
            hands[turn as usize].retain(|c| !cards.contains(c));
        }
        let mut finish2 = finish.clone();
        if hands[turn as usize].is_empty() && !finish2.contains(&turn) {
            finish2.push(turn);
        }
        // 下一行动座位：跟牌顺延；清墩后由最后出牌者领出。
        let next_turn = if next_last.is_none() {
            next_seat.unwrap_or((turn + 1) % 4)
        } else {
            (turn + 1) % 4
        };
        let child = Node {
            hands,
            turn: next_turn,
            last: next_last,
            last_seat: next_seat,
            passes: next_passes,
        };
        let val = search(
            &child,
            depth - 1,
            my_seat,
            partner,
            judge,
            cfg,
            budget,
            &mut finish2,
        );
        if friendly {
            best = best.max(val);
        } else {
            best = best.min(val);
        }
        if *budget == 0 {
            break;
        }
    }
    if best == i32::MIN / 4 || best == i32::MAX / 4 {
        score_finish(finish, my_seat, partner)
    } else {
        best
    }
}

/// 搜索结论：每个候选动作的期望分。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoredAction {
    pub cards: Vec<u16>,
    pub score: i32,
}

/// 残局搜索主入口：对 `legal` 里的每个候选动作，采样多副假想局并做 minimax，
/// 返回按期望分降序的候选（分高者优）。
///
/// 输入全部来自公开信息：`my_hand` / `discarded` / `round_level` 来自 view，
/// `partner_hand` 来自 BotContext，`legal` 为引擎给本座的合法集。
pub fn search_actions(
    my_hand: &[u16],
    discarded: &[u16],
    round_level: Option<u8>,
    my_seat: u8,
    partner: u8,
    partner_hand: usize,
    legal: &[Action],
    cfg: &SearchConfig,
) -> Vec<ScoredAction> {
    let candidates: Vec<Vec<u16>> = legal
        .iter()
        .filter(|a| !matches!(a, Action::Pass))
        .filter_map(|a| {
            let c = cards_of(a);
            (!c.is_empty()).then_some(c.to_vec())
        })
        .collect();
    if candidates.is_empty() {
        return Vec::new();
    }
    let judge = gf_table_runtime::classic_judge(round_level);
    let unseen = unseen_cards(discarded, my_hand);
    let seed = seed_from_cards(&unseen, round_level);
    let mut rng = Rng::new(seed);

    let mut scored: Vec<ScoredAction> = candidates
        .iter()
        .map(|c| ScoredAction { cards: c.clone(), score: 0 })
        .collect();

    for _ in 0..cfg.samples {
        let tables = sample_deal(
            &unseen,
            my_hand,
            my_seat,
            partner,
            partner_hand,
            &mut rng,
        );
        for (idx, cand) in candidates.iter().enumerate() {
            // 应用候选动作到我的假想手牌。
            let mut hands = tables.clone();
            hands[my_seat as usize].retain(|c| !cand.contains(c));
            let mut finish = Vec::new();
            if hands[my_seat as usize].is_empty() {
                finish.push(my_seat);
            }
            let cand_info = judge.recognize(cand);
            let node = Node {
                hands,
                turn: (my_seat + 1) % 4,
                last: cand_info,
                last_seat: Some(my_seat),
                passes: 0,
            };
            let mut budget = cfg.node_budget / cfg.samples.max(1) / candidates.len().max(1);
            let val = search(
                &node,
                cfg.max_depth,
                my_seat,
                partner,
                &judge,
                cfg,
                &mut budget,
                &mut finish,
            );
            scored[idx].score += val;
        }
    }
    scored.sort_by(|a, b| b.score.cmp(&a.score).then(a.cards.cmp(&b.cards)));
    scored
}
