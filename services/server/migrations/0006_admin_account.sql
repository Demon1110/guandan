-- 后台账号（§8.2）：手机号 + TOTP、8 小时会话、三角色。
-- 手机号只存 HMAC 与尾 4 位；TOTP secret 用 base32 存档，比对在服务端做。
CREATE TABLE IF NOT EXISTS admin_account (
    id             TEXT PRIMARY KEY,
    phone_hash     TEXT NOT NULL,
    phone_tail4    TEXT NOT NULL,
    display_name   TEXT NOT NULL,
    role           TEXT NOT NULL,
    totp_secret    TEXT NOT NULL,
    status         TEXT NOT NULL DEFAULT 'active',
    created_by     TEXT NOT NULL,
    created_at     BIGINT NOT NULL,
    last_login_at  BIGINT
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_admin_account_phone
    ON admin_account (phone_hash);
