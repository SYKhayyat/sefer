// What Ksav hands to another application: plain words and HTML from the engine
// (the `clip` service), with no markup in either. The Ksav source travels in a
// data attribute of the HTML, so a paste back into Ksav gets it again.
//
// A clipboard event cannot wait for the engine, so the clipboard is written
// twice: at once with the source, which is what survives if nothing else does,
// and again through the async Clipboard API, whose promises may resolve later.

import type { DocConfig } from "./api";
import { exportBody, includedParts } from "./compile";
import * as docs from "./docs";
import * as runtime from "./runtime";
import { docConfig } from "./settings";
import { t } from "./i18n";
import { CARRIED_TYPE, carryAttribute, payload } from "./carried";

export interface Forms {
  plain: string;
  html: string;
}

export interface Shape {
  dir?: "rtl" | "ltr";
  line?: boolean;
}

const wrap = (inner: string, source: string, { dir = "rtl", line = false }: Shape) =>
  `<div dir="${dir}" ${carryAttribute(source, line)}>${inner}</div>`;

const escape = (s: string) => s.replace(/&/gu, "&amp;").replace(/</gu, "&lt;").replace(/>/gu, "&gt;");

/** What stands in when the engine's forms are not to be had: the words as given. */
export function asGiven(text: string, source: string, shape: Shape = {}): Forms {
  return { plain: text, html: wrap(`<div style="white-space:pre-wrap">${escape(text)}</div>`, source, shape) };
}

/**
 * The engine's words and HTML for `part` of the open document, or for all of
 * it. Null when the engine cannot answer.
 */
export async function engineForms(part?: string, extra: Partial<DocConfig> = {}): Promise<Forms | null> {
  const backend = runtime.backend;
  if (!backend) return null;
  try {
    const { body } = exportBody();
    const assets = { ...docs.requestAssets(runtime.currentDoc?.assets ?? []), parts: await includedParts(body) };
    const answer = await backend.clip(body, part, { ...docConfig(), ...extra }, assets);
    if (!answer.ok || typeof answer.text !== "string" || typeof answer.html !== "string") return null;
    return { plain: answer.text.replace(/\n+$/u, ""), html: answer.html };
  } catch {
    // silent: the caller says so, and hands over the source instead
    return null;
  }
}

/** A later copy makes an earlier one, still being converted, stale. */
let newest = 0;

/**
 * Put `source` on the clipboard as the engine reads it. Call inside the user
 * gesture: the write starts now and resolves when the engine answers. `data` is
 * the copy or cut event's own bag, which gets the source at once.
 *
 * Returns null when the clipboard cannot be written later than now (the `data`,
 * if given, still holds the source), else a promise of whether it was written.
 */
export function handOver(source: string, shape: Shape, data: DataTransfer | null): Promise<boolean> | null {
  const mine = ++newest;
  if (data) {
    const first = asGiven(source, source, shape);
    data.clearData();
    data.setData("text/plain", first.plain);
    data.setData("text/html", first.html);
    data.setData(CARRIED_TYPE, payload(source, shape.line ?? false));
  }
  if (!navigator.clipboard?.write || typeof ClipboardItem === "undefined") return null;
  const made = engineForms(source).then((forms) => {
    // Rejecting cancels this write and leaves the newer one's alone.
    if (mine !== newest) throw new Error("superseded");
    if (forms) return { plain: forms.plain, html: wrap(forms.html, source, shape) };
    runtime.setStatus(t("copiedSource"), "warn");
    return asGiven(source, source, shape);
  });
  const blob = (type: "text/plain" | "text/html") => {
    const got = made.then((f) => new Blob([type === "text/plain" ? f.plain : f.html], { type }));
    // The write below reports the failure; this keeps it from being unhandled.
    got.catch(() => {});
    return got;
  };
  try {
    return navigator.clipboard
      .write([new ClipboardItem({ "text/plain": blob("text/plain"), "text/html": blob("text/html") })])
      .then(
        () => true,
        () => false,
      );
  } catch {
    // silent: the caller is told by the null
    made.catch(() => {});
    return null;
  }
}

// ---------------------------------------------------------------- dragging out
//
// Drag data must be there when `dragstart` returns, so the engine is asked
// while the selection rests (and as the button goes down on it).

let ready: { source: string; forms: Forms } | null = null;
let asked = "";

/** Ask for the forms of `source`, for a drag that may follow. */
export function prepare(source: string): void {
  if (!source || source === asked) return;
  asked = source;
  void engineForms(source).then((forms) => {
    if (asked !== source) return;
    if (forms) ready = { source, forms };
    else asked = "";
  });
}

/** The forms already in hand for `source`. A later edit makes `prepare` ask again. */
export function prepared(source: string): Forms | null {
  return ready?.source === source ? ready.forms : null;
}

/** The document changed: what was prepared may describe a note that moved. */
export function unprepare(): void {
  ready = null;
  asked = "";
}
