import type { AssetReport } from './types.ts';

interface GenerateRequest {
  type: 'generate';
  id: number;
  recipe: string;
  seed: string;
  wasmUrl: string;
}

type SimForgeWasm = {
  default(input?: string): Promise<unknown>;
  generate(recipeJson: string, seed: string): {
    report_json(): string;
    glb_bytes(): Uint8Array<ArrayBuffer>;
    free(): void;
  };
};

const workerScope = self as unknown as {
  onmessage: ((event: MessageEvent<GenerateRequest>) => void) | null;
  postMessage(message: unknown, transfer?: Transferable[]): void;
};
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
        throw new Error(`Could not load SimForge WASM from ${url}. Serve simforge_web.js and its .wasm file together. ${detail}`);
      }
    })();
  }
  return wasmReady;
}

function validateRequest(request: GenerateRequest): void {
  const url = new URL(request.wasmUrl);
  if (url.protocol !== 'http:' && url.protocol !== 'https:') {
    throw new TypeError('WASM module URL must use HTTP or HTTPS');
  }
}

function validateReport(value: unknown): AssetReport {
  if (!value || typeof value !== 'object') throw new Error('WASM returned an invalid generation report');
  const report = value as Partial<AssetReport>;
  const objects = report.scene?.objects;
  if (report.schema_version !== 1 || typeof report.recipe_hash !== 'string' || typeof report.seed !== 'string' ||
      !Array.isArray(objects) || !report.stats || !Array.isArray(report.quality)) {
    throw new Error('WASM returned an incomplete generation report');
  }
  return report as AssetReport;
}

workerScope.onmessage = async (event: MessageEvent<GenerateRequest>) => {
  const request = event.data;
  if (!request || request.type !== 'generate' || !Number.isSafeInteger(request.id)) return;
  try {
    validateRequest(request);
    const wasm = await getWasm(request.wasmUrl);
    const asset = wasm.generate(request.recipe, request.seed);
    try {
      const report = validateReport(JSON.parse(asset.report_json()) as unknown);
      const glb = asset.glb_bytes();
      workerScope.postMessage({ type: 'result', id: request.id, report, glb: glb.buffer }, [glb.buffer]);
    } finally {
      asset.free();
    }
  } catch (error) {
    workerScope.postMessage({
      type: 'error',
      id: request.id,
      message: error instanceof Error ? error.message : String(error),
    });
  }
};
