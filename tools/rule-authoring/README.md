# tools/rule-authoring

RuleSet 的「积木树 ↔ 源码文本」工具包（§2.1 可视化编辑器的数据层）。纯 ESM、无构建步骤，
后台 `services/admin` 通过相对路径直接引入，服务端只负责 YAML 解析与 L1/L2 校验。

## 用法

```js
import {
  blocksFromRuleSet,
  blocksToRuleSet,
  defaultBlocks,
  toYaml,
} from "./src/index.js";

const blocks = blocksFromRuleSet(parsedRuleSetJson); // 服务端 parse 返回的 blocks
const ruleset = blocksToRuleSet(blocks);             // 导出前会 assertValidBlocks
const yaml = toYaml(ruleset);                        // 简易 YAML 发射器
```

```powershell
node --test test\blocks.test.mjs   # Node 22：目录参数不被接受，直接给文件
```

## 口径

- 覆盖 `seats` / `deck` / `zones` / `naturalOrder` / `levelInsert` / `patterns` / `compare` /
  `tribute` / `actions` / `lifecycle` / `flow` / `settle` / `view`；未知顶层键收进 `residual`，
  导出时原样带回，避免新字段被编辑器吞掉。
- 不承诺无损往返：源码只保证字段级等价，注释与键顺序不保留。
- 非法引用（未知 pattern/primitive、座位数、阶段、枚举值）在 `blocksToRuleSet` 一律抛错，
  保证 UI 层造不出非法结构；`paramsText` 按 JSON 解析，解析失败直接报错。
- `toYaml` 是自研最小发射器：关键字与特殊字符转义、数组与嵌套数组单行化、空对象/空数组输出 `{}` / `[]`。
