-- ai-detect-loop 数据资产：seed x site x verdict x 卡点阶段 x engine 版本
-- 生成器：tools/ai-loop/dataset.py build
-- 一份 row 对应「某轮某 policy 某 seed 的某个检测站结果」，红项拆到 red_items 表。

PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS runs (
    run_id                TEXT PRIMARY KEY,          -- <date>-<policy>
    date                  TEXT NOT NULL,
    policy                TEXT NOT NULL,
    engine_name           TEXT,
    engine_version        TEXT,
    engine_commit         TEXT,
    chrome_fixture_version TEXT,
    generated_at          TEXT,
    source_loop           TEXT                       -- bench/detection/loop/<date>/<policy>.json
);

CREATE TABLE IF NOT EXISTS site_results (
    id                INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id            TEXT NOT NULL REFERENCES runs(run_id) ON DELETE CASCADE,
    seed              TEXT NOT NULL,
    site              TEXT NOT NULL,
    url               TEXT,
    verdict           TEXT NOT NULL CHECK (verdict IN ('pass', 'fail', 'blocked', 'error')),
    blocker_stage     TEXT NOT NULL CHECK (blocker_stage IN ('none', 'challenge', 'network', 'render', 'extract', 'detect', 'unknown')),
    engine_version    TEXT,
    engine_commit     TEXT,
    captured_at       TEXT,
    lies              INTEGER,
    anomalies         INTEGER,
    failed_rows       INTEGER,
    warn_rows         INTEGER,
    unique_flag       INTEGER,
    fingerprint_hash  TEXT,
    error             TEXT,
    notes             TEXT,
    UNIQUE (run_id, seed, site)
);

CREATE TABLE IF NOT EXISTS red_items (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    result_id     INTEGER NOT NULL REFERENCES site_results(id) ON DELETE CASCADE,
    red_id        TEXT NOT NULL,
    label         TEXT NOT NULL,
    severity      TEXT NOT NULL CHECK (severity IN ('high', 'medium', 'low')),
    detail        TEXT
);

CREATE INDEX IF NOT EXISTS idx_site_results_run ON site_results(run_id);
CREATE INDEX IF NOT EXISTS idx_site_results_verdict_stage ON site_results(verdict, blocker_stage);
CREATE INDEX IF NOT EXISTS idx_site_results_engine ON site_results(engine_version);
CREATE INDEX IF NOT EXISTS idx_red_items_result ON red_items(result_id);
