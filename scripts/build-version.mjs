// Gives a CI build its own app version: major.minor from tauri.conf.json, the
// build number as patch (0.2.0 + build 47 → 0.2.47). Every build is then an
// update of the one before, and installer, identity package and "About rice"
// show which build is installed. Only the runner's checkout is changed.
//
// Usage: node scripts/build-version.mjs <build number>
import { readFileSync, writeFileSync } from 'node:fs';

const file = new URL('../src-tauri/tauri.conf.json', import.meta.url);
const build = process.argv[2] ?? '';
// MSIX version parts stop at 65535.
if (!/^\d+$/.test(build) || Number(build) > 65535) {
  console.error(`build number expected (0-65535), got "${build}"`);
  process.exit(1);
}
const conf = JSON.parse(readFileSync(file, 'utf8'));
const [major, minor] = String(conf.version).split('.');
conf.version = `${major}.${minor}.${Number(build)}`;
writeFileSync(file, `${JSON.stringify(conf, null, 2)}\n`);
console.log(conf.version);
