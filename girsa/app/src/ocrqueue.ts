// The OCR queue: one job, steerable, and visible (G9).
//
// A scan is read a page at a time, and the progress of every scan is already
// the words log under `personal/words/<slug>/pages.jsonl`. What this module
// adds is the **runner** and its steering: which scan is being read now, how
// fast, whether the reader stopped it, and which scan they put at the front.
//
// The runner lives in the window because the page has to be rendered by
// pdf.js — the same renderer the scan pane draws with — and the engine is
// handed one page at a time. Nothing here opens a second PDF stack or a
// background server: stopping between pages costs the page in flight, which is
// the shape spec.md §6.3 asks for.

import type { PDFDocumentProxy } from "pdfjs-dist";

import { api, assetUrl, type OcrQueueView, type OcrScanRow, type Reading } from "./api.ts";
import { glyphsOf } from "./glyphs.ts";
import { say } from "./say.ts";
import { trouble as asTrouble } from "./trouble.ts";

/** 300 dpi against a 72-dpi PDF page: what the OCR evaluation measured at. */
const OCR_SCALE = 300 / 72;

/** How many pages were read in `elapsedMs`, as pages per minute. `null` until
 * a page has finished and there is a span to divide by. */
export function pagesPerMinute(done: number, elapsedMs: number): number | null {
  if (!Number.isFinite(done) || done <= 0) return null;
  if (!Number.isFinite(elapsedMs) || elapsedMs <= 0) return null;
  return done / (elapsedMs / 60_000);
}

/** The first scan with a page left, in the order the backend arranged — the
 * reader's priority list first, the shelf's order behind it. */
export function nextToRead(rows: OcrScanRow[]): OcrScanRow | null {
  return rows.find((row) => row.next !== null) ?? null;
}

/** Pages read and pages in all the queue's scans together, for the progress
 * bar. An empty queue is 0 of 0, never 0 of 1. */
export function queueTotals(rows: OcrScanRow[]): { read: number; pages: number; percent: number } {
  let read = 0;
  let pages = 0;
  for (const row of rows) {
    read += row.read;
    pages += row.pages;
  }
  const percent = pages > 0 ? Math.min(100, Math.round((read / pages) * 100)) : 0;
  return { read, pages, percent };
}

/** What the panel and the scan pane need to draw the job. */
export interface OcrProgress {
  paused: boolean;
  engine: string | null;
  rows: OcrScanRow[];
  running: boolean;
  current: string | null;
  currentPage: number | null;
  /** Pages per minute over this run, or null until one page has finished. */
  rate: number | null;
  /** Said out loud when the job stopped on something the reader can act on. */
  stopped: string | null;
}

let renderer: Promise<typeof import("pdfjs-dist")> | null = null;

function pdf(): Promise<typeof import("pdfjs-dist")> {
  renderer ??= Promise.all([
    import("pdfjs-dist"),
    // The worker's URL is asked for here rather than at the top of the module
    // so the pure half of this file can be imported by the Node tests without
    // a bundler resolving a `?url` import.
    import("pdfjs-dist/build/pdf.worker.mjs?url"),
  ]).then(([module, worker]) => {
    module.GlobalWorkerOptions.workerSrc = (worker as { default: string }).default;
    return module;
  });
  return renderer;
}

/** One picture of a page, base64, for the engine to look at. */
async function rasterize(
  doc: PDFDocumentProxy,
  page: number,
): Promise<{ base64: string; width: number; height: number } | null> {
  const it = await doc.getPage(page);
  const viewport = it.getViewport({ scale: OCR_SCALE });
  const canvas = document.createElement("canvas");
  canvas.width = Math.floor(viewport.width);
  canvas.height = Math.floor(viewport.height);
  const context = canvas.getContext("2d");
  if (!context) return null;
  await it.render({ canvas, canvasContext: context, viewport }).promise;
  const blob = await new Promise<Blob | null>((give) => canvas.toBlob(give, "image/png"));
  if (!blob) return null;
  const bytes = new Uint8Array(await blob.arrayBuffer());
  let binary = "";
  for (let at = 0; at < bytes.length; at += 0x8000) {
    binary += String.fromCharCode(...bytes.subarray(at, at + 0x8000));
  }
  return { base64: btoa(binary), width: canvas.width, height: canvas.height };
}

/** The one OCR job the window runs. */
export class OcrRunner {
  private rows: OcrScanRow[] = [];
  private paused = false;
  private engine: string | null = null;
  private running = false;
  private current: string | null = null;
  private currentPage: number | null = null;
  private trouble: string | null = null;
  private pagesThisRun = 0;
  /** Time already spent before the latest pause. */
  private elapsedMs = 0;
  private beganAt: number | null = null;
  private doc: PDFDocumentProxy | null = null;
  private docSlug: string | null = null;
  private readonly watchers = new Set<(state: OcrProgress) => void>();

  get isRunning(): boolean {
    return this.running;
  }

  get activeSlug(): string | null {
    return this.current;
  }

  subscribe(watch: (state: OcrProgress) => void): () => void {
    this.watchers.add(watch);
    watch(this.snapshot());
    return () => this.watchers.delete(watch);
  }

  snapshot(): OcrProgress {
    const live = this.beganAt === null ? 0 : Date.now() - this.beganAt;
    return {
      paused: this.paused,
      engine: this.engine,
      rows: this.rows.map((row) => ({ ...row })),
      running: this.running,
      current: this.current,
      currentPage: this.currentPage,
      rate: pagesPerMinute(this.pagesThisRun, this.elapsedMs + live),
      stopped: this.trouble,
    };
  }

  private emit(): void {
    const state = this.snapshot();
    for (const watch of this.watchers) watch(state);
  }

  private adopt(view: OcrQueueView): void {
    this.rows = view.rows;
    this.paused = view.paused;
    this.engine = view.engine;
  }

  async refresh(): Promise<void> {
    try {
      this.adopt(await api.scanQueue());
    } catch (e) {
      this.trouble = asTrouble(e, "read_page").said;
    }
    this.emit();
  }

  /** Put a scan at the front and start reading (or keep the loop going). */
  async start(slug?: string): Promise<void> {
    try {
      if (slug) {
        this.adopt(await api.scanQueuePrioritise(slug));
        if (!this.running && this.rows.every((row) => row.next === null)) {
          // A scan that is already finished is a no-op, said as nothing rather
          // than started and immediately stopped.
          this.emit();
          return;
        }
      } else if (this.rows.length === 0) {
        await this.refresh();
      }
      if (this.paused) await this.setPaused(false);
      if (this.running) return;
      this.running = true;
      this.trouble = null;
      this.beganAt = Date.now();
      this.emit();
      void this.loop();
    } catch (e) {
      this.running = false;
      this.trouble = asTrouble(e, "read_page").said;
      this.emit();
    }
  }

  async resume(): Promise<void> {
    await this.start();
  }

  /** Stop between pages. The page in flight finishes; nothing after it starts. */
  async pause(): Promise<void> {
    if (this.running) {
      this.running = false;
      this.accumulate();
      this.emit();
    }
    await this.setPaused(true);
  }

  /** Move a scan to the front of the queue without starting the job. */
  async prioritise(slug: string): Promise<void> {
    try {
      this.adopt(await api.scanQueuePrioritise(slug));
    } catch (e) {
      this.trouble = asTrouble(e, "read_page").said;
    }
    this.emit();
  }

  private async setPaused(paused: boolean): Promise<void> {
    try {
      this.adopt(await api.scanQueuePause(paused));
    } catch (e) {
      this.trouble = asTrouble(e, "read_page").said;
    }
    this.emit();
  }

  private accumulate(): void {
    if (this.beganAt !== null) {
      this.elapsedMs += Date.now() - this.beganAt;
      this.beganAt = null;
    }
  }

  private async loop(): Promise<void> {
    try {
      for (;;) {
        if (!this.running) break;
        const row = nextToRead(this.rows);
        if (!row || row.next === null) break;
        if (this.current !== row.slug) {
          this.current = row.slug;
          this.currentPage = null;
        }
        const page = row.next;
        this.currentPage = page;
        this.emit();
        const done = await this.readOne(row.slug, page);
        if (!done) break;
        this.noteReading(row.slug, done);
        this.pagesThisRun += 1;
        this.emit();
        // Back to the window between pages. Without this the loop holds the one
        // thread the webview has and the reader cannot turn a page.
        await new Promise((wake) => setTimeout(wake, 0));
      }
    } catch (e) {
      this.trouble = asTrouble(e, "read_page").said;
    } finally {
      this.running = false;
      this.currentPage = null;
      this.accumulate();
      this.emit();
    }
  }

  private noteReading(slug: string, reading: Reading): void {
    const row = this.rows.find((it) => it.slug === slug);
    if (row) {
      row.read = reading.read;
      row.next = reading.next;
      row.pages = reading.pages;
    }
    if (reading.engine !== null) this.engine = reading.engine;
  }

  private async documentFor(slug: string): Promise<PDFDocumentProxy> {
    if (this.doc && this.docSlug === slug) return this.doc;
    if (this.doc) {
      // One scan in memory at a time. A queue over a shelf of PDFs is a queue
      // over tens of megabytes per file.
      void this.doc.cleanup().catch(() => undefined);
      this.doc = null;
      this.docSlug = null;
    }
    const open = await api.scan(slug);
    const url = assetUrl(open.file);
    if (!url) throw new Error("this window cannot open a PDF");
    const doc = await (await pdf()).getDocument({ url }).promise;
    this.doc = doc;
    this.docSlug = slug;
    return doc;
  }

  /** One page: what the file says, or failing that what the picture shows. */
  private async readOne(slug: string, page: number): Promise<Reading | null> {
    const doc = await this.documentFor(slug);
    const glyphs = await glyphsOf(doc, page);
    if (glyphs) {
      return api.scanReadPage(slug, page, glyphs.width, glyphs.height, glyphs.glyphs);
    }
    if (!this.engine) {
      this.trouble = say("ocrNoEngine");
      return null;
    }
    const png = await rasterize(doc, page);
    if (!png) return null;
    return api.scanOcrPage(slug, page, png.width, png.height, png.base64);
  }
}

/** The window's one runner. */
export const ocrRunner = new OcrRunner();
