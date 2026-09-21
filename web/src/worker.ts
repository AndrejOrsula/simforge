import {
  MAX_GLB_BYTES,
  MAX_OBJECTS,
  MAX_RECIPE_BYTES,
  MAX_TRIANGLES,
  MAX_VERTICES,
  type GenerationReport,
} from './types.ts';

interface GenerateRequest {
  type: 'generate';
  id: number;
  recipe: string;
  seed: string;
  wasmUrl: string;
}

type WorkerRequest = GenerateRequest;

type SimForgeWasm = {
  default(input?: string): Promise<unknown>;
  generate(recipeJson: string, seed: string): {
    report_json(): string;
    glb_bytes(): Uint8Array;
    free(): void;
  };
};

const workerScope = self as unknown as {
  onmessage: ((event: MessageEvent<WorkerRequest>) => void) | null;
  postMessage(message: unknown, transfer?: Transferable[]): void;
};
const MAX_UINT64 = 18_446_744_073_709_551_615n;
let wasmReady: Promise<SimForgeWasm> | undefined;

function getWasm(url: string): Promise<SimForgeWasm> {
  if (!wasmReady) {
    wasmReady = (async () => {
      try {
        const module = await import(/* @vite-ignore */ url) as SimForgeWasm;
        await module.default();
        return module;
      } catch (error) {
        const detail = error instanceof Error ? error.message : String(error);
        throw new Error(`Could not load the SimForge WASM module at ${url}. Check that the web build includes public/wasm/simforge_web.js and its .wasm file. ${detail}`);
      }
    })();
  }
  return wasmReady;
}

function validateRequest(request: GenerateRequest): void {
  if (typeof request.recipe !== 'string' || new TextEncoder().encode(request.recipe).byteLength > MAX_RECIPE_BYTES) {
    throw new RangeError(`Recipe JSON must be at most ${MAX_RECIPE_BYTES} bytes`);
  }
  if (request.seed.length > 20 || !/^(0|[1-9][0-9]*)$/.test(request.seed) || BigInt(request.seed) > MAX_UINT64) {
    throw new RangeError('Seed must be a decimal unsigned 64-bit integer');
  }
  const url = new URL(request.wasmUrl);
  if (url.protocol !== 'http:' && url.protocol !== 'https:') {
    throw new TypeError('WASM module URL must use HTTP or HTTPS');
  }
}

function validateReport(value: unknown): GenerationReport {
  if (!value || typeof value !== 'object') throw new Error('WASM returned an invalid generation report');
  const report = value as Partial<GenerationReport>;
  const objects = report.scene?.objects;
  if (report.schema_version !== 1 || typeof report.recipe_hash !== 'string' || typeof report.seed !== 'string' ||
      !Array.isArray(objects) || !report.stats || !Array.isArray(report.quality)) {
    throw new Error('WASM returned an incomplete generation report');
  }
  if (objects.length > MAX_OBJECTS || report.stats.vertices > MAX_VERTICES || report.stats.triangles > MAX_TRIANGLES) {
    throw new RangeError('Generated geometry exceeds the web demo limits');
  }
  return report as GenerationReport;
}

workerScope.onmessage = async (event: MessageEvent<WorkerRequest>) => {
  const request = event.data;
  if (!request || request.type !== 'generate' || !Number.isSafeInteger(request.id)) return;
  try {
    validateRequest(request);
    const wasm = await getWasm(request.wasmUrl);
    const asset = wasm.generate(request.recipe, request.seed);
    try {
      const report = validateReport(JSON.parse(asset.report_json()) as unknown);
      const sourceBytes = asset.glb_bytes();
      if (sourceBytes.byteLength === 0 || sourceBytes.byteLength > MAX_GLB_BYTES) {
        throw new RangeError(`Generated GLB must be between 1 and ${MAX_GLB_BYTES} bytes`);
      }
      // Copy out of WASM memory before free() invalidates its view.
      const glb = sourceBytes.slice();
      workerScope.postMessage({ type: 'result', id: request.id, report, glb: glb.buffer }, [glb.buffer]);
    } finally {
      asset.free();
    }
  } catch (error) {
    workerScope.postMessage({
      type: 'error',
      id: request.id,
      name: error instanceof Error ? error.name : 'Error',
      message: error instanceof Error ? error.message : String(error),
    });
  }
};
