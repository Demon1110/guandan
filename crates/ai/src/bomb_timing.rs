//! 炸弹时机：L0~L4 共用的"实战口诀"（去无脑炸）。
//!
//! 只依赖牌桌**公开信息**——`BotContext::hand_counts`（各座剩余张数，真人也能数），
//! 不读 `State`、不看任何人的手牌内容。`last_top` 由调用方按档位口径给出：
//! L0/L1 用自然点数（rank_idx），L2/L3/L4 用引擎合成牌力位（`synth_rank`）。
//!
//! 优先级：对手报牌 ≤3 必拦 > 枪不打四 > 炸七不炸八 > 对手炸弹/强牌 >
//! 自己残局搏一手 > 手牌厚不扔弹 > 单炸保留 > 多炸且对手压得大。

use gf_table_runtime::BotContext;

/// 口诀强度。三档差异：L0 只认报牌；L1 认报牌+对手强牌；L2~L4 加单炸保留。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BombTiming {
    /// 简单档 L0：只按对手报牌决定，其余情况一律不炸（保住弱 AI 定位）。
    Basic,
    /// 普通档 L1：报牌 + 对手强牌/炸弹 + 自己残局，不做单炸保留。
    Standard,
    /// 记牌档 L2~L4：完整评估，含"手牌厚 + 单炸留住"（最值钱的资源不乱扔）。
    Full,
}

/// 对手中剩余牌最少的一家（公开信息）。
/// `hand_counts` 全 0（旧入口 `BotContext::default()`）时返回 None，
/// 调用方应退化为不看张数的旧口径。
pub(crate) fn min_opponent_count(ctx: &BotContext, seat: u8) -> Option<usize> {
    ctx.hand_counts
        .iter()
        .enumerate()
        .filter(|(s, n)| {
            let s = *s as u8;
            **n > 0 && s != seat && ctx.partner != Some(s)
        })
        .map(|(_, n)| *n)
        .min()
}

/// 只看公开报牌的基础口诀（供 L0 简单档用）：
/// 对手报牌 ≤3 必拦、剩 7 张该炸；其余情况不炸。
pub(crate) fn basic_bomb_ok(ctx: &BotContext, seat: u8) -> bool {
    matches!(min_opponent_count(ctx, seat), Some(n) if n <= 3 || n == 7)
}

/// 是否值得开炸。仅在"没有同型非炸牌可压"之后调用。
pub(crate) fn worth_bomb(
    ctx: &BotContext,
    seat: u8,
    hand_len: usize,
    bombs: usize,
    last_is_bomb: bool,
    last_top: u16,
    timing: BombTiming,
) -> bool {
    if let Some(n) = min_opponent_count(ctx, seat) {
        if n <= 3 {
            return true; // 对手报牌：必须卡住
        }
        if n == 4 {
            return false; // 枪不打四：很可能一手走完，炸了也白搭
        }
        if n == 7 {
            return true; // 炸七：常见"三张+一炸"，炸掉破其计划
        }
        if n == 8 {
            return false; // 不炸八：结构未明，再等一手
        }
    }
    if timing == BombTiming::Basic {
        return false;
    }
    // 记牌档才做"手牌厚 + 只有一炸"的保留判断，且优先于"对手强牌"：
    // 辛辛苦苦留住的唯一炸弹，不该因为对手压了一张 Q 就扔掉（L2 老契约）。
    if timing == BombTiming::Full && hand_len > 12 && bombs <= 1 {
        return false;
    }
    if last_is_bomb || last_top >= 10 {
        return true; // 对手压炸弹 / 大牌（J 以上）
    }
    if hand_len <= 8 {
        return true; // 自己也进残局：搏一手
    }
    if hand_len > 12 {
        return false; // 牌还厚：留住炸弹
    }
    if bombs == 1 && last_top < 12 {
        return false; // 单炸保留，除非对手压到 A 以上
    }
    bombs >= 2 && last_top >= 8
}
