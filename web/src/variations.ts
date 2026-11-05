/** Seed variations: the same recipe generated at neighbouring seeds, one at a time. */

const SEED_SPACE = 1n << 64n;

/** The `count` seeds after `seed`, wrapping within the unsigned 64-bit seed range. */
export function neighborSeeds(seed: string, count: number): string[] {
  const start = BigInt(seed);
  return Array.from({ length: count }, (_, index) => ((start + BigInt(index + 1)) % SEED_SPACE).toString());
}

export interface VariationDeps<S> {
  generate(recipe: string, seed: string): Promise<S>;
  /** Draws one generated scene and returns an image URL for it. */
  render(scene: S): string;
  /** Abandons the generation in flight. */
  cancel(): void;
  show(index: number, seed: string, image: string): void;
  fail(index: number, seed: string): void;
}

export class SeedVariations<S> {
  private readonly deps: VariationDeps<S>;
  private run = 0;
  private busy = false;

  constructor(deps: VariationDeps<S>) {
    this.deps = deps;
  }

  /** Replaces any running strip with `recipe` at `seeds`; results arrive in order through `show` or `fail`. */
  async refresh(recipe: string, seeds: readonly string[]): Promise<void> {
    this.stop();
    const run = ++this.run;
    for (const [index, seed] of seeds.entries()) {
      this.busy = true;
      try {
        const scene = await this.deps.generate(recipe, seed);
        if (run !== this.run) return;
        this.deps.show(index, seed, this.deps.render(scene));
      } catch {
        if (run !== this.run) return;
        this.deps.fail(index, seed);
      }
    }
    this.busy = false;
  }

  /** Cancels the strip in flight; later results from it are dropped. */
  stop(): void {
    this.run += 1;
    if (!this.busy) return;
    this.busy = false;
    this.deps.cancel();
  }
}
