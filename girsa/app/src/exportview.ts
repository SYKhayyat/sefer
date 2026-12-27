// Exporting more than one file from one action.
//
// The pane's export button wrote a `.docx` and only a `.docx`, whatever the
// reader wanted the file for. The engine has written both `.txt` and `.docx`
// since W22 — `girsa_export::Format::named` — and the window had no way to ask
// for the second one, let alone both at once. The owner's request was
// *multiple export*: tick the formats, choose one folder, write them all.
//
// # Why the orchestration is here and not in the shell
//
// The engine writes **one** file per call, and that is the right shape for it:
// a command that wrote four files would have to decide what to do when the
// second one failed. The window decides instead, and it is the window that has
// to say so — per format, as each one finishes, with a failure beside the
// format that failed rather than a single sentence covering all of them.
//
// **A failure does not stop the others.** Writing a `.txt` when the `.docx`
// could not be written is still a file the reader asked for; the loop catches
// each failure, records it against its own format, and goes on. That is the
// one behaviour here that a test could not see from a single-format export.

import type { Written } from "./api.ts";
import { about, button, field, shut } from "./controls.ts";
import { fill, say } from "./say.ts";
import { trouble } from "./trouble.ts";

/** The formats the engine can write (`girsa_export::Format`). */
export type ExportFormat = "docx" | "txt";

/**
 * Every format the export panel offers, in the order they are drawn.
 *
 * `docx` first because it is what the old one-format button wrote: a reader
 * who opens the panel and presses Export without touching anything gets exactly
 * the file they used to get.
 */
export const EXPORT_FORMATS: readonly ExportFormat[] = ["docx", "txt"];

/** What a format is called in the window's language. */
export function formatSaid(format: ExportFormat): string {
  return format === "docx" ? say("exportFormatDocx") : say("exportFormatTxt");
}

/** One format's progress through an export run. */
export interface ExportProgress {
  format: ExportFormat;
  state: "running" | "done" | "failed";
  /** The written file, when it was written. */
  written?: Written;
  /** What went wrong, in the reader's words and the developer's. */
  why?: { said: string; detail: string };
}

/** The one call that writes a single file. Injected so the panel is testable. */
export type ExportWriter = (
  slug: string,
  format: ExportFormat,
  into?: string,
) => Promise<Written>;

/**
 * Write every ticked format, one after another, into the same folder.
 *
 * Sequential rather than parallel on purpose: one disk, one folder, and a
 * reader watching the progress lines should see them move in the order the
 * boxes were drawn. Each failure is caught **per format** — the one rule the
 * owner asked for — so a `.docx` that could not be written leaves the `.txt`
 * beside it still written.
 */
export async function exportMany(
  slug: string,
  formats: readonly ExportFormat[],
  into: string | undefined,
  write: ExportWriter,
  onProgress: (progress: ExportProgress) => void = () => {},
): Promise<ExportProgress[]> {
  const done: ExportProgress[] = [];
  for (const format of formats) {
    onProgress({ format, state: "running" });
    try {
      const written = await write(slug, format, into);
      const progress: ExportProgress = { format, state: "done", written };
      done.push(progress);
      onProgress(progress);
    } catch (e) {
      const t = trouble(e, "export");
      const progress: ExportProgress = {
        format,
        state: "failed",
        why: { said: t.said, detail: t.detail },
      };
      done.push(progress);
      onProgress(progress);
    }
  }
  return done;
}

/**
 * What a written file says about itself, in the window's words: which file,
 * which text went out, how many corrections landed, and whether any did not.
 */
export function writtenSaid(written: Written): { said: string; stale: boolean } {
  const showing = say(
    written.showing === "as-printed"
      ? "showingAsPrinted"
      : written.showing === "fixed"
        ? "showingFixed"
        : "showingVariants",
  );
  const missed = written.stale > 0 ? ` · ${written.stale} ${say("staleFixes")}` : "";
  return {
    said: `${written.file} · ${showing} · ${say("wroteFixes")}: ${written.corrections}${missed} · ${written.path}`,
    stale: written.stale > 0,
  };
}

/** What the panel needs from the window around it. */
export interface ExportPorts {
  /** Write one format. */
  write: ExportWriter;
  /** Ask the reader for a folder; `null` when they cancelled or there is no dialog. */
  pickFolder: (title: string) => Promise<string | null>;
  /** Whether the platform has a real folder dialog (`isShell()`). */
  shell: boolean;
  /** Say something to the whole window — the toast the old button used. */
  announce: (said: string, bad: boolean, detail?: string) => void;
}

/**
 * The export panel: a checkbox per format, one action, one folder.
 *
 * Every checkbox is a real `<input type="checkbox">` from `controls::field`,
 * which means each one has a name on `aria-label` and a visible `<label>`
 * around it. Space toggles it, Tab moves between them, Enter presses the
 * Export button, and Escape closes the panel — no key here is a mouse-only
 * affordance. Focus lands on the first checkbox on open and goes back where it
 * came from on close.
 */
export class ExportPanel {
  readonly element: HTMLElement;
  private readonly boxes = new Map<ExportFormat, HTMLInputElement>();
  private readonly lines = new Map<ExportFormat, HTMLElement>();
  private readonly summary: HTMLElement;
  private readonly go: HTMLButtonElement;
  private opened = false;
  private running = false;
  private returnTo: HTMLElement | null = null;

  constructor(
    private readonly slug: string,
    private readonly ports: ExportPorts,
    private readonly whenClosed: () => void = () => {},
  ) {
    this.element = document.createElement("div");
    this.element.className = "print-panel export-panel";
    this.element.setAttribute("role", "dialog");
    this.element.setAttribute("aria-label", say("exportTitle"));
    this.element.append(about(say("exportTickedWhy")));

    const formats = document.createElement("fieldset");
    formats.className = "export-formats";
    const legend = document.createElement("legend");
    legend.textContent = say("exportFormats");
    formats.append(legend);
    for (const format of EXPORT_FORMATS) {
      const name = formatSaid(format);
      const row = document.createElement("label");
      row.className = "export-format";
      const box = field(name, {
        type: "checkbox",
        className: "export-format-box",
        value: format,
      });
      // The one format the old button wrote is the one that is ticked until
      // the reader says otherwise, so *Export, Export* still produces a .docx.
      box.checked = format === "docx";
      const face = document.createElement("span");
      face.textContent = name;
      row.append(box, face);
      formats.append(row);
      this.boxes.set(format, box);
    }
    this.element.append(formats);

    // One line per format, all in a live region: the reader hears each format
    // move from exporting to written, or to the sentence saying why not.
    const progress = document.createElement("ul");
    progress.className = "export-progress";
    progress.setAttribute("role", "status");
    progress.setAttribute("aria-live", "polite");
    progress.setAttribute("aria-label", say("exportProgress"));
    for (const format of EXPORT_FORMATS) {
      const line = document.createElement("li");
      line.className = "export-line";
      this.lines.set(format, line);
      progress.append(line);
    }
    this.element.append(progress);

    this.summary = document.createElement("p");
    this.summary.className = "export-summary";
    this.element.append(this.summary);

    const actions = document.createElement("div");
    actions.className = "print-panel-actions";
    this.go = button(say("exportSefer"), say("exportWhy"), () => this.submit());
    actions.append(this.go, shut(() => this.close()));
    this.element.append(actions);

    this.element.addEventListener("keydown", (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        this.close();
      }
    });
  }

  get isOpen(): boolean {
    return this.opened;
  }

  /** Put the panel on screen and put focus on the first checkbox. */
  open(): void {
    if (this.opened) return;
    this.returnTo =
      typeof document.activeElement === "undefined"
        ? null
        : (document.activeElement as HTMLElement | null);
    document.body.append(this.element);
    this.opened = true;
    const first = this.boxes.values().next().value;
    first?.focus();
  }

  /** Take it off the screen and hand focus back where it came from. */
  close(): void {
    if (!this.opened) return;
    this.element.remove();
    this.opened = false;
    this.returnTo?.focus?.();
    this.whenClosed();
  }

  /** Which formats are ticked, in the order they were drawn. */
  private ticked(): ExportFormat[] {
    return EXPORT_FORMATS.filter((format) => this.boxes.get(format)?.checked === true);
  }

  /**
   * Write every ticked format into one folder.
   *
   * The folder is asked for **once**, before any file is written, so the
   * formats cannot land in different places. Cancelling the dialog in the shell
   * writes nothing, exactly as the single-format export did. Outside the shell
   * there is no dialog, and the engine falls back to where the last export
   * went.
   */
  async submit(): Promise<void> {
    if (this.running) return;
    const formats = this.ticked();
    if (formats.length === 0) {
      this.summary.textContent = say("exportNothingTicked");
      this.ports.announce(say("exportNothingTicked"), true);
      return;
    }
    this.running = true;
    this.setBusy(true);
    this.summary.textContent = "";
    for (const line of this.lines.values()) {
      line.textContent = "";
      line.removeAttribute("title");
    }
    try {
      const picked = await this.ports.pickFolder(say("chooseFolder"));
      if (this.ports.shell && picked === null) return;
      const into = picked ?? undefined;
      const results = await exportMany(this.slug, formats, into, this.ports.write, (progress) =>
        this.paint(progress),
      );
      const written = results.filter((result) => result.state === "done").length;
      const failed = results.length - written;
      const said = fill("exportSummary", { done: written, all: results.length });
      this.summary.textContent = said;
      this.ports.announce(said, failed > 0);
    } finally {
      this.running = false;
      this.setBusy(false);
    }
  }

  /** Show one format's progress line. */
  private paint(progress: ExportProgress): void {
    const line = this.lines.get(progress.format);
    if (!line) return;
    const name = formatSaid(progress.format);
    if (progress.state === "running") {
      line.textContent = `${name} · ${say("exporting")}`;
      return;
    }
    if (progress.state === "done" && progress.written) {
      line.textContent = `${name} · ${writtenSaid(progress.written).said}`;
      return;
    }
    if (progress.why) {
      line.textContent = `${name} · ${progress.why.said}`;
      line.title = progress.why.detail;
      this.ports.announce(progress.why.said, true, progress.why.detail);
    }
  }

  /** A run in flight may not be started twice, and its boxes stay put. */
  private setBusy(busy: boolean): void {
    this.go.disabled = busy;
    this.element.setAttribute("aria-busy", busy ? "true" : "false");
    for (const box of this.boxes.values()) box.disabled = busy;
  }
}
