const modifiers = ["CTRL", "ALT", "SHIFT", "WIN"];
const normal = /^(?:[A-Z0-9]|F(?:[1-9]|1\d|2[0-4])|ENTER|SPACE|ESC|TAB|DELETE)$/;

export function normalize(text: string) {
  return text.split("+").map(token => token.trim().replace(/[a-z]/g, c => c.toUpperCase())
    .replace(/^F\s*0*(\d+)$/, "F$1")).join("+");
}

export function shortcutError(text: string) {
  const keys = normalize(text).split("+");
  if (keys.length > 5) return "tooMany";
  if (keys.some(k => !modifiers.includes(k) && !normal.test(k))) return "unsupported";
  if (new Set(keys).size !== keys.length) return "duplicate";
  if (!normal.test(keys[keys.length - 1]) || keys.slice(0,-1).some(k => !modifiers.includes(k)))
    return "oneKey";
  return null;
}

export function chord(e: Pick<KeyboardEvent, "code" | "key" | "ctrlKey" | "altKey" | "shiftKey" | "metaKey">) {
  const held = [e.ctrlKey, e.altKey, e.shiftKey, e.metaKey];
  const keys = modifiers.filter((_, i) => held[i]);
  if (!["Control", "Alt", "Shift", "Meta"].includes(e.key)) {
    const physical = /^(?:Key|Digit|Numpad)([A-Z0-9])$/.exec(e.code);
    const key = physical?.[1] ?? (e.key === " " ? "SPACE" : e.key === "Escape" ? "ESC" : e.key);
    keys.push(key);
  }
  return normalize(keys.join("+"));
}
