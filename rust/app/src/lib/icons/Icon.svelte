<script lang="ts">
  export type IconName =
    | "output-volume"
    | "mute"
    | "input-volume"
    | "mic-off"
    | "audio-device"
    | "audio-cycle"
    | "output-picker"
    | "input-picker"
    | "app-volume"
    | "mixer"
    | "display-brightness"
    | "display-sdr"
    | "hdr"
    | "media"
    | "pause"
    | "skip-back"
    | "skip-forward"
    | "power-mode"
    | "keep-awake"
    | "lock"
    | "screen-off"
    | "launch"
    | "preset"
    | "action"
    | "scene"
    | "bluetooth"
    | "clock"
    | "performance"
    | "note"
    | "pin"
    | "alert"
    | "sync"
    | "edit"
    | "studio"
    | "flyout"
    | "sun"
    | "moon"
    | "plus"
    | "close"
    | "refresh"
    | "sliders"
    | "chevron-left"
    | "chevron-right"
    | "arrow-up"
    | "arrow-down"
    | "trash"
    | "play"
    | "check"
    | "home"
    | "settings"
    | "phone"
    | "pc"
    | "grip"
    | "more"
    | "compact"
    | "info"
    | "gamepad"
    | "globe"
    | "terminal"
    | "folder"
    | "star"
    | "flame"
    | "bell"
    | "search"
    | "palette"
    | "arrow-right"
    | "external-link"
    | "download"
    | "chevron-down"
    | "chevron-up"
    | "target"
    | "layers"
    | "undo"
    | "redo";

  interface Props {
    name: IconName | string;
    size?: "xs" | "sm" | "md" | "lg";
    class?: string;
  }

  let { name, size = "md", class: className = "" }: Props = $props();

  const pixelSize = $derived(
    size === "xs" ? 13 : size === "sm" ? 15 : size === "lg" ? 20 : 17
  );
</script>

<svg
  class="icon {className}"
  width={pixelSize}
  height={pixelSize}
  viewBox="0 0 24 24"
  aria-hidden="true"
>
  {#if name === "output-volume"}
    <path d="M11 5 6 9H2v6h4l5 4V5Z" />
    <path d="M15.5 8.5a5 5 0 0 1 0 7" />
    <path d="M18.8 5.8a9 9 0 0 1 0 12.4" />
  {:else if name === "mute"}
    <path d="M11 5 6 9H2v6h4l5 4V5Z" />
    <path d="m22 9-6 6M16 9l6 6" />
  {:else if name === "input-volume" || name === "input-picker"}
    <rect x="9" y="2" width="6" height="11" rx="3" />
    <path d="M5 10a7 7 0 0 0 14 0M12 17v5M8 22h8" />
  {:else if name === "mic-off"}
    <path d="m2 2 20 20M9 9v4a3 3 0 0 0 5.1 2.1M15 9.3V5a3 3 0 0 0-5.7-1.3M5 10a7 7 0 0 0 11.4 5.4M12 19v3" />
  {:else if name === "audio-device"}
    <path d="M3 18v-6a9 9 0 0 1 18 0v6" />
    <path d="M21 19a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h3v5ZM3 19a2 2 0 0 0 2 2h1a2 2 0 0 0 2-2v-3a2 2 0 0 0-2-2H3v5Z" />
  {:else if name === "output-picker"}
    <rect x="4" y="3" width="16" height="18" rx="2" />
    <circle cx="12" cy="14" r="3.5" />
    <circle cx="12" cy="7.5" r="1" fill="currentColor" stroke="none" />
  {:else if name === "audio-cycle"}
    <path d="M17 2l4 4-4 4" />
    <path d="M3 11v-1a4 4 0 0 1 4-4h14" />
    <path d="M7 22l-4-4 4-4" />
    <path d="M21 13v1a4 4 0 0 1-4 4H3" />
  {:else if name === "app-volume"}
    <path d="M10 5 5.5 9H2v6h3.5L10 19V5Z" />
    <rect x="14" y="6" width="8" height="12" rx="2" />
    <path d="M17 10h2M17 14h2" />
  {:else if name === "mixer" || name === "sliders"}
    <path d="M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M1 14h6M9 8h6M17 16h6" />
  {:else if name === "display-brightness" || name === "sun"}
    <circle cx="12" cy="12" r="4" />
    <path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
  {:else if name === "moon"}
    <path d="M21 12.8A9 9 0 1 1 11.2 3 7 7 0 0 0 21 12.8Z" />
  {:else if name === "display-sdr" || name === "pc"}
    <rect x="2" y="3" width="20" height="14" rx="2" />
    <path d="M8 21h8M12 17v4" />
  {:else if name === "hdr"}
    <rect x="2" y="4" width="20" height="16" rx="2.5" />
    <path d="M6.5 9v6M10.5 9v6M6.5 12h4M14 15V9h2a2.5 2.5 0 0 1 0 5h-2" />
  {:else if name === "media"}
    <path d="M9 18V6l11-2v12" />
    <circle cx="6.5" cy="18" r="2.5" />
    <circle cx="17.5" cy="16" r="2.5" />
  {:else if name === "play"}
    <polygon points="7 4 20 12 7 20 7 4" fill="currentColor" stroke="none" />
  {:else if name === "pause"}
    <rect x="6" y="4" width="4" height="16" rx="1" fill="currentColor" stroke="none" />
    <rect x="14" y="4" width="4" height="16" rx="1" fill="currentColor" stroke="none" />
  {:else if name === "skip-back"}
    <polygon points="19 5 9 12 19 19 19 5" fill="currentColor" stroke="none" />
    <path d="M5 5v14" />
  {:else if name === "skip-forward"}
    <polygon points="5 5 15 12 5 19 5 5" fill="currentColor" stroke="none" />
    <path d="M19 5v14" />
  {:else if name === "power-mode"}
    <path d="M12 13l4-4" />
    <path d="M4.6 18a9 9 0 1 1 14.8 0" />
    <circle cx="12" cy="14" r="1.5" fill="currentColor" stroke="none" />
  {:else if name === "keep-awake"}
    <path d="M17 8h1.5a3 3 0 0 1 0 6H17" />
    <path d="M4 8h13v7a4 4 0 0 1-4 4H8a4 4 0 0 1-4-4V8Z" />
    <path d="M7 3v2M11 2v3M15 3v2" />
  {:else if name === "lock"}
    <rect x="4" y="11" width="16" height="10" rx="2" />
    <path d="M8 11V7a4 4 0 0 1 8 0v4" />
  {:else if name === "screen-off"}
    <rect x="2" y="3" width="20" height="14" rx="2" />
    <path d="M8 21h8M12 17v4M3 3l18 14" />
  {:else if name === "launch"}
    <path d="M14 4h6v6" />
    <path d="M10 14 20 4" />
    <path d="M19 13v5a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h5" />
  {:else if name === "preset"}
    <circle cx="12" cy="12" r="8" />
    <circle cx="12" cy="12" r="3" />
    <path d="M12 2v2M12 20v2M2 12h2M20 12h2" />
  {:else if name === "action"}
    <path d="M13 2 3 14h9l-1 8 10-12h-9l1-8Z" />
  {:else if name === "scene"}
    <rect x="3" y="3" width="7" height="7" rx="1.5" />
    <rect x="14" y="3" width="7" height="7" rx="1.5" />
    <rect x="3" y="14" width="7" height="7" rx="1.5" />
    <rect x="14" y="14" width="7" height="7" rx="1.5" />
  {:else if name === "bluetooth"}
    <path d="m6.5 6.5 11 11L12 23V1l5.5 5.5-11 11" />
  {:else if name === "clock"}
    <circle cx="12" cy="12" r="9" />
    <path d="M12 7v5l3 2" />
  {:else if name === "performance"}
    <path d="M3 12h4l3-7 4 14 3-7h4" />
  {:else if name === "note"}
    <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z" />
    <path d="M14 2v6h6M8 13h8M8 17h5" />
  {:else if name === "pin"}
    <path d="M12 17v5M9 10.8V6a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v4.8l2 2.2v1H7v-1l2-2.2Z" />
  {:else if name === "alert"}
    <path d="M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z" />
    <path d="M12 9v4M12 17h.01" />
  {:else if name === "sync"}
    <path d="M12 2v4M12 18v4M4.9 4.9l2.8 2.8M16.3 16.3l2.8 2.8M2 12h4M18 12h4" />
  {:else if name === "edit"}
    <path d="M12 20h9M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z" />
  {:else if name === "studio"}
    <path d="M4 6h16M4 12h10M4 18h14" />
    <circle cx="18" cy="12" r="2" />
  {:else if name === "flyout"}
    <rect x="4" y="4" width="16" height="12" rx="2" />
    <path d="M4 20h16" />
  {:else if name === "plus"}
    <path d="M12 5v14M5 12h14" />
  {:else if name === "close"}
    <path d="M18 6 6 18M6 6l12 12" />
  {:else if name === "refresh"}
    <path d="M21 12a9 9 0 1 1-2.6-6.4L21 8" />
    <path d="M21 3v5h-5" />
  {:else if name === "chevron-left"}
    <path d="m15 18-6-6 6-6" />
  {:else if name === "chevron-right"}
    <path d="m9 18 6-6-6-6" />
  {:else if name === "arrow-up"}
    <path d="M12 19V5M6 11l6-6 6 6" />
  {:else if name === "arrow-down"}
    <path d="M12 5v14M6 13l6 6 6-6" />
  {:else if name === "trash"}
    <path d="M3 6h18M8 6V4a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v2M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6" />
  {:else if name === "check"}
    <path d="M20 6 9 17l-5-5" />
  {:else if name === "home"}
    <path d="m3 10 9-7 9 7v10a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1V10Z" />
  {:else if name === "settings"}
    <circle cx="12" cy="12" r="3" />
    <path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3h.1a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8v.1a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1Z" />
  {:else if name === "phone"}
    <rect x="6" y="2" width="12" height="20" rx="2" />
    <path d="M12 18h.01" />
  {:else if name === "grip"}
    <circle cx="9" cy="6" r="1.2" fill="currentColor" stroke="none" />
    <circle cx="15" cy="6" r="1.2" fill="currentColor" stroke="none" />
    <circle cx="9" cy="12" r="1.2" fill="currentColor" stroke="none" />
    <circle cx="15" cy="12" r="1.2" fill="currentColor" stroke="none" />
    <circle cx="9" cy="18" r="1.2" fill="currentColor" stroke="none" />
    <circle cx="15" cy="18" r="1.2" fill="currentColor" stroke="none" />
  {:else if name === "more"}
    <circle cx="5" cy="12" r="1.6" fill="currentColor" stroke="none" />
    <circle cx="12" cy="12" r="1.6" fill="currentColor" stroke="none" />
    <circle cx="19" cy="12" r="1.6" fill="currentColor" stroke="none" />
  {:else if name === "compact"}
    <rect x="3" y="4" width="18" height="4" rx="1" />
    <rect x="3" y="10" width="8" height="4" rx="1" />
    <rect x="13" y="10" width="8" height="4" rx="1" />
    <rect x="3" y="16" width="18" height="4" rx="1" />
  {:else if name === "info"}
    <circle cx="12" cy="12" r="9" />
    <path d="M12 11v5M12 8h.01" />
  {:else if name === "gamepad"}
    <path d="M6 12h4M8 10v4M15 11h.01M18 13h.01" />
    <path d="M17.3 5H6.7A4.7 4.7 0 0 0 2 9.7v4.6A3.7 3.7 0 0 0 5.7 18c1.3 0 2.4-.7 3-1.8l.8-1.2h5l.8 1.2c.6 1.1 1.7 1.8 3 1.8a3.7 3.7 0 0 0 3.7-3.7V9.7A4.7 4.7 0 0 0 17.3 5Z" />
  {:else if name === "globe"}
    <circle cx="12" cy="12" r="9" />
    <path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" />
  {:else if name === "terminal"}
    <rect x="3" y="4" width="18" height="16" rx="2" />
    <path d="m7 9 3 3-3 3M13 15h4" />
  {:else if name === "folder"}
    <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z" />
  {:else if name === "star"}
    <polygon points="12 3 14.9 8.9 21.4 9.8 16.7 14.4 17.8 20.9 12 17.8 6.2 20.9 7.3 14.4 2.6 9.8 9.1 8.9 12 3" />
  {:else if name === "flame"}
    <path d="M12 22a7 7 0 0 0 7-7c0-2.8-1.6-5.2-3.5-7.4-.5 1.8-1.6 2.9-2.8 3.2.4-2.8-.6-5.8-3.2-8.8-.2 3.4-2 5.4-3.3 7.4A7 7 0 0 0 12 22Z" />
  {:else if name === "bell"}
    <path d="M18 8a6 6 0 1 0-12 0c0 7-3 8-3 8h18s-3-1-3-8Z" />
    <path d="M13.7 21a2 2 0 0 1-3.4 0" />
  {:else if name === "search"}
    <circle cx="11" cy="11" r="7" />
    <path d="m20 20-3.5-3.5" />
  {:else if name === "palette"}
    <circle cx="12" cy="12" r="9" />
    <circle cx="9" cy="10" r="1.2" fill="currentColor" stroke="none" />
    <circle cx="13" cy="8.5" r="1.2" fill="currentColor" stroke="none" />
    <circle cx="15.5" cy="11.5" r="1.2" fill="currentColor" stroke="none" />
    <path d="M14.5 15.5c-.6.6-1.4.8-2.2.5" />
  {:else if name === "arrow-right"}
    <path d="M5 12h14M13 6l6 6-6 6" />
  {:else if name === "external-link"}
    <path d="M15 3h6v6M10 14 21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
  {:else if name === "download"}
    <path d="M12 3v12M7 10l5 5 5-5M5 21h14" />
  {:else if name === "chevron-down"}
    <path d="m6 9 6 6 6-6" />
  {:else if name === "chevron-up"}
    <path d="m18 15-6-6-6 6" />
  {:else if name === "target"}
    <circle cx="12" cy="12" r="8" />
    <circle cx="12" cy="12" r="3" />
  {:else if name === "layers"}
    <polygon points="12 3 2 8 12 13 22 8 12 3" />
    <polyline points="2 12.5 12 17.5 22 12.5" />
    <polyline points="2 17 12 22 22 17" />
  {:else if name === "undo"}
    <path d="M9 14 4 9l5-5" />
    <path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11" />
  {:else if name === "redo"}
    <path d="m15 14 5-5-5-5" />
    <path d="M20 9H9.5a5.5 5.5 0 0 0 0 11H13" />
  {:else}
    <rect x="3" y="3" width="7" height="7" rx="1.5" />
    <rect x="14" y="3" width="7" height="7" rx="1.5" />
    <rect x="3" y="14" width="7" height="7" rx="1.5" />
    <rect x="14" y="14" width="7" height="7" rx="1.5" />
  {/if}
</svg>

<style>
  .icon {
    flex-shrink: 0;
    display: inline-block;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.75;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
