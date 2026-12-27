<script lang="ts">
  import type { DeviceState, SceneStep } from "$lib/api/types";
  import { buildSceneFromState } from "$lib/deck/rules";
  import { t } from "$lib/i18n/index.svelte";
  import { kind, targets, unresolved, type Row } from "$lib/state/scene-steps";

  let { list, devices }: { list: Row[]; devices: DeviceState } = $props();
  const choices = $derived.by(() => {
    const steps = buildSceneFromState("", devices, devices.Actions).Steps;
    for (const Type of ["audio.output.set", "audio.input.set", "audio.volume.set",
      "audio.input.volume.set", "audio.mute.set", "audio.input.mute.set"]) {
      if (steps.some(s => s.Type === Type)) continue;
      const step: SceneStep = { Type, ResourceId: null, Value: null };
      const options = targets(step, devices);
      if (options && !options.length) continue;
      if (options) step.ResourceId = options[0].Id;
      else step.Value = Type.endsWith("mute.set") ? 0 : 50;
      steps.push(step);
    }
    for (const display of devices.Displays) {
      const { DevicePath, Mode, SdrPercent } = display.Color;
      if (Mode === "HDR" && DevicePath && SdrPercent === null) {
        steps.push({ Type: "display.sdrWhiteLevel.set", ResourceId: DevicePath, Value: 50 });
      }
    }
    return steps;
  });

  function move(index: number, delta: number) {
    const [row] = list.splice(index, 1);
    list.splice(index + delta, 0, row);
  }
</script>

<div class="steps">
  {#each list as row, i (row)}
    {const step = $derived(row.step)}
    {const [group, field] = $derived(kind(step))}
    {const label = $derived(t(`sceneEditor.${field}`))}
    {const options = $derived(targets(step, devices))}
    {const missing = $derived(unresolved(step, devices))}
    {#if !i || kind(list[i - 1].step)[0] !== group}
      <h4>{t(`sceneEditor.${group}`)}</h4>
    {/if}
    <div class={["step", { missing }]}>
      <div class="line">
        <label>
          <input type="checkbox" bind:checked={row.checked} />
          {label}
        </label>
        <div class="buttons">
          <button type="button" class="btn btn--ghost" disabled={!i}
            aria-label={t("sceneEditor.up")} onclick={() => move(i,-1)}>↑</button>
          <button type="button" class="btn btn--ghost" disabled={i === list.length - 1}
            aria-label={t("sceneEditor.down")} onclick={() => move(i,1)}>↓</button>
          <button type="button" class="btn btn--ghost"
            aria-label={t("common.remove")} onclick={() => list.splice(i,1)}>×</button>
        </div>
      </div>
      {#if missing}
        <span class="warning">{t("sceneEditor.missing", { id: step.ResourceId ?? "" })}</span>
      {/if}
      {#if options}
        <select class="input" aria-label={label} value={step.ResourceId}
          onchange={e => step.ResourceId = e.currentTarget.value}>
          {#if missing}<option value={step.ResourceId}>{step.ResourceId}</option>{/if}
          {#each options as option}
            <option value={option.Id}>{option.Name}</option>
          {/each}
        </select>
      {/if}
      {#if field === "mute"}
        <button type="button" class="btn" aria-pressed={!!step.Value}
          onclick={() => step.Value = step.Value ? 0 : 1}>{step.Value ? "✓" : "○"} {label}</button>
      {:else if field === "volume" || field === "brightness" || field === "sdr"}
        <div class="line">
          <input type="range" aria-label={label} min="0" max="100" value={step.Value ?? 0}
            oninput={e => step.Value = e.currentTarget.valueAsNumber} />
          <output>{step.Value}%</output>
        </div>
      {/if}
    </div>
  {/each}
  <select class="input" aria-label={t("sceneEditor.add")} onchange={e => {
    const select = e.currentTarget;
    const step = choices[select.selectedIndex - 1];
    if (step) list.push({ checked: true, step: { ...step } });
    select.selectedIndex = 0;
  }}>
    <option value="" disabled selected>＋ {t("sceneEditor.add")}</option>
    {#each choices as choice, i}
      {const [group, field] = $derived(kind(choice))}
      {const target = $derived(targets(choice, devices)?.find(d => d.Id === choice.ResourceId))}
      <option value={i}>{t(`sceneEditor.${group}`)} · {field === "action" ? "" : t(`sceneEditor.${field}`)} {target?.Name ?? ""}</option>
    {/each}
  </select>
</div>

<style>
  .steps { min-width: 0; }
  h4 { margin: 12px 0 4px; color: var(--text-secondary); }
  .step { padding: 4px 8px; background: var(--bg-nested); border-bottom: 1px solid var(--border-subtle); }
  .missing { border-left: 2px solid var(--ochre); }
  .warning { color: var(--ochre); overflow-wrap: anywhere; }
  .line, label, .buttons { display: flex; align-items: center; }
  .line { flex-wrap: wrap; justify-content: space-between; gap: 4px; }
  label { gap: 8px; min-height: 40px; flex: 1; cursor: pointer; }
  button { min-height: 40px; min-width: 40px; padding: 0 8px; }
  input { accent-color: var(--accent); }
  input[type="range"] { flex: 1; min-width: 70px; height: 40px; }
  select { min-height: 40px; width: 100%; min-width: 0; margin-block: 4px; }
  output { font-variant-numeric: tabular-nums; text-align: right; min-width: 4em; }
</style>
