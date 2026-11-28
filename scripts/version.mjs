#!/usr/bin/env node
// The project's version lives in one file, VERSION, at the repository root.
//   - the Android build reads it directly (versionName, and versionCode = major*10000 + minor*100 + patch);
//   - Cargo and npm need their own copies, which this script keeps in step.
//
//   node scripts/version.mjs                 print the version
//   node scripts/version.mjs set 2.9.0       change the version everywhere
//   node scripts/version.mjs check [tag]     fail if anything disagrees (and if `tag`, e.g. v2.9.0, is not this version)
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';

const root = fileURLToPath(new URL('..', import.meta.url));
const read = (p) => readFileSync(join(root, p), 'utf8');
const write = (p, text) => writeFileSync(join(root, p), text);
const SEMVER = /^\d+\.\d+\.\d+$/;
const CRATES = ['lanline-server', 'lanline-hypervisor'];

// Every place a copy of the version is kept: a file, and a pattern whose first
// group is the text before the version number and whose second is the number.
const COPIES = [
  { file: 'server/Cargo.toml', re: /(\[workspace\.package\][^[]*?\nversion = ")([^"]*)/ },
  ...CRATES.map((c) => ({ file: 'server/Cargo.lock', re: new RegExp(`(name = "${c}"\\r?\\nversion = ")([^"]*)`) })),
  { file: 'client/web/package.json', re: /(\n {2}"version": ")([^"]*)/ },
  { file: 'client/web/package-lock.json', re: /(\n {2}"version": ")([^"]*)/ },
  { file: 'client/web/package-lock.json', re: /("": \{\r?\n {6}"name": "lanline-web",\r?\n {6}"version": ")([^"]*)/ },
];

const currentVersion = () => read('VERSION').trim();

function mismatches(version) {
  const bad = [];
  for (const { file, re } of COPIES) {
    const found = read(file).match(re);
    if (!found) bad.push(`${file}: no version found`);
    else if (found[2] !== version) bad.push(`${file} says ${found[2]}`);
  }
  if (!/rootProject\.file\("\.\.\/\.\.\/VERSION"\)/.test(read('client/Android/app/build.gradle.kts'))) {
    bad.push('client/Android/app/build.gradle.kts does not read VERSION');
  }
  return bad;
}

const [cmd, arg] = process.argv.slice(2);
if (!cmd) {
  console.log(currentVersion());
} else if (cmd === 'set') {
  if (!SEMVER.test(arg || '')) { console.error('Usage: node scripts/version.mjs set MAJOR.MINOR.PATCH'); process.exit(2); }
  write('VERSION', `${arg}\n`);
  for (const { file, re } of COPIES) write(file, read(file).replace(re, `$1${arg}`));
  console.log(`Version is now ${arg}. Add notes in docs/build_notes/${arg}.md.`);
} else if (cmd === 'check') {
  const v = currentVersion();
  const problems = SEMVER.test(v) ? mismatches(v) : [`VERSION is "${v}", expected MAJOR.MINOR.PATCH`];
  if (arg && arg !== `v${v}`) problems.push(`the tag ${arg} does not match VERSION ${v} (expected v${v})`);
  if (problems.length) { console.error(`Version problems:\n  - ${problems.join('\n  - ')}`); process.exit(1); }
  console.log(`All version files agree: ${v}${arg ? ` (tag ${arg})` : ''}`);
} else {
  console.error('Usage: node scripts/version.mjs [set X.Y.Z | check [tag]]'); process.exit(2);
}
