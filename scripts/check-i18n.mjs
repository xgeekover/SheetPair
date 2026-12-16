// Checks that every Korean UI string in src/ has an English translation.
//
// Korean is the source language and doubles as the message key (see src/i18n/index.ts),
// so every string literal containing Hangul must exist as a key in src/i18n/en/*.ts.
// Also reports keys defined twice with different English (the later file would win
// silently) and English entries nothing uses any more.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";

const root = new URL("..", import.meta.url).pathname;
const SRC = join(root, "src");
const EN = join(SRC, "i18n", "en");
const HANGUL = /[\uAC00-\uD7A3]/;
// Shown in their own language on purpose (the language picker).
const ALLOW = new Set(["한국어"]);

const walk = (d) =>
  readdirSync(d).flatMap((f) => {
    const p = join(d, f);
    return statSync(p).isDirectory() ? walk(p) : /\.(ts|tsx)$/.test(f) ? [p] : [];
  });

/** Splits a template literal into its text and its `${…}` expressions (braces balanced). */
function splitTemplate(raw) {
  let text = "";
  const exprs = [];
  for (let i = 0; i < raw.length; i++) {
    if (raw[i] === "$" && raw[i + 1] === "{") {
      let depth = 1;
      let j = i + 2;
      for (; j < raw.length && depth; j++) depth += raw[j] === "{" ? 1 : raw[j] === "}" ? -1 : 0;
      exprs.push(raw.slice(i + 2, j - 1));
      i = j - 1;
    } else text += raw[i];
  }
  return { text, exprs };
}

/** String literals ("..", '..', `..`) with comments stripped; `${…}` parts are scanned too. */
function literals(code, baseLine = 1) {
  const out = [];
  const re = /\/\*[\s\S]*?\*\/|\/\/[^\n]*|"((?:[^"\\\n]|\\.)*)"|'((?:[^'\\\n]|\\.)*)'|`((?:[^`\\]|\\.)*)`/g;
  for (let m; (m = re.exec(code)); ) {
    const raw = m[1] ?? m[2] ?? m[3];
    if (raw == null) continue;
    const line = baseLine + code.slice(0, m.index).split("\n").length - 1;
    if (m[3] != null && raw.includes("${")) {
      const { text, exprs } = splitTemplate(raw);
      out.push({ text, line, template: true });
      for (const e of exprs) out.push(...literals(e, line));
      continue;
    }
    out.push({ text: raw.replace(/\\(["'`\\])/g, "$1"), line, template: false });
  }
  return out;
}

// --- English dictionaries: `"key": value` entries -------------------------------
const dict = new Map(); // key -> [{ file, value }]
for (const f of readdirSync(EN).filter((f) => f.endsWith(".ts") && f !== "index.ts")) {
  const code = readFileSync(join(EN, f), "utf8");
  const re = /^\s*(["'])((?:(?!\1)[^\\]|\\.)*)\1\s*:\s*(.*)$/gm;
  for (let m; (m = re.exec(code)); ) {
    const key = m[2].replace(/\\(["'\\])/g, "$1");
    const list = dict.get(key) ?? [];
    list.push({ file: f, value: m[3].trim().replace(/,$/, "") });
    dict.set(key, list);
  }
}

// --- Korean literals used by the app ----------------------------------------------
const used = new Set();
const missing = [];
const templates = [];
for (const file of walk(SRC).filter((p) => !p.startsWith(EN))) {
  for (const l of literals(readFileSync(file, "utf8"))) {
    if (!HANGUL.test(l.text) || ALLOW.has(l.text)) continue;
    const where = `${relative(root, file)}:${l.line}`;
    if (l.template) {
      templates.push(`${where}  \`${l.text}\``);
      continue;
    }
    used.add(l.text);
    if (!dict.has(l.text)) missing.push(`${where}  "${l.text}"`);
  }
}

const conflicts = [...dict].filter(([, v]) => new Set(v.map((x) => x.value)).size > 1);
const unused = [...dict.keys()].filter((k) => !used.has(k));

let fail = false;
const report = (title, lines) => {
  if (!lines.length) return;
  fail = true;
  console.error(`\n${title} (${lines.length})`);
  for (const l of lines) console.error("  " + l);
};
report("Korean text without English translation", missing);
report("Korean inside template literals (use t(\"…{param}…\") instead)", templates);
report(
  "Keys translated differently in two files",
  conflicts.map(([k, v]) => `"${k}"  ${v.map((x) => `${x.file}: ${x.value}`).join("  |  ")}`),
);
if (unused.length) console.warn(`\nUnused English entries (${unused.length})\n  ` + unused.join("\n  "));
if (fail) process.exit(1);
console.log(`i18n OK: ${used.size} Korean strings, all translated.`);
