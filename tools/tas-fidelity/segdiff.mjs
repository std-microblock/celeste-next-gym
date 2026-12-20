#!/usr/bin/env node
// Per-segment diff of two tas_fidelity reports, keyed by (sid, mode, room, startRow).
//
//   node tools/tas-fidelity/segdiff.mjs <baseline.json> <candidate.json> [--json <out.json>] [--all]
//
// Classification: a segment is "improved" if the candidate scores strictly higher on
// (status ok, replayed frames, exact prefix frames), "regressed" if strictly lower, "identical"
// otherwise. Missing/added segments are counted separately. Output is a single JSON object on
// stdout plus a human summary on stderr.
import fs from 'node:fs';
import { forEachJsonArrayItem, readJsonSmall } from './lib/guard.mjs';

const args = process.argv.slice(2);
const positional = [];
let jsonOut = null;
let showAll = false;
for (let i = 0; i < args.length; i++) {
  if (args[i] === '--json') jsonOut = args[++i];
  else if (args[i] === '--all') showAll = true;
  else positional.push(args[i]);
}
if (positional.length < 2) {
  console.error('usage: segdiff.mjs <baseline.json> <candidate.json> [--json out.json] [--all]');
  process.exit(2);
}
const [basePath, candPath] = positional;

function keyOf(s) {
  return `${s.sid}|${s.mode}|${s.room}|${s.startRow}`;
}
function score(s) {
  return [s.status === 'ok' ? 1 : 0, s.frames ?? 0, s.exactPrefixFrames ?? 0];
}
function cmp(a, b) {
  for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return a[i] - b[i];
  return 0;
}
function totalsOf(report) {
  const t = report.totals ?? {};
  return {
    segments: t.segments, ok: t.ok, mismatch: t.mismatch, unsupported: t.unsupported,
    frames: t.totalFrames, exact: t.exactFrames, stalled: t.stalledFrames,
  };
}

async function load(path) {
  const map = new Map();
  let head;
  try {
    head = readJsonSmall(path, 64 * 1024 * 1024);
  } catch {
    head = null;
  }
  // Always stream the segments array; the head read is only for totals on small reports.
  const report = { totals: head?.totals ?? null };
  await forEachJsonArrayItem(path, 'segments', (s) => {
    map.set(keyOf(s), s);
  });
  return { map, report };
}

const base = await load(basePath);
const cand = await load(candPath);

const improved = [];
const regressed = [];
const changedStatus = [];
let identical = 0;
let missing = 0;
const added = [];

for (const [k, b] of base.map) {
  const c = cand.map.get(k);
  if (!c) {
    missing++;
    continue;
  }
  const d = cmp(score(c), score(b));
  if (d > 0) {
    improved.push({ key: k, before: b, after: c });
    if (b.status !== c.status) changedStatus.push({ key: k, before: b.status, after: c.status });
  } else if (d < 0) {
    regressed.push({ key: k, before: b, after: c });
    if (b.status !== c.status) changedStatus.push({ key: k, before: b.status, after: c.status });
  } else {
    identical++;
  }
}
for (const k of cand.map.keys()) if (!base.map.has(k)) added.push(k);

const delta = (field) => {
  let sum = 0;
  for (const [k, b] of base.map) {
    const c = cand.map.get(k);
    if (c) sum += (c[field] ?? 0) - (b[field] ?? 0);
  }
  return sum;
};
const okBase = [...base.map.values()].filter((s) => s.status === 'ok').length;
const okCand = [...cand.map.values()].filter((s) => s.status === 'ok').length;

const summary = {
  baseline: basePath,
  candidate: candPath,
  totals: {
    baseline: base.report.totals ?? { ok: okBase },
    candidate: cand.report.totals ?? { ok: okCand },
    okDelta: okCand - okBase,
    framesDelta: delta('frames'),
    exactDelta: delta('exactPrefixFrames'),
  },
  counts: { improved: improved.length, identical, regressed: regressed.length, missing, added: added.length },
  changedStatus,
  regressed: regressed.map((r) => ({
    key: r.key, before: r.before.status, after: r.after.status,
    frames: [r.before.frames, r.after.frames],
    exact: [r.before.exactPrefixFrames, r.after.exactPrefixFrames],
    reason: r.after.reason ?? r.after.firstMismatch?.reasons ?? null,
  })),
  improvedTop: [...improved]
    .sort((a, b) => (b.after.frames - b.before.frames) - (a.after.frames - a.before.frames))
    .slice(0, showAll ? improved.length : 25)
    .map((r) => ({
      key: r.key, before: r.before.status, after: r.after.status,
      frames: [r.before.frames, r.after.frames],
      exact: [r.before.exactPrefixFrames, r.after.exactPrefixFrames],
    })),
};

if (jsonOut) {
  const out = { ...summary, improved, regressed };
  fs.writeFileSync(jsonOut, JSON.stringify(out, null, 2));
}
process.stdout.write(JSON.stringify(summary, null, 2) + '\n');
process.stderr.write(
  `improved=${summary.counts.improved} identical=${summary.counts.identical} regressed=${summary.counts.regressed} ` +
    `missing=${missing} added=${added.length} | ok ${okBase} -> ${okCand} (${okCand - okBase >= 0 ? '+' : ''}${okCand - okBase}) ` +
    `frames ${summary.totals.framesDelta >= 0 ? '+' : ''}${summary.totals.framesDelta} exact ${summary.totals.exactDelta >= 0 ? '+' : ''}${summary.totals.exactDelta}\n`,
);
