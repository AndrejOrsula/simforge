import {
  MAX_RECIPE_BYTES,
  type AssetReport,
  type GenerationResult,
} from './types.ts';

const DEFAULT_TIMEOUT_MS = 30_000;
const MAX_UINT64 = 18_446_744_073_709_551_615n;

interface GeneratorOptions {
  wasmUrl?: string;
  timeoutMs?: number;
  /** Worker name shown in developer tools; defaults to `simforge-generator`. */
  name?: string;
}

interface WorkerResultMessage {
  type: 'result';
  id: number;
  report: AssetReport;
  glb: ArrayBuffer;
}

interface WorkerErrorMessage {
  type: 'error';
  id: number;
  name: string;
  message: string;
}

type WorkerResponse = WorkerResultMessage | WorkerErrorMessage;

interface PendingGeneration {
  id: number;
  resolve: (result: GenerationResult) => void;
  reject: (reason: Error) => void;
  timeout: ReturnType<typeof setTimeout>;
}

function abortError(message: string): Error {
  const error = new Error(message);
  error.name = 'AbortError';
  return error;
}

/** The worker's error; only a timeout keeps its name, so callers can tell it apart. */
function workerError(message: WorkerErrorMessage): Error {
  const error = new Error(message.message);
  if (message.name === 'TimeoutError') error.name = message.name;
  return error;
}

function validateInput(recipe: string, seed: string): void {
  if (typeof recipe !== 'string') throw new TypeError('Recipe must be a JSON string');
  if (new TextEncoder().encode(recipe).byteLength > MAX_RECIPE_BYTES) {
    throw new RangeError(`Recipe JSON must be at most ${MAX_RECIPE_BYTES} bytes`);
  }
  if (seed.length > 20 || !/^(0|[1-9][0-9]*)$/.test(seed) || BigInt(seed) > MAX_UINT64) {
    throw new RangeError('Seed must be a decimal unsigned 64-bit integer');
  }
}

export class Generator {
  private worker: Worker | undefined;
  private pending: PendingGeneration | undefined;
  private nextId = 1;
  private disposed = false;
  private readonly timeoutMs: number;
  private readonly configuredWasmUrl: string | undefined;
  private readonly name: string;

  constructor(options: GeneratorOptions = {}) {
    this.timeoutMs = options.timeoutMs ?? DEFAULT_TIMEOUT_MS;
    this.configuredWasmUrl = options.wasmUrl;
    this.name = options.name ?? 'simforge-generator';
    if (!Number.isFinite(this.timeoutMs) || this.timeoutMs <= 0) {
      throw new RangeError('Generator timeout must be a positive finite number');
    }
  }

  generate(recipe: string, seed: string): Promise<GenerationResult> {
    if (this.disposed) return Promise.reject(new Error('Generator has been disposed'));
    try {
      validateInput(recipe, seed);
    } catch (error) {
      return Promise.reject(error);
    }
    if (this.pending) {
      this.terminateWorker();
      this.rejectPending(abortError('Generation superseded by a newer request'));
    }

    let worker: Worker;
    let wasmUrl: string;
    try {
      wasmUrl = this.wasmUrl();
      worker = this.ensureWorker();
    } catch (error) {
      return Promise.reject(error);
    }
    const id = this.nextId++;
    return new Promise<GenerationResult>((resolve, reject) => {
      const timeout = setTimeout(() => {
        if (this.pending?.id !== id) return;
        this.terminateWorker();
        this.rejectPending(Object.assign(new Error(`Generation exceeded the ${this.timeoutMs} ms time limit`), { name: 'TimeoutError' }));
      }, this.timeoutMs);
      this.pending = { id, resolve, reject, timeout };
      try {
        worker.postMessage({ type: 'generate', id, recipe, seed, wasmUrl });
      } catch (error) {
        this.terminateWorker();
        this.rejectPending(error instanceof Error ? error : new Error(String(error)));
      }
    });
  }

  cancel(): void {
    if (!this.pending) return;
    this.terminateWorker();
    this.rejectPending(abortError('Generation cancelled'));
  }

  dispose(): void {
    this.disposed = true;
    this.terminateWorker();
    if (this.pending) this.rejectPending(abortError('Generator disposed during generation'));
  }

  private wasmUrl(): string {
    if (this.configuredWasmUrl) return this.configuredWasmUrl;
    const base = globalThis.document?.baseURI;
    if (!base) throw new Error('Cannot resolve the WASM URL: document.baseURI is unavailable');
    return new URL('wasm/simforge_web.js', base).href;
  }

  private ensureWorker(): Worker {
    if (!this.worker) {
      const worker = new Worker(new URL('./worker.ts', import.meta.url), {
        type: 'module',
        name: this.name,
      });
      worker.onmessage = (event: MessageEvent<WorkerResponse>) => this.handleMessage(event.data);
      worker.onerror = (event: ErrorEvent) => {
        event.preventDefault();
        this.terminateWorker();
        this.rejectPending(new Error(`SimForge worker failed: ${event.message || 'unknown worker error'}`));
      };
      worker.onmessageerror = () => {
        this.terminateWorker();
        this.rejectPending(new Error('SimForge worker returned a message that could not be decoded'));
      };
      this.worker = worker;
    }
    return this.worker;
  }

  private handleMessage(message: WorkerResponse): void {
    const pending = this.pending;
    if (!pending || message.id !== pending.id) return;
    clearTimeout(pending.timeout);
    this.pending = undefined;
    if (message.type === 'error') {
      // The worker may have cached a failed WASM initialization promise.
      this.terminateWorker();
      pending.reject(workerError(message));
      return;
    }
    if (!(message.glb instanceof ArrayBuffer) || message.glb.byteLength === 0) {
      pending.reject(new Error('SimForge worker returned an empty or invalid GLB buffer'));
      return;
    }
    pending.resolve({ report: message.report, glb: new Uint8Array(message.glb) });
  }

  private rejectPending(error: Error): void {
    const pending = this.pending;
    if (!pending) return;
    clearTimeout(pending.timeout);
    this.pending = undefined;
    pending.reject(error);
  }

  private terminateWorker(): void {
    this.worker?.terminate();
    this.worker = undefined;
  }
}
