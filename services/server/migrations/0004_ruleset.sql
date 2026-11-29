-- M3 规则集注册与发布态。
--
-- 设计取舍：
-- - `ruleset_registry` 只存草稿态 YAML（不含发布态注入的 `version` 键），
--   发布时由服务端把 `version` 作为独立列传给房间，不拼进源码。
-- - `validation_json` 是最近一次校验的完整报告，便于后台展示与审计复核；
--   是否可灰度/全量以 `status` + 报告里的 `canaryEligible` 双重判断。
-- - `ruleset_deploy` 固定一行（id = 'current'）。`full_version` 为空表示沿用
--   编译期内置经典规则集；`previous_full` 只保留一层，用于一键回滚。

CREATE TABLE IF NOT EXISTS ruleset_registry (
    version          TEXT PRIMARY KEY,
    ruleset_id       TEXT NOT NULL,
    source_yaml      TEXT NOT NULL,
    status           TEXT NOT NULL CHECK (status IN ('draft', 'canary', 'full', 'retired')),
    canary_percent   INTEGER NOT NULL DEFAULT 0 CHECK (canary_percent BETWEEN 0 AND 100),
    validation_json  TEXT NOT NULL DEFAULT '{}',
    created_at_ms    BIGINT NOT NULL,
    updated_at_ms    BIGINT NOT NULL
);

CREATE INDEX IF NOT EXISTS ruleset_registry_status_idx
    ON ruleset_registry (status, updated_at_ms DESC);

CREATE TABLE IF NOT EXISTS ruleset_deploy (
    id               TEXT PRIMARY KEY,
    full_version     TEXT,
    canary_version   TEXT,
    canary_percent   INTEGER NOT NULL DEFAULT 0 CHECK (canary_percent BETWEEN 0 AND 100),
    previous_full    TEXT,
    updated_at_ms    BIGINT NOT NULL
);
