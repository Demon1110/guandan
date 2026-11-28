//! 残局搜索用的**只读牌型判定器**（路线 B）。
//!
//! 把引擎已有的 `recognize` / `beats` / `RankContext`（均为 `pub(crate)`）包成一层
//! 不依赖 `State` 的公开 API，供 `gf-ai` 在信息集采样出的假想局面里做完美信息搜索。
//!
//! 纪律：
//! - **判定口径唯一**：牌型识别、patternKey、压制关系全部转发引擎原实现，本模块不重写规则；
//! - **纯只读**：不读房间、不碰 `State`、不改哈希，构造一次后可跨多个假想局面复用；
//! - **规则集由调用方注入**：`gf-table-runtime` 用内嵌的经典夹具构造，换规则集换一个判定器。
//!
//! 构成要素与 `M0Engine::preview_play` 一致：`synthetic_ladder`（阶梯位次）、
//! `RankContext::new`（级牌合成序），只是把「当前局级牌」从 `State` 提前到构造参数。

use crate::contract::PatternId;
use crate::hash::LastPlay;
use crate::patterns::{self, RankContext};
use crate::ruleset::model::RuleSetBody;
use crate::ruleset::shape_plan::BombRole;

/// 一手牌的判定结果（对外不透明，只暴露比较所需的字段）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternInfo {
    pub pattern_id: String,
    /// `patternKey = (countKey, rankKey)`。
    pub pattern_key: (u32, u32),
    role: BombRole,
}

impl PatternInfo {
    /// 是否炸弹族（普通炸弹 / 同花顺 / 王炸）。
    pub fn is_bomb(&self) -> bool {
        self.role != BombRole::Other
    }
}

/// 残局判定器：封装规则集、合成阶梯与当前局级牌上下文。
pub struct PatternJudge {
    ruleset: RuleSetBody,
    ladder: Vec<PatternId>,
    ctx: RankContext,
}

impl PatternJudge {
    /// `level_rank` = 级牌在 `deck.ranks` 的下标（0..=12 = 2..A）；None = 无级牌态。
    /// 与 `M0Engine::rank_context` 的入参同源，故判定结果与在线判定一致。
    pub fn new(ruleset: RuleSetBody, level_rank: Option<u8>) -> Self {
        let ladder = crate::ruleset::ladder::synthetic_ladder(&ruleset);
        let ctx = RankContext::new(&ruleset, level_rank.map(usize::from));
        Self {
            ruleset,
            ladder,
            ctx,
        }
    }

    /// 识别一手牌；不构成任何已声明牌型时返回 None。
    /// 与 `preview_play` 的识别步同口径（含红配补位、同花顺、炸弹族）。
    pub fn recognize(&self, cards: &[u16]) -> Option<PatternInfo> {
        let rec = patterns::recognize(&self.ladder, &self.ruleset, &self.ctx, cards)?;
        Some(PatternInfo {
            pattern_id: rec.pattern_id,
            pattern_key: rec.pattern_key,
            role: rec.role,
        })
    }

    /// 候选牌型能否压过上家（同口径于 `patterns::beats`）。
    /// 领出（last=None）恒可出。
    pub fn beats(&self, candidate: &PatternInfo, last: Option<&PatternInfo>) -> bool {
        let Some(last) = last else {
            return true;
        };
        // beats 只用到 last 的 pattern_id / pattern_key / cards（这里不需要 cards），
        // 用传入的 PatternInfo 重建 LastPlay。
        let lp = LastPlay {
            seat: 0,
            pattern_id: last.pattern_id.clone(),
            pattern_key: last.pattern_key,
            cards: Vec::new(),
        };
        let rec = patterns::Recognized {
            pattern_id: candidate.pattern_id.clone(),
            pattern_key: candidate.pattern_key,
            cards: Vec::new(),
            role: candidate.role,
        };
        patterns::beats(&self.ladder, &self.ruleset, &rec, &lp)
    }

    /// 一手牌能否作为「压过 last 的出牌」：识别 + 压制一步到位。
    pub fn can_play(&self, cards: &[u16], last: Option<&PatternInfo>) -> Option<PatternInfo> {
        let info = self.recognize(cards)?;
        self.beats(&info, last).then_some(info)
    }
}
