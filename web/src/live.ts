/** Live regeneration while settings change: wait for input to pause, never overlap runs. */

export interface LiveOptions {
  /** Quiet time after the last request before a generation starts. */
  delayMs: number;
  /** Whether a generation is running now. */
  busy: () => boolean;
  /** Starts one generation; the caller reports its end through `settled`. */
  start: () => void;
  setTimer: (run: () => void, delay: number) => number;
  clearTimer: (id: number) => void;
}

export class LiveUpdates {
  private readonly options: LiveOptions;
  private timer: number | undefined;
  private pending = false;

  constructor(options: LiveOptions) {
    this.options = options;
  }

  /** Asks for a generation once input pauses; requests while one runs coalesce into one follow-up. */
  request(): void {
    this.clear();
    this.timer = this.options.setTimer(() => this.fire(), this.options.delayMs);
  }

  /** Reports that a generation ended, starting the coalesced follow-up if one was asked for. */
  settled(): void {
    if (!this.pending) return;
    this.pending = false;
    this.request();
  }

  /** Drops any scheduled or pending update. */
  cancel(): void {
    this.clear();
    this.pending = false;
  }

  private fire(): void {
    this.timer = undefined;
    if (this.options.busy()) this.pending = true;
    else this.options.start();
  }

  private clear(): void {
    if (this.timer === undefined) return;
    this.options.clearTimer(this.timer);
    this.timer = undefined;
  }
}

export interface FlagStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

/** Reads a stored on/off preference; anything unreadable or unexpected means `fallback`. */
export function readFlag(storage: FlagStorage | null, key: string, fallback: boolean): boolean {
  try {
    const value = storage?.getItem(key);
    return value === '1' ? true : value === '0' ? false : fallback;
  } catch {
    return fallback;
  }
}

/** Stores an on/off preference when storage allows it. */
export function writeFlag(storage: FlagStorage | null, key: string, value: boolean): void {
  try {
    storage?.setItem(key, value ? '1' : '0');
  } catch {
    // Storage can be disabled or full; the preference then lasts for this page only.
  }
}

/** A generation time for the status line: whole milliseconds below a second, tenths of seconds above. */
export function formatDuration(ms: number): string {
  if (ms < 1) return '<1 ms';
  if (ms < 999.5) return `${Math.round(ms)} ms`;
  return `${(ms / 1000).toFixed(1)} s`;
}
