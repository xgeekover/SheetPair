// Lightweight runtime i18n.
//
// Korean is the source language: UI code calls `t("한국어 문구", params)` and the
// Korean text itself is the message key (gettext style). English strings live in
// `./en/*.ts`, keyed by the same Korean text. A missing English entry falls back
// to the Korean source, and `pnpm check:i18n` fails the build when any key used in
// `src/` has no English entry.
//
// The active language lives in the settings store, so changing it re-renders every
// component that calls `useT()` at once (no restart).
import { useApp } from "../store";
import type { LangSetting, Localized } from "../types";
import { en } from "./en";

export type Lang = "ko" | "en";
export type Params = Record<string, string | number>;
/** An English entry: a template with `{name}` placeholders, or a function (plurals). */
export type Entry = string | ((p: Params) => string);
export type Dict = Record<string, Entry>;

function systemLang(): Lang {
  const langs = typeof navigator === "undefined" ? [] : navigator.languages?.length ? navigator.languages : [navigator.language];
  return langs.some((l) => /^ko\b/i.test(l ?? "")) ? "ko" : "en";
}

export function resolveLang(setting: LangSetting | undefined): Lang {
  return setting === "ko" || setting === "en" ? setting : systemLang();
}

function fill(template: string, p?: Params): string {
  if (!p) return template;
  return template.replace(/\{(\w+)\}/g, (m, k: string) => (k in p ? String(p[k]) : m));
}

export function translate(lang: Lang, key: string, p?: Params): string {
  if (lang === "en") {
    const e = en[key];
    if (typeof e === "function") return e(p ?? {});
    if (typeof e === "string") return fill(e, p);
    if (import.meta.env.DEV) console.warn(`[i18n] missing English text for: ${key}`);
  }
  return fill(key, p);
}

export type TFn = (key: string, p?: Params) => string;

/** Current language, outside React (store actions, toasts). */
export function currentLang(): Lang {
  return resolveLang(useApp.getState().settings?.ui.language);
}

/** Translate outside React with the current language. */
export const tr: TFn = (key, p) => translate(currentLang(), key, p);

/** Pick the active language from a `{ ko, en }` pair produced by the Rust engine. */
export function loc(lang: Lang, text: Localized | string | null | undefined): string {
  if (text == null) return "";
  if (typeof text === "string") return text;
  return text[lang] || text.ko || text.en;
}

/** React hook: `t` bound to the current language; re-renders on change. */
export function useT(): { t: TFn; lang: Lang; loc: (x: Localized | string | null | undefined) => string } {
  const setting = useApp((s) => s.settings?.ui.language);
  const lang = resolveLang(setting);
  return {
    lang,
    t: (key, p) => translate(lang, key, p),
    loc: (x) => loc(lang, x),
  };
}

/** English plural helper for dictionary entries. */
export const plural = (n: number | string, one: string, many: string) => (Number(n) === 1 ? one : many);
