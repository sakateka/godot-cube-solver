// Generate the binary tables used by the Godot 4x4 solver from
// MrDenzzz/cube-solver (MIT), commit 950fa93285640b2e64431a74186513f31d43b613.
// Run with Node.js >= 22.6 and a checkout whose @cube/core dependency is linked.
import { writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const source = process.argv[2];
if (!source) throw new Error('Usage: node tools/generate_cube4_tables.mjs /path/to/cube-solver');
const moduleAt = (path) => pathToFileURL(resolve(source, path)).href;
const { buildReductionTables } = await import(moduleAt('packages/solver-ts/src/four/tables.ts'));
const { buildEdgePairing } = await import(moduleAt('packages/solver-ts/src/four/edge-pairing.ts'));

function save(path, arrays) {
  const chunks = [];
  for (const array of arrays) {
    const data = array instanceof Uint16Array ? Int32Array.from(array) : array;
    const length = Buffer.alloc(4);
    length.writeUInt32LE(data.byteLength);
    chunks.push(length, Buffer.from(data.buffer, data.byteOffset, data.byteLength));
  }
  writeFileSync(path, Buffer.concat(chunks));
}

const t = buildReductionTables();
save('rust/tables/reduction_tables.bin', [t.phase1, t.ctMove, t.rlMove, t.phase2, t.udMove, t.fbMove, t.pllFlip, t.centres3]);
const e = buildEdgePairing();
save('rust/tables/edge_tables.bin', [e.rawToSym, e.symToRaw, e.stabiliser, e.prune]);
