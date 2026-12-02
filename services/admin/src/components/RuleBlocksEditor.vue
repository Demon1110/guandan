<script setup lang="ts">
import { computed } from "vue";
import type { RuleBlocks } from "../../../../tools/rule-authoring/src/index.js";
import { blocksToRuleSet, toYaml } from "../../../../tools/rule-authoring/src/index.js";

const props = defineProps<{ modelValue: RuleBlocks; error?: string }>();
const emit = defineEmits<{ "update:modelValue": [RuleBlocks] }>();

const blocks = computed(() => props.modelValue);

function clone(): RuleBlocks {
  return JSON.parse(JSON.stringify(props.modelValue)) as RuleBlocks;
}

function update(mutate: (draft: RuleBlocks) => void): void {
  const draft = clone();
  mutate(draft);
  emit("update:modelValue", draft);
}

function text(value: unknown): string {
  return value == null ? "" : String(value);
}

function csv(value: string): string[] {
  return value
    .split(",")
    .map((item) => item.trim())
    .filter((item) => item !== "");
}

function preview(): string {
  try {
    return toYaml(blocksToRuleSet(props.modelValue));
  } catch (err) {
    return `# 积木暂不可导出：${(err as Error).message}`;
  }
}
</script>

<template>
  <div class="rule-blocks">
    <p class="rule-blocks__hint">
      积木是主视图，源码是高级视图，读写同一份 RuleSet；不承诺无损往返，源码视图只保证字段级等价。
      非法结构在这里造不出来，未覆盖字段放在「保留字段」里原样带回。
    </p>

    <div class="rule-blocks__grid">
      <label class="field">
        <span>rulesetId</span>
        <input :value="blocks.rulesetId" @input="update((d) => { d.rulesetId = ($event.target as HTMLInputElement).value; })" />
      </label>
      <label class="field">
        <span>interpreter</span>
        <input :value="blocks.interpreter" @input="update((d) => { d.interpreter = ($event.target as HTMLInputElement).value; })" />
      </label>
      <label class="field">
        <span>座位数</span>
        <input type="number" min="2" max="8" :value="blocks.seats.count" @input="update((d) => { d.seats.count = Number(($event.target as HTMLInputElement).value); })" />
      </label>
      <label class="field">
        <span>队伍（分号分组）</span>
        <input
          :value="blocks.seats.teams.map((team) => team.join(',')).join(';')"
          @input="update((d) => {
            d.seats.teams = ($event.target as HTMLInputElement).value.split(';').filter(Boolean).map((team) => csv(team).map(Number));
          })"
        />
      </label>
    </div>

    <div class="rule-blocks__grid">
      <label class="field">
        <span>牌堆 copies</span>
        <input type="number" min="1" :value="blocks.deck.copies" @input="update((d) => { d.deck.copies = Number(($event.target as HTMLInputElement).value); })" />
      </label>
      <label class="field">
        <span>jokers</span>
        <input type="number" min="0" :value="blocks.deck.jokers" @input="update((d) => { d.deck.jokers = Number(($event.target as HTMLInputElement).value); })" />
      </label>
      <label class="field field--wide">
        <span>ranks</span>
        <input :value="blocks.deck.ranks.join(',')" @input="update((d) => { d.deck.ranks = csv(($event.target as HTMLInputElement).value); })" />
      </label>
      <label class="field">
        <span>suits</span>
        <input :value="blocks.deck.suits.join(',')" @input="update((d) => { d.deck.suits = csv(($event.target as HTMLInputElement).value); })" />
      </label>
      <label class="field">
        <span>exclude</span>
        <input :value="blocks.deck.exclude.join(',')" @input="update((d) => { d.deck.exclude = csv(($event.target as HTMLInputElement).value); })" />
      </label>
      <label class="field field--wide">
        <span>naturalOrder</span>
        <input :value="blocks.naturalOrder.join(',')" @input="update((d) => { d.naturalOrder = csv(($event.target as HTMLInputElement).value); })" />
      </label>
      <label class="field">
        <span>levelInsert</span>
        <input :value="text(blocks.levelInsert)" @input="update((d) => { d.levelInsert = ($event.target as HTMLInputElement).value; })" />
      </label>
    </div>

    <section class="rule-blocks__section">
      <div class="rule-blocks__head">
        <h3>区域 zones</h3>
        <button type="button" @click="update((d) => d.zones.push({ id: '', scope: 'shared', capacity: -1 }))">加区域</button>
      </div>
      <table>
        <thead><tr><th>id</th><th>scope</th><th>capacity</th><th /></tr></thead>
        <tbody>
          <tr v-for="(zone, index) in blocks.zones" :key="index">
            <td><input :value="zone.id" @input="update((d) => { d.zones[index].id = ($event.target as HTMLInputElement).value; })" /></td>
            <td>
              <select :value="zone.scope" @change="update((d) => { d.zones[index].scope = ($event.target as HTMLSelectElement).value as 'private' | 'shared'; })">
                <option value="private">private</option>
                <option value="shared">shared</option>
              </select>
            </td>
            <td><input type="number" :value="zone.capacity" @input="update((d) => { d.zones[index].capacity = Number(($event.target as HTMLInputElement).value); })" /></td>
            <td><button type="button" @click="update((d) => d.zones.splice(index, 1))">删</button></td>
          </tr>
        </tbody>
      </table>
    </section>

    <section class="rule-blocks__section">
      <div class="rule-blocks__head">
        <h3>牌型 patterns / 比较 compare</h3>
        <button type="button" @click="update((d) => d.patterns.push({ id: '', primitiveId: 'pattern.same-rank', paramsText: '{}' }))">加牌型</button>
      </div>
      <table>
        <thead><tr><th>id</th><th>primitiveId</th><th>params(JSON)</th><th>进 ladder</th><th /></tr></thead>
        <tbody>
          <tr v-for="(pattern, index) in blocks.patterns" :key="index">
            <td><input :value="pattern.id" @input="update((d) => { d.patterns[index].id = ($event.target as HTMLInputElement).value; })" /></td>
            <td><input :value="pattern.primitiveId" @input="update((d) => { d.patterns[index].primitiveId = ($event.target as HTMLInputElement).value; })" /></td>
            <td><input :value="pattern.paramsText" @input="update((d) => { d.patterns[index].paramsText = ($event.target as HTMLInputElement).value; })" /></td>
            <td>
              <input
                type="checkbox"
                :checked="blocks.compare.ladder.includes(pattern.id)"
                @change="update((d) => {
                  const at = d.compare.ladder.indexOf(d.patterns[index].id);
                  if (at >= 0) d.compare.ladder.splice(at, 1);
                  else d.compare.ladder.push(d.patterns[index].id);
                })"
              />
            </td>
            <td><button type="button" @click="update((d) => d.patterns.splice(index, 1))">删</button></td>
          </tr>
        </tbody>
      </table>
      <div class="rule-blocks__grid">
        <label class="field"><span>bombOrder</span><input :value="blocks.compare.bombOrder" @input="update((d) => { d.compare.bombOrder = ($event.target as HTMLInputElement).value; })" /></label>
        <label class="field"><span>flushRank</span><input :value="blocks.compare.flushRank" @input="update((d) => { d.compare.flushRank = ($event.target as HTMLInputElement).value; })" /></label>
        <label class="field"><span>tribute</span><input type="checkbox" :checked="blocks.tribute.enabled" @change="update((d) => { d.tribute.enabled = ($event.target as HTMLInputElement).checked; })" /></label>
      </div>
    </section>

    <section class="rule-blocks__section">
      <div class="rule-blocks__head">
        <h3>动作 actions</h3>
        <button type="button" @click="update((d) => d.actions.push({ kind: 'play', primitive: '', legalFrom: '', paramsText: '{}' }))">加动作</button>
      </div>
      <table>
        <thead><tr><th>kind</th><th>primitive</th><th>legalFrom</th><th>params(JSON)</th><th /></tr></thead>
        <tbody>
          <tr v-for="(action, index) in blocks.actions" :key="index">
            <td>
              <select :value="action.kind" @change="update((d) => { d.actions[index].kind = ($event.target as HTMLSelectElement).value as 'play' | 'pass'; })">
                <option value="play">play</option>
                <option value="pass">pass</option>
              </select>
            </td>
            <td><input :value="action.primitive" @input="update((d) => { d.actions[index].primitive = ($event.target as HTMLInputElement).value; })" /></td>
            <td><input :value="action.legalFrom" @input="update((d) => { d.actions[index].legalFrom = ($event.target as HTMLInputElement).value; })" /></td>
            <td><input :value="action.paramsText" @input="update((d) => { d.actions[index].paramsText = ($event.target as HTMLInputElement).value; })" /></td>
            <td><button type="button" @click="update((d) => d.actions.splice(index, 1))">删</button></td>
          </tr>
        </tbody>
      </table>
    </section>

    <section class="rule-blocks__section">
      <div class="rule-blocks__head"><h3>生命周期 lifecycle</h3></div>
      <label v-for="phase in ['deal', 'tribute', 'play', 'settle']" :key="phase" class="check">
        <input
          type="checkbox"
          :checked="blocks.lifecycle.includes(phase)"
          @change="update((d) => {
            const at = d.lifecycle.indexOf(phase);
            if (at >= 0) d.lifecycle.splice(at, 1);
            else d.lifecycle.push(phase);
          })"
        />
        {{ phase }}
      </label>
    </section>

    <section class="rule-blocks__section">
      <h3>流程 flow</h3>
      <div class="rule-blocks__grid">
        <label class="field"><span>deal.zone</span><input :value="blocks.flow.deal.zone" @input="update((d) => { d.flow.deal.zone = ($event.target as HTMLInputElement).value; })" /></label>
        <label class="field"><span>deal.perSeat</span><input type="number" :value="blocks.flow.deal.perSeat" @input="update((d) => { d.flow.deal.perSeat = Number(($event.target as HTMLInputElement).value); })" /></label>
        <label class="field"><span>deal.reveal</span><input type="checkbox" :checked="blocks.flow.deal.reveal" @change="update((d) => { d.flow.deal.reveal = ($event.target as HTMLInputElement).checked; })" /></label>
        <label class="field">
          <span>turn.direction</span>
          <select :value="blocks.flow.turn.direction" @change="update((d) => { d.flow.turn.direction = ($event.target as HTMLSelectElement).value; })">
            <option value="clockwise">clockwise</option>
            <option value="counter-clockwise">counter-clockwise</option>
          </select>
        </label>
        <label class="field">
          <span>turn.afterAllPass</span>
          <select :value="blocks.flow.turn.afterAllPass" @change="update((d) => { d.flow.turn.afterAllPass = ($event.target as HTMLSelectElement).value; })">
            <option value="last-player">last-player</option>
            <option value="partner">partner</option>
            <option value="leader">leader</option>
          </select>
        </label>
        <label class="field"><span>turn.skipFinished</span><input type="checkbox" :checked="blocks.flow.turn.skipFinished" @change="update((d) => { d.flow.turn.skipFinished = ($event.target as HTMLInputElement).checked; })" /></label>
        <label class="field"><span>turn.partnerLead</span><input type="checkbox" :checked="blocks.flow.turn.partnerLead" @change="update((d) => { d.flow.turn.partnerLead = ($event.target as HTMLInputElement).checked; })" /></label>
        <label class="field"><span>score.dimension</span><input :value="blocks.flow.score.dimension" @input="update((d) => { d.flow.score.dimension = ($event.target as HTMLInputElement).value; })" /></label>
        <label class="field"><span>rng.stream</span><input type="number" :value="blocks.flow.rng.stream" @input="update((d) => { d.flow.rng.stream = Number(($event.target as HTMLInputElement).value); })" /></label>
        <label class="field"><span>assert.minPlayers</span><input type="number" :value="blocks.flow.assert.minPlayers" @input="update((d) => { d.flow.assert.minPlayers = Number(($event.target as HTMLInputElement).value); })" /></label>
        <label class="field"><span>assert.cardCount</span><input type="number" :value="blocks.flow.assert.cardCount" @input="update((d) => { d.flow.assert.cardCount = Number(($event.target as HTMLInputElement).value); })" /></label>
      </div>
    </section>

    <div class="rule-blocks__grid">
      <label class="field"><span>settle.algorithm</span><input :value="blocks.settle.algorithm" @input="update((d) => { d.settle.algorithm = ($event.target as HTMLInputElement).value; })" /></label>
      <label class="field"><span>view.schemaVersion</span><input type="number" min="1" :value="blocks.view.schemaVersion" @input="update((d) => { d.view.schemaVersion = Number(($event.target as HTMLInputElement).value); })" /></label>
      <label class="field field--wide"><span>view.fields</span><input :value="blocks.view.fields.join(',')" @input="update((d) => { d.view.fields = csv(($event.target as HTMLInputElement).value); })" /></label>
    </div>

    <details class="rule-blocks__residual">
      <summary>保留字段（积木未覆盖，原样带回）</summary>
      <pre>{{ JSON.stringify(blocks.residual, null, 2) }}</pre>
    </details>

    <p v-if="error" class="rule-blocks__error">{{ error }}</p>
    <details class="rule-blocks__preview">
      <summary>当前积木导出的源码</summary>
      <pre>{{ preview() }}</pre>
    </details>
  </div>
</template>

<style scoped>
.rule-blocks { display: grid; gap: 14px; }
.rule-blocks__hint { margin: 0; color: var(--muted, #93a1b0); font-size: 12px; }
.rule-blocks__grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 10px; }
.field { display: grid; gap: 4px; font-size: 12px; }
.field span { color: var(--muted, #93a1b0); }
.field input, .field select { padding: 6px 8px; border-radius: 6px; border: 1px solid var(--line, #26303c); background: transparent; color: inherit; }
.field--wide { grid-column: span 2; }
.rule-blocks__section { display: grid; gap: 8px; }
.rule-blocks__head { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.rule-blocks__head h3, .rule-blocks__section h3 { margin: 0; font-size: 13px; }
.rule-blocks table { width: 100%; border-collapse: collapse; font-size: 12px; }
.rule-blocks th, .rule-blocks td { padding: 4px; border-bottom: 1px solid var(--line, #26303c); }
.rule-blocks td input, .rule-blocks td select { width: 100%; }
.check { display: inline-flex; gap: 6px; margin-right: 14px; font-size: 12px; }
.rule-blocks__residual pre, .rule-blocks__preview pre { max-height: 220px; overflow: auto; font-size: 12px; background: rgba(0, 0, 0, .18); padding: 8px; border-radius: 6px; }
.rule-blocks__error { color: #e06c75; margin: 0; font-size: 12px; }
</style>
