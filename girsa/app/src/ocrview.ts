// The OCR queue drawer (G9): what the scans are reading, how fast, and the two
// controls the reader needs — stop/resume, and which scan goes first.
//
// The numbers are not invented here. Pages done and pages left come from the
// words log through `scan_queue`; the rate is measured over this run; the
// engine is whatever the shelf found on the PATH. The job itself is
// `ocrqueue.ts`, shared with the scan pane's *read this scan* button.

import { type OcrProgress, ocrRunner, queueTotals } from "./ocrqueue.ts";
import { fill, say } from "./say.ts";
import { button, shut } from "./controls.ts";
import { dock, undock, wideAs } from "./dock.ts";
import { cssEscape } from "./pane.ts";

export class OcrView {
  readonly element: HTMLElement;
  private readonly note: HTMLElement;
  private readonly status: HTMLElement;
  private readonly controls: HTMLElement;
  private readonly list: HTMLElement;
  private state: OcrProgress;

  get isOpen(): boolean {
    return this.element.classList.contains("is-open");
  }

  constructor() {
    this.element = document.createElement("section");
    this.element.className = "ocr";

    const head = document.createElement("header");
    head.className = "ocr-head";
    const title = document.createElement("span");
    title.className = "ocr-title";
    title.textContent = say("ocrTitle");
    title.title = say("ocrWhy");
    this.note = document.createElement("span");
    this.note.className = "ocr-note";
    const close = shut(() => this.close());
    head.append(title, this.note, close);

    this.status = document.createElement("div");
    this.status.className = "ocr-status";
    this.controls = document.createElement("div");
    this.controls.className = "ocr-controls";
    this.list = document.createElement("div");
    this.list.className = "ocr-list";
    this.element.append(head, this.status, this.controls, this.list);

    this.state = ocrRunner.snapshot();
    ocrRunner.subscribe((state) => {
      this.state = state;
      if (this.isOpen) this.paint();
    });
  }

  async toggle(): Promise<void> {
    if (this.isOpen) {
      this.close();
      return;
    }
    await this.show();
  }

  async show(): Promise<void> {
    this.element.classList.add("is-open");
    dock("ocr", wideAs("--suspects-wide"));
    await ocrRunner.refresh();
    this.paint();
  }

  close(): void {
    this.element.classList.remove("is-open");
    undock("ocr");
  }

  private paint(): void {
    // Every progress tick rebuilds the controls and the rows. Without this the
    // button the reader had just pressed with the keyboard — pause, or a scan
    // sent to the front — would be replaced under them and focus would fall
    // back to the page.
    const focused = document.activeElement;
    const held =
      focused instanceof HTMLElement && this.element.contains(focused)
        ? focused.dataset.ocrKey ?? null
        : null;
    const state = this.state;
    const totals = queueTotals(state.rows);
    this.note.textContent = state.running
      ? fill("ocrProgress", { read: totals.read, pages: totals.pages })
      : state.paused
        ? say("ocrPaused")
        : "";
    this.status.replaceChildren();

    const totalLine = document.createElement("p");
    totalLine.className = "ocr-line";
    totalLine.textContent = fill("ocrProgress", { read: totals.read, pages: totals.pages });
    const bar = document.createElement("div");
    bar.className = "ocr-bar";
    const fillBar = document.createElement("div");
    fillBar.className = "ocr-bar-fill";
    fillBar.style.width = `${totals.percent}%`;
    bar.append(fillBar);
    this.status.append(totalLine, bar);

    if (state.current !== null && state.currentPage !== null) {
      const row = state.rows.find((it) => it.slug === state.current);
      const line = document.createElement("p");
      line.className = "ocr-line ocr-current";
      line.textContent = fill("ocrReading", {
        title: row?.title ?? state.current,
        page: state.currentPage,
      });
      this.status.append(line);
    }
    if (state.rate !== null) {
      const line = document.createElement("p");
      line.className = "ocr-line";
      line.textContent = fill("ocrRate", { rate: Math.round(state.rate) });
      this.status.append(line);
    }
    const engine = document.createElement("p");
    engine.className = "ocr-line ocr-engine";
    if (state.engine !== null) {
      engine.textContent = fill("ocrEngine", { engine: state.engine });
    } else if (state.rows.some((row) => row.next !== null)) {
      engine.textContent = say("ocrNoEngine");
    }
    if (engine.textContent) this.status.append(engine);
    if (state.stopped) {
      const stopped = document.createElement("p");
      stopped.className = "ocr-line is-trouble";
      stopped.textContent = fill("ocrStoppedOn", { why: state.stopped });
      this.status.append(stopped);
    }

    this.paintControls();
    this.paintRows();
    if (!held) return;
    this.element
      .querySelector<HTMLElement>(`[data-ocr-key="${cssEscape(held)}"]`)
      ?.focus({ preventScroll: true });
  }

  private paintControls(): void {
    const state = this.state;
    this.controls.replaceChildren();
    if (state.rows.length === 0 || state.rows.every((row) => row.next === null)) {
      const done = document.createElement("span");
      done.className = "ocr-done";
      done.textContent = state.rows.length === 0 ? say("ocrEmpty") : say("ocrAllDone");
      this.controls.append(done);
      return;
    }
    const label = state.running ? say("ocrPause") : state.paused ? say("ocrResume") : say("ocrReadScans");
    const why = state.running ? say("ocrPause") : state.paused ? say("ocrResume") : say("ocrReadScansWhy");
    const toggle = button(label, why, () => {
      if (state.running) void ocrRunner.pause();
      else if (state.paused) void ocrRunner.resume();
      else void ocrRunner.start();
    });
    toggle.dataset.ocrKey = "toggle";
    this.controls.append(toggle);
  }

  private paintRows(): void {
    this.list.replaceChildren();
    if (this.state.rows.length === 0) return;
    for (const row of this.state.rows) {
      const line = document.createElement("div");
      line.className = "ocr-row";
      line.dataset.slug = row.slug;
      if (row.slug === this.state.current) line.classList.add("is-reading");

      const title = document.createElement("span");
      title.className = "ocr-row-title";
      title.textContent = row.title;

      const count = document.createElement("span");
      count.className = "ocr-row-count";
      // A bare `0 / 90` has no strong character to settle its direction, and in
      // the right-to-left window it was laid out `90 / 0`.
      count.setAttribute("dir", "ltr");
      count.textContent = `${row.read} / ${row.pages}`;
      count.title = fill("ocrProgress", { read: row.read, pages: row.pages });

      const next = document.createElement("span");
      next.className = "ocr-row-next";
      next.textContent =
        row.next === null ? say("ocrRowDone") : fill("ocrPageNext", { page: row.next });

      const action = button(
        this.state.running ? say("ocrFront") : say("ocrReadNow"),
        this.state.running ? say("ocrFrontWhy") : say("ocrReadNowWhy"),
        () => {
          if (row.next === null) return;
          if (this.state.running) void ocrRunner.prioritise(row.slug);
          else void ocrRunner.start(row.slug);
        },
      );
      action.className = "tool";
      action.disabled = row.next === null;
      action.dataset.ocrKey = `row:${row.slug}`;

      line.append(title, count, next, action);
      this.list.append(line);
    }
  }
}
