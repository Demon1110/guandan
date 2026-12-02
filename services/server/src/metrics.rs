//! 告警指标出口（§7.2 / §7.5）：`GET /metrics` 的 Prometheus 文本格式。
//!
//! 只做“计数与直方图”，不做告警判定：阈值判定由外部告警系统按设计稿的
//! P0/P1/P2 规则消费这些序列。进程内单例，所有热路径只做原子自增。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

/// 一次状态哈希不一致的现场；只保留最近若干条，避免无界内存。
#[derive(Clone, Debug)]
pub struct HashMismatch {
    pub match_id: String,
    pub seat: u8,
}

const MAX_MISMATCH_SAMPLES: usize = 16;

#[derive(Debug)]
struct Histogram {
    le_100: AtomicU64,
    le_300: AtomicU64,
    le_500: AtomicU64,
    le_1000: AtomicU64,
    over_1000: AtomicU64,
    sum_ms: AtomicU64,
}

impl Histogram {
    const fn zero() -> Self {
        Self {
            le_100: AtomicU64::new(0),
            le_300: AtomicU64::new(0),
            le_500: AtomicU64::new(0),
            le_1000: AtomicU64::new(0),
            over_1000: AtomicU64::new(0),
            sum_ms: AtomicU64::new(0),
        }
    }
}

impl Histogram {
    fn observe(&self, ms: u64) {
        if ms <= 100 {
            self.le_100.fetch_add(1, Ordering::Relaxed);
        }
        if ms <= 300 {
            self.le_300.fetch_add(1, Ordering::Relaxed);
        }
        if ms <= 500 {
            self.le_500.fetch_add(1, Ordering::Relaxed);
        }
        if ms <= 1_000 {
            self.le_1000.fetch_add(1, Ordering::Relaxed);
        } else {
            self.over_1000.fetch_add(1, Ordering::Relaxed);
        }
        self.sum_ms.fetch_add(ms, Ordering::Relaxed);
    }

    fn count(&self) -> u64 {
        self.le_1000.load(Ordering::Relaxed) + self.over_1000.load(Ordering::Relaxed)
    }
}

/// 进程级指标容器。
#[derive(Debug)]
pub struct Metrics {
    pub statehash_mismatch_total: AtomicU64,
    pub viewhash_mismatch_total: AtomicU64,
    pub action_illegal_total: AtomicU64,
    pub action_cpu_overrun_total: AtomicU64,
    pub action_quota_exceeded_total: AtomicU64,
    pub room_panic_total: AtomicU64,
    pub room_create_fail_total: AtomicU64,
    pub reconnect_success_total: AtomicU64,
    pub reconnect_fail_total: AtomicU64,
    pub settlement_dead_letter_total: AtomicU64,
    pub ruleset_validation_fail_total: AtomicU64,
    pub replay_export_total: AtomicU64,
    pub canary_illegal_total: AtomicU64,
    pub canary_action_total: AtomicU64,
    ack: Histogram,
    mismatches: Mutex<Vec<HashMismatch>>,
}

impl Metrics {
    pub const fn new() -> Self {
        Self {
            statehash_mismatch_total: AtomicU64::new(0),
            viewhash_mismatch_total: AtomicU64::new(0),
            action_illegal_total: AtomicU64::new(0),
            action_cpu_overrun_total: AtomicU64::new(0),
            action_quota_exceeded_total: AtomicU64::new(0),
            room_panic_total: AtomicU64::new(0),
            room_create_fail_total: AtomicU64::new(0),
            reconnect_success_total: AtomicU64::new(0),
            reconnect_fail_total: AtomicU64::new(0),
            settlement_dead_letter_total: AtomicU64::new(0),
            ruleset_validation_fail_total: AtomicU64::new(0),
            replay_export_total: AtomicU64::new(0),
            canary_illegal_total: AtomicU64::new(0),
            canary_action_total: AtomicU64::new(0),
            ack: Histogram::zero(),
            mismatches: Mutex::new(Vec::new()),
        }
    }

    pub fn inc(counter: &AtomicU64) {
        counter.fetch_add(1, Ordering::Relaxed);
    }

    /// 动作回执耗时（毫秒）。S6 基线 P99 < 100ms；线上告警线 300ms。
    pub fn observe_action_ack_ms(&self, ms: u64) {
        self.ack.observe(ms);
    }

    /// 记录一次 `stateHash` 不一致：P0，需自动导出回放（导出由调用方触发）。
    pub fn record_statehash_mismatch(&self, match_id: &str, seat: u8) {
        Self::inc(&self.statehash_mismatch_total);
        if let Ok(mut samples) = self.mismatches.lock() {
            if samples.len() >= MAX_MISMATCH_SAMPLES {
                samples.remove(0);
            }
            samples.push(HashMismatch {
                match_id: match_id.to_owned(),
                seat,
            });
        }
    }

    /// `room_active` 由调用方传入实时房间数；其余全是进程累计值。
    pub fn render(&self, room_active: usize) -> String {
        let mut out = String::with_capacity(4096);
        counter(
            &mut out,
            "gf_statehash_mismatch_total",
            "P0：同一 match/seat 状态哈希不一致次数",
            self.statehash_mismatch_total.load(Ordering::Relaxed),
        );
        counter(
            &mut out,
            "gf_viewhash_mismatch_total",
            "P0：服务端下发前重算视图哈希不一致次数",
            self.viewhash_mismatch_total.load(Ordering::Relaxed),
        );
        counter(
            &mut out,
            "gf_action_illegal_total",
            "引擎判非法的动作提交数（分母同窗口总动作提交）",
            self.action_illegal_total.load(Ordering::Relaxed),
        );
        counter(
            &mut out,
            "gf_action_cpu_overrun_total",
            "动作执行超 CPU 预算次数",
            self.action_cpu_overrun_total.load(Ordering::Relaxed),
        );
        counter(
            &mut out,
            "gf_action_quota_exceeded_total",
            "单局动作配额耗尽次数",
            self.action_quota_exceeded_total.load(Ordering::Relaxed),
        );
        counter(
            &mut out,
            "gf_room_panic_total",
            "房间任务 panic 次数",
            self.room_panic_total.load(Ordering::Relaxed),
        );
        counter(
            &mut out,
            "gf_room_create_fail_total",
            "建房失败次数（按原因另见日志）",
            self.room_create_fail_total.load(Ordering::Relaxed),
        );
        counter(
            &mut out,
            "gf_reconnect_success_total",
            "重连成功次数",
            self.reconnect_success_total.load(Ordering::Relaxed),
        );
        counter(
            &mut out,
            "gf_reconnect_fail_total",
            "重连失败次数",
            self.reconnect_fail_total.load(Ordering::Relaxed),
        );
        counter(
            &mut out,
            "gf_settlement_dead_letter_total",
            "结算补写转入死信次数",
            self.settlement_dead_letter_total.load(Ordering::Relaxed),
        );
        counter(
            &mut out,
            "gf_ruleset_validation_fail_total",
            "规则集校验失败次数",
            self.ruleset_validation_fail_total.load(Ordering::Relaxed),
        );
        counter(
            &mut out,
            "gf_replay_export_total",
            "回放导出次数",
            self.replay_export_total.load(Ordering::Relaxed),
        );
        counter(
            &mut out,
            "gf_canary_illegal_total",
            "canary 窗口非法动作数",
            self.canary_illegal_total.load(Ordering::Relaxed),
        );
        counter(
            &mut out,
            "gf_canary_action_total",
            "canary 窗口动作总数",
            self.canary_action_total.load(Ordering::Relaxed),
        );

        out.push_str("# HELP gf_room_active 当前在线房间数\n# TYPE gf_room_active gauge\n");
        out.push_str(&format!("gf_room_active {room_active}\n"));

        out.push_str(
            "# HELP gf_action_ack_ms 动作提交到回执的耗时（毫秒）\n\
             # TYPE gf_action_ack_ms histogram\n",
        );
        let count = self.ack.count();
        for (le, value) in [
            ("100", self.ack.le_100.load(Ordering::Relaxed)),
            ("300", self.ack.le_300.load(Ordering::Relaxed)),
            ("500", self.ack.le_500.load(Ordering::Relaxed)),
            ("1000", self.ack.le_1000.load(Ordering::Relaxed)),
            ("+Inf", count),
        ] {
            out.push_str(&format!("gf_action_ack_ms_bucket{{le=\"{le}\"}} {value}\n"));
        }
        out.push_str(&format!(
            "gf_action_ack_ms_sum {}\ngf_action_ack_ms_count {count}\n",
            self.ack.sum_ms.load(Ordering::Relaxed)
        ));

        if let Ok(samples) = self.mismatches.lock() {
            if !samples.is_empty() {
                out.push_str(
                    "# HELP gf_statehash_mismatch_info 最近一次状态哈希不一致的现场\n\
                     # TYPE gf_statehash_mismatch_info gauge\n",
                );
                for sample in samples.iter() {
                    out.push_str(&format!(
                        "gf_statehash_mismatch_info{{match_id=\"{}\",seat=\"{}\"}} 1\n",
                        escape_label(&sample.match_id),
                        sample.seat
                    ));
                }
            }
        }
        out
    }
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

fn counter(out: &mut String, name: &str, help: &str, value: u64) {
    out.push_str(&format!(
        "# HELP {name} {help}\n# TYPE {name} counter\n{name} {value}\n"
    ));
}

fn escape_label(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

/// 进程内单例；热路径不需要从 `App` 传引用。
pub fn global() -> &'static Metrics {
    static METRICS: Metrics = Metrics::new();
    &METRICS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn histogram_buckets_are_cumulative_and_counted() {
        let metrics = Metrics::new();
        metrics.observe_action_ack_ms(40);
        metrics.observe_action_ack_ms(120);
        metrics.observe_action_ack_ms(2_000);

        let text = metrics.render(3);
        assert!(text.contains("gf_room_active 3"));
        assert!(text.contains("gf_action_ack_ms_bucket{le=\"100\"} 1"));
        assert!(text.contains("gf_action_ack_ms_bucket{le=\"300\"} 2"));
        assert!(
            text.contains("gf_action_ack_ms_bucket{le=\"+Inf\"} 3"),
            "超过 1s 的也必须落在 +Inf"
        );
        assert!(text.contains("gf_action_ack_ms_count 3"));
        assert!(text.contains("gf_action_ack_ms_sum 2160"));
    }

    #[test]
    fn mismatch_samples_are_exported_with_labels() {
        let metrics = Metrics::new();
        metrics.record_statehash_mismatch("m\"1", 2);
        let text = metrics.render(0);
        assert!(text.contains("gf_statehash_mismatch_total 1"));
        assert!(
            text.contains("gf_statehash_mismatch_info{match_id=\"m\\\"1\",seat=\"2\"} 1"),
            "标签里的引号必须转义"
        );
    }
}
