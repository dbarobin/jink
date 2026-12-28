// node scripts/version.mjs 0.2.0     set the version everywhere
// node scripts/version.mjs --check [0.2.0]   fail unless all files agree
import { readFileSync, writeFileSync } from "node:fs";

const files = {
  "package.json": /^(  "version": ")([^"]+)/m,
  "package-lock.json": /^(  "version": ")([^"]+)/m,
  "Cargo.toml": /^(version = ")([^"]+)/m,
  "src-tauri/tauri.conf.json": /^(  "version": ")([^"]+)/m,
};
const at = (file) => new URL(`../${file}`, import.meta.url);
const read = (file) => readFileSync(at(file), "utf8");
const args = process.argv.slice(2);

if (args[0] === "--check") {
  const found = Object.entries(files).map(([file, re]) => [file, read(file).match(re)?.[2]]);
  const want = args[1] ?? found[0][1];
  const wrong = found.filter(([, version]) => version !== want);
  for (const [file, version] of wrong) console.error(`${file}: ${version}, expected ${want}`);
  if (wrong.length) process.exit(1);
  console.log(`version ${want}`);
} else if (/^\d+\.\d+\.\d+$/.test(args[0] ?? "")) {
  for (const [file, re] of Object.entries(files)) {
    let text = read(file).replace(re, `$1${args[0]}`);
    // The lock file repeats the version in its root package entry.
    if (file === "package-lock.json") text = text.replace(/("": \{\s+"name": "jink",\s+"version": ")[^"]+/, `$1${args[0]}`);
    writeFileSync(at(file), text);
  }
  console.log(`set ${args[0]}; run "cargo check" to update Cargo.lock`);
} else {
  console.error("usage: version.mjs <x.y.z> | --check [x.y.z]");
  process.exit(2);
}
