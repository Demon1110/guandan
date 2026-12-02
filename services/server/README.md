# services/server · 联机服务端（M2）

口袋级说明：怎么跑、代码怎么分层、哪些口径还没定。规则与协议的权威仍然是
`docs/designs/2026-11-23-guandan-multiplatform/design_draft.md`，排期见 `docs/开发计划.md` §3。

## 跑起来

```powershell
# 仓库根执行（本 crate 是根 workspace 成员，同仓同锁）
cargo run -p gf-server --bin gf-server   # 默认 127.0.0.1:8080
cargo test -p gf-server                  # 单测 + 房间闭环 + WS 冒烟
cargo clippy -p gf-server --all-targets -- -D warnings
```

只在服务端里干活时再 `cd services/server`，`cargo run --bin gf-server` 一样可用。

手工探针：先起服务，再 `cargo run --example ws_probe`，会发一条 `JoinRoom` 并打印收到的帧类型。

### 配置：`config.toml` + `config.local.toml`

中间件与短信全部收在 TOML 里，代码里不再散落 `GF_*` 变量：

1. 复制 `config.toml` 为 `config.local.toml`，填真实值；`config.local.toml` 已 gitignore。
2. 启动时查找顺序：`GF_CONFIG_FILE` 指定路径 → 工作目录 `config.local.toml` → 工作目录 `config.toml`。
3. 优先级：内置默认值 → 配置文件 → 环境变量（部署侧只改环境变量即可）。
4. 键名拼错会直接启动失败（`deny_unknown_fields`），不会静默回落默认值。

`config.toml` 各段含义：

| 段 | 关键字段 | 说明 |
| --- | --- | --- |
| `[server]` | `bind`、`tick_ms`、`room_code_ttl_ms`、`match_timeout_ms`、`require_auth` | 监听与房间节拍 |
| `[security]` | `auth_salt`、`jwt_secret`、`metrics_token` | 手机号哈希盐、token 签名密钥；`metrics_token` 非空时 `/metrics` 要求 `Bearer` |
| `[database]` | `url`、`max_connections`、`connect_timeout_ms` | 留空 = 不落库 |
| `[redis]` | `url`、`snapshot_ttl_ms`、`snapshot_interval_ms`、`actions_max_len` | 留空 = 不写快照/动作流/队列镜像 |
| `[sms]` | `provider`、`api_key`、`sign`、`text_template`、`template_id`、`send_enabled`、`send_whitelist`、`test_whitelist`、`test_code` | 见下 |

短信两种模式（`provider = "yunpian"`）：

- `template_id = 0`：走云片「智能匹配已报备模板」，`text_template` 的 `{code}` 换成验证码，正文自动拼 `【sign】`；
- `template_id = 376861`：走云片「指定模板」，`template_param`（默认 `#code#`）作为变量名传 `tpl_value`。

`provider = "log"` 时只把验证码打进服务端日志（只打尾号 4 位）；选了 `yunpian` 却漏填 `api_key`/`sign` 会启动失败，避免静默退回日志。

短信默认是挡板：`send_enabled = false`，无论 `provider` 填什么都不碰云片接口，验证码只打日志；即使把开关打开，也只有 `send_whitelist` 里的号码会真实下发，其余号码在入队前就被拦下（日志记一行「挡板拦截」）。`test_whitelist` 是登录侧的固定码口子：这些号直接用 `test_code`（默认 `666666`）登录，且不发任何短信。

环境变量仍可覆盖部署相关项（其余走配置文件）：

| 变量 | 作用 |
| --- | --- |
| `GF_CONFIG_FILE` | 指定配置文件路径 |
| `GF_AUTH_SALT` / `GF_JWT_SECRET` | 覆盖 `[security]` |
| `GF_ADMIN_TOKEN` | 运营后台令牌；留空关闭 `/api/admin/*`。本地默认 `gf-dev-admin-token` |
| `GF_DATABASE_URL` / `GF_REDIS_URL` | 覆盖 `[database].url` / `[redis].url`；不填即纯内存运行 |
| `GF_SMS_PROVIDER` / `GF_SMS_API_KEY` | 覆盖 `[sms].provider` / `[sms].api_key` |
| `GF_SMS_SEND_ENABLED` / `GF_SMS_TEST_WHITELIST` / `GF_SMS_TEST_CODE` | 覆盖 `[sms].send_enabled` / `[sms].test_whitelist` / `[sms].test_code` |
| `GF_REQUIRE_AUTH` | `1`/`true` 时玩家侧接口与 WS 都必须带 access token |
| `GF_METRICS_TOKEN` | 非空时 `/metrics` 要求 `Authorization: Bearer <token>`；留空为开放抓取 |
| `GF_COMPLIANCE_ENABLED` / `GF_COMPLIANCE_PROVIDER` | 未成年人合规适配层开关与通道；默认关 / `stub` |
| `GF_BIND`、`GF_TICK_MS`、`GF_ROOM_CODE_TTL_MS`、`GF_MATCH_TIMEOUT_MS` 等 | 覆盖 `[server]` 同名项 |

## 分层

| 文件 | 负责 | 不负责 |
| --- | --- | --- |
| `src/lib.rs` | HTTP 路由、WS 会话（鉴权/入座/收帧/断线记账） | 任何规则判定 |
| `src/host.rs` | 一张桌的权威 `Room` + 每座位下行通道 + 20Hz 主循环 | 账号、匹配、落库 |
| `src/events.rs` | 前后状态差分 → §5.9 下行帧（`RoomDelta` / `SettleResult` / `RoomSnapshot`） | 事件语义的新增裁定 |
| `src/lobby.rs` | 房间码、票号、匹配队列（内存态） | 房间托管、规则 |
| `src/auth.rs` | 手机号规范化/哈希、验证码、access/refresh token、玩家档案（内存态） | 短信通道报备、PG 落库 |
| `src/store.rs` | PG 连接与建表、副局/场次/账号落库、规则注册、人工改分、结算死信重试、Redis 快照/动作流/队列镜像（全部可缺席） | 规则判定 |
| `src/config.rs` | 配置文件 + 环境变量、`minClientVersion` 比较 | 规则集加载（由 room 锁定） |
| `src/sms.rs` | 短信发送器：日志通道 / 云片真实通道（独立线程消费队列） | 验证码生成与限流（在 `auth.rs`） |

判定链路只有一条：`WS → RoomHost::submit → gf-table-runtime::Room::submit → gf-engine`。
服务端不重算牌型、不缓存"合法动作"，免得与 `stateHash` 口径分叉。

## 一局的时序

1. 四个座位 `JoinRoom` → `JoinAck`（各自），第四座入座后 `start_if_full()` 发牌；
   每个座位收到一份 `RoomSnapshot(snapshotReset=true)` + `PhaseChange(play)`。
2. 主循环 50ms 一拍：`tick`（全员离线判定）→ `step`（bot / 托管 / 人类等待）。
   人类在线且未超时 → `Waiting`，什么都不发。
3. 人类 `SubmitAction`：幂等查 `requestId` → 校验 `seatSeq` → `Room::submit`
   → 广播 `RoomDelta`（同一 `roomSeq` 可带多条事件）→ 回 `ActionAck`。
   - 第 2 局起的还贡：受贡方选一张牌后提交 `ACTION_KIND_TRIBUTE_RETURN(2)` +
     `TributeReturnPayload{card}`；还贡窗口固定 15 秒，超时由服务端按「<10 最小单张，
     否则最小非炸弹牌」自动还贡（decision_record M3-10）。
4. 终局 → `RoomDelta`（含最后一手 + `RoundSettledEvent`）+ `SettleResult` + `PhaseChange(settle)`
   + `RematchState`；人类全员 `RematchReady` 立即开下一局，未齐时 `next_deal_ms` 超时兜底。

## 大厅接口（房间码 / 匹配队列）

`M2` 第二切片，按 §5.15 的玩家侧接口实现，状态全在内存（`src/lobby.rs`）：

| 方法 | 路径 | 入参 / 出参 |
| --- | --- | --- |
| `POST` | `/api/room/create` | `{gameId, mode, seatsCount}` → `{matchId, inviteCode, matchType, seatsCount}` |
| `POST` | `/api/room/join` | `{inviteCode}` → `{matchId, seat, accept, availableSeats, reason?}`（与 `JoinAck` 同构） |
| `POST` | `/api/match/queue` | `{gameId, mode}` → `{ticketId}` |
| `GET` | `/api/match/queue/{ticketId}` | → `{state: waiting\|matched\|timeout, matchId?}` |
| `DELETE` | `/api/match/queue/{ticketId}` | → `{ok}` |

### 玩法列表与版本提示

`GET /api/games?clientVersion=1.9.0`（也可用 `X-Client-Version` 头）是公开大厅列表，
不要求登录。即使版本低于 `minClientVersion` 也返回 `200` 和完整列表，便于旧客户端把
「可玩玩法 + 升级提示」渲染出来；真正拦对局的是 WS `JoinRoom.clientVersion` 的
`CLIENT_TOO_OLD`。

响应顶层含 `compatible`、`clientVersion`、`minClientVersion`、`upgrade`（不兼容时为
`{required:true, reason:"CLIENT_TOO_OLD", minimumVersion, message}`，兼容时为 `null`），
`items` 里是玩法配置：`gameId`、`displayName`、`enabled`、`modes[]`（含中英文标签与开关）、
`rulesetVersion`、`seatsCount`、`nextDealMs`。未上报版本按旧客户端处理（`compatible=false`），
但在未配置 `minClientVersion` 时一律放行。

- `mode` 是 `casual` / `ranked` / `mixed`，映射到 `matchType`：`human-casual` / `human-ranked` / `mixed`。
- 房间码 6 位、去掉易混字符（无 `0/1/I/L/O`），大小写不敏感，有效期默认 24h（`GF_ROOM_CODE_TTL_MS`）。
- 满员走 `reason: RS_SEAT_TAKEN` + `availableSeats: []`，**不返回 HTTP 409**（§5.15 明确）。
- 匹配队列按 `(gameId, mode)` 分池、FIFO；每次入队触发一次撮合，四张票成房后各自轮询到 `matched`。
  等待超过 `GF_MATCH_TIMEOUT_MS`（默认 30s）的票在下次轮询/撮合时转 `timeout`。
- 入座前调用 `RoomHost::reserve()` 预占座位（60s TTL），`POST /api/room/join` 拿到的 `seat`
  在随后 WS `JOIN` 里兑现；座位被占时按最小空闲座位重新预占。

## 账号接口（手机号 + 短信）

| 方法 | 路径 | 入参 / 出参 |
| --- | --- | --- |
| `POST` | `/api/auth/sms` | `{phone}` → `{requestId, cooldownSec}`；同号 60s/次、10 次/日，超限 `429 RATE_LIMITED` + `retryAfterMs` |
| `POST` | `/api/auth/register` | `{phone, code, clientVersion}` → `{token, refreshToken, expiresIn, playerId}`；手机号已注册 `409 ACCOUNT_EXISTS`，参数/版本/验证码错误同登录 |
| `POST` | `/api/auth/login` | `{phone, code, clientVersion}` → `{token, refreshToken, expiresIn, playerId}`；首次校码自动建档；`clientVersion` 低于下限 `426 CLIENT_TOO_OLD`，码错/超期 `401 AUTH_INVALID`，账号被禁用 `403 ACCOUNT_DISABLED` |
| `POST` | `/api/auth/refresh` | `{refreshToken}` → `{token, refreshToken, expiresIn}`；旧 refresh 即刻作废（单端轮换），失效 `401 AUTH_INVALID` |
| `POST` | `/api/auth/logout` | 可选 `{refreshToken}`；带 `Authorization: Bearer <token>` → `{ok}`；撤 access，body 里带 refresh 时一并撤 |
| `GET` | `/api/profile` | 需 `Authorization: Bearer <token>` → `{playerId, nickname, phoneTail4, stats}`；`stats` 为 `[{gameId, rankLevel, rating, placementLeft, ratingGames, roundsTotal, wins, updatedAt}]`，未接 PG 时为空数组 |
| `GET` | `/api/history/matches` | 需 Bearer；`page`（默认 1）、`pageSize`（默认 20，1–50）→ `{items, total, page, pageSize}`；item 含 `matchId/gameId/matchType/winnerTeam/endReason/startedAt/endedAt/rounds` |
| `GET` | `/api/leaderboard` | 公开；`gameId`（默认 `guandan`）、`limit`（默认 20，1–100）→ `{gameId, items:[{rank, playerId, nickname, rating, ratingGames, rankLevel}]}` |

**M3 战绩 / 段位 / 排行榜（v1 最小口径，§5.13）**

- 以**场次**结算，不按局。只有 `match_type = human-ranked` 且 `end_reason != aborted` 的场次写 `player_stat`；`human-casual` / `mixed` / `bot` 不写、不进榜。
- 胜方 `rating += 1`，负方 `rating -= 1`，平局 0；初始 0，允许负分。`rating_games += 1`、`rounds_total += 本场局数`，胜方 `wins += 1`。
- v1 `rank_level` 与 `placement_left` 固定为 0：`rank_level` 是初始档，定级落位随 v2；`placement_left` 不消耗。
- 队伍归属从房间 RuleSet 的 `seats.teams` 取（`Room::team_of_seat`），不按座位奇偶猜；`MatchEnded` 事件直接带走 `(seat, playerId, team)` 快照，避免持久化任务回头查房间时房间已被回收。
- 写段位与 `match_record` 结束标记在**同一 PG 事务**；重复的 `MatchEnded` 看到 `ended_at` 已落库即跳过，重试不会重复加减分。
- 排行榜按 `rating DESC, rating_games DESC, player_id ASC`，只取 `rating_games > 0` 且账号 `status = active` 的玩家。
- 无 PG 时三个接口都返回空表/空数组，不报错；账号接口的 PG 故障仍按 `503 STORAGE_UNAVAILABLE` 处理。
- 只对上线后的新场次生效：M2 已结束的历史场次没有 `rating` 记录，不做自动回填；若要补历史，另开一次性对账脚本。


- access 是 HS256 JWT（15 分钟），refresh 是 32 字节随机串（30 天），库里只存其 SHA-256。
- 手机号规范化后取 `HMAC-SHA256(server_salt, phone)` 与尾号 4 位入库（`player_profile` 字段位），原文只在发码链路内存里出现。
- 验证码由 `[sms]` 决定投递方式：默认挡板（`send_enabled = false`），一条真实短信都不发、只把验证码写进服务端日志；`send_enabled = true` 且 `provider = "yunpian"` 时才走云片，并且只发给 `send_whitelist` 里的号码，其余号码直接拦下。白名单号始终用 `test_code`（默认 `666666`）直通、不发真实短信，模板报备未批时靠这条口子跑内测。
- 显式注册与登录共用同一张 `player_profile`：注册只允许新建，登录在手机号不存在时按既有设计自动建档。启用 PG 后，同一手机号重启仍拿到原 `playerId`。
- 按设计 §5.15 保持「手机号 + 短信验证码」，不引入密码；显式注册是「首次登录自动建档」之外的补充接口，用于拿到明确的注册成功/已存在结果。
- 账号存储故障返回 `503 STORAGE_UNAVAILABLE`；登录/注册在写库前已经消费验证码，客户端需重新发码重试。
- 带 token 入座会把座位绑定到玩家；重连回座位时校验同一玩家，HTTP 预占也按玩家 ID 绑定（见下节）。

## 运营后台接口（`services/admin` 用）

后台鉴权有两种凭据：

- **后台账号会话**：`POST /api/admin/auth/login` 用手机号 + 6 位 TOTP 换 8 小时 token，按账号角色校验权限。
- **引导令牌**：`Authorization: Bearer <GF_ADMIN_TOKEN>`，等价于管理员；适合首台机器与本地联调。
  令牌留空时所有 `/api/admin/*` 返回 `503 ADMIN_DISABLED`；缺失或错误返回 `401 ADMIN_UNAUTHORIZED`。

角色矩阵（服务端判定，前端隐藏按钮只是体验）：管理员全权；研发可看、可编辑规则草稿、可导出回放；
只读只能查看。越权统一 `403 ADMIN_FORBIDDEN`。写操作可选带 `X-Admin-Actor: <操作者>`（1–32 字符，
缺省记 `admin`），会原样写进审计的 `actor` 字段。

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/api/admin/session` | 校验令牌，回 `gameId` / `rulesetVersion` / 服务器时间 |
| `GET` | `/api/admin/overview` | 账号、对局、房间、存储开关与运行时长 |
| `GET` | `/api/admin/users` | `keyword`（玩家 ID / 昵称 / 尾号）+ `status`（`active` / `disabled`）+ `page` / `pageSize` |
| `PATCH` | `/api/admin/users/{playerId}` | `{status?}` / `{kick?, reason?}`；禁用会自动断开该玩家所有在线 WS，旧 access 立即失效；仅 `kick` 不改状态 |
| `POST` | `/api/admin/users/{playerId}/rating` | `{delta, reason, gameId?}`；只调排位积分，不增加场次/胜场，必须带 2–120 字理由 |
| `GET` | `/api/admin/dead-letters` | `includeResolved` + `page` / `pageSize`；未解决结算死信及原始 payload |
| `POST` | `/api/admin/dead-letters/{settlementId}/retry` | 从 payload 重建 `RoundRow` 补写；成功后 `resolved_at`，重复调用返回 409 |
| `GET` | `/api/admin/rooms` | 在册房间巡检：模式、相位、局号、`stateHash`、入座/在线人数与逐座位 `playerId`；`page` / `pageSize` |
| `GET` | `/api/admin/games` | 玩法配置（含只读的规则集版本、座位数） |
| `PUT` | `/api/admin/games/guandan` | `{displayName, enabled, modes, nextDealMs}`；即时作用到建房与匹配 |
| `GET` | `/api/admin/matches` | 已结束对局列表（PG 的 `match_record`） |
| `GET` | `/api/admin/rulesets` | 规则注册表、当前全量/灰度/上一版发布态 |
| `POST` | `/api/admin/rulesets` | `{version, sourceYaml}`；解析 + L1/L2 校验，失败拒绝入库 |
| `POST` | `/api/admin/rulesets/parse` | `{sourceYaml}` → `{blocks, rulesetId, validation}`；后台积木视图回填用，语法错 400、结构错 422 |
| `GET` | `/api/admin/reconciliation` | §6.6 对账快照：`settlementEvents` / `roundRecords` / `deadLettersPending` / `difference` / `balanced`；无 PG 时 503 |
| `POST` | `/api/admin/rulesets/{version}/dry-run` | 投递 L1–L4 异步任务，返回 `202` + `job` |
| `GET` | `/api/admin/rulesets/dry-runs/{jobId}` | 轮询 dry-run：`running` / `done` / `failed` + 完整报告 |
| `POST` | `/api/admin/rulesets/{version}/canary` | `{percent}`（1–50）；要求 L1–L4 零 finding |
| `POST` | `/api/admin/rulesets/{version}/promote` | 切为全量；保留一层 `previousFull` |
| `POST` | `/api/admin/rulesets/rollback` | 回滚到上一版；没有上一版则回内置经典 |
| `GET` | `/api/admin/audits` | 最近 100 条后台写操作审计 |
| `POST` | `/api/admin/auth/login` | `{phone, code}`；手机号 + TOTP 动态码换 8 小时会话，`{token, expiresAtMs, role}` |
| `GET` | `/api/admin/accounts` | 后台账号清单（只回尾号 4 位，绝不回 TOTP 密钥） |
| `POST` | `/api/admin/accounts` | `{phone, displayName, role}`；建号并返回**一次性** `totpSecret` 与 `otpauthUrl` |
| `PATCH` | `/api/admin/accounts/{id}` | `{role?, status?, displayName?, resetTotp?}`；重置时返回新密钥 |
| `DELETE` | `/api/admin/accounts/{id}` | 软删（置 `disabled`），旧会话立即失效；最后一个启用中管理员受保护 |
| `POST` | `/api/admin/invite-codes` | `{note?}`；发 8 位大写字母数字码，7 天有效、一码一用 |
| `GET` | `/api/admin/invite-codes` | `status`（`active` / `used` / `all`）+ `page` / `pageSize` |
| `GET` | `/api/admin/replays/{matchId}` | 导出 ZIP 回放包；管理员与研发可用，导出写审计 |
| `POST` | `/api/auth/invite` | 玩家侧兑换：`{inviteCode, phone, clientVersion}`；成功即绑定手机号并登录 |

配置边界（M2 最小管理台）：

- `enabled=false`：新房间/新匹配不放行（`403 GAME_DISABLED`），已有房间仍可重连收尾；
- `modes` 只接受 `casual` / `ranked` / `mixed` 子集，关闭的模式建房/入队返回 `403 GAME_MODE_DISABLED`；
- `nextDealMs` 限制 1s–10min，改后只影响之后新建的房间，已在跑的房间保留原节奏。

规则发布（M3）：

- 注册只跑 L1/L2，避免粘贴源码时同步跑 200 局；L3 可玩性 + L4 黄金回归由 dry-run 异步执行。
- `canary` / `promote` 都要求 dry-run 报告 `canaryEligible=true`（四级全跑且零 finding），否则
  `409 RULE_GATE_NOT_PASSED`。同一版本已有 dry-run 在跑时返回 `409 DRY_RUN_IN_PROGRESS`。
- 建桌分流按进程内单调序号 `seq % 100 < canaryPercent`，命中灰度版本则用灰度，否则用全量；
  两者都未配置时回落编译期内置经典。分流只发生一次，房间内不热切换。
- `ruleset_version` 在建桌时锁定，后续结算行、快照与回放都用它；已在跑的房间不受发布/回滚影响。
- 注册、dry-run、灰度、全量、回滚分别写 `ruleset.register`、`ruleset.dry_run`、
  `ruleset.canary`、`ruleset.promote`、`ruleset.rollback` 审计；注册失败也留
  `ruleset.register_failed`，detail 带阶段与 findings。
- 注册表与发布态写 `ruleset_registry` / `ruleset_deploy`；没有 PG 时只在内存生效，重启丢失。

没有 PG 时：用户列表/启停走 `Auth` 内存档案，玩法配置走 `AdminState` 默认值（改动不落盘，
重启丢失），对局列表为空；人工改分与结算死信接口返回 `503 STORAGE_UNAVAILABLE`。
审计先写 PG，失败只记日志，不阻断已经生效的管理动作。

封禁/踢人：`PATCH` 置 `disabled` 或显式 `kick` 时，`App` 递增全局踢人序号并广播；
每个 WS 会话持有自己的基线序号，只比较连接建立后的新标记，命中即退出读循环并断开。
这样既能断开当前连接，又不会让之后重新登录的新连接被历史标记误伤。

## 可观测与告警（§7.2 / §7.5）

`GET /metrics` 输出 Prometheus 文本（配置 `GF_METRICS_TOKEN` 后要求 Bearer）：

- 计数器：`gf_statehash_mismatch_total`、`gf_viewhash_mismatch_total`、`gf_action_illegal_total`、
  `gf_action_cpu_overrun_total`、`gf_action_quota_exceeded_total`、`gf_room_panic_total`、
  `gf_room_create_fail_total`、`gf_reconnect_success_total` / `_fail_total`、
  `gf_settlement_dead_letter_total`、`gf_ruleset_validation_fail_total`、
  `gf_replay_export_total`、`gf_canary_illegal_total`、`gf_canary_action_total`、`gf_room_active`。
- 直方图：`gf_action_ack_ms`（le 100/300/500/1000/+Inf），动作回执时延的告警基线。
- 现场：`gf_statehash_mismatch_info{match_id,seat}` 保留最近 16 条不一致记录；导出回放遇到
  `verified=false` 也算一次 `statehash_mismatch`（§7.5 自动导出动作已落地，通知仍由值班流程接）。

## 发布链演练与压测

```powershell
# 非法 RuleSet 必被拦：5 个 invalid 夹具逐个注入注册入口，断言无草稿残留、发布态不变
cargo test -p gf-server --test release_drill -- --nocapture

# S6 动作回执 P99 < 100ms（默认 60s、20 房、每房 2 次/秒；strict 时超预算直接 fail）
$env:GF_LOAD_SECONDS=60; $env:GF_LOAD_ROOMS=20; $env:GF_LOAD_RPS=2; $env:GF_LOAD_STRICT=1
cargo test -p gf-server --test load_minute -- --ignored --nocapture
```

压测走真实 WS 入座与 `SubmitAction`，客户端侧统计 `ActionAck` 往返时延，并回读
`/metrics` 的 `gf_action_ack_ms_count` 确认样本确实打在动作链路（2026-12-02 基线：
2360 样本，P50 2.3ms / P99 7.7ms / Max 12.1ms）。

## 合规适配层（U12）

`GET /api/compliance/status?playerId=<id>`（也接受登录态）→ `{verified, minor, dailyMinutesLeft}`。
默认 `compliance_enabled=false`，恒返回 `{true,false,-1}`；打开且 `provider != "stub"` 时回
`501 COMPLIANCE_ADAPTER_MISSING`，stub 通道按档案是否存在给 `verified`，无身份 401。



## 回放包（§7.7）

`GET /api/replays/{matchId}` 返回一个 zip（`manifest.json` / `actions.jsonl` / `hash_trace.jsonl` /
`logs.txt` / `client_summary.json`），只对**已结束**房间、且调用者坐在这桌的请求放行：

- 匿名请求 → 401；不是本桌玩家 → 403；房间还在打 → 409 + `TOO_LATE`。
- 导出时服务端自己重放一遍：从 `seed` 重新发牌、按 `roomSeq` 应用全部动作，末态 `stateHash`
  必须与房间权威状态一致，结论写进 `manifest.verified`；不一致也照常出包（便于排查），但日志会亮一行。
- 包内含他人手牌，属敏感数据；离线重放与后续观战都只读这个包，不新增房间广播扇出。
- 离线复现用 `tools/replay-viewer`：`replay-viewer <matchId.zip>`，退出码 0 表示逐步哈希一致。

## 持久化（PostgreSQL / Redis）

`M2` 第四切片。两侧各自独立可缺席：连接串不填、连不上、建表失败都只打日志并降级，
联机对局不因存储不可用而拒客。

| 变量 | 落点 |
| --- | --- |
| `[database].url` | 启动时执行 `migrations/0001_init.sql` + `0002_auth.sql` + `0003_admin.sql` + `0004_ruleset.sql`（幂等）；写 `player_profile`、`player_refresh_token`、`access_revocation`、`match_record`、`round_record`、`settlement_event`、`ruleset_registry`、`ruleset_deploy` |
| `[redis].url` | `room:{matchId}:snapshot`（按 `snapshot_interval_ms` 刷新、`snapshot_ttl_ms` 过期）、`room:{matchId}:actions`（Stream，`MAXLEN ~ actions_max_len`）、`match:queue:{gameId}`（zset 镜像） |

- 落库发生在房间之外的独立任务里：`RoomHost` 只把「结算 / 场次终止」两类事实投进
  `mpsc`，房间锁从不 `await` 数据库；`App` 侧补座位归属（`player_id`）后写 PG。
- 一局落库在同一事务里先插 `settlement_event` 再写 `round_record`（§6.6 的结算计数口径），
  两条都 `ON CONFLICT DO NOTHING`，重放同一局不会写出两条战绩。
- 启动建表用事务级 advisory lock 串行化：`CREATE TABLE IF NOT EXISTS` 不是并发安全的，
  两个进程同时首启会撞 `pg_type_typname_nsp_index`，后到的那个会误降级为不落库。
- `round_record.players` 形如 `[{seat, player_id, rank, team}]`；匿名入座 `player_id` 为 `null`。
  旧场次没有 `team`，战绩接口对应返回 `playerTeam: null`，前端退化为「胜方 N」。
- `round_record.started_at / ended_at` 用 epoch 毫秒（`bigint`），不用 PG 的时区类型。
- 账号态在 `App::attach_store` 时回灌：`player_profile` 全量、未过期 `player_refresh_token` 与
  `access_revocation`；`playerId` 序号按已有 `p-xxxxxxxx` 最大值恢复，重启后不会重复发号。
- refresh 轮换是「删旧 + 插新」同事务；登出同时撤 access（落 `access_revocation`）与可选 refresh。
  账号接口在 PG 故障时返回 `503 STORAGE_UNAVAILABLE`，但联机对局不受影响。
- 匹配队列以内存为准，Redis 里只是镜像；队列跨实例共享要等粘性路由。

## 已知取舍（都在代码里有注释）

- **重连两条路径**：水位仍在 200 条环形缓冲内、且没跨局、没落在结算空窗期 → 逐条补发
  `RoomDelta`，末尾附 `snapshotReset=false` 的快照（客户端保留本地状态、用 `viewHash` 自证）；
  其余情形一律 `snapshotReset=true`。跨局必须重发视图（新手牌表达不了），这条是刻意选择。
- **动作序号两个口径**：`ActionRecord.seatSeq` 从 0 起算（`lastSeatSeq` / 快照水位取它）；
  `SubmitAction.seatSeq` 与 `STALE_SEQ` 比的是「下一条动作序号」，比记录值大 1。
  两者由 `Room::seat_watermark` / `Room::seat_seq` 分开暴露，不要混用。
- **续局确认**：结算后各人类座位发 `RematchReady`，全员确认立即开下一局；未齐时
  `next_deal_ms` 超时兜底，bot 视为 ready。判定只认 `phase=settle` 且当前绑定座位，
  不依赖房主；`RematchState` 在结算、确认、重连、入房时补发。
- **大厅是内存态**：房码表、票号表、匹配队列都在进程内，重启即清；Redis 里的
  `match:queue:{gameId}` 只是镜像，读回来仍以内存为准。
- **撮合只在入队时触发**：没有后台撮合线程，同时入队的四人能立刻成房；错峰入队靠下一
  个入队者带着前面的票成房，等价于「有人进队才撮一次」。
- **预留座位不校验身份**：`RoomHost::reserve` 只按座位号兑现，谁先连上谁坐；
  账号切片接 token 后收紧。
- **预留座位绑定玩家**：带 token 时预占与入座都记 `player_id`，别人拿同一座位号也抢不走；
  不带 token（`GF_REQUIRE_AUTH` 关闭）退化为匿名预留，仅按座位号兑现。
- **账号表已落库、令牌仍在内存**：`player_profile` 登录即 upsert；验证码表与 refresh 表还在
  进程内（重启失效），换存储不影响 HTTP 契约与字段位。
- **落库失败进死信，人工可补写**：三次写失败后写 `settlement_dead_letter`；后台可查看
  payload 并触发重试，成功后标记 `resolved_at`。`settlement_compensation` 自动补偿流程仍未做。
- **动作流按局整体写入**：结算时把本局动作一次性 `XADD`，Redis 不可用时该局动作只留在进程内，
  不阻塞结算。
- **refresh 只存哈希**：库里（现在是内存）存 `sha256(refresh)`，泄库也拿不到可用凭据；
  但每账号只允许一条活跃 refresh，多端会互相顶掉（§5.15「不允许多端并行刷新」的直译）。
- **房间状态只在内存**：进程重启后 PG 里有战绩、Redis 里有最后一次快照，但房间对象不恢复；
  冷启动续桌属 M3。

## 错误码怎么落

只允许 §5.7 全表里的值。当前映射：

| 场景 | `reason` |
| --- | --- |
| 目标座位被占 / 房间已满 | `RS_SEAT_TAKEN`（经 `JoinAck`，附 `availableSeats`） |
| 请求 `seat` 与绑定座位不一致 | `AUTH_INVALID` |
| 客户端版本低于下限 | `CLIENT_TOO_OLD` |
| `seat_seq` 低于该座位水位 | `STALE_SEQ` |
| 非行动座位提交 / 不在出牌阶段 / 场次已终止 | `TOO_LATE` |
| 引擎/房间拒绝动作（非法牌型、无此牌、超长 requestId） | `ACTION_ILLEGAL`（`ActionAck.reason`，动作级） |
| 发码过频/超日限 | `RATE_LIMITED`（429，附 `retryAfterMs`） |
| 房间码从未发放 | `INVITE_CODE_UNKNOWN`（404，顶层 `reason`） |
| 房间码已过期 | `INVITE_CODE_EXPIRED`（404，顶层 `reason`） |
| 匹配票号不存在 | `TICKET_UNKNOWN`（404，顶层 `reason`） |
| 其它大厅入参不合规（游戏/模式/座位数） | `RS_SCHEMA_INVALID` + `detail` |

`M2-GAP-proto-04` / `M2-GAP-05` 已裁定并落码：动作拒绝用正式码 `ACTION_ILLEGAL`，
房间码/票号不再借用 `RS_SCHEMA_INVALID` 的 `detail`。`RS_SCHEMA_INVALID` 只保留给
真正的字段格式错误（非法 `gameId`、`mode`、`seatsCount` 等）。

## 加测试的落点

- 规则相关 → 不要写在 `services/server`，写 `crates/table-runtime/tests/`。
- 服务端行为（幂等、水位、入座分配、广播帧形状）→ `tests/online_round.rs`。
- 传输层（握手、帧编解码、版本闸门）→ `tests/ws_smoke.rs`。
- 帧头编号 → `crates/protocol/src/wire.rs` 的单元测试（只增不减）。
- 实库链路 → `tests/store_live.rs`：设置 `GF_TEST_DATABASE_URL` / `GF_TEST_REDIS_URL` 后跑；
  规则表与段位结算用独立 schema，断言结束即删，不碰公共库的 `ruleset_deploy` 单例。

