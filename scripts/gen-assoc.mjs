// 由 resources/rime/assoc.tsv 生成 resources/rime/lua/niceime_assoc_data.lua
// 用法：node scripts/gen-assoc.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, resolve } from "node:path";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const tsv = readFileSync(resolve(root, "resources/rime/assoc.tsv"), "utf8");
const map = new Map();
for (const raw of tsv.split(/\r?\n/)) {
  const line = raw.trim();
  if (!line || line.startsWith("#")) continue;
  const [prev, next, weightRaw] = line.split("\t");
  if (!prev || !next) continue;
  const weight = Number.parseInt(weightRaw ?? "80", 10) || 80;
  if (!map.has(prev)) map.set(prev, new Map());
  map.get(prev).set(next, weight);
}
const esc = (s) => s.replace(/\\/g, "\\\\").replace(/"/g, '\\"');
const keys = [...map.keys()].sort((a, b) => a.localeCompare(b, "zh-Hans-CN"));
const lines = [
  "-- 由 scripts/gen-assoc.mjs 根据 resources/rime/assoc.tsv 自动生成，请勿手工修改。",
  "-- NiceIME 静态联想词表：上文 -> { 联想词 = 权重 }",
  "return {",
];
for (const prev of keys) {
  const pairs = [...map.get(prev).entries()]
    .sort((a, b) => b[1] - a[1])
    .map(([word, weight]) => `["${esc(word)}"] = ${weight}`)
    .join(", ");
  lines.push(`  ["${esc(prev)}"] = { ${pairs} },`);
}
lines.push("}", "");
writeFileSync(resolve(root, "resources/rime/lua/niceime_assoc_data.lua"), lines.join("\n"));
console.log(`generated ${keys.length} context entries`);
