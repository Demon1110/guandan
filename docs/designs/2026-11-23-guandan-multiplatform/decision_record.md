# 裁决台账

本文件记录 round-01（172 条）、round-02（107 条）、round-03（91 条）、round-04（95 条）、round-05（79 条）共 544 条发现的裁决。裁决取值：`PROPOSE FIX`（接受并入文档）、`CONTEST`（驳回，附证据）、`ESCALATE`（需人决策）、`DECLINE`（不采纳且不入文档）。状态取值：`settled`（已落进文档或已驳回）、`open`（尚未处理）、`reopened`（改后又被重提）。

结构校验只认 `## 裁决台账` 段内、首格为 `F{步}-NN` 的六列表格，别在本段插小标题。

口径说明：`settled` 在本轮指"该条的处理动作已并入 `design_draft.md` 的对应修订"（含新增 §5.12 状态摘要、§5.13 掼蛋规则规格、§5.14 生命周期、§11.2 的 U11/U12）。**是否真的修好，由 round-02 的新金鱼复核**——被复核对回来的条目不在这里洗白，会在 round-02 台账里以新编号重提。

## 裁决台账

| Finding | 轮次 | 裁决 | 证据 | 处理 | 状态 |
| --- | --- | --- | --- | --- | --- |
| F5-01 | round-01 | PROPOSE FIX | G1 行"判定依据 S2"；§2.1 该行"Capacitor 6 **押后**（U5：版号暂缓，商店端不进关键路径）"；U5 状态 settled。 | 把 G1 改写为"Web + 桌面三平台共四端可在 v1 完整打完"，把六端单列为 G1' 并标注"启用条件：移动壳进入里程碑"；同步修订 S2 的映射说明，避免 S2 继续指向六端。 | settled |
| F5-02 | round-01 | ESCALATE | §2.2"支付与变现…一律不做，只在 `apps/server` 留…空实现"；R5 缓解手段原文；§3.4"版号与备案…6～12 个月"；U5 settled。 | 在 §11.2 新增一项未决项：商业化起点与版号提报的触发条件（具体日期 + 责任人 + 提报批次），并给出"提报日 D → 可收款日"的日历区间（含 A9 的 6～12 个月）；R5 的季度回看改为对这张日历的偏差检查。 | settled |
| F5-03 | round-01 | PROPOSE FIX | R2 缓解手段三项原文"先砍麻将族 → 再砍原生壳 → 最后砍观战"；§12.2 第二、三次变更的工时增量；D6"工期 +16 周"；§1.1"一个想长期运营的掼蛋产品"。 | 在 §1.3 明示主定位；把 R2 的淘汰顺序改为"先砍 DSL（回落到每玩法一个 crate）→ 再砍原生壳 → 最后砍观战"，并写明触发判据（例如第 16 周 gate 未达成即按该顺序执行）。 | settled |
| F5-04 | round-01 | CONTEST | §8.1 矩阵列出管理员/研发/运营/客服/只读五角色；§3.3 约束 5"2 人 18 周…不额外配人"；§2.2"麻将：v1 完全不碰"；§2.1"斗地主完整可玩（用来验证 DSL 表达力与'零代码上新'）"。 | 给 D6 补一条可验收的生效判据：v1 之后 3 个月内存在第 2 款玩法的上线计划，且存在至少 1 名非研发的 RuleSet 作者；判据不成立则 D6 回落"每玩法一个 crate"，并把 +16 周从基线移除（按路径 A 执行）。 | settled |
| F5-05 | round-01 | PROPOSE FIX | 12.2 五行只列增量数字；D7"编辑器开发量 +2 周；两视图要保持同构"；§5.3 要求 `RuleSetBody` 用固定变体 ADT。 | 12.2 每行补一列"受影响的上游交付物与返工估算"；D7 注明"每新增一个原语，编辑器成本 = 原语本身 + 两套视图映射"；据重算结果决定 34～38 是否仍成立，若无法重算就把基线标为"未估"，不保留一个看起来精确的数字。 | settled |
| F5-06 | round-01 | PROPOSE FIX | 矩阵五列角色；§3.3 约束 5；§8.1"2 人团队做不到双人复核，因此用发布二次确认替代…这一条是'配置即炸弹'的唯一护栏"；D10 自述同一事实。 | 把"唯一护栏"改为"误操作护栏（防手滑、不防同人越权）"；并在 §8.6 补一条机器复核：发布前必须绑定额外证据（该 RuleSet 的 L4 黄金用例通过签名，或该版本已合入版本库并留下第二人提交记录），使 TOTP 之外存在不依赖人头的 | settled |
| F5-07 | round-01 | PROPOSE FIX | §2.1 该行原文；U5 settled；§8.4 表内无年龄相关条目。**不确定**：需要法务或版号代办对"Web/H5 非商店渠道、无版号、免费内测状态下的实名与防沉迷义务"给出书面答复。 | 把 U5 的结论拆成两条并列结论："商店端押后" + "设 D_compliance（实名/防沉迷接入完成）为公网开放硬 gate"；并在 §11.2 新增未决项："无版号免费内测是否必须接实名与防沉迷"，责任人写为法务/代办。 | settled |
| F5-08 | round-01 | PROPOSE FIX | `license.md` 收录规则 1 原文；字体节表头"商用允许／嵌入允许"；登记表与字体节均为"（待补）"；§3.4 该行"阻塞 M1 UI（A3）"。 | 把收录规则改为"允许 CC0、OFL（随分发保留版权声明）、以及其他明确允许商用与嵌入的许可"；字体节增加一列"许可文本随包分发的位置"；对牌面写明"若无成套 CC0 素材则自绘，自绘工时计入 M1 基线"，不要把它当成零成本。 | settled |
| F5-09 | round-01 | PROPOSE FIX | §6.5 两行字段与流程原文；§6.2"下发快照 + fromSeq 起的增量（环形缓冲保留最近 200 条事件）"；§6.5 恢复耗时列"单局 ≤300 步，预期 <200ms"。 | 二选一并在 §6.5 写死：要么快照存完整区域内容（同时给出体积预算与写入频率，以及它与 `zoneDigest` 的校验关系）；要么把快照降级为"日志锚点 + 哈希校验点"，恢复统一从 seq 0 重放，并按 §10.5 的 `apply | settled |
| F5-10 | round-01 | PROPOSE FIX | 约束 3 原文"客户端与服务端都不得构造'全量手牌'对象"；§7.2 该指标"**>0 即 P0**：10 分钟内出现任意一次，立即告警并自动导出该局回放"；§7.6 第二行三步。 | 拆成两个名字并落成两个类型：`stateHash`（全量，仅服务端与 CI 使用）与 `viewHash(seat)`（视图投影哈希，客户端使用）；P0 指标改为 `viewhash_mismatch_total`；§10.4 增加一条"服 | settled |
| F5-11 | round-01 | PROPOSE FIX | 约束 2 禁用 `SystemTime::now()` 原文；§8.6 该行；§7.2 该指标"阈值>0.05% → 自动回滚"；§5.6"出现 `stateHash` 不匹配或非法动作率超标，自动回退到上一 `active` 版本"。 | 把 CPU 超预算的处理从"判非法动作"改为"记 `action_slow_total` 并进 P2"，并从 `action_illegal_total` 中剔除；预算只在 native 服务端生效，客户端不做截断（只渲染）；若必须保留截断 | settled |
| F5-12 | round-01 | PROPOSE FIX | C3 明确 `wasm32-unknown-unknown`；§8.6 该行原文；§10.4 要求双端 `stateHash` 与 `legal_actions` 逐步一致。**不确定**：本项目实际构建参数（`panic` 策略、是否启用异常处理提案）需 M0 的 wasm p | 在 §8.6 按产物分别写：native 用 `catch_unwind`（并注明需要 `panic=unwind`）；wasm 侧必须在 §10.4 增一条 panic 注入用例，用它证明确切行为——证明能捕获，或明确约定 abort 后 | settled |
| F5-13 | round-01 | PROPOSE FIX | §10.7 表头六列；§2.1 该行"押后"；约束 6 原文"需在 M2 做一轮真机回归"；§2.4 M2 行清单。 | 把 §10.7 拆成"v1 四端清单"与"六端清单（启用条件：移动壳进入里程碑）"；并把 WebKitGTK 的分歧提前到 M1 的第一项桌面壳冒烟（Linux 桌面壳在 v1 内存在，可以承担这个验证），使三个 WebView 内核里至少 | settled |
| F5-14 | round-01 | PROPOSE FIX | §3.2 三行数值；A4"首年 DAU < 1 万"；§4.8 S6"房间数超过单机上限（约 5000 房间，待压测）"。 | 把压测基线改写成"由 A4 推出的峰值在线 × 3 倍余量"（并写明所用的同时在线比例假设），把"单机 5000 房间"标成显式假设或删除——它现在凭空决定了 S6 的重新考虑条件。 | settled |
| F5-15 | round-01 | PROPOSE FIX | §2.2 该条原文；U5/D18"首发只做 Web/H5 + 桌面自主分发"；§10.7 列（Windows/macOS/Linux/Android/iOS/Web）；§3.3 约束 6 只提 Android WebView 碎片。 | 在 §2.3 明确"链接分享的目标容器"，并把该容器列为 §10.7 的第七列（或作为 Web 列的必测子项）；同时把"内置浏览器"的失败模式（音频解锁、手势冲突、后台挂起）写进 §10.7 的检查项，而不是留给 R9 的"打包签名"。 | settled |
| F5-16 | round-01 | PROPOSE FIX | 约束 2 原文四条；§10.4 第 3 步"比对 `stateHash`、`legal_actions` 的排序结果（排序也必须一致）"；§5.8 `jsonb` 存储。 | 在 §3.3 约束 2 增补为六条：禁 `f32`/`f64` 参与任何影响判定的计算（或改用定点数）、禁 std 超越函数、固定 RNG 算法与种子派生、固定序列化字段顺序、固定排序（等价元素须有显式兜底键）、禁依赖 `usize` 位宽 | settled |
| F5-17 | round-01 | PROPOSE FIX | §4.4"简报 S10 要求…"；§1.4'"沿用概念简报 S1–S9，本条只补两个…"'；§1.4 差异说明"简报 S1 写的是'Node 与浏览器重放比对'"。 | 把 §4.4 理由 1 的"简报 S10"改为"§1.4 的 S10（由简报 S1 改写）"，并在 S10 条目里补一句"原始出处 S1"；其余引用 S10 的地方（§4.9、§4.10、D1）同步核对。 | settled |
| F6-01 | round-01 | PROPOSE FIX | §1.3 五行的"判定依据"列；§1.4 首句；评审包 §3 白名单不含概念简报，本次评审无法补齐。 | 把 S2／S3／S4／S5／S7／S9 的判定语句原文各抄一句进 §1.4（每句须可验收，例如"4 人房间中任一玩家断线 90 秒内可恢复并继续出牌"），或把 §1.3 判定依据改成文内可读的判据编号。 | settled |
| F6-02 | round-01 | PROPOSE FIX | 编号出现于 §2.2（A3）、§2.4（A1）、§3.2（A4）、§3.4（A5）、§4.9／D6／D7（A14、A16、A17）、§12.1（A11、A12、A15）；全文无 A 假设表。 | 在 §1.2 之后加一张"假设登记表"，四列：编号／假设内容／不成立的后果／验证时点，把十处已引用的编号补齐，未被引用的编号删除。 | settled |
| F6-03 | round-01 | PROPOSE FIX | 五处均把它当既成概念使用，无一处给出定义或示例值；§7.3 只把它列为日志字段名；§6.5 同时出现 `stateHash` 与 `zoneDigest` 却无对照。 | 在 §5 增一节：字段清单（座位、各区牌、牌力级、轮次水位、RNG 状态）、规范化规则（字段排序、集合用有序容器序列化、整数编码）、计算位置；并说明 `zoneDigest` 是它的子集还是独立摘要。 | settled |
| F6-04 | round-01 | PROPOSE FIX | §4.1 表"传输层"行；§6.2 重连条目；§6.4 幂等三元组；§5.6 表只有 `/admin/*` 与 `GET /admin/games`。 | 在 §5 增一张消息表（消息名／方向／字段名／类型／必填／版本字段），至少覆盖 §6.2、§6.4 引用的快照、增量、动作提交、动作回执四类，并给出字段裁剪标记（哪些字段属于 `view(seat)`）。 | settled |
| F6-05 | round-01 | PROPOSE FIX | 三处 18 周（§2.4、§3.3 约束 5、§4.3 列名）；两处 34–38 周（R2、§12.2 末段）；D6 代价列"工期 +16 周"。 | 全文统一到 34–38 周一档：§2.4 明确"M0–M1 共 16 周硬 gate、整体 34–38 周"，§3.3 约束 5 改为"2 人、34–38 周"，§4.3 列名改为"34–38 周可落地"并按新尺度重打分。 | settled |
| F6-06 | round-01 | PROPOSE FIX | §2.4 M4 行的"明确推迟"只列"这两款的完整规则与美术"，即最小可玩属允许项；§2.2 "麻将：v1 完全不碰（含最小对局）"；U2 settled。 | 把 §2.4 M4 允许项改为"斗地主最小可玩"，麻将移入推迟列并注明"v2 立项后"，或反向删除 §2.2 与 U2 的麻将结论。 | settled |
| F6-07 | round-01 | PROPOSE FIX | §5.2 牌型类只有 `same-rank`／`straight`／`consecutive-pairs`／`consecutive-triples`／`with-attachment`／`all-same-suit` 六种，无炸弹类；§5.1 示例 ladder 与 `wild | 在 §5.2 增补炸弹类原语（参数：张数、是否要求同花、是否允许王），在 §5.1 增一节给出 id 语法（rankKey／cardId／patternId 各自的字面量规则与占位符替换时机），并校验 ladder 每个元素都能被语法解释。 | settled |
| F6-08 | round-01 | PROPOSE FIX | §5.2 原语分类为发牌／牌型／比较／行动／轮转／窗口／计分／视图／随机／断言，不含进贡；§5.1 示例 `lifecycle: [deal, tribute, play, settle]`；S11 与 §10.3 第三行点名 antiTribute／抗贡。 | 补 `tribute.*` 原语（发起条件、贡牌选择、还贡、抗贡判定）及参数表；若不打算在 v1 支持进贡，则从 lifecycle 移除 `tribute`，同步删除 S11 的 antiTribute 与 §10.3 的抗贡用例。 | settled |
| F6-09 | round-01 | PROPOSE FIX | §1.2 表标题明确写"C1–C6 已由用户确认"；§4.9 末行依据列" `C7`、`C8`、`A14`、`A16`"；D7 依据列 `C9`。 | 在 §1.2 补 C7／C8／C9 三行（结论＋确认日期＋影响），或把正文引用改为本文档章节号。 | settled |
| F6-10 | round-01 | PROPOSE FIX | §1.4 两条新增与"与简报的差异说明"段；D9 依据列；§10.3 表第三行末尾"（§S8）"。 | 在 §1.4 补 S12 的判定语句（"引擎导出 JSON Schema 且 schema 版本与后台约定"，须可验收），把"§S8"改为 §1.4 已有条目编号或具体章节号。 | settled |
| F6-11 | round-01 | PROPOSE FIX | §1.2 C1 行结论"版号与备案进关键路径"；U5 "版号退出关键路径"；§2.1 shell 行"Capacitor 6 押后（U5：版号暂缓）"；D18。 | 在 §1.2 C1 行注明"已由 U5 于 2026-11-23 修订"并改写结论内容，使前提表与 U5 一致；§3.4 同步标注"不阻塞内测、阻塞商店上架（商店已押后）"。 | settled |
| F6-12 | round-01 | PROPOSE FIX | §2.4 表只有"允许进入／明确推迟"两列；§2.1 阶段列只有 M 标签；§12.2 只给总周数。 | 在 §2.4 增"起止周／出口判据／人力分配"三列，把 34–38 周分解到 M0–M4，并使 §2.1 阶段列与之一一对应。 | settled |
| F6-13 | round-01 | PROPOSE FIX | §5.2 发牌／行动原语"允许改状态：是"；§8.6 "`view.project` 是唯一出口，引擎不提供全量视图 API"；§4.1 用该约束解释弃用全量 schema 同步。 | 把约束 3 改写为"任何跨进程边界（下发、日志、观战流、回放导出、AI 输入）只允许 `view(seat)` 形态；服务端引擎内部持有全量状态且不对外暴露"，并补一句日志与导出如何脱敏。 | settled |
| F6-14 | round-01 | PROPOSE FIX | §3.2 该行自注"由上面两项推算"，而两项分别是动作总量与消息体积；末段结论句"按此量级，瓶颈不在吞吐"。 | 补"单局时长"或"人均出牌间隔"一行并写出 4×0.3=1.2 msg/房·秒 的推导；补峰值带宽一行算式；取不到时长就把 0.3 标为显式假设并写验证时点。 | settled |
| F6-15 | round-01 | PROPOSE FIX | §4.4 第 3 条自身列举的三项周数；§4.9 第一行代价列；D4 代价列"平台能力需自写 4～6 周"。 | 把大厅、后台骨架、部署与联调的周数逐项补入使分项之和等于总数，或把结论改为 3 周并同步 §4.9／D4。 | settled |
| F6-16 | round-01 | PROPOSE FIX | §4.5 该行；§6.7 Redis 行"不重启进程（重启必丢局）"；§6.5 恢复依赖 Redis 动作日志与快照。 | 删除该表述，或增一小节：热备形态（active 接流量、passive 只读日志）、切换判据与 RTO（例如"复用 §6.5 快照＋重放，单房间 RTO ≤200ms"）。 | settled |
| F6-17 | round-01 | PROPOSE FIX | §4.8 该行"房间数超过单机上限（约 5000 房间，待压测）"；R3 触发列"房间密度掉到 200 以下"；§3.2 "同时房间数目标 1000（压测基线）"。 | 统一为"单实例（4C8G）承载 N 房间"并给出 N 的推导或标为待测；若 200 是性能不达标告警下限，写明它与 5000 是什么关系（同一实例的不同判据还是不同配置）。 | settled |
| F6-18 | round-01 | PROPOSE FIX | §2.4 M0–M1 允许项；§2.1 玩法行"斗地主完整可玩……M3–M4"；§2.2 麻将条与 U2 settled；R1 验证点"M0 第 4 周 gate"、R4 验证点"M0 末……三款玩法"。 | 把"斗地主 RuleSet 跑通"提升为 M0–M1 的独立交付物并在 §2.1／§2.4 登记工时与阶段；或把 R1／R4 的验证时点改到 M3（斗地主首次可玩）与 v2 立项前（麻将纸面推演）。 | settled |
| F6-19 | round-01 | PROPOSE FIX | §6.3 表首列"单步超时 1 次"无秒数；§6.2 "倒计时照常推进，超时按 §6.3 处理"与"倒计时用房间 tick 驱动"但未给 tick 频率。 | 在 §6.2 补一张计时参数表：每步倒计时秒数、房间 tick 频率、超时动作是否占 `seq`、超时动作是否广播、托管满 N 局的计数对象（match 还是 round）。 | settled |
| F6-20 | round-01 | PROPOSE FIX | §6.6 "settlementId = matchId + roundNo"；§6.3 "托管满 3 局"；§5.5 "直到该场结束"；§10.7 "结算弹窗与再来一局"。 | 增一行术语定义：match（一场，含全部级数）、round（一局，一付牌）、trick（一手），各带编号与生命周期，并把上述四处改用定义后的名字。 | settled |
| F6-21 | round-01 | PROPOSE FIX | §6.6 "bot 房只写 round_record……human 房才是正式战绩"；§4.5 "不足 4 人用 bot 补位并在 UI 标注"；R11 行。 | 把 `matchType` 定义为三值（`bot`／`mixed`／`human`），给出 `mixed` 的战绩口径与匹配池归属（建议：不写 `player_stat`、不进排行）。 | settled |
| F6-22 | round-01 | PROPOSE FIX | §6.2 "下发快照 + fromSeq 起的增量（环形缓冲保留最近 200 条事件）"；§3.2 "单局动作数 100～300 次"。 | 写明"当 lastSeq 早于缓冲最小 seq 时，只发快照并以快照 seq 为新起点"，并在 §5.7 增对应错误码（如 `SNAPSHOT_REQUIRED`）。 | settled |
| F6-23 | round-01 | PROPOSE FIX | §2.2 末条"不做 BI 报表、客服工单、财务对账"；§8.1 "导出回放包 客服 ✓（仅本人工单关联局）"；§8.3 第三条；§3.3 约束 5 "2 人……后台与运维也由这 2 人承担"。 | 二选一：把客服导出权改为"管理员按 matchId 临时授权并落审计"，或把"最小工单（工单号+关联 matchId）"纳入 §2.1／§2.2 并登记工时；另在 §8.1 加一列"v1 由谁承担"。 | settled |
| F6-24 | round-01 | PROPOSE FIX | §8.6 "超预算即判该动作非法并记录"；§7.2 `action_illegal_total` 行；§9.4 canary 通过条件；§9.5 触发条件"非法率 >0.05%"。 | 为超预算单列计数器（`action_cpu_budget_exceeded_total`）并从非法率分子中排除，同时把该指标纳入 §7.2 与 §9.5 的判据。 | settled |
| F6-25 | round-01 | PROPOSE FIX | §9.5 表触发条件列；§7.2 整表。 | 在 §7.2 增 `room_process_crash_total{reason}` 并定义分母（每千房间·小时或每千局），§9.5 改引该指标名。 | settled |
| F6-26 | round-01 | PROPOSE FIX | §5.6 表 publish 行；§5.8 `ruleset` 行 status 列；§9.4 表六行与末句"每阶段切换必须由人确认"。 | 以 §9.4 六阶段为唯一状态机：publish 入参改为 `stage`，§5.8 补 ramp-5／ramp-25，并逐条标出迁移的触发者（人／系统）。 | settled |
| F6-27 | round-01 | PROPOSE FIX | §6.5 "动作日志……追加到 Redis Stream"与"房间快照 每 30 秒"；§6.7 "匹配队列失效、快照写不进"；§4.5 "Redis 房间快照"。 | 把该句限定为"规则发布相关只有两个指向 key"，并在 §5.8 或 §6.5 增一张 Redis key 清单（key 模式／类型／TTL／写入方／丢失后果）。 | settled |
| F6-28 | round-01 | PROPOSE FIX | §4.5 玩家存储行；§6.6 结算与对账段；§8.8 首条字段清单；§9.8 第一行；§5.8 `audit_log` 行。 | 把 §5.8 拆成"规则发布存储"与"业务存储"两张清单，给出四张业务表的主键、幂等键与 `matchType` 字段；审计表字段统一到一处。 | settled |
| F6-29 | round-01 | PROPOSE FIX | §1.4 S10 只写"同一份 `crates/engine`……wasm32 与 native"；§2.1 `crates/ai` 为独立 crate（阶段 M1）；G3 与 §2.4 M0–M1 gate"Web 端 + 本地 bot 可完整打完一场"。 | 在 §2.1 明确 `crates/ai` 的 wasm 目标（或给出"客户端内嵌 L0 规则 bot"的降级方案），并在 §10.1 端到端层补一条"离线 bot 完整对局"用例。 | settled |
| F6-30 | round-01 | PROPOSE FIX | §5.1 `view: {hide: [other.hand, other.deck]}`；§5.2 视图原语"可见字段集合"；§8.6 "`view.project` 是唯一出口"；§3.3 约束 3 "只能拿到 `view(seat)`"。 | 统一为单一机制（建议 `view.project` 白名单），规定字段路径语法（`seat.n`／`other`／`zone.id`）与默认集，删掉 `hide` 或规定它是对 project 结果的差集。 | settled |
| F6-31 | round-01 | PROPOSE FIX | §5.1 字段表与示例 YAML；§5.2 红线 4"`PatternId`／`ZoneId`／`ActionId` 是 newtype……必须能在索引里查到"。 | 条目改为 `{id, primitiveId, params}`，规定 `legalFrom` 取值为 `patterns[].id` 的集合（或 `*`）。 | settled |
| F6-32 | round-01 | PROPOSE FIX | §1.1 "6 类终端"；G1 "六端都能完整打完一场"；§2.1 shell 行三壳（Tauri 2／Capacitor 6／浏览器）；§10.7 六列表头。 | 在 §1.1 加一句"六端＝Windows／macOS／Linux + Android／iOS + 浏览器"，并在 §2.1 写出壳与端的对应。 | settled |
| F6-33 | round-01 | PROPOSE FIX | 三处逐条对照。 | 以 §2.1 为唯一清单并统一为"七项"，把"人工改分（补偿）"补进 §2.1，或注明它在 §8.1 只是权限占位、v1 不实现。 | settled |
| F6-34 | round-01 | PROPOSE FIX | §2.1 该行"……+ 静态校验器"；§5.4 L3／L4 两行（耗时 20～60s、按用例数线性）。 | 交付物写成"校验器 L1／L2（静态）+ L3／L4（动态，依赖 `crates/table-runtime`）"，或把 L3／L4 的运行器列入 `apps/server`／后台交付物。 | settled |
| F6-35 | round-01 | PROPOSE FIX | §2.2 该条原文；§11.2 U6 "产品只做中文"。 | 拆成两条："不做多语言（仅中文）"与"只提供浅色／深色两套主题，不做可换肤"。 | settled |
| F6-36 | round-01 | PROPOSE FIX | §3.4 表该行；§11.3 表第四行；§12.2 第五次变更"域名与 ICP 备案重新列为 M0 前置项"。 | 统一为"域名先解析（M0 前置，海外可先行）→ M2 部署前完成 ICP 备案"，并同步三处。 | settled |
| F6-37 | round-01 | PROPOSE FIX | §1.4 两条新增与"与简报的差异说明"段；§4.4 第 1 条首句。 | 改为"本文档 S10"或"S1 改写后的 S10"。 | settled |
| F6-38 | round-01 | PROPOSE FIX | §5.1 zones 字段 `{id, scope, capacity}`；§5.4 L2 行"牌数守恒（deck × copies = 各区容量和）"。 | 补 `capacity` 的必填性与默认值，把判据写成"总牌数 ＝ Σ 各 zone 当前牌数（含私有区与公共区）"并说明移动规则。 | settled |
| F6-39 | round-01 | PROPOSE FIX | §5.1 actions 字段行；§5.2 行动类原语三行。 | 删除未实现的两个枚举值，或在 §5.2 补 `action.claim`／`action.declare` 的参数与状态影响。 | settled |
| F6-40 | round-01 | PROPOSE FIX | §6.6 对账任务段原文。 | 给出三条各自的比较公式与分母（例如"`player_stat`.total_games 之和 vs `round_record` 条数，偏差率＝差值／条数"），版本项改为集合一致性检查。 | settled |
| F6-41 | round-01 | PROPOSE FIX | §7.1 表第二列"4 个 P0 信号必须能在 1 分钟内触发"；§7.2 阈值列；§7.5 P0 行。 | 把 §7.5 三类逐一映射到指标名+阈值（结算账不平→对账偏差 >0.1%；全服无法建房→`room_create_fail_rate` >5%），凑齐四项回填 §7.1。 | settled |
| F6-42 | round-01 | PROPOSE FIX | 上述四处原文。 | 给出统一公式（分子＝被拒动作数，分母＝该维度动作提交数）并在四处标注维度与统计窗口。 | settled |
| F6-43 | round-01 | PROPOSE FIX | §7.7 末句；§9.3 三条 bullet；D14。 | 明确"回放包与对应镜像 tar 一并归档"，重放器输入从"选择镜像"改为"加载本地镜像 tar 或对应版本二进制"，并统一名字。 | settled |
| F6-44 | round-01 | PROPOSE FIX | §9.6 该条；§5.6 表全表。 | 在 §5.6 增 `GET /games`（入参 `clientVersion`，出参 `[{gameId, minClientVersion, rulesetVersion}]`）并注明字段维护方。 | settled |
| F6-45 | round-01 | PROPOSE FIX | §10.2 首句；§11.1 风险表与 §10.2 表逐条对照。 | 把 R3／R9／R12 补进表内（都可写可跑用例），其余七条标注"非测试项：靠 §2.4 gate／问卷／评审／运营观察"，并把首句改为"可在测试中验证的风险"。 | settled |
| F6-46 | round-01 | PROPOSE FIX | §1.4 S10；§10.3 表第一行与第二、四行；§10.4 第 1 步"用例来源：`action log` 集合"。 | 在 §10.3 注明 M0–M1 期间以"手工构造 40 条+种子库 100 条"充当双端比对集，并说明它们与 `actions.jsonl` 的格式关系。 | settled |
| F6-47 | round-01 | PROPOSE FIX | §1.2 C6 行"开源（CC0 / 可商用）"；R10 缓解列"只用 CC0"；D16"只用 CC0"；`docs/assets/license.md` §收录规则第 1 条。 | 以 license.md 的"CC0 或商用免署名"为唯一判据，把 C6 与 R10／D16 的"只用 CC0"统一改写。 | settled |
| F6-48 | round-01 | PROPOSE FIX | §5.6 表第 1、2 行。 | 幂等列改为"幂等（同 body＋同 If-Match 重放无副作用）"，并加一列"冲突响应码（412／409）"。 | settled |
| F6-49 | round-01 | PROPOSE FIX | §4.10 末尾；上文唯一四列表是 §4.9 决策记录表。 | 并入 §4.9 决策记录表（并补 S12 定义，见 F6-10），或删除。 | settled |
| F6-50 | round-01 | PROPOSE FIX | §12.1 表末两行 D16、D18。 | 补 D17（若对应 U4"AI 分三档且人机房不计分"），或把 D18 改为 D17 并检查正文引用。 | settled |
| F6-51 | round-01 | PROPOSE FIX | §10.5 表两行与末句。 | 统一写成"预估上限（M0 实测后替换）"，并注明测量环境（机型、编译 profile、wasm 运行时）。 | settled |
| F7-01 | round-01 | PROPOSE FIX | L102 "`C4` 确认 2 人 18 周"；L137 "2 人 18 周"；L828 "34～38 周基线不成立"；L893–894 "基线 18 → 32～36 → 34～38 周" | 在 §2.4 用一张表给出 M0/M1/M2/M3/M4 的起止周，删掉 L102 对"18 周"的引用。验收：五个阶段的周数之和等于声明的 34～38 周，且 M1 结束点在 16 周、联机内测落在第 20～24 周。 | settled |
| F7-02 | round-01 | PROPOSE FIX | L436 "服务端以 `actionId` 去重，重复到达直接返回该动作上次的处理结果"；L285 `{id, type, legalFrom}`、"type 取自固定枚举"；L308 `{ id: play, type: play, … }`；L521 示例 `play` | 引入客户端生成的全局唯一 `requestId`（或改用 `matchId + seat + seq`）作为去重键，并把 §5.1 的 `id` 改名为 `actionKind` 以消除同名。验收：集成用例中同一局连续两次 `play` 都 | settled |
| F7-03 | round-01 | PROPOSE FIX | L306 `lifecycle: [deal, tribute, play, settle]`；L316–327 原语仅 `deal.*` / `pattern.*` / `compare.*` / `action.*` / `turn.*` / `window.*` / `sc | 在 §5.1 增补四个具名字段（如 `tribute.{enabled, chain, returnPolicy}`、`wildcard.inStraightFlush`、`compare.bombOrder`、`passLevel.pol | settled |
| F7-04 | round-01 | PROPOSE FIX | L67、L79、L99、L830、L846 原文如上 | 三处统一为"v1 不含麻将"；若保留表达力矩阵，改写为 M0 末的纸面推演产物（与 R13 一致），明确不含可运行对局。验收：§2.1 / §2.2 / §2.4 / U2 四处的麻将表述字符串一致，M4 交付清单只列斗地主。 | settled |
| F7-05 | round-01 | PROPOSE FIX | L24 "版号与备案进关键路径"（并称 C1–C6 已确认）；L34 G1 六端；L66 "移动壳**押后**（U5：版号暂缓，商店端不进关键路径）"；L146 "阻塞 M2 打包与 TestFlight"；L807 表头含 Android/iOS；L857 同 | G1 改为"v1 = Web + Windows/Linux/macOS 桌面壳四端可完整打完一场"，六端降为 v2 判据；§10.7 的 Android/iOS 两列标注"移动壳解押后启用"；§3.4 / §11.3 的 Apple/Go | settled |
| F7-06 | round-01 | PROPOSE FIX | L38 G4；L124 "单房间连接 4"；L210 "不足 4 人用 bot 补位"；L450 "向 4 名玩家推送补偿券"；L613 "替换为 `p1..p4` 别名"；L277 `teams` 为空表示斗地主 | 把上述"4"全部替换为 `seats.count`（取自 RuleSet），匹配与补偿按该字段参数化。验收：斗地主 RuleSet 上线时 `crates/table-runtime` 与 `apps/server` 的 diff 为空。 | settled |
| F7-07 | round-01 | PROPOSE FIX | L446 `{seq, actionId, action, actor}`；L558 `seq / seat / actionId / cards / ts`；L781 "用例来源：action log 集合（manifest + actions.jsonl），与回放包同格式" | 只保留一份 `ActionRecord`（seq / seat / actionId / payload / ts），Redis Stream 与 actions.jsonl 共用它。验收：§10.2"断线恢复出错"用例直接拿导出包的 ac | settled |
| F7-08 | round-01 | PROPOSE FIX | L420 "带 `matchId + seat + lastSeq` 重连"；L437 "`seq` 必须严格递增；`seq` 小于当前水位视为过期" | 定义 seq 为每座位单调递增、服务端按 `(matchId, seat)` 维护水位，另设 `roomSeq` 只用于广播排序。验收：集成用例中 4 端同时提交且乱序到达，所有动作各被接受一次、无 STALE_SEQ。 | settled |
| F7-09 | round-01 | PROPOSE FIX | L419 "90 秒宽限期"；L427 "自动执行'过'"；L428 "连续 2 次超时→托管"；L429 "托管满 3 局→移出"；L430 "全员离线超过 5 分钟→整场判流局" | 定义状态机优先级：全员 offline 累计 5 分钟优先于托管，进入托管不重置该计时器。验收：故障注入用例"A 全断 6 分钟"只产出一种终局（流局），且补偿记录恰一条。 | settled |
| F7-10 | round-01 | PROPOSE FIX | L630 原文；L138 "iOS 无 JIT，因此客户端引擎必须走 wasm"；L45 S10 双产物逐局一致；L794 "gzip 后 <1.5MB" | 把"panic 转动作失败"限定为服务端 native 行为；wasm 侧改为"由 L1–L3 保证不 panic，panic 即整局重载"，并写进 S10 的例外清单。验收：§10.4 增一组故意 panic 的 RuleSet 用例，两 | settled |
| F7-11 | round-01 | PROPOSE FIX | L629 原文；L501 "5 分钟窗口非法率 >0.1% → P1"；L508 ">0.05% → 自动回滚"；L375 "自动回退" | 超预算单独计 `action_cpu_overrun_total`，不进非法率、不参与 canary 判定；"非法"只保留引擎判定语义。验收：注入 CPU 抖动后 canary 指标与非法率均无变化，只有 overrun 计数上升。 | settled |
| F7-12 | round-01 | PROPOSE FIX | L348 "跑 1000 局 … 20～60s"；L125 "100～300 次"；L791–792 P99 <0.3ms / <0.5ms | 二选一：L3 降到 200 局并给出 P50 依据，或把预算改为"1000 局 ≤ 4 分钟、并行 N 核"并写明 N。验收：M0 基准机上一次 L3 全流程实测耗时落在声明区间内（附 p50 数字）。 | settled |
| F7-13 | round-01 | PROPOSE FIX | L275 "同一版本不可原地修改，改就发新版"；L368 "覆盖同一草稿 … 须带 `If-Match` 版本号"；L393 "每个版本一行，不可变" | 拆成 draftId（可覆盖）与发布 version（固化只读），status 变更走独立状态表。验收：对 canary 中的版本 PUT 返回 409，且该版本回放头里的 body 哈希与实际加载一致。 | settled |
| F7-14 | round-01 | PROPOSE FIX | L622 原文；L638 原文；L37 G3；L463 bot 房只写 round_record | 定义三档可信度：online-human（服务端权威）/ online-bot / offline-local（本地判定，仅本地存档、不上云、不计战绩），并把 L622、L638 的"全部/所有"改为"所有联机对局"。验收：一条集成用例证明 | settled |
| F7-15 | round-01 | PROPOSE FIX | L210 "段位区间（required）"；L463 "bot 房不写 player_stat、不参与段位计算"；L848 U4；L122 首年 DAU <1 万 | 定义初始段位与定级局（如前 10 局全段位放宽），并写明内测期匹配默认"延迟优先、段位放宽"。验收：用 §3.2 的 1 万 DAU / 1000 房间做一次离线匹配仿真，给出"4 真人成房率"数字。 | settled |
| F7-16 | round-01 | PROPOSE FIX | L215 原文；L239 原文；L420 重连带 `matchId`；L446 日志写 Redis Stream | 首版明确单实例 + 粘性路由（网关按 `matchId` 哈希），把"双实例热备"推到房间数超单机上限之后，并写明重连只在宿主实例处理。验收：部署文档只有一种运行形态；若保留双实例，重连用例在"网关随机打散到两实例"的注入下仍成功。 | settled |
| F7-17 | round-01 | PROPOSE FIX | L162 原文；L170 原文；L231 "schema 增量同步的优势用不上" | 把 L162 的否决理由换到可验证的点上（"字段选择发生在服务端代码里，无法由引擎强制 `view(seat)` 是唯一出口"），同步改 §4.7。验收：§4.1 / §4.2 / §4.7 对 Colyseus 能力描述三处一致，且否决理 | settled |
| F7-18 | round-01 | PROPOSE FIX | L135 原文；L632 "`view.project` 是唯一出口，引擎不提供全量视图 API"；L605 玩家侧只能按 seat 读 view | 改为"全量 state 只在 `crates/engine` 内部可见，对外只有 `view(seat)` 与 `legal_actions(seat)`，服务端其余模块只能经引擎 API 访问"。验收：`cargo doc` 导出的公开  | settled |
| F7-19 | round-01 | PROPOSE FIX | L77 "不做 BI 报表、客服工单、财务对账"；L461 "每日跑一次三方比对 … 即告警并冻结当日结算修正" | 二选一并写清归属：若保留，降级为"每日 1 次自动比对、只告警不冻结"，并在 §2.2 注明"仅结算完整性对账，不含资金对账"。验收：§2.2 与 §6.6 措辞互不否定，且 §6.6 中不存在需要人工解冻的动作。 | settled |
| F7-20 | round-01 | PROPOSE FIX | L77 六件事清单；L586–587 两张 ✓；L647 必审动作含"人工改分" | 首版删去客服角色与这两行，或把"账号处置（踢人/封号）"显式写进 §2.2 六件事。验收：§8.1 每个 ✓ 都能在 §2.2 找到对应条目，反之亦然。 | settled |
| F7-21 | round-01 | PROPOSE FIX | L533 "没有值班团队"；L536 P0 "立即处理"；L700–702 三阶段观察窗口；L711 "5 分钟内决定"；L591 TOTP | 定义发布窗口（如工作日 10:00–18:00，canary 与 ramp 合并为一次 60 分钟观察），并把 P0 自动动作扩到"自动回滚 + 自动冻结建房"。验收：单人按 §9.4 走完一次完整发布人工耗时 ≤90 分钟；夜间无人工介入 | settled |
| F7-22 | round-01 | ESCALATE | L63 apps/server 含观战；L201 "观战扇出，约 3～4 周"；L124 "观战另计，M3 起 ≤20"；L482 观战流最终一致 | 把观战移入 backlog 并列入 §2.2"不做"，房间层估算去掉观战扇出（改为 2～3 周）。验收：§2.1 / §2.4 不再出现观战；房间层估算与 §12.2 基线的差额能逐项对上。 | settled |
| F7-23 | round-01 | PROPOSE FIX | L529 "采样率 100%"；L570 回放包 90 天；L690 "每个 engine+interpreter 版本组合都要保留可直接运行的容器镜像"；L122 DAU <1 万 | 镜像与保留期解耦：回放包 30 天、镜像只保最近 5 个组合；追踪改"异常局全采 + 正常局 10%"，用 `statehash_mismatch` 触发全采。验收：异常局仍满足 §7.1 的"30 秒定位"，而正常局不占全采预算（用采样率 | settled |
| F7-24 | round-01 | PROPOSE FIX | L347–349 四级耗时预算；L698–703 六阶段；L591 TOTP；L597 "IP 白名单或 VPN"；L77 "简单的运营后台界面" | 首版收敛为两级阻断（L1/L2 + L4 黄金用例，L3 降为每晚定时任务）+ 两阶段（canary 30 分钟 → full），保留 TOTP。验收：一次完整发布人工操作步数 ≤4，且 §10.2"配置发布炸房"演练仍被拦下。 | settled |
| F7-25 | round-01 | PROPOSE FIX | L28 C5 原文；L96 M0–M1 gate "不含联机"；L463 bot 房只写 round_record；L37 G3 完全离线 | 把 C5 的生效点显式改到 M2 末，并定义离线局补传规则（联网后按 `matchId` 幂等补写 `round_record`，`matchType=bot`、`source=offline`）。验收：M2 验收用例"离线打一局 → 联网 | settled |
| F7-26 | round-01 | PROPOSE FIX | L370 `channel: canary/full, rollout: 1..100`；L375 "canary 只对新建房间的 N% 生效"；L698–703 六阶段；L711 按阶段分决策人 | 统一为 `stage` 枚举（六值）+ `percent` 数值，回滚决策人按 `stage` 查表。验收：后台一次发布能依次产生六条带阶段的 API 调用与审计记录，且 ramp-5 的 `percent` 恰为 5。 | settled |
| F7-27 | round-01 | PROPOSE FIX | L61 "proto 定义与 Rust 类型生成，服务端与 wasm 客户端共用"（阶段 M0）；§5 八节标题与内容均为 RuleSet/后台/存储；L158–162 传输层只说不选型 | 在 §5 增设"牌桌协议契约"小节（消息类型表、快照/增量 schema、错误码、seq 与幂等规则各一行，并回引 §6.2–6.5），§6 只保留失败面叙事不重复定义。验收：`crates/protocol` 里每个 proto mess | settled |
| F7-28 | round-01 | PROPOSE FIX | L261 "这条要在 §5 的契约里落成类型约束"；L664–670 五条版本线；L357–359 三个版本项 | 把 §4.10 前移为"引擎形态"独立小节置于 §5.1 之前，§4.4 只保留与 RuleSet 无关的"同进程"理由；§9.1 以 §5.5 三项为准，另两条单列并注明"不进回放头"。验收：全文任一节的依据都不指向其后出现的章节；版本项 | settled |
| F7-29 | round-01 | PROPOSE FIX | L242 "选型决策记录（汇总进 §12）"；L246 §4.9 代价；L872 D4 代价 | 保留 §12.1 为唯一权威表，§4.9 改为指向它的索引行（只留决策名与 §12.1 编号）。验收：全文只有一处出现"代价"数值，且 D4 的代价与房间层估算一致。 | settled |
| F7-30 | round-01 | PROPOSE FIX | L178 记法原文；L182–189 各格取值无附加说明 | 每维度给一句判据（如"○ = 不写新代码即可满足首版需求；△ = 需新增 ≤1 个模块；× = 需重写玩法逻辑"）。验收：任选三个格子，第三个人按判据能得出相同符号。 | settled |
| F7-31 | round-01 | PROPOSE FIX | L427 原文；L783 "比对 `legal_actions` 的排序结果（排序也必须一致）" | 定义为"按 `rankOrder` 与 `compare.ladder` 的全序取唯一最小元素，无解时取 `legal_actions` 稳定排序的第一项"，并指定由 `crates/ai` L0 执行。验收：托管用例在固定种子下双端选出同 | settled |
| F7-32 | round-01 | PROPOSE FIX | L629 "（如一次最多生成 4096 个候选牌型）"；L794 "目标 <1.5MB；超 2MB 需说明"；L765 原文 | 4096 定为常量并给出超限行为（返回 `RS_QUOTA_EXCEEDED`）；包体门禁取单一阈值（>2MB 阻断，1.5MB 仅作目标不入 CI）；AI 回归改为"下降 >5% 阻断，0–5% 需附对照表"。验收：三条都能被 CI 直接 | settled |
| F7-33 | round-01 | PROPOSE FIX | L754 原文；§11.1 行数与 §10.2 的 9 行对照（缺 7 条） | 二选一：把表头改为"可测风险"，或为 R1/R13 各补一个可执行用例（M0 第 4 周把"斗地主 RuleSet 端到端跑通"写成 CI job）。验收：§10.2 的每一行都能映射到 R 编号，或表头不再声称全覆盖。 | settled |
| F7-34 | round-01 | PROPOSE FIX | 上述各行原文 | 成功判据改用 `S-` 前缀、候选方案改用 `CAND-` 前缀，并在文首给一张 ≤20 行的依据索引（每项一句原文 + 首次引用节号）。验收：全文任取一个引用标记，都能在索引里一步定位到原文或节号。 | settled |
| F7-35 | round-01 | PROPOSE FIX | L557、L561、L691 原文 | 文件名只保留 `manifest.json` / `client_summary.json`，另设"包内路径"列。验收：§7.7 表内文件名列不含中文括号。 | settled |
| F7-36 | round-01 | PROPOSE FIX | L252–261 表结构；L263 孤立行 | 删除该行，或并入 §4.5"规则配置与上线"行（该行已覆盖同一断言）。验收：§4.10 内不出现无表头的表格行。 | settled |
| F7-37 | round-01 | PROPOSE FIX | L884 "D16"、L885 "D18"，全文无 D17 | 补齐 D17 或把 D18 改为 D17。验收：D 编号连续无缺口，且 §4.9 引用的编号都能找到。 | settled |
| F7-38 | round-01 | PROPOSE FIX | L111 原文；license.md "2026-11-23：建档，规则确立，素材条目待 M1 填充" | 把计数范围写清（"`crates/`、`apps/`、`.git` 均为空"）或注明查证时点。验收：§3.1 的陈述与 §11.1 引用的 license.md 存在性不矛盾。 | settled |
| F7-39 | round-01 | PROPOSE FIX | L699 "L3/L4 通过"；L379–387 七条码；L349 "失败表现：规则改动破坏了旧局" | 补 `RS_GOLDEN_REGRESSION_FAILED`（附首个分歧 seq 与 matchId），并在 validate 出参 `findings[]` 固定 `code` 字段。验收：L1–L4 各自失败时都映射到 §5.7 中的 | settled |
| F7-40 | round-01 | PROPOSE FIX | L56–70 表内无 tools；L563 原文；L691 依赖离线重放器 | 在 §2.1 增列 `tools/replay-viewer`（内容：读 manifest + actions 重放并逐步比对哈希；阶段 M1）。验收：§2.1 的模块清单覆盖全文出现的所有路径前缀（crates / apps / tool | settled |
| F7-41 | round-01 | PROPOSE FIX | L188 列名；L197 "账号 + 短信验证约 1 周，匹配约 1 周，排行与战绩约 1 周，加起来 4～6 周"；L893–894 基线两次上调 | 维度改名为"团队既有栈内的可维护性"，并把 4～6 周改为逐项估算（含测试与联调）。验收：列出的各项之和等于给出的总区间，且与 §12.2 的两次上调能对上。 | settled |
| F8-01 | round-01 | PROPOSE FIX | §2.1 `shell-mobile` 阶段列写"押后（U5）"；U5 原文"商店端与移动壳押后"；§10.7 表头含 Android、iOS 两列 | 把 G1 改为"v1 四端（Win/macOS/Linux/Web）可完整打完一场"；六端改为架构约束并写明 v2 启动条件；§10.7 拆成"v1 四端必跑"与"v2 移动端待启用"两张表，使每次发布的必跑项等于当前真有的端 | settled |
| F8-02 | round-01 | PROPOSE FIX | 四节原文数字并列；§3.3 约束 5 仍把 18 周写成"实现阶段不能突破的硬约束" | 只保留一条基线并给出复算路径（哪几块、各几周、相加得几周）；其余各处改为引用该条；§4.3 的 18 周列标为"变更前口径，已作废"或删列 | settled |
| F8-03 | round-01 | PROPOSE FIX | 16 与 20～24 两个数字之差；§4.4 原文算术；§2.1 `apps/server` 阶段列 M2–M3 与 §2.4 M3 行（战绩在 M3） | 二选一并全文统一：①联机内测推到 24～28 周；②M2 收窄为"房间 + 断线恢复 + 桌面壳"，账号与匹配后移与 M3 并行。同时把 §4.4 的 4～6 周改为按项相加的实数，并明确排行/战绩归属阶段 | settled |
| F8-04 | round-01 | PROPOSE FIX | §2.2 原文"麻将：v1 完全不碰（含最小对局）"；U2"v1 完全不碰麻将"；§2.4 M4 行原文"斗地主、麻将的最小可玩" | M4 允许项改为"斗地主完整可玩"，删去麻将；如需保留字样，改为"麻将：不做，v2 立项另行评估" | settled |
| F8-05 | round-01 | PROPOSE FIX | §1.2 C1/C4 行原文；U5 的自我修订说明；§2.4"依据：C4 确认 2 人 18 周" | C1、C4 加"已修订"标记并指向 U5 与 §12.2 第四次变更；把"2 人 × 周数"单列为一条前提落进同一张表（如 C10），不再借用 C4 | settled |
| F8-06 | round-01 | PROPOSE FIX | §3.4 与 §12.2 原文并列；U5"移动壳押后"；§2.1 `shell-mobile` 押后 | 备案位置二选一并落成一个日历日期（选 M0 前置则写明"gate 起点 = 备案完成日 + 16 周"，或"先以海外/本地环境跑 M0，备案与 M2 并行"）；Apple/Google 账号移入"移动壳启动条件"清单，不再列为 M2 依赖 | settled |
| F8-07 | round-01 | PROPOSE FIX | license.md 第 13–15 行、第 19–21 行两表均为"（待补）"；第 3 行"M1 前必须全表可查"；§3.4 行"阻塞 M1 UI（A3）" | 开工后第 1 周内让台账出现 ≥6 条实际条目（牌面、音效、字体各 ≥1），每条带原始下载地址与授权页快照日期；验收标准 = 全表不再出现"（待补）"，且授权类型列只有 CC0/可商用。（是否真可商用需逐条读授权原文，本轮无法确认） | settled |
| F8-08 | round-01 | PROPOSE FIX | §2.1 各行与上述四处量化项对照，五块无对应数字 | 给这五块各一个"周区间 + 交付物"，使"各块周区间相加 = 基线"在文档内成立；相加后超出基线的部分直接列为缩范围候选，与 R2 的三档顺序对齐 | settled |
| F8-09 | round-01 | PROPOSE FIX | §1.2 表仅 6 行；§1.4 原文"沿用概念简报 S1–S9，本条只补 S10、S11"；§4.10 第 263 行引用 S12 | 在 §1 补三张自足的表（前提 C1–C9、假设 A1–A17、判据 S1–S12 各一行实际内容），或删除未定义的编号引用；验收标准 = 全文任一编号都能在同一文档内找到定义行 | settled |
| F8-10 | round-01 | PROPOSE FIX | §5.5"房间在创建时锁定 RuleSet 版本"以服务端房间为前提；§6.6 分流维度只有 `bot` / `human`；C5"战绩与存档云端、跨端一致" | 在 M1 契约写明三件事：离线包内置 RuleSet 及其版本号写入回放头；版本落后策略（禁止开局或强制用内置版本）；离线局按 `matchType=bot` 处理、不写 `player_stat`。gate 判据改为"离线局与同版本线上局 | settled |
| F8-11 | round-01 | PROPOSE FIX | §4.5 行原文；§6.2 宽限期 90 秒；§6.5 快照频率"每 30 秒 + 每阶段结束" | 写明单写者机制（matchId 级 Redis 锁 + lease，超时判定持有者失效）与接手判据（重放到 lastSeq 后 `stateHash` 对齐才允许继续服务，否则按 §6.5 判流局并落补偿记录），并给出切主的最长时间预算 | settled |
| F8-12 | round-01 | PROPOSE FIX | G4 原文；U2"v1 完全不碰麻将"；R13 行 | G4 拆为 G4a（斗地主，M0 第 4 周 gate 验收）与 G4b（麻将，v2 前置），G4b 验收物写成"纸面推演产出的原语缺口表"，让"未验证"在目标层可见 | settled |
| F8-13 | round-01 | PROPOSE FIX | 规则配置由引擎导出 JSON Schema，后台自动生成表单 | 避免每加一款玩法就改一次后台 UI | settled |
| F9-01 | round-01 | PROPOSE FIX | "进贡""抗贡""双下升级""过 A 失败回退"仅出现在 §10.3 用例名与 §11.1 R1 的风险描述（L773、L827、L758），§5 契约章无对应定义；`lifecycle` 只有 `[deal, tribute, play, settle]` 四个名字（L284、 | 在 §5 增"掼蛋规则规格"一节，按四个 phase 逐条列出可判定规则（进贡条件与还贡目标、抗贡触发、双下／单下升级数、过 A 与回退、接风），每条注明由哪条原语组合实现或标"需新增原语" | settled |
| F9-02 | round-01 | PROPOSE FIX | 全文 `guandan-level-table-v1` 只在 L310 出现一次，无表内容；§6.5 快照字段为 `{seed, rulesetVersion, seats, zoneDigest, lastSeq}`，无 level；§5.1 只写"允许占位符 @level（当 | 给出该表的逐行内容（名次组合 → 升级数 → 下局 level），并明确 level 的存放位置（房间状态字段名与快照字段名）与写入时机（结算时还是下局开局时） | settled |
| F9-03 | round-01 | PROPOSE FIX | L302–304 三条 pattern 的 primitiveId 与 L305 ladder 的标识符集合无交集；§5.3"ID 引用在解析期构建索引，缺失即 `RS_REF_MISSING`"（L340）；§5.2 十类原语里没有"炸弹／同花顺／王炸"的独立牌型原语；L283 | 把 ladder 每一项改为显式引用 `patterns[].primitiveId`（如 `bomb-4` 定义为 `{primitiveId: pattern.same-rank, params: {count: 4}}` 后用其 id | settled |
| F9-04 | round-01 | PROPOSE FIX | 全文 20 余处引用 `stateHash`，无一处给字段清单或计算方式；§7.3 只给示例值 `9c1e…`；§10.4 只写"逐步比对 stateHash、legal_actions 的排序结果"（L783），排序规则本身也未定义 | 增一节定义 `stateHash`：纳入字段清单（逐项列明纳入／排除）、规范化序列化（字段顺序、整数宽度、字符串编码）、哈希算法与输出长度、是否含 `rulesetVersion`，并给"同状态同哈希／不同状态不同哈希"两条最小用例；同时定 | settled |
| F9-05 | round-01 | PROPOSE FIX | §5.6 七行接口前缀均为 `/admin/`；`matchId`／`seq`／`actionId`／`lastSeq`／`fromSeq`／`clientVersion` 均无字段类型与所属消息；`minClientVersion` 只在 L720、L766 出现，未进任何出参 | 补两张表：①协议消息清单（消息名、方向、字段名／类型／必填、对应 §6.2 与 §6.4 语义）；②玩家侧 HTTP／WS 接口表（入参、出参、错误码、幂等）；并把 `view.hide` 与 `view.project` 的可见字段写成枚 | settled |
| F9-06 | round-01 | PROPOSE FIX | `player_profile`／`player_stat`（L209、L457、L461、L727）、`round_record`（L457、L461、L548、L572、L735）、补偿券（L450）、订单表（L73）、`external_identity`（L733）均无表 | 补业务表清单，逐张给字段名／类型／主键／唯一索引／外键（至少 `player_profile`、`player_stat`、`round_record`、补偿券、订单表、`external_identity`），并标出对账任务读取的列 | settled |
| F9-07 | round-01 | PROPOSE FIX | §1.2 表只到 C6 且注明"C1–C6 已由用户确认"（L20）；§1.4 只新增 S10、S11；全文无 `A1：…` 形式的假设条目；`S12` 只在 L263 与 D9 行（L877）出现；`C7／C8`（L212、L248、L874）、`C9`（L875）无定义 | 在 §1 补两张表：假设登记表（A 编号 → 断言 → 依据或由谁确认）与简报结论表（S1–S9、S12、C7–C9 各一行原文判定），使 §1.3、§4、§12 的依据列可在本文档内点开 | settled |
| F9-08 | round-01 | PROPOSE FIX | §8.6"单动作 CPU 预算 1ms，超预算即判该动作非法并记录"（L629）、"panic 转为该动作失败并计入 action_illegal_total"（L630）；§3.3 约束 2 要求引擎内不出现时间与随机源（L134）；wasm 与 native 执行速度必然不同 | 把预算降级为"测量＋告警"（超预算只记指标不判非法），合法性仅由规则与状态决定；并定义 panic 边界的事务语义（动作内变更先在状态副本上执行，成功才提交），保证"该动作失败"不留半应用状态 | settled |
| F9-09 | round-01 | PROPOSE FIX | S11 列出四个配置名（L47）；§5.1 字段为 `rulesetId`／`version`／`interpreter`／`seats`／`deck`／`zones`／`rankOrder`／`wildcard`／`patterns`／`compare`／`lifecycle` | 逐个写出映射（如 `bombOrder` → `compare.ladder` 的排序约定、`wildcardInStraightFlush` → 某 pattern 的 `params` 开关）；对无处安放的 `passLevel`／`a | settled |
| F9-10 | round-01 | PROPOSE FIX | §2.4 表只有阶段名与允许进入的东西，无周数（L94–99）；§2.4 依据行写"C4 确认 2 人 18 周"（L102），R2 与 §12.2 写 34～38 周，D6 写"工期 +16 周"（L874）；§3.4、§11.3 均无里程碑周数参照 | 给 M0–M4 每段一个周区间与日历日期（含 16 周 gate、联机内测 20～24 周、34～38 周总工期的落点），并给 §3.4／§11.3 每个前置依赖标"须在 Wxx 前完成" | settled |
| F9-11 | round-01 | PROPOSE FIX | R1 验证点"M0 第 4 周 gate：斗地主能否只靠 RuleSet 跑通完整一局"（L827）；R4"语法发布前用掼蛋＋斗地主＋麻将（最小）做表达力矩阵"（L830）；§2.4 M0–M1 行为"引擎契约、掼蛋规则、AI L0/L1…"（L96）；§2.1 斗地主 M3–M | 二选一并写进 §2.4：①M0 验证对象改为"掼蛋最小闭环＋一条掼蛋外的表达力探针（纸面 RuleSet）"；②把斗地主最小 RuleSet 提前进 M0 允许项。R4 的矩阵在 U2 下改为"掼蛋＋斗地主（代码）＋麻将（纸面推演）" | settled |
| F9-12 | round-01 | PROPOSE FIX | §9.4 canary"覆盖 新建房间的 1%／观察窗口 30 分钟"（L700）；§5.6"canary 只对新建房间的 N% 生效"（L375）未设最小样本量；§3.2"同时房间数 1000"标注为压测基线而非内测实测（L123） | 给 canary 通过条件加样本量下限（如"≥200 局或 ≥1000 动作；未达下限只允许人工判定续推"），并把"零事件"与"率达标"分成两条判据 | settled |
| F9-13 | round-01 | PROPOSE FIX | §5.8 `status(draft/validated/canary/active/retired)`；§9.4 六行阶段含 `ramp-5`／`ramp-25`／`full`；§5.6 publish 入参 `{channel: canary／full, rollout: 1 | 用一张状态机表统一：状态名 × 进入条件 × rollout 取值 × 允许的 channel × 审计事件名，并让 §5.6 的 channel 枚举与之一致（如 `channel: ruleset, rollout: 5` 表达 ram | settled |
| F9-14 | round-01 | PROPOSE FIX | L373 `[{ts, actor, action, target, diff}]`；L396 `ts, actor, action, target, before, after`；L646"字段：ts / actor / action / target / before / a | 以表结构为全集、接口出参为显式子集，并写明 `diff` 与 `before/after` 的生成关系；`ip`／`session_id` 明确是表字段还是查询时关联 | settled |
| F9-15 | round-01 | PROPOSE FIX | §8.1 表：管理员 × 编辑 ✓、管理员 × 发布／回滚 ✓、管理后台账号仅管理员 ✓（L583、L584、L589）；正文"关键分离：编辑 与 发布 是两个权限…用发布二次确认替代"（L591） | 增一条约束：授予发布权时校验该 actor 当前不具编辑权，或规定发布人必须是本次未编辑该 RuleSet 的另一账号；把校验点写进 §5.6 publish 的入参与失败码 | settled |
| F9-16 | round-01 | PROPOSE FIX | L463"按 matchType 分流…bot 房只写 round_record…human 房才是正式战绩"，全文无 `matchType` 定义处（仅 L463、L848、L895 三处提及）；L210"不足 4 人用 bot 补位并在 UI 标注" | 定义 `matchType` 枚举（含混合房第三值）与判定规则（按房内真人座位数或创建方式），并写明"含 bot 座位即不计段位与正式战绩"或"仅 4 座位全真人" | settled |
| F9-17 | round-01 | PROPOSE FIX | L306 `lifecycle: [deal, tribute, play, settle]`；§5.2 类别为发牌／牌型／比较／行动／轮转／窗口／计分／视图／随机／断言，无 tribute 相关原语；L827 已自认"掼蛋的进贡链这类结构写不出来" | 二选一并写清边界：①在 §5.2 增 `tribute.*` 原语（条件判定、归还目标、牌张转移、抗贡判定）；②在 §5.1 写明该阶段由引擎内置、不由 RuleSet 表达 | settled |
| F9-18 | round-01 | PROPOSE FIX | L437"返回 STALE_SEQ"未进 §5.7；L546 要求"看 legal_check 的拒绝原因"但拒绝原因枚举不存在；L600 限流无对应错误；§8.5 长期 refresh/token 过期无错误路径 | 补一张运行时错误码表（码／HTTP 或 WS 状态／触发条件／客户端处置），至少含非法动作拒绝原因枚举（每类规则违规一码）、`STALE_SEQ`、鉴权与限流、token 过期 | settled |
| F9-19 | round-01 | PROPOSE FIX | L211"同样七态，钩子化；drop 不销毁房间，进 90 秒宽限期"是全文唯一描述；§10.1 集成行"房间七态生命周期、断线重连、托管、结算落库"只有测什么（L748） | 给一张七态转移表（当前态／事件／下一态／副作用／超时动作），并为每条转移写集成断言（如"drop 后 90s 无 reconnect 必须进入 dispose 且快照落盘成功"） | settled |
| F9-20 | round-01 | PROPOSE FIX | §6.2 只给心跳 15s／20s（L419）；§6.3 三行均无秒数（L427–429）；§10.5 四项基准无 AI 决策项 | 给出单步倒计时秒数（区分首步／常规步／托管步）与"满 3 局"的口径（是否含结算局），并给 AI 决策 P99 预算与"超预算即代打最小合法牌"的降级规则，写进 §10.5 | settled |
| F9-21 | round-01 | PROPOSE FIX | L62"与玩法无关的搜索/评估原语 + 掼蛋 L0/L1 策略"；L289 `ai ／ {features[], hint} ／ 给 AI 的特征与提示开关`；U4"分三档（简单/普通/困难）"未与 L0/L1 对应 | 定义 L0／L1 行为边界（如"L0 只做最小合法出牌＋不压搭档；L1 加炸弹保留与记牌启发"），把三档映射到具体策略开关，并给每档一条可判定的胜率区间 | settled |
| F9-22 | round-01 | PROPOSE FIX | §2.3"牌桌的交互稿与动效参数（属于视图层规格，另行成文）"（L90）；§2.1 客户端交付 5 个界面（L65）；§10.7 只有 7 个检查项 | 写明"客户端交互规格由哪份文件承载、何时成文、由谁验收"，或在本设计内给出各界面最小可验收项（页面清单、状态清单、每页必存在的控件与响应、错误态展示） | settled |
| F9-23 | round-01 | PROPOSE FIX | L69 是全文对该项的唯一描述；§5 契约章无相关接口；§2.4 M3 允许项只写"合规适配层占位"（L98） | 给出适配层接口（入参／出参／错误码／超时）、开关的配置位置与默认值、"未启用时的降级行为"，三条都要能作为 M3 验收项 | settled |
| F9-24 | round-01 | PROPOSE FIX | L348"20～60s"、L349"按用例数线性"；L369 同步入参 `{levels}`、出参 `{findings[], stats}` | 改为异步任务契约（创建返回 `jobId`，查询 `GET .../validate/{jobId}` 返回 status＋findings），或明确该接口只跑 L1／L2、L3／L4 由 publish 前置任务执行 | settled |
| F9-25 | round-01 | PROPOSE FIX | L148"域名与备案 ／ 国内服务器需备案；海外服务器可先行 ／ M2 部署"；L896"域名与 ICP 备案重新列为 M0 前置项"；L854–860 五行无 ICP | 删去或标注"海外分支在 U6 后不适用"，补 ICP 备案的前置时长与责任方，并在 §2.4 增"M0 前置项"一列把域名／备案／素材台账列进去 | settled |
| F9-26 | round-01 | PROPOSE FIX | L146 阻塞列"M2 打包与 TestFlight"；L835"CI 在 M2 第一周就接签名与打包"与验证点"M2 结束时三端产物仍装不上"；L66"Capacitor 6（Android/iOS）押后" | 把该项改为"macOS 公证与桌面分发所需"，阻塞里程碑改为 M2 桌面壳并删去 TestFlight；R9 的触发信号改为"macOS 公证产物装不上" | settled |
| F9-27 | round-01 | PROPOSE FIX | L188 列头"18 周可落地"；§12.2 基线 18→32~36→34~38（L891–894）；L874"工期 +16 周"；L197"平台要自写 4～6 周" | 用 34～38 周重算该列并注明重算日期与结论是否变化；若不变，给出差值占基线比例的具体数字作为依据 | settled |
| F9-28 | round-01 | PROPOSE FIX | L197"账号 + 短信验证约 1 周，匹配约 1 周，排行与战绩约 1 周，加起来 4～6 周可交付"；L246 与 L872 代价列"平台能力需自写 4～6 周" | 更正为 3 周，或列出另外 1～3 周包含哪些未列出的项（大厅、房间托管、观战扇出），并让 §4.9／D4 的代价列与之一致 | settled |
| F9-29 | round-01 | PROPOSE FIX | L429"移出房间，座位开放给其他玩家或 bot ／ 不可逆，需重新进房"；L457"事务内写 round_record 与 player_stat"；L479"积分与段位变动 ／ 强一致 ／ 同结算事务内写" | 明确"一局内座位不允许易主"（易主改为下一局生效），或定义换人后按座位累计还是按玩家累计、以及 `round_record` 的玩家映射规则 | settled |
| F9-30 | round-01 | PROPOSE FIX | L884"卡面与音效只用 CC0 素材"；L836"只用 CC0；有署名要求的一律换掉"；L147"CC0/可商用许可原文归档"；license.md L7"只收 CC0 或明确允许商用且无需署名的素材" | 三者取一：把台账规则收紧为"仅 CC0"，或承认"允许商用且无需署名"为合规范围并同步 D16、R10 的验证判据；同时修正 §3.4 表述与之对齐 | settled |
| F9-31 | round-01 | PROPOSE FIX | L35 G1 判据为 S2；L66 移动壳"押后"；L849 U5"商店端与移动壳押后"；L807 列头六列为 Windows／macOS／Linux／Android／iOS／Web | 把 G1 改为"四端（Win／macOS／Linux／Web）完整打完一场"，或拆成"v1 四端 + v2 移动两端"，并在 §1.3 标注修订依据 U5 | settled |
| F9-32 | round-01 | PROPOSE FIX | L138"Android WebView 版本碎片需在 M2 做一轮真机回归"；L807–815 表含 Android／iOS 两列共 7 项；L66 移动壳押后 | 两处都标"移动壳解押后启用"并写明触发条件，或从 v1 清单移除 Android／iOS 两列 | settled |
| F9-33 | round-01 | PROPOSE FIX | L794"wasm 包体 ／ gzip 后体积 ／ 目标 <1.5MB ／ 超 2MB 需说明" | 写成"门禁 2MB 阻断、1.5MB 为预警线（超线需 PR 说明）"或相反，并给出 CI 判定命令 | settled |
| F9-34 | round-01 | PROPOSE FIX | L701–702"同上 + action_ack_p99 无恶化 ／ 人工回滚"；L712"触发条件 ／ … 崩溃率 >0.1% …" | 给"无恶化"定义阈值（如 P99 ≤ 上线前 7 日均值 ×1.1）；崩溃率分母写为"房间进程异常退出次数 / 房间创建次数" | settled |
| F9-35 | round-01 | PROPOSE FIX | L96"可完整打完一场（16 周硬 gate，不含联机）"；L35、L37 同样措辞 | 给出 gate 检查清单（发牌→四人轮转→出完→结算落库→再来一局）与允许的中断／恢复场景，使 gate 可按清单打勾 | settled |
| F9-36 | round-01 | PROPOSE FIX | L348 无种子字段；L395 只留 `stats jsonb`；L494 要求"导出包在任意机器上可完整重放" | 规定 L3 每次运行把种子与失败局最小 action log 写入 `ruleset_validation.stats`，并给导出入口 | settled |
| F9-37 | round-01 | PROPOSE FIX | L472"新注册降级为'邀请码'通道 ／ 不放开无验证登录"；§5.8 无邀请码表 | 给出邀请码表结构与校验规则（谁生成、每人额度、有效期、单次使用），或把降级方案明确为"暂停新注册" | settled |
| F9-38 | round-01 | PROPOSE FIX | L585 `客服 ✓（仅本人工单关联局）`；L77"不做 BI 报表、客服工单、财务对账、活动运营工具" | 改为"客服无导出权，导出统一由管理员执行并按外链登记"，或删去客服该权限并同步 §8.3 | settled |
| F9-39 | round-01 | PROPOSE FIX | L367 入参 `{rulesetId, name, baseVersion?}`、幂等"按 rulesetId + baseVersion 幂等"；L368"覆盖同一草稿，非幂等（须带 If-Match 版本号）" | `baseVersion` 改为创建必填或规定缺省取"当前最大 version + 1"；为 If-Match 冲突指定错误码并写进 §5.7 | settled |
| F9-40 | round-01 | PROPOSE FIX | L242 标题"选型决策记录（汇总进 §12）"；§4.9 五行 vs §12.1 十七行 | 让 §12.1 覆盖 §4.9 全部条目（缺的两条补正式编号），并在 §4.9 注明"本节为摘要，以 §12.1 为准" | settled |
| F9-41 | round-01 | PROPOSE FIX | L358 `ruleSetVersion`；L522 `ruleset_version / interpreter_version / engine_version`；L557"matchId、seed、三个版本号"；L393 `ruleset_id` | 统一一种写法（建议 JSON 用 camelCase、DB 用 snake_case 并给映射表），并在 §7.7 manifest 表逐个写出字段名 | settled |
| F9-42 | round-01 | PROPOSE FIX | L503"`room_active` ／ Gauge ／ 骤降 30% → P1"；L448"预期 <200ms" | 写明"相对过去 15 分钟滑动中位数下降 ≥30% 且持续 5 分钟"；把"单局 300 步恢复 ≤200ms"写成故障注入测试的断言 | settled |
| F9-43 | round-01 | PROPOSE FIX | L800"`crates/engine`：分支覆盖 ≥90%"；S10 要求同一 crate 出双产物 | 注明"以 native target 统计，wasm 只在契约层比对"，并给出覆盖率报告路径与失败阈值 | settled |
| F9-44 | round-01 | PROPOSE FIX | L145"版号与备案 ／ 材料撰写与提报，6～12 个月 ／ 商店上架，不阻塞内测"；L24 C1"版号与备案进关键路径"；L849 U5"版号退出关键路径" | 两处加"（U5 后失效，仅存档）"标记，并把依赖表按"在关键路径／已退出"分两组 | settled |
| F9-45 | round-01 | PROPOSE FIX | L15、L21 均为"（待补）"；L8"登记原始下载地址与授权页快照日期" | 规定快照形态（如 `docs/assets/license/<素材ID>.txt` 存正文＋抓取时间），并在 M1 gate 加"登记行数 ≥ 素材数量且每行快照文件存在"的断言 | settled |
| F9-46 | round-01 | PROPOSE FIX | L461 原文；§5.7 无对应错误码；§8.1 无对应权限动作 | 写明冻结对象（哪张表或哪类操作被禁止）、执行人与解冻条件，并给对应错误码与审计动作名 | settled |
| F9-47 | round-01 | PROPOSE FIX | L63 `apps/server` 列为"账号、短信验证、大厅、匹配、房间托管、战绩、观战、回放查询"，无排行／段位；L463、L480 都按已有排行榜与段位口径写；U4 涉及段位 | 在 §2.1 的 `apps/server` 行补"排行榜、积分与段位"，并给它们标阶段（M3）与验收判据 | settled |
| F9-48 | round-01 | PROPOSE FIX | L80"多语言与深色主题以外的皮肤系统：不做"；L850 U6"产品只做中文" | 拆成两条："v1 不做多语言（仅中文）；不做深色主题以外的皮肤系统" | settled |
| F9-49 | round-01 | PROPOSE FIX | L262 为红线段落结束，L263 为孤立表行；`S12` 另一处仅在 D9（L877） | 把它并回 §4.10 的表，或改成一条正式编号决策 | settled |
| F9-50 | round-01 | PROPOSE FIX | L883 D16、L885 D18，全文无 D17 | 补 D17 条目或重排编号，并在 §12.2 说明被删条目及原因 | settled |
| F5-01 | round-02 | PROPOSE FIX | 13×4×2=104；§5.13"2 副 108 张：2×4 花色 × 2..A 各 2 张 + 4 张王"；示例 hand 27×4=108、discard 999，Σcapacity=1107≠104 | 牌堆总量改为可计算字段（ranks×suits×copies + `jokers.count`），守恒式改为"总牌数 = 各区**当前牌数**之和"；`capacity` 只作上界、不参与守恒，示例去掉 discard 的 999 改填 max | settled |
| F5-02 | round-02 | PROPOSE FIX | §5.1 compare 定义；示例 ladder 与 §5.10"同花顺 > 6 张炸、< 7 张炸"不一致，bomb-5/6/7 又不在 ladder 里；S11 四个名逐一对 schema | 新增单值开关（如 `compare.straightFlushAboveBombCount: 4..8`），`ladder` 改为加载期由 `bombOrder` + 该开关生成，不再手写；S11 的四个名字改成 schema 中真实存在的字段路径，`passLevel`/`antiTribute` 补成一级字段 | settled |
| F5-03 | round-02 | PROPOSE FIX | 快照字段列表 vs §5.12 第 1–9 项逐项比对；§5.13 level 段落；§6.5"重建方式"要求重放后校验 stateHash | 快照直接复用 `CanonicalState`（§5.12 第 1–9 项全字段），并写明快照内 `lastSeq` 与座位 seq／roomSeq 的对应关系 | settled |
| F5-04 | round-02 | PROPOSE FIX | §2.4 五段周次 1–6／7–16／17–24／25–32／33–38；38−6=32 | 删去"减去 6 周重叠"，或改写排期使段表与重叠并存（写明重叠的是哪两周、日历区间如何仍以 38 周收尾），并让 §12.1 D20 引用同一组数字 | settled |
| F5-05 | round-02 | PROPOSE FIX | 12.2 六次变更逐条；18+14+2=34、18+18+2=38 | 在 12.2 增设"削减记账"列，把 U5／U7／U8 移出的工作量折算周数并从基线扣除，重报当前范围基线；D20 引用重报后的数字 | settled |
| F5-06 | round-02 | PROPOSE FIX | 1000×4×0.3=1200；1200×1ms=1.2 核·秒/秒；1/5s=0.2 次/秒；§6.3 单步 30s／tick 10Hz | 明确"房间级动作率上限"的唯一定义（建议 0.2 次/秒 per room），据此重算 A16 与 S6 的单核／单实例容量，并把 tick、viewHash、序列化摊进预算；删除 §3.2 中互相打架的括号说明或改为"上限 1.2 次/秒、稳态 0.2 次/秒"两档 | settled |
| F5-07 | round-02 | PROPOSE FIX | A14 验证方式原文；§10.2 R1"（不实现）"；§10.2 R4"M3 接入时"；D6 判据原文 | 把 A14 的 gate 换成可执行的最小验证（斗地主 deal/play/settle 三段用现有原语跑通一个可运行对局，且 0 新增原语），或明确记录"纸面通过即投 16 周"的风险承担人与回退边界 | settled |
| F5-08 | round-02 | PROPOSE FIX | §7.7 五个文件清单无 ruleset body／无执行体；§9.3 三镜像与降级条款；§5.5 房间锁 version | 把 `ruleset.json`（含 `rulesetId + version + body`）打进导出包，体积可接受；并把 §7.1 判据改为"镜像窗口内可完整重放、窗口外可数据级重放"并同步 §9.3 的措辞 | settled |
| F5-09 | round-02 | PROPOSE FIX | §2.4 gate 原文；§5.8 表清单；§6.6"否，只存本地" | 新增一节客户端本地存档：至少给出存档内容（seed + 三个版本号 + CanonicalState 或动作日志）、写入时机（每阶段结束／每步）、恢复校验方式，并与 `tools/replay-viewer` 同格式 | settled |
| F5-10 | round-02 | PROPOSE FIX | §6.2"广播顺序另用 roomSeq（全局递增）"；§5.9 四处字段名均为 seq | 协议按空间拆名（`seatSeq` / `roomSeq`），`Reconnect` 分别声明两个水位，并写明增量补齐以 roomSeq 定位、恢复校验以 seatSeq 判定 | settled |
| F5-11 | round-02 | PROPOSE FIX | §2.4 两行交付物周次；§4.5"段位区间（required）…前 10 局走定级局"；§6.6 三值分流表 | 把 `player_stat` 建表与定级逻辑提前到 M2（表先建、只写定级所需字段），或明确 M2 匹配只走"无段位池"并把定级从 M2 匹配判据中摘出 | settled |
| F5-12 | round-02 | PROPOSE FIX | 四处示例原文；§5.3 newtype+索引规则；§5.14 legalFrom 取值定义；§5.13 level 位置 | 给 `view.fields` 定义统一引用语法（区 id，或显式 `state:` 前缀的路径），并把 `legalFrom: patterns` 改成具体 id 列表或 `patterns:*` 通配，同时在 L2 里为该通配写出判定 | settled |
| F5-13 | round-02 | PROPOSE FIX | §5.7 全表逐行比对；§5.9"返回 CLIENT_TOO_OLD"；§8.6"记 RS_INTERNAL_PANIC" | 把两个码补进 §5.7 并给出处置（拒绝进房并提示升级／该动作失败可重试且不入非法率），同时全表校对 §5.9 与 §8.6 的其它提及 | settled |
| F5-14 | round-02 | PROPOSE FIX | 三处原文；§8.1"原先'客服仅本人工单关联局'的条件随工单系统一起删除"；§2.2"人工反作弊审核流：不做" | 删掉 §8.3 的"工单关联的客服"，统一为矩阵表述，并补一句只读角色能否查看脱敏后回放 | settled |
| F5-15 | round-02 | PROPOSE FIX | S1 原文；§8.6"并把这条写进 S1 的例外清单：panic 输入不要求两端同哈希"；§1.4 第 56 行 | 把例外写回 S1 本身：拆成 S1a（正常输入逐局同哈希、CI 100%）与 S1b（panic 输入只要求两端都不产生哈希、且计入 `RS_INTERNAL_PANIC` 计数），并定义 panic 输入的构造方式 | settled |
| F5-16 | round-02 | PROPOSE FIX | G6／S12／C7 三处原文；§4.5"族内模板"只出现在 R1 的降级方案里，不是成功路径 | 给 G6 补族限定（"族内"）或在 S12 增补第二条跨族判据；并把"族"的定义写进 §1.6 术语，使 G6/S12/C7 用同一口径 | settled |
| F5-17 | round-02 | PROPOSE FIX | 三处原文逐项比对；§7.2 第 4 项定义；§9.5 触发条件含 `process_crash_total` | §7.5 P0 行补上"进程崩溃且伴随房间丢失"，或把 §7.2 该项降为 P1 并把 §7.1 的"4 个"改为 3 | settled |
| F5-18 | round-02 | PROPOSE FIX | §6.6 第 4 步原文；§7.2 该指标行；§7.5"只有两项自动动作" | 补写 10 次后的终态（如判该局流局 + 补偿记录 + 房间进入可开新局的终态），并给出对应告警等级 | settled |
| F5-19 | round-02 | PROPOSE FIX | 两处原文；§5.6 枚举统一声明 | 回滚一律落 `rolled_back`，`retired` 只用于主动下线；若确要合并，则在审计里用 `action` 区分原因，并从状态机删去其中一个值 | settled |
| F6-01 | round-02 | PROPOSE FIX | 13×4×2=104；示例 `hand capacity: 27`，四座位合计 108；§5.13 明写「2 副 108 张：2×4 花色 × 2..A 各 2 张 + 4 张王」；§5.12 用 `capacity(i16，-1 表无穷)`，示例却用 999 | 给 `deck` 增加王的显式声明（如 `jokers:{copies:2, ranks:[little-joker,big-joker]}`），并把不变量改为含王的基数；示例把 discard 容量改为 -1，按新公式重算使其与 108 相等 | settled |
| F6-02 | round-02 | PROPOSE FIX | §5.12 表第 1 行「谁算：服务端、CI 的 native/wasm 双跑 … 永不发给客户端」；§5.9 约定段「stateHash 只在 RoomSnapshot 与结算时下发」；§5.12 `viewHash` 行「客户端收到 RoomSnapshot/结算后算」 | 协议只下发 `viewHash(seat)`：§5.9 的 RoomSnapshot 与结算字段改为 viewHash；§7.6「客户端上报的哈希」明确为 viewHash，stateHash 仅服务端与 CI 使用 | settled |
| F6-03 | round-02 | PROPOSE FIX | §2.4 表五段周次；6+10+8+8+6=38；38−6=32；同段又写「计划口径取 34～38 周」 | 二选一：删去「减去 6 周重叠」，声明 38 由五段连续相加得出；或把 M0/M1 区间改成真实重叠的周次，并给出「38 − 重叠 = 承诺值」的可核算式 | settled |
| F6-04 | round-02 | PROPOSE FIX | §1.4 S8 原文；S11 原文；§5.1 字段表仅有 `compare.bombOrder`、`compare.ladder`、`wildcard.inStraightFlush`、`tribute.resist`；§5.10「同花顺位置」标 `?` | 把 S8、S11 的四个对象统一写成契约字段路径（如 `compare.ladder`、`compare.bombOrder`、`wildcard.inStraightFlush`、`tribute.resist`），并明确「同花顺与炸弹的序」是否属于这四条 | settled |
| F6-05 | round-02 | PROPOSE FIX | §1.2「按 F5-08 放宽：有署名要求但允许商用的（如 OFL 字体）可收，但必须随分发保留许可文本」；§11.1 R10 同义；license.md 第 6–9 行「有署名要求的一律不收录」 | 二选一并在两处同时改：要么 license.md 增加「允许商用 + 可署名」分类与署名清单，要么 design_draft 收回放宽、回到只收 CC0；两者都要给出「R10 全表可查」的同一套判据 | settled |
| F6-06 | round-02 | PROPOSE FIX | §8.6 原文「wasm 侧没有 unwind（panic=abort）……把这条写进 S1 的例外清单：panic 输入不要求两端同哈希」；§1.4 S1 全文无例外条款 | 在 S1 文本内写入例外：panic 输入固定为 N 条种子单独标注「预期 abort」，不计入「逐局一致」的分子，并写明识别方式与统计口径 | settled |
| F6-07 | round-02 | PROPOSE FIX | §5.12 字段 2–9 均纳入哈希；§6.5 快照定义「快照必须能直接作为重建起点，不能只有摘要」；§6.5 未说明 seed 与 `rng.counter` 的对应关系 | 把快照结构直接定义为 `CanonicalState` 的序列化（与 §5.12 的 9 组字段一一对应），或逐项补齐缺失字段并写明 `rng.counter` 在恢复时如何取回 | settled |
| F6-08 | round-02 | PROPOSE FIX | §5.13「level 的存放位置：房间状态字段 level（u8，取值 2..A），不在手牌区、不在 player_stat」；同节 settle 表「1+2（双下）…队友两人各自升级，取本局 level 的下一档往上 3」；§5.1 示例 `view: { fields: [seat.hand, table.discard, seat.level, table.lastPlay] }` | 明确 level 是「本局级牌（上局胜方）」还是「每队各一个」；若两队独立，state 需 `levels[team]`，并同步 §5.12 字段 2、§5.9 `levelAfter`、§5.10 级牌与逢人配的求值来源 | settled |
| F6-09 | round-02 | PROPOSE FIX | §5.10「首局打 2，级牌牌力高于 A、低于小王」；§5.1 rankOrder 示例；§3.3 约束 2 | 写明「级牌以 `@level` 取代同点数基础位」：表中出现同点数基础 rank 时该基础位删除、只保留 `@level`，并补一条 level=2 的黄金用例覆盖比较与排序 | settled |
| F6-10 | round-02 | PROPOSE FIX | §6.2 原文；§5.9 表 `Heartbeat` 行「15 秒一次，3 次丢失判掉线」；§7.2 `reconnect_success_rate <95% → P1` 未指明以哪条判离线 | 只保留一种方向（建议服务端 ping + 客户端 pong），把 §5.9 的 `Heartbeat` 改为 `Pong(clientSeq)`，并把判离线阈值统一为单一数值 | settled |
| F6-11 | round-02 | PROPOSE FIX | §5.9 表两处均无字段说明；§5.12 `legal_actions` 排序依赖 cards 序列；§7.7 要求 `actions.jsonl` 的 `payload` 与 §6.5 `ActionRecord` 同构 | 给出 payload 的变体定义（如 `play{cards[], patternId?}` / `pass{}`）与 events 的枚举与字段；或指定仓库内 proto 文件并声明该文件属于 M0 交付物 | settled |
| F6-12 | round-02 | PROPOSE FIX | §5.12 排序键四元组；§5.2 原语表没有「产出比较键」的约定；§5.12 末句「若某原语无法给出 patternWeightA/B，L1 直接判该原语不可用于 legal_actions」 | 把 `patternKey` 定义为 `(a,b)` 两个 u32 并写清 a/b 的算法（如 a=张数、b=点数）；在 §5.2 表增一列「提供 patternKey a/b」，说明哪些原语不提供、如何被 L1 拒绝 | settled |
| F6-13 | round-02 | PROPOSE FIX | §5.1「每个 phase 必须在原语表里至少有一条可执行原语，否则 L1 拒绝」；§5.2 原语表按类别分组、未标 phase；§5.7 该码「拒绝加载（归入 L1）」 | 把 lifecycle 项改为 `{phase, primitives[]}`，或给 §5.2 原语表加 phase 列，使 L1 的判定有唯一输入 | settled |
| F6-14 | round-02 | PROPOSE FIX | §5.13「贡方手牌中除红桃级牌外点数最大的牌由贡方自选一张（同点数可任选其一），选完写进 tribute.card」；§5.1 示例 `returnPolicy: largest-under-level` 未定义是「强制」还是「策略」 | 明确为「强制取最大、同点数按牌 id 升序取第一张」（可复现），或明确为「自由选 + AI/托管默认选牌键」；同时把 `returnPolicy` 的枚举取值逐一定义 | settled |
| F6-15 | round-02 | PROPOSE FIX | §5.2 轮转行「turn.return-to-last — 全过后回谁」；§5.13「三家连续 pass 后由最后出牌者重新领出（turn.return-to-last 决定队友接风分支）」；§5.10 接风行 | 把接风拆成独立原语（如 `turn.jiefeng`）并给出判定步骤（谁出完 → 三家 pass 后轮到谁 → 该座位手牌是否为空 → 其队友是否获牌权）；`turn.return-to-last` 的取值收敛为枚举并写明各自结果 | settled |
| F6-16 | round-02 | PROPOSE FIX | 16 个 hex 字符 = 64 bit = 8 byte；BLAKE3-256 输出 32 byte；同段又写「逐字节比对，不是比十六进制串」 | 改为「取前 8 字节，即 16 个十六进制字符」，并在 §5.9 `RoomSnapshot`、§7.3 `state_hash` 处统一该字段长度 | settled |
| F6-17 | round-02 | PROPOSE FIX | §5.6 原文；§5.7 表无 `CLIENT_TOO_OLD`；§8.6 使用 `RS_INTERNAL_PANIC`，§5.7 表无此码；§5.9 `ActionAck.reason` 声明「取 §5.7 错误码」 | 改为在发布记录或 RuleSet 里直接声明 `minClientVersion`（不再推导）；把 `CLIENT_TOO_OLD`、`RS_INTERNAL_PANIC` 补进 §5.7 | settled |
| F6-18 | round-02 | PROPOSE FIX | 0.3 × 4 座位 × 1000 房间 = 1200；1/5s = 0.2 次/秒；1.2 动作/秒 × 30s = 36 步 | 定一个数：若交接最短 5 秒则取 ≤0.2 次/秒并重算峰值与快照步数；或把「≥5 秒」改成「典型约 3.3 秒」并保留 0.3 | settled |
| F6-19 | round-02 | PROPOSE FIX | §5.8 `player_stat` 关键字段含 `level` 且说明为「段位与积分」；§5.13「level…不在手牌区、不在 player_stat」 | 把段位改名（如 `rank_level`），并在 §5.8 表内注明与级牌 `level` 的区别 | settled |
| F6-20 | round-02 | PROPOSE FIX | §5.4 L1「JSON Schema + ADT 反序列化，<10ms」；L3 才是「随机发牌 + 随机合法动作跑 200 局」 | 把该要求移到 L3/L4，并给出「手牌中无 ≤10 的牌」的固定种子用例；L1 只保留字段级约束 | settled |
| F6-21 | round-02 | PROPOSE FIX | §8.1 删除声明与三角色矩阵；§8.3 原文保留「客服」；§2.2 明确不做工单系统 | 删除 §8.3 的客服条款，与 §8.1 统一为「仅管理员与研发可导，导出即写 audit_log」 | settled |
| F6-22 | round-02 | PROPOSE FIX | §5.6 表 `rolled_back / retired` 行；§9.5「回滚后的 RuleSet 版本标记 retired，不可再次发布」；§5.8 stage 枚举含两者 | 拆成两级并写清适用对象：本次发布 `release.stage = rolled_back`，对应 `ruleset.version` 标记 `retired`；在 §5.6 表拆成两行 | settled |
| F6-23 | round-02 | PROPOSE FIX | §5.2「rng.* 只能调用引擎注入的 RNG」；§5.12 字段 9 含 `rng.counter`；§3.3 约束 2 只声明适用于 `crates/engine` | 明确 AI 的随机源是「AI 侧独立种子，不进 stateHash」还是「引擎 RNG」；并把 `crates/ai` 是否受确定性纪律约束写进 §3.3 | settled |
| F6-24 | round-02 | PROPOSE FIX | manifest `human_approved: []`；评审包 §7「需人批准后才可读」；§4.2 表无访问日期与版本号 | 在 §4.2 表内补「文档版本 + 访问日期 + 结论原文摘录」，把可核对性从 URL 移到文内；待人工批准抓取后核对一次并回写表中结论 | settled |
| F6-25 | round-02 | PROPOSE FIX | §1.5 表行序列；全文无 A13 出现 | 要么补回 A13 并写明被哪条取代，要么重排连续编号并在节首注明「编号不连续，A13 空缺」 | settled |
| F6-26 | round-02 | PROPOSE FIX | §1.2 原文「C6，按 F5-08 放宽」；全文其它位置无 F5-08 | 把放宽内容直接写进该行（「有署名要求但允许商用的可收，随分发保留许可文本」），去掉编号依赖；若需留痕，在 §12.2 变更表内写明 F5-08 对应的是哪一次变更 | settled |
| F7-01 | round-02 | PROPOSE FIX | §5.2"牌型…`pattern.bomb`…（bomb 支持 4～8）"；§5.13 play 表"single/pair/triple/straight(5)/plate(3 连对)/steel(2 组三张连)/bomb(n=4..8)…"；§5.10"同花顺 > 6 张炸、< 7 张炸"；§5.1 示例 `patterns` 仅 8 条、`compare.ladder` 中 `straight-flush-5` 位于 `bomb-8` 之后 | 示例补 `single`、`steel`、`bomb-5`、`bomb-6`、`bomb-7`；按 §5.10 确认后的同花顺位次重排 `ladder`（例如 `…bomb-5, bomb-6, straight-flush-5, bomb-7, bomb-8, joker-bomb`）；补完后用该示例跑 L3 200 局，把终局率写回 §5.4 | settled |
| F7-02 | round-02 | PROPOSE FIX | 上述算术；§5.4 L2"牌数守恒（deck × copies = 各区容量和）"；§5.13 deal"2 副 108 张…每人 27 张…发完剩余 0 张" | 拆成两个量：`zones[].initial`（实牌数，参与守恒）与 `capacity`（上限，仅由 L1 校验 `capacity ≥ initial`）；守恒式改为 `Σ initial = deck.total`；示例给出能手算等于 108 的一组 | settled |
| F7-03 | round-02 | PROPOSE FIX | §5.1 `settle.upgrade` 与示例 `levelTable`；§5.12 字段 2"`level`（u8，当前打几）"；§5.12 `viewHash(seat)` 依赖 `view(seat)`；§5.13 settle 表与"`level` 的存放位置：房间状态字段 `level`"；§5.6 `GET /api/games` 与示例 `view: fields: [seat.hand, …, seat.level]` | 把级牌改为按队持有（`teamLevel[teamId]`，或由座位映射到队）并纳入 `stateHash` 与 `view`；补一条"两队不同级时各自出牌与升级"的黄金用例 | settled |
| F7-04 | round-02 | PROPOSE FIX | 上述四处原文；§5.9 约定"`stateHash` 只在 `RoomSnapshot` 与结算时下发"与 §5.12"永不发给客户端"直接对撞 | 定唯一下发口径并同步四处：建议只下发 `viewHash`，S3 改为"`seq` + `viewHash` 校验"，§7.6 改为"比对服务端与客户端 `viewHash`"，§5.12 保留"`stateHash` 永不外发" | settled |
| F7-05 | round-02 | PROPOSE FIX | §2.4 表内五段周次（6、10、8、8、6）与末段句；§11.2 U1/U9 的 34～38 与 §12.1 D20 | 二选一并在 §2.4、§12.1 D20、§11.2 U9 同步：要么周次表改为不重叠的 38 周（五段之和 44）并重算每段，要么保留现表并改写为"日历跨度 32 周、工作量 38 人周"，同时修正"承诺 34～38 周"的口径 | settled |
| F7-06 | round-02 | PROPOSE FIX | §5.13 settle 表（+3/+2/+1）与"过 A"段；§5.10 升级档与过 A两行标 `?`；§5.1 `levelTable` 的 `initial`/`ranks[]`/`upgrade[]` 只覆盖 2..A 13 档 | 给出 level 推进映射表（例：打 K 双下 +3 → 停在 A 且本局不计过 A；打 A 双下 → 判过 A 并结束一场），覆盖 Q/K/A 三档各一条黄金用例，并把结果写回 §5.10 与 §5.13 | settled |
| F7-07 | round-02 | PROPOSE FIX | §5.1 `patterns` 参数"连续长度、是否允许通配"；`rankOrder: […, A, @level, little-joker, big-joker]`；§5.13"级牌…在单张/对/三张/顺子里按'高于 A、低于小王'参与比较"；§5.13 顺子/同花顺/钢板/木板四行只给名称 | 在 `pattern.straight` 与 `pattern.straight-flush` 的 params 增闭合枚举（如 `acePosition: high 或 both`、`levelInStraight: natural 或 high`、`jokerAllowed: false`），并把每条取值写成"手牌 → 是否合法"的可复现例子放进 §5.13 | settled |
| F7-08 | round-02 | PROPOSE FIX | 上述字段定义；§5.10"用牌：2 副共 108 张，四大王"；§5.13"抗贡：贡方两人合计持 2 张大王" | `deck` 增 `jokers: {big, small}`（或允许 ranks 含王键且标记为无花色），把王计入总数与发牌展开算法；示例改为 104+4=108 并使守恒式通过 | settled |
| F7-09 | round-02 | PROPOSE FIX | §6.2 原文；§5.9 四行字段；§5.7 `STALE_SEQ`"动作 `seq` 小于当前水位"；§7.3"`seq` 以 47 为例、定位到步" | 协议字段按域改名（`seatSeq`、`roomSeq`、`lastSeatSeq`、`lastRoomSeq`），`Reconnect` 明确同时携带两个水位，§7.3 注明日志 `seq` 取座位序并另设 `room_seq` | settled |
| F7-10 | round-02 | PROPOSE FIX | §5.12 表第二行原文与 `viewhash_mismatch_total`（§7.2）的引用；§7.2 全部 12 个指标名（无 viewhash 项）；§7.2"4 个 P0 信号的清单"四行（无 viewhash 项）；§5.9 十条消息字段 | `RoomSnapshot` 与结算消息增 `viewHash` 字段（并说明算法与 §5.12 一致）；把 `viewhash_mismatch_total` 正式写进 §7.2 与 P0 清单，或删除 §5.12 对它的引用 | settled |
| F7-11 | round-02 | PROPOSE FIX | §6.4 全节（无窗口/TTL 字样）；§6.5"`ActionRecord = {seq, seat, requestId, kind, payload, tsMs}`"与"重建方式"行；§5.8 `room:{matchId}:actions` 保留 90 天 | 明确保留窗口（建议到该场结束，且不少于 90 秒宽限期 + 客户端重发上限），并把"由 `ActionRecord.requestId` 重建去重表"写入 §6.5 的重建步骤 | settled |
| F7-12 | round-02 | PROPOSE FIX | §5.7 表格 14 行（无上述两码，也无幂等相关码）；§5.9 `JoinRoom`"…返回 `CLIENT_TOO_OLD`"；§8.6"panic 转为'该动作失败'并记 `RS_INTERNAL_PANIC`"；§5.6 `publish`"`Idempotency-Key` 必填" | 在 §5.7 补齐三组（`CLIENT_TOO_OLD`、`RS_INTERNAL_PANIC`、幂等键缺失/冲突）的触发、HTTP 状态与客户端处置，并让 §5.6、§5.9、§8.6 只引用表内码 | settled |
| F7-13 | round-02 | PROPOSE FIX | §5.1 各行原文（"例如""如""见 §5.x"）；§5.2 原语表只给"关键参数"文字；§5.4 L1"未知原语"；§5.10"还贡：受贡方还一张不大于 10 的牌"；§5.1 示例 `returnPolicy: largest-under-level` | 为每个字段给出 closed enum，为每条原语给出类型化 params 结构（`enum Primitive{SameRank{count:u8}, …}`），一并写进 §5.4 L1 校验表；还贡统一成单一枚举值并回改示例与 §5.10 | settled |
| F7-14 | round-02 | PROPOSE FIX | §5.1 `tribute` 行"`payers`/`receivers` 为座位表达式（枚举，不允许表达式）"；§5.13"三、四名各向头游、二游进贡 1 张"；§5.1 示例 YAML 的 `tribute` 段 | 改成 `payments: [{from, to}]` 或 `pairs: [{from, to, policy}]`；在 §5.13 写明双下的配对规则，并补一条双贡 + 抗贡命中的黄金用例 | settled |
| F7-15 | round-02 | PROPOSE FIX | 上述四处原文；§5.6 `full`/`retired` 行与"发布语义"段（自动回退） | 出一张授权表（动作 × 触发者 × 是否 TOTP × 自动/人工），并同步 §5.6、§8.1 矩阵、D10、§9.4：建议 TOTP 只约束 `validated→canary` 与 `ramp25→full`，回滚全程免二次确认 | settled |
| F7-16 | round-02 | PROPOSE FIX | §1.4 S1 整行；§8.6"wasm 侧没有 unwind（`panic=abort`），因此 wasm 端策略是'panic 即整实例重载'，并把这条写进 S1 的例外清单：panic 输入不要求两端同哈希" | 二选一并同步：在 S1 增显式例外条目（panic 输入排除，改用"wasm 实例重载且状态回滚到最近快照"的断言），或删除"例外清单"说法、改为在 wasm 侧用 `legal_actions` 前置守卫保证不进 panic 分支 | settled |
| F7-17 | round-02 | PROPOSE FIX | §1.4 S5 原文；§1.3 G6 原文；§1.4 S12 原文；§10.2"R4 DSL 语义缺口…0 处需要改 Rust 代码" | 以零改动为准：把 S5 改为"`table-runtime` 与 `apps/server` 的 diff 为 0，且 CI 记录该 diff"，或把 G6/S12/R4 降级为"≤10% 并给出允许改动的文件白名单"，二者只能留一个 | settled |
| F7-18 | round-02 | PROPOSE FIX | §12.1 D6 整行；§1.5 A14"若不成立的影响：…只能降级'模板 + 参数'"与验证方式"M0 用斗地主反向验证"；§11.1 R1"验证点：M0 末（第 6 周）gate" | 把 D6 生效判据前移到 M0 末（与 A14/R1 同一 gate、同一份纸面推演产物），v1 后只保留"是否继续投入第 2 款玩法"的经营判据，删除"回落每玩法一个 crate"的事后承诺 | settled |
| F7-19 | round-02 | PROPOSE FIX | C6 原文"按 F5-08 放宽"；D16 原文；R10 缓解手段；`license.md` 第 1 节收录规则 1、2 与登记表 8 列 | 统一按 C6 口径并回改 `license.md` 规则 1（改成"有署名要求且允许商用的可收，须随分发保留许可文本"）；登记表增"许可原文路径/快照日期"列，使规则 2 可被表本身检查 | settled |
| F7-20 | round-02 | PROPOSE FIX | §5.6 该行原文；§5.1 `interpreter`"声明所需解释器下限"；§5.5 版本表；§5.9"`clientVersion` 低于 `minClientVersion` 返回 `CLIENT_TOO_OLD`"；§9.6"服务端在 `GET /games` 返回 `minClientVersion`" | 把映射显式化：在玩法注册表或 `GET /api/games` 的返回值里直接存 `minClientVersion`（发布时由人/规则给出），或改为按 `protocolVersion` 兼容表推导，并给出一组真实取值示例 | settled |
| F7-21 | round-02 | PROPOSE FIX | §6.6 第 1 条原文；§5.8 三组表与 5 个 Redis 键（无 settlement 事件实体）；§7.2 P0 清单第二项"结算账不平（对账报表差异非零）" | 指定来源：要么在 §5.8 增 `settlement_event(settlement_id, match_id, round_no, ts)` 并与 `round_record` 同事务写入，要么明确以 `room:{matchId}:actions` 中 settle 事件计数为准，并把查询等值条件（`settlement_id` 唯一、按日切分）写进 §6.6 | settled |
| F7-22 | round-02 | PROPOSE FIX | §6.3 两行原文；§1.6"场…从入座到所有玩家离桌；一场含若干局"；§5.8 `match_record` 字段（match_id/game_id/match_type/rooms_seats/started_at/ended_at）；§5.13 按队升级 | 定义座位接管规则（新座位继承该座位所属队的 `level`，历史局归属原玩家，换人时刻落库），给 `match_record` 增 `players jsonb`（含 `joined_at`/`left_at`），并补一条"一场中途换人后结算"的集成用例判据 | settled |
| F7-23 | round-02 | PROPOSE FIX | §2.1 末行原文；§11.2 U12"答复'要接'则设为硬 gate（`D_compliance`），排在 M3"；§5.6 接口表与 §5.8 表清单（均无 compliance 接口） | 给出至少一个占位接口（路径、入参、出参、错误码）与开关存放位置（配置表列名或环境变量名），并把它登记进 §5.6/§5.8，使"占位"可验收 | settled |
| F7-24 | round-02 | PROPOSE FIX | §5.9 `Heartbeat` 字段与语义原文；§6.2"心跳"与"宽限期"两条；§6.3 掉线宽限 90 秒 | 统一为服务端判定（3 次丢失 = 45 秒），§6.2 的 20 秒改为客户端本地 UI 提示并注明"不参与判定、不影响宽限起算" | settled |
| F7-25 | round-02 | PROPOSE FIX | §6.6 第 2 步原文；§12.1 D11"结算以 `settlementId = matchId + roundNo` 幂等"；§5.8 `round_record` 无唯一约束声明 | 改为结构化唯一键 `(match_id, round_no)` 或 `matchId + ":" + roundNo`，并在 §5.8 写明唯一索引 | settled |
| F7-26 | round-02 | PROPOSE FIX | §5.4 L3 原文算式；§10.5 两行 P99（0.3ms、0.5ms）；§8.6"运行时单动作预算 5ms" | 把预算改为墙钟口径（如"4 并发墙钟 ≤20s，单步 P95 预算 1.2ms"），并与 §10.5 的 P99 基线、§8.6 的 5ms 上限写成同一套口径 | settled |
| F7-27 | round-02 | PROPOSE FIX | §8.8 条 1、条 2 原文；§5.8 第一组表第 5 行 `audit_log`；§7.8"审计日志…1 年" | 在 §5.8 注明 `audit_log` 落在独立库或独立 schema + 仅 INSERT 角色，或把 §8.8 改写成"同库独立 schema + 仅 INSERT 角色"，并删掉"分开存储"这一无落地的表述 | settled |
| F7-28 | round-02 | PROPOSE FIX | §6.8 该行原文；§2.2"实时旁观：不做；只做回放式观战（U8）"；§4.4"房间层要自己写：…观战扇出" | 该行按 U8 改写为"回放数据：从 `room:{matchId}:actions` 复制，允许分钟级延迟"，删除 1～2 步延迟要求，并删掉 §4.4 的"观战扇出"工作量（或注明它已移出） | settled |
| F7-29 | round-02 | PROPOSE FIX | §8.4 该行原文；§5.8 `player_profile` 字段 `player_id, phone_hash, nickname, created_at, status`；§6.7 邀请码规则末句 | `player_profile` 增 `phone_suffix char(4)`，或删除 §8.4 的"尾号 4 位"，两侧留一个口径 | settled |
| F7-30 | round-02 | PROPOSE FIX | §5.8 `ruleset_release` 字段 `release_id, ruleset_id, version, stage(draft/validated/canary/ramp5/ramp25/full/rolled_back/retired), …`；§5.6 状态机表两行 `draft`、`validated`；§5.1 `version`"编辑期用 `draftId`…版本号只在发布时分配" | 让 `ruleset_release` 只从 `canary` 起建行，`draft/validated` 由 `ruleset_draft` + `ruleset_validation` 体现；或允许 `version` 可空并在 §5.6 明确两表分工，避免 `draft` 双写 | settled |
| F7-31 | round-02 | PROPOSE FIX | 上述三处原文；§5.1 `compare.ladder` 依赖 `patterns[].id`；§5.2 原语名 `pattern.consecutive-pairs`、`pattern.consecutive-triples` | 固定一列对照表（patternId / 中文名 / 原语 id），§5.1、§5.10、§5.13 三处同用该列，示例中的 `plank-3` 随之改名并补 `pattern.consecutive-triples` 的牌型项 | settled |
| F7-32 | round-02 | PROPOSE FIX | §1.5 表内编号序列（A1…A12、A14…A17）与首句；§1.2 表"来源"列（C1–C9、U5、D18、`F5-08`）；§12.1 只有 D1–D21 | 补 A13 的删除留痕或改为连续编号；为 C1–C9 与 `F5-08` 附来源（文件 + 条目号），或改写成自包含的表述（直接写结论不写编号） | settled |
| F8-01 | round-02 | PROPOSE FIX | §9.4 自述 canary 只覆盖"新建房间的 1%"，同节又承认"该阶段样本动作数 < 200 时，不按比率判定，改为零 P0 事件判定，并延长观察窗口至 2 小时"——同一规模下 ramp5（5%）与 ramp25（25%）的比率判据同样没有统计意义；S12 判据的链路是"选玩法族 → 配规则 → dry-run → 灰度 → 全量 → 回滚"；§3.3 人力 2 人、后台使用者为产品负责人本人 | 砍到两段：`canary`（固定 1% + 零 P0 即放量）→ `full`；从状态机删 `ramp5` / `ramp25` 及其观察窗口、`action_ack_p99` 相对 7 天基线与逐阶段 TOTP 推进；S12 判据仍成立 | settled |
| F8-02 | round-02 | PROPOSE FIX | §6.6 第 2 条自述"v1 无真实订单，该报表恒为空"；§7.2 P0 清单含"结算账不平（对账报表差异非零）"，§9.5 触发条件含"当日对账报表差异非零"；U7 / D19 只承诺"留占位"；§9.7 规定只前滚迁移，后补表成本是一次迁移而非改架构 | 三张支付表与报表第 2 条一并推迟到 U11/D19 重开时（迁移后补）；P0 清单与回滚触发条件删去"报表 2 差异"，只留 `round_record` 条数对账（报表第 1 条） | settled |
| F8-03 | round-02 | PROPOSE FIX | §3.4 已写"未批则先走测试白名单手机号"；§6.7 自查影响面为"已登录用户不受影响；新注册降级为邀请码通道"，即只涉及内测新增账号；§2.2 明确不做运营工具，邀请码的批次管理又是一套运营面 | 降级通道直接用 §3.4 的测试白名单 / 管理员手工开户，删 `invite_code` 表与整段邀请码规则；"自助注册降级"留 backlog | settled |
| F8-04 | round-02 | PROPOSE FIX | §5.12 写"视图一致性 P0 指标 `viewhash_mismatch_total`（§7.2）"，而 §7.2 的 12 条指标与 4 个 P0 信号中均无此名；§5.12 同节规定 `stateHash`"永不发给客户端"，故视图级比对只能在客户端侧实现；§10.4 的双端一致性 CI 已以逐字节比对覆盖视图层序列化一致 | 删 `viewHash` 与对应指标（客户端视图错误由玩家可见症状与 §10.4 CI 兜住）；若坚持保留，必须在 §7.2 落一条带维度、阈值、分母的指标，并指明客户端由同一份 wasm 实现计算 | settled |
| F8-05 | round-02 | PROPOSE FIX | §9.2 协议行只写"只增不删、不改语义；服务端对旧客户端做特性开关"，无期限、无版本上限；§9.6 自述"强制更新的唯一场景：安全漏洞或协议语义变更"，说明强制更新手段本就存在；M0 即冻结 §5.9 协议表 | v1 只保留 `minClientVersion` 硬门 + 拒绝旧版本并给下载地址，删"服务端按 clientVersion 决定是否返回新字段"的分支；兼容窗口改为有期限（与回放 90 天窗口对齐） | settled |
| F8-06 | round-02 | PROPOSE FIX | §4.5 写"首版不做编排：单实例 + 网关粘性路由（按 `matchId` 哈希把同一房间的连接固定到同一实例）"，扩容要"超出单实例实测上限后才引入第二实例与房间迁移"；§4.8 S6 重新考虑条件为"房间数超过单实例实测上限（预估 3000～5000 房间/实例）"；§8.6 该行未给迁出的实现归属 | v1 只保留"限流 / 降速"一条，删"迁出"；房间迁移随 §4.8 的扩容条件进 backlog，不进 M0–M4 排工 | settled |
| F8-07 | round-02 | PROPOSE FIX | D7 自述代价"编辑器开发量 +2 周；两视图要保持同构"；C9 只要求"两者读写同一份 RuleSet"，未要求往返无损；A17 的验证项是"非法结构不可构造"，与同构无关；§2.1 把 `tools/rule-authoring` 排在 M3，同段还有发布链与斗地主接入 | 只保留"源码是 RuleSet 的另一视图、写入同一份数据"；删同构 / 无损往返要求，允许切回积木时基于 parse 重建并丢弃注释与排版；源码侧校验复用引擎导出的 schema，不另写语义校验 | settled |
| F8-08 | round-02 | PROPOSE FIX | design 侧："有署名要求但允许商用的（如 OFL 字体）可收，但必须随分发保留许可文本"（C6，按 F5-08 放宽），§11.1 R10 缓解手段同义；license.md 侧："只收 CC0 或明确允许商用且无需署名的素材；有署名要求的一律不收录，改用自绘"，但其字体表仍设"嵌入允许"列，暗示收有嵌入条款的字体 | 二者择一后同步：若保留 C6，license.md 收录规则 1 改为"有署名要求但允许商用的可收，许可文本随分发保留"，并给 OFL 字体一行登记；否则删 design 中 C6 的放宽表述，A3 的素材来源改为全 CC0 且注明字体自绘成本 | settled |
| F8-09 | round-02 | PROPOSE FIX | §5.12 自述"是 `stateHash` 的子集，不是独立摘要"；§6.5 写"保留作校验用，但不再作为重建输入"，未指出校验发生在哪一步；§6.5 重建表三行中校验项只有"校验 `stateHash`" | 删除 `zoneDigest`；需要区域级比对时从 `CanonicalState` 现算，不单独定义并测试一个摘要 | settled |
| F8-10 | round-02 | PROPOSE FIX | §2.2："只做回放式观战（U8），即只能看已结束房间的回放，不给房间增加广播扇出"；D17 同义；"1～2 步延迟"只在实时复制下才有语义，回放不存在延迟问题 | 删该行；回放读取直接复用 §5.8 `room:{matchId}:actions` 已录内容，不建旁路复制管道 | settled |
| F8-11 | round-02 | PROPOSE FIX | §2.2："`window`（多座位行动窗口）与 `arbitrate` 原语在框架里保留但不验证"；R13 缓解手段："保留 `window.open` / `window.arbitrate` 原语并写单测"；§10.6："每个调度分支（单人轮转、多座位窗口、跳过已出完座位）各有 2 个用例"；§5.14 规定 `window` 段由 `RS_PHASE_UNIMPLEMENTED` 拒绝启用 | 只保留原语类型与枚举（编译期占位即可），删"写单测"与窗口分支用例；用例随 v2 麻将解押补，R13 缓解手段收敛为"纸面推演"一条 | settled |
| F8-12 | round-02 | PROPOSE FIX | §3.3："2 人…后台的使用者是产品负责人本人"；§8.1 矩阵给出管理员 / 研发 / 只读三列，只读列无人对应；矩阵中研发已不可发布、不可踢人、不可改分，只读只额外少"编辑 RuleSet 草稿" | v1 落两角色（管理员 = 产品负责人、研发）；只读需求用研发账号的只读会话满足或直接去掉，删角色枚举与对应校验分支 | settled |
| F8-13 | round-02 | PROPOSE FIX | §6.5："向该场所有玩家推送补偿券（`S7` 的支付接口未启用前，补偿记录先落库不发放）"；§5.8 表清单无 coupon / 券表；§2.2 明确 v1 充值内购广告一律不做 | 补偿改为可人工执行的清单（`match_id` + 涉及座位 + 原因 + 审计行），不建券表不做推送；券模型随支付渠道一并进 backlog | settled |
| F8-14 | round-02 | PROPOSE FIX | §3.1 查证结论："没有旧接口、旧数据、旧调用方需要迁移"；§9.8 把导入 / 导出脚本列入"做法"，并给 `round_record` 加 `source`（`native` / `imported`）；全文无任何平台迁移需求或时间点 | 只保留 `external_identity` 空表 + 唯一索引（一行 DDL）；删导入 / 导出脚本与 `round_record.source`，需要时按 §9.7 走迁移脚本 | settled |
| F8-15 | round-02 | PROPOSE FIX | 原文："哈希函数固定 BLAKE3-256，对外呈现取前 16 个十六进制字符（`stateHash` 字段即这 16 字节）"；S10 要求"`stateHash` 有唯一算法定义（字段范围、序列化规范、哈希函数…）"，呈现长度含糊即定义不唯一 | 写死一处口径：比对用完整 32 字节，呈现取前 8 字节（16 hex）或前 32 字节（64 hex），字段类型与长度一起定，并回改 §7.3 的示例值 | settled |
| F8-16 | round-02 | PROPOSE FIX | §5.12 第 6 项："`pendingSeats`（座位号升序的 u8 数组，v1 恒为空）"；§5.14 规定 `window` 由 `RS_PHASE_UNIMPLEMENTED` 拒绝启用；`stateHash` 已含 `interpreterVersion`，新旧口径本就可区分 | v1 的 `CanonicalState` 不含该段，v2 接麻将时随解释器版本一起加；同节 §5.12 的窗口相关字段一次性清掉 | settled |
| F9-01 | round-02 | PROPOSE FIX | §5.9 仅含 JoinRoom、Reconnect、SubmitAction、Heartbeat 四条 C→S 与 RoomSnapshot、RoomDelta、ActionAck、PhaseChange、SettleResult、TrusteeState 六条 S→C；全文未定义发送验证码、验证码登录/登出、access/refresh token 刷新、加入/退出匹配队列、匹配成功推送、大厅玩法或房间列表的消息名、字段与方向。§4.5 L280-L282 仅描述行为（“手机号 + 验证码 → 短期 JWT + 刷新 token”“required/desired/optional 三段匹配”），未给契约 | 补一张玩家侧 API/消息契约表，逐接口给出方向、路径或消息名、字段名、字段类型、错误码；至少覆盖：发送短信验证码、验证码登录、刷新 token、加入匹配、取消匹配、匹配成功/座位分配推送、大厅玩法列表；并明确 JoinRoom 省略 seat? 时座位由哪条消息分配 | settled |
| F9-02 | round-02 | PROPOSE FIX | 协议表 payload 仅写 `payload`，未按 kind（play/pass/claim/declare，见 L360）拆分字段：出牌载荷的牌 id 字段名与类型、pass 的空载荷、claim/declare 的载荷结构全文未定义；events[] 未列事件变体名与每事件字段。对比 §6.5 L741 的 ActionRecord 有字段表，广播事件结构全文无对应定义；RoomDelta 的 `seq` 也未说明是座位水位 seq 还是全局 roomSeq（§6.2 L703 区分了两者） | 在 §5.9 补 payload 联合结构：按 kind 列字段名/类型（牌 id 类型对齐 §5.12 L612 的 u16）；补 RoomDelta 事件枚举及每事件字段表；明确 RoomDelta.seq 取全局 roomSeq，并与座位水位字段分开命名 | settled |
| F9-03 | round-02 | PROPOSE FIX | §5.9 JoinRoom 行写 “clientVersion 低于 minClientVersion 返回 CLIENT_TOO_OLD”；§8.6 写 “panic 转为该动作失败并记 RS_INTERNAL_PANIC”；但 §5.7 表内无 CLIENT_TOO_OLD、无 RS_INTERNAL_PANIC 两条，其 HTTP/协议状态、客户端处置、指标归属均缺失 | 在 §5.7 补入 CLIENT_TOO_OLD 与 RS_INTERNAL_PANIC：分别写明触发条件、返回的 HTTP 状态或协议处置、客户端动作（跳下载/置动作失败）与归属指标 | settled |
| F9-04 | round-02 | PROPOSE FIX | L554：Heartbeat 为 C→S，“15 秒一次，3 次丢失判掉线”；L700：“服务端 15 秒一次 ping，客户端 20 秒内无 pong 判离线”。一处为客户端主动上报、丢失 3 次（约 45 秒）判离线；另一处为服务端发起 ping、20 秒无 pong 判离线，发起方向与超时阈值均不一致 | 定死单一心跳模型：发起方（C→S 还是 S→C）、间隔秒数、判离线的连续丢失次数或秒数阈值、双向超时动作；§5.9 与 §6.2 改为引用同一组参数，不再各写一套 | settled |
| F9-05 | round-02 | PROPOSE FIX | L352 不变量写 “deck.ranks × deck.suits × deck.copies = Σ private.capacity + Σ shared.capacity”；示例 L375-L376 为 hand(private, 27)、discard(shared, 999)，Σ=1026≠108（2 副 108 张，见 L570/L641）；文档也未说明 4 个座位的 hand 是由同一 zone 按座位实例化还是需写 4 条 zone，capacity 27 是单座位容量还是房间总量无法判定 | 明确 capacity 口径：若为座位级容量，写出 zone 按座位实例化的规则与守恒式的求和方式（per-seat × seat count）；若为房间总量，把示例 hand 容量改为 108；同时说明 shared 无穷区（999）在守恒式中如何计值，并使 YAML 示例通过 L2 校验 | settled |
| F9-06 | round-02 | PROPOSE FIX | 全文未规定倒计时到点与待处理 SubmitAction 同时发生时谁生效：超时自动 pass/最小合法牌与已在路上的动作谁先入状态、已受理动作是否作废即将触发的超时托管、超时后到达的动作按哪条错误码拒绝，均无策略。§6.4 只定义幂等与水位，未覆盖超时抢跑；§6.8 L791 称“单房间单写者”但未写明 tick 与动作在队列中的排序规则 | 补一条竞态裁决规则：以服务端 tick 截止时刻为准，截止前已入队并通过合法性校验的动作生效、本次超时动作作废；截止后到达的动作按 STALE_SEQ 或非法动作拒绝并给错误码；写明 tick 与动作在单写者队列中的排队次序 | settled |
| F9-07 | round-02 | PROPOSE FIX | license.md L7：“只收 CC0 或明确允许商用且无需署名的素材；有署名要求的一律不收录，改用自绘”；设计 L29：“有署名要求但允许商用的（如 OFL 字体）可收，但必须随分发保留许可文本”；L1176 R10 同义：“允许商用但有署名要求的（如 OFL 字体）可收，但必须随分发保留许可文本”。两处对署名义务素材一拒一收 | 二选一收口：要么把 license.md L7 改为允许“允许商用且署名义务可随分发保留”的素材，并在台账中补署名留存位置与义务清单；要么把设计稿 L29、L1176 改为署名要求素材一律不收/自绘，与台账对齐；字体节（license.md L17-L21）同步该口径 | settled |
| F9-08 | round-02 | PROPOSE FIX | L785 定义邀请码存 invite_code 表（code, batch_id, used_by, used_at, expires_at），并描述批次 {batchId, count, expiresAt, maxUsesPerCode}；§5.8 业务表清单 L525-L532 无 invite_code，也无批次表；字段类型、code 唯一索引、过期/已用约束未列 | 在 §5.8 补 invite_code 表（及批次表或批次字段归属），列全字段类型、code 唯一索引、expires_at/used_at 约束与一码一用的数据库保障方式 | settled |
| F9-09 | round-02 | PROPOSE FIX | L1061 写 external_identity(external_id, provider, player_id)，L532 写 external_identity(player_id, provider, external_uid, verified_at)，同一列 external_id/external_uid 两名；L1063 写 round_record 允许 source 字段区分 native/imported，但 L527 round_record 字段清单无 source | 统一 external_identity 列名（external_uid 与 external_id 取其一）；把 round_record.source（枚举 native/imported）补进 §5.8 round_record 字段表并注明默认值 | settled |
| F9-10 | round-02 | PROPOSE FIX | L828 列四个 P0：statehash_mismatch_total>0、结算账不平、全服无法建房、“进程崩溃（process_crash_total > 0 且伴随房间丢失）”；L855 P0 仅列“状态漂移、结算账不平、全服无法建房”，无进程崩溃，响应渠道（电话/短信+飞书）因此覆盖范围两节不同 | 统一 P0 枚举：在 §7.5 补入进程崩溃信号（含“伴随房间丢失”的限定），或在 §7.2 将进程崩溃降为 P1；两节引用同一份 P0 信号清单 | settled |
| F9-11 | round-02 | PROPOSE FIX | L929：“导出回放包含他人手牌，属敏感操作：仅管理员与工单关联的客服可导”；L914：“原先‘客服仅本人工单关联局’的条件随工单系统一起删除”；L136 明确不做工单系统；§8.1 L899-L908 角色仅管理员/研发/只读，可导出回放的为管理员与研发 | 将 L929 改为回放导出仅管理员与研发可导（与 §8.1 矩阵一致），删除“工单关联客服”表述；导出审计字段仍按 §8.8 落 audit_log | settled |
| F9-12 | round-02 | PROPOSE FIX | L702 规定 lastSeq 早于 200 条缓冲起点时“不回放增量，直接下发新快照并令客户端丢弃本地状态（响应里带 snapshotReset: true）”；L1101 故障注入只写“随机断网 5s、随机杀房间进程”，判据为恢复后 stateHash 与断线前一致，未覆盖缓冲溢出的重置路径，也未断言 snapshotReset 标记与本地态丢弃行为 | 在 §10.2（或 §10.1 故障注入层）增一条用例：构造断线期间事件超过 200 条，断言服务端返回 snapshotReset:true、客户端清空本地状态后加载快照、快照 viewHash/stateHash 校验通过，列出可观测结果 | settled |
| F9-13 | round-02 | PROPOSE FIX | L1094：“胜率矩阵：三档 vs 基线 bot，各 200 局固定种子；每档胜率落在 ±10%”。未写明胜率基准是什么（相对 50% 平局基线，还是相对基线 bot 自身胜率），也未给 easy/normal/hard 各自的目标区间；200 局样本下 ±10% 的口径直接影响用例通过/失败 | 写明各档位目标胜率区间（如 easy/normal/hard 分别对应的胜率上下限），或明确 ±10% 相对的基准值与对手强度；固定种子清单与每局判定结果可从回放包复现 | settled |
| F9-14 | round-02 | PROPOSE FIX | L90 为 A12，L91 直接跳到 A14，全文无 A13 条目；L75 声明“正文以 A 编号引用假设时，均指向本表；表外的编号不存在” | 补一条 A13 条目并给出内容，或将 A14–A17 顺延重排为连续编号，正文引用同步更新 | settled |
| F5-01 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L13；§5.1 actions | deal/settle 建零动作 phase 并 L1 豁免、play 动作指向 play；或删每 phase 必有动作的 L1 规则 | settled |
| F5-02 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L14；§5.4 L2 | 改 §5.4 L2 为 Σ 当前牌数=deck 总数 108、当前牌数≤capacity、-1 无上限，并对齐 §5.7 触发条件 | settled |
| F5-03 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L15；§5.12 字段4 | §5.1/§5.12 补 private 区键 (zoneId,seat)、区号冻结；hand 与 zones 只留一份进哈希 | settled |
| F5-04 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L16；§6.3 计时 | §5.1 增 timing 字段（turnTimeSec 等三项）与 L1 校验；或 §6.3 改服务端常量 | settled |
| F5-05 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L17；§5.9 快照 | §5.9 RoomSnapshot 增 snapshotReset 字段（或独立消息），同步 §6.2、§10.2 用例 | settled |
| F5-06 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L18；§6.5 日志 | actions.jsonl 保留 seatSeq、roomSeq；或规定 seq=roomSeq，seatSeq 由 seat 关联列给出 | settled |
| F5-07 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L19；§10.2 映射表 | 以 §11.1 为准重排 §10.2 的 R 编号，为 R6、R12 补测试与判据；或在 §10.2 表头声明两套 R 编号非同册 | settled |
| F5-08 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L20；§2.2 | 三处收敛为"不写单测"，把"未启用分支不计入覆盖率分母"写进 §10.1 单元行，并改 §11.1 R13 缓解手段 | settled |
| F5-09 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L21；§8.6 | 4096 只留发布期静态上限或运行期每步上限之一；三指标补进 §7.2 给阈值级别，或删掉指标名 | settled |
| F5-10 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L22；§5.13 | 二选一：删 3 局封顶、打到过 A 或安全上限（如 30 局）并给结算规则；或按 3 局累计升级档判胜负、删过 A 结束句 | settled |
| F5-11 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L23；§5.8 release | §5.8 定草稿/校验态 version 为 NULL、唯一键含 draft_id；或拆回 ruleset_draft 表并同步 §5.6 | settled |
| F5-12 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L24；§5.12 清单 | tribute、rng 改为第 7、8 项（或补回缺失第 7 项），§6.5 快照字段逐项引用 §5.12 编号 | settled |
| F5-13 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L25；§7.1 P0 | §7.1 末列改为"5 个 P0 信号"；某项非 1 分钟触发则在 §7.2 单独标明时限 | settled |
| F5-14 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L26；§7.6 | §7.6 改为比对服务端每步 stateHash（漂移）与两侧 viewHash 上报记录（分歧定位），先按 §5.12 投影后相比 | settled |
| F5-15 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L27；§12.1 D14 | §12.1 D14 代价改为"超窗口投诉局需本地构建对应 tag 才能复现，不保证开箱重放"，用词对齐 §9.3 | settled |
| F5-16 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L28；§5.8 表 | §5.8 增补补偿表（match_id/reason/issued）；统一 §6.5、§9.5：流局补偿不发放，死信表仅补写 | settled |
| F5-17 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L29；§5.7 错误码 | TOO_LATE 补进 §5.7（触发=超时事件后入队，处置=丢弃动作并提示）；或 §6.3 改用已登记码并说明等价 | settled |
| F5-18 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L30；§5.10 接风 | 按 §5.13 重写 §5.10 接风行；或两处同标 ? 注明待按 §5.13 口径确认，取值表与规则本体逐行同义 | settled |
| F5-19 | round-03 | PROPOSE FIX | reviews/round-03/step5_zoom_out_report.md L31；§10.2 首行 | §10.2 首行 DLS 改为 DSL；把"规则判定写错"从 R1 单列为独立风险编号 | settled |
| F6-01 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L24；§6.5 快照 | 明确快照是否含 tribute 段、zoneDigest 是否计入对应字段；两集合不等时按 §5.12 或 §6.5 其一改写"一一对应"句 | settled |
| F6-02 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L25；§6.5 日志 | 明确 seq 等于 seatSeq 还是 roomSeq；两序号都保留时规定另一序号来源，统一 §6.5、§7.7 字段表 | settled |
| F6-03 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L26；§5.1 deck | §5.1 示例 deck 补 jokers: 2；或定义 jokers 缺省值与缺省总张数算法，写入 §5.1 deck 约束 | settled |
| F6-04 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L27；§5.4 L2 | 明确 §5.4 L2 断言容量和还是当前牌数和；定义 capacity=-1 的区如何求和，写出示例过 L2 的算式 | settled |
| F6-05 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L28；§5.1 | 明确 turn 属哪类对象；非 phase 非 zone 时，pass 的 legalFrom 改合法值，对齐 §5.1 三取值 | settled |
| F6-06 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L29；§5.13 | 明确 3 局封顶约束整场还是未过 A 连续局数；说明封顶 3 局时过 A 是否可达，定清场终点取舍 | settled |
| F6-07 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L30；§5.6 发布 | 明确 canary→full 由系统还是人工调 publish；写明 TOTP 校验在哪步、通过后由谁写入 full | settled |
| F6-08 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L31；§5.6 回退 | 明确 CPU 超预算是否属 canary 回滚条件；回滚则改 §7.2"不参与判定"，不回滚则改 §8.6 回滚句 | settled |
| F6-09 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L32；§8.6 | 明确 4096 超限在发布校验还是运行时；说明发布期规模预知方式，及拒步后房间与 RuleSet 版本状态 | settled |
| F6-10 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L33；§6.3 竞态 | 明确 TOO_LATE 是否纳入 §5.7；写清触发条件、客户端处置（重拉增量或重发）及是否计入超时次数 | settled |
| F6-11 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L34；§5.12 清单 | 明确第 7 项是被删字段还是笔误；删除则写出原名与理由；否则清单重排为连续编号 | settled |
| F6-12 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L35；§7.1 P0 | 明确 P0 清单以 4 项还是 5 项为准；写明五项是否都要求 1 分钟内触发，同步 §7.1、§7.2 | settled |
| F6-13 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L36；§6.6 对账 | 写清 round_record、dead_letter、结算事件三量等式；说明 dead_letter 是否已计入 round_record | settled |
| F6-14 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L37；§1.4 判据 | 方案候选与判据改用互不重叠编号前缀；规定"见 S1"按哪套解读，核对 §12.1 依据列 S10、S5 指代 | settled |
| F6-15 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L38；§1.6 术语 | 明确 S2 与第 16 周 gate 粒度是一局还是一场；建桌归到场还是局，统一 §1.6、S2、§2.4 用词 | settled |
| F6-16 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L39；§5.13 | 明确句中 level 指什么；v1 是否只实现固定座位 0、前半句是否仅描述未来规则，消掉双口径 | settled |
| F6-17 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L40；§6.3 托管 | 定义"连续"的分界事件与清零事件；写明跨局是否延续，作为 §6.3 托管触发口径 | settled |
| F6-18 | round-03 | PROPOSE FIX | reviews/round-03/step6_comprehension_report.md L41；§5.10 接风 | 明确接风结果落在哪个 RuleSet 字段（必要时新增 turn 配置字段）；只由引擎决定时说明为何列入取值表 | settled |
| F7-01 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L19；§5.1 deck | §5.1 示例 deck 补 jokers: 2（exclude 写空或去必填），使总数与 §5.13、hand 容量一致，过 L1–L4 | settled |
| F7-02 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L20；§5.1 lifecycle | turn 进 lifecycle 作第五 phase；或 pass 的 legalFrom 改 play，deal/settle 各补动作 | settled |
| F7-03 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L21；§5.4 L2 | L2 只做静态检查：capacity≥0 区求和、-1 不参与，删 deck×copies；当前牌数断言移到 deal 前置断言或 L3 | settled |
| F7-04 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L22；§5.13 过A | 终止改为某队过 A、不设 3 局硬上限（上限 ≥5 局并给依据）；match_record 增胜方/结束原因字段，补结算口径 | settled |
| F7-05 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L23；§5.1 settle | settle 拆 LevelUp、ScoreOnly 两变体；§5.1 改为 level-up 算法时 levelTableRef 必填 | settled |
| F7-06 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L24；§5.1 version | 拆两套 schema：草稿 RuleSetBody 无 version，发布时服务端注入；§5.1 字段表加草稿态/发布态必填列 | settled |
| F7-07 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L25；§5.1 compare | flushRank 枚举改为产生不同 ladder 的取值（below/above-bomb-N）或参数化插位，并补不同哈希判据 | settled |
| F7-08 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L26；§5.9 payload | 择一：引擎选牌则 tribute/return payload 改空结构、牌由事件或回执回传；玩家选牌则删 §5.2、§5.13 自动选定 | settled |
| F7-09 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L27；§5.9 RoomDelta | RoomDelta 删 seatSeq（水位仅在 Reconnect/ActionAck 按座位传）；需按座位下发则改每座位消息 | settled |
| F7-10 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L28；§5.15 queue | §5.15 增 mode→matchType 映射表与计段位/进排行/写 player_stat 真值表，按新枚举重写 §6.6 分流句 | settled |
| F7-11 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L29；§5.9 JoinRoom | 座位由服务端 join/JoinRoom 时分配并响应返回 seat，seat 仅用于续座；新增 RS_SEAT_TAKEN 与满座拒绝分支 | settled |
| F7-12 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L30；§2.1 admin | §2.1 admin 项补成九件（加踢人/封号、人工改分、死信补写），§2.2 改为引用同一清单，范围只定义一处 | settled |
| F7-13 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L31；§5.1 zones | 禁 private zone（手牌只放 seats）；或删 hand 只留 zones，§5.1 注明 zones 含手牌否 | settled |
| F7-14 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L32；§5.1 rankOrder | rankOrder 拆 naturalOrder、levelInsert（@level 插入位），载入合成序，算法写进 §5.13 级牌行 | settled |
| F7-15 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L33；§5.6 publish | publish 建 release 返 releaseId；另增 promote（stage/reason）推进 canary→full | settled |
| F7-16 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L34；§5.15 接口 | §5.15 增战绩分页、回放读取两只读接口；§8.3 明确玩家读本人回放不属敏感导出 | settled |
| F7-17 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L35；§5.12 清单 | 清单重排为连续编号并写明共 N 项、字节总长；或在原第 7 项位置补回字段并说明内容 | settled |
| F7-18 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L36；§6.3 竞态 | §5.7 增 TOO_LATE（触发：未在超时前入队；处置：丢弃回执、不推进 seatSeq），§6.3 措辞对齐 | settled |
| F7-19 | round-03 | PROPOSE FIX | reviews/round-03/step7_critic_report.md L37；§2.1 ai | §5.11 增"实现层策略"列（easy→L0、normal→L1、hard→L1 加搜索）；校验级别改称 V1–V4 消除重名 | settled |
| F8-01 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L15；§5.4 | §5.4 L2 拆两条断言：Σ各区当前牌数=牌堆总数、每区≤capacity（-1 跳过），同步 §5.7 RS_ZONE_CAPACITY 条件 | settled |
| F8-02 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L16；§7.2 | v1 仅留 §7.2 P2 告警，删 §8.6 房间限流与回滚段；若保留回滚须同步 §5.6、§7.2 并写入 §9.4 | settled |
| F8-03 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L17；§5.9 | §5.9、§7.2 将该信号降 P1，P0 仅留服务端重算不一致；上报值带 roomSeq 按 (matchId,seat,roomSeq) 去重设上限 | settled |
| F8-04 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L18；§5.8 | §5.8 ruleset_validation 主键改 (ruleset_id,draft_id,rev,level)；release.version 允许空用 draft_id 关联或分配预发布号 | settled |
| F8-05 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L19；§2.2 | 死信补写、手动发码、人工改分、导出回放、账号并入 §2.1、§2.2 后台清单定入口鉴权，或删 §6.6、§6.7 人工路径 | settled |
| F8-06 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L20；§2.4 | §2.4 gate 二选一：补本地存档契约（载体、snapshot+actions、seed 版本号、viewHash 校验），或改为可重连开局 | settled |
| F8-07 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L21；§5.12 | 删 §5.12 zoneDigest 与 §6.5 snapshot_corrupt_total，自检改用 stateHash；保留须写明防范的真实故障类别 | settled |
| F8-08 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L22；§5.2 | §5.2 ADT、§5.14 枚举及说明删 window.open、arbitrate；§11.1 R13 缓解改 v2 推演后加回，同步 §2.2、§10.6 | settled |
| F8-09 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L23；§5.6 | §5.6 canary 补出口：满 2 小时样本 <200 由人工 TOTP 决定放行或回滚并落审计，状态机补待决出口 | settled |
| F8-10 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L24；§6.6 | §6.6 对账第三项二选一：日志导出+对象存储纳入 §2.1 与 §3.4、§11.3 清单，或改 PG 结算事件表计数 | settled |
| F8-11 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L25；§4.5 | §4.5 七态与 §6.6 settling 等子态合并为一套枚举并给转移表，§10.1 验收口径同步改写 | settled |
| F8-12 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L26；§5.9 | §5.9 RoomSnapshot 补 snapshotReset；§5.7 补 TOO_LATE 并与 STALE_SEQ 划清触发条件 | settled |
| F8-13 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L27；§1.4 | §1.4 S4 改为 0 次错误判定（合法被拒、非法被接受），玩家提交被拒剔出分母，与 §7.2 口径分开 | settled |
| F8-14 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L28；§5.6 | §5.6 幂等键改调用方传入 draftKey，同 baseVersion 可并存多份草稿、以 draftId 去重；§5.8 补并存规则 | settled |
| F8-15 | round-03 | PROPOSE FIX | reviews/round-03/step8_intermediate_zoom_out_report.md L29；§7.1 | §7.1 P0 数量由 4 改 5 与 §7.2、§7.5 对齐，或将第 5 项并入全服无法建房后全篇统一 | settled |
| F9-01 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L23；§5.1 | §5.1 L362 与示例二选一：deal、settle 免 legalFrom（自动执行），或补可寻址动作与示例；改完跑 L1 验收 | settled |
| F9-02 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L24；§5.1 | §5.1 私有区按 (seat,zoneId) 实例化；§5.12 zones 段键改 (seat,zoneId) 或只收 shared；view.fields 留一种写法 | settled |
| F9-03 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L25；§5.4 | §5.4 L2 改 Σ当前牌数=deck 总数、容量仅 ≤capacity 校验；§5.7 RS_ZONE_CAPACITY 拆守恒、超容量两码 | settled |
| F9-04 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L26；§5.7 | §5.7 补 TOO_LATE（晚于超时入队；409 或 200+accepted:false 择一）；§5.9 reason 引用 §5.7 全表 | settled |
| F9-05 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L27；§6.2 | §5.9 RoomSnapshot 加 snapshotReset:bool；§6.2 缓冲起点按 roomSeq 判定并补序号换算，或按 (seat,seatSeq) 索引 | settled |
| F9-06 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L28；§6.5 | §6.5 与 §7.7 序号统一为 seatSeq+roomSeq；留 seq 须在 §7.7 写明映射及与 hash_trace 对齐序号 | settled |
| F9-07 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L29；§5.12 | §5.12 为 viewHash 补字段白名单、序列化顺序字节序、哈希函数截断长度，并排除 clientPlatform | settled |
| F9-08 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L30；§5.1 | §5.1 payer/receiver 定闭集枚举附名次映射；combo 改结构化对象或规定 "a-b" 语法与合法集（1-2、1-3、1-4） | settled |
| F9-09 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L31；§5.7 | 4096 定为加载期硬校验，§5.7 RS_QUOTA_EXCEEDED 改拒绝发布且仅 dry-run；或 §8.6 明确仅运行时拒绝 | settled |
| F9-10 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L32；§5.8 | §5.8 补点数公式、rank_points→level 阈值表、定级期判定字段及 human/mixed 分流不写字段 | settled |
| F9-11 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L33；§5.6 | 回滚改写目标版本 activated_at 或新增 full release 行；POST rollback 出参返回目标版本 release_id | settled |
| F9-12 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L34；§5.8 | §5.8 ruleset 加 pinned_interpreter_version 锁定具体版本；§9.2 按该列选旧解释器，并存以锁定值为准 | settled |
| F9-13 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L35；§5.1 | §5.1 标明 deck 子字段必填/默认值，jokers:2=1 大王+1 小王；示例补齐 jokers 与 exclude | settled |
| F9-14 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L36；§5.9 | §5.9 补 token 绑定 seat 校验，不一致返 AUTH_INVALID 并记指标；§6.1 增伪造座位失败点 | settled |
| F9-15 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L37；§5.12 | §5.12 字段编号改连续 1—9；seedDigest 写明对 seed 用 BLAKE3-256 取前 8 字节及复用关系 | settled |
| F9-16 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L38；§5.4 | RS_PHASE_UNIMPLEMENTED 归 L2 并同步 §5.4；L4 两码二选一或写明分工，与 §10.3 用例来源对应 | settled |
| F9-17 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L39；§10.2 | §10.2 R8 仅留成对胜率硬断言，删实测锁定区间条款；§10.4 快速集 20 条改固定清单并在 §10.3 登记 | settled |
| F9-18 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L40；§5.7 | 定义用例 id 规则（case-<rulesetId>-<NN>）与目录约定，声明与 §7.7 回放包格式包含关系，供 §5.7 输出 id | settled |
| F9-19 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L41；§5.8 | §5.8 phone_hash 写明算法与盐（HMAC-SHA256(server_salt, 手机号)）及盐轮换过渡方式，纳入 §9.7 五步 | settled |
| F9-20 | round-03 | PROPOSE FIX | reviews/round-03/step9_readiness_report.md L42；§5.8 | §5.8 三 jsonb 给字段清单或引用结构体/proto 名，levels_after 定键形态，供对账、战绩与 §9.7 迁移比对 | settled |
| F5-01 | round-04 | PROPOSE FIX | reviews/round-04/step5_zoom_out_report.md；§5.1 `tribute` 字段行（design_draft.md L365）；示例 YAML（L415–417）；§5.13 tribute 表（L719） | 二选一：删除 `last`，单贡/双下统一用 `fourth`；或补一张枚举值→名次（第 1/2/3/4 名）映射表，写清 `last` 与 `fourth` 的分工或等价关系。 | settled |
| F5-02 | round-04 | PROPOSE FIX | reviews/round-04/step5_zoom_out_report.md；§6.5 房间快照行（L902）；对照 §5.12 第 1 项（L674）、§5.5 版本绑定表（L480–481）、§5.9 本地存档内容（L622）、§7.7 回放包 manifest（L1037） | 快照字段补齐 `engineVersion`/`interpreterVersion`（与 `rulesetVersion` 同列保存）；或在 §6.5 明确写出"重放时由 ruleset 行的 `pinned_interpreter_ve… | settled |
| F5-03 | round-04 | PROPOSE FIX | reviews/round-04/step5_zoom_out_report.md；§11.2 未决项 U10 行（L1359）；对照 §5.10 首段（L631）、§12.2 第八次变更（L1415） | 将 §11.2 U10 状态改为 `settled`，删除"（七行待确认）"残留备注。 | settled |
| F5-04 | round-04 | PROPOSE FIX | reviews/round-04/step5_zoom_out_report.md；§5.1 `levelTable` 行（L359）、§5.13 `levels` 存放段（L747）、§5.12 第 9 项（L682）、§5.14（L792） | 前轮已覆盖（本轮核对现状即已符合，未再改动）：§5.1 `levelTable` 行、§5.12 第 9 项、§5.13 `levels` 存放段、§5.14 四处 `aFailStreak` 已统一为 0–3、达到 3 即退回起点 2。 | settled |
| F5-05 | round-04 | PROPOSE FIX | reviews/round-04/step5_zoom_out_report.md；§1.4 S8（L67）；对照 §5.10 过 A 行（L647）、抗贡行（L645）、§5.2 级牌原语行（L444） | S8 改用 §5.1/§5.10 的字段名（`level.pass`、`tribute.resist`），或在 S8 括注"即 `level.pass` / `tribute.resist`"的映射。 | settled |
| F5-06 | round-04 | PROPOSE FIX | reviews/round-04/step5_zoom_out_report.md；§5.13 表一 定级分档表（L759–764） | 改为半开区间（如 `[30%, 50%)`、`[50%, 70%)`）或在表注写明等号归属哪一档。 | settled |
| F5-07 | round-04 | PROPOSE FIX | reviews/round-04/step5_zoom_out_report.md；§2.2 麻将条目（L140） | 将 §2.2 的引用改为 §5.14 / R13，或在 §9.2 补一行原语加回的兼容承诺指向。 | settled |
| F5-08 | round-04 | PROPOSE FIX | reviews/round-04/step5_zoom_out_report.md；§5.8 `player_stat` 行（L562）、§5.13 表一（L757）、§8.7 防刷分行（L1129）；对照 §5.15 真值表（L823）、§5.8 `match_record` 枚举（L564） | 在 §5.15 真值表注明 `ai-practice` 是模式/入队侧别名，落库 `matchType` 为 `bot`；其余章节沿用同一叫法，不再与四值枚举并列书写。 | settled |
| F5-09 | round-04 | PROPOSE FIX | reviews/round-04/step5_zoom_out_report.md；§1.4 S6（L65）；对照 §7.2 `action_ack_p99` 行（L977） | 在 §7.2 该行或 S6 补一句口径说明：100ms 为压测目标、300ms 为线上告警线，二者用途不同。 | settled |
| F6-01 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.1 `levelTable` 行；§5.12 第 9 项；§5.13 settle 段与「过 A」段；§5.14；§5.10 过 A 行 | 统一上界与阈值：要么字段取值改为 0–3、第三次未过置 3 后触发回退并清零；要么上界保持 0–2、触发条件改为"计数达 2（即第二次未过后）"；并写清每局 `+1`、判定退回、清零三者的先后顺序。 | settled |
| F6-02 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.13 表一（定级分档表）、表二（Elo 参数表）；§5.8 `player_stat` 行；§5.15 末段 | 补写：定级赛每场 `rating` 如何更新（固定分或 Elo + 指定 K）；定级赛场次是否递增 `rating_games`；K 档按 `rating_games` 的具体边界（如 1–20 为 40、≥21 为 32）；第 10 场结… | settled |
| F6-03 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§8.7 评分防刷分行；§5.13 表二 | 写清叠加公式（最终 K 与档位 K、衰减系数的关系），并明确 `K=0` 场是否递增 `rating_games`、是否计入定级场次。 | settled |
| F6-04 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.13 tribute 段「抗贡」行；§5.1 `tribute.resist` 行；§5.12 第 7 项 | 明确：抗贡为进贡+还贡整段全跳还是部分跳；双下抗贡是两家合计一次性判定（不存在部分抗贡）；抗贡局 `tribute` phase 的进入/退出口径、事件是否发出；哈希第 7 项在抗贡局的初始值。 | settled |
| F6-05 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§4.5 匹配行；§5.8 `player_stat` 行；§5.13 表一；§10.2 定级赛归属用例；§1.6 术语表 | 统一术语：定级赛按场（match）计，将 §4.5 的"前 10 局"改为"前 10 场"，并在 §1.6 术语表注明定级/段位一律按场结算。 | settled |
| F6-06 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.1 `rulesetId` 行；§5.6 `GET /admin/games` 行；§5.15 `POST /api/match/queue`、`POST /api/room/create` 行；§5.8 Redis 键清单 | 补一张 game ↔ ruleset 映射口径：`gameId` 的定义、与 `rulesetId` 的基数关系、建房时按哪个键选取 active / canary RuleSet 版本。 | settled |
| F6-07 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§2.4 M0 行；§2.1 `crates/protocol`、`crates/table-runtime` 行；§5.9 首行；§1.5 A1、A15、A16 | 在 M0 段补第一步清单：Cargo workspace 与 crate 骨架（含 `crates/protocol` 的 proto 文件路径/包名）、engine 最小对外接口签名、两个原型各自落位的 crate 与对应 A1/A15/… | settled |
| F6-08 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.1 `tribute` 行；§5.1 YAML 示例 | `{enabled, trigger, pairs[], returnPolicy, resist}`"；示例 YAML："`trigger: last-round-rank`"。全文未给 `trigger` 的取值集合，`last-rou… | settled |
| F6-09 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§11.2 U10 行；§5.10 首段；§12.2 第八次变更行 | 将 U10 状态改为 settled（已冻结），去掉"七行待确认"残留。 | settled |
| F6-10 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.13 表一（定级分档表）；表二 S 行 | 写清区间开闭（如左闭右开）与胜率公式（含平局折算口径）。 | settled |
| F6-11 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.13 settle 段；§5.14 | 前轮已覆盖（本轮核对现状即已符合，未再改动）：§5.14 末句已写明新 match 首局 `levels` 取 `levelTable.initial`、`aFailStreak` 归零，不继承上一场。 | settled |
| F6-12 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.12 第 2 项；§5.13 `levels` 存放位置段；§5.1 `levelTable` 行 | 明确 `levels` 存 ranks 数组下标（或牌面键枚举），并在 §5.12 序列化字段说明中写死。 | settled |
| F6-13 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.8 `player_stat` 行；§5.13 表一注；§5.15 末段；§10.2 定级赛归属用例 | 明确定级期 `rank_level` 的更新规则：开局置默认值、10 场结束才落档，还是按当前胜率临时显示档位；三处口径统一。 | settled |
| F6-14 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.13 升级跨 A 处置段；§5.13 名次组合升级表 | 补 `1+4` 到达 A 的处置，与 `1+2`/`1+3` 对齐说明停留与超额作废规则。 | settled |
| F6-15 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.13 play 段「顺子边界」行 | 写清顺子判定的环形特例（A 可前接 2、不可后接 2），便于双端实现同一判定顺序。 | settled |
| F6-16 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.15 `GET /api/match/queue/{ticketId}` 行 | matched | settled |
| F6-17 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.9 `Reconnect`/`SubmitAction`/`RoomDelta` 行；§6.2 序号作用域 | 在 §6.2 补两个序号的初始值与首条动作/事件的序号。 | settled |
| F6-18 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§6.6 三档可信度表；§5.15 真值表 | 在 §6.6 三档表补一列 `matchType`，与 §5.15 真值表逐项对齐。 | settled |
| F6-19 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.6 `POST /admin/rulesets/{id}/publish` 行；`promote` 行 | 明确 publish 的 `stage` 入参仅作声明还是校验项，非法值/跨级返回的错误码。 | settled |
| F6-20 | round-04 | PROPOSE FIX | reviews/round-04/step6_comprehension_report.md；§5.7 `RS_QUOTA_EXCEEDED` 行；§8.6 CPU 炸弹行 | 统一触发阶段（加载期 / 发布期 / dry-run）与对应处置错误码。 | settled |
| F7-01 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§10.2 风险到测试映射表，表头 L1244；无编号行 L1259–L1266 | 为这 8 条风险在 §11.1 补登 R14–R21（或明确并入既有 R 编号并在首列回填编号），使 §10.2 每行四列齐全、编号可回溯 | settled |
| F7-02 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§1.4 S9（L68）；对照 §2.4 L169、§6.2 L858、§6.3 L870–L871 | 统一重连/恢复窗口口径：要么把 S9 的 10 分钟改为与 graceSec/offlineAllSec 一致的可恢复时限，要么在 §6.2 显式定义超过宽限后凭托管房重新入座恢复牌局的条件与上限 | settled |
| F7-03 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§5.8 `round_record`（L563）；§7.7 回放包 manifest（L1037）；对照 §5.12 第 9 项（L682）、§6.5 快照（L902） | 明确 `aFailStreak` 的持久化边界：若对账/历史回放要求从 DB 重建，补进 `levels_after` 或单列字段；若仅靠动作日志重建，在 §5.8/§7.7 写明不持久化的理由，并在本地存档契约里补旧格式缺字段时的初始化与… | settled |
| F7-04 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§5.13 tribute 段「抗贡」行（L721）；对照 §5.10 抗贡行（L645）、§5.1 `tribute.resist`（L365） | 前轮已覆盖（本轮核对现状即已符合，未再改动）：§5.13 抗贡行与 §5.1 `tribute` 行已写明「抗贡成立则进贡与还贡均不发生」，§5.10 冻结行未动。 | settled |
| F7-05 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§1.4 S8（L67）；对照 §5.2 级牌原语（L444）、§5.10 过 A 行（L647）、§5.1 `tribute.resist`（L365） | 将 S8 中的标识改为契约内既有字段名（`level.pass`、`tribute.resist`），或在 §5.1 补一张「争议项别名 → RuleSet 字段」对照表 | settled |
| F7-06 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§5.1 `tribute` 字段行（L365）；示例 YAML（L413） | 前轮已覆盖（本轮核对现状即已符合，未再改动）：§5.1 `trigger` 已钉为闭集、唯一取值 `last-round-rank`；§5.2 参数表与 §5.1 示例已补 `firstRound`/`trigger` 缺省值。 | settled |
| F7-07 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§5.8 `match_record.match_type` 枚举（L564）；对照 L562、L757、L823、L825、L1129、L1265 | 明确 `ai-practice` 的定位：若它只是离线本地模式标签，在 L564/L816 注明其不落 `match_record`、与 `bot` 的映射关系；若需入库则补进 `match_type` 枚举 | settled |
| F7-08 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§1.2 前提表（L20–L41）；对照 §11.2 U5 行（L1354） | 在 §1.2 表内补登 U5 行（结论与来源指向 §11.2 L1354），或把表头改为实际收录的 U 编号集合 | settled |
| F7-09 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§11.2 U10 行状态列（L1359）；对照 §5.10 表头（L631）与收尾说明（L651） | 将 L1359 状态改为纯 `settled`，删除「七行待确认」残留备注 | settled |
| F7-10 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§8.6 CPU 炸弹行（L1115）；对照 §5.7 `RS_QUOTA_EXCEEDED`（L533）、§7.2 指标行（L975） | 拆分加载期与发布期两类超限的处置与错误码：若加载期超限另立错误码则补入 §5.7，若复用 `RS_QUOTA_EXCEEDED` 则把 L533 触发条件扩到加载期并删去「只用于 dry-run」的限定 | settled |
| F7-11 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§5.6 `POST /admin/rulesets/{id}/publish` 行（L494）；对照发布状态机表（L511–L513）、§9.4 步骤表（L1186–L1187） | 明确 publish 接口的前置状态只能是 `validated`，把 L494 的起点改为 `validated`；`draft → validated` 的推进主体（校验任务完成回调或独立接口）在 §5.6 写清 | settled |
| F7-12 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§5.5 版本绑定表 `engineVersion` 行（L480）；对照 §6.5 房间快照字段枚举（L902）、§5.9 本地存档内容（L622） | 前轮已覆盖（本轮核对现状即已符合，未再改动）：§6.5 快照字段集已含 `engineVersion`/`interpreterVersion`/`rulesetVersion` 三串，无「版本串除外」括注。 | settled |
| F7-13 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§5.1 `tribute.pairs` 枚举（L365）；示例 YAML（L415–L417） | 前轮已覆盖（本轮核对现状即已符合，未再改动）：`payer`/`receiver` 枚举已删 `last`，只留 `first`/`second`/`third`/`fourth`；示例 YAML 单贡用 `fourth`。 | settled |
| F7-14 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§5.7 `RS_VERSION_LOCKED_BY_ROOMS` 行（L527）；对照 §5.6 后台接口表（L488–L499） | 若 v1 不提供版本删除能力，将该码标注为预留并注明触发端点待补；若保留，则在后台接口表补对应删除/覆盖端点 | settled |
| F7-15 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§5.13 `aFailStreak` 更新段（L747、L751）；§5.14（L792）；场次终止段（L753） | 在 §5.13/§5.14 补一句：新 match 初始化时 `levels` 与 `aFailStreak` 均置初值；安全局数达顶时胜负只比 `levels`，明确 `aFailStreak` 不参与该判定 | settled |
| F7-16 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§5.6 `POST /admin/rulesets` 入参（L490）；对照 `ruleset_draft` 表字段（L550） | 补登草稿/玩法名称的落表字段，或说明 `name` 仅作展示缓存、随 `body` 存储；把 `baseVersion` 的持久化列或派生规则写明 | settled |
| F7-17 | round-04 | PROPOSE FIX | reviews/round-04/step7_critic_report.md；§5.15 `POST /api/auth/login` 行（L801）；对照 §5.7 错误码表（L537） | 在 §5.7 补登录验证码失败的错误码（或显式归入 `AUTH_INVALID` 并扩写触发条件），与 §5.15 登录接口闭合 | settled |
| F8-01 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§5.13 段位算法三表 L755–L788；§8.7 评分防刷分行 L1129；§4.5 匹配行 L288；§10.2 定级赛归属与 K 衰减两行 L1265–L1266 | DECLINE（不采纳，风险已接受）：降级段位体系属 2026-11-23 用户拍板项（§12.2 第七次变更的收尾拍板、§5.13 段位算法），改为单池固定 K 会推翻已拍板取舍。接受的风险：5 档阈值仍是 M1 实测占位值，双档 K + 24h 衰减的调参成本压在 2 人团队。复查时点：M1 首轮实测锁定 §5.13 表三阈值时、M3 压测前各复核一次。 | settled |
| F8-02 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§2.4 阶段边界表 L155–L164；§4.4 代价段 L275–L279；§2.1 `apps/admin` 行 L121 | DECLINE（不采纳，风险已接受）：M2/M3 七类交付清单与 34～38 周里程碑同属 U9/D20 已拍板口径，重排等于改对外承诺。接受的风险：M3 存在排期超载。复查时点：第 16 周 gate 复盘时按 R2「缩范围」顺序执行，不预先改清单。 | settled |
| F8-03 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§5.6 后台 API 契约 L490–L496、L503–L517；§5.8 规则发布链四表 L550–L553；§3.3 第 5 条 L211；§8.1 L1075 | DECLINE（不采纳，风险已接受）：草稿位（§5.6 `draftKey`）+ 单 active `ruleset_release` 表 + `If-Match/rev` 的发布链结构是 round-02/03 已 `settled` 的契约（F6-06/F9-06/F9-07），简化属重做已收敛设计。接受的风险：单人后台保留多写者防御，表与接口偏重。复查时点：M3 后台开发前排期评审时复核。 | settled |
| F8-04 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§5.1 `view` 行 L369；§5.2 视图原语行 L446 | 前轮已覆盖（本轮核对现状即已符合，未再改动）：§5.1 `view` 行已定为 `{fields[], schemaVersion}`，`mode`/`hide` 死分支已删（随 F9-03 一并处置）。 | settled |
| F8-05 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§5.1 `levelInsert` 行 L361；§5.10 级牌行 L636；§5.13 play 级牌行 L731 | DECLINE（不采纳，风险已接受）：删除 `levelInsert` 需同时改载入期合成序、§5.1 示例 YAML 与 v2 加回条款，等于重开规则语言语法。接受的风险：`below-2` 成为无使用者的预留枚举分支，载入期需保留一条未启用路径。复查时点：v2 需要其他级牌插入位时，或 v1.1 DSL 清理时统一处置。 | settled |
| F8-06 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§5.1 `compare.flushRank` 说明 L364；§5.10 同花顺位置行 L640 | DECLINE（不采纳，风险已接受）：§5.10 冻结行明写 `above-bomb-6`/`above-bomb-8` 是留给其他 RuleSet 的可选值，删取值会与冻结表直接冲突。接受的风险：两个取值各需一套阶梯合成与哈希变体验证。复查时点：下一个 RuleSet 真正用到其中某值时，或 v1.1 规则清理时。 | settled |
| F8-07 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§5.1 `deck` 行 L357；§5.4 L2 静态牌堆校验 L468 | DECLINE（不采纳，风险已接受）：`deck.exclude` 已按 F9-22 纳入总张数公式并可由 L2 判定（§5.1/§5.4），删字段会与刚对齐的公式相互矛盾。接受的风险：v1 两玩法恒为空数组，多一个预留裁牌字段。复查时点：接入第二款需要裁牌的玩法时，或 v1.1 DSL 清理时。 | settled |
| F8-08 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§2.1 `apps/admin` 行第 ② 项 L121；§4.10 后台表单来源行 L339；§12.1 D7 L1387 | DECLINE（不采纳，风险已接受）：三套写入口中「schema 自动表单」是 C9/D7 已拍板的「积木为主 + 源码为辅」双视图的字段面板实现方式，降级为只读属推翻拍板。接受的风险：M3 多一份表单渲染与双向同步工作量。复查时点：M3 后台开发排期对账时（与 F8-02 同一复查点）。 | settled |
| F8-09 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§5.9 `ViewMismatchReport` 行 L600；§7.2 `viewhash_mismatch_total` 行 L972；§5.12 `viewHash` 定义 L670 | DECLINE（不采纳，风险已接受）：`ViewMismatchReport` 与 `viewhash_mismatch_total` 是 round-02/03 已 `settled` 的 P1 观测链（§5.9/§7.2），删通道属推翻已收敛契约。接受的风险：保留一条不参与 P0 判定的客户端自报通道、一条不保证有数据的指标。复查时点：M3 观测落地后看该指标线上有无数据，无值即下线。 | settled |
| F8-10 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§5.8 `settlement_compensation` 表 L566；§6.5 恢复失败处置 L905；§9.5 已开局房间行 L1204 | DECLINE（不采纳，风险已接受）：`settlement_compensation` 三表先建占位是 U7/D19 已拍板项（不接支付渠道也要先建表与两阶段措辞）。接受的风险：`issued` 在 v1 恒为 false，表与措辞暂时空转。复查时点：接真实支付渠道时（U7 解除、§9.7 五步）一并复核该表是否转为真实补偿发放。 | settled |
| F8-11 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§5.7 `RS_L4_MISMATCH` 行 L529 与 `RS_GOLDEN_REGRESSION_FAILED` 行 L534；§10.3 用例来源表 L1270–L1275 | DECLINE（不采纳，风险已接受）：合并 L4 两码要改 §5.7 错误码契约与 §10.3 用例来源枚举（`caseSource`），属契约变更而非措辞修正，且 round-03 的 F9-16 已按「写明分工」处置。接受的风险：`RS_L4_MISMATCH` 与 `RS_GOLDEN_REGRESSION_FAILED` 同义并存。复查时点：M1 L4 校验器实现时，若两码处置完全同构再合并。 | settled |
| F8-12 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§5.7 `RS_PHASE_UNIMPLEMENTED` 行 L532；§5.7 `RS_REF_MISSING` 行 L523；§5.4 L2 行 L468 | DECLINE（不采纳，风险已接受）：§12.2「第七次变更的收尾拍板」①已由用户拍板把 `legalFrom` 检查与 `RS_PHASE_UNIMPLEMENTED` 留在 L2（§11.2 对应项已 `settled`），删除属推翻拍板。接受的风险：L2 保留一个未实现相位码。复查时点：除非用户重新拍板，否则无。 | settled |
| F8-13 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§5.6 发布语义 L501；§7.2 `action_cpu_overrun_total` 行 L974；§8.6 CPU 炸弹行 L1115 与恶意 RuleSet 行 L1117；§9.4 canary 行 L1188 | 只在 §8.6 的 CPU 炸弹行定义该口径，其余四处删句改为"CPU 超预算按 §8.6 处置" | settled |
| F8-14 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§6.5 快照字段 `snapSeq` L903；§5.8 Redis 快照键 L579；§5.9 本地存档内容 L622；§1.6 术语表 L101–L106 | 在 §1.6 增两行：`roomSeq`（房间广播水位，快照内记 `snapRoomSeq`）、`seatSeq` / `seqWatermark[seat]`（每座位动作水位）；全文只留这三个名字，`snapshotSeq` 改为 `sn… | settled |
| F8-15 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§5.8 `player_profile` 行 L561；§8.4 手机号行 L1098 | v1 只写"盐存环境变量、单盐、泄露时按 §9.7 五步轮换"，删"双盐列/双次查找"的结构要求；真要轮换时再按五步加列 | settled |
| F8-16 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§5.1 `timing` 行 L370 与 `ai` 行 L371；§5.4 L1 行 L467；§5.11 L661；§9.4 canary 行 L1188 | DECLINE（不采纳，风险已接受）：把 `timing`/`ai` 移出 RuleSet 属架构调整（新增房间参数维度、改发布链与 `stateHash` 边界），与 §5.1/§5.4 已定稿字段集冲突。接受的风险：调思考时长/特征需走完整 L1–L4 + canary。复查时点：M3 发布链实测耗时后，若非判定参数变更成为高频诉求再拆独立维度。 | settled |
| F8-17 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§11.2 U10 行 L1359；§5.10 表头说明 L631；§12.2 第八次变更 L1415 | U10 状态改为 `settled`，删掉括号内"七行待确认"（决策内容已由 §5.10、§12.2 承载） | settled |
| F8-18 | round-04 | PROPOSE FIX | reviews/round-04/step8_intermediate_zoom_out_report.md；§5.11 档位表与表下说明 L655–L661；§5.4 校验四级 L465–L470；§2.1 `crates/ai` 行 L119 | AI 层改名为 `AI-L0` / `AI-L1` / `AI-L2`，删 L661 的消歧句；§5.11 与 §2.1 的 `crates/ai` 行同步 | settled |
| F9-01 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.13「settle（结算与升级）」L737–L753；§5.8 `round_record` L563；§5.4 L3 L469 | 在 §5.13 增「局终止与名次」判定式：谁先出完记头游、同队两人出完即该局结束、剩余两人名次的判定规则（手牌数还是牌力），并写明名次序列落到哪一项状态（与 F9-04 一并改） | settled |
| F9-02 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.1 `patterns[].params` L363、`actions[]` L367、YAML L393–L406；§5.2 L436–L448；§5.3 L459–L461 | 给每个 primitiveId 一份参数结构（字段名、类型、值域、默认值），把 `params` 定义为按 primitiveId 分型的枚举，并给 `actions[]` 补 params 字段 | settled |
| F9-03 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.9 `RoomSnapshot` L594、`SubmitAction.payload` L602–L609；§5.1 `view` L369；§3.3 约束 2 L207；§5.12 L686 | 补统一的视图编码（如 `repeated FieldView{fieldId(uint16), encoding, bytes}`，字段序=白名单序），并规定 `fieldId` 与 zone id 的分配规则，使客户端可解码且可复算 `v… | settled |
| F9-04 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.12 第 1–9 项 L672–L682；§6.5 快照字段集 L902；§5.8 `round_record` L563 | 在 §5.12 增第 10 项 `finishOrder`（按出完序的 seat 序列），并同步 §6.5 快照字段集与「9 项」表述 | settled |
| F9-05 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.14 L792；§6.3 L863–L883 | 在 §6.3 或 §5.14 补齐四段进／退条件（含抗贡跳过、局终止的任何分支），并写明每个转移是否触发一次 `stateHash` 重算 | settled |
| F9-06 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.8 `ruleset_release` L552、Redis `game:{id}:active_ruleset` L577；§5.6 L503；§9.5 L1203 | 写死「release 表是唯一真相，Redis 只是缓存并在启动与每次发布后从 release 重建」，并给出回滚的两步顺序与失败回退（先改表还是先改指针、失败如何判定） | settled |
| F9-07 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.6 `rollback` L496；§9.5 L1205；§5.8 L552 | 增不可改写的 `first_activated_at`，定义候选集为「stage 曾到过 full 且未 retired」，并给出候选为空时的失败码 | settled |
| F9-08 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§9.4 canary 行 L1188；§9.5 触发条件 L1201；§7.2 `process_crash_total` L982 | 统一成一处判据（建议 canary 内「崩溃次数 >0 即回滚」，0.1% 只用于全量期的 P1），或在 L1201 注明 canary 期按次数计 | settled |
| F9-09 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§9.4 full 行 L1189；§7.2 L969–L985；§10.5 L1292–L1296、L1299 | 写明指标名与窗口，并给「无基线」时的替代判据（首版 full 只用绝对值上限，自第二个版本起才比 7 日均值） | settled |
| F9-10 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§9.2 interpreter 主版本 L1166、L1171 | 增「在役解释器版本登记」（版本、进入与计划退场时间、引用计数），并写明到期三步：停发布→停新建→只保留回放只读 | settled |
| F9-11 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§9.2 协议 sunset L1168；§7.2 指标清单 L967–L986；§5.8 表清单 L546–L571 | DECLINE（不采纳，风险已接受）：需新增 `client_version{version}` 计数与 `protocol_field` 登记表，无现成载体可复用，属新增设计语义。接受的风险：§9.2「旧版占比 <1% 才 sunset」当前取不到分子分母，日落条款暂时只是承诺。复查时点：首次协议字段增删评审时补该指标与登记表。 | settled |
| F9-12 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.16 L833–L836；§5.9 `JoinRoom` L590、`ViewMismatchReport` L600；§5.7 `CLIENT_TOO_OLD` L538；§5.15 `login` L801 | 两处都定为 semver 字符串并指定比较库与预发布版本处理，`platform` 定为 web/windows/macos/linux 四值枚举并与 `clientPlatform` 共用 | settled |
| F9-13 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.13 场次终止 L753；§5.1 字段表 L351–L371；§5.8 `match_record` L564 | 在 §5.1 增 `matchCap.rounds: u16 = 12`（取值 1–99），并纳入发布态必填校验与 `ruleset.body` | settled |
| F9-14 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.13 表一 L757–L766、表三 L778–L786、L788；§5.8 `player_stat` L562；§10.2 定级赛归属 L1265 | 写明优先级（定级结束那一场以胜率表落位并写入，其后每场才走表三），并在 M1 冻结前把 5 档阈值填实（现在是「待实测锁定」空表） | settled |
| F9-15 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§6.6 对账 L916–L918；§5.8 表清单 L546–L571 | 增 `settlement_event(match_id, round_no, created_at)` 并在同一结算事务内插入，或明确复用哪张既有表并写出字段 | settled |
| F9-16 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.6 `validate` L492–L493、状态机 `validated` 行 L512；§5.4 L465–L470；§5.7 L520–L542 | 定义 `Finding{level, code(取 §5.7 全表), severity(Blocker/Major/Minor), location, message}` 并给出 severity 判定表（哪些码算 Blocker） | settled |
| F9-17 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§2.4 M0 行 L158；§2.1 `crates/table-runtime` 行 L117；§1.5 A15 L93 | 明确原型的落点（如一次性 `crates/runtime-spike`，或 table-runtime 的 M0 骨架），并给一条「原型转正判据」（哪些文件与测试必须保留） | settled |
| F9-18 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§2.4 M0 行 L158；§1.5 A1 L79、A14 L92、A15 L93、A16 L94、A17 L95；§10.5 L1299 | 增 M0 gate 表：验收项 / 判据 / 产出物路径 / 对应假设编号，与 A1、A14–A17 一一对齐，并写未达标时的处置 | settled |
| F9-19 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.9 payload L602–L609；§5.13 贡牌选择 L720；§5.1 `actions` L424–L425；§5.14 L792 | 二选一写死：若零动作，则从 `actions[]` 删两条并把 §5.14 的豁免清单扩为 `deal/tribute/settle`；若需提交，则给出提交时机与拒绝码 | settled |
| F9-20 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.12 `viewHash` L684–L688；§5.9 `SettleResult` L598；§7.2 `viewhash_mismatch_total` L972 | 给 `SettleResult` 增 `roomSeq`，或在 L686 写明该哈希在结算场景用哪个 `roomSeq`，使「客户端算出等于服务端下发」可断言 | settled |
| F9-21 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.13 首出 L713；§5.1 `tribute` L365；§5.12 第 7 项 L680 | 前轮已覆盖（本轮核对现状即已符合，未再改动）：首局 `tribute` 整段跳过、占位值、首局计数器初始化口径已齐（§5.2/§5.12 第 7 项/§6.3/§5.14），L2 对首局无上局名次不报错。 | settled |
| F9-22 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.1 `deck` L357、YAML L379；§5.4 L2 静态牌堆校验 L468 | 把静态校验改写为「`ranks×suits×copies + jokers×copies − exclude 张数 = 总张数`」，并明确该总张数与 `zones.hand` 容量上限的关系 | settled |
| F9-23 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.1 `deck` L357；YAML L379；§5.10 用牌 L635 | 钉死为 `ranks: [RankKey]`（必须是 `naturalOrder` 子集）、`suits: [Suit]`（四值枚举）、`exclude` 粒度二选一并写明语义 | settled |
| F9-24 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.1 `seats` L356、YAML L378；§5.4 L2 L468；§5.12 第 2/9 项 L675、L682 | 定义 `teams: [[SeatId]]` 并加 L2 校验（覆盖全部座位且不重叠、`count` 2–8），写明 teams 为空时两数组为空且 `level.*` 原语不可用 | settled |
| F9-25 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.1 表头 L351–L352；表体 L356–L371 | 表头改「必填性」并给图例（✓=必填、○=可选、—=该态不存在），把条件必填写成 L2 可判定的条件式 | settled |
| F9-26 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.7 L520–L542；§5.9 `ActionAck` L596；§6.4 L890 | 在 §5.7 增「WS 载体」列：连接级错误用 Close code、动作级错误只走 `ActionAck.reason`，并注明哪些码会断连 | settled |
| F9-27 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§5.1 `wildcard` L362；YAML L392；§5.13 逢人配 L732；§5.4 L1 L467 | 改为结构化字段 `{suit: Suit, rank: RankKey 或 "@level"}`（枚举 + 受控占位符），使 L1 可判 | settled |
| F9-28 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§6.5 快照与重建 L902–L903；§5.9 快照键 L579 | 写明 `snapSeq` 即快照覆盖的最大 `roomSeq`（同一 u64 序列），或改名区分并给换算表 | settled |
| F9-29 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§10.2 L1242、L1259–L1266；§11.1 L1330–L1344 | 前轮已覆盖（本轮核对现状即已符合，未再改动）：§10.2 表尾已回填 R14–R19 并复用 R7/R3，§11.1 已补 R14–R19。 | settled |
| F9-30 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§10.3 用例总量 L1275、L1279；§10.4 L1287；§10.2 R8 L1253 | 列出 fast20 的 20 个用例 id 与未覆盖时的补齐规则，把全量集写成「40+20+12+100=172」，并给 bot 胜率另设名单文件 | settled |
| F9-31 | round-04 | PROPOSE FIX | reviews/round-04/step9_readiness_report.md；§6.5 快照字段集 L902 | 前轮已覆盖（本轮核对现状即已符合，未再改动）：§6.5 快照「版本串除外」括注已删，三版本串在字段集内。 | settled |
| F5-01 | round-05 | PROPOSE FIX | reviews/round-05/step5_zoom_out_report.md；design_draft.md §5.1 L370（字段表引言）与 §5.2 L474、§5.14 L879 | 已并入第十次变更：§5.1 新增 `flow` 顶层段（`deal`/`turn`/`score`/`rng`/`assert` 五子对象），自动原语与参数逐键给类型/取值/默认值，零动作 phase 的挂载位并入该段；示例 YAML 同步补齐。 | settled |
| F5-02 | round-05 | PROPOSE FIX | reviews/round-05/step5_zoom_out_report.md；design_draft.md §5.9 L669（`JoinRoom` 行）、L673-679（S→C 消息表）、§5.7 L611（`RS_SEAT_TAKEN` 行）、L620（载体映射）、§5.15 L896（`/api/room/join` 行） | 已并入第十次变更：§5.9 新增 `JoinAck{matchId, seat, accept, availableSeats[], reason}`，成功与 `RS_SEAT_TAKEN` 都走这一帧并归入请求级（非动作）错误；`RS_SEAT_TAKEN` 不走 409，§5.7 载体映射同步。 | settled |
| F5-03 | round-05 | PROPOSE FIX | reviews/round-05/step5_zoom_out_report.md；design_draft.md §5.1 L386（`tribute` 行）、§5.2 L505（`tribute.return` 行）、§5.13 L803（还贡行）、示例 L442 | 已并入第十次变更：还贡收归顶层 `tribute.return` 三键，删 `largest-under-ten`/`any-when-none` 字面值；`guandan-classic` v3 定值按三键写，§5.13 还贡行与示例同步。 | settled |
| F5-04 | round-05 | DECLINE | reviews/round-05/step5_zoom_out_report.md；design_draft.md §5.13 L822（settle 段「局终止与名次」整段）；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F5-05 | round-05 | PROPOSE FIX | reviews/round-05/step5_zoom_out_report.md；design_draft.md §5.1 L385（`compare` 行）、示例 L432（`ladder`）、§5.2 L492（`compare.by-ladder`）、§5.13 L814 | 已并入第十次变更（与第 18 条同源）：`compare.ladder` 不列 `straight-flush-*`，同花顺位次由 `flushRank` 合成；示例、§5.13 play 比较行、§5.10 同花顺位置行同步回改。 | settled |
| F5-06 | round-05 | PROPOSE FIX | reviews/round-05/step5_zoom_out_report.md；design_draft.md §5.6 L576（发布语义段） | 已并入第十次变更（与第 7 条同源）：canary 期崩溃按次数判、`full` 期才按崩溃次数/房间创建次数 0.1% 比率，§5.6 与 §7.2/§9.4/§9.5 用同一句口径。 | settled |
| F5-07 | round-05 | PROPOSE FIX | reviews/round-05/step5_zoom_out_report.md；design_draft.md §9.2 L1275 vs §5.8 L630（`ruleset_release` 行）、L629（`ruleset` 行）、§5.5 L552 | 已并入第十次变更（与第 7 条同源）：在役解释器由 `ruleset_release` 按 `(ruleset_id, version)` join `ruleset` 取 `pinned_interpreter_version` 聚合，§9.2 与 §5.8/§5.5 口径一致。 | settled |
| F5-08 | round-05 | DECLINE | reviews/round-05/step5_zoom_out_report.md；design_draft.md §5.12 L756（`stateHash` 第 4 项 `zones`）、§6.5 L1003（快照 `zones[(seat, zoneId, cards)]`）、§5.1 L379／示例 L406；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F5-09 | round-05 | PROPOSE FIX | reviews/round-05/step5_zoom_out_report.md；design_draft.md §5.8 L641（`round_record.result`）、§5.2 L510-512（计分原语）、§5.13 L820-838 | 已并入第十次变更（与第 8 条同源）：`settlement` 只保留 `winner_team`/`ranks`/`levels_after`，`points` 移出结算帧；§5.9 `SettleResult.result` 与 §6.6 对账口径同步。 | settled |
| F5-10 | round-05 | DECLINE | reviews/round-05/step5_zoom_out_report.md；design_draft.md §10.2 L1348（表头）、L1352 与 L1367（两条 R3）、L1356 与 L1364（两条 R7）vs §11.1 L1438、L1442；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F5-11 | round-05 | PROPOSE FIX | reviews/round-05/step5_zoom_out_report.md；design_draft.md §5.1 L453-456（示例尾注与「校验基准」声明）、L378（`deck` 行）、示例 L403／L410／L414 | 已并入第十次变更（与第 10 条同源）：示例整体改为 `ranks: ["2","3",…,"A"]`、`naturalOrder: ["2",…,"big-joker"]`、`levelTable.initial: "2"`，`levels` 仍存下标；冲突尾注删除，示例仍须过 L1。 | settled |
| F5-12 | round-05 | PROPOSE FIX | reviews/round-05/step5_zoom_out_report.md；design_draft.md §5.1 L391（`view.fields` 允许 `seat.levels`）、示例 L450、§5.12 L754（`stateHash` 第 2 项 `levels`）、§5.9 L677（`SettleResult.levelsAfter`） | 已并入第十次变更（与第 2 条同源）：视图字段定名 `levels`，固定为按队伍序号升序的 `u8` 数组（与 `stateHash` 第 2 项同形），`seat.` 前缀只留给按座位裁剪字段；§5.12 视图编码第 ④ 条补"按队伍序"口径。 | settled |
| F6-01 | round-05 | PROPOSE FIX | reviews/round-05/step6_comprehension_report.md；design_draft.md §5.12「视图编码」（L769）、§5.1 `view` 行（L391）、§5.9 `RoomSnapshot` 行（L673） | 已并入第十次变更：§5.12 新增字段级编码表作为唯一契约，逐条写明键名、类型、缺值行为与牌 id 编码（`hand`/`discard` 为牌 id 数字数组、无牌写 `[]`，`seat.levels` 为按队伍序升序数组等），并绑 `viewSchemaVersion`。 | settled |
| F6-02 | round-05 | PROPOSE FIX | reviews/round-05/step6_comprehension_report.md；§5.1 示例 `compare.ladder`（L432）、同行 `flushRank` 说明（L434）、§5.13 play 比较行（L814）、§5.10 同花顺位置行（L719）、§5.1 末"校验基准"句（L456） | 已并入第十次变更：`ladder` 只列不参与 `flushRank` 插入的牌型，`straight-flush-*` 位次唯一由 `flushRank` 决定；L1/L2 加可判规则（`ladder` 出现 `straight-flush-*` 即拒）。 | settled |
| F6-03 | round-05 | PROPOSE FIX | reviews/round-05/step6_comprehension_report.md；§5.9 `SubmitAction.payload` 分型表（L683-L686）、§5.1 `actions.kind` 行（L388）、§5.2 `action.claim`/`action.declare` 行（L497-L498） | 已并入第十次变更：`kind` 闭集收为 `play`/`pass`，`claim`/`declare` 与 `action.claim`/`action.declare` 移出 v1 标 v2 预留；`pattern.joker-bomb`（四王炸）按用户更正保留在 v1。 | settled |
| F6-04 | round-05 | PROPOSE FIX | reviews/round-05/step6_comprehension_report.md；§5.6 `POST /admin/rulesets/{id}/publish` 行（L565）、§5.8 `ruleset` 表行（L629）、§5.8 `ruleset_release` 表行（L630）、§5.5 版本绑定表（L549-L553） | 已并入第十次变更：publish 四步绑成一个事务（草稿 body 复制为 `ruleset` 不可变行 → 分配下一个 `version` → 解析 interpreter 区间写具体值 → 入 release），§5.8 两表与 §5.5 版本绑定表同步。 | settled |
| F6-05 | round-05 | PROPOSE FIX | reviews/round-05/step6_comprehension_report.md；§5.6 `POST /admin/releases/{releaseId}/promote` 行（L566）、§5.6 状态机表 `full` 与 `rolled_back` 行（L589-L590）、§5.6 rollback 候选集（L567）、§5.8 `first_activated_at` 说明（L630）、§9.5 "回滚后的 RuleSet"（L1309） | 已并入第十次变更：新增 `superseded` 状态（曾 `full`、已被新版本取代、仍可回滚），`retired` 仅人工确认下线；active 唯一判定式 = `stage=full` 且 `activated_at` 取最大；`first_activated_at` 与 §9.5 回滚口径同步。 | settled |
| F6-06 | round-05 | PROPOSE FIX | reviews/round-05/step6_comprehension_report.md；§6.6 对账第 1 条等式（L1018）、§5.8 `settlement_event` 表行（L645）、§7.2 `statehash_mismatch` 之外的 P0"结算账不平"（L1090） | 已并入第十次变更：`settlement_event` 在结算尝试发起时、进入 `settlementId` 事务之前单独插入、以 `settlementId` 唯一；§6.6 等式改写为"成功写入的 `round_record` + 未补写死信 = 结算尝试"，P0"结算账不平"口径同步。 | settled |
| F6-07 | round-05 | PROPOSE FIX | reviews/round-05/step6_comprehension_report.md；§5.13 表二 `E`/`K`/`更新式` 三行（L860-L863）、§3.3 约束 2（L228）、§5.8 `rating` 定义（L640） | 已并入第十次变更：段位降为固定胜负分 + 固定分档；`rating` 只在服务端结算事务计算、wasm 不参与、不进 `stateHash` 与双端比对；表二"两端同值"改为"单一实现，只在服务端执行"。 | settled |
| F6-08 | round-05 | PROPOSE FIX | reviews/round-05/step6_comprehension_report.md；§5.2 参数表 `score.table` 行（L510）、§5.1 顶层字段表（L372-L393）、§5.1 `settle` 行（L389） | 已并入第十次变更（与第 1 条同源）：计分表收归 §5.1 `flow.score`（`scoreTable {id, rows[]}` 顶层字段，`score.table` 引用它，`settle` 增 `scoreTableRef` 按 `Settle::LevelUp` 条件必填），参数表引用同一结构。 | settled |
| F6-09 | round-05 | PROPOSE FIX | reviews/round-05/step6_comprehension_report.md；§5.13 表一（L842-L851）、§5.8 `player_stat.placement_left`（L640）、§5.8 `match_record.end_reason`（L642） | 已并入第十次变更（与第 9 条同源）：`end_reason=aborted` 场次既不递减 `placement_left` 也不进胜率分子分母；定级只在 `end_reason≠aborted` 的 `human-ranked` 场次累计到 10 场。 | settled |
| F6-10 | round-05 | PROPOSE FIX | reviews/round-05/step6_comprehension_report.md；§5.6 validate 行（L563）与 publish 行（L565）、§5.8 `ruleset_release` 主键（L630）、§5.8 `ruleset_validation` 主键（L631） | 已并入第十次变更（与第 7 条同源）：publish 入参改为 `{draftId, rev, stage}`；`rev` 与草稿当前 `rev` 不一致、或该 `rev` 非最新 `validated` 时返回 409（复用 `VERSION_CONFLICT`）；两表主键同步。 | settled |
| F6-11 | round-05 | DECLINE | reviews/round-05/step6_comprehension_report.md；定稿草案 §5.1 `levelTable` 行（L383）仍写「取值 0–3…达到 3 则退回并清零」、§5.12 第 9 项（L795）同口径；Nit，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；未改写正文 | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F6-12 | round-05 | DECLINE | reviews/round-05/step6_comprehension_report.md；§5.2 `rng.pick`/`rng.range` 的 `stream` 参数（L514-L515）、§5.12 第 8 项 `rng`（L760）、§5.13 deal 行（L793）；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F6-13 | round-05 | PROPOSE FIX | reviews/round-05/step6_comprehension_report.md；§5.1 `tribute` 行必填列（L386）、§5.1 `wildcard` 行必填列（L383）、§5.1 必填性图例（L395） | 已并入第十次变更（与第 11 条同源）：tribute 必填条件改写为 L2 可判形式（`lifecycle` 含 `tribute` 且引用 `tribute.*` 原语时 `tribute` 必填；`enabled=false` 时只接受 `{enabled:false}`）。 | settled |
| F6-14 | round-05 | PROPOSE FIX | reviews/round-05/step6_comprehension_report.md；§5.7 处置列（L611-L616）与 §5.7 载体映射段（L620） | 已并入第十次变更（与第 12 条同源）：§5.7 增"载体"列，逐码单选 `WS Close code`/`ActionAck.reason`/`HTTP 状态码`（请求级帧另列 `JoinAck.reason`），处置列裸数字改引用该列。 | settled |
| F6-15 | round-05 | DECLINE | reviews/round-05/step6_comprehension_report.md；§10.2 表尾两行（L1364、L1367）、§11.1 `R3`/`R7` 行（L1438、L1442）；Nit，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F6-16 | round-05 | DECLINE | reviews/round-05/step6_comprehension_report.md；定稿草案 §5.1 `wildcard` 行（L386）未标子键必填性与默认值；Nit，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；未改写正文 | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F6-17 | round-05 | DECLINE | reviews/round-05/step6_comprehension_report.md；§5.13「局终止与名次」段（L822）、§5.8 `round_record.players` 说明（L641）；Nit，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F7-01 | round-05 | PROPOSE FIX | reviews/round-05/step7_critic_report.md；§5.1 L403、L410、L414、L416、L454、L456 | 已并入第十次变更：示例 YAML 的 `deck.ranks`/`levelTable.ranks`/`levelTable.initial`/`naturalOrder`/`wildcard.substitute` 点数改为带引号字符串；示例仍须在同一份 L1 上全过。 | settled |
| F7-02 | round-05 | PROPOSE FIX | reviews/round-05/step7_critic_report.md；§5.1 L370、L388；§5.2 L478、L499–L502、L507–L518；§5.10 L727 | 已并入第十次变更：§5.1 新增 `flow` 段（`deal`/`turn`/`score`/`rng`/`assert` 五子对象），逐键给类型/取值/默认值，缺省全取默认值；§5.10 末"不进顶层"复述同步清理。 | settled |
| F7-03 | round-05 | PROPOSE FIX | reviews/round-05/step7_critic_report.md；§5.9 L677、L679；§5.12 L749、L765、L692 | 已并入第十次变更：`SettleResult` 不携带 `view`/`viewHash`；客户端结算后的 `viewHash` 比对只在随后下发的快照/增量帧上进行。 | settled |
| F7-04 | round-05 | PROPOSE FIX | reviews/round-05/step7_critic_report.md；§5.1 L391；§5.9 L673；§5.12 L769；§9.2 L1270；§5.9 L679 | 已并入第十次变更：`viewSchemaVersion` 缓存键改为 `(rulesetId, viewSchemaVersion)` 二元组；后台发布时分配全局 `viewSchemaVersion`（同白名单内容复用同号、禁止两 RuleSet 共用一号），`rulesetId`/`rulesetVersion` 进 `RoomSnapshot`。 | settled |
| F7-05 | round-05 | PROPOSE FIX | reviews/round-05/step7_critic_report.md；§2.1 L130；§5.1 L387、L388；§5.2 L465、L497、L498；§5.14 L879 | 已并入第十次变更：斗地主整体押后 v2；§2.1 措辞改为掼蛋变体配置，S12/G6 验收对象随之改为掼蛋规则集；只为斗地主预留的叫地主/底牌区空洞从 §5.1/§5.14 清除。**用户补充裁决（2026-11-23）**：`Settle::ScoreOnly` 保留 v1 在役变体（它不只服务斗地主，亦是无阵营玩法与 `m0-minimal` 夹具唯一的最小结算变体；§5.1 `settle` 行已恢复两变体并列、§2.4 夹具改走真实 DSL 结算路径），斗地主其余部分仍押 v2。 | settled |
| F7-06 | round-05 | PROPOSE FIX | reviews/round-05/step7_critic_report.md；§5.1 L380、L411–L413；§5.2 L509；§5.13 L725、L826–L828 | 已并入第十次变更：`levelTable.upgrade[]` 元素统一为 `{teamRanks:[u8;2], step:u8}`，双下写 `[1,2]`、其余 `[1,3]`、`[1,4]`，与 §5.2 `combos` 共用同一编码，示例同步。 | settled |
| F7-07 | round-05 | DECLINE | reviews/round-05/step7_critic_report.md；定稿草案 §5.2 `level.pass` 行（L533）仍含 `streakLimit: u8`｜1–9 默认 3、`resetOnFail: bool`；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；未改写正文 | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F7-08 | round-05 | DECLINE | reviews/round-05/step7_critic_report.md；§5.2 L478；§5.1 L377、L378；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F7-09 | round-05 | PROPOSE FIX | reviews/round-05/step7_critic_report.md；§5.6 L565、L566；§5.7 L593–L618；§5.15 L901 | 已并入第十次变更（与第 7 条同源）：§5.7 增 `RS_STAGE_ILLEGAL`（`publish`/`promote` 目标状态非 `validated`/`canary`，或 `stage` 不在允许闭集；处置 409 并返回当前 `stage`）。 | settled |
| F7-10 | round-05 | PROPOSE FIX | reviews/round-05/step7_critic_report.md；§5.1 L386；§5.2 L503–L506；§5.10 L723；§5.13 L803 | 已并入第十次变更（与第 11 条同源）：顶层 `returnPolicy` 作为 `tribute.return` 参数的简写枚举，§5.2 给出逐值映射表。 | settled |
| F7-11 | round-05 | DECLINE | reviews/round-05/step7_critic_report.md；§10.2 L1352、L1356、L1364、L1367、表头 L1346；§11.1 L1438、L1442；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F7-12 | round-05 | PROPOSE FIX | reviews/round-05/step7_critic_report.md；定稿草案 §5.1 `seats` 行（L380）现写「无阵营玩法（队伍数为空）属 v2 预留，v1 不开放」；§5.8 L641、§5.15 L905–L912 | 部分落实：无阵营空值按裁决 4 标 v2 预留（§5.1 `seats` 行）；`ranks` 上界口径未改。 | settled |
| F7-13 | round-05 | PROPOSE FIX | reviews/round-05/step7_critic_report.md；§5.13 表三 L865–L873、L875；§5.8 L640 | 已并入第十次变更（与第 9 条同源）：段位改固定分档后，原表三"阈值锁定前兜底"分支随三表一并删除；定级落位与固定分档映射在 §6.6 结算事务写成显式分支。 | settled |
| F7-14 | round-05 | DECLINE | reviews/round-05/step7_critic_report.md；定稿草案 §5.2 红线（L550）仍写「`PatternId` / `ZoneId` / `ActionId` 是 newtype」；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；未改写正文 | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F7-15 | round-05 | DECLINE | reviews/round-05/step7_critic_report.md；§5.2 L494；§5.1 L446–L447；§5.13 L793、L815、L816；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F7-16 | round-05 | PROPOSE FIX | reviews/round-05/step7_critic_report.md；§5.7 L612、L620；§5.9 L671、L675 | 已并入第十次变更（与第 12 条同源）：座位不一致从 `AUTH_INVALID` 拆出为动作级码 `SEAT_MISMATCH`（写 `ActionAck.reason`、不断连、记指标）；`AUTH_INVALID` 只走 WS Close code。 | settled |
| F7-17 | round-05 | DECLINE | reviews/round-05/step7_critic_report.md；定稿草案 §5.1 `levelTable` 行（L383）、§5.12 第 9 项（L795）值域仍写 0–3；Nit，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；未改写正文 | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F7-18 | round-05 | DECLINE | reviews/round-05/step7_critic_report.md；§5.1 L391（表头 L372）；Nit，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F7-19 | round-05 | PROPOSE FIX | reviews/round-05/step7_critic_report.md；§5.12 L762；§5.13 L822、L830 | 已并入第十次变更（与第 2 条同源）：§5.12 名次重建口径定为 1、2 名由 `finishOrder` 重建，3、4 名按该步 `zones` 当前牌数重建；`finishOrder` + `zones` 两项为名次唯一重建输入。 | settled |
| F8-01 | round-05 | PROPOSE FIX | reviews/round-05/step8_intermediate_zoom_out_report.md；§5.13 段位算法三表（L840–875）、§8.7 评分防刷分行（L1230）、§10.2 R18/R19（L1369–1370）、§5.8 `player_stat`（L640） | 已并入第十次变更：v1 改为固定胜负分 + 固定分档，删 §5.13 段位算法三表与 §8.7 K 衰减规则；R18/R19 降为 v2 项；`rating`/`rank_level` 字段与跨端一致（S9）保留。 | settled |
| F8-02 | round-05 | PROPOSE FIX | reviews/round-05/step8_intermediate_zoom_out_report.md；§10.2 R8 行（L1357）、§10.3 名单约定（L1383）、§10.1 AI 回归层（L1343） | 已并入第十次变更：三条胜率硬断言与 `bot_matchup.txt` 删除，改为"三档各打完一局、不超时、零非法动作"的冒烟；胜率只记录不作门禁，R8 缓解手段"先做配合规则"保留在风险册；AI 胜率断言整体推到 M2。 | settled |
| F8-03 | round-05 | PROPOSE FIX | reviews/round-05/step8_intermediate_zoom_out_report.md；§5.12 `viewHash` 定义（L764–767）、§5.9 `ViewMismatchReport`（L679）、§7.2 `viewhash_mismatch_total`（L1073） | 已并入第十次变更：客户端不重算 `viewHash`，删除 `ViewMismatchReport`；`viewhash_mismatch` 的 P1 指标并入 P0 的服务端自证，只保留服务端 `viewHash` 一套实现。 | settled |
| F8-04 | round-05 | PROPOSE FIX | reviews/round-05/step8_intermediate_zoom_out_report.md；§5.1 `compare`/`tribute`/`settle`/`view` 行（L385–L391）、§5.2 参数表（L493、L506、L508、L513） | 已并入第十次变更：原语参数改为只读顶层，删 `order`/`mode`/`tableRef`/`algorithm` 四个重复键，`level.upgrade` 无参；L2 增"`levelTable` 唯一引用"校验，冲突在发布前拦截。 | settled |
| F8-05 | round-05 | PROPOSE FIX | reviews/round-05/step8_intermediate_zoom_out_report.md；§5.6 `publish` 行与状态机表（L565、L582–591）、§5.8 `ruleset_release` 主键（L630）、`ruleset_validation`（L631） | 已并入第十次变更：release 行只在进入 `canary` 时创建；`draft`/`validated` 由 `ruleset_validation` 聚合派生不单独存列；主键去掉 `rev`、`rev` 降为普通列。 | settled |
| F8-06 | round-05 | PROPOSE FIX | reviews/round-05/step8_intermediate_zoom_out_report.md；§10.1 八层表（L1335–1344）、§10.3 全量集 172 条（L1383）、§2.4 M0/M1 准入清单（L162–163） | 已并入第十次变更：保留 172 条全量测试与每晚全量回归，测试量不按里程碑切片；工期 34～38 周 → 40～44 周（+6 周），M0 第 1–6 周、M1 第 7–16 周不动，M2 第 17–26 周、M3 第 27–36 周、M4 第 37–44 周；理由为保留全量测试与八层全量回归。 | settled |
| F8-07 | round-05 | DECLINE | reviews/round-05/step8_intermediate_zoom_out_report.md；定稿草案 §5.2 轮转行（L494）仍列 `turn.return-to-last`，参数表（L526）仍有该行，§5.10 接风行（L870）仍提它；接风归 `flow.turn.skip-finished.partnerLead` 属裁决 1 成果，但该原语本身未删；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；未改写正文 | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F8-08 | round-05 | PROPOSE FIX | reviews/round-05/step8_intermediate_zoom_out_report.md；§5.8 `settlement_event`（L645）、§6.6 对账第 1 条（L1018）、§7.2 P0 清单（L1090） | 已并入第十次变更（与第 8 条同源）：对账按两本账重写——`settlement_event` 先插留痕，P0 第 3 项改为"死信数 >0"（或 `round_record` 与动作日志重放结果不符）；原建议删表的方案不采纳。 | settled |
| F8-09 | round-05 | PROPOSE FIX | reviews/round-05/step8_intermediate_zoom_out_report.md；§5.6 发布语义段（L576、L580）、§9.4 表后两段（L1295、L1297） | 已并入第十次变更（与第 7 条同源）：发布完整规则只留 §9.4，§5.6 删两段改为一句指针；ramp 取消说明同样只留一处。 | settled |
| F8-10 | round-05 | DECLINE | reviews/round-05/step8_intermediate_zoom_out_report.md；定稿草案 §5.12 第 9 项仍完整重述过 A 阈值规则，未收成「字段名 + 指针」；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；未改写正文 | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F8-11 | round-05 | DECLINE | reviews/round-05/step8_intermediate_zoom_out_report.md；定稿草案 §5.1 `view` 行、§5.16（L945）、§9.2（L1290）仍一律写「只增不改序」；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；未改写正文 | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F8-12 | round-05 | DECLINE | reviews/round-05/step8_intermediate_zoom_out_report.md；定稿草案 §5.2 仍把 `assert.min-players`/`assert.card-count`/`assert.zone-capacity` 列为 v1 原语并给参数表三行（L500、L541–543）；`pattern.joker-bomb`（四王炸）按用户更正保留在 v1，不属本次处置事项；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；未改写正文 | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F8-13 | round-05 | DECLINE | reviews/round-05/step8_intermediate_zoom_out_report.md；§5.8 `refund`（L649）、`external_identity`（L650）、§2.2 支付占位段（L136）、§9.8（L1325）；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F8-14 | round-05 | PROPOSE FIX | reviews/round-05/step8_intermediate_zoom_out_report.md；§5.12 开篇句（L744）与紧随的表（L746–749） | 已并入第十次变更（与第 5 条同源）：§5.12 哈希清单按保留后的两套（`stateHash`/`viewHash`）改写，已删项的表述直接删除。 | settled |
| F8-15 | round-05 | DECLINE | reviews/round-05/step8_intermediate_zoom_out_report.md；§12.2 第七/八/九次变更与"收尾拍板""留痕的意义"（L1513–1530）；Nit，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F8-16 | round-05 | DECLINE | reviews/round-05/step8_intermediate_zoom_out_report.md；§3.3 约束 3（L230）、§5.8 Redis 段（L652）、§6.6 对账段（L1017）、§6.7 邀请码段（L1044）、§10.5（L1400）；Nit，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F9-01 | round-05 | PROPOSE FIX | reviews/round-05/step9_readiness_report.md；§5.1 顶层字段表（L372–394）与 §5.2 原语清单（L460–472） | 已并入第十次变更：§5.1 `flow` 段补 `deal`/`turn`/`score`/`rng` 四字段（必填性、取值、默认值），示例 YAML 同步补齐；补段后示例在同一份 L1 全过且能跑出 L3 终局。 | settled |
| F9-02 | round-05 | PROPOSE FIX | reviews/round-05/step9_readiness_report.md；§5.12「视图编码」（L764–769）、§5.9 `RoomSnapshot.view`（L673）、`SettleResult`（L677） | 已并入第十次变更：§5.12 给出 `view` 逐字段值表（JSON 值类型、键名与顺序、缺值表示、牌 id 编码），作为 `viewSchemaVersion` 的内容；任取一状态按表重编码字节与服务端下发字节完全相等。 | settled |
| F9-03 | round-05 | PROPOSE FIX | reviews/round-05/step9_readiness_report.md；§2.4 第 2 条（L183） | 已并入第十次变更：§2.4/§5.4 写死 `Validation`（= 所跑级别集合 + `Vec<Finding>`）与 `EngineError` 变体清单（至少 IllegalAction/QuotaExceeded/Interpreter…）。 | settled |
| F9-04 | round-05 | PROPOSE FIX | reviews/round-05/step9_readiness_report.md；§5.1 `actions[].kind`（L388）与 §5.9 `SubmitAction.payload` 分型表（L681–686） | 已并入第十次变更：`kind` 闭集收为 `play`/`pass`，`claim`/`declare` 与 `action.claim`/`action.declare` 移出 v1 标 v2 预留；§5.9 `oneof` 每分支均有字段表、无未定义分支；`pattern.joker-bomb`（四王炸）按用户更正保留在 v1。 | settled |
| F9-05 | round-05 | PROPOSE FIX | reviews/round-05/step9_readiness_report.md；§5.4 L2 行（L539）与 §5.7 错误码表（L595–620） | 已并入第十次变更：L2 各定一码 `RS_DECK_COUNT_MISMATCH`/`RS_CAPACITY_INVALID`/`RS_TEAM_COVERAGE_INVALID`；§5.4 L2 每个检查项与 §5.7 错误码一一对应。 | settled |
| F9-06 | round-05 | PROPOSE FIX | reviews/round-05/step9_readiness_report.md；§5.7 `RS_QUOTA_EXCEEDED`（L608）与 §8.6 CPU 炸弹行（L1216） | 已并入第十次变更：4096 候选上限挪到 dry-run 期、归 L3；从 L2 与 `RS_QUOTA_EXCEEDED` 的载入期语义中剥离，计数口径定为单次 `legal_actions` 返回条数的运行期/dry-run 指标。 | settled |
| F9-07 | round-05 | PROPOSE FIX | reviews/round-05/step9_readiness_report.md；§5.12 纳入字段第 1 项（L753–754）与 §9.2 "engine 补丁版本"（L1264） | 已并入第十次变更：版本串移出哈希输入，改为与哈希并列存放的旁挂字段（比对先版本后哈希）；哈希只在同版本内可比，跨版本用（版本, 哈希）二元组判定。 | settled |
| F9-08 | round-05 | PROPOSE FIX | reviews/round-05/step9_readiness_report.md；§2.4 M0 gate 表（L189–192）与 §2.4 M0 允许范围（L162） | 已并入第十次变更：M0 清单钉一份最小夹具 `m0-minimal`（只含发牌、单张出牌、score-only 结算），写明路径与版本号；M0 gate 第 1、4 行与 A16 改为引用它，空仓库按清单可复现同一 gate 结论。 | settled |
| F9-09 | round-05 | PROPOSE FIX | reviews/round-05/step9_readiness_report.md；§5.6 rollback 行（L567）、§5.6 状态机 `rolled_back` 行（L590）、§9.5（L1305–1309） | 已并入第十次变更：回滚入参显式带 `badReleaseId`（或服务端取当前 active 并从候选集排除）；候选集加两条过滤（排除当前 active、排除 `stage=rolled_back` 旧行）；补 `rolled_back → full` 迁移边。 | settled |
| F9-10 | round-05 | DECLINE | reviews/round-05/step9_readiness_report.md；§5.2 `deal.shuffle` 参数行（L478）；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F9-11 | round-05 | DECLINE | reviews/round-05/step9_readiness_report.md；定稿草案 §5.1 `levelTable` 行（L383）、§5.12 第 9 项（L795）仍写值域 0–3、3 落盘口径；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；未改写正文 | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F9-12 | round-05 | PROPOSE FIX | reviews/round-05/step9_readiness_report.md；§5.1 `tribute.returnPolicy`（L386）与 §5.2 `tribute.return` 参数行（L505） | 已并入第十次变更（与第 11 条同源）：`returnPolicy`/`return` 只留一套（顶层保留 `tribute.returnPolicy`、由它派生原语参数）；10 的边界统一为 `under-ten` 一种表述，`any-when-none` 给出判定语句或删除。 | settled |
| F9-13 | round-05 | PROPOSE FIX | reviews/round-05/step9_readiness_report.md；§5.1 示例 YAML 的 `ranks`/`naturalOrder`/`wildcard.substitute`（L403/L414/L416）、紧随其后的 L454 与 L456 | 已并入第十次变更（与第 10 条同源）：示例统一加引号写成字符串字面值（不再保留"裸写、解析前转字符串"的冲突口径）；示例在 L1 上通过/拒绝结论唯一。 | settled |
| F9-14 | round-05 | DECLINE | reviews/round-05/step9_readiness_report.md；定稿草案 §5.12 `legal_actions` 排序键段末句仍写「L1 判该原语不可用于 `legal_actions`」；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；未改写正文 | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |
| F9-15 | round-05 | DECLINE | reviews/round-05/step9_readiness_report.md；§5.9 `RoomSnapshot` 字段（L673）、`PhaseChange` 与 `TurnChangedEvent`（L676/L690）、§6.2 `snapshotReset`（L948）；Minor，不在用户 21 条裁决范围内（该轮裁决覆盖 3 Blocker + 29 Major）；不影响 clean 判定（clean 只按 B/M 计） | 接受现状，未改写正文；复查时点 = round-06-lite（Step9 就绪度单步） | settled |

| F9-01 | round-06-lite | PROPOSE FIX | Major；`reviews/round-06-lite/step9_readiness_report.md`；§5.1 `tribute` 行（389 行）与示例（464 行）：类型列原写 `{enabled, trigger, pairs[], resist}` 不含 `return`，与同段正文「三键收归 `tribute.return`」及示例 `return: {ceiling, count, fallback}` 矛盾；按 556 行 `deny_unknown_fields` 与 502 行未知键规则会被 L1 以未知键拒绝，撞 484 行「示例过不了自己定的校验即视为设计缺陷」与 §2.4 M0 gate「非法结构不可构造」（196 行） | 已改 §5.1 `tribute` 行：类型列补 `return`（同段补 `pay`/`firstRound` 承载位），并写明 `enabled=true` 时 `return` 三键必填、缺任一键即 L1 `RS_SCHEMA_INVALID`；属补缺类 Major，按用户裁决「补缺类 Major 修完即视为通过」结 | settled |
| F9-02 | round-06-lite | PROPOSE FIX | Major；`reviews/round-06-lite/step9_readiness_report.md`；§5.1 `flow` 表 403–404 行、§5.2 506–508 行、§2.4 187 行：`flow.deal` 只有 `perSeat`/`reveal`，而 `deal.shuffle` 的 `zone` 必填，RuleSet 无处声明发牌落点，`m0-minimal` 只能自造键（被 L1 拒）或把 `hand` 硬编码进引擎（文档未授权） | §5.1 `flow.deal` 增 `zone: ZoneId`（缺省取唯一 private 区，多私有区未显式声明则 L1 `RS_SCHEMA_INVALID`），`perSeat` 不整除的默认值口径与 `reveal` 语义写清；§5.2 分类表与参数表把 `deal.draw`/`deal.reveal` 标 v1 未启用，并写明理由（v1 一次性发牌、观战为回放式、无中场抽牌/翻牌需求）；属补缺类 Major | settled |
| F9-03 | round-06-lite | PROPOSE FIX | Major；`reviews/round-06-lite/step9_readiness_report.md`；§5.2 级牌行（496）与参数行（533）、§1.4 S8（68 行）、S11（71 行）：`level.pass` 三键与 `level.current.scope` 无顶层承载位，`levelTable` 只承载 `initial`/`ranks`/`upgrade`，S8「过 A 条件可配置切换」在 v1 配不了、S11 两个口径也立不住，实现者只能写死 | 顶层增 `level: {pass:{combos,streakLimit,resetOnFail}, current:{scope}}`（`levelTable` 不动），§5.2 `level.pass`/`level.current` 行补承载位指针，§5.13 过 A 段显式声明「3 局」与 `[[1,2],[1,3]]` 读顶层 `level.pass` 且四条口径原文不变；`streakLimit` 收敛为 1–3（上界与 `aFailStreak` 冻结值域 0–3 同源，>3 须另走 EGM 裁决）；属补缺类 Major | settled |
| F9-04 | round-06-lite | DECLINE | Minor；`reviews/round-06-lite/step9_readiness_report.md`；§5.2 527、528、539、541 行；§5.1 411–413 行：`assert.cardCount`↔`expected`、`zoneCapacity`↔`zone` 键名差异属风格项 | 同批已落地：§5.1 `flow` 子对象表后新增「`flow` 键与原语字段映射表」（`flow.deal.zone`↔`deal.shuffle.zone` 等），`tribute.pay`/`tribute.firstRound` 顶层承载位补齐、§5.2 对应行加承载位指针，`rng.range` 标 v1 未启用；字段名不改，靠映射表对齐。裁决按用户口径记 `DECLINE`、不再回改；复查时点 M0 末第 6 周。 | settled |
| F9-05 | round-06-lite | DECLINE | Minor；`reviews/round-06-lite/step9_readiness_report.md`；§5.1 407 行、§5.2 525 行、§5.10 762 行：接风承载位三处说法已随 §5.1 修订统一为 `flow.turn.partnerLead`（旧路径名 `flow.turn.skip-finished` 已删，§5.2 参数表与 §5.10 接风行同口径） | 同批已落地：接风三处说法统一为顶层 `flow.turn.partnerLead`（§5.1 该键行 / §5.2 `turn.skip-finished` 参数行 / §5.10 接风行），不存在的 `flow.turn.skip-finished` 路径写法已删。裁决 `DECLINE`、不再回改；复查时点 M0 末第 6 周。 | settled |
| F9-06 | round-06-lite | DECLINE | Minor；`reviews/round-06-lite/step9_readiness_report.md`；§5.2 参数表 536–542 行；§12.2 1551 行：参数表空行导致的表头断裂与第十次变更行单列属排版项，不影响字段承载与实现判读 | 同批已落地：§5.2 参数表空行删除、`view.project` 至 `assert.zone-capacity` 六行并回表体；§12.2 变更表补表头、「第十次变更」行归位。裁决 `DECLINE`、不再回改；复查时点 M0 末第 6 周。 | settled |
| F9-07 | round-06-lite | DECLINE | Minor；`reviews/round-06-lite/step9_readiness_report.md`；§5.4 L2（565 行）；§5.7 640–641 行：L2 两项（`seats.count` 越界、总张数 ≤ 各 hand 容量之和）无专属码属错误码粒度选择，既有 `RS_TEAM_COVERAGE_INVALID`/`RS_CAPACITY_INVALID` 可覆盖语义 | 同批已落地：§5.4 L2 行明确 `seats.count` 2–8 范围「已在 L1 判、本级别不重复」；总张数超出各 `hand` 容量之和并入 `RS_DECK_COUNT_MISMATCH` 的触发定义。裁决 `DECLINE`、不再回改；复查时点 M0 末第 6 周。 | settled |
| F9-08 | round-06-lite | DECLINE | Minor；`reviews/round-06-lite/step9_readiness_report.md`；§5.13 895 行；§5.15 927 行；§1.4 S9（69 行）：v1 段位落库口径未定义，但段位属 M3、不阻断 M0 | 同批已落地：§5.13「段位与评分（v1 口径）」补最小口径——胜方 `rating += 1`、负方 `rating -= 1`（初始 0、允许负值），`rating_games += 1`，`rank_level` 恒为初始档 0，`placement_left` 恒 0，排行榜按 `(rating, rating_games)` 降序；分档阈值表仍留 v2。裁决 `DECLINE`、不再回改；复查时点 M0 末第 6 周，M3 开工前复核。 | settled |
| F9-09 | round-06-lite | DECLINE | Minor；`reviews/round-06-lite/step9_readiness_report.md`；§5.4 573 行；§5.6 605 行：`Finding.code` 类型与 `EngineError` 两个变体属实现期编码细节 | 同批已落地：§5.4 定为具名类型 `Finding = {level: Level, code: ErrorCode, severity: Severity, location, message}`，`EngineError` 补 `ZoneConservation`/`ZoneCapacity` 两变体。裁决 `DECLINE`、不再回改；复查时点 M0 末第 6 周。 | settled |
| F9-10 | round-06-lite | DECLINE | Nit；`reviews/round-06-lite/step9_readiness_report.md`；§5.12 786–788 行：`stateHash` 标题「共 10 项」与第 1 项旁挂属计数表述 | 同批已落地：§5.12 标题改为「第 2–10 项共 9 段按固定顺序拼接；第 1 项是旁挂版本字段、不进拼接」。裁决 `DECLINE`、不再回改；复查时点 M0 末第 6 周。 | settled |
| F9-11 | round-06-lite | DECLINE | Nit；`reviews/round-06-lite/step9_readiness_report.md`；§5.12 813 行；§5.13 885 行：`seat.levels` 元素为下标已在 §5.13 明写「序列化、`stateHash` 拼接与双端比较一律按下标」 | 同批已落地：§5.12 编码表 `seat.levels` 注明「元素为 `levelTable.ranks` 的下标，与 `stateHash` 第 2 项同口径，不写牌面键」。裁决 `DECLINE`、不再回改；复查时点 M0 末第 6 周。 | settled |

## 收敛记录

口径：编号按（轮次, Finding）复合键去重——多轮复用同一套 `F{步}-NN` 是常态，不算碰撞；"本轮 clean"按报告判定，不按改完之后的状态判定。

| 轮次 | Blocker | Major | Minor | Nit | 本轮 clean | 备注 |
| --- | --- | --- | --- | --- | --- | --- |
| round-01 | 25 | 87 | 48 | 12 | 否 | 172 条全部 settled，已并入草案（含新增 §5.9–§5.16） |
| round-02 | 9 | 59 | 34 | 5 | 否 | 107 条全部 settled，已并入草案（牌堆/容量、stateHash、级牌按队、协议分型、灰度两档等） |
| round-03 | 6 | 50 | 33 | 2 | 否 | 91 条全部 settled，已并入草案（L2 守恒/容量拆分、lifecycle 四段、jokers=2/108、场终止过 A 或安全上限、双序号、私有区 `(seat, zoneId)`、4096 加载期上限、草稿/发布两套 schema、CPU 仅告警、`TOO_LATE` 入码表、`snapshotReset`、后台九件、段位分流） |
| round-04 | 4 | 31 | 44 | 16 | 否 | 95 条全部 settled（台账 round-04 段）：72 条已并入草案（4 Blocker + 27 Major + 41 Minor/Nit）、10 条本轮核对确认前轮已覆盖、13 条 DECLINE（接受风险 + 记复查时点，见台账「处理」列）；4 条 Blocker：`aFailStreak` 0–2 与「满 3」自相矛盾（F6-01）、一局何时结束与 1–4 名如何产生未定义（F9-01）、`patterns[].params` 无类型 schema（F9-02）、`RoomSnapshot.view` 动态视图无 proto 编码方案（F9-03） |
| round-05 | 3 | 29 | 37 | 10 | 否 | 79 条全部 settled：其中 53 条并入 21 条裁决改写正文（见 §12.2 第十次变更），26 条按 `DECLINE` 记账（15 条 Minor/Nit 与 21 条裁决话题完全不相干；11 条 Minor/Nit 虽与某话题相邻，但具体子问题不在用户裁决范围内、正文未改写），复查时点统一为 round-06-lite；3 个 Blocker 处置摘要：F6-01（`view` 无逐字段 JSON 形态）→ §5.12 字段级编码表 + 牌 id 编码 + 定值向量绑 `viewSchemaVersion`；F9-01（五组原语无声明位）→ §5.1 新增 `flow` 顶层段（deal/turn/score/rng/assert）；F9-02（视图编码未定字段值结构）→ §5.12 逐字段值表绑 `viewSchemaVersion` |
| round-06-lite | 0 | 3 | 6 | 2 | 否 | 仅 Step9 就绪度单步（不重跑 Step5–8）；3 条 Major 均为补缺类（F9-01 / F9-02 / F9-03），修完即视为通过（用户裁决 2026-11-23）；8 条 Minor/Nit 按 DECLINE 记账，复查时点 M0 末第 6 周。**用户裁决：补缺类 Major 修完即视为通过；round-06-lite 的 3 条 Major 均属补缺类。** 8 条 Minor/Nit 的修正已在同批随附落地，但裁决仍记 DECLINE、不再回改（明细见各条处置列）。 |
收敛状态：末尾连续 clean 轮次 0，要求 ≥2；已用 5 轮，上限 5 轮，剩余 0 轮。round-05 `clean=否`，按 2026-11-23 用户放宽后的口径（末轮零 Blocker 且零 Major 即收敛）仍不成立，5 轮上限已用尽，自动化评审停止。用户同日裁决改走轻量验证：只跑 Step9 就绪度单步（`round-06-lite`），收敛口径见本节「裁决已应用」段与「未决问题」第 7 行。round-06-lite（2026-11-23）出 3 条 Major（F9-01/F9-02/F9-03）与 6 Minor + 2 Nit，报告判定 `clean=否`——正是这 3 条 Major 打断了「轻量轮无新 Blocker/Major」的口径；三条均为补字段级改动，已在本轮内全部修复并入正文（§12.2 第十次变更行内的 round-06-lite 补记）并记 `settled`。按 EGM 规则 `clean` 按报告判定、不按改完之后的状态判定。round-06-lite 已跑（0 Blocker / 3 Major）：3 条 Major 属补缺类、已修，按用户裁决「补缺类 Major 修完即视为通过」视为收敛达成；`egm_kit.py check` 仍报「收敛条件未达成：需要连续两轮无 Blocker 且无 Major」——这是工具口径与用户裁决的差异，如实保留；最终生效以 `handoff_boundary.md` 由用户签字为准（已签署：2026-11-23，用户本人）。

**收敛口径调整（2026-11-23 用户裁决）**：因为「连续两轮 clean」与「总轮次 ≤5」在 round-04 结束后已互斥（round-04 `clean=否`，只剩 round-05 一轮，连续 clean 最多只能到 1），用户裁决改为：**末轮（round-05）零 Blocker 且零 Major（`clean=是`），且此前各轮（round-01…04）的全部 Blocker/Major 台账状态均为 `settled`，即视为收敛**。放宽依据与残余风险须在 `handoff_boundary.md` 写明并由用户签字，不得默认为已批准（已签署：2026-11-23，用户本人）。

**裁决已应用（2026-11-23）**：round-05 79 条全部 `settled`：其中 53 条并入 21 条裁决改写正文，26 条按 `DECLINE` 记账（15 条 Minor/Nit 与 21 条裁决话题完全不相干；11 条 Minor/Nit 虽与某话题相邻，但具体子问题不在用户裁决范围内、正文未改写），复查时点统一为 round-06-lite。收敛判定不变——`clean` 按报告判定、本轮修复不计入 clean，round-05 仍为 `clean=否`。用户同日裁决收敛口径：**此前各轮（round-01…05）Blocker/Major 全部 `settled` + 轻量轮（round-06-lite，仅 Step9 就绪度单步）无新 Blocker/Major** 即视为收敛；该口径由用户在 `handoff_boundary.md` 签字后生效（已签署：2026-11-23，用户本人）。

**收敛口径补充裁决（2026-11-23）**：补缺类 Major = 不引入任何新的设计决策、只是把已经裁决过的内容补齐到字段级承载的 Major（round-06-lite 的 F9-01/F9-02/F9-03 均属此类）。凡出现新的设计取舍、新规则、新契约方向，仍必须回用户裁决，不得套用本条。

**补充裁决与追认（2026-11-23，同一轮内补记，不另开轮次）**：

- **`Settle::ScoreOnly` 恢复 v1 在役**：用户认定它不只服务斗地主，是无阵营玩法与 M0 夹具 `m0-minimal` 唯一的最小结算变体。已改 §5.1 `settle` 行（两变体并列）、§2.4 M0 清单第 4 条（夹具改走真实 DSL 结算路径 `settle: {algorithm: score-only}`），并删去「引擎内置最小形态、不走 DSL 变体」的旧注；斗地主其余部分仍押 v2（对应 F7-05 处理列已补记）。
- **§5.10 冻结表字段列改名已追认**：用户追认「冻结表的字段列允许实效化改名，取值与状态逐字不动」——`tribute.returnPolicy` → `tribute.return`（`ceiling`/`count`/`fallback` 三键）这一处改动**不视为违反冻结**；与 HEAD 版逐行 diff 仅此一行不同，取值文字与「定」状态原文未动。
- **工期分段口径已复核确认**：按周次区间落地、各段 +2 周（M0 1–6 / M1 7–16 / M2 17–26 / M3 27–36 / M4 37–44，合计 44），与口述「M2 +2、M3 +4」的差异按区间为准，文档不改。
- **11 条相邻 Minor/Nit 的残渣实证结论**：全文 grep 结果——`0–2`/`0-2` 0 命中（`aFailStreak` 全篇一致为 0–3，属第九次变更冻结值）、`tribute.returnPolicy` 0 残留、`claimKind` 0 残留、`score.table` 仅存于 v2 语境（§5.1 取舍说明与 §5.2 v2 预留）、过 A 规格在 §5.10 / §5.12 第 9 项 / §5.13 结算顺序与过 A 段四处表述一致、`streakLimit`/`resetOnFail`/`turn.return-to-last` 均有定义与引用配套（非断裂引用）。故**无残渣需修**，11 条维持 `DECLINE` + 复查时点 `round-06-lite`。

**M0 实现期口径对齐（2026-11-24，已追认）**：

- 背景：M0 第一批（Cargo workspace 骨架、`§2.4` 四接口锁定、`RuleSetBody` 类型与 L1 校验、`m0-minimal` 与 `guandan-classic` 夹具、三份非法 RuleSet 反例、`stateHash` 九段拼接与 canonical view 编码）落码后，实现端报出 8 处设计文档内部说法冲突或缺口。**这 8 条不是新一轮评审发现，属实现期暴露的文档缺陷**，按 `handoff_boundary.md`「实现期发现设计缺陷只能回 EGM 走变更」处理。
- 处置：主会话逐条给出建议，用户回复**「继续」**、未逐条明示表态，因此按建议记为**暂定执行口径**并落入 §12.2 第十一次变更。
- **如实记录（表态前那一轮）**：本批 8 条当时不得记为「用户已批准」，状态记为 `待追认`。
- **追认结果（2026-11-24）**：用户就该 8 条逐条表态，**8 条全部「确认」（8/8，无一条否决）**，故状态由 `待追认` 转为 **`已追认、生效`**；此前「不得记为已批准」的约束只作用于用户表态之前的那一轮，现已以用户本人的逐条确认为准。
- 8 条摘要（明细见 §12.2 第十一次变更）：①`legal_actions` 返回 `Result<Vec<Action>, EngineError>`；②`streakLimit` 值域统一 1–3；③`flushRank` 插入位惰性校验；④`score-only` 局 `seat.levels` 键不出现（双端同解追认）；⑤`ai.hint` 为 `bool` 开关；⑥`tribute.enabled=false` 时其余子键可省；⑦§5.12 固化长度前缀宽度（计数 `u8`、牌数组与字符串 `u16`）；⑧`State` 承载九段、`CanonicalState` 为 `From<&State>` 单向投影。
- **③ 锚点口径定稿（2026-11-24 用户裁决，已不再是推迟项）**：炸弹大小由张数决定（同点数张数越多越大）、同花顺位次为「大于 5 张炸、小于 6 张炸」——对应 `bombOrder = count-then-rank` 与 `flushRank = above-bomb-5`，两者均为 §5.10 冻结现值，**取值未动**；由此外推：锚点必须按 `primitiveId = pattern.bomb` + `params.count` **语义识别**，不看 `id` 字符串（否则等于用名字约束牌型命名）。锚点缺失 → 拒绝加载、报新码 `RS_FLUSH_ANCHOR_MISSING`，**不降级、不插到「最近位置」**；位次冲突 → 拒绝加载、报新码 `RS_LADDER_CONFLICT`；两码分开报，均为 L1 Blocker，已入 §5.7 全表（码数 25 → 27）。
- **炸弹两级比较补充定稿（2026-11-24 用户裁决）**：`bombOrder` 写成可判定口径——`count-then-rank` = 先比张数（多者大）、张数相同再比点数；`rank-then-count` = 先比点数、相同再比张数。**点数按载入期合成牌力序（`naturalOrder` + `levelInsert`）比较，不是牌面自然序**，故级牌高于 A（4 张级牌 > 4 张 A，但 < 5 张任意牌）；王只在 `pattern.joker-bomb` 中参与比较。§5.10 炸弹序行的「`count-then-rank`：4 张 < 5 张 < … < 8 张；同张数比点数」与原状态「定」**逐字未动**，本次只是把它展开到可判定粒度（§5.1 `compare` 行、§5.13 比较行）。
- 仍未定的项：`levelTable` 在 `level.upgrade`/`settle` 之外的准入检查、`tribute.enabled=true` 时的完整条件必填矩阵、`RS_INTERPRETER_TOO_OLD` 的判定落点（M1 定），均不阻断 M0。

**第十二次变更：纸面推演缺口补齐与随机源固化（2026-11-24，用户逐条裁定）**：

- **触发**：M0 gate 2 纸面推演（`docs/assets/m0-paper-walkthrough.md`，444 行）出 **14 条 schema 缺口 + 4 条校验/执行层欠债**，两类分开记；其中「名次类型参数化」与「升级判定缺 `score-diff` basis 与分值表」判定为**阻断 M1**。另有 PRNG、洗牌、发牌顺序三项设计**从未规定**（N7/N8/N9），而它们会被 §10.3 黄金向量锁死，换算法即全部锚点漂移。
- **用户裁定（2026-11-24，逐条选择，非"继续"式统批）**：① 随机源 →「**BLAKE3(seed‖counter) 派生**」；② 两条阻断 M1 的缺口 →「**两条都现在补**」；③ 交互草图形态 →「**文本 + ASCII 线框**」。
- **已落（明细见 §12.2 第十二次变更）**：(a) 名次类型参数化——`[u8; teamSize]`、名次空间 `1..=seats.count`，`level.pass.combos`／`levelTable.upgrade[].teamRanks`／`tribute.pairs[].payer`·`receiver`／`result.ranks`／`finishOrder` 同口径，§5.13 局终止由"某一队两人均出完"改为"该队**全员**出完"；(b) 升级判定新增 `upgradeBasis: rank-combo \| score-diff`，`score-diff` 配 `rankScores` + `upgradeByDiff`（`step` 恢复取值 **0–3**、`0` 表不升档），两 basis 键集互斥；(c) §5.2 新增「发牌随机源的确定性定义」——`BLAKE3-256(seed_le64 ‖ stream_le32 ‖ counter_le64)` 前 8 字节、`bounded(n)` 拒绝采样、Fisher-Yates 降序、按座位序连续切分、`counter` 含被拒次数、禁止批量/并行预取、`deal.shuffle` 与 `rng.pick` 共用同一序列。
- **§5.10 冻结表的取值与状态逐字未动**：本次只改编码方式（枚举→数值、定长→随规模）与新增可选 basis，未改任何掼蛋取值。
- **押后项（明确不补）**：纸面推演另列的 `flow.turn.firstLead`、`settle.termination` 两个键——M0 期间不加键，局终止仍读 §5.13 正文；属族内变体零代码配置化时才硬的约束。
- **仍未处理**：14 条缺口中的其余 12 条（同座位数族内的 6 条 + 规模相关的 2 条之外的部分）按 gate 处置**留作新原语候选、不进 M0 编码**，M1 开工前逐条裁；4 条非 schema 欠债里的 `tribute` 必填性反向不一致、`bomb.count`/`teamRanks` 值域未接 L1 两项，是实现端修复项（不属设计缺陷），已转入实现批次。


## 第十三次变更：M0 收尾的实测回填与必填性对齐（2026-11-24）

- **触发**：M0 第 3、4 项收尾。§10.5 有两行明文写着「待实测（M0 末第 6 周补）」，本轮补齐；同时实现侧落地 L1 值域闸门时撞上 §5.1 与 §5.13 对 `tribute` 必填性的双口径。
- **性质（重要）**：本次**不含任何新的设计决策**。做的事只有两类——(1) 把 §10.5 标着"待实测"的两行填成实测值；(2) 把 §5.13 的必填性声明对齐到 §5.1 的既有口径（与第十一次变更⑥同源）。因此没有向用户提新选项，也不需要新裁定。
- **实测摘要**：①1500 房间（A4 峰值 ×3 倍余量）常驻状态堆内存 1,065,000 B，710 B/房间；空转 tick CPU 0.803 ns/(房间·tick)，1500 房间 10Hz ≈12.0 µs/s。口径是统计型 `GlobalAlloc` 差值（非 RSS、不含共享 RuleSet 与进程运行时），tick 只做房间级记账、不调 `legal_actions`/`apply`、不含网络 IO 与计时器内核开销 → 记为**地板值**。②wasm（HEAD `061ae60`、默认 release profile、未改 strip/lto）原始 678,604 B、gzip 189,972 B（27.99%），两口径均 ≤1.5MB 目标线；零 import 由"无 import 段"与 Node 空 import 实例化双重确认。
- **实现侧落地的闸门**（不属设计变更，只是把文档已有值域接上）：`pattern.bomb` 4–8（`count: 12` 由静默通过改为拒绝）、六类牌型参数值域、六条原语参数值域、`tribute.pairs` 名次数值域与 `tribute` 必填性。
- **未变**：`§5.10` 冻结表取值与状态逐字未动；`m0-minimal` 锚点 `e09079f1…bedd` / steps 150 / finishOrder `[1,3,2,0]` 逐字未变。
- **仍未收口（照实记）**：L2–L4 未实装（M1 交付）；顶层 `flow.deal.perSeat` 的 1–108 范围未接 L1；`level.pass.streakLimit` 闸门有实现但缺边界/越界用例；`guandan-classic` 基准只能在 M1 签核前重跑（engine 目前只有 `single` 一个牌型）；`SettleResult.result` 仍用 canonical JSON bytes、`reason` 用错误码字符串待评审、跨局 `roomSeq`/`seatSeq` 连续性文档未写死（实现取"都不归零"）。上述前两项已由本表下一块（第十四次变更）与实现批次补完。

## 第十四次变更：`perSeat` 两侧值域对齐（2026-11-24）

- **触发**：M0 收尾补顶层 `flow.deal.perSeat` 的 1–108 值域闸门时（提交 `0d9f308`），实现侧发现同一个量在文档里有两套上界：§5.1 顶层 1–108、§5.2 `deal.shuffle.perSeat` 1–27；另 §5.1 的键名映射表漏了 `flow.deal.perSeat`↔`deal.shuffle.perSeat` 一行。实现侧未自行裁决，按纪律交回主会话。
- **用户裁定（原话）**：「选a」——即主会话列出的**方案 A：把 §5.2 原语侧放宽到 108**（27 作为四座真值仍在域内，对将来 3/5 座扩展更稳）。方案 B（顶层收紧到 27）与方案 C（两边都留、只补映射说明）未被采用。
- **改动**：①§5.2 `deal.shuffle.perSeat` 值域 **1–27 → 1–108**，并写明它与顶层是同一个量（"每座位分得张数"，不是"每轮每人张数"）、四座真值 27 仍落域内、上界放宽理由；②§5.1 键名映射表补 `flow.deal.perSeat`↔`deal.shuffle.perSeat`；③§5.1 顶层值域行补「两侧同量同域 1–108、守恒属 L2」一句。§5.1 与 §5.2 两处断链由此接通。
- **未变**：默认值公式（`deck` 总张数 ÷ `seats.count` 的整除值）、不整除必须显式声明、两份夹具取值、`§5.10` 冻结表取值与状态、「总张数 = 座位数 × `perSeat`」的守恒校验仍归 L2。
- **落码待办（转实现批次）**：原语侧闸门由 1–27 改为 1–108，并把原有用例（若以 28 作越界反证）改成 109；顶层 1–108 闸门与用例（0／109 反证、1／27／108 正例）无需回改。
- **同批收口**：第十三次块列的「顶层 `perSeat` 未接 L1」与「`streakLimit` 缺边界用例」两项已由实现侧补完（`0d9f308`、`5547081`，`cargo test --workspace` 96 通过 / 0 失败，`fmt`/`clippy` 干净，锚点 `e09079f1…bedd` 逐字未变）。

## M0 末 DECLINE 复查结论（2026-11-24，用户「确定通过」）

- **范围**：台账里全部 DECLINE 行 = round-05 的 26 条 + round-06-lite 的 8 条（合计 **34 条存量**，即 `handoff_boundary.md` 口径）+ round-04 的 **13 条**（当时按各自时点记账、未计入存量）。
- **用户裁决（原话）**：「确定通过」——主会话提的三句建议全数通过：① F8-01、F8-09 **结案**（被拒的取舍对象已被第十次变更删除：段位阈值/Elo/K 衰减三张表已删、客户端上报视图哈希通道已删）；② F8-02 **维持结论、改理由**（「34～38 周已拍板」改为「工期已上调 40～44 周」，复查点仍是第 16 周 gate）；③ 其余 **44 条维持原判**（26 条 Minor/Nit 无残留、8 条已落地、10 条取舍至今未被后续变更推翻）。
- **处理口径**：台账原行**不改写、不删行**（`状态` 列仍是 `settled`），复查结论记在本块与 `docs/assets/m0-decline-review.md` 的结论列；「结案」只表示该取舍对象已不存在，不改变任何现行契约。
- **未处理**：本轮只做复查判定，未据此改动任何设计条款或实现代码；若将来某条被改判，仍按 §12.2 变更流程走。

## 第十五次变更：逢人配口径与同花顺可用（2026-11-24）

- **触发**：M1 第一条（引擎牌型全表）落地时，实现侧跑 `guandan-classic` 首局探针，在第 136 步（`turnSeat=3`、领出态、该座位只剩 1 张红桃级牌）因百搭被整手剔除而得到空候选、报 `internal invariant broken`。§5.13「逢人配」行只有一句「可替代除大小王外任意一张牌」，五个判定空白（一手能否用多张、全百搭算什么、`rankKey` 取哪个解、顺子多孔多解取哪个、能否组同花顺）都未定，不补就跑不完一局。
- **用户裁决（原话两段）**：B4 RNG 契约「**改实现，对齐文档**」；B1 逢人配「**多张可用 + 最大解 + 同花顺可用**」。
- **落码设计改动三处**：①§5.13 逢人配行改写为可判定口径——百搭张数不限（含整手全百搭，此时按自身级牌点数使用）；含百搭取「可达解中 `rankKey` 最大者」，`rankKey` 相同再按「真牌点数组合字典序最小」定唯一解（顺子多孔多解同此）；百搭不得替代大小王、`joker-bomb` 不接受百搭；可组同花顺。②§5.10「逢人配能否组同花顺」取值 `false` → **`true`**（本表唯一一处取值变更）。③§5.1 示例 YAML `inStraightFlush` 同步 `true`。
- **B4 属实现对齐、不改文档**：§5.2 的「发牌随机源的确定性定义」（20 字节 `seed_le64‖stream_le32‖counter_le64`、`bounded()` 拒绝采样、Fisher-Yates 降序、按座位序连续切分）是 2026-11-24 用户裁定并固化的口径；实现侧现用的 16 字节 `seed‖counter` + 直接取模须按文档重写。**代价**：`stateHash` 锚点、断线恢复两条路径的哈希、golden 三字段全部重算，重算后由主会话回填 `docs/开发计划.md` §0 与 `index.md`。
- **未动**：`tribute`/`level`/`compare` 各项冻结取值；`pattern.joker-bomb` 无参与炸弹上界 8（G9/G10 仍属六人变体 backlog）；`m0-minimal` 夹具本身。
- **同批实现缺陷（非设计变更）**：`beats` 曾把 `compare.ladder` 当作跨型合法性表，导致对子可压单张、三连对可压顺子；已收敛为「同型比 `patternKey` / 炸弹族内按 ladder / 炸弹压非炸弹 / 其余不可压」四分支并补反证。

## 第十六次变更：打级队口径（B3 裁决，2026-11-24）

- **触发**：M1 实现期 B3（两队级牌不同时，跨队比较该按谁的牌力序）一直 hold。§5.10 只说「每队一个 `levels`」、§5.13 只说级牌高于 A，没写"一局里到底按哪一份序比"，而升级后两队档位必然分叉。
- **用户裁定（原话）**：「首局由系统随机抽一张牌分到谁就由这对先出并且打这对的级牌，后续就是谁赢就打谁的级牌，依次升级直到过 A」。
- **落码设计改动**：①每局只有一份**局级牌** = `levels[attackingTeam]`，牌力序（`naturalOrder` + `levelInsert`）按这一份合成，全场统一、可传递，不必再判比较方向；②`attackingTeam` 在每局 `settle` 结束置为**头游所在队**（"谁赢打谁的级牌"）；场次首局无上局名次，改为 `deal` 完成后用同一 RNG 序列取 `bounded(总张数)` 的牌堆位置、按连续切分映射到持牌座位 → 该座位先出、其所属队即 `attackingTeam`；③`levels` 仍每队各存（各自升档与记账），`aFailStreak` 不动；④新增状态字段 `attackingTeam` 并进 `stateHash` **第 11 项**（段数 9→10），快照字段集同步；⑤删掉原文「v1 固定座位 0 先出」。
- **抽牌口径（已追认）**：用户选 A（抽牌定持有者）并要求**抽牌前置**——先抽一张牌，再洗牌发牌，最后「落到谁就是谁」。落码：`deal.shuffle` **之前**先 `bounded(总张数)` 在冻结牌 id 序上取下标得一张牌（牌不剔出牌堆、正常参与本局），洗牌与按座位序连续切分之后按牌 id 定位持牌座位 → 该座位先出、其队为打级队。**非首局不抽牌、不消耗随机字**。代价：`counter` 消耗序整体前移一个字，全部锚点按最终口径一次性重算。
- **G1 收口**：`m0-gap-backlog.md` 的 G1（首出座位来源无键）由本条关闭（首局抽牌定、后续头游定），不再需要 `flow.turn.firstLead` 键。
- **未动**：§5.10 其余取值、升级档表、过 A 判定（1+2 或 1+3）、`aFailStreak` 阈值 3、`bombOrder`、`flushRank`。

## 第十七次变更：轮子顺恒最小（B5 裁决，2026-11-24）

- **触发**：B5 一直 hold——`A-2-3-4-5`（轮子）的 `rankKey` 取 5 还是 A，直接决定轮子在各队级牌下的强弱。
- **用户裁定（原话）**：「选 a，但是 12345 非同花不管包不包含级牌都是最小牌不用特殊处理」。
  - 第一句确认比较器只用一套序：`rankKey` = 该顺子按 `naturalOrder` + `levelInsert` 的最高一张，不另造一套原始点数序。
  - 第二句补特例：`straight-5` 的轮子**不管含不含级牌都恒为最小**，即不能被 `levelInsert` 提升。
- **落码**：`straight-5` 结构为 `A-2-3-4-5`（含百搭补位成型、含级牌在内）时 `rankKey` 恒取保留值 `0`；`0` 在牌力序里没有对应点数，只给轮子用，其它牌型/点数不得取 0。
  `straight-flush-5` 的 `A-2-3-4-5` **不适用**：同花顺族内仍按 `naturalOrder` + `levelInsert` 顶牌取 `rankKey`，与炸弹的位次只由 `flushRank`（`above-bomb-5`）决定。
- **代价**：`patterns.rs` 的 `rankKey` 计算加一个轮子分支（结构判定在成型之后做，百搭补齐后同样适用）；需补用例：级牌=5 时的轮子、级牌=2 时的轮子、百搭补成轮子、同花顺 `A-2-3-4-5` 的对照（应随级牌变化）。不涉及 `stateHash` 段数，只影响 `lastPlay.patternKey` 与 `legal_actions` 排序。
- **未动**：顺子结构规则、`levelInsert` 合成、`flushRank` 与压制阶梯、`bombOrder`、逢人配取解规则。

## 第十八次变更：三带二进 v1（B2 裁决，2026-11-24）

- **触发**：§5.2 把带牌能力 `pattern.with-attachment` 标 v2 预留（引用即 L1 拒），而 `docs/开发计划.md` 的 M1 行又列三带二——文档内部打架，实现侧只能 hold。
- **用户裁定（原话）**：「三带二进进 v1，掼蛋有三带二，大小判断为 3 张的那张大小同单张一样，跟带的二是什么没关系」。
- **落码**：
  - 新增 v1 原语 `pattern.triple-pair`（无参、只能 `{}`），固定形状 3 张同点 + 1 对 = 5 张；`pattern.with-attachment` 仍留 v2（三带一/四带二）。
  - 牌型 id `triple-pair`；进入 §5.13 牌型行与 §5.1 示例 YAML 的 `patterns` 与 `ladder`（位次 `triple` 之后、`straight-5` 之前）。
  - 比较：`countKey = 5`；`rankKey` = 主牌三张的点数（`naturalOrder` + `levelInsert`，级牌做主牌仍高于 A）；**带的对子不进 `rankKey`**。
  - 覆盖关系：与其它非炸弹非插入型牌型互不可压，炸弹与同花顺按阶梯可压它。
  - 带的对子可以是任意同点数两张（双副牌下王成对亦可），不得是不同点数。
  - 百搭可代主牌或对子任一张，取解沿用「`rankKey` 最大、再真牌字典序最小」。
  - 新增通用消歧：同一手牌可判成多个牌型（含百搭多解）时，取 `compare.ladder` 位次最高者。
- **代价**：`patterns.rs` 需新增识别/枚举分支与 `countKey/rankKey` 计算；用例至少覆盖：压制（三带二压三带二按主牌）、不压（带大对子但主牌小仍输）、跨型不可压、百搭补主牌/补对子、消歧（同时可判顺子时取顺子）。
- **未动**：§5.10 其余 15 行取值、顺子结构、`flushRank`、`bombOrder`、逢人配取解规则。

- **追认（2026-11-24）**：第十八次块里的「同一手牌可判成多个牌型时取 `compare.ladder` 位次最高者」原为主会话推导、标注「待用户追认」；用户已选 **A**，本条即视为用户裁定，不再保留追认标记。同时确认不引入「客户端显式声明牌型」（选项 B），也不取位次最低（选项 C）。

## 第十九次变更：`legal_actions` 只列规范子集（B6 裁决，2026-11-24）

- **触发**：`legal_actions` 每个点数只发一条是既有实现行为，但设计稿没写，无法判定"全列/子集"哪个才对；全列会让候选集爆炸（8 张同点数的对子 28 条、四张炸 70 条）。
- **用户裁定**：「选 B。只列规范子集，最好定义一套组排规范，让服务端一键推荐组牌、提示是否有同花顺等……按照这个逻辑组一套最有牌推荐，用户不同意可以自己自由组牌。」
- **落码（本条只含前者）**：同一 `patternId` + 同一 `patternKey` 只列一条。规范代表选定序：①可达解中 `rankKey` 最大 → ②百搭用量最少 → ③真牌牌 id 升序字典序最小。客户端可用任意结构等价组合出牌，`apply` 按结构复检、不受子集约束。
- **未落**：组牌推荐（整手拆分 + 同花顺提示）的目标函数与常数。用户给的取向：炸弹越大分越高（4→4 … 8→8、王炸 9）、顺子与三带二越大分越高、对子 0 分、单张扣分；求"最优推荐"、允许自由组牌。**待下一条变更定稿**。
- **代价**：实现只需把"取规范解"的既有逻辑写成显式规则并补一条用例（同一 `rankKey` 下百搭用量最少优先）；协议面零改动。

## 第二十次变更：组牌推荐进 DSL（B6 后半，2026-11-24）

- **用户原话**：「选C吧，但是dsl里默认用a的规则」（前置原话：「最好定义一套组排规范，让服务端一键推荐组牌、提示是否有同花顺等；规则可以参考（炸弹越大得分越高【456789】，顺子、三代二越大得分越高，对子不得分，单张扣分）按照这个逻辑组一套最有牌推荐，用户不同意可以自己自由组牌」）。
- **落码**：
  - `ai` 段扩为 `{features[], hint, recommend}`；`recommend = {enabled（默认 true）, weights（全整数 i16，禁浮点）}`，整段省略即默认权重。
  - 新增只读接口 `recommend(&State, Seat) -> Result<Layout, EngineError>`；纯函数、不进 `stateHash`、不改 `legal_actions`、不进判定链，但 native/wasm 必须同解（CI 单列比对）。
  - `Layout = {groups[], score, singleCount, straightFlushCandidates[], hasStraightFlush, disabled}`；同花顺候选独立于最优拆分、含百搭方案。
  - 评分全整数；位次加分 `⌊bonus ×(rankKey−1)/(N−1)⌋`（N = 非王牌点数个数 13；轮子 `rankKey=0` 不拿加分）。
  - 默认权重：`bomb4..8 = 4/5/6/7/8`、`jokerBomb=9`、`straightFlush=6`、`straightBase=4 + bonus2`、`triplePairBase=3 + bonus2`、`plate3Base=3 + bonus1`、`steel2Base=4 + bonus1`、`pair=0`、`single=−1`。
  - tie-break：分数 → 散张少 → 炸弹组总张数多 → `(ladder 位次降, patternKey 降, cards 升)` 字典序 → 枚举序；无随机。
  - 束搜索 `beamWidth=64` 写死引擎；改束宽只重录推荐向量，不影响 `stateHash`。
  - 预算 ≤2ms P99，超预算记 `recommend_cpu_overrun_total`（P2），不判错。
- **已知取舍**：`straightFlush=6` 与 `bomb6=6` 同分，先后由 tie-break（炸弹组总张数多者胜）决定——若你希望同花顺明确高于 6 张炸，把 `straightFlush` 调成 7 即可，不用改算法。
- **未动**：`stateHash` 段集、`legal_actions` 排序键与规范子集、§5.10 冻结表全部取值。

## 第二十一次变更：整手全百搭边界闭合（2026-11-24）

- **触发**：B1 只写了「整手全百搭按自身级牌点数使用」，没写张数如何映射牌型；本副牌百搭仅 2 张，">2 张全百搭"物理不可达，实现侧无从判定，也不敢留隐式 invariant。
- **用户裁定**：「选 A」（即现在就闭合，不等多副牌变体）。
- **落码**：整手全百搭一律按自身点数（当前打级队级牌）取同一 `rankKey`，**张数直接决定牌型**：1 = `single`、2 = `pair`、3 = `triple`、4–8 = `bomb-N`；不得判成顺子/三连对/钢板/三带二/同花顺。该条与 `deck.copies` 无关、多副牌同样适用、不另设上限；张数超出已声明值域（>8 张或未声明该张数炸弹）按 `IllegalAction` 拒，不降级。
- **代价**：识别器加「全部为百搭」分支；补 1–8 张的用例。2 副牌夹具只能覆盖 1–2 张，3 张需 3 副夹具（162 张）或单元级构造——实现侧自行选择，但每条张数必须至少有一条断言。
- **未动**：逢人配张数不限、取解序（`rankKey` 最大 → 百搭用量最少 → 真牌 id 字典序）、`joker-bomb` 不收百搭、`inStraightFlush=true`、§5.10 其余取值。

## 第二十二次变更：局级牌与打级队进视图（2026-11-24）

- **触发**：B3 之后只有打级队的 `levels` 参与牌力序，但白名单只有 `seat.levels`。客户端要渲染"级牌是哪张"必须知道是哪一队、哪一档；让客户端自推会在断线重连/中途加入时推错，且服务端 `viewHash` 自证只比对服务端自己的两侧计算，查不出渲染错。
- **用户裁定**：「选 B」（直接下发 `round.level` + `round.attackingTeam`）。
- **落码**：`view.fields` 写法由三类扩到五类；新增 `round.level`、`round.attackingTeam` 两键（`u8` 单值，无级牌状态与 `score-only` 局不出现）；示例 YAML 按"只增不改序"追加到末尾，`view.schemaVersion` 1→2；字段级编码表加两行；定值向量重算为 169 字节、SHA-256 `36e7bdc6…ab51`（旧 `9e0b756d…cc72` / 129 字节作废）。
- **代价**：所有既有 `viewHash` 值作废（含 M0 材料里记录的定值向量），实现侧必须重算并在 CI 里更新；这是 B3 之后不可避免的一次性重算，本条只是把它显式化。
- **未动**：`stateHash` 段集、`RoomSnapshot` 字段集、zone/`lastPlay` 编码、`seat.levels` 口径。

## 第二十三次变更：跨局序号连续（2026-11-24）

- **触发**：M1「再来一局」gate 会撞上；设计稿只写「两个序号均从 0 起算」，没写第二局怎么算。
- **用户裁定**：「选 A」（连续、不归零）。
- **落码**：`roomSeq`/`seatSeq`/`snapSeq` 在每场（match）内**跨局连续递增**，只有 `matchId` 变化才从 0 起算；局切换由 `SettleResult.roundNo` 与下一局 `DealEvent` 标识（不靠归零）；`ActionRecord` 与 `actions.jsonl` 增 `roundNo: u16` 供回放切段。
- **代价**：`ActionRecord` 结构变化 → `actions.jsonl` 与回放包 schema 加一列，服务端写日志的路径要同步；旧口径「每局归零」作废。
- **未动**：`STALE_SEQ` 判定口径、两个序号的字段分工、重放水位一律 `roomSeq`。

## 第二十四次变更：三类协议载体冻结（2026-11-24）

- **触发**：`SettleResult.result` 编码、`reason` 类型、`rulesetVersion` 载体三项在 M0 backlog 里挂着，实现侧只能留 TODO。
- **用户裁定**：「选 a」（一次性全冻结）。
- **落码**：
  - `SettleResult.result: bytes`，canonical JSON，规则与 §5.12 视图编码同一套；结构同 `round_record.result`（`{winner_team, ranks, points}`），新增字段只能追加在末尾。
  - `ActionAck.reason` / `SettleResult.reason`：ASCII 字符串，取值必须在 §5.7 全表内，表外即 P0 违约；正常时字段不出现。
  - `rulesetVersion`: string，`[A-Za-z0-9._-]`、1–32 字符；只作身份键、禁止按字符串比大小，只用于版本三元组相等判定。
  - `SettleResult` 增可选 `reason?`。
- **代价**：proto 里 `result` 保持 `bytes`（无静态结构），客户端解析依赖 `rulesetVersion`；CI 需加一条"`reason` 必须来自错误码全表"的断言，否则拼错会漏过。
- **未动**：帧集、其余字段、`stateHash`、视图编码、错误码表取值。

## 第二十五次变更：级牌入组牌型只按自身点数位（2026-11-24）

- **触发**：实现侧指出 §5.13 两行互斥——「顺子边界」行说级牌在顺子里按自然点数，「级牌」行又说级牌在单张/对/三张/顺子里高于 A。
- **用户裁定**：级牌参与组牌型时**只有自身点数位，不存在 A 位**（原话：级牌非红配牌组顺子的时候就只有自身点数位的情况不存在 A 位）；顺子永远 5 张、三连对只能 3 对、组牌型最多 6 张。
- **落稿**：
  - 散牌型（单张/对/三张/三带二主牌）仍用合成序，级牌高于 A、低于小王。
  - 组牌型（顺子/三连对/钢板/同花顺）只用自然序，级牌按自身点数；无「当 A」第二解、不额外加权。
  - 两套序只在各自 `patternId` 内比较，跨型只按 `compare.ladder`。
  - 组牌型上限 6 张：顺子 5、`plate-3` 6、`steel-2` 6；炸弹、`joker-bomb`、`triple-pair` 不受限。
  - 轮子顺 `rankKey = 0` 不变；同花顺轮子仍不适用。
- **代价**：含级牌的组牌型由不可达变可达，`guandan-classic` 锚点与基准须在落码后重跑一次（profile 成本结构不受影响）。
- **未动**：合成序算法、炸弹序与 `flushRank`、逢人配取解、§5.10 其余取值、`stateHash` 段集。

## 第二十六次变更：接风口径订正 + 双下名次改按座位方向（2026-11-24）

- **触发**：实现侧报两处待追认——接风行主体写反（写成「队友是最后压牌者」）；双下时 3、4 名原按剩余手牌张数排。
- **用户描述**：「队友出完牌了而且对方都不要 → 接风给另一个队友；有对方接牌则按出牌顺序继续；上游二游走完则头游的下一位对手是末游，其他情况按出完顺序」。
- **裁定**：保留 `afterAllPass: next-player` 作为可选玩法；双下名次选 A（座位方向）。
- **落稿**：
  - 接风 = 出完最后一手牌的本人是最后压牌者、所有仍有牌座位都过 → 其搭档领出；有人压过则接风不成立。
  - 防御分支：搭档亦已出完 → 沿方向的下一个仍有牌座位领出。
  - 新增「全过后领出」判定顺序：接风优先 → 再读 `afterAllPass`（last-player 默认 / next-player 可选）。
  - `turn.return-to-last` 与 `afterAllPass: last-player` 判为同义共存，不再视为冲突，L1 不报错。
  - 双下名次：从头游起沿方向，第一个遇到的未出完座位 = 末游，依次倒排。
  - 禁止用剩余手牌张数排名次（隐藏信息不进判定链、不进视图白名单）。
  - 名次分配不影响 step（`rankCombo=[1,2]` 恒按升级档取）。
- **代价**：若 classic 轨迹含双下或接风，锚点漂移，须重算；`finishOrder` 口径不变。
- **未动**：direction/skipFinished、partnerLead 与 afterAllPass 默认值、升级档、过 A、stateHash 段集。

## 第二十七次变更：`consume-cards` 的 `count > 0` 标 v2 预留（2026-11-24）

- **触发**：参数表只给了 `count: u8` 取 0–8、默认 0，`count > 0` 时消耗哪几张牌从未规定；v1 现存 RuleSet 都没引用该原语。
- **用户裁定**：A —— v1 只允许 `count = 0`。
- **落稿**：`count` 非 0 一律 L1 `RS_SCHEMA_INVALID`；`count > 0` 的「固定消耗 N 张」整段语义标 v2 预留，届时连「哪几张」与 `legal_actions` 候选形态一起定，现在不猜。
- **未动**：`zone` 必填性、`require-legal` 的 `force`/`consume` 默认值、`action.pass`、`stateHash` 段集。

## 第二十八次变更：`recommend` 权重刻度放大到 10（2026-11-24）

- **触发**：用户问「同花顺大于 5 炸小于 6 炸怎么设定」。原默认表 1 分一档，`bomb5=5` 与 `bomb6=6` 之间没有整数位，同花顺只能与 `bomb6` 同分。
- **用户裁定**：A —— 全表 ×10。
- **落稿**：
  - 权重刻度 = 10；表内数字是「基准分 × 10」，引擎按原值比较，`i16` 整数、禁浮点。
  - 默认表：`bomb4..8 = 40/50/60/70/80`、`jokerBomb = 90`、`straightFlush = 55`、`straightBase = 40`、`straightRankBonus = 20`、`triplePairBase = 30`、`triplePairRankBonus = 20`、`plate3Base = 30`、`plate3RankBonus = 10`、`steel2Base = 40`、`steel2RankBonus = 10`、`pair = 0`、`single = −10`。
  - 同花顺严格落在 5 炸与 6 炸之间（50 < 55 < 60），与真实牌力序一致。
  - L1：自定义权重必须显式给全所有键；不校验权重与牌力序的强弱关系。
- **代价**：`Layout.score` 量级 ×10，实现侧默认表与测试期望同步改；不进 `stateHash`。
- **未动**：`Layout` 形状、tie-break、束宽、预算、纯函数定位。

## 第二十九次变更：提示功能复用 `recommend`（2026-11-24）

- **触发**：`ai.hint` 只有类型（bool、默认 false、开关），提示输出什么从未定义；而 `recommend` 是整手拆分、提示是"这一手出哪张"，粒度不同。
- **用户裁定**：A —— 提示直接复用 `recommend`，不新增接口。
- **落稿**：
  - `ai.hint = true` 只表示规则集允许开提示；客户端自行调用 `recommend(state, seat)`，服务端不主动下发、不加帧。
  - 提示只给整手拆分，不理解领出/跟牌上下文，不保证压得过 `lastPlay`；跟牌时客户端在 `legal_actions` 内自行比对。
  - 跟牌态"给一手能压的牌"归到托管 / `crates/ai`；若做 `suggest_action` 另立接口，不与 `recommend` 合并，v1 不做。
- **代价**：无新协议成本；产品上接受"提示可能压不过"的体验缺口，客户端必须用 `legal_actions` 过滤。
- **未动**：`recommend` 签名与 `Layout`、权重刻度、tie-break、束宽预算、`ai.features`、托管策略、`stateHash`。

## 第三十次变更：`legal_actions` 生成路径放开为「同输出重构」（2026-11-24）

- **触发**：bench 两条门禁未过（P99 1265.9µs、容量 ≈102 房）。profile 拆账结论：一次动作 78 原始候选 / 44 去重，但每候选跑 14 个牌型定义识别，`ladder_position` 1106 次 × 498ns = 519.7µs（占 enumerate 56%）；全叠加后 P99 地板 626–671µs、容量地板 214–250 房；1500 房要求 lead ≤ 59.15µs → 组合枚举行不通。
- **用户裁定**：B —— 候选生成改为按牌型解析构造；A 中唯一确定有用的一项（载入期缓存合成阶梯）作为附带。
- **落稿**：
  - 生成路径不受设计约束：组合枚举或解析构造均可，允许缓存阶梯与 `Groups`。
  - 输出必须逐条相同（候选集合、`patternId`/`patternKey`/`cards`、顺序）；差分测试锁等价（随机抽样 × 4 座位态 × 领出/跟牌 × 边界手牌集）。
  - 输出有差异即视为语义变更，须回 EGM 重裁并重算锚点，禁止以性能名义改口径。
  - 缓存与构造不得改 `stateHash` 段集与取值。
- **代价**：`enumerate` 重写，百搭多解/级牌组牌/轮子特例/`triple-pair` 需在构造式重新表达。
- **未动**：消歧规则、级牌组牌序、轮子 `rankKey=0`、6 张上限、`triple-pair` 主牌口径、规范子集选定序、4096 闸门、锚点。

## 第三十一次变更：`roundNo` 的推进点定在 `deal`（2026-11-24）

- **触发**：第二十三次变更只说换局靠 `SettleResult.roundNo` 与 `DealEvent` 判，未写谁负责推进；而这决定三处一致性（快照、结算帧、动作记录）。
- **用户裁定**：B —— 下一局 `deal` 时才 `+1`。
- **落稿**：
  - `roundNo` 只在 `deal` 时 `+1`，`settle` 不改；空窗期语义为「第 N 局已结算、第 N+1 局未开始」，靠 `phase = settle` 判。
  - 快照 = 当前正在打的局号；`SettleResult.roundNo` = 刚结束的局（与本局快照、本局动作记录一致，不存在差 1）；`ActionRecord.roundNo` = 动作发生时局号。
  - 首局 `roundNo = 1`，只换场重来。
  - 选项 A（`settle` 末尾 +1）作废。
- **代价**：客户端需自行 `+1`；空窗期断线要读 `phase`。
- **未动**：序号跨局连续、`STALE_SEQ`、`settlementId` 构成、库侧 `round_no`、`stateHash`。

## 第三十二次变更：`RoomSnapshot` 增 `roundNo`（2026-11-24）

- **触发**：第三十一次变更以「空窗期快照 `roundNo` 仍为已结束那局」为前提，但 `RoomSnapshot` 字段表里没有 `roundNo`；`snapshotReset=true` 时客户端拿不到局号。
- **用户裁定**：A —— 加进快照。
- **落稿**：
  - `RoomSnapshot` 字段序：`matchId, seat, roundNo, rulesetId, rulesetVersion, ...`。
  - 取值 = `State.roundNo`（`deal` 才 +1）；空窗期为已结束那局；不进 `stateHash`。
  - 快照头字段、不属于 `view` 白名单，不触发 `viewSchemaVersion` 升版（仍为 2）。
  - 客户端据 `roundNo + phase` 判断局状态，不依赖增量事件推断。
- **未动**：其余快照字段、`view` 编码与白名单、`viewHash`/`viewSchemaVersion` 口径、`stateHash` 与锚点。

## 第三十三次变更：牌型判断器组合化 `pattern.compose`（2026-11-24）

- **触发**：用户提问「有没有现成的 DSL 规则引擎 crate，用可配参数的执行器 + 判断器分派，扩展性和复用性会更好」。
- **排查结论（写进台账备查）**：
  - crates.io 上的通用引擎全是业务规则引擎（`zen-engine`〔GoRules JDM〕、`rust-rule-engine`〔RETE + GRL〕、`fast-decision`〔JSON 条件树〕），语义是「事实匹配条件 → 触发动作」，做不了「手牌组合枚举 + 牌力全序比较」；
  - `world_rules` 声称含掼蛋/斗地主等 7 种扑克，但定位是「规则条文 + 示例算法知识库」，非权威判定内核，且无确定性与性能门禁；
  - 通用 RETE 引擎撞三条硬约束：`HashMap` 迭代序破确定性、每动作重匹配破 59.15µs 预算（1500 房反推）、依赖引入破 wasm 零 import 与包体门禁。
- **用户裁定**：把判断器拆成可组合的小 predicate，牌型 = predicate 组合 + 参数。
- **落稿**：
  - 新增组合式原语 `pattern.compose`，参数 `{shape, attach?, sameSuit?, maxCards, wheel?, wildcardAllowed?}`；
  - 判断器闭集五条：`rank.same` / `rank.contiguous` / `suit.same` / `joker.only` / `attach`；组合只允许「与」，无 `or`/`not`/变量/循环/表达式；
  - 现有 8 个牌型原语定为 `pattern.compose` 的**预置形状**，同一套 `ShapePlan`，判定结果逐条等价；掼蛋基线不迁移写法；
  - 身份仍由 `patterns[].id` 给，不允许匿名牌型；同一 RuleSet 内规范化形状重复即 L1 `RS_SCHEMA_INVALID`（不新增错误码）；
  - `maxCards` 必填（2–20）取代引擎写死的「组牌型最长 6 张」；掼蛋基线取 6；
  - §5.12 新增「载入期编译 `ShapePlan`」段，规定**实现顺序**：先 `enum-path-rewrite`，再组合化，不得并行改同一块代码。
- **未动**：§5.10 15 行取值、14 个 `patternId` 与 `patternKey` 口径、级牌组牌序、轮子特例、`triple-pair` 主牌口径、`legal_actions` 排序键与规范子集、消歧规则、`stateHash` 段集与锚点、错误码全表、协议与视图。
- **代价**：判定内核多一层载入期编译产物，须补「预置形状 vs `compose` 等价性」差分测试；斗地主仍缺阶段扩展（`lifecycle` 硬编码四段）、底牌与叫地主动作，属另一批。

## 第三十四次变更：阶段编号与阶段顺序解耦（2026-11-24）

- **触发**：用户问「斗地主真正被堵住的不是牌型，是阶段——`lifecycle` 仍是硬编码四段；能否提取一个判断器/组合」。
- **判定**：阶段不是判断器（判牌型是纯函数无时序；判阶段是全局状态推进、有时序有副作用），硬套 predicate 组合会混掉两类抽象；但组合在阶段上成立，正确形态是「闭集 `kind` + 数组定序 + 编号定身份」。
- **诊断**：唯一硬编码 = `phase` 用枚举序号当编号，而枚举声明序恰好等于阶段顺序。两件事绑死，中间插一段就整体顺移，`stateHash` 第 2 项、ABI `44..48`、回放、§6.3 与全部锚点一起漂。
- **用户裁定**：A —— 现在只拆这两件事；`bid` 整套竞价语义排 M1 收口之后（批次 `stage-parametric`）。
- **落稿**：
  - `lifecycle` 元素自带 `id: u8`（身份），阶段先后只由数组次序决定；
  - `0..3` 钉为 `deal`/`tribute`/`play`/`settle` 保留值；v1 只允许这四个 `kind`；新阶段从 `4` 起顺延、不重排；
  - §5.12 第 2 项改称「阶段编号 u16」；§5.4 L2 只看 `kind`、不看 `id` 字符串；
  - §6.3 补注脚：转移关系由数组次序决定，加阶段是纯加法，既有哈希与 ABI 取值不变。
- **未动**：v1 四段集合与转移集合、`stateHash` 与锚点、ABI 布局、`RS_PHASE_UNIMPLEMENTED`、牌型与 `pattern.compose`。
- **代价**：实现侧把「枚举 `match` 判阶段」改为「`u8` 编号透传 + `kind` 注解」，内部表示调整、不改协议。斗地主仍缺四关：竞价轮次语义、`action.claim`/`action.declare`、`deal.draw` 与底牌转移、乘算计分。

## 第三十五次变更：局终清空 `lastPlay`（N17，2026-11-24）

- **触发**：实现侧报 N17 —— 局终 `lastPlay` 现取清空 `None`，但设计稿从未定义「清空还是保留最后一墩」，也没定义 `None` 的哈希编码；⑥ 第一批写结算输出必须有定论。
- **用户裁定**：清空成 `None`。
- **落稿**：
  - 清空时机 = `play → settle` 转移成立那一刻；`settle` 全段 `None`；下一局 `deal` 后重新累积。
  - `stateHash` 第 5 项与快照的空值占位：`seat = 0xFF`、`patternId` 空串（u16 前缀 0）、`patternKey = (0,0)`、`cards` 空数组（u16 前缀 0）；`0xFF` 为座位保留值。
  - 空值两种来源（领出态尚无 `lastPlay`、本局已终局）同编码，靠 `phase` 区分。
  - 视图编码：`phase = settle` 期间 `lastPlay` 键不出现。
  - 结算四步不读 `lastPlay`。
- **作废**：保留最后一墩。
- **未动**：结算四步顺序、名次口径、`levels`/`aFailStreak`、`SettleResult` 字段、`stateHash` 段集与锚点。
- **代价**：断线重连落在 `settle → deal` 空窗期时快照不带最后一手，结算弹窗需从本地增量/回放取。

## 第三十六次变更：五条口径批量裁定（2026-11-24）

用户要求「把还有哪些需要拍板的一起问出来」，主会话列齐 5 条，用户逐条选 A。

1. **N18 `score-only` 状态占位**：`levels` 每队取 `levelTable.initial`、`aFailStreak` 全队恒 0，照常进快照与 `stateHash`；不省略段、不用 `0xFF`。段集固定 10 段。作废：整段省略（段数随 RuleSet 变）、`0xFF` 占位。
2. **容量验收口径改整机**：1500 房是整机/集群目标，不是单核目标；单核实测只作标度，整机 = 单核房间数 × 承压物理核数，报告须同时给单核数与折算机型；wasm 口径独立。
3. **再来一局**：第 16 周 gate 只覆盖纯本地 bot 局、客户端直接发起，不进协议、不加 `actions.kind`、不加 `ready` 态；联机发起方留 M2 第 24 周前定。
4. **六人变体 ABI**：ABI v2 定型为四人专用（`finishOrder[4]`），六人走 ABI v3，M1 不动布局。
5. **关闭两键**：`flow.turn.firstLead`、`settle.termination` 正式关闭、不再补键（首出与局终止各有唯一来源）。

- **未动**：§5.10 冻结表、`stateHash` 段集/段数/锚点、ABI 64 字节布局、`settle` 四步、名次口径、`SettleResult` 字段、错误码全表。

## 第三十七次变更：`recommend` 搜索口径重构（2026-11-24）

用户自测外部参考实现（`guandan_rs/src/lib.rs`，掼蛋手牌拆分 DFS + 记忆化）为微秒级，本仓 `recommend` 冷调用为 7–8ms，要求按参考实现形态重构、并明确「不需要考虑这么复杂，降低复杂度」。主会话给出的归因（热态 vs 冷态、单副 9 类标量 vs 双副 14 类 + 花色 + 百搭 + 五级 tie-break 序列）被用户以方案直接取代，按用户方案落稿。

1. **状态表示改计数向量**：15 档（`2..A` 各 0–8、大小王各 0–2）打包成 58 bit `u64`，键即完整向量、不做有损哈希；搜索空间从牌 id 排列坍缩为计数组合。用户口述「3~A + 王 0-4」按引擎牌序落到 `2..A` 13 档（`2` 不得剔除，它可能是级牌）。
2. **搜索改精确 DFS + 记忆化 + 最低位锚定**：每步只枚举含最小非空点数的组；键=计数向量、值=最优分数/手数/首组选择；同一向量只算一次。最优子结构成立，故为闭集内精确最优。**作废** `beamWidth=64` 与「束宽变更视为口径变更」。
3. **`triple-pair` 退出搜索、改后处理贪心**：三带二进搜索会组合爆炸；搜索只出三张与对子，定稿后把点数最小的对子吸收进三张，**仅「手数减 1 且分数不降」**时接受。
4. **`straight-flush-5` 退出搜索、改花色层后处理**：计数层不含花色；对拆出的每个 5 张顺子回原手牌验同花（含百搭代牌），成立则升级为同花顺并按 `straightFlush=55` 计分；`straightFlushCandidates` 仍独立枚举。
5. **模式可选、默认加权**：`ai.recommend.mode` 取 `least-hands` / `weighted`，默认 `weighted`；`least-hands` 下 `score` 作第二判据。
6. **tie-break 五级收敛为三级**：分数 → 手数 → 枚举序最先（`least-hands` 反之）；作废「炸弹组总张数」「`groups` 字典序」两级，理由是其每层全序列克隆/字典序比较是旧实现约 40% 未归因耗时的来源。
7. **性能口径**：主指标改「1000 手随机 27 张平均单次耗时」；`P99 ≤ 2ms` 保留为目标线，超预算只记 P2、不判错。
8. **验证用例**：用户给的一手（炸弹 2×5、炸弹 5×5、顺子 10JQKA、三带二、两对、4 单 = 10 手）落黄金用例。用户裁定例中「三带一(888带3)」按 **`triple-pair`（3+2）** 落，**v1 牌型表不扩张**（拒绝新增 `triple-single`）。

- **代价**：①`layout_digest` 与黄金向量全部作废重录（旧 `10284298271306087631` / 190 分 / 5 组不再有效）；②`Layout` 不再需要「五级 tie-break」的全序列比较，但 `groups` 排序口径保留；③`least-hands` 与 `weighted` 两套期望要各有一组黄金用例；④搜索闭集不含 `triple-pair`/`straight-flush-5`，故「手数」是后处理前的搜索手数 + 后处理合并后的实际手数，需在实现与用例里区分清楚。
- **未动**：`stateHash` 段集与段数、`legal_actions` 枚举与规范子集、`Layout` 字段集（手数 = `groups.len()`）、权重表取值与刻度（第二十八次变更）、提示复用 `recommend` 的关系（第二十九次变更）、`recommend` 不进判定链的定位。

## 已押后（带定夺点，不需要现在答）

- **2026-11-24 牌面实现方案（SVG 模板 vs 位图图集）**：用户裁定「等 M2 牌桌开工时再定」。理由：牌面属客户端表现层、与 `stateHash`/协议/引擎零耦合，M1 不做；何时定 = M2 牌桌开工。
  定之前须带三条约束：PixiJS 8 需 rasterize + `(themeId, themeVersion, dpr, faceSize)` 缓存；级牌高亮/逢人配标记必须是独立叠加层、不得烘进底图；`themeId+themeVersion` 不得并入 `viewSchemaVersion`。
  范围前提不变：v1 只交付深色/浅色两套，不做主题市场与用户自定义皮肤（采用模板生成属实现方式、不扩范围）。已记入 `docs/开发计划.md` M2 段。

## 未决问题（等用户拍板）

| # | 问题 | 需要谁决定 | 状态 |
| --- | --- | --- | --- |
| 1 | §5.10 规则取值表仍有 7 行标 `?`（同花顺插位、进贡配对、还贡、抗贡、升级档、过 A、接风），需逐条确认 | 用户 | 已确认（2026-11-23，7 项取值见 §5.10）；过 A 终稿：连续 3 局未过回起点 2 |
| 2 | U11 商业化起点与版号提报触发条件（具体日期 / 责任人 / 提报批次） | 用户 | open |
| 3 | U12 无版号免费内测是否必须接实名与防沉迷 | 法务（书面答复） | open |
| 4 | manifest.json 的 7 个来源 URL 未获人批准，§4.2 选型事实无法被评审者抓取复核 | 用户 | open |
| 5 | round-05 出 3 个 Blocker 与 29 个 Major，已达 5 轮上限，按用户放宽后的口径仍不收敛，待用户裁决 | 用户 | 已裁决并应用（2026-11-23）；收敛由 round-06-lite 与用户裁决确认，`handoff_boundary.md` 已由用户于 2026-11-23 签署，见第 7 行 |
| 6 | 工期延长幅度已定（2026-11-23 用户拍板）：+6 周，总工期 34～38 周 → **40～44 周**；M0 第 1–6 周、M1 第 7–16 周不动（第 16 周 gate 已于早前拍板），M2 第 17–26 周、M3 第 27–36 周、M4 第 37–44 周；理由是保留 172 条全量测试与八层测试全量回归 | 已定（用户，2026-11-23） | 已定案（closed） |
| 7 | round-06-lite 已跑：0 Blocker / 3 Major / 6 Minor / 2 Nit；3 条 Major 属补缺类已修、8 条按 `DECLINE` 记账；不重跑 Step5–8 | 用户 | 已完成（2026-11-23） |
| 8 | 补缺类 Major 的判定边界（不得用于引入新设计决策）：补缺类 Major = 不引入任何新的设计决策、只是把已经裁决过的内容补齐到字段级承载的 Major（round-06-lite 的 F9-01/F9-02/F9-03 均属此类）；凡出现新的设计取舍、新规则、新契约方向，仍必须回用户裁决，不得套用本条；套用本条的只有补字段级承载类，不含任何新取舍 | — | settled（用户 2026-11-23 裁决） |
| 9 | M0 实现期暴露的 8 条口径对齐（§12.2 第十一次变更）：用户 2026-11-24 逐条表态，8 条全部确认，口径生效 | 用户 | 已追认（closed，2026-11-24，8/8 确认） |
| 10 | M0 gate 2 纸面推演暴露 14 条 schema 缺口（其中 2 条阻断 M1），且 PRNG/洗牌/发牌顺序三项设计从未规定 | 用户 | **已裁（2026-11-24）**：随机源取「BLAKE3(seed‖counter) 派生」、两条阻断项「两条都现在补」、交互草图取「文本 + ASCII 线框」；已落 §12.2 第十二次变更。剩余 12 条缺口留作新原语候选，M1 开工前逐条裁 |

## M3 实现期补充契约（2026-12-02，用户授权补录）

> 本段由用户 2026-12-02 明确指示补录，只登记**实现期新增、设计稿尚未承载**的对外契约；`design_draft.md` 仍然冻结，
> 正式合入仍按 EGM 流程由项目方落笔（拟编入 §12.2 第三十八次变更）。未列出的既有契约一律以设计稿为准。

| 编号 | 主题 | 契约（字段级） | 状态 |
| --- | --- | --- | --- |
| M3-01 | 合规状态接口（U12） | `GET /api/compliance/status`，入参 `playerId`（也可用登录态）；响应 `{verified: bool, minor: bool, dailyMinutesLeft: int}`。`compliance_enabled=false` 时恒 `{true,false,-1}`；打开且 `provider != "stub"` 时 `501 COMPLIANCE_ADAPTER_MISSING`；stub 按档案是否存在给 `verified`；无身份 `401 AUTH_INVALID`。法务书面答复到达后，本接口转为 M3 硬 gate | settled（用户 2026-12-02 授权补录） |
| M3-02 | 指标出口（§7.2 / §7.5） | `GET /metrics`，Prometheus 文本。计数器：`gf_statehash_mismatch_total`、`gf_viewhash_mismatch_total`、`gf_action_illegal_total`、`gf_action_cpu_overrun_total`、`gf_action_quota_exceeded_total`、`gf_room_panic_total`、`gf_room_create_fail_total`、`gf_reconnect_success_total`、`gf_reconnect_fail_total`、`gf_settlement_dead_letter_total`、`gf_ruleset_validation_fail_total`、`gf_replay_export_total`、`gf_canary_illegal_total`、`gf_canary_action_total`、`gf_room_active`；直方图 `gf_action_ack_ms`（le 100/300/500/1000/+Inf）；现场 `gf_statehash_mismatch_info{match_id,seat}` 保留最近 16 条。`GF_METRICS_TOKEN` 非空时要求 `Authorization: Bearer`，留空按开放抓取（用户 2026-12-02 裁定保持开放） | settled（用户 2026-12-02 裁定） |
| M3-03 | 规则源码解析 | `POST /api/admin/rulesets/parse`，入参 `{sourceYaml}` → `{blocks, rulesetId, validation}`；空或超 512KB `RULE_SOURCE_INVALID`、YAML 语法错 `400 RULE_YAML_SYNTAX`、结构错 `422 RULE_YAML_INVALID`；仅 L1/L2，不落草稿、不触发发布。权限同注册（`EditRuleset`） | settled（用户 2026-12-02 授权补录） |
| M3-04 | 对账报表（§6.6 R15） | `GET /api/admin/reconciliation` → `{settlementEvents, roundRecords, deadLettersPending, difference, balanced, generatedAtMs}`；`difference = settlementEvents - roundRecords - deadLettersPending`，0 才 `balanced`；无 PG `503 STORAGE_UNAVAILABLE`。只告警、不冻结 | settled（用户 2026-12-02 授权补录） |
| M3-05 | 客户端摘要字段 | `JoinRoom` 新增 `string client_platform = 5`；可选，只进回放包 `client_summary.json`，不参与任何判定；老客户端留空串 | settled（用户 2026-12-02 授权补录） |
| M3-06 | 回放包字段级口径（§7.7） | `logs.txt`：首行 `match/seed/steps/verified`，随后每步一行 `roomSeq/roundNo/stateHash/action`，按本局 trace 裁剪；`client_summary.json`：`matchId` + `seats[{seat,clientVersion,platform,lastRoomSeq,lastSeatSeq}]`，未上报为空串/0；`manifest.json` 字段沿用 §7.7 | settled（用户 2026-12-02 授权补录） |
| M3-07 | 错误码补录（§5.7 增补） | `COMPLIANCE_ADAPTER_MISSING`（501）、`RULE_SOURCE_INVALID`（400）、`RULE_YAML_SYNTAX`（400）、`RULE_YAML_INVALID`（422）、`RULE_VALIDATION_FAILED`（422）、`RULE_VERSION_EXISTS`（409）、`RULE_GATE_NOT_PASSED`（409）、`DRY_RUN_IN_PROGRESS`（409）、`NOTHING_TO_ROLLBACK`（409）；另含上批 `INVITE_CODE_USED`、`ADMIN_LOGIN_FAILED`、`ADMIN_TOTP_INVALID`、`ADMIN_ACCOUNT_DISABLED`、`ACCOUNT_*`、`LAST_ADMIN_PROTECTED`、`REPLAY_*` | settled（用户 2026-12-02 授权补录） |
| M3-08 | 发布演练与压测口径 | 演练：5 个 invalid 夹具注入注册入口必须 4xx 拒绝，注册表零残留、发布态不变、每次拒绝一条 `ruleset.register_failed`，随后合法夹具可正常注册；压测：S6 动作回执 P99 < 100ms（100/300/500/1000 桶），60s / 20 房 / 2 rps 为基线，strict 模式超预算即失败 | settled（用户 2026-12-02 裁定） |
| M3-09 | 观战页 | `apps/web/replay.html` 离线只读回放 zip，不订阅在线房间、不走 wasm；支持 stored / deflate-raw，`?match=&token=` 可从 `/api/replays/{matchId}` 拉包；CLI 逐步哈希重演仍以 `tools/replay-viewer` 为权威 | settled（用户 2026-12-02 授权补录） |
| M3-10 | 还贡动作协议化与 15 秒兜底 | 受贡方本人选一张牌后提交 `ActionKind.TRIBUTE_RETURN=2` + `TributeReturnPayload{card}` (`SubmitAction` oneof `tribute_return`，编号 8)；可还范围仍为不大于 10 的牌。还贡窗口固定 15 秒，超时由服务端自动还贡：先取点数严格小于 10 的最小单张；没有小于 10 的牌时，取点数最小的「不参与炸弹」牌（同点数在手里不足 4 张，王恒不算），整手均为四张同点才退回最小牌。§5.9 行 730 原「tribute/return 不由玩家提交」对本条不再适用 | settled（用户 2026-12-02 确认） |

**未动**：`design_draft.md` 正文与既有 §12.2 各次变更、§5.7 既有错误码取值、§7.7 既有 manifest 字段、`stateHash` 段集与锚点、ABI 布局、RuleSet schema 既有键（M3-10 对 §5.9 行 730「还贡不由玩家提交」的口径变更以本条为准，正文仍待 EGM 正式合入）。

**代价**：M3-01 在法务答复“要接”后由软接口升级为硬 gate，届时 `compliance_enabled` 默认值需从 `false` 改为 `true` 并补未成年时段限制；M3-02 的开放抓取依赖内网边界，公网部署必须补 `GF_METRICS_TOKEN`。
