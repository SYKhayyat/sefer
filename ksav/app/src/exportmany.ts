// Writing several export formats from one action.
//
// The export menu has one row per route, and every row writes one file and
// opens its own destination dialog. A writer who wants the sefer as PDF, Word
// and plain text for three different readers had to walk the menu three times,
// answer three dialogs, and watch the status bar overwrite each answer with the
// next. This module is the pure half of the alternative: the format list, the
// remembered selection, and the sequential run where a failed format is
// recorded against itself and never stops the formats after it.
//
// It imports nothing from the application. The panel (exportpanel.ts) supplies
// what prepares a format and what writes its files, and the tests supply fakes.

/** The file formats the multi-export panel offers, in the order drawn. */
export const MULTI_FORMATS = [
  "pdf",
  "word",
  "latex",
  "odt",
  "epub",
  "html",
  "markdown",
  "org",
  "text",
  "typst",
  "typstCompact",
] as const;

export type MultiExportFormat = (typeof MULTI_FORMATS)[number];

/** The i18n key naming each format, reusing the export menu's own labels. */
export const FORMAT_LABEL: Readonly<Record<MultiExportFormat, string>> = {
  pdf: "exportPdf",
  word: "exportWord",
  latex: "exportLatex",
  odt: "exportOdt",
  epub: "exportEpub",
  html: "exportHtml",
  markdown: "exportMarkdown",
  org: "exportOrg",
  text: "exportText",
  typst: "exportTypst",
  typstCompact: "exportTypstCompact",
};

/** One file a format produced, ready to be written or downloaded. */
export interface ProducedFile {
  name: string;
  bytes: Uint8Array;
  mime: string;
}

/** What preparing one format produced: its files and the sentence about them. */
export interface ProducedFormat {
  files: ProducedFile[];
  said: string;
  kind: "ok" | "warn";
  detail?: string;
}

/** Where one format is in a run. */
export interface ExportProgress {
  format: MultiExportFormat;
  state: "waiting" | "running" | "done" | "failed";
  /** The file names written for this format, when it finished. */
  files?: string[];
  /** The sentence the format's own route would have said. */
  said?: string;
  /** The engine's detail, on hover. */
  detail?: string;
  /** What went wrong, in the writer's words. */
  why?: string;
}

export type PrepareFormat = (format: MultiExportFormat) => Promise<ProducedFormat>;
export type WriteFile = (file: ProducedFile) => Promise<string>;

/** A human-readable message for any thrown value. */
function messageOf(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}

/**
 * Run every selected format, one after another.
 *
 * Sequential on purpose: one document, one folder, and a writer watching the
 * lines move should see them in the order the boxes were drawn. Each format's
 * preparation and each file write is caught against that format alone, which is
 * the rule the owner asked for: a `.docx` the engine refused still leaves the
 * `.txt` beside it written.
 */
export async function runExportMany(
  formats: readonly MultiExportFormat[],
  prepare: PrepareFormat,
  write: WriteFile,
  onProgress: (progress: ExportProgress) => void = () => {},
): Promise<ExportProgress[]> {
  const results: ExportProgress[] = [];
  for (const format of formats) {
    onProgress({ format, state: "running" });
    try {
      const produced = await prepare(format);
      const names: string[] = [];
      for (const file of produced.files) {
        await write(file);
        names.push(file.name);
      }
      const done: ExportProgress = {
        format,
        state: "done",
        files: names,
        said: produced.said,
        detail: produced.detail,
      };
      results.push(done);
      onProgress(done);
    } catch (e) {
      const failed: ExportProgress = {
        format,
        state: "failed",
        why: messageOf(e),
      };
      results.push(failed);
      onProgress(failed);
    }
  }
  return results;
}

/** Where the last ticked set is kept. A preference, so localStorage is enough. */
export const SELECTION_KEY = "ksav.export.formats";

export interface StorageLike {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

function defaultStorage(): StorageLike | null {
  try {
    return typeof localStorage === "undefined" ? null : localStorage;
  } catch {
    // silent: storage unavailable (private mode, a bare test global) — the
    // panel still exports, it just cannot remember the last ticked set.
    return null;
  }
}

/** The default when nothing has been remembered yet: PDF, the common one. */
export const DEFAULT_SELECTION: readonly MultiExportFormat[] = ["pdf"];

/**
 * Read a stored value into formats this version knows.
 *
 * Unknown ids from an older or newer build are dropped rather than trusted, and
 * duplicates are removed. A malformed or non-array value is the default, not an
 * error: a preference is not worth a broken panel.
 */
export function parseSelection(raw: unknown): MultiExportFormat[] {
  if (!Array.isArray(raw)) return [...DEFAULT_SELECTION];
  const known = new Set<string>(MULTI_FORMATS);
  const seen = new Set<MultiExportFormat>();
  const out: MultiExportFormat[] = [];
  for (const item of raw) {
    if (typeof item !== "string" || !known.has(item)) continue;
    const format = item as MultiExportFormat;
    if (seen.has(format)) continue;
    seen.add(format);
    out.push(format);
  }
  return out;
}

/** The last ticked set, or PDF when none has been remembered. */
export function loadSelection(storage: StorageLike | null = defaultStorage()): MultiExportFormat[] {
  if (!storage) return [...DEFAULT_SELECTION];
  try {
    const raw = storage.getItem(SELECTION_KEY);
    if (raw === null) return [...DEFAULT_SELECTION];
    return parseSelection(JSON.parse(raw));
  } catch {
    // silent: an unreadable or blocked preference answers PDF, the default.
    return [...DEFAULT_SELECTION];
  }
}

/** Remember the ticked set. A storage that refuses costs only the memory. */
export function saveSelection(
  formats: readonly MultiExportFormat[],
  storage: StorageLike | null = defaultStorage(),
): void {
  if (!storage) return;
  try {
    storage.setItem(SELECTION_KEY, JSON.stringify(parseSelection(formats)));
  } catch {
    // silent: a full or blocked localStorage must not stop an export.
  }
}
