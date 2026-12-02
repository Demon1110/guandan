-- 邀请码：短信通道故障时的手动兜底（§6.7 / §5.8）。
-- 8 位大写字母数字、一码一用、7 天有效；不做批次字段与批量生成。
CREATE TABLE IF NOT EXISTS invite_code (
    code         TEXT PRIMARY KEY,
    created_by   TEXT NOT NULL,
    created_at   BIGINT NOT NULL,
    used_by      TEXT,
    used_at      BIGINT,
    expires_at   BIGINT NOT NULL,
    status       TEXT NOT NULL DEFAULT 'active'
);

CREATE INDEX IF NOT EXISTS idx_invite_code_status_expires
    ON invite_code (status, expires_at);
