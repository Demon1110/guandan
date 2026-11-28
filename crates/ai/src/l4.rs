//! AI-L4（`master` 档）：L3 启发式 + 残局精确搜索（路线 B）。
//!
//! 常规局面完全委托 [`crate::L3Bot`]（合成牌力记牌 + 队友配合）；进入残局时
//! （自己与搭档手牌都 ≤ 阈值），对引擎给的合法集做信息集采样 + 完美信息 DFS，
//! 用期望名次选动作。搜索只用公开信息（view + 弃牌堆 + BotContext），不读 State、
//! 不看对手手牌，判定走引擎口径（`PatternJudge`）。
//!
//! 搜索失败（无候选/异常/超时）时回退 L3，保证不卡死、不产生非法动作。

use gf_engine::contract::Action;
use gf_table_runtime::{BotContext, BotPolicy, HandPlan};

use crate::endgame::{search_actions, SearchConfig};
use crate::view_scan;
use crate::L3Bot;

/// AI-L4 宗师档（内部复用 L3 的记牌状态）。
#[derive(Debug, Default)]
pub struct L4Bot {
    base: L3Bot,
    cfg: Option<SearchConfig>,
}

impl L4Bot {
    pub fn new() -> Self {
        Self::default()
    }

    /// 自定义搜索算力配置（测试/调优用）。
    pub fn with_config(cfg: SearchConfig) -> Self {
        Self {
            base: L3Bot::new(),
            cfg: Some(cfg),
        }
    }

    fn cfg(&self) -> SearchConfig {
        self.cfg.unwrap_or_default()
    }
}

impl BotPolicy for L4Bot {
    fn decide(&self, view_bytes: &[u8], seat: u8) -> Action {
        self.base.decide(view_bytes, seat)
    }

    fn decide_with_legal(&self, view_bytes: &[u8], seat: u8, legal: &[Action]) -> Action {
        self.decide_with_ctx(view_bytes, seat, legal, &BotContext::default())
    }

    fn decide_with_ctx(
        &self,
        view_bytes: &[u8],
        seat: u8,
        legal: &[Action],
        ctx: &BotContext,
    ) -> Action {
        self.decide_with_plan(view_bytes, seat, legal, ctx, None)
    }

    fn decide_with_plan(
        &self,
        view_bytes: &[u8],
        seat: u8,
        legal: &[Action],
        ctx: &BotContext,
        plan: Option<&HandPlan>,
    ) -> Action {
        let cfg = self.cfg();
        let hand = match view_scan::try_hand_cards(view_bytes) {
            Ok(h) => h,
            Err(_) => return self.base.decide_with_plan(view_bytes, seat, legal, ctx, plan),
        };
        let partner_hand = ctx.partner_hand.unwrap_or(27);
        // 残局门槛：自己与搭档都少才启用（对手手牌数不可见，用公开信息近似）。
        if hand.len() > cfg.max_hand || partner_hand > cfg.max_hand {
            return self.base.decide_with_plan(view_bytes, seat, legal, ctx, plan);
        }
        let partner = match ctx.partner {
            Some(p) => p,
            None => return self.base.decide_with_plan(view_bytes, seat, legal, ctx, plan),
        };
        let discarded = view_scan::discard_cards(view_bytes);
        let level = view_scan::round_level(view_bytes);
        let scored = search_actions(
            &hand,
            &discarded,
            level,
            seat,
            partner,
            partner_hand,
            legal,
            &cfg,
        );
        let Some(best) = scored.first() else {
            return self.base.decide_with_plan(view_bytes, seat, legal, ctx, plan);
        };
        let chosen = best.cards.clone();
        // 只允许选引擎给的合法集里的动作（搜索候选本就来自 legal，双保险）。
        legal
            .iter()
            .find(|a| !matches!(a, Action::Pass) && crate::shape::cards_of(a) == chosen.as_slice())
            .cloned()
            .unwrap_or_else(|| self.base.decide_with_plan(view_bytes, seat, legal, ctx, plan))
    }
}
