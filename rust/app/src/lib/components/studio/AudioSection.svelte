<script lang="ts">
  import type { DeviceState } from "$lib/api/types";
  import { appStore } from "$lib/state/app.svelte";
  import Fader from "$lib/components/Fader.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    devices: DeviceState;
  }

  let { devices }: Props = $props();

  let busy = $state(false);

  const audio = $derived(devices.Audio);
  const defaultOut = $derived(audio.Devices.find((d) => d.IsDefault) ?? null);
  const input = $derived(devices.Input);
  const defaultMic = $derived(input?.Devices.find((d) => d.IsDefault) ?? null);
  const comms = $derived(devices.CommsSync);

  async function runAction(fn: () => Promise<void>, successToast?: string): Promise<void> {
    if (busy) return;
    busy = true;
    try {
      await fn();
      if (successToast) appStore.showToast(successToast);
    } catch (err) {
      appStore.showToast(err instanceof Error ? err.message : "操作失败", true);
    } finally {
      busy = false;
    }
  }

  async function selectOutput(id: string): Promise<void> {
    await runAction(async () => {
      await appStore.sendCommand("audio.output.set", id);
    }, "默认输出已切换");
  }

  async function selectInput(id: string): Promise<void> {
    await runAction(async () => {
      await appStore.sendCommand("audio.input.set", id);
    }, "默认麦克风已切换");
  }

  async function toggleOutputMute(): Promise<void> {
    await runAction(async () => {
      await appStore.sendCommand("audio.mute.set", null, audio.Muted ? 0 : 1);
    });
  }

  async function toggleInputMute(): Promise<void> {
    if (!input) return;
    await runAction(async () => {
      await appStore.sendCommand("audio.input.mute.set", null, input.Muted ? 0 : 1);
    });
  }

  async function toggleComms(which: "output" | "input"): Promise<void> {
    if (!comms) return;
    const current = which === "output" ? comms.Output : comms.Input;
    await runAction(async () => {
      await appStore.sendCommand("audio.commsync.set", which, current ? 0 : 1);
    });
  }
</script>

<div class="studio-grid">
  <!-- Output audio panel -->
  <article class="panel">
    <div class="panel__head">
      <div class="panel__title-group">
        <span class="panel__icon panel__icon--accent">
          <Icon name="output-volume" />
        </span>
        <h2 class="panel__title">音频输出</h2>
      </div>
      {#if audio.Muted}
        <span class="tag tag--danger">已静音</span>
      {:else}
        <span class="tag tag--accent">默认通道</span>
      {/if}
    </div>

    {#if audio.Error}
      <div class="advisory advisory--danger" role="alert">
        <Icon name="alert" size="sm" />
        <span>{audio.Error}</span>
      </div>
    {/if}

    <div class="device-list" role="radiogroup" aria-label="音频输出设备">
      {#each audio.Devices as dev (dev.Id)}
        <div class="device-row">
          <button
            type="button"
            class="device-select"
            class:is-current={dev.IsDefault}
            role="radio"
            aria-checked={dev.IsDefault}
            disabled={busy}
            onclick={() => {
              if (!dev.IsDefault) void selectOutput(dev.Id);
            }}
          >
            <span class="device-radio" aria-hidden="true"></span>
            <span class="device-name">{dev.Name}</span>
            {#if dev.IsDefault}
              <span class="tag tag--accent">当前</span>
            {/if}
          </button>

          {#if !dev.IsDefault}
            <button
              type="button"
              class="btn btn--ghost btn--icon"
              title="固定到控制面"
              aria-label="将 {dev.Name} 固定到控制面"
              onclick={() => void appStore.pinToDeck("audio-device", dev.Id, dev.Name)}
            >
              <Icon name="pin" size="sm" />
            </button>
          {/if}
        </div>
      {/each}
    </div>

    {#if defaultOut && !audio.Error}
      <div class="fader-block">
        <div class="fader-block__label">
          <span>主音量</span>
          <span class="fader-block__device">{defaultOut.Name}</span>
        </div>
        <Fader
          label="主音量"
          value={Math.round(audio.Volume * 100)}
          color="accent"
          muted={audio.Muted}
          onWrite={(v) => appStore.writeNumeric("audio.volume.set", null, v)}
        />
      </div>

      <div class="action-bar">
        <button
          type="button"
          class="btn"
          class:btn--muted-active={audio.Muted}
          disabled={busy}
          onclick={() => void toggleOutputMute()}
        >
          <Icon name={audio.Muted ? "output-volume" : "mute"} size="sm" />
          <span>{audio.Muted ? "取消输出静音" : "输出静音"}</span>
        </button>

        <button
          type="button"
          class="btn btn--ghost"
          onclick={() => void appStore.pinToDeck("output-volume", null, "输出音量")}
        >
          <Icon name="pin" size="sm" />
          <span>固定主音量</span>
        </button>

        {#if audio.Devices.length >= 2}
          <button
            type="button"
            class="btn btn--ghost"
            onclick={() => void appStore.pinToDeck("audio-cycle", null, "循环输出")}
          >
            <Icon name="audio-cycle" size="sm" />
            <span>固定循环输出</span>
          </button>
        {/if}
      </div>
    {:else}
      <p class="notice-inline">当前没有可控制的默认输出设备。</p>
    {/if}
  </article>

  <!-- Microphone panel -->
  <article class="panel">
    <div class="panel__head">
      <div class="panel__title-group">
        <span class="panel__icon panel__icon--sage">
          <Icon name="input-volume" />
        </span>
        <h2 class="panel__title">麦克风</h2>
      </div>
      {#if !input || !defaultMic}
        <span class="tag">无设备</span>
      {:else if input.Muted}
        <span class="tag tag--danger">已静音</span>
      {:else}
        <span class="tag tag--sage">收音中</span>
      {/if}
    </div>

    {#if !input}
      <p class="panel__prose">当前主机未报告麦克风输入设备。</p>
    {:else}
      {#if input.Error}
        <div class="advisory advisory--danger" role="alert">
          <Icon name="alert" size="sm" />
          <span>{input.Error}</span>
        </div>
      {/if}

      <div class="device-list" role="radiogroup" aria-label="麦克风输入设备">
        {#each input.Devices as dev (dev.Id)}
          <div class="device-row">
            <button
              type="button"
              class="device-select"
              class:is-current={dev.IsDefault}
              role="radio"
              aria-checked={dev.IsDefault}
              disabled={busy}
              onclick={() => {
                if (!dev.IsDefault) void selectInput(dev.Id);
              }}
            >
              <span class="device-radio" aria-hidden="true"></span>
              <span class="device-name">{dev.Name}</span>
              {#if dev.IsDefault}
                <span class="tag tag--sage">当前</span>
              {/if}
            </button>
          </div>
        {/each}
      </div>

      {#if defaultMic && !input.Error}
        <div class="fader-block">
          <div class="fader-block__label">
            <span>输入音量</span>
            <span class="fader-block__device">{defaultMic.Name}</span>
          </div>
          <Fader
            label="输入音量"
            value={Math.round(input.Volume * 100)}
            color="sage"
            muted={input.Muted}
            onWrite={(v) => appStore.writeNumeric("audio.input.volume.set", null, v)}
          />
        </div>

        <div class="action-bar">
          <button
            type="button"
            class="btn"
            class:btn--muted-active={input.Muted}
            disabled={busy}
            onclick={() => void toggleInputMute()}
          >
            <Icon name={input.Muted ? "input-volume" : "mic-off"} size="sm" />
            <span>{input.Muted ? "取消麦克风静音" : "麦克风静音"}</span>
          </button>

          <button
            type="button"
            class="btn btn--ghost"
            onclick={() => void appStore.pinToDeck("input-volume", null, "麦克风")}
          >
            <Icon name="pin" size="sm" />
            <span>固定到控制面</span>
          </button>
        </div>
      {/if}
    {/if}
  </article>

  <!-- Communication device sync panel -->
  <article class="panel panel--full">
    <div class="panel__head">
      <div class="panel__title-group">
        <span class="panel__icon panel__icon--sage">
          <Icon name="sync" />
        </span>
        <h2 class="panel__title">通信设备跟随</h2>
      </div>
      {#if comms}
        <span class="tag" class:tag--sage={comms.Output || comms.Input}>
          {comms.Output || comms.Input ? "同步已启用" : "未启用"}
        </span>
      {/if}
    </div>

    <p class="panel__prose">
      Discord、Teams 等语音软件选用「默认」时，使用的是 Windows 的默认通信设备。开启后，无论在 DeckHand 还是任务栏切换设备，通信设备都会自动同步。
    </p>

    {#if !comms}
      <p class="notice-inline">当前主机实例未运行通信设备同步。</p>
    {:else}
      <div class="sync-list">
        <button
          type="button"
          class="sync-row"
          role="switch"
          aria-checked={comms.Output}
          disabled={busy}
          onclick={() => void toggleComms("output")}
        >
          <div class="sync-row__info">
            <span class="sync-row__title">播放：通信设备跟随默认输出</span>
            <span class="sync-row__sub">
              当前通信设备：{comms.OutputDevice ?? "未知"}
            </span>
          </div>
          <span class="switch" data-checked={comms.Output} aria-hidden="true"></span>
        </button>

        <button
          type="button"
          class="sync-row"
          role="switch"
          aria-checked={comms.Input}
          disabled={busy}
          onclick={() => void toggleComms("input")}
        >
          <div class="sync-row__info">
            <span class="sync-row__title">录音：通信麦克风跟随默认麦克风</span>
            <span class="sync-row__sub">
              当前通信设备：{comms.InputDevice ?? "未知"}
            </span>
          </div>
          <span class="switch" data-checked={comms.Input} aria-hidden="true"></span>
        </button>
      </div>

      {#if comms.Error}
        <div class="advisory advisory--danger" role="alert">
          <Icon name="alert" size="sm" />
          <span>{comms.Error}</span>
        </div>
      {/if}

      {#if comms.ExternalService}
        <div class="advisory" role="note">
          <span class="advisory__icon">
            <Icon name="alert" size="sm" />
          </span>
          <span>
            检测到 CommunicationDeviceSwitcherService 仍已安装。它与此处的通信跟随功能相同，确认运行正常后可在「应用和功能」中卸载。
          </span>
        </div>
      {/if}
    {/if}
  </article>
</div>

<style>
  .studio-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--sp-4);
    align-items: start;
  }

  .panel {
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-panel);
    box-shadow: inset 0 1px 0 var(--edge-highlight);
    padding: 18px 20px;
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    min-width: 0;
  }

  .panel--full {
    grid-column: 1 / -1;
  }

  .panel__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-2);
  }

  .panel__title-group {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .panel__icon {
    display: inline-flex;
    color: var(--text-secondary);
  }

  .panel__icon--accent {
    color: var(--accent);
  }

  .panel__icon--sage {
    color: var(--sage);
  }

  .panel__title {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }

  .panel__prose {
    margin: 0;
    max-width: 68ch;
    font-size: var(--type-body);
    color: var(--text-secondary);
    line-height: 1.55;
  }

  .device-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .device-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .device-select {
    flex: 1;
    min-width: 0;
    min-height: 44px;
    padding: 0 12px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-subtle);
    background: var(--bg-inset);
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
    transition: border-color var(--dur-snap) var(--ease-snap),
                background-color var(--dur-snap) var(--ease-snap);
  }

  .device-select:hover:not(:disabled) {
    border-color: var(--border-strong);
    background: var(--bg-hover);
  }

  .device-select.is-current {
    background: var(--accent-tint);
    border-color: var(--accent);
  }

  .device-radio {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    border: 1.5px solid var(--border-strong);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .device-select.is-current .device-radio {
    border-color: var(--accent);
  }

  .device-select.is-current .device-radio::after {
    content: "";
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--accent);
  }

  .device-name {
    flex: 1;
    min-width: 0;
    font-size: var(--type-body);
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .fader-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-top: var(--sp-1);
  }

  .fader-block__label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-secondary);
  }

  .fader-block__device {
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .action-bar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--sp-2);
    padding-top: var(--sp-1);
  }

  .sync-list {
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
  }

  .sync-row {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-3);
    min-height: 52px;
    padding: 10px 14px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    text-align: left;
  }

  .sync-row:hover:not(:disabled) {
    border-color: var(--border-strong);
  }

  .sync-row__info {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .sync-row__title {
    font-size: var(--type-body);
    font-weight: 500;
    color: var(--text-primary);
  }

  .sync-row__sub {
    font-size: var(--type-caption);
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .advisory__icon {
    display: inline-flex;
    color: var(--ochre);
    margin-top: 2px;
    flex-shrink: 0;
  }

  @media (max-width: 859px) {
    .studio-grid {
      grid-template-columns: 1fr;
    }
  }

  @media (max-width: 540px) {
    .panel {
      padding: 14px;
    }
  }
</style>
