/**
 * 3-second inline confirmation state for destructive actions (spec §8.3).
 * First click arms a key; second click within 3 seconds executes.
 */
export interface InlineConfirm {
  readonly armedKey: string | null;
  isArmed(key: string): boolean;
  trigger(key: string, action: () => void): boolean;
  clear(): void;
}

export function createInlineConfirm(timeoutMs = 3000): InlineConfirm {
  let armedKey = $state<string | null>(null);
  let timer: ReturnType<typeof setTimeout> | null = null;

  function clear(): void {
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
    armedKey = null;
  }

  return {
    get armedKey() {
      return armedKey;
    },
    isArmed(key: string): boolean {
      return armedKey === key;
    },
    trigger(key: string, action: () => void): boolean {
      if (armedKey === key) {
        clear();
        action();
        return true;
      }
      clear();
      armedKey = key;
      timer = setTimeout(() => {
        armedKey = null;
        timer = null;
      }, timeoutMs);
      return false;
    },
    clear,
  };
}
