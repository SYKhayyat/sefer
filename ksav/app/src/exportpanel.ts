// The multi-format export panel.
//
// One checkbox per file format, a single Export action, one chosen folder on a
// platform that has folder dialogs (or one download per file in a browser), and
// a live line per format with its own failure. The pure catalog and the run
// loop live in `exportmany.ts`; this file is the DOM around them.

import { el } from "./dom";
import { t, tf } from "./i18n";
import { closePanel, openPanel, panelHead } from "./panels";
import * as runtime from "./runtime";
import { flushSaves } from "./save";
import { chooseExportDestination, writeExportFile } from "./files";
import { prepareExport } from "./exports";
import {
  FORMAT_LABEL,
  MULTI_FORMATS,
  loadSelection,
  runExportMany,
  saveSelection,
  type ExportProgress,
  type MultiExportFormat,
} from "./exportmany";

/** Open the panel, replacing whatever the shared form modal was showing. */
export function openExportManyPanel(): void {
  runtime.closeMenus();
  const body = document.getElementById("form-modal-body");
  if (!body) return;

  let selected = loadSelection();
  let running = false;
  const boxes = new Map<MultiExportFormat, HTMLInputElement>();
  const lines = new Map<MultiExportFormat, HTMLElement>();

  const current = (): MultiExportFormat[] =>
    MULTI_FORMATS.filter((f) => boxes.get(f)?.checked);

  const remember = () => {
    selected = current();
    saveSelection(selected);
  };

  const checks = MULTI_FORMATS.map((format) => {
    const id = "export-many-" + format;
    const box = el("input", {
      type: "checkbox",
      id,
      onChange: remember,
    });
    box.checked = selected.includes(format);
    boxes.set(format, box);
    return el("label", { class: "menu-check export-many-check", for: id }, [
      box,
      " " + t(FORMAT_LABEL[format]),
    ]);
  });

  const lineFor = (format: MultiExportFormat): HTMLElement => {
    const line = el("div", { class: "export-many-line", "data-format": format, role: "status" });
    lines.set(format, line);
    return line;
  };

  const summary = el("div", { class: "export-many-summary", role: "status", "aria-live": "polite" });
  const go = el(
    "button",
    {
      class: "note-use",
      type: "button",
      id: "export-many-go",
      onClick: () => void start(),
    },
    [t("exportManyGo")],
  );

  const setLine = (progress: ExportProgress) => {
    const line = lines.get(progress.format);
    if (!line) return;
    const label = t(FORMAT_LABEL[progress.format]);
    if (progress.state === "running") {
      line.className = "export-many-line running";
      line.textContent = `${label}: ${t("exportManyWorking")}`;
    } else if (progress.state === "done") {
      line.className = "export-many-line done";
      line.textContent = `✓ ${label}: ${progress.said ?? (progress.files ?? []).join(", ")}`;
      if (progress.detail) line.title = progress.detail;
    } else if (progress.state === "failed") {
      line.className = "export-many-line failed";
      line.textContent = `✗ ${label}: ${tf("exportManyFailed", progress.why ?? t("exportFailed"))}`;
      if (progress.why) line.title = progress.why;
    }
  };

  const setBusy = (busy: boolean) => {
    running = busy;
    go.disabled = busy;
    for (const box of boxes.values()) box.disabled = busy;
  };

  const start = async () => {
    if (running) return;
    const formats = current();
    if (!formats.length) {
      summary.className = "export-many-summary failed";
      summary.textContent = t("exportManyNone");
      boxes.get("pdf")?.focus();
      return;
    }
    setBusy(true);
    summary.className = "export-many-summary";
    summary.textContent = t("exportManyRunning");
    // A previous run's lines are not this run's progress: clear them all before
    // drawing the new set, so an old failure cannot sit beside a new result.
    for (const format of MULTI_FORMATS) {
      const line = lines.get(format);
      if (!line) continue;
      line.className = "export-many-line";
      line.textContent = "";
      line.removeAttribute("title");
    }
    for (const format of formats) {
      const line = lines.get(format);
      if (line) {
        line.className = "export-many-line waiting";
        line.textContent = `${t(FORMAT_LABEL[format])}: ${t("exportManyWaiting")}`;
      }
    }
    try {
      await flushSaves();
      const dest = await chooseExportDestination();
      if (!dest) {
        // Cancelled the folder dialog: no file written, and the panel is ready.
        summary.textContent = "";
        setBusy(false);
        go.focus();
        return;
      }
      const results = await runExportMany(
        formats,
        prepareExport,
        (file) => writeExportFile(dest, file),
        setLine,
      );
      const failed = results.filter((r) => r.state === "failed").length;
      const done = results.length - failed;
      summary.className = failed ? "export-many-summary failed" : "export-many-summary done";
      summary.textContent = failed
        ? tf("exportManySomeFailed", String(done), String(failed))
        : tf("exportManyAllDone", String(done));
      if (failed) runtime.setStatus("✗ " + summary.textContent, "err");
      else runtime.setStatus("✓ " + summary.textContent, "ok");
    } catch (e) {
      const why = e instanceof Error ? e.message : String(e);
      summary.className = "export-many-summary failed";
      summary.textContent = why;
      runtime.setStatus("✗ " + why, "err");
    } finally {
      setBusy(false);
      if (go.isConnected) go.focus();
    }
  };

  body.replaceChildren(
    panelHead("form-modal", "exportManyTitle"),
    el("p", { class: "styles-lede" }, [t("exportManyLede")]),
    el("fieldset", { class: "export-many-set" }, [
      el("legend", {}, [t("exportManyLegend")]),
      el("div", { class: "export-many-checks" }, checks),
    ]),
    el("div", { class: "export-many-lines", "aria-live": "polite" }, MULTI_FORMATS.map(lineFor)),
    summary,
    el("div", { class: "modal-actions" }, [
      go,
      el("button", { class: "sc-key", type: "button", onClick: () => closePanel("form-modal") }, [t("close")]),
    ]),
  );
  openPanel("form-modal");
  boxes.get(MULTI_FORMATS[0])?.focus();
}
