/* ==========================================================================
   DeckHand UI v2 Prototype — Mock State & Interactive Renderer
   Zero dependencies, pure vanilla JS.
   Supports URL params: ?view=deck|edit|studio|flyout&theme=dark|light
   ========================================================================== */

(() => {
  const KIND_META = {
    "output-volume": { label: "输出音量", w: 2, h: 1, accent: "blue" },
    "input-volume": { label: "麦克风", w: 1, h: 1, accent: "mint" },
    "audio-device": { label: "切换输出", w: 1, h: 1, accent: "blue" },
    "audio-cycle": { label: "循环输出", w: 1, h: 1, accent: "blue" },
    "display-brightness": { label: "硬件亮度", w: 2, h: 1, accent: "amber" },
    "display-sdr": { label: "SDR 亮度", w: 2, h: 1, accent: "amber" },
    action: { label: "快捷操作", w: 1, h: 1, accent: "blue" },
    scene: { label: "场景", w: 1, h: 1, accent: "violet" },
    bluetooth: { label: "蓝牙音频", w: 1, h: 1, accent: "mint" },
    clock: { label: "时钟", w: 1, h: 1, accent: "blue" },
    performance: { label: "CPU / 内存", w: 1, h: 1, accent: "mint" },
    note: { label: "文字", w: 1, h: 1, accent: "amber" }
  };

  const ACCENTS = [
    { key: "blue", label: "钴蓝", varName: "var(--tile-blue)" },
    { key: "mint", label: "青松", varName: "var(--tile-mint)" },
    { key: "violet", label: "紫罗兰", varName: "var(--tile-violet)" },
    { key: "amber", label: "琥珀", varName: "var(--tile-amber)" }
  ];

  const ICONS = {
    "output-volume": '<path d="M11 5 6 9H2v6h4l5 4V5Z"/><path d="M15.5 8.5a5 5 0 0 1 0 7"/>',
    "mute": '<path d="M11 5 6 9H2v6h4l5 4V5Z"/><path d="m22 9-6 6M16 9l6 6"/>',
    "input-volume": '<rect x="9" y="2" width="6" height="11" rx="3"/><path d="M5 10a7 7 0 0 0 14 0M12 17v5"/>',
    "mic-off": '<path d="m2 2 20 20M9 9v4a3 3 0 0 0 5.1 2.1M15 9.3V5a3 3 0 0 0-5.7-1.3M5 10a7 7 0 0 0 11.4 5.4M12 19v3"/>',
    "audio-device": '<path d="M3 18v-6a9 9 0 0 1 18 0v6"/><path d="M21 19a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h3v5ZM3 19a2 2 0 0 0 2 2h1a2 2 0 0 0 2-2v-3a2 2 0 0 0-2-2H3v5Z"/>',
    "audio-cycle": '<path d="M17 2l4 4-4 4"/><path d="M3 11v-1a4 4 0 0 1 4-4h14"/><path d="M7 22l-4-4 4-4"/><path d="M21 13v1a4 4 0 0 1-4 4H3"/>',
    "display-brightness": '<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>',
    "display-sdr": '<rect x="2" y="3" width="20" height="14" rx="2"/><path d="M8 21h8M12 17v4"/>',
    action: '<path d="M13 2 3 14h9l-1 8 10-12h-9l1-8Z"/>',
    scene: '<rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/>',
    bluetooth: '<path d="m6.5 6.5 11 11L12 23V1l5.5 5.5-11 11"/>',
    clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
    performance: '<path d="M3 12h4l3-7 4 14 3-7h4"/>',
    note: '<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M14 2v6h6M8 13h8M8 17h5"/>',
    pin: '<path d="M12 17v5M9 10.8V6a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v4.8l2 2.2v1H7v-1l2-2.2Z"/>',
    alert: '<path d="M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z"/><path d="M12 9v4M12 17h.01"/>',
    sync: '<path d="M12 2v4M12 18v4M4.9 4.9l2.8 2.8M16.3 16.3l2.8 2.8M2 12h4M18 12h4"/>'
  };

  function svgIcon(name, cls = "icon") {
    return `<svg class="${cls}" viewBox="0 0 24 24" aria-hidden="true">${ICONS[name] || ICONS.scene}</svg>`;
  }

  /* ---- Shared Mock Host & Deck State ---- */
  const state = {
    view: "deck", // deck | edit | studio | flyout
    theme: "dark",
    activePageId: "home",
    selectedWidgetId: "w-cycle",
    sheetOpen: false,
    lastObserved: "14:08:22",
    audio: {
      volume: 68,
      muted: false,
      devices: [
        { id: "out-dac", name: "扬声器 (USB DAC)", isDefault: true },
        { id: "out-xm5", name: "WH-1000XM5 耳机", isDefault: false },
        { id: "out-mon", name: "Studio Display 音频", isDefault: false }
      ]
    },
    input: {
      volume: 82,
      muted: false,
      devices: [
        { id: "in-mv7", name: "Shure MV7 USB", isDefault: true },
        { id: "in-arr", name: "阵列麦克风 (Realtek)", isDefault: false }
      ]
    },
    commsSync: {
      output: true,
      input: true,
      externalService: true
    },
    displays: [
      { id: "disp-main", name: "Studio Display 5K", mode: "HDR", brightness: 76, sdr: 62, supported: true },
      { id: "disp-side", name: "LG 27GN950", mode: "SDR", brightness: 52, sdr: null, supported: true }
    ],
    bluetooth: [
      { id: "bt-iphone", name: "iPhone 16 Pro" }
    ],
    connectedBluetoothId: "bt-iphone",
    actions: [
      { id: "act-shot", name: "区域截屏", shortcut: "Ctrl+Shift+S", target: "SnippingTool.exe" },
      { id: "act-obs", name: "录屏开关", shortcut: "Ctrl+Alt+R", target: "obs64.exe" }
    ],
    scenes: [
      { id: "sc-night", name: "夜间护眼", steps: 4, status: "" },
      { id: "sc-focus", name: "专注会议", steps: 3, status: "" }
    ],
    metrics: { cpu: 24, memUsed: 18.4, memTotal: 32 },
    pages: [
      {
        id: "home",
        name: "主页",
        columns: 4,
        widgets: [
          { id: "w-vol", kind: "output-volume", title: "输出音量", x: 0, y: 0, w: 2, h: 1, target: null, accent: "blue" },
          { id: "w-clock", kind: "clock", title: "此刻", x: 2, y: 0, w: 1, h: 1, target: null, accent: "blue" },
          { id: "w-perf", kind: "performance", title: "系统负载", x: 3, y: 0, w: 1, h: 1, target: null, accent: "mint" },
          { id: "w-bright", kind: "display-brightness", title: "主屏亮度", x: 0, y: 1, w: 2, h: 1, target: "disp-main", accent: "amber" },
          { id: "w-cycle", kind: "audio-cycle", title: "循环输出", x: 2, y: 1, w: 1, h: 1, target: null, accent: "blue" },
          { id: "w-mic", kind: "input-volume", title: "麦克风", x: 3, y: 1, w: 1, h: 1, target: null, accent: "mint" },
          { id: "w-bt", kind: "bluetooth", title: "蓝牙音频", x: 0, y: 2, w: 1, h: 1, target: "bt-iphone", accent: "mint" },
          { id: "w-scene", kind: "scene", title: "场景", x: 1, y: 2, w: 1, h: 1, target: "sc-night", accent: "violet" },
          { id: "w-act", kind: "action", title: "快捷操作", x: 2, y: 2, w: 1, h: 1, target: "act-shot", accent: "blue" },
          { id: "w-note", kind: "note", title: "桌面临时备忘", x: 3, y: 2, w: 1, h: 1, target: null, accent: "amber", text: "晚间会议前切回耳机，并将主屏亮度降至 55%。" }
        ]
      },
      {
        id: "work",
        name: "工作",
        columns: 3,
        widgets: [
          { id: "w-sdr", kind: "display-sdr", title: "HDR 下 SDR 亮度", x: 0, y: 0, w: 2, h: 1, target: "disp-main", accent: "amber" },
          { id: "w-dev-xm5", kind: "audio-device", title: "切换输出", x: 2, y: 0, w: 1, h: 1, target: "out-xm5", accent: "blue" },
          { id: "w-bright-side", kind: "display-brightness", title: "副屏亮度", x: 0, y: 1, w: 2, h: 1, target: "disp-side", accent: "amber" },
          { id: "w-scene-focus", kind: "scene", title: "场景", x: 2, y: 1, w: 1, h: 1, target: "sc-focus", accent: "violet" }
        ]
      },
      {
        id: "night",
        name: "夜间",
        columns: 2,
        widgets: [
          { id: "w-n-vol", kind: "output-volume", title: "夜间音量", x: 0, y: 0, w: 2, h: 1, target: null, accent: "blue" },
          { id: "w-n-scene", kind: "scene", title: "场景", x: 0, y: 1, w: 1, h: 1, target: "sc-night", accent: "violet" },
          { id: "w-n-clock", kind: "clock", title: "此刻", x: 1, y: 1, w: 1, h: 1, target: null, accent: "blue" }
        ]
      }
    ]
  };

  let editSnapshot = null;
  let toastTimer = null;

  /* ---- Helpers ---- */
  const $ = (sel) => document.querySelector(sel);
  const currentPage = () => state.pages.find((p) => p.id === state.activePageId) || state.pages[0];
  const defaultOutput = () => state.audio.devices.find((d) => d.isDefault) || state.audio.devices[0];
  const defaultInput = () => state.input.devices.find((d) => d.isDefault) || state.input.devices[0];

  function showToast(msg) {
    const el = $("#toast");
    el.textContent = msg;
    el.classList.add("is-visible");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.remove("is-visible"), 2000);
  }

  function escapeHtml(str) {
    return String(str ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function cycleDevicesFor(target) {
    if (!target) return state.audio.devices;
    const set = new Set(target.split("|").filter(Boolean));
    return state.audio.devices.filter((d) => set.has(d.id));
  }

  function nextInCycle(list) {
    const idx = list.findIndex((d) => d.isDefault);
    return list[(idx + 1) % list.length];
  }

  function setDefaultOutput(id) {
    state.audio.devices.forEach((d) => { d.isDefault = d.id === id; });
    renderAll();
  }

  function setDefaultInput(id) {
    state.input.devices.forEach((d) => { d.isDefault = d.id === id; });
    renderAll();
  }

  function setTheme(next) {
    state.theme = next === "light" ? "light" : "dark";
    document.documentElement.dataset.theme = state.theme === "light" ? "light" : "";
    document.querySelectorAll(".js-theme-label").forEach((el) => {
      el.textContent = state.theme === "light" ? "深色主题" : "浅色主题";
    });
  }

  function setView(nextView) {
    const valid = ["deck", "edit", "studio", "flyout"].includes(nextView) ? nextView : "deck";
    if (valid === "edit" && state.view !== "edit") {
      editSnapshot = JSON.parse(JSON.stringify(state.pages));
      const page = currentPage();
      if (!page.widgets.some((w) => w.id === state.selectedWidgetId)) {
        state.selectedWidgetId = page.widgets[0]?.id || null;
      }
      state.sheetOpen = false;
    }
    state.view = valid;

    $("#view-deck").classList.toggle("is-active", valid === "deck" || valid === "edit");
    $("#view-deck").classList.toggle("is-editing", valid === "edit");
    $("#view-deck").classList.toggle("is-sheet-open", valid === "edit" && state.sheetOpen);
    $("#view-studio").classList.toggle("is-active", valid === "studio");
    $("#view-flyout").classList.toggle("is-active", valid === "flyout");

    renderAll();
  }

  /* ---- Tactile Fader Markup & Binding ---- */
  function renderFaderHtml({ id, label, value, color = "accent", muted = false, compact = false }) {
    const cls = [
      "fader",
      color !== "accent" ? `fader--${color}` : "",
      muted ? "is-muted" : "",
      compact ? "fader--compact" : ""
    ].filter(Boolean).join(" ");

    return `
      <div class="${cls}" style="--fader-value: ${value}" data-fader-id="${id}">
        <div class="fader__track">
          <div class="fader__fill"></div>
          <div class="fader__ticks" aria-hidden="true"></div>
          <div class="fader__needle" aria-hidden="true"></div>
          <input class="fader__input" type="range" min="0" max="100" step="1"
                 value="${value}" aria-label="${escapeHtml(label)}" data-fader-input="${id}">
        </div>
        <div class="fader__readout" data-fader-readout="${id}">${Math.round(value)}<span class="fader__unit">%</span></div>
      </div>
    `;
  }

  function bindFaders(root, onChange) {
    root.querySelectorAll("[data-fader-input]").forEach((input) => {
      input.addEventListener("input", (e) => {
        const val = Number(e.target.value);
        const key = e.target.dataset.faderInput;
        const wrap = e.target.closest(".fader");
        if (wrap) wrap.style.setProperty("--fader-value", val);
        const ro = wrap?.querySelector("[data-fader-readout]");
        if (ro) ro.innerHTML = `${Math.round(val)}<span class="fader__unit">%</span>`;
        onChange(key, val);
      });
    });
  }

  /* ---- Render Control Surface (Normal & Edit) ---- */
  function renderPageTabs() {
    const container = $("#page-tabs");
    container.innerHTML = state.pages.map((p) => `
      <button class="page-tab ${p.id === state.activePageId ? "is-active" : ""}"
              type="button" data-page-id="${p.id}" aria-pressed="${p.id === state.activePageId}">
        ${escapeHtml(p.name)}
      </button>
    `).join("");

    container.querySelectorAll("[data-page-id]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const nextId = btn.dataset.pageId;
        if (nextId === state.activePageId) return;
        const oldIdx = state.pages.findIndex((p) => p.id === state.activePageId);
        const newIdx = state.pages.findIndex((p) => p.id === nextId);
        state.activePageId = nextId;
        state.selectedWidgetId = currentPage().widgets[0]?.id || null;
        renderDeckGrid(newIdx > oldIdx ? "next" : "prev");
        renderPageTabs();
        if (state.view === "edit") renderInspector();
      });
    });
  }

  function renderTileContent(w) {
    const isEdit = state.view === "edit";
    const meta = KIND_META[w.kind] || KIND_META.note;
    const isFaderTile = ["output-volume", "input-volume", "display-brightness", "display-sdr"].includes(w.kind);
    const isButtonTile = ["audio-device", "audio-cycle", "action", "scene", "bluetooth"].includes(w.kind);
    let activeState = false;
    let mutedTile = false;
    let interactive = false;
    let rightHead = "";
    let body = "";

    switch (w.kind) {
      case "output-volume": {
        const out = defaultOutput();
        mutedTile = state.audio.muted;
        rightHead = `<span class="tile__meta">${escapeHtml(out.name)}</span>`;
        body = `
          <div class="tile__fader-row">
            ${renderFaderHtml({
              id: `vol-${w.id}`,
              label: w.title,
              value: state.audio.volume,
              color: w.accent === "amber" ? "ochre" : w.accent === "mint" ? "sage" : w.accent === "violet" ? "violet" : "accent",
              muted: state.audio.muted,
              compact: w.w === 1
            })}
            <button class="btn btn--icon ${state.audio.muted ? "btn--muted-active" : ""}" type="button"
                    data-action="toggle-output-mute" title="${state.audio.muted ? "取消静音" : "静音"}"
                    aria-label="${state.audio.muted ? "取消静音" : "静音"}" aria-pressed="${state.audio.muted}"
                    ${isEdit ? 'tabindex="-1"' : ""}>
              ${svgIcon(state.audio.muted ? "mute" : "output-volume")}
            </button>
          </div>
        `;
        break;
      }

      case "input-volume": {
        const mic = defaultInput();
        mutedTile = state.input.muted;
        rightHead = w.w >= 2 ? `<span class="tile__meta">${escapeHtml(mic.name)}</span>` : "";
        body = `
          <div class="tile__fader-row">
            ${renderFaderHtml({
              id: `mic-${w.id}`,
              label: w.title,
              value: state.input.volume,
              color: "sage",
              muted: state.input.muted,
              compact: w.w === 1
            })}
            <button class="btn btn--icon ${state.input.muted ? "btn--muted-active" : ""}" type="button"
                    data-action="toggle-input-mute" title="${state.input.muted ? "取消麦克风静音" : "麦克风静音"}"
                    aria-label="${state.input.muted ? "取消麦克风静音" : "麦克风静音"}" aria-pressed="${state.input.muted}"
                    ${isEdit ? 'tabindex="-1"' : ""}>
              ${svgIcon(state.input.muted ? "mic-off" : "input-volume")}
            </button>
          </div>
        `;
        break;
      }

      case "audio-device": {
        const dev = state.audio.devices.find((d) => d.id === w.target);
        interactive = !isEdit && Boolean(dev && !dev.isDefault);
        activeState = Boolean(dev?.isDefault);
        rightHead = dev?.isDefault ? `<span class="tag tag--accent">当前</span>` : "";
        body = dev
          ? `<div class="tile__primary-text">${escapeHtml(dev.name)}</div>
             <div class="tile__sub-text">${dev.isDefault ? "当前默认输出" : "点按切换到此输出"}</div>`
          : `<div class="tile__sub-text">输出设备未选择或已离线</div>`;
        break;
      }

      case "audio-cycle": {
        const ring = cycleDevicesFor(w.target);
        const cur = ring.find((d) => d.isDefault) || ring[0];
        const next = ring.length >= 2 ? nextInCycle(ring) : null;
        interactive = !isEdit && ring.length >= 2;
        body = ring.length >= 2
          ? `<div class="tile__primary-text">${escapeHtml(cur.name)}</div>
             <div class="tile__sub-text">下一切换：${escapeHtml(next.name)}</div>
             <div class="cycle-pips" aria-hidden="true">
               ${ring.map((d) => `<span class="cycle-pip ${d.isDefault ? "is-current" : ""}"></span>`).join("")}
             </div>`
          : `<div class="tile__sub-text">循环列表至少需要两个在线设备</div>`;
        break;
      }

      case "display-brightness":
      case "display-sdr": {
        const disp = state.displays.find((d) => d.id === w.target) || state.displays[0];
        const isSdr = w.kind === "display-sdr";
        rightHead = disp
          ? `<span class="tile__meta">${escapeHtml(disp.name)}</span>
             <span class="tag ${disp.mode === "HDR" ? "tag--ochre" : ""}">${disp.mode}</span>`
          : "";
        if (!disp) {
          body = `<div class="tile__sub-text">显示器未选择或已离线</div>`;
        } else if (isSdr && disp.mode !== "HDR") {
          body = `<div class="tile__sub-text">此屏当前未开启 HDR</div>`;
        } else {
          const val = isSdr ? (disp.sdr ?? 60) : disp.brightness;
          body = renderFaderHtml({
            id: `${isSdr ? "sdr" : "disp"}-${disp.id}-${w.id}`,
            label: `${disp.name} ${isSdr ? "SDR 内容亮度" : "硬件亮度"}`,
            value: val,
            color: "ochre",
            compact: w.w === 1
          });
        }
        break;
      }

      case "action": {
        const act = state.actions.find((a) => a.id === w.target) || state.actions[0];
        interactive = !isEdit && Boolean(act);
        const keys = act?.shortcut ? act.shortcut.split("+").map((k) => `<span class="keycap">${escapeHtml(k)}</span>`).join("") : "";
        body = act
          ? `<div class="tile__primary-text">${escapeHtml(act.name)}</div>
             ${keys ? `<div class="keycap-row">${keys}</div>` : `<div class="tile__sub-text">${escapeHtml(act.target)}</div>`}`
          : `<div class="tile__sub-text">快捷操作未选择</div>`;
        break;
      }

      case "scene": {
        const sc = state.scenes.find((s) => s.id === w.target) || state.scenes[0];
        interactive = !isEdit && Boolean(sc);
        rightHead = sc ? `<span class="tag tag--violet">${sc.steps} 步</span>` : "";
        body = sc
          ? `<div class="tile__primary-text">${escapeHtml(sc.name)}</div>
             <div class="tile__sub-text">${escapeHtml(sc.status || "点按应用全部设备设置")}</div>`
          : `<div class="tile__sub-text">场景未选择</div>`;
        break;
      }

      case "bluetooth": {
        const phone = state.bluetooth.find((p) => p.id === w.target) || state.bluetooth[0];
        const connected = phone && state.connectedBluetoothId === phone.id;
        interactive = !isEdit && Boolean(phone);
        activeState = Boolean(connected);
        rightHead = `<span class="tag ${connected ? "tag--sage" : ""}">${connected ? "已连接" : "未连接"}</span>`;
        body = phone
          ? `<div class="tile__primary-text">${escapeHtml(phone.name)}</div>
             <div class="tile__sub-text">${connected ? "点按断开蓝牙音频" : "点按连接音频通道"}</div>`
          : `<div class="tile__sub-text">未找到已配对手机</div>`;
        break;
      }

      case "clock": {
        body = `
          <div class="clock-display">
            <span class="clock-time">14:08</span>
            <span class="clock-date"><span>星期五</span><span>12月25日</span></span>
          </div>
        `;
        break;
      }

      case "performance": {
        const memPct = Math.round((state.metrics.memUsed / state.metrics.memTotal) * 100);
        body = `
          <div class="meter-list">
            <div class="meter-row">
              <span class="meter-label">CPU</span>
              <div class="meter-track"><div class="meter-fill" style="width:${state.metrics.cpu}%"></div></div>
              <span class="meter-val">${state.metrics.cpu}%</span>
            </div>
            <div class="meter-row">
              <span class="meter-label">内存</span>
              <div class="meter-track"><div class="meter-fill meter-fill--mem" style="width:${memPct}%"></div></div>
              <span class="meter-val">${state.metrics.memUsed.toFixed(1)}G</span>
            </div>
          </div>
        `;
        break;
      }

      case "note": {
        body = `<p class="note-text">${escapeHtml(w.text || "在编辑模式中输入备注内容。")}</p>`;
        break;
      }
    }

    const kindClass = isFaderTile ? "tile--fader" : isButtonTile ? "tile--button" : "tile--readout";
    const smSpan = isFaderTile || w.kind === "note" ? 2 : Math.min(2, w.w);
    const selected = isEdit && w.id === state.selectedWidgetId;
    const classes = [
      "tile",
      kindClass,
      activeState ? "is-active-state" : "",
      mutedTile ? "is-muted-tile" : "",
      interactive ? "tile--interactive" : "",
      selected ? "is-selected" : ""
    ].filter(Boolean).join(" ");

    const style = `grid-column: ${w.x + 1} / span ${w.w}; grid-row: ${w.y + 1} / span ${w.h}; --sm-span: ${smSpan};`;
    const tag = interactive ? "button" : "article";
    const extraAttr = interactive
      ? `type="button" data-tile-click="${w.id}"`
      : isEdit
        ? `tabindex="0" role="button" aria-pressed="${selected}" aria-label="选择模块：${escapeHtml(w.title)}"`
        : "";

    return `
      <${tag} class="${classes}" style="${style}" data-widget-id="${w.id}" data-accent="${w.accent || meta.accent}" ${extraAttr}>
        <div class="tile__header">
          <div class="tile__title-group">
            ${svgIcon(w.kind, "icon icon--sm tile__icon")}
            <span class="tile__title">${escapeHtml(w.title)}</span>
          </div>
          ${rightHead ? `<div class="tile__title-group">${rightHead}</div>` : ""}
        </div>
        <div class="tile__body">${body}</div>
        ${isEdit ? `<span class="tile__resize-handle" aria-hidden="true"></span>` : ""}
      </${tag}>
    `;
  }

  function renderDeckGrid(flipDir = null) {
    const page = currentPage();
    const grid = $("#deck-grid");
    grid.style.setProperty("--deck-cols", page.columns);

    const isEdit = state.view === "edit";
    let slotsHtml = "";
    if (isEdit) {
      const maxRow = Math.max(3, ...page.widgets.map((w) => w.y + w.h)) + 1;
      const occupied = new Set();
      page.widgets.forEach((w) => {
        for (let r = w.y; r < w.y + w.h; r++) {
          for (let c = w.x; c < w.x + w.w; c++) occupied.add(`${c},${r}`);
        }
      });
      for (let r = 0; r < maxRow; r++) {
        for (let c = 0; c < page.columns; c++) {
          if (!occupied.has(`${c},${r}`)) {
            slotsHtml += `<div class="edit-slot" style="grid-column:${c + 1};grid-row:${r + 1}" aria-hidden="true"></div>`;
          }
        }
      }
    }

    grid.innerHTML = slotsHtml + page.widgets.map(renderTileContent).join("");

    grid.classList.remove("is-flipping-next", "is-flipping-prev");
    if (flipDir) {
      void grid.offsetWidth;
      grid.classList.add(flipDir === "next" ? "is-flipping-next" : "is-flipping-prev");
    }

    // Bind faders
    bindFaders(grid, (key, val) => {
      if (key.startsWith("vol-")) {
        state.audio.volume = val;
        if (state.audio.muted && val > 0) {
          state.audio.muted = false;
          renderDeckGrid();
        }
      } else if (key.startsWith("mic-")) {
        state.input.volume = val;
        if (state.input.muted && val > 0) {
          state.input.muted = false;
          renderDeckGrid();
        }
      } else if (key.startsWith("disp-")) {
        const d = state.displays.find((x) => key.startsWith(`disp-${x.id}-`));
        if (d) d.brightness = val;
      } else if (key.startsWith("sdr-")) {
        const d = state.displays.find((x) => key.startsWith(`sdr-${x.id}-`));
        if (d) d.sdr = val;
      }
    });

    // Bind mute buttons inside tiles
    grid.querySelectorAll('[data-action="toggle-output-mute"]').forEach((btn) => {
      btn.addEventListener("click", (e) => {
        e.stopPropagation();
        state.audio.muted = !state.audio.muted;
        renderDeckGrid();
      });
    });
    grid.querySelectorAll('[data-action="toggle-input-mute"]').forEach((btn) => {
      btn.addEventListener("click", (e) => {
        e.stopPropagation();
        state.input.muted = !state.input.muted;
        renderDeckGrid();
      });
    });

    // Bind interactive tiles (normal mode)
    grid.querySelectorAll("[data-tile-click]").forEach((tileEl) => {
      tileEl.addEventListener("click", () => {
        const w = page.widgets.find((item) => item.id === tileEl.dataset.tileClick);
        if (!w) return;
        if (w.kind === "audio-cycle") {
          const ring = cycleDevicesFor(w.target);
          if (ring.length >= 2) {
            const next = nextInCycle(ring);
            setDefaultOutput(next.id);
            showToast(`已切换到 ${next.name}`);
          }
        } else if (w.kind === "audio-device" && w.target) {
          const dev = state.audio.devices.find((d) => d.id === w.target);
          if (dev) {
            setDefaultOutput(dev.id);
            showToast(`已切换到 ${dev.name}`);
          }
        } else if (w.kind === "bluetooth") {
          const phone = state.bluetooth.find((p) => p.id === w.target) || state.bluetooth[0];
          if (phone) {
            state.connectedBluetoothId = state.connectedBluetoothId === phone.id ? null : phone.id;
            showToast(state.connectedBluetoothId ? `已连接 ${phone.name}` : `已断开 ${phone.name}`);
            renderDeckGrid();
          }
        } else if (w.kind === "scene") {
          const sc = state.scenes.find((s) => s.id === w.target) || state.scenes[0];
          if (sc) {
            sc.status = "执行中…";
            renderDeckGrid();
            setTimeout(() => {
              sc.status = `已完成 ${sc.steps} 步`;
              renderDeckGrid();
              showToast(`场景「${sc.name}」已执行`);
            }, 350);
          }
        } else if (w.kind === "action") {
          const act = state.actions.find((a) => a.id === w.target) || state.actions[0];
          if (act) showToast(`已触发「${act.name}」`);
        }
      });
    });

    // Bind tile selection in edit mode (click or Enter/Space, no per-tile buttons)
    if (isEdit) {
      // Keep keyboard Tab navigation clean tile-to-tile by disabling inner range inputs during edit
      grid.querySelectorAll(".fader__input").forEach((inp) => {
        inp.setAttribute("tabindex", "-1");
      });

      const selectTile = (id, openSheetIfNarrow = false, restoreFocus = false) => {
        state.selectedWidgetId = id;
        if (openSheetIfNarrow && window.innerWidth <= 859) {
          state.sheetOpen = true;
          $("#view-deck").classList.add("is-sheet-open");
        }
        renderDeckGrid();
        renderInspector();
        if (restoreFocus) {
          const nextEl = grid.querySelector(`[data-widget-id="${id}"]`);
          if (nextEl) nextEl.focus();
        }
      };

      grid.querySelectorAll("[data-widget-id]").forEach((el) => {
        el.addEventListener("click", () => {
          selectTile(el.dataset.widgetId, true, false);
        });
        el.addEventListener("keydown", (e) => {
          if (e.key === "Enter" || e.key === " ") {
            e.preventDefault();
            selectTile(el.dataset.widgetId, true, true);
          }
        });
      });
    }
  }

  /* ---- Render Edit Mode: Palette & Inspector ---- */
  function renderPalette() {
    const list = $("#palette-list");
    list.innerHTML = Object.entries(KIND_META).map(([kind, meta]) => `
      <button class="palette-chip" type="button" data-add-kind="${kind}">
        ${svgIcon(kind, "icon icon--sm")}
        <span>${meta.label}</span>
      </button>
    `).join("");

    list.querySelectorAll("[data-add-kind]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const kind = btn.dataset.addKind;
        const meta = KIND_META[kind];
        const page = currentPage();
        const maxY = page.widgets.reduce((m, w) => Math.max(m, w.y + w.h), 0);
        const w = Math.min(meta.w, page.columns);
        const newWidget = {
          id: "w-" + Date.now().toString(36),
          kind,
          title: meta.label,
          x: 0,
          y: maxY,
          w,
          h: meta.h,
          target: kind === "display-brightness" || kind === "display-sdr" ? state.displays[0].id
                : kind === "audio-device" ? state.audio.devices[1]?.id || state.audio.devices[0].id
                : kind === "action" ? state.actions[0].id
                : kind === "scene" ? state.scenes[0].id
                : kind === "bluetooth" ? state.bluetooth[0].id
                : null,
          accent: meta.accent,
          text: kind === "note" ? "新备注内容" : undefined
        };
        page.widgets.push(newWidget);
        state.selectedWidgetId = newWidget.id;
        renderDeckGrid();
        renderInspector();
        showToast(`已添加「${meta.label}」`);
      });
    });
  }

  function renderInspector() {
    const body = $("#inspector-body");
    const page = currentPage();
    const w = page.widgets.find((item) => item.id === state.selectedWidgetId);
    if (!w) {
      body.innerHTML = `<p class="panel__prose">点选画布中的任意模块，或从下方模块库添加新模块。</p>`;
      return;
    }

    const needsCycle = w.kind === "audio-cycle";
    const targetOptions = (() => {
      if (w.kind === "audio-device") return state.audio.devices.map((d) => ({ id: d.id, name: d.name }));
      if (w.kind === "display-brightness" || w.kind === "display-sdr") return state.displays.map((d) => ({ id: d.id, name: d.name }));
      if (w.kind === "action") return state.actions.map((a) => ({ id: a.id, name: a.name }));
      if (w.kind === "scene") return state.scenes.map((s) => ({ id: s.id, name: s.name }));
      if (w.kind === "bluetooth") return state.bluetooth.map((b) => ({ id: b.id, name: b.name }));
      return [];
    })();

    const selectedCycle = w.target ? new Set(w.target.split("|")) : null;

    body.innerHTML = `
      <div style="display:flex;flex-direction:column;gap:12px;">
        <label class="field">
          <span class="field__label">显示名称</span>
          <input id="insp-title" class="input" type="text" value="${escapeHtml(w.title)}">
        </label>

        <label class="field">
          <span class="field__label">模块类型</span>
          <select id="insp-kind" class="select">
            ${Object.entries(KIND_META).map(([k, m]) => `<option value="${k}" ${k === w.kind ? "selected" : ""}>${m.label}</option>`).join("")}
          </select>
        </label>

        ${needsCycle ? `
          <div class="field">
            <span class="field__label">循环输出范围</span>
            <div class="cycle-checklist">
              ${state.audio.devices.map((d) => `
                <label class="check-row">
                  <input type="checkbox" class="js-cycle-check" value="${d.id}" ${!selectedCycle || selectedCycle.has(d.id) ? "checked" : ""}>
                  <span>${escapeHtml(d.name)}</span>
                </label>
              `).join("")}
            </div>
          </div>
        ` : targetOptions.length > 0 ? `
          <label class="field">
            <span class="field__label">绑定设备或操作</span>
            <select id="insp-target" class="select">
              ${targetOptions.map((o) => `<option value="${o.id}" ${o.id === w.target ? "selected" : ""}>${escapeHtml(o.name)}</option>`).join("")}
            </select>
          </label>
        ` : `
          <div class="field">
            <span class="field__label">绑定设备</span>
            <div class="tile__meta">自动跟随系统默认设备</div>
          </div>
        `}

        ${w.kind === "note" ? `
          <label class="field">
            <span class="field__label">文字内容</span>
            <textarea id="insp-text" class="textarea">${escapeHtml(w.text || "")}</textarea>
          </label>
        ` : ""}

        <div class="field">
          <span class="field__label">强调色</span>
          <div class="swatch-row">
            ${ACCENTS.map((a) => `
              <button class="swatch ${w.accent === a.key ? "is-selected" : ""}" type="button"
                      data-swatch="${a.key}" title="${a.label}" aria-label="${a.label}" aria-pressed="${w.accent === a.key}">
                <span class="swatch__dot" style="background:${a.varName}"></span>
              </button>
            `).join("")}
          </div>
        </div>

        <div class="field">
          <span class="field__label">尺寸（当前 ${w.w} × ${w.h} 格）</span>
          <div class="size-controls">
            <button class="size-btn" type="button" data-resize="w-" aria-label="减小宽度">宽 −</button>
            <button class="size-btn" type="button" data-resize="w+" aria-label="增加宽度">宽 +</button>
            <button class="size-btn" type="button" data-resize="h-" aria-label="减小高度">高 −</button>
            <button class="size-btn" type="button" data-resize="h+" aria-label="增加高度">高 +</button>
          </div>
        </div>

        <details class="coord-details">
          <summary>坐标位置（列 ${w.x}，行 ${w.y}）</summary>
          <div class="coord-grid">
            <label class="field">
              <span class="field__label">列 X</span>
              <input id="insp-x" class="input" type="number" min="0" max="${page.columns - w.w}" value="${w.x}">
            </label>
            <label class="field">
              <span class="field__label">行 Y</span>
              <input id="insp-y" class="input" type="number" min="0" max="23" value="${w.y}">
            </label>
          </div>
        </details>

        <div class="inspector__actions">
          <button id="insp-apply" class="btn btn--primary" type="button">应用修改</button>
          <button id="insp-remove" class="btn btn--danger" type="button">移除模块</button>
        </div>
      </div>
    `;

    body.querySelectorAll("[data-swatch]").forEach((btn) => {
      btn.addEventListener("click", () => {
        w.accent = btn.dataset.swatch;
        renderDeckGrid();
        renderInspector();
      });
    });

    body.querySelectorAll("[data-resize]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const op = btn.dataset.resize;
        if (op === "w-") w.w = Math.max(1, w.w - 1);
        if (op === "w+") w.w = Math.min(page.columns - w.x, w.w + 1);
        if (op === "h-") w.h = Math.max(1, w.h - 1);
        if (op === "h+") w.h = Math.min(4, w.h + 1);
        renderDeckGrid();
        renderInspector();
      });
    });

    $("#insp-kind").addEventListener("change", (e) => {
      w.kind = e.target.value;
      w.title = KIND_META[w.kind].label;
      w.target = null;
      renderDeckGrid();
      renderInspector();
    });

    $("#insp-apply").addEventListener("click", () => {
      w.title = $("#insp-title").value.trim() || KIND_META[w.kind].label;
      const targetSel = $("#insp-target");
      if (targetSel) w.target = targetSel.value;
      const noteEl = $("#insp-text");
      if (noteEl) w.text = noteEl.value;
      const xEl = $("#insp-x");
      const yEl = $("#insp-y");
      if (xEl && yEl) {
        const nx = parseInt(xEl.value, 10);
        const ny = parseInt(yEl.value, 10);
        if (!Number.isNaN(nx)) w.x = Math.max(0, Math.min(page.columns - w.w, nx));
        if (!Number.isNaN(ny)) w.y = Math.max(0, Math.min(23, ny));
      }
      if (w.kind === "audio-cycle") {
        const checked = [...body.querySelectorAll(".js-cycle-check:checked")].map((c) => c.value);
        if (checked.length < 2) {
          showToast("循环输出至少选择两个设备");
          return;
        }
        w.target = checked.length === state.audio.devices.length ? null : checked.join("|");
      }
      renderDeckGrid();
      showToast("草稿已更新");
    });

    $("#insp-remove").addEventListener("click", () => {
      page.widgets = page.widgets.filter((item) => item.id !== w.id);
      state.selectedWidgetId = page.widgets[0]?.id || null;
      state.sheetOpen = false;
      $("#view-deck").classList.remove("is-sheet-open");
      renderDeckGrid();
      renderInspector();
      showToast("已移除模块");
    });
  }

  /* ---- Render Studio (Audio Section) ---- */
  function renderStudioAudio() {
    const grid = $("#studio-audio-grid");
    const out = defaultOutput();
    const mic = defaultInput();

    grid.innerHTML = `
      <article class="panel">
        <div class="panel__head">
          <div class="panel__title-group">
            ${svgIcon("output-volume", "icon tile__icon")}
            <h2 class="panel__title">音频输出</h2>
          </div>
          ${state.audio.muted ? `<span class="tag tag--danger">已静音</span>` : `<span class="tag tag--accent">默认通道</span>`}
        </div>

        <div class="device-list" role="radiogroup" aria-label="音频输出设备">
          ${state.audio.devices.map((d) => `
            <div class="device-row">
              <button class="device-select ${d.isDefault ? "is-current" : ""}" type="button"
                      role="radio" aria-checked="${d.isDefault}" data-select-output="${d.id}">
                <span class="device-radio" aria-hidden="true"></span>
                <span class="device-name">${escapeHtml(d.name)}</span>
                ${d.isDefault ? `<span class="tag tag--accent">当前</span>` : ""}
              </button>
              ${!d.isDefault ? `
                <button class="btn btn--ghost btn--icon" type="button" data-pin-label="${escapeHtml(d.name)}"
                        title="固定到控制面" aria-label="将 ${escapeHtml(d.name)} 固定到控制面">
                  ${svgIcon("pin", "icon icon--sm")}
                </button>
              ` : ""}
            </div>
          `).join("")}
        </div>

        <div class="fader-block">
          <div class="fader-block__label">
            <span>主音量</span>
            <span>${escapeHtml(out.name)}</span>
          </div>
          ${renderFaderHtml({
            id: "studio-out-vol",
            label: "主音量",
            value: state.audio.volume,
            color: "accent",
            muted: state.audio.muted
          })}
        </div>

        <div class="action-bar">
          <button id="studio-out-mute" class="btn ${state.audio.muted ? "btn--muted-active" : ""}" type="button">
            ${svgIcon(state.audio.muted ? "output-volume" : "mute", "icon icon--sm")}
            <span>${state.audio.muted ? "取消输出静音" : "输出静音"}</span>
          </button>
          <button class="btn btn--ghost" type="button" data-pin-label="主音量">
            ${svgIcon("pin", "icon icon--sm")}
            <span>固定主音量</span>
          </button>
          <button class="btn btn--ghost" type="button" data-pin-label="循环输出">
            ${svgIcon("audio-cycle", "icon icon--sm")}
            <span>固定循环输出</span>
          </button>
        </div>
      </article>

      <article class="panel">
        <div class="panel__head">
          <div class="panel__title-group">
            ${svgIcon("input-volume", "icon")}
            <h2 class="panel__title">麦克风</h2>
          </div>
          ${state.input.muted ? `<span class="tag tag--danger">已静音</span>` : `<span class="tag tag--sage">收音中</span>`}
        </div>

        <div class="device-list" role="radiogroup" aria-label="麦克风输入设备">
          ${state.input.devices.map((d) => `
            <div class="device-row">
              <button class="device-select ${d.isDefault ? "is-current" : ""}" type="button"
                      role="radio" aria-checked="${d.isDefault}" data-select-input="${d.id}">
                <span class="device-radio" aria-hidden="true"></span>
                <span class="device-name">${escapeHtml(d.name)}</span>
                ${d.isDefault ? `<span class="tag tag--sage">当前</span>` : ""}
              </button>
            </div>
          `).join("")}
        </div>

        <div class="fader-block">
          <div class="fader-block__label">
            <span>输入音量</span>
            <span>${escapeHtml(mic.name)}</span>
          </div>
          ${renderFaderHtml({
            id: "studio-in-vol",
            label: "输入音量",
            value: state.input.volume,
            color: "sage",
            muted: state.input.muted
          })}
        </div>

        <div class="action-bar">
          <button id="studio-in-mute" class="btn ${state.input.muted ? "btn--muted-active" : ""}" type="button">
            ${svgIcon(state.input.muted ? "input-volume" : "mic-off", "icon icon--sm")}
            <span>${state.input.muted ? "取消麦克风静音" : "麦克风静音"}</span>
          </button>
          <button class="btn btn--ghost" type="button" data-pin-label="麦克风">
            ${svgIcon("pin", "icon icon--sm")}
            <span>固定到控制面</span>
          </button>
        </div>
      </article>

      <article class="panel panel--full">
        <div class="panel__head">
          <div class="panel__title-group">
            ${svgIcon("sync", "icon")}
            <h2 class="panel__title">通信设备跟随</h2>
          </div>
          <span class="tag ${state.commsSync.output || state.commsSync.input ? "tag--sage" : ""}">
            ${state.commsSync.output || state.commsSync.input ? "同步已启用" : "未启用"}
          </span>
        </div>

        <p class="panel__prose">
          Discord、Teams 等语音软件选用「默认」时，使用的是 Windows 的默认通信设备。开启后，无论在 DeckHand 还是任务栏切换设备，通信设备都会自动同步。
        </p>

        <div class="sync-list">
          <div class="sync-row" data-toggle-sync="output" tabindex="0" role="switch" aria-checked="${state.commsSync.output}">
            <div class="sync-row__info">
              <span class="sync-row__title">播放：通信设备跟随默认输出</span>
              <span class="sync-row__sub">当前通信设备：${escapeHtml(out.name)}</span>
            </div>
            <span class="switch" aria-checked="${state.commsSync.output}" aria-hidden="true"></span>
          </div>

          <div class="sync-row" data-toggle-sync="input" tabindex="0" role="switch" aria-checked="${state.commsSync.input}">
            <div class="sync-row__info">
              <span class="sync-row__title">录音：通信麦克风跟随默认麦克风</span>
              <span class="sync-row__sub">当前通信设备：${escapeHtml(mic.name)}</span>
            </div>
            <span class="switch" aria-checked="${state.commsSync.input}" aria-hidden="true"></span>
          </div>
        </div>

        ${state.commsSync.externalService ? `
          <div class="advisory" role="note">
            ${svgIcon("alert", "icon icon--sm")}
            <span>检测到 CommunicationDeviceSwitcherService 仍已安装。它与此处的通信跟随功能相同，确认运行正常后可在「应用和功能」中卸载。</span>
          </div>
        ` : ""}
      </article>
    `;

    grid.querySelectorAll("[data-select-output]").forEach((btn) => {
      btn.addEventListener("click", () => {
        setDefaultOutput(btn.dataset.selectOutput);
        showToast("默认输出已切换");
      });
    });

    grid.querySelectorAll("[data-select-input]").forEach((btn) => {
      btn.addEventListener("click", () => {
        setDefaultInput(btn.dataset.selectInput);
        showToast("默认麦克风已切换");
      });
    });

    bindFaders(grid, (key, val) => {
      if (key === "studio-out-vol") {
        state.audio.volume = val;
        if (state.audio.muted && val > 0) {
          state.audio.muted = false;
          renderStudioAudio();
        }
      } else if (key === "studio-in-vol") {
        state.input.volume = val;
        if (state.input.muted && val > 0) {
          state.input.muted = false;
          renderStudioAudio();
        }
      }
    });

    $("#studio-out-mute").addEventListener("click", () => {
      state.audio.muted = !state.audio.muted;
      renderStudioAudio();
    });

    $("#studio-in-mute").addEventListener("click", () => {
      state.input.muted = !state.input.muted;
      renderStudioAudio();
    });

    grid.querySelectorAll("[data-toggle-sync]").forEach((row) => {
      const toggle = () => {
        const key = row.dataset.toggleSync;
        state.commsSync[key] = !state.commsSync[key];
        renderStudioAudio();
      };
      row.addEventListener("click", toggle);
      row.addEventListener("keydown", (e) => {
        if (e.key === " " || e.key === "Enter") { e.preventDefault(); toggle(); }
      });
    });

    grid.querySelectorAll("[data-pin-label]").forEach((btn) => {
      btn.addEventListener("click", () => showToast(`已将「${btn.dataset.pinLabel}」固定到控制面`));
    });
  }

  /* ---- Render Tray Flyout ---- */
  function renderFlyout() {
    const panel = $("#flyout-panel");
    const out = defaultOutput();

    panel.innerHTML = `
      <header class="flyout-head">
        <div class="flyout-head__left">
          <span class="brand-mark" aria-hidden="true">
            <svg viewBox="0 0 28 28" width="22" height="22" fill="none">
              <rect x="1" y="1" width="26" height="26" rx="6" fill="var(--bg-inset)" stroke="var(--border-strong)" stroke-width="1.2"/>
              <rect x="5" y="5" width="7.5" height="7.5" rx="2" fill="var(--text-muted)" opacity="0.55"/>
              <rect x="15.5" y="5" width="7.5" height="7.5" rx="2" fill="var(--accent)"/>
              <rect x="5" y="15.5" width="7.5" height="7.5" rx="2" fill="var(--text-muted)" opacity="0.55"/>
              <rect x="15.5" y="15.5" width="7.5" height="7.5" rx="2" fill="var(--text-muted)" opacity="0.55"/>
            </svg>
          </span>
          <div>
            <div class="flyout-title">快速控制</div>
            <div class="flyout-time tabular">14:08</div>
          </div>
        </div>

        <div class="flyout-head__actions">
          <button id="flyout-to-deck" class="btn btn--ghost btn--icon" type="button" title="打开控制面" aria-label="打开控制面">
            ${svgIcon("scene", "icon icon--sm")}
          </button>
          <button id="flyout-to-studio" class="btn btn--ghost btn--icon" type="button" title="打开工作室" aria-label="打开工作室">
            <svg class="icon icon--sm" viewBox="0 0 24 24"><path d="M4 6h16M4 12h10M4 18h14"/><circle cx="18" cy="12" r="2"/></svg>
          </button>
          <button id="flyout-theme" class="btn btn--ghost btn--icon" type="button" title="切换深浅主题" aria-label="切换深浅主题">
            ${svgIcon("display-brightness", "icon icon--sm")}
          </button>
        </div>
      </header>

      <div class="flyout-section">
        <div class="flyout-section__label">音频输出</div>
        <div class="flyout-control">
          <div class="flyout-control__meta">
            <span class="flyout-control__name">${escapeHtml(out.name)}</span>
            ${state.audio.muted ? `<span class="tag tag--danger">已静音</span>` : ""}
          </div>
          <div class="tile__fader-row">
            ${renderFaderHtml({
              id: "flyout-vol",
              label: "主音量",
              value: state.audio.volume,
              color: "accent",
              muted: state.audio.muted
            })}
            <button id="flyout-mute" class="btn btn--icon ${state.audio.muted ? "btn--muted-active" : ""}" type="button"
                    title="${state.audio.muted ? "取消静音" : "静音"}" aria-label="${state.audio.muted ? "取消静音" : "静音"}">
              ${svgIcon(state.audio.muted ? "mute" : "output-volume")}
            </button>
          </div>
        </div>
      </div>

      <div class="flyout-section">
        <div class="flyout-section__label">显示器亮度</div>
        ${state.displays.map((d) => `
          <div class="flyout-control">
            <div class="flyout-control__meta">
              <span class="flyout-control__name">${escapeHtml(d.name)}</span>
              <span class="tag ${d.mode === "HDR" ? "tag--ochre" : ""}">${d.mode}</span>
            </div>
            ${renderFaderHtml({
              id: `flyout-disp-${d.id}`,
              label: `${d.name} 硬件亮度`,
              value: d.brightness,
              color: "ochre"
            })}
          </div>
        `).join("")}
      </div>
    `;

    bindFaders(panel, (key, val) => {
      if (key === "flyout-vol") {
        state.audio.volume = val;
        if (state.audio.muted && val > 0) {
          state.audio.muted = false;
          renderFlyout();
        }
      } else if (key.startsWith("flyout-disp-")) {
        const id = key.replace("flyout-disp-", "");
        const d = state.displays.find((x) => x.id === id);
        if (d) d.brightness = val;
      }
    });

    $("#flyout-mute").addEventListener("click", () => {
      state.audio.muted = !state.audio.muted;
      renderFlyout();
    });
    $("#flyout-to-deck").addEventListener("click", () => setView("deck"));
    $("#flyout-to-studio").addEventListener("click", () => setView("studio"));
    $("#flyout-theme").addEventListener("click", () => setTheme(state.theme === "dark" ? "light" : "dark"));
  }

  function renderAll() {
    renderPageTabs();
    renderDeckGrid();
    if (state.view === "edit") {
      renderPalette();
      renderInspector();
    }
    if (state.view === "studio") {
      renderStudioAudio();
    }
    if (state.view === "flyout") {
      renderFlyout();
    }
  }

  /* ---- Global Chrome Event Wiring ---- */
  $("#btn-enter-edit").addEventListener("click", () => setView("edit"));
  $("#btn-open-studio").addEventListener("click", () => setView("studio"));
  $("#btn-open-flyout").addEventListener("click", () => setView("flyout"));
  $("#btn-studio-to-deck").addEventListener("click", () => setView("deck"));
  $("#btn-studio-flyout").addEventListener("click", () => setView("flyout"));

  $("#btn-cancel-edit").addEventListener("click", () => {
    if (editSnapshot) state.pages = editSnapshot;
    editSnapshot = null;
    state.sheetOpen = false;
    setView("deck");
    showToast("已取消未保存的修改");
  });

  $("#btn-save-edit").addEventListener("click", () => {
    editSnapshot = null;
    state.sheetOpen = false;
    setView("deck");
    showToast("布局已保存");
  });

  $("#btn-add-page").addEventListener("click", () => {
    const num = state.pages.length + 1;
    const id = "page-" + Date.now().toString(36);
    state.pages.push({ id, name: `新页面 ${num}`, columns: 3, widgets: [] });
    state.activePageId = id;
    state.selectedWidgetId = null;
    renderAll();
    showToast("已新建控制页");
  });

  $("#btn-open-inspector").addEventListener("click", () => {
    state.sheetOpen = !state.sheetOpen;
    $("#view-deck").classList.toggle("is-sheet-open", state.sheetOpen);
    if (state.sheetOpen) renderInspector();
  });

  $("#btn-close-sheet").addEventListener("click", () => {
    state.sheetOpen = false;
    $("#view-deck").classList.remove("is-sheet-open");
  });

  $("#inspector-backdrop").addEventListener("click", () => {
    state.sheetOpen = false;
    $("#view-deck").classList.remove("is-sheet-open");
  });

  $("#btn-studio-refresh").addEventListener("click", () => {
    const now = new Date();
    const pad = (n) => String(n).padStart(2, "0");
    state.lastObserved = `${pad(now.getHours())}:${pad(now.getMinutes())}:${pad(now.getSeconds())}`;
    $("#studio-observed").textContent = `更新于 ${state.lastObserved}`;
    showToast("已刷新主机状态");
  });

  document.querySelectorAll(".js-theme-toggle").forEach((btn) => {
    btn.addEventListener("click", () => setTheme(state.theme === "dark" ? "light" : "dark"));
  });

  document.querySelectorAll("[data-section]").forEach((btn) => {
    btn.addEventListener("click", () => {
      if (btn.dataset.section !== "audio") {
        showToast("原型仅展示「音频」分区，其余分区结构一致");
      }
    });
  });

  /* ---- Initial Boot from Query Params / Hash ---- */
  const params = new URLSearchParams(window.location.search);
  const hashView = window.location.hash.replace("#", "").trim();
  const initialTheme = params.get("theme") || "dark";
  const initialView = params.get("view") || hashView || "deck";

  setTheme(initialTheme);
  setView(initialView);
})();
