// 掼蛋 M1 本地房间 · 表现层
// 牌面 id 编码与引擎一致：`(suit × 13 + rank) × 2 + copy`，suit 0..3 = ♠♥♦♣，rank 0..12 = 2..A；
// 王 id 从 104 起：104/105 小王，106/107 大王（两副牌）。
// 点数标签表，自然序 2→A。**全文件只有这一份点数表**：牌编码的点数段、引擎
// `round.level`（`levelTable.ranks` 的档位下标）都直接拿它当下标取标签；
// 只有跨进主题（deckart `Rank` 编号 1=A、2=2…13=K）时才由 `rankCode()` 转一次。
const RANKS = ['2', '3', '4', '5', '6', '7', '8', '9', '10', 'J', 'Q', 'K', 'A'];
const SUITS = ['♠', '♥', '♦', '♣'];
const JOKER_BASE = 104;
// 横排手牌：一行最多几张，按屏宽取值。宽屏尽量让 27 张铺成一整排（牌只露左上角，
// 既像参考棋牌游戏的大号手牌，也给下半屏的出牌区腾出高度）；窄屏再折两行。
function fanPerRow() {
  const w = window.innerWidth;
  if (w >= 760) return 28;
  if (w >= 520) return 18;
  return 9;
}

function cardLabel(id) {
  if (id >= JOKER_BASE) return id < JOKER_BASE + 2 ? '小王' : '大王';
  const base = Math.floor(id / 2);
  return RANKS[base % 13] + SUITS[Math.floor(base / 13)];
}

function cardFace(id) {
  if (id >= JOKER_BASE) {
    return { rank: id < JOKER_BASE + 2 ? '小' : '大', suit: '王', red: id >= JOKER_BASE + 2, joker: true };
  }
  const base = Math.floor(id / 2);
  const suit = Math.floor(base / 13);
  return { rank: RANKS[base % 13], suit: SUITS[suit], red: suit === 1 || suit === 2, joker: false };
}

// 手牌列序：大王 > 小王 > 级牌 > A > K > … > 3 > 2（级牌从自然序里抽出，与引擎的合成序一致）。
function levelRankIndex() {
  try {
    const lv = room.view(state.humanSeat)['round.level'];
    if (typeof lv === 'number' && lv >= 0 && lv <= 12) return lv;
  } catch { /* 视图不可用时按无级牌处理 */ }
  return -1;
}

/** 本局级牌的点数标签（`'2'`…`'A'`）；无级牌（score-only / 视图缺字段）返回 `null`。 */
function levelRankLabel() {
  const idx = levelRankIndex();
  return idx < 0 ? null : RANKS[idx];
}

/** 点数标签 → deckart `Rank` 编号（1=A、2=2……13=K）；`null` → `0`（不带级牌态）。
 *  只给 `gf_theme_card` 用，业务逻辑一律用标签，不碰这套编号。 */
function rankCode(label) {
  if (!label) return 0;
  if (label === 'A') return 1;
  if (label === 'J') return 11;
  if (label === 'Q') return 12;
  if (label === 'K') return 13;
  return Number(label); // '2'…'10'
}

function rankIndexOf(id) {
  if (id >= JOKER_BASE) return -1;
  return Math.floor(id / 2) % 13;
}

function suitIndexOf(id) {
  if (id >= JOKER_BASE) return id < JOKER_BASE + 2 ? 4 : 5;
  return Math.floor(Math.floor(id / 2) / 13);
}

// 列键越大越靠左；王 1000/999，级牌 998，其余按「去掉级牌后的自然序位次」100+pos。
function columnKey(id, levelRank) {
  if (id >= JOKER_BASE) return id >= JOKER_BASE + 2 ? 1000 : 999;
  const r = rankIndexOf(id);
  if (RANKS[r] === levelRank) return 998;
  let pos = 0;
  for (let i = 0; i < 13; i += 1) {
    if (RANKS[i] === levelRank) continue;
    if (i === r) return 100 + pos;
    pos += 1;
  }
  return 100;
}

function levelLabel(idx) {
  if (typeof idx !== 'number' || idx < 0) return '—';
  return RANKS[idx] ?? `${idx}`;
}


// ---------- IndexedDB 存档（只存动作日志 + 场次元信息） ----------

const DB_NAME = 'guandan-m1';
const STORE_MATCH = 'matches';
const STORE_ACTION = 'actions';

function openDb() {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(DB_NAME, 1);
    req.onupgradeneeded = () => {
      const db = req.result;
      if (!db.objectStoreNames.contains(STORE_MATCH)) db.createObjectStore(STORE_MATCH, { keyPath: 'matchId' });
      if (!db.objectStoreNames.contains(STORE_ACTION)) db.createObjectStore(STORE_ACTION, { keyPath: ['matchId', 'seq'] });
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

function tx(db, store, mode) {
  return db.transaction(store, mode).objectStore(store);
}

function reqToPromise(req) {
  return new Promise((resolve, reject) => {
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

async function saveMatch(db, match) {
  await reqToPromise(tx(db, STORE_MATCH, 'readwrite').put(match));
}

async function loadMatch(db, matchId) {
  return reqToPromise(tx(db, STORE_MATCH, 'readonly').get(matchId));
}

async function loadActions(db, matchId) {
  // keyPath 是复合键 [matchId, seq]：用 IDBKeyRange 只取本局记录，
  // 不再把整库动作读进 JS 再 filter。
  const range = IDBKeyRange.bound([matchId, 0], [matchId, Number.MAX_SAFE_INTEGER]);
  const acts = await reqToPromise(tx(db, STORE_ACTION, 'readonly').getAll(range));
  return acts.sort((x, y) => x.seq - y.seq);
}

async function clearMatch(db, matchId) {
  const acts = await loadActions(db, matchId);
  const t = db.transaction([STORE_ACTION, STORE_MATCH], 'readwrite');
  for (const a of acts) t.objectStore(STORE_ACTION).delete([a.matchId, a.seq]);
  t.objectStore(STORE_MATCH).delete(matchId);
  await new Promise((resolve, reject) => {
    t.oncomplete = () => resolve();
    t.onerror = () => reject(t.error);
  });
}

// ---------- wasm 房间封装 ----------

let ex = null;
let clockBase = 0;

function now() {
  return Math.round(performance.now() - clockBase);
}

function cstr(ptr) {
  if (!ptr) throw new Error('wasm 返回空指针');
  try {
    const view = new Uint8Array(ex.memory.buffer, ptr);
    let end = 0;
    while (end < view.length && view[end] !== 0) end += 1;
    return new TextDecoder().decode(view.subarray(0, end));
  } finally {
    // 导出字符串的生命周期只到这次解码为止；异常路径也必须归还，避免
    // 一段 wasm 字符串因 decode 抛错而永久留在线性内存里。
    ex.gf_str_free(ptr);
  }
}

function withCards(cards, fn) {
  if (!cards || cards.length === 0) return fn(0, 0);
  const len = cards.length * 2;
  const ptr = ex.gf_alloc(len);
  new Uint16Array(ex.memory.buffer, ptr, cards.length).set(cards);
  try {
    return fn(ptr, cards.length);
  } finally {
    ex.gf_mem_free(ptr, len);
  }
}

// ---------- 牌面主题（gf-deckart 在 wasm 里现场合成） ----------
//
// `.gfdeck` 只装 theme.json + 23 个分层素材；这里解密后逐张要 SVG，与 CLI 输出逐字节一致。
// 加载失败（包损坏 / 签名不符）一律回退到原来的字卡渲染，牌桌不阻塞。

// 默认加载 defaults；联调其它主题用 ?pkg=pkgs/squabby.gfdeck 指定（服务端 /pkgs/ 已映射到 crates/deckart/pkgs）
function safeThemePack(raw) {
  if (!raw) return 'pkgs/defaults.gfdeck';
  // 只允许站内 pkgs/ 下的 .gfdeck，挡住 ?pkg=https://… 与路径穿越。
  if (!/^pkgs\/[A-Za-z0-9._-]+\.gfdeck$/.test(raw)) {
    console.warn(`忽略非法 ?pkg=${raw}`);
    return 'pkgs/defaults.gfdeck';
  }
  return raw;
}
const THEME_PACK_URL = safeThemePack(new URLSearchParams(location.search).get('pkg'));
// 公钥由构建/部署注入 globalThis.GF_THEME_PUBKEY；开发默认密钥只在 localhost/file 下兜底。
const DEV_THEME_PUBKEY = 'd04ab232742bb4ab3a1368bd4615e4e6d0224ab71a016baf8520a332c9778737';
const LOCAL_DEV = location.protocol === 'file:'
  || ['localhost', '127.0.0.1', ''].includes(location.hostname);
const THEME_PUBKEY = globalThis.GF_THEME_PUBKEY || (LOCAL_DEV ? DEV_THEME_PUBKEY : '');
const CODE_SUIT = ['S', 'H', 'D', 'C'];
const CODE_RANK = ['2', '3', '4', '5', '6', '7', '8', '9', '10', 'J', 'Q', 'K', 'A'];

function faceCode(id) {
  if (id >= JOKER_BASE) return id >= JOKER_BASE + 2 ? 'JOKER-B' : 'JOKER-S';
  const base = Math.floor(id / 2);
  return CODE_SUIT[Math.floor(base / 13)] + CODE_RANK[base % 13];
}

function hexToBytes(hex) {
  const out = new Uint8Array(hex.length / 2);
  for (let i = 0; i < out.length; i += 1) out[i] = parseInt(hex.slice(i * 2, i * 2 + 2), 16);
  return out;
}

function withBytes(bytes, fn) {
  const ptr = ex.gf_alloc(bytes.length);
  new Uint8Array(ex.memory.buffer, ptr, bytes.length).set(bytes);
  try {
    return fn(ptr, bytes.length);
  } finally {
    ex.gf_mem_free(ptr, bytes.length);
  }
}

// 主题包可来自 `?pkg=`，签名公钥也可能只是开发密钥；任何进 innerHTML 的 SVG 先净化。
const SVG_TAGS = new Set(['svg','g','path','rect','circle','ellipse','line','polyline','polygon','defs','linearGradient','radialGradient','stop','use','text','tspan','clipPath','mask']);
const SVG_ATTRS = new Set(['viewBox','width','height','x','y','x1','y1','x2','y2','cx','cy','r','rx','ry','d','points','fill','fill-opacity','fill-rule','stroke','stroke-width','stroke-opacity','stroke-linecap','stroke-linejoin','stroke-dasharray','opacity','transform','gradientUnits','gradientTransform','offset','stop-color','stop-opacity','id','href','xlink:href','clip-path','mask','text-anchor','font-size','font-family','font-weight','font-style','dominant-baseline','preserveAspectRatio']);
const SVG_COLOR_ATTRS = new Set(['fill','stroke','stop-color']);
const isHexColor = (v) => typeof v === 'string' && /^#[0-9a-f]{6}$/i.test(v);
const safePaint = (v) => isHexColor(v) || v === 'none' || v === 'currentColor' || v === 'transparent' || /^url\(#[A-Za-z0-9_-]+\)$/.test(v);
function assertSvgNode(node) {
  if (node.nodeType === 3) return;
  if (node.nodeType !== 1) throw new Error('SVG 含不支持节点');
  if (!SVG_TAGS.has(node.tagName)) throw new Error(`SVG 含不安全标签 <${node.tagName}>`);
  Array.from(node.attributes).forEach((a) => {
    const name = a.name;
    if (name.startsWith('on') || name === 'style' || !SVG_ATTRS.has(name)) { node.removeAttribute(name); return; }
    if ((name === 'href' || name === 'xlink:href') && !a.value.trim().startsWith('#')) throw new Error('SVG 只允许 #id 引用');
    if (SVG_COLOR_ATTRS.has(name) && !safePaint(a.value.trim())) throw new Error(`SVG 颜色不安全：${a.value}`);
  });
  Array.from(node.children).forEach(assertSvgNode);
}
function sanitizeSvg(markup) {
  if (typeof markup !== 'string' || !markup.trim()) return null;
  const doc = new DOMParser().parseFromString(markup, 'image/svg+xml');
  if (doc.querySelector('parsererror')) return null;
  const root = doc.documentElement;
  if (!root || root.tagName !== 'svg') return null;
  try {
    assertSvgNode(root);
  } catch (e) {
    log(`牌面 SVG 被拒绝：${e.message}`);
    return null;
  }
  const clean = new XMLSerializer().serializeToString(root);
  if (/<script|<foreignObject|javascript:|on\w+\s*=/i.test(clean)) return null;
  return clean;
}

const theme = {
  loaded: false,
  meta: null,
  cache: new Map(),
  stats: { cards: 0, ms: 0 },

  async load() {
    if (this.loaded || !ex || !ex.gf_theme_load) return this.loaded;
    if (!THEME_PUBKEY) {
      log('未注入主题公钥（globalThis.GF_THEME_PUBKEY），不加载主题包');
      return false;
    }
    try {
      const buf = new Uint8Array(await (await fetch(THEME_PACK_URL)).arrayBuffer());
      const pub = hexToBytes(THEME_PUBKEY);
      const loadTheme = ex.gf_theme_load_verified || ex.gf_theme_load;
      const r = JSON.parse(withBytes(buf, (ptr, len) => withBytes(pub, (pp, plen) => cstr(loadTheme(ptr, len, pp, plen)))));
      if (!r.ok) {
        log(`主题加载失败：${r.error}（回退字卡）`);
        return false;
      }
      this.meta = r;
      this.loaded = true;
      log(`主题 ${r.themeId}@${r.version}「${r.name}」已载入：${r.bytes} 字节、${r.layout}、预览 ${r.preview.length} 张`);
      return true;
    } catch (e) {
      log(`主题加载异常：${e.message}（回退字卡）`);
      return false;
    }
  },

  /** 单张牌面 SVG。`levelRank` 用点数标签（`'2'`…`'A'`，`null` = 不带级牌态），
   *  真正进 wasm 时才由 `rankCode()` 换成主题的 `Rank` 编号；缓存键也用标签。
   *  `cornerPct` 是角标字号百分比，由 deckart 在牌面内部放大点数与花色（不是整张图放大）。 */
  svg(id, levelRank, cornerPct = state.cornerPct) {
    if (!this.loaded) return null;
    // 0 = 主题声明的默认倍率（由 deckart 在牌面内部换算），其余走客户端的合法区间
    const pct = cornerPct === 0 ? 0 : clampCornerPct(cornerPct);
    const key = `${id}@${levelRank ?? '-'}@${pct}`;
    if (this.cache.has(key)) return this.cache.get(key);
    const code = new TextEncoder().encode(faceCode(id));
    const t0 = performance.now();
    const level = rankCode(levelRank);
    const r = JSON.parse(withBytes(code, (ptr, len) => cstr(ex.gf_theme_card(ptr, len, level, pct))));
    this.stats.cards += 1;
    this.stats.ms += performance.now() - t0;
    const svg = r.ok ? sanitizeSvg(r.svg) : null;
    if (!r.ok) this.lastError = r.error;
    this.cache.set(key, svg);
    return svg;
  },
};

const room = {
  create(seedHi, seedLo, humanMask, level) {
    // gf_room_new_level 是新增导出；旧产物没有它时退化为默认 L2。
    let ok;
    if (ex.gf_room_new_level) ok = ex.gf_room_new_level(seedHi, seedLo, humanMask, level);
    else ok = ex.gf_room_new(seedHi, seedLo, humanMask);
    if (ok !== 1) throw new Error('建桌失败');
    if (ex.gf_room_start(BigInt(0)) !== 1) throw new Error('发牌失败');
  },
  step(at) {
    return JSON.parse(cstr(ex.gf_room_step(BigInt(at))));
  },
  submit(seat, at, action) {
    const code = action.tributeReturn ? 2 : action.pass ? 1 : 0;
    return withCards(action.cards ?? [], (ptr, len) =>
      JSON.parse(cstr(ex.gf_room_submit(seat, BigInt(at), code, ptr, len))),
    );
  },
  replay(rec) {
    const code = rec.tributeReturn ? 2 : rec.pass ? 1 : 0;
    return withCards(rec.cards ?? [], (ptr, len) =>
      ex.gf_room_replay_action(rec.seat, code, ptr, len) === 1,
    );
  },
  nextRound(at) {
    return JSON.parse(cstr(ex.gf_room_next_round(BigInt(at)))).kind === 'dealt';
  },
  resumeWindow(at) {
    return ex.gf_room_resume_window(BigInt(at)) === 1;
  },
  view(seat) {
    return JSON.parse(cstr(ex.gf_room_view(seat)));
  },
  hash() {
    return cstr(ex.gf_room_hash());
  },
  meta() {
    return JSON.parse(cstr(ex.gf_room_meta()));
  },
  seats() {
    return JSON.parse(cstr(ex.gf_room_seats())).seats;
  },
  lastRecord() {
    const raw = JSON.parse(cstr(ex.gf_room_last_record()));
    if (!raw) return null;
    return {
      seq: raw.roomSeq,
      roundNo: raw.roundNo,
      seat: raw.seat,
      pass: raw.action.pass,
      tributeReturn: !!raw.action.tributeReturn,
      cards: raw.action.cards ?? [],
    };
  },
  // 当前行动座位的合法动作集（wasm 新增导出；旧产物没有时退化为空表）。
  legal() {
    if (!ex.gf_room_legal) return [];
    return JSON.parse(cstr(ex.gf_room_legal()));
  },
  // 桌面公开信息：相位 / 行动座位 / 连续过牌数 / 双方级牌 / 打级队 / 各家手牌与名次。
  info() {
    if (!ex.gf_room_info) return { phase: 'idle', seats: [], levels: [] };
    return JSON.parse(cstr(ex.gf_room_info()));
  },
  // 预检这组牌能否出（与 submit 同口径）；旧产物没有该导出时返回 null，交给清单兜底。
  canPlay(cards) {
    if (!ex.gf_room_can_play) return null;
    return withCards(cards, (ptr, len) => JSON.parse(cstr(ex.gf_room_can_play(ptr, len))));
  },
  // 一手牌的推荐拆分（`recommend`）：bot 出牌与「组牌建议」共用；旧产物没有该导出时返回 null。
  plan() {
    if (!ex.gf_room_plan) return null;
    try {
      return JSON.parse(cstr(ex.gf_room_plan()));
    } catch {
      return null;
    }
  },
};

// ---------- 页面状态 ----------

const state = {
  db: null,
  matchId: '',
  seedHi: 0x51ed,
  seedLo: 0xa106,
  humanMask: 0b0001,
  humanSeat: 0,
  level: 2,
  recorded: 0,
  selected: new Set(),
  waitingSeat: null,
  deadline: 0,
  running: false,
  phase: 'idle', // idle | tribute | play | settle | ended
  // 本局进贡状态（gf_room_info.tribute）：active / resisted / leader / pending / events
  tribute: null,
  tributeSeen: new Set(),
  tributeQueue: [],
  tributeBusy: false,
  tributeDrain: null,
  speed: 240,
  showIds: false,
  showLog: true,
  lastBySeat: {},
  // 本墩每个座位最近一手（出牌卡片或过牌），用于四方位同时铺牌；新墩开始清空
  trickBySeat: {},
  notice: '',
  noticeTimer: 0,
  hintIdx: 0,
  revealLast: false,
  legalCache: null,
  legalSeq: 0,
  // 手理牌分组：{ cards, patternId, layout: 'left'|'right', suit? }。
  // 只是布局，不动手牌本身；出牌 / 合法性仍走 selected + canPlay。
  arranged: [],
  // 每个花色当前展示到第几个同花顺窗口（多点几次轮换方案）。
  flushCursor: {},
  previewCache: null,
  // 牌面皮肤：true = 用主题包 SVG（wasm 现场合成），false = 原来的 DOM 字卡
  themeSkin: false,
  // 手牌布局：cols（同点数一列纵向叠放，现状）| fan（横排紧叠，露左上角标）
  handStyle: 'cols',
  // 角标字号（百分比）：牌面内部放大点数与花色，100 = 主题原样。
  // 手牌横排时每张只露一条边，靠它把点数顶到能读的大小；设置面板可调。
  // 220 只是主题包没声明 `cornerScale` 时的兜底值，包里有就按包的来（见 startGame）。
  cornerPct: 220,
  // 滑块/URL 有没有被用户显式指定过；没指定时才允许主题包的默认值覆盖上面那个兜底
  cornerPinned: false,
};

/** 角标字号的合法区间（和 deckart 的 CORNER_SCALE_MIN/MAX 对齐，单位百分比）。 */
const CORNER_PCT_MIN = 100;
const CORNER_PCT_MAX = 300;

function clampCornerPct(v) {
  const n = Math.round(Number(v));
  if (!Number.isFinite(n)) return 220;
  return Math.min(CORNER_PCT_MAX, Math.max(CORNER_PCT_MIN, n));
}

/** 把当前角标字号同步到设置面板的滑块与数值（初始化顺序：loadSettings 先跑，URL 覆盖在后）。 */
function syncCornerControl() {
  const slider = el('set-corner');
  if (!slider) return;
  slider.value = String(state.cornerPct);
  el('set-corner-val').textContent = `${state.cornerPct}%`;
}

const el = (id) => document.getElementById(id);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function seedFromQuery() {
  const q = new URLSearchParams(location.search);
  const raw = q.get('seed');
  if (!raw) return false;
  const v = raw.startsWith('0x') ? BigInt(raw) : BigInt('0x' + raw);
  const u = v & ((1n << 64n) - 1n);
  state.seedHi = Number(u >> 32n);
  state.seedLo = Number(u & 0xffffffffn);
  const seat = Number(q.get('seat') ?? 0);
  if (seat >= 0 && seat <= 3) state.humanSeat = seat;
  state.humanMask = 1 << state.humanSeat;
  const level = Number(q.get('level') ?? 3);
  state.level = level === 0 || level === 1 || level === 3 ? level : 2;
  // 实验开关（只走查询参数，不进设置面板）：?theme=1 用主题 SVG 牌面；?hand=fan 手牌横排紧叠
  state.themeSkin = q.get('theme') === '1';
  // 主题牌面只能配横排：44×62 的纵列叠放会把整张牌缩到角标只有 5px（已截图验证糊成白带）。
  // 所以开了主题又没显式给 hand 参数时，默认走 fan。
  const handParam = q.get('hand');
  state.handStyle = handParam === 'fan' || (handParam === null && state.themeSkin) ? 'fan' : 'cols';
  // ?corner=260 覆盖角标字号（好处是截图/联调能给死值，不受本机 localStorage 影响）
  const cornerParam = q.get('corner');
  const storedCorner = localStorage.getItem('guandan-corner-pct');
  state.cornerPinned = cornerParam !== null || storedCorner !== null;
  state.cornerPct = clampCornerPct(cornerParam ?? storedCorner ?? state.cornerPct);
  syncCornerControl();
  return true;
}

function matchIdOf(hi, lo, seat) {
  // 座位是续局指纹的一部分：同一种子换座位就是另一盘牌，不能命中别人/旧座位的存档。
  const s = Number.isInteger(Number(seat)) ? Number(seat) & 0x3 : 0;
  return `web-${hi.toString(16)}${lo.toString(16).padStart(8, '0')}-s${s}`;
}

// ---------- 大厅 ----------

async function showLobby() {
  el('app').classList.add('hidden');
  el('lobby').classList.remove('hidden');
  el('lobby-seed').value = `0x${state.seedHi.toString(16)}${state.seedLo.toString(16).padStart(8, '0')}`;
  el('lobby-seat').value = String(state.humanSeat);
  el('lobby-level').value = String(state.level);
  if (!state.db) state.db = await openDb();
  await refreshLobbyNote();
}

async function refreshLobbyNote() {
  const note = el('lobby-note');
  const btn = el('lobby-resume');
  btn.classList.add('hidden');
  let parsed;
  try {
    parsed = parseSeedInput(el('lobby-seed').value);
  } catch (e) {
    note.textContent = `种子格式不对：${e.message}`;
    return;
  }
  const seat = Number(el('lobby-seat').value);
  const id = matchIdOf(parsed.hi, parsed.lo, seat);
  const saved = await loadMatch(state.db, id);
  const acts = saved ? await loadActions(state.db, id) : [];
  if (saved && acts.length > 0) {
    note.textContent = `该种子 + 座位 ${seat} 有存档：${acts.length} 条动作，第 ${saved.lastRoundNo ?? '?'} 局，点「开始比赛」会自动续局。`;
    btn.classList.remove('hidden');
  } else {
    note.textContent = '该种子 + 座位没有存档，将开新局。';
  }
}

function parseSeedInput(text) {
  const t = text.trim();
  if (!/^(0x)?[0-9a-fA-F]{1,16}$/.test(t)) throw new Error('需要 1–16 位十六进制');
  const v = (t.startsWith('0x') ? BigInt(t) : BigInt('0x' + t)) & ((1n << 64n) - 1n);
  return { hi: Number(v >> 32n), lo: Number(v & 0xffffffffn) };
}

// ---------- 牌桌渲染 ----------

function relSlot(seat) {
  return (seat - state.humanSeat + 4) % 4; // 0 下 / 1 右 / 2 上 / 3 左
}

const RANK_NAMES = ['', '头游', '二游', '三游', '末游'];

// 牌型 id → 中文名（出牌区与日志共用这一套）
const PATTERN_NAMES = {
  single: '单张',
  pair: '对子',
  triple: '三张',
  'triple-pair': '三带二',
  'straight-5': '顺子',
  'plate-3': '三连对',
  'steel-2': '钢板',
  'bomb-4': '四炸',
  'bomb-5': '五炸',
  'bomb-6': '六炸',
  'bomb-7': '七炸',
  'bomb-8': '八炸',
  'straight-flush-5': '同花顺',
  'joker-bomb': '王炸',
};

function patternName(id) {
  return PATTERN_NAMES[id] ?? id;
}

function renderSeats() {
  const seats = room.seats();
  const info = room.info();
  const bySeat = new Map((info.seats ?? []).map((x) => [x.seat, x]));
  for (const s of seats) {
    const box = el(`seat-slot-${relSlot(s.seat)}`);
    if (!box) continue;
    const mine = s.seat === state.humanSeat;
    const ally = s.seat % 2 === state.humanSeat % 2;
    const active = state.waitingSeat === s.seat;
    const si = bySeat.get(s.seat) ?? { hand: 0, rank: 0 };
    const rankName = RANK_NAMES[si.rank] ?? '';
    const last = state.lastBySeat[s.seat];
    box.className = mine
      ? `seat me-seat${active ? ' active' : ''}`
      : `seat slot-${['bottom', 'right', 'top', 'left'][relSlot(s.seat)]}${active ? ' active' : ''}`;
    let tag;
    if (active) tag = `<span class="tag gold">${state.phase === 'tribute' ? '还贡中' : '行动中'}</span>`;
    else if (rankName) tag = `<span class="tag rank">${rankName}</span>`;
    else tag = `<span class="tag">${mine ? '本家' : ally ? '我方' : '对方'}</span>`;
    const body = `${mine ? '本家' : ally ? '我方' : '对方'} · 手牌 ${si.hand} 张` + (!mine && last ? `<br/>最近：${last}` : '');
    // 结算 / 场次结束时把每家剩下的手牌摊在座位上；出完的座位给出明确说明，
    // 不再只剩一个「手牌 0 张」让人误以为还没打完。
    let handHtml = '';
    if (state.phase === 'settle' || state.phase === 'ended') {
      const left = room.view(s.seat).hand?.cards ?? [];
      handHtml = `<div class="seat-cards">${left.length
        ? left.map((id) => miniCardHtml(id)).join('')
        : '<span class="seat-empty">已出完</span>'}</div>`;
    }
    // 进贡 / 还贡结果贴在各自座位旁，整局都保留，不用等下一次日志刷新才看见。
    const tributeHtml = seatTributeHtml(s.seat);
    box.innerHTML = `
      <div class="seat-head">
        <span>座位 ${s.seat} ${mine ? '· 你' : s.human ? '· 玩家' : '· AI'}</span>
        ${tag}
      </div>
      <div class="seat-body">${body}</div>
      ${handHtml}
      ${tributeHtml}
    `;
  }
}

/** 本局进贡 / 还贡牌贴在座位旁：交出方显示「贡 / 还」，收下的一方显示「收贡 / 收还」。 */
function seatTributeHtml(seat) {
  const events = state.tribute?.events ?? [];
  if (events.length === 0) return '';
  const chips = [];
  for (const ev of events) {
    if (ev.from === seat) {
      chips.push(`<span class="tribute-chip ${ev.return ? 'ret' : 'pay'}"><b>${ev.return ? '还' : '贡'}</b>${miniCardHtml(ev.card)}</span>`);
    }
    if (ev.to === seat) {
      chips.push(`<span class="tribute-chip take"><b>${ev.return ? '收还' : '收贡'}</b>${miniCardHtml(ev.card)}</span>`);
    }
  }
  return chips.length ? `<div class="seat-tribute">${chips.join('')}</div>` : '';
}

function renderScoreboard() {
  const info = room.info();
  const levels = info.levels ?? [];
  const myTeam = state.humanSeat % 2;
  const attack = info.attackingTeam;
  const mine = levels[myTeam];
  const theirs = levels[1 - myTeam];
  // 左上角只区分「我方 / 对方」和打级方：文字在上、级牌在下，不再用箭头标当前行动方。
  const side = (team, label, level) => {
    const cls = ['score-side', attack === team ? 'attack' : ''].filter(Boolean).join(' ');
    const hint = attack === team ? '打级方' : '';
    return `<div class="${cls}" title="${hint}"><span class="score-label">${label}</span><b>${levelLabel(level)}</b></div>`;
  };
  el('scoreboard').innerHTML = side(myTeam, '我方', mine) + side(1 - myTeam, '对方', theirs);
}

function miniCardHtml(id) {
  const svg = state.themeSkin ? theme.svg(id, levelRankLabel()) : null;
  if (svg) return `<span class="mini-card themed">${svg}</span>`;
  const f = cardFace(id);
  return `<span class="mini-card${f.red ? ' red' : ''}">${f.rank}${f.suit}</span>`;
}

function renderPlayZones() {
  const v = room.view(state.humanSeat);
  const wrap = el('play-zones');
  const ended = state.phase === 'settle' || state.phase === 'ended';
  // 结算时把出牌区清空：最后一手已经打出去了，不能再钉在牌桌上；
  // 手牌区也已经同步为 0，不会让人误以为牌还在手里。
  const source = ended ? {} : state.trickBySeat;
  if (ended || !v.lastPlay) {
    // 本墩结束 / 还没人出牌 / 已经结算：四个方位一起清空。
    state.trickBySeat = {};
    wrap.innerHTML = '';
    return;
  }
  // 兜底：页面刚恢复、日志里还没补到这一手时，至少把当前压场的一手放出来。
  if (!ended && !source[v.lastPlay.seat]) rememberTrickPlay(v.lastPlay);
  const names = ['你', '右家', '对家', '左家'];
  const parts = [];
  for (let rel = 0; rel < 4; rel += 1) {
    const seat = (state.humanSeat + rel) % 4;
    const ent = source[seat];
    if (!ent) continue;
    const who = names[rel];
    const tag = ent.patternId ? ` · ${patternName(ent.patternId)}` : '';
    let body;
    if (ent.pass) {
      body = '<span class="pass-chip">过</span>';
    } else {
      const cards = [...ent.cards].sort((a, b) => columnKey(b, levelRankLabel()) - columnKey(a, levelRankLabel())
        || suitIndexOf(a) - suitIndexOf(b));
      body = `<div class="last-play">${cards.map((id) => miniCardHtml(id)).join('')}</div>`;
    }
    parts.push(`<div class="play-zone" data-rel="${rel}"><div class="play-who">${who}${tag}</div>${body}</div>`);
  }
  wrap.innerHTML = parts.join('');
}

function renderCenter() {
  const info = room.info();
  const myTurn =
    state.waitingSeat === state.humanSeat &&
    (state.phase === 'play' || state.phase === 'tribute');
  if (state.tributeBusy) el('turn').textContent = '进贡 / 还贡飞牌中…';
  else if (state.phase === 'settle') el('turn').textContent = '本局结算中';
  else if (state.phase === 'ended') el('turn').textContent = '场次已结束';
  else if (state.phase === 'tribute') {
    const pending = tributePending();
    const left = Math.max(0, Math.round(state.deadline - now()));
    if (pending && pending.receiver === state.humanSeat) {
      el('turn').textContent = `轮到你选还贡牌 · 剩 ${left} ms`;
    } else if (pending) {
      el('turn').textContent = `等座位 ${pending.receiver} 还贡`;
    } else {
      el('turn').textContent = '进贡结算中';
    }
  } else if (myTurn) {
    const left = Math.max(0, Math.round(state.deadline - now()));
    el('turn').textContent = `轮到你 · 剩 ${left} ms`;
  } else if (state.waitingSeat === null) {
    el('turn').textContent = '…';
  } else {
    el('turn').textContent = `等座位 ${state.waitingSeat} 行动`;
  }

  const extra = el('table-extra');
  if (state.notice) {
    extra.textContent = state.notice;
    extra.style.color = '#ffb0b0';
  } else if (state.phase === 'tribute') {
    const pending = tributePending();
    const paid = (state.tribute?.events ?? []).filter((e) => !e.return);
    const paidText = paid.length
      ? `进贡：${paid.map((e) => `座位${e.from}→${e.to} ${cardLabel(e.card)}`).join('，')}`
      : (state.tribute?.resisted ? '本局抗贡，手牌不变' : '');
    extra.textContent = [
      paidText,
      pending
        ? `座位 ${pending.receiver} 还一张不大于 10 的牌给座位 ${pending.payer}`
        : '还贡完成，贡牌最大者先出',
    ].filter(Boolean).join(' · ');
    extra.style.color = '';
  } else {
    const team = (state.humanSeat + 2) % 4;
    extra.textContent = `你座位 ${state.humanSeat} · 队友座位 ${team} · 第 ${info.roundNo ?? '?'} 局`;
    extra.style.color = '';
  }
  // 手机竖屏不再把轮次说明钉在牌桌中央，塞进手牌上沿的一条状态里，给四方位出牌让位。
  const compact = el('turn-mobile');
  if (compact) {
    const text = (state.notice ? state.notice : el('turn').textContent)
      .replace(/ · 剩 (\d+) ms/, (_, ms) => ` · ${Math.ceil(Number(ms) / 1000)}s`);
    compact.textContent = text;
    compact.title = text;
  }
}

// 理牌分组只改布局：手牌本身、选中集、合法判定都不受影响。
// 炸弹 / 同花顺这类「一眼要能认出来」的牌型理到最左，其余理到最右。
const SPECIAL_PATTERN = (pid) => pid === 'joker-bomb' || pid.startsWith('bomb-') || pid.startsWith('straight-flush');

function tributeEligibleSet() {
  if (state.phase !== 'tribute' || state.waitingSeat !== state.humanSeat) return new Set();
  const pending = state.tribute?.pending?.[0];
  return new Set((pending?.eligible ?? []).map(Number));
}

function tributePending() {
  return state.tribute?.pending?.[0] ?? null;
}

function cardButton(id, index, myTurn) {
  const f = cardFace(id);
  const eligible = tributeEligibleSet();
  const isTribute = state.phase === 'tribute';
  const canPick = myTurn && (!isTribute || eligible.has(id));
  const b = document.createElement('button');
  b.className = `card${f.red ? ' red' : ''}${f.joker ? ' joker' : ''}${state.selected.has(id) ? ' picked' : ''}${canPick ? '' : ' dim'}${isTribute && eligible.has(id) ? ' returnable' : ''}`;
  b.style.zIndex = String(index + 1);
  b.dataset.cid = String(id);
  const svg = state.themeSkin ? theme.svg(id, levelRankLabel()) : null;
  if (svg) {
    // 整张牌面交给主题：角标、花阵、级牌胶囊、逢人配都在 SVG 里。
    // 王不再额外叠“大王/小王”文字：会压住小丑/国王插画，直接看素材本身区分。
    b.classList.add('themed');
    b.innerHTML = `${svg}${state.showIds ? `<span class="cid">${id}</span>` : ''}`;
  } else {
    b.innerHTML = `<span class="corner"><b>${f.rank}</b><span class="suit">${f.suit}</span></span>${state.showIds ? `<span class="cid">${id}</span>` : ''}`;
  }
  return b;
}

function sortedCards(list) {
  return [...list].sort((a, b) => columnKey(b, levelRankLabel()) - columnKey(a, levelRankLabel())
    || suitIndexOf(a) - suitIndexOf(b) || (a % 2) - (b % 2));
}

function pushColumn(box, ids, myTurn, grouped) {
  const col = document.createElement('div');
  col.className = `hand-col${grouped ? ` grouped group-${grouped.side}` : ''}`;
  if (grouped) {
    col.dataset.group = String(grouped.index);
    col.dataset.cards = ids.join(',');
    col.dataset.pattern = grouped.patternId ?? '';
  }
  sortedCards(ids).forEach((id, i) => col.appendChild(cardButton(id, i, myTurn)));
  box.appendChild(col);
}

function renderHand() {
  const v = room.view(state.humanSeat);
  const cards = [...(v.hand.cards ?? [])];
  const levelRank = levelRankLabel();
  const box = el('hand');
  box.innerHTML = '';
  const myTurn =
    state.waitingSeat === state.humanSeat &&
    (state.phase === 'play' || state.phase === 'tribute');

  // 出完 / 被换局后，理牌组里可能有已经不存在的牌：先剪掉。
  const handSet = new Set(cards);
  state.arranged = state.arranged
    .map((g) => ({ ...g, cards: g.cards.filter((id) => handSet.has(id)) }))
    .filter((g) => g.cards.length > 0);
  const groupedIds = new Set(state.arranged.flatMap((g) => g.cards));

  const left = state.arranged.filter((g) => g.layout === 'left');
  const right = state.arranged.filter((g) => g.layout === 'right');
  const fan = state.handStyle === 'fan';
  box.classList.toggle('fan', fan);
  if (fan) {
    // 横排紧叠：左→右按牌力降序，理牌组仍在两端（只是不再单独框列）。
    // 牌大一号后一行放不下 27 张：按最多 13 张一行折成 1~3 行（手机上也不会挤成一条白带）。
    const ordered = [
      ...left.flatMap((g) => sortedCards(g.cards)),
      ...sortedCards(cards.filter((id) => !groupedIds.has(id))),
      ...right.flatMap((g) => sortedCards(g.cards)),
    ];
    const rows = Math.min(2, Math.max(1, Math.ceil(ordered.length / fanPerRow())));
    const per = Math.ceil(ordered.length / rows);
    let idx = 0;
    for (let r = 0; r < rows; r += 1) {
      const row = document.createElement('div');
      row.className = 'hand-col fan-row';
      for (const id of ordered.slice(r * per, (r + 1) * per)) {
        row.appendChild(cardButton(id, idx, myTurn));
        idx += 1;
      }
      if (row.childElementCount > 0) box.appendChild(row);
    }
  } else {
    left.forEach((g) => pushColumn(box, g.cards, myTurn, { side: 'left', index: state.arranged.indexOf(g), patternId: g.patternId }));

    // 未理的牌仍按同点数一列、列键降序（大王、小王、级牌、A、K…2）。
    const cols = new Map();
    for (const id of cards) {
      if (groupedIds.has(id)) continue;
      const key = columnKey(id, levelRank);
      if (!cols.has(key)) cols.set(key, []);
      cols.get(key).push(id);
    }
    for (const key of [...cols.keys()].sort((a, b) => b - a)) {
      pushColumn(box, cols.get(key), myTurn, null);
    }

    right.forEach((g) => pushColumn(box, g.cards, myTurn, { side: 'right', index: state.arranged.indexOf(g), patternId: g.patternId }));
  }

  el('hand-count').textContent = `手牌 ${cards.length} 张`;
  syncSuitTabs(cards, groupedIds);
  queueHandMetrics();
}

// ---------- 理牌：只调布局，不动手牌 / 选中 / 合法判定 ----------

const SUIT_NAMES = ['♠', '♥', '♦', '♣'];

function flash(msg) {
  state.notice = msg;
  renderCenter();
  clearTimeout(state.noticeTimer);
  state.noticeTimer = setTimeout(() => { state.notice = ''; renderCenter(); }, 2600);
}

// 该花色手牌里所有「5 张连续」的窗口。红配（红桃级牌）不占自然点数，
// 只当百搭补窗口里缺的点数；级牌在顺子里仍按自然点数算，所以只有红桃级牌
// 会被抽出来做补位。王不参与。
function flushWindows(suit, ids) {
  const levelIdx = levelRankIndex();
  const wildIds = levelIdx < 0
    ? []
    : ids.filter((id) => id < JOKER_BASE && suitIndexOf(id) === 1 && rankIndexOf(id) === levelIdx);
  const wildSet = new Set(wildIds);
  const byRank = new Map();
  for (const id of ids) {
    if (id >= JOKER_BASE || wildSet.has(id)) continue;
    if (suitIndexOf(id) !== suit) continue;
    const rank = rankIndexOf(id);
    if (!byRank.has(rank)) byRank.set(rank, []);
    byRank.get(rank).push(id);
  }
  const out = [];
  const addWindow = (start, ranks, wheel = false) => {
    const cards = [];
    let missing = 0;
    for (const rank of ranks) {
      const list = byRank.get(rank);
      if (list && list.length) cards.push(list[0]);
      else missing += 1;
    }
    if (missing > wildIds.length) return;
    const usedWild = wildIds.slice(0, missing);
    out.push({ start, wheel, cards: cards.concat(usedWild), wild: usedWild.length });
  };
  for (let start = 0; start + 4 < 13; start += 1) {
    addWindow(start, Array.from({ length: 5 }, (_, d) => start + d));
  }
  // A-2-3-4-5 轮子：自然序是 12,0,1,2,3，牌力最小，但也是合法同花顺。
  addWindow(12, [12, 0, 1, 2, 3], true);
  // 同一组牌可能同时卡进两个窗口（例如 5♣6♣7♣8♣ + 红配，红配既可当 4
  // 也可当 9）。落到理牌上仍是同一手牌，去重后只留牌力更大的那个窗口。
  const unique = new Map();
  for (const opt of out) {
    const key = opt.cards.slice().sort((a, b) => a - b).join(',');
    const prev = unique.get(key);
    if (!prev || opt.start > prev.start) unique.set(key, opt);
  }
  return [...unique.values()];
}

// 同花顺的本色：跳过红配，取第一张自然牌的花色；整组都是红配时返回 null。
function straightFlushSuit(cards) {
  const levelIdx = levelRankIndex();
  const natural = cards.find((id) => id < JOKER_BASE
    && !(levelIdx >= 0 && suitIndexOf(id) === 1 && rankIndexOf(id) === levelIdx));
  return natural === undefined ? null : suitIndexOf(natural);
}

// 该花色「可用的牌池」：排除其它理牌组，但保留自己这一组（否则高亮会在切换时消失）。
function poolForSuit(cards, suit) {
  const others = new Set(
    state.arranged.filter((g) => g.suit !== suit).flatMap((g) => g.cards),
  );
  return cards.filter((id) => !others.has(id));
}

// 四个花色按钮：能凑出同花顺就高亮，已经理出来的那套再压重一档。
function syncSuitTabs(cards, groupedIds) {
  const myTurn = state.waitingSeat === state.humanSeat;
  for (const btn of document.querySelectorAll('.suit-tabs .suit')) {
    const suit = Number(btn.dataset.suit);
    const opts = flushWindows(suit, poolForSuit(cards, suit));
    btn.classList.toggle('hot', opts.length > 0);
    btn.classList.toggle('active', state.arranged.some((g) => g.suit === suit));
    btn.disabled = !myTurn || opts.length === 0;
    btn.title = opts.length
      ? `${SUIT_NAMES[suit]} 可凑 ${opts.length} 种同花顺${opts.some((o) => o.wild) ? '（红配补位）' : ''}（可反复点击切换）`
      : `${SUIT_NAMES[suit]} 凑不出同花顺`;
  }
}

// 点花色：在「该花色所有同花顺窗口」里循环切换，只保留最后选中的那套。
function cycleFlush(suit) {
  if (state.waitingSeat !== state.humanSeat) {
    flash('轮到你时才能理同花顺');
    return;
  }
  const cards = [...(room.view(state.humanSeat).hand.cards ?? [])];
  const opts = flushWindows(suit, poolForSuit(cards, suit));
  if (opts.length === 0) {
    flash(`${SUIT_NAMES[suit]} 凑不出同花顺`);
    return;
  }
  const cur = state.flushCursor?.[suit] ?? -1;
  const idx = (cur + 1) % opts.length;
  state.flushCursor = { ...(state.flushCursor ?? {}), [suit]: idx };
  const pick = opts[idx];
  state.arranged = state.arranged.filter((g) => g.suit !== suit);
  state.arranged.push({
    cards: pick.cards.slice(),
    patternId: 'straight-flush-5',
    layout: 'left',
    suit,
  });
  state.selected.clear();
  renderHand();
  renderActions();
  const wild = pick.wild ? `（红配代 ${pick.wild} 张）` : '';
  flash(`${SUIT_NAMES[suit]} 同花顺方案 ${idx + 1}/${opts.length}${wild}`);
}

// 「理成一列」：只认牌型，不看压不压得住；炸弹 / 同花理到最左，其余理到最右。
function arrangeSelection() {
  if (state.waitingSeat !== state.humanSeat) {
    flash('轮到你时才能理牌');
    return;
  }
  if (state.selected.size === 0) {
    flash('先选中要理的牌型');
    return;
  }
  const cards = [...state.selected].sort((a, b) => a - b);
  const pre = room.canPlay(cards);
  const pid = pre?.patternId ?? '';
  if (!pid) {
    flash('选中的牌凑不成牌型，理不了');
    return;
  }
  const suit = pid.startsWith('straight-flush') ? straightFlushSuit(cards) : null;
  state.arranged = state.arranged.filter((g) => g.cards.slice().sort((a, b) => a - b).join(',') !== cards.join(','));
  state.arranged.push({ cards, patternId: pid, layout: SPECIAL_PATTERN(pid) ? 'left' : 'right', suit });
  state.selected.clear();
  renderHand();
  renderActions();
  const beat = pre.ok ? '' : '（当前压不过上家）';
  flash(`${patternName(pid)} 已理到${SPECIAL_PATTERN(pid) ? '最左' : '最右'}一列${beat}`);
}

// 「组牌建议」：直接用 recommend 的最优整手拆分铺开——炸弹/同花顺进左列、其余进右列，
// 这样点一组就是整组出，不用自己拼牌。
function arrangeSuggest() {
  if (state.waitingSeat !== state.humanSeat) {
    flash('轮到你时才能看组牌建议');
    return;
  }
  const plan = room.plan();
  if (!plan || !Array.isArray(plan.groups) || plan.groups.length === 0) {
    flash('暂时拿不到组牌建议（本次拆分没有可出的组）');
    return;
  }
  const groups = plan.groups
    .filter((g) => g.cards?.length)
    .map((g) => ({
      cards: g.cards.slice(),
      patternId: g.patternId ?? '',
      layout: SPECIAL_PATTERN(g.patternId) ? 'left' : 'right',
      suit: g.patternId?.startsWith('straight-flush') ? straightFlushSuit(g.cards) : null,
    }));
  state.arranged = groups;
  state.flushCursor = {};
  state.selected.clear();
  renderHand();
  renderActions();
  const left = groups.filter((g) => g.layout === 'left').length;
  const right = groups.length - left;
  flash(`组牌建议（最优拆分）：${groups.length} 组 · 左 ${left} / 右 ${right}`);
}

// 「回复理牌」：选中的牌正好是某一组时只恢复那一组；否则恢复全部理牌。
function restoreArrange() {
  if (state.arranged.length === 0) {
    flash('没有可恢复的理牌');
    return;
  }
  const sel = [...state.selected].sort((a, b) => a - b).join(',');
  const hit = sel
    ? state.arranged.findIndex((g) => g.cards.slice().sort((a, b) => a - b).join(',') === sel)
    : -1;
  if (hit >= 0) {
    const [g] = state.arranged.splice(hit, 1);
    state.selected.clear();
    flash(`已恢复 ${patternName(g.patternId)}`);
  } else {
    state.arranged = [];
    state.flushCursor = {};
    flash('已恢复全部理牌');
  }
  renderHand();
  renderActions();
}

function renderHeader() {
  const m = room.meta();
  el('match-id').textContent = state.matchId;
  el('meta').textContent = `第 ${m.roundNo} 局 · roomSeq ${m.roomSeq} · 存档 ${state.recorded} 条 · bot L${state.level}`;
  el('hash').textContent = room.hash();
}

// 合法动作集（按 roomSeq + 行动座位缓存，一次渲染只问 wasm 一次）。
function currentLegal() {
  if (state.waitingSeat !== state.humanSeat) return [];
  const key = `${state.legalSeq}|${state.waitingSeat}|${state.phase}`;
  if (state.legalCache && state.legalCache.key === key) return state.legalCache.list;
  let list = [];
  try {
    list = room.legal();
  } catch { /* wasm 不可用时按空表 */ }
  state.legalCache = { key, list };
  return list;
}

// 选中这组牌能不能出：先用 wasm 的 preview_play 预检（与 submit 同口径，覆盖顺子/三带二
// 这类多组合牌型），旧产物没有该导出时退化为「在候选清单里找同一组牌」。
// 返回 {ok, pattern}，按 roomSeq + 选牌集缓存，避免每次重绘都跨边界调用。
function previewSelection() {
  if (state.selected.size === 0) return { ok: false, pattern: '' };
  const cards = [...state.selected].sort((a, b) => a - b);
  const key = `${state.legalSeq}|${state.waitingSeat}|${state.phase}|${cards.join(',')}`;
  if (state.previewCache && state.previewCache.key === key) return state.previewCache;
  if (state.phase === 'tribute') {
    const pending = tributePending();
    const eligible = new Set((pending?.eligible ?? []).map(Number));
    const out = { ok: cards.length === 1 && eligible.has(cards[0]), pattern: '还贡' };
    state.previewCache = { key, ...out };
    return state.previewCache;
  }
  let out = null;
  try {
    const r = room.canPlay(cards);
    if (r) out = { ok: !!r.ok, pattern: r.patternId ? patternName(r.patternId) : '' };
  } catch { /* wasm 不可用时走清单兜底 */ }
  if (!out) {
    const target = cards.join(',');
    const hit = currentLegal().find((a) => !a.pass && (a.cards ?? []).slice().sort((x, y) => x - y).join(',') === target);
    out = { ok: !!hit, pattern: '' };
  }
  state.previewCache = { key, ...out };
  return state.previewCache;
}

function renderActions() {
  const isTribute = state.phase === 'tribute';
  const myTurn =
    state.waitingSeat === state.humanSeat && (state.phase === 'play' || isTribute);
  const legal = myTurn ? currentLegal() : [];
  const plays = isTribute
    ? legal.filter((a) => a.tributeReturn)
    : legal.filter((a) => !a.pass && !a.tributeReturn);
  const canPass = !isTribute && myTurn && legal.some((a) => a.pass);
  const pick = previewSelection();
  const pickLegal = pick.ok;
  const pickPattern = !isTribute ? pick.pattern : '';
  // 动作行只在轮到自己时露出来，压在牌型行上方。
  el('turn-actions').classList.toggle('hidden', !myTurn || state.tributeBusy);
  el('play').textContent = isTribute ? '还贡' : '出牌';
  el('play').disabled = !myTurn || !pickLegal || state.tributeBusy;
  el('hint').disabled = !myTurn || plays.length === 0 || state.tributeBusy;
  el('pass').classList.toggle('hidden', isTribute);
  el('pass').disabled = !canPass;
  el('clear-select').disabled = state.selected.size === 0;
  el('suggest').disabled = isTribute || !myTurn || plays.length === 0;
  // 理牌只认「牌型成立」，不要求当前压得过上家；压不过也能先整理好。
  el('arrange').disabled = isTribute || !myTurn || state.selected.size === 0 || !pickPattern;
  el('restore').disabled = state.arranged.length === 0;
  const parts = [];
  if (state.tributeBusy) {
    parts.push('进贡 / 还贡动画中…');
  } else if (state.selected.size === 0) {
    if (isTribute && !myTurn) parts.push(`等座位 ${tributePending()?.receiver ?? '?'} 还贡`);
    else parts.push(isTribute ? '请选一张不大于 10 的牌还贡' : '未选牌');
  } else {
    parts.push(`已选 ${state.selected.size} 张：${[...state.selected]
      .sort((a, b) => columnKey(b, levelRankLabel()) - columnKey(a, levelRankLabel()))
      .map(cardLabel).join(' ')}`);
    parts.push(pickLegal
      ? (isTribute ? '✔ 可还贡' : `✔ 可出${pickPattern ? `（${pickPattern}）` : ''}`)
      : (pickPattern && !isTribute
        ? `✘ 压不过上家（可理牌：${pickPattern}）`
        : '✘ 不合法'));
  }
  if (myTurn && !state.tributeBusy) {
    parts.push(isTribute
      ? (plays.length === 0 ? '没有可还的牌（只能从手牌里挑）' : `可还 ${plays.length} 张`)
      : (plays.length === 0 ? (canPass ? '只剩过牌' : '要不起') : `可出 ${plays.length} 手`));
  }
  el('selection').textContent = parts.join(' · ');
  queueHandMetrics();
}

/** 手牌、动作行、选牌文案都会改变手牌区高度；下一帧统一量一次，避免出牌区晚一帧。 */
function queueHandMetrics() {
  if (queueHandMetrics.pending) return;
  queueHandMetrics.pending = true;
  requestAnimationFrame(() => {
    queueHandMetrics.pending = false;
    syncHandMetrics();
    // 手牌换行 / 动作行出现后，真正的高度常常要再等一帧才稳定；补测一次，避免首帧压住出牌。
    requestAnimationFrame(syncHandMetrics);
  });
}

function renderAll() {
  try {
    state.legalSeq = room.meta().roomSeq;
  } catch { /* 未开局 */ }
  document.querySelector('.board')?.classList.toggle(
    'settling',
    state.phase === 'settle' || state.phase === 'ended',
  );
  renderSeats();
  renderScoreboard();
  renderPlayZones();
  renderCenter();
  renderHand();
  renderActions();
  renderHeader();
  queueHandMetrics();
}

// ---------- 日志 ----------

function log(line) {
  const box = el('log');
  const li = document.createElement('li');
  li.textContent = line;
  box.prepend(li);
  while (box.children.length > 120) box.removeChild(box.lastChild);
}

// ---------- 存档 ----------

async function record(rec) {
  // 动作与「最新权威哈希」同一事务落盘：杀进程时两者必然一致，恢复后才有比对基线。
  try {
    const t = state.db.transaction([STORE_ACTION, STORE_MATCH], 'readwrite');
    t.objectStore(STORE_ACTION).put({ matchId: state.matchId, ...rec });
    t.objectStore(STORE_MATCH).put(matchMeta(rec.seq, rec.roundNo));
    await new Promise((resolve, reject) => {
      t.oncomplete = () => resolve();
      t.onerror = () => reject(t.error);
    });
    // 事务提交成功后才计数；否则 UI 显示的「已存档 N 条」会领先于真实落盘。
    state.recorded += 1;
    return true;
  } catch (err) {
    console.error('IndexedDB 存档失败', err);
    log(`存档写入失败：${err?.message ?? err}（本局仍可继续，但刷新后可能无法续局）`);
    return false;
  }
}

/** 跨局但没有动作落盘（刚点「再来一局」）时也要留一个检查点，否则刷新会退回上一局结算。 */
async function checkpointRoom() {
  if (!state.db) return;
  const info = room.info();
  const meta = room.meta();
  const t = state.db.transaction([STORE_MATCH], 'readwrite');
  t.objectStore(STORE_MATCH).put(matchMeta(meta.roomSeq, info.roundNo ?? meta.roundNo));
  await new Promise((resolve, reject) => {
    t.oncomplete = () => resolve();
    t.onerror = () => reject(t.error);
  });
}

function matchMeta(lastRoomSeq, lastRoundNo) {
  return {
    matchId: state.matchId,
    seedHi: state.seedHi,
    seedLo: state.seedLo,
    humanMask: state.humanMask,
    humanSeat: state.humanSeat,
    level: state.level,
    lastHash: room.hash(),
    lastRoomSeq,
    lastRoundNo,
    updatedAt: Date.now(),
  };
}

function toRecord(s) {
  return {
    seq: s.roomSeq,
    roundNo: s.roundNo,
    seat: s.seat,
    pass: s.action.pass,
    tributeReturn: !!s.action.tributeReturn,
    patternId: s.action.patternId,
    cards: s.action.cards ?? [],
  };
}

function describe(rec) {
  if (rec.tributeReturn) {
    return `还贡 ${(rec.cards ?? []).slice(0, 1).map(cardLabel).join(' ')}`;
  }
  return rec.pass ? '过牌' : '出 ' + (rec.cards ?? []).map(cardLabel).join(' ');
}

/** 记住某座位本墩最近一手：出牌存卡片 id，过牌只存状态；还贡不是出牌，不进牌桌。 */
function rememberTrickPlay(rec) {
  const seat = rec.seat;
  if (seat === null || seat === undefined || rec.tributeReturn) return;
  state.lastBySeat[seat] = describe(rec);
  state.trickBySeat[seat] = rec.pass
    ? { seat, pass: true, cards: [] }
    : { seat, pass: false, cards: [...(rec.cards ?? [])], patternId: rec.patternId };
  // 一手动作让引擎清空 lastPlay，说明这一墩已经结束；立刻清空各座位的牌，
  // 否则接下来同一轮 pump 里新墩的领出会把它覆盖，另外三家会残留上一墩的牌。
  if (!room.view(state.humanSeat).lastPlay) state.trickBySeat = {};
}

// ---------- 结算 ----------

function showSettle(summary, ended) {
  state.phase = ended ? 'ended' : 'settle';
  state.selected.clear();
  // 结算直接清空桌上的出牌区：最后一手已经打出去了，
  // 不再把它留在桌面上冒充「还没出完」。
  state.trickBySeat = {};
  const ranks = summary?.ranks ?? [];
  const rows = el('settle-rows');
  rows.innerHTML = '';
  ranks.forEach((seat, i) => {
    const mine = seat === state.humanSeat;
    const ally = seat % 2 === state.humanSeat % 2;
    const tr = document.createElement('tr');
    tr.innerHTML = `<td>${RANK_NAMES[i + 1] ?? i + 1}</td><td>座位 ${seat}${mine ? '（你）' : ''}</td><td>${ally ? '我方' : '对方'}</td>`;
    rows.appendChild(tr);
  });
  const winnerTeam = summary?.winnerTeam;
  el('settle-title').textContent = ended ? `场次结束 · 第 ${summary?.roundNo ?? '?'} 局` : `第 ${summary?.roundNo ?? '?'} 局结算`;
  el('settle-extra').innerHTML = [
    `名次：${ranks.map((s, i) => `${RANK_NAMES[i + 1] ?? i + 1}=座位${s}`).join('，') || '-'}`,
    `头游队：team ${winnerTeam ?? '-'}`,
    ended ? '本场已结束（有队伍过 A 或触发安全上限），可以回大厅换种子重开。' : '点「再来一局」按本局结果发牌续打。',
  ].join('<br/>');
  el('settle-next').disabled = !!ended;
  el('settle').classList.remove('hidden');
  renderAll();
}

// ---------- 进贡 / 还贡动效 ----------

/**
 * 把 `gf_room_info.tribute` 同步到页面：新事件进日志、进飞牌队列。
 * 恢复存档时传 `animate=false`，只记 `seen`，不把上一局的贡牌重放一遍。
 */
function syncTribute(info, animate = true) {
  const t = info?.tribute;
  if (!t) {
    state.tribute = null;
    renderSeats();
    return;
  }
  state.tribute = t;
  const roundNo = info.roundNo ?? 0;
  (t.events ?? []).forEach((ev, i) => {
    const key = `${roundNo}:${i}:${ev.from}:${ev.to}:${ev.card}:${ev.return ? 1 : 0}`;
    if (state.tributeSeen.has(key)) return;
    state.tributeSeen.add(key);
    if (!animate) return;
    log(`${ev.return ? '还贡' : '进贡'}：座位 ${ev.from} → 座位 ${ev.to} ${cardLabel(ev.card)}`);
    state.tributeQueue.push(ev);
  });
  if (state.tributeQueue.length > 0) state.tributeBusy = true;
  // 座位旁的「贡 / 还」牌在动画开始前就出现，动画飞完也不消失。
  renderSeats();
}

/** 依次飞出队列里的贡牌；返回的 Promise 在全部动画结束后 resolve。 */
function drainTribute() {
  if (state.tributeDrain) return state.tributeDrain;
  if (state.tributeQueue.length === 0) return Promise.resolve();
  state.tributeBusy = true;
  state.tributeDrain = (async () => {
    while (state.tributeQueue.length > 0) {
      const ev = state.tributeQueue.shift();
      await flyTributeCard(ev);
    }
  })()
    .catch(() => {})
    .finally(() => {
      state.tributeBusy = false;
      state.tributeDrain = null;
      renderAll();
    });
  return state.tributeDrain;
}

/** 一张牌从贡方座位飞到受贡方座位；坐标按牌桌容器算，不依赖固定像素布局。 */
function flyTributeCard(ev) {
  const layer = el('tribute-layer');
  const srcSeat = el(`seat-slot-${relSlot(ev.from)}`);
  const dstSeat = el(`seat-slot-${relSlot(ev.to)}`);
  if (!layer || !srcSeat || !dstSeat) return sleep(150);
  const reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)')?.matches;
  if (reduced) return sleep(120);

  const lr = layer.getBoundingClientRect();
  const sr = srcSeat.getBoundingClientRect();
  const tr = dstSeat.getBoundingClientRect();
  const w = 56;
  const h = 78;
  const sx = sr.left - lr.left + sr.width / 2;
  const sy = sr.top - lr.top + sr.height / 2;
  const tx = tr.left - lr.left + tr.width / 2;
  const ty = tr.top - lr.top + tr.height / 2;

  const node = document.createElement('div');
  node.className = 'tribute-fly';
  node.innerHTML = `<span class="fly-tag">${ev.return ? '还' : '贡'}</span>${miniCardHtml(ev.card)}`;
  node.style.left = `${sx - w / 2}px`;
  node.style.top = `${sy - h / 2}px`;
  layer.appendChild(node);

  const anim = node.animate(
    [
      { transform: 'translate(0, 0) scale(.72)', opacity: 0 },
      { transform: 'translate(0, -10px) scale(1)', opacity: 1, offset: 0.12 },
      { transform: `translate(${tx - sx}px, ${ty - sy - 12}px) scale(1.08)`, opacity: 1, offset: 0.82 },
      { transform: `translate(${tx - sx}px, ${ty - sy}px) scale(.5)`, opacity: 0 },
    ],
    { duration: 2000, easing: 'cubic-bezier(.22,.75,.28,1)' },
  );
  return anim.finished
    .catch(() => {})
    .then(() => {
      node.remove();
      return sleep(90);
    });
}

// ---------- 主循环 ----------

async function flushTail() {
  const meta = room.meta();
  if (meta.records > state.recorded) {
    const last = room.lastRecord();
    if (last) {
      await record(last);
      rememberTrickPlay(last);
      log(`座位 ${last.seat} ${describe(last)}`);
    }
  }
}

async function pump() {
  if (state.running || state.phase === 'settle' || state.phase === 'ended') return;
  state.running = true;
  try {
    // 续局后可能直接停在 tribute 相位：先把已发生的进贡飞完，再开始下一步。
    const info = room.info();
    if (info.phase) state.phase = info.phase;
    syncTribute(info);
    // 先把手牌刷新到新一局，再放飞牌；否则动画期间桌面还停在上一局的空手牌。
    renderAll();
    await drainTribute();
    for (let i = 0; i < 400; i += 1) {
      const s = room.step(now());
      if (s.phase) state.phase = s.phase;
      if (s.kind === 'applied') {
        const rec = toRecord(s);
        await record(rec);
        rememberTrickPlay(rec);
        // 还贡事件统一由 syncTribute 打「座位 X → 座位 Y」，这里不再重复一条。
        if (!rec.tributeReturn) {
          log(`座位 ${s.seat} ${describe(rec)}${s.auto ? `（托管 ${s.auto}）` : ''} · #${rec.seq}`);
        }
        // 还贡不改牌桌上一手，但仍要把飞牌动画走完再继续，免得下一手抢在动画前面。
        syncTribute(room.info());
        renderAll();
        await drainTribute();
        if (s.seat !== state.humanSeat) await sleep(state.speed);
        continue;
      }
      if (s.kind === 'settled') {
        await flushTail();
        const ended = !!s.summary?.matchEnd;
        log(`第 ${s.summary.roundNo} 局结算：名次 ${s.summary.ranks.join(',')} 头游队 ${s.summary.winnerTeam}${ended ? ' · 场次结束' : ''}`);
        showSettle(s.summary, ended);
        return;
      }
      if (s.kind === 'matchEnd') {
        await flushTail();
        log(`场次结束：胜方 team ${s.winnerTeam ?? s.summary?.winnerTeam ?? '-'}`);
        showSettle(s.summary, true);
        return;
      }
      if (s.kind === 'waiting') {
        if (s.seat !== state.waitingSeat) {
          state.hintIdx = 0;
          state.revealLast = false;
        }
        state.waitingSeat = s.seat;
        state.deadline = s.deadlineMs;
        state.phase = s.phase ?? 'play';
        syncTribute(room.info());
        renderAll();
        await drainTribute();
        renderAll();
        // 人类回合：低频轮询只为检查超时托管；bot 回合快一点。
        setTimeout(pump, state.waitingSeat === state.humanSeat ? 400 : Math.max(120, state.speed));
        return;
      }
      if (s.kind === 'error') {
        log(`房间错误：${s.error}`);
        return;
      }
    }
  } finally {
    state.running = false;
  }
  renderAll();
}

// ---------- 启动 / 续局 ----------

async function loadWasm() {
  if (ex) return;
  const bytes = await (await fetch('gf_client_wasm.wasm')).arrayBuffer();
  const module = await WebAssembly.compile(bytes);
  ex = (await WebAssembly.instantiate(module, {})).exports;
  clockBase = performance.now();
}

async function startGame() {
  await loadWasm();
  if (!state.db) state.db = await openDb();
  state.matchId = matchIdOf(state.seedHi, state.seedLo, state.humanSeat);
  state.recorded = 0;
  state.selected.clear();
  state.lastBySeat = {};
  state.trickBySeat = {};
  state.waitingSeat = null;
  state.phase = 'play';
  state.tribute = null;
  state.tributeSeen = new Set();
  state.tributeQueue = [];
  state.tributeBusy = false;
  state.tributeDrain = null;
  el('log').innerHTML = '';
  // 牌面主题：包损坏 / 签名不符时只回退字卡，不影响开局（日志清空后再载入，避免提示被清掉）
  if (state.themeSkin) {
    await theme.load();
    // 主题包可以在 theme.json 里声明默认角标倍率（cornerScale，1.0–3.0）。
    // 优先级：?corner= / localStorage（用户手动调过）> 主题包默认 > state.cornerPct 的兜底值。
    if (theme.loaded && !state.cornerPinned && theme.meta.cornerScale != null) {
      state.cornerPct = clampCornerPct(theme.meta.cornerScale * 100);
      syncCornerControl();
      log(`角标字号采用主题默认：${state.cornerPct}%（theme.json cornerScale=${theme.meta.cornerScale}）`);
    }
  }

  const saved = await loadMatch(state.db, state.matchId);
  const acts = await loadActions(state.db, state.matchId);

  room.create(state.seedHi, state.seedLo, state.humanMask, state.level);

  if (saved && acts.length > 0) {
    // 杀进程续局：不复用任何旧内存，只按 IndexedDB 里的动作日志重演。
    let currentRound = 1;
    for (let i = 0; i < acts.length; i += 1) {
      const rec = acts[i];
      while (rec.roundNo > currentRound) {
        if (!room.nextRound(0)) throw new Error('回放时续局失败');
        currentRound += 1;
      }
      if (!room.replay(rec)) {
        throw new Error(
          `回放动作失败 idx=${i}/${acts.length} seq=${rec.seq} round=${rec.roundNo} seat=${rec.seat} pass=${rec.pass} cards=${rec.cards}`
          + ` 前四条=${JSON.stringify(acts.slice(Math.max(0, i - 3), i + 1))}`,
        );
      }
      rememberTrickPlay(rec);
    }
    // 跨局检查点：新一局可能还没有任何动作（停在 tribute），也要补到存档当时的那一局。
    const targetRound = Number(saved.lastRoundNo ?? currentRound);
    while (currentRound < targetRound) {
      if (!room.nextRound(0)) throw new Error(`回放时补齐第 ${currentRound + 1} 局失败`);
      currentRound += 1;
    }
    const h = room.hash();
    const same = h === saved.lastHash;
    // 老存档没有 lastHash 字段，按旧格式续；有基线就必须自证，不一致直接拒绝续局，
    // 否则“哈希自证”只是日志装饰，坏存档会带着错误状态继续打。
    if (saved.lastHash && !same) {
      throw new Error(
        `存档哈希不一致，拒绝续局：存档=${saved.lastHash} 恢复=${h}`
        + `（${acts.length} 条动作）；请在大厅点“清除存档”后重开。`,
      );
    }
    log(`从 IndexedDB 恢复 ${acts.length} 条动作：${same ? '哈希一致 ✓' : '旧存档无哈希基线，按动作重演'}`);
    state.recorded = acts.length;
  } else {
    await saveMatch(state.db, {
      matchId: state.matchId,
      seedHi: state.seedHi,
      seedLo: state.seedLo,
      humanMask: state.humanMask,
      humanSeat: state.humanSeat,
      level: state.level,
      lastHash: '',
      updatedAt: Date.now(),
    });
    log('新开一局（无存档）');
  }

  room.resumeWindow(now());
  el('lobby').classList.add('hidden');
  el('app').classList.remove('hidden');
  el('settle').classList.add('hidden');
  el('side').classList.toggle('hidden', !state.showLog);
  // 恢复存档不重放已经发生过的贡牌动画；只把 pending 摊出来等玩家还贡。
  syncTribute(room.info(), false);
  renderAll();
  pump();
}

// ---------- 人类动作 ----------

function useHint() {
  if (state.waitingSeat !== state.humanSeat) return;
  const isTribute = state.phase === 'tribute';
  const plays = currentLegal().filter((a) => (isTribute ? a.tributeReturn : !a.pass && !a.tributeReturn));
  if (plays.length === 0) return;
  const pick = plays[state.hintIdx % plays.length];
  state.hintIdx += 1;
  // 还贡只挑一张，不再像出牌那样把整组牌选进去。
  if (isTribute && pick.cards?.length) {
    state.selected.clear();
    state.selected.add(pick.cards[0]);
  } else {
    state.selected.clear();
    for (const c of pick.cards ?? []) state.selected.add(c);
  }
  renderHand();
  renderActions();
}

async function humanPlay(pass) {
  if (state.waitingSeat !== state.humanSeat || state.tributeBusy) return;
  const isTribute = state.phase === 'tribute';
  if (isTribute && pass) return;
  const cards = pass ? [] : [...state.selected].sort((a, b) => a - b);
  if (!pass && cards.length === 0) return;
  if (isTribute && cards.length !== 1) {
    flash('还贡只选一张不大于 10 的牌');
    return;
  }
  const action = isTribute
    ? { tributeReturn: true, pass: false, cards }
    : { pass, cards };
  const out = room.submit(state.humanSeat, now(), action);
  if (out.kind !== 'applied') {
    // 被拒时给一次明显的视觉反馈，同时把原来的选牌留着方便改选。
    state.notice = isTribute
      ? '还贡被拒：这张牌不在可还范围内'
      : `${pass ? '过牌' : '出牌'}被拒：这套牌现在不合法（牌型不匹配或压不过上一手）`;
    log(`${isTribute ? '还贡' : pass ? '过牌' : '出牌'}被拒：${out.error ?? out.kind}`);
    renderCenter();
    clearTimeout(state.noticeTimer);
    state.noticeTimer = setTimeout(() => { state.notice = ''; renderCenter(); }, 3000);
    return;
  }
  state.selected.clear();
  state.waitingSeat = null;
  state.revealLast = false;
  state.hintIdx = 0;
  const rec = toRecord(out);
  await record(rec);
  if (isTribute) {
    rememberTrickPlay(rec);
    syncTribute(room.info());
    renderAll();
    await drainTribute();
  } else {
    rememberTrickPlay(rec);
    log(`你 ${pass ? '过牌' : '出 ' + cards.map(cardLabel).join(' ')}`);
  }
  pump();
}

// ---------- 设置 ----------

function loadSettings() {
  const stored = localStorage.getItem('guandan-m1-settings');
  try {
    const raw = JSON.parse(stored ?? '{}');
    const sp = { fast: 120, normal: 240, slow: 600 };
    if (raw.speedName && sp[raw.speedName]) state.speed = sp[raw.speedName];
    state.showIds = !!raw.showIds;
    state.showLog = raw.showLog !== false;
    el('set-speed').value = raw.speedName ?? 'normal';
    el('set-ids').checked = state.showIds;
    el('set-log').checked = state.showLog;
    // 角标字号由 seedFromQuery() 定好（URL > localStorage > 默认），这里只把控件同步过去
    syncCornerControl();
  } catch { /* 忽略坏设置 */ }
  // 窄屏没有横向空间放侧栏，首次进入默认收起（用户仍可在设置里打开）。
  if (!stored && window.innerWidth < 1200) {
    state.showLog = false;
    el('set-log').checked = false;
  }
}

function saveSettings() {
  const speedName = el('set-speed').value;
  state.speed = { fast: 120, normal: 240, slow: 600 }[speedName] ?? 240;
  state.showIds = el('set-ids').checked;
  state.showLog = el('set-log').checked;
  localStorage.setItem('guandan-m1-settings', JSON.stringify({ speedName, showIds: state.showIds, showLog: state.showLog }));
  el('side').classList.toggle('hidden', !state.showLog || state.phase === 'idle');
}

// ---------- 事件绑定 ----------

el('play').onclick = () => humanPlay(false);
el('hint').onclick = () => useHint();
el('pass').onclick = () => humanPlay(true);
el('clear-select').onclick = () => { state.selected.clear(); renderHand(); renderActions(); };
el('reload').onclick = () => location.reload();
el('toggle-log').onclick = () => {
  state.showLog = !state.showLog;
  el('side').classList.toggle('hidden', !state.showLog);
};
el('open-settings').onclick = () => el('settings').classList.remove('hidden');
// 角标字号：拖一下就地重算牌面（wasm 单张 0.015ms，一手 27 张也不到 1ms）
el('set-corner').oninput = (e) => {
  state.cornerPct = clampCornerPct(e.target.value);
  state.cornerPinned = true;
  el('set-corner-val').textContent = `${state.cornerPct}%`;
  localStorage.setItem('guandan-corner-pct', String(state.cornerPct));
  if (state.themeSkin) theme.cache.clear();
  renderPlayZones();
  renderCenter();
  renderHand();
};
el('set-close').onclick = () => { saveSettings(); el('settings').classList.add('hidden'); renderAll(); };
el('set-clear').onclick = async () => {
  if (state.matchId && state.db) await clearMatch(state.db, state.matchId);
  location.reload();
};
el('set-reload').onclick = () => location.reload();
el('back-lobby').onclick = () => {
  state.phase = 'idle';
  showLobby();
};

el('settle-next').onclick = async () => {
  el('settle').classList.add('hidden');
  if (!room.nextRound(now())) {
    log('续局失败');
    return;
  }
  state.phase = 'play';
  state.waitingSeat = null;
  state.lastBySeat = {};
  state.trickBySeat = {};
  state.tribute = null;
  state.tributeQueue = [];
  state.tributeBusy = false;
  await checkpointRoom();
  pump();
};
el('settle-lobby').onclick = () => {
  el('settle').classList.add('hidden');
  state.phase = 'idle';
  showLobby();
};

el('lobby-seed').oninput = () => { refreshLobbyNote().catch(() => {}); };
el('lobby-seat').onchange = () => { refreshLobbyNote().catch(() => {}); };

el('lobby-start').onclick = async () => {
  try {
    const p = parseSeedInput(el('lobby-seed').value);
    state.seedHi = p.hi;
    state.seedLo = p.lo;
    state.humanSeat = Number(el('lobby-seat').value);
    state.humanMask = 1 << state.humanSeat;
    state.level = Number(el('lobby-level').value);
    const qs = `?seed=0x${p.hi.toString(16)}${p.lo.toString(16).padStart(8, '0')}&seat=${state.humanSeat}&level=${state.level}`;
    history.replaceState(null, '', qs);
    await startGame();
  } catch (e) {
    el('lobby-note').textContent = `开局失败：${e.message}`;
  }
};

el('lobby-resume').onclick = () => el('lobby-start').onclick();

// ---------- 选牌：点选 + 按住滑动连选 ----------
//
// 只改选中状态对应的 DOM 类与按钮状态，不重建手牌——重建会让 pointermove 打在已失效的
// 元素上，拖选会断。起点是「已选」时整段按取消处理，反之整段按选中处理。

function setPicked(id, on) {
  if (state.phase === 'tribute' && on && !tributeEligibleSet().has(id)) {
    flash('还贡只能选不大于 10 的牌');
    return;
  }
  if (state.selected.has(id) === on) return;
  if (on) state.selected.add(id);
  else state.selected.delete(id);
  const card = el('hand').querySelector(`.card[data-cid="${id}"]`);
  if (card) card.classList.toggle('picked', on);
  renderActions();
}

let dragPick = null;
el('hand').addEventListener('pointerdown', (e) => {
  if (state.waitingSeat !== state.humanSeat || state.tributeBusy) return;
  const isTribute = state.phase === 'tribute';
  // 理牌列：整组一起选中 / 取消，方便再理或只恢复这一组；还贡只选一张，不支持整组。
  const grouped = e.target.closest('.hand-col.grouped');
  if (grouped && !isTribute) {
    const g = state.arranged[Number(grouped.dataset.group)];
    if (!g) return;
    const all = g.cards.every((id) => state.selected.has(id)) && state.selected.size === g.cards.length;
    state.selected.clear();
    if (!all) g.cards.forEach((id) => state.selected.add(id));
    dragPick = null;
    renderHand();
    renderActions();
    return;
  }
  const card = e.target.closest('.card');
  if (!card) return;
  const id = Number(card.dataset.cid);
  dragPick = { want: !state.selected.has(id) };
  setPicked(id, dragPick.want);
});
el('hand').addEventListener('pointermove', (e) => {
  if (!dragPick) return;
  const hit = document.elementFromPoint(e.clientX, e.clientY);
  const card = hit && hit.closest('.card');
  if (!card) return;
  setPicked(Number(card.dataset.cid), dragPick.want);
});
window.addEventListener('pointerup', () => { dragPick = null; });
window.addEventListener('pointercancel', () => { dragPick = null; });

// ---------- 理牌条 ----------

el('suggest').onclick = arrangeSuggest;
el('arrange').onclick = arrangeSelection;
el('restore').onclick = restoreArrange;
for (const btn of document.querySelectorAll('.suit-tabs .suit')) {
  btn.onclick = () => cycleFlush(Number(btn.dataset.suit));
}

// ---------- 入口 ----------

/**
 * 横排手牌在日志侧栏打开、窄屏或手机上都可能比容器宽。按第一行实际可用宽度
 * 反算“每张露出的宽度”（最小 26px、最大 40px），27/28 张能铺满而不会被裁掉。
 * 分列模式不处理——列本身横向换行由 CSS 管。
 */
function fitFanHandStep() {
  const hand = el('hand');
  if (!hand?.classList.contains('fan')) return;
  const rows = hand.querySelectorAll('.fan-row');
  if (rows.length === 0) return;
  // 行内张数最多的那行决定步长；两行时用较大的一行。
  let row = rows[0];
  for (const r of rows) {
    if (r.querySelectorAll('.card').length > row.querySelectorAll('.card').length) row = r;
  }
  const n = row.querySelectorAll('.card').length;
  if (n < 2) { hand.style.removeProperty('--hand-step'); return; }
  const cardW = row.querySelector('.card')?.getBoundingClientRect().width ?? 0;
  if (!cardW) return;
  const available = hand.clientWidth - 12;
  const step = Math.max(26, Math.min(40, (available - cardW) / (n - 1)));
  hand.style.setProperty('--hand-step', `${step.toFixed(2)}px`);
}

/**
 * 手牌区高度是浮动的：回合开始时多出「出牌/提示/过牌」一行，进贡/结算时座位卡
 * 也会变高。把真实高度写进 `--hand-h`，出牌区底边就能始终贴在手牌上沿，
 * 宽屏、笔记本、手机上都不会被手牌压住，也不会因为手牌变大而留下大块空白。
 */
function syncHandMetrics() {
  fitFanHandStep();
  const handArea = document.querySelector('.hand-area');
  const board = document.querySelector('.board');
  if (!handArea || !board) return;
  const h = Math.ceil(handArea.getBoundingClientRect().height);
  board.style.setProperty('--hand-h', `${h}px`);
}

if (document.querySelector('.hand-area')) {
  syncHandMetrics();
  if (window.ResizeObserver) new ResizeObserver(syncHandMetrics).observe(document.querySelector('.hand-area'));
  window.addEventListener('resize', syncHandMetrics);
}

async function init() {
  loadSettings();
  const hasSeed = seedFromQuery();
  if (hasSeed) {
    el('app').classList.remove('hidden');
    try {
      await startGame();
    } catch (e) {
      el('app').classList.add('hidden');
      await showLobby();
      el('lobby-note').textContent = `启动失败：${e.message}`;
      console.error(e);
    }
  } else {
    await showLobby();
  }
}

init().catch((e) => {
  console.error(e);
  const box = el('lobby-note');
  if (box) box.textContent = `启动失败：${e.message}`;
});

// 调试钩子：仅本机（localhost/file）且显式 debug=1 时暴露内部状态；
// 线上带 ?debug 也不能把 state/room/wasm 句柄挂到 window 上。
if (LOCAL_DEV && new URLSearchParams(location.search).get('debug') === '1') {
  window.__gd = { state, room, currentLegal, previewSelection, renderAll, syncTribute, drainTribute, theme, flushWindows, straightFlushSuit, syncHandMetrics, get ex() { return ex; } };
}


