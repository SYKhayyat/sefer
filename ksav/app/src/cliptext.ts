// What a copy says to other applications: formatted HTML and clean text, made
// here and now, because a `copy` event cannot wait for the engine. The Ksav
// source travels beside them so a paste back into Ksav gets it again.
//
// Pure (text in, text out). The Copy commands ask the engine instead and fall
// back to this.

import { COMMAND_EN, MARKUP_ESCAPES } from "./engine.gen";
import { resolveDeferred, scan as deferredScan } from "./deferred";
import { DEFER_BODY_COMMANDS, DEFER_REF_COMMANDS, NOTE_BODY_COMMANDS } from "./note-commands";
import { scan } from "./spans";
import type { Group, Node, Scan } from "./spans";

// ---------------------------------------------------------------- the fragment

/** The document's own top-level `#let`, `#set`, `#show` and settings calls. */
export function setupOf(doc: string): string[] {
  const s = scan(doc);
  const out: string[] = [];
  let end = 0;
  for (const m of doc.matchAll(/^#(?:let|set|show|import)\b.*$/gmu)) {
    if (m.index < end || s.nodes.some((n) => n.from < m.index && m.index < n.to)) continue;
    end = m.index + m[0].length;
    // A statement runs on while a bracket it opened is still open.
    while (end < doc.length && [...s.closes].some(([o, c]) => o >= m.index && o < end && c >= end)) {
      const next = doc.indexOf("\n", end + 1);
      end = next < 0 ? doc.length : next;
    }
    out.push(doc.slice(m.index, end));
  }
  for (const n of s.roots) if (isSetting(n.name)) out.push(doc.slice(n.from, n.to));
  return out;
}

/**
 * `part` of `doc` as a document of its own: a deferred note marked in it brings
 * its body, which is written elsewhere.
 */
export function fragment(doc: string, part: string): string {
  if (!DEFER_REF_COMMANDS.some((n) => part.includes(n))) return part;
  const bodies = deferredScan(doc).defs.map((d) => `#${doc.slice(d.from, d.to).replace(/^#/u, "")}`);
  return resolveDeferred(`${part}\n${bodies.join("\n")}`).replace(/\n+$/u, "");
}

// ---------------------------------------------------------------- the names

const HEBREW_OF = new Map(Object.entries(COMMAND_EN).map(([he, en]) => [en, he]));
const canonical = (name: string) => HEBREW_OF.get(name) ?? name;

const MARKS: Record<string, string> = {
  הדגשה: "b",
  דיבור_המתחיל: "b",
  אות: "b",
  strong: "b",
  נטוי: "i",
  פסוק: "i",
  גמרא: "i",
  emph: "i",
  קו_חוצה: "s",
  קוד: "code",
  סימון: "mark",
  קו_תחתון: "u",
  עילי: "sup",
  תחתי: "sub",
};

const WRAPS: Record<string, string> = {
  מרכז: 'style="text-align:center"',
  ימין: 'style="text-align:right"',
  שמאל: 'style="text-align:left"',
  מימין_לשמאל: 'dir="rtl"',
  משמאל_לימין: 'dir="ltr"',
};

/** Calls whose body is not part of the page. */
const SILENT = new Set(["מחיקה", "הערת_עורך"]);

/** Calls with no body whose quoted arguments are what they print. */
const SAYS: Record<string, true> = { ציון: true, ציון_מקור: true, נוסחה: true, נוסחה_בשורה: true, לטך: true };

const isSetting = (name: string) => name.startsWith("הגדרות_") || name.endsWith("_config");

// ---------------------------------------------------------------- rendering

export interface Rendered {
  html: string;
  plain: string;
}

/** A run of words, a block of its own, or the end of a paragraph. */
type Piece = { h: string; p: string; block?: boolean } | null;

const esc = (s: string) => s.replace(/&/gu, "&amp;").replace(/</gu, "&lt;").replace(/>/gu, "&gt;");
const words = (s: string): Piece => ({ h: esc(s), p: s });

/** Neighbouring runs of words as one, so a mark goes round them once. */
function joined(pieces: Piece[]): Piece[] {
  const out: Piece[] = [];
  for (const x of pieces) {
    const last = out[out.length - 1];
    if (x && !x.block && last && !last.block) out[out.length - 1] = { h: last.h + x.h, p: last.p + x.p };
    else out.push(x);
  }
  return out;
}

/** Join pieces into paragraphs and blocks. */
function finish(pieces: Piece[]): { h: string; p: string; block: boolean }[] {
  const out: { h: string; p: string; block: boolean }[] = [];
  let h = "";
  let p = "";
  const flush = () => {
    const text = p.replace(/[ \t]+/gu, " ").replace(/ ?\n ?/gu, "\n").trim();
    if (text || h.includes("<")) out.push({ h: h.replace(/[ \t\n]+/gu, " ").trim(), p: text, block: false });
    h = p = "";
  };
  for (const x of pieces) {
    if (x && !x.block) {
      h += x.h;
      p += x.p;
      continue;
    }
    flush();
    if (x) out.push({ h: x.h, p: x.p, block: true });
  }
  flush();
  return out;
}

/** Whole blocks as HTML: loose words become paragraphs. */
const blocksHtml = (pieces: Piece[]) => finish(pieces).map((b) => (b.block ? b.h : `<p>${b.h}</p>`)).join("\n");
const blocksPlain = (pieces: Piece[]) => finish(pieces).map((b) => b.p).join("\n");
/** A cell's or an item's content: one paragraph needs no `<p>`. */
function inner(pieces: Piece[]): { h: string; p: string } {
  const all = finish(pieces);
  if (all.length === 1 && !all[0].block) return all[0];
  return { h: blocksHtml(pieces), p: blocksPlain(pieces) };
}

class Walk {
  readonly notes: string[] = [];
  private readonly s: Scan;
  constructor(private readonly text: string) {
    this.s = scan(text);
  }

  body(g: Group): Piece[] {
    return this.range(g.from, g.to);
  }

  range(from: number, to: number): Piece[] {
    const { text, s } = this;
    const out: Piece[] = [];
    const comments = new Map(s.comments.map((c) => [c.from, c.to]));
    const open: string[] = [];
    let i = from;
    while (i < to) {
      const skip = comments.get(i);
      if (skip !== undefined) {
        i = skip;
        continue;
      }
      const statement = /^#(?:let|set|show|import)\b[^\n]*/u.exec(text.slice(i, to));
      if (statement) {
        i += statement[0].length;
        continue;
      }
      const node = s.byStart.get(i);
      if (node && node.to <= to) {
        out.push(...this.node(node));
        i = node.to;
        continue;
      }
      const rest = text.slice(i, to);
      const lineStart = /(?:^|\n)[ \t]*$/u.test(text.slice(Math.max(0, i - 80), i)) || i === from;
      let m: RegExpExecArray | null;
      if (lineStart && (m = /^(=+)[ \t]+([^\n]*)/u.exec(rest))) {
        const level = Math.min(m[1].length, 6);
        const at = i + m[0].length - m[2].length;
        const got = inner(this.range(at, i + m[0].length));
        out.push({ h: `<h${level}>${got.h}</h${level}>`, p: got.p, block: true });
        i += m[0].length;
        continue;
      }
      if (lineStart && /^([-+]|\d+\.)[ \t]/u.test(rest)) {
        const items: { h: string; p: string }[] = [];
        const ordered = !rest.startsWith("-");
        let line: RegExpExecArray | null;
        while ((line = /^[ \t]*([-+]|\d+\.)[ \t]+([^\n]*)\n?/u.exec(text.slice(i, to)))) {
          if ((line[1] !== "-") !== ordered) break;
          const at = i + line[0].replace(/\n$/u, "").length - line[2].length;
          items.push(inner(this.range(at, at + line[2].length)));
          i += line[0].length;
        }
        out.push(list(ordered, items));
        continue;
      }
      if ((m = /^\n[ \t]*\n\s*/u.exec(rest))) {
        out.push(null);
        i += m[0].length;
        continue;
      }
      const c = text[i];
      if (c === "\\") {
        const next = text[i + 1] ?? "";
        if (/\s/u.test(next) || i + 1 >= to) {
          out.push({ h: "<br>", p: "\n" });
          i += 1 + (/^[ \t]*\n?/u.exec(text.slice(i + 1, to))?.[0].length ?? 0);
          continue;
        }
        out.push(words(next));
        i += 2;
        continue;
      }
      if (c === "`") {
        const fence = rest.startsWith("```") ? "```" : "`";
        const end = text.indexOf(fence, i + fence.length);
        if (end >= 0 && end < to) {
          const code = text.slice(i + fence.length, end);
          out.push({ h: `<code>${esc(code)}</code>`, p: code });
          i = end + fence.length;
          continue;
        }
      }
      if ((c === "*" || c === "_") && MARKUP_ESCAPES.includes(c)) {
        const tag = c === "*" ? "b" : "i";
        const at = open.lastIndexOf(tag);
        if (at >= 0) open.splice(at, 1);
        else open.push(tag);
        out.push({ h: at >= 0 ? `</${tag}>` : `<${tag}>`, p: "" });
        i++;
        continue;
      }
      if (c === "~") {
        out.push(words("\u00a0"));
        i++;
        continue;
      }
      if (c === "<" && (m = /^<[\p{L}\p{N}_:.-]+>/u.exec(rest))) {
        i += m[0].length;
        continue;
      }
      out.push(words(c === "\n" ? " " : c));
      i++;
    }
    for (const tag of open.reverse()) out.push({ h: `</${tag}>`, p: "" });
    return out;
  }

  private node(n: Node): Piece[] {
    const name = canonical(n.name);
    const body = n.bodies[n.bodies.length - 1];
    if (isSetting(n.name) || isSetting(name) || SILENT.has(name)) return [];
    if (name === "מעבר_שורה") return [{ h: "<br>", p: "\n" }];
    if (name === "מעבר_פסקה" || name === "מעבר_עמוד" || name === "מעבר_טור" || name === "מרווח") return [null];
    if (n.role === "heading") {
      const level = Math.min(n.level ?? 1, 6);
      const groups = n.titleGroups?.length ? n.titleGroups : n.bodies;
      const got = groups.map((g) => inner(this.body(g)));
      const h = got.map((x) => x.h).join(" ");
      return [{ h: `<h${level}>${h}</h${level}>`, p: got.map((x) => x.p).join(" "), block: true }];
    }
    if (n.role === "list") {
      const kids = n.children.filter((k) => k.role === "item" && k.bodies.length);
      const items = kids.length
        ? kids.map((k) => inner(this.body(k.bodies[0])))
        : n.bodies.map((g) => inner(this.body(g)));
      return [list(n.listKind !== "bullets", items)];
    }
    if (n.role === "table") return [this.table(n)];
    if (DEFER_BODY_COMMANDS.includes(n.name)) return body ? this.body(body) : [];
    if (NOTE_BODY_COMMANDS.includes(n.name) && body) {
      const at = this.notes.push("") - 1;
      const got = inner(this.body(body));
      this.notes[at] = got.h;
      return [{ h: `<sup>[${at + 1}]</sup>`, p: ` (${got.p})` }];
    }
    if (DEFER_REF_COMMANDS.includes(n.name)) return [];
    const mark = MARKS[name];
    if (mark && n.bodies.length) {
      return n.bodies.flatMap((g) => joined(this.body(g)).map((x) => x && { ...x, h: `<${mark}>${x.h}</${mark}>` }));
    }
    const wrap = WRAPS[name];
    const inside = n.bodies.flatMap((g) => this.body(g));
    if (wrap) return [{ h: `<div ${wrap}>${blocksHtml(inside)}</div>`, p: blocksPlain(inside), block: true }];
    if (name === "ציטוט") {
      return [{ h: `<blockquote>${blocksHtml(inside)}</blockquote>`, p: blocksPlain(inside), block: true }];
    }
    if (inside.length) return inside;
    // No body: a setting or a marker prints nothing.
    const said = SAYS[name] && n.args ? [...this.text.slice(n.args.from, n.args.to).matchAll(/"((?:\\.|[^"\\])*)"/gu)] : [];
    return said.length ? [words(said.map((q) => q[1].replace(/\\(.)/gu, "$1")).join(" "))] : [];
  }

  private table(n: Node): Piece {
    const cols = Math.max(1, n.cols ?? 1);
    const rows: { h: string; p: string; span: number; tag: string }[][] = [];
    let at = cols;
    for (const cell of n.cells ?? []) {
      const span = cell.span ?? 1;
      if (at >= cols) {
        rows.push([]);
        at = 0;
      }
      at += span;
      const got = inner(cell.bodies.flatMap((g) => this.body(g)));
      rows[rows.length - 1].push({ ...got, span, tag: cell.header ? "th" : "td" });
    }
    const cellHtml = (c: (typeof rows)[number][number]) =>
      `<${c.tag}${c.span > 1 ? ` colspan="${c.span}"` : ""}>${c.h}</${c.tag}>`;
    return {
      h: `<table border="1">${rows.map((r) => `<tr>${r.map(cellHtml).join("")}</tr>`).join("")}</table>`,
      p: rows.map((r) => r.map((c) => c.p).join("\t")).join("\n"),
      block: true,
    };
  }
}

function list(ordered: boolean, items: { h: string; p: string }[]): Piece {
  const tag = ordered ? "ol" : "ul";
  return {
    h: `<${tag}>${items.map((x) => `<li>${x.h}</li>`).join("")}</${tag}>`,
    p: items.map((x, i) => `${ordered ? `${i + 1}.` : "•"} ${x.p.replace(/\n/gu, "\n   ")}`).join("\n"),
    block: true,
  };
}

/** Ksav source as HTML and as text, with no markup in either. */
export function rendered(source: string): Rendered {
  const walk = new Walk(source);
  const pieces = walk.range(0, source.length);
  const all = finish(pieces);
  // Words with no paragraph around them stay words, so they paste into a line.
  let html = all.length === 1 && !all[0].block ? `<p>${all[0].h}</p>` : blocksHtml(pieces);
  if (walk.notes.length) html += `\n<hr><ol>${walk.notes.map((n) => `<li>${n}</li>`).join("")}</ol>`;
  return { html, plain: blocksPlain(pieces) };
}

// ---------------------------------------------------------------- carrying the source

export const CARRIED_TYPE = "application/x-ksav-source";
const ATTR = "data-ksav-source";

/**
 * A secret of this install. A web page can write any HTML onto the clipboard,
 * and pasted text is literal in the writer: only what Ksav itself copied is
 * taken back as source.
 */
function key(): string {
  let k = localStorage.getItem("ksav.clipKey");
  if (!k) {
    k = Math.random().toString(36).slice(2) + Date.now().toString(36);
    localStorage.setItem("ksav.clipKey", k);
  }
  return k;
}

export interface Carried {
  source: string;
  /** Copied with nothing selected: it pastes as a line of its own. */
  line: boolean;
}

/** The private payload, and the HTML that carries it as well. */
export function carry(source: string, out: Rendered, dir: "rtl" | "ltr" = "rtl", line = false) {
  const data = JSON.stringify({ k: key(), s: source, l: line });
  return {
    type: CARRIED_TYPE,
    data,
    html: `<div dir="${dir}" ${ATTR}="${encodeURIComponent(data)}">${out.html}</div>`,
    plain: out.plain,
  };
}

/** The attribute `carry` writes, for HTML made elsewhere. */
export function carryAttribute(source: string): string {
  return `${ATTR}="${encodeURIComponent(JSON.stringify({ k: key(), s: source, l: false }))}"`;
}

/** The source a paste carries, or null. */
export function carried(bag: { getData(type: string): string }): Carried | null {
  try {
    const attr = new RegExp(`${ATTR}="([^"]*)"`, "u").exec(bag.getData("text/html"));
    const data = bag.getData(CARRIED_TYPE) || (attr ? decodeURIComponent(attr[1]) : "");
    if (!data) return null;
    const got = JSON.parse(data) as { k?: unknown; s?: unknown; l?: unknown };
    if (got.k !== key() || typeof got.s !== "string") return null;
    return { source: got.s, line: got.l === true };
  } catch {
    // silent: a payload that is not ours to read is an ordinary paste
    return null;
  }
}
