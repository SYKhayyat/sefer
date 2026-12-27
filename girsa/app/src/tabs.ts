// Tab verbs that are about the *strip* rather than any one pane: closing the
// others and finding a tab once the strip is too long to scan.

/** Above this many tabs the strip also gets an "all open books" menu. */
export const TAB_OVERFLOW = 8;

/** Whether the strip has outgrown a quick scan and needs the menu. */
export function overflowing(count: number, limit = TAB_OVERFLOW): boolean {
  return count > limit;
}

/**
 * Every pane that is still open, in any tab.
 *
 * `draw()` keeps a pane's view alive when it already has one, because that is
 * what keeps the reader's scroll position, folded headings and lit find places
 * under them. Pruning those views against the **active tab only** threw the
 * other tabs' views away every time the reader switched, and coming back rebuilt
 * the sefer from the top. The workspace is the authority for what is open, not
 * the one tab on screen.
 */
export function livePaneIds(
  tabs: readonly { panes: readonly { id: number }[] }[],
): Set<number> {
  const live = new Set<number>();
  for (const open of tabs) for (const pane of open.panes) live.add(pane.id);
  return live;
}

/**
 * The index order in which *close others* should be sent to the shell.
 *
 * Highest first: removing a tab at a lower index would shift every later one,
 * so closing down from the end keeps each original index valid until its turn,
 * and the active tab — which the caller skips — never moves while we work.
 */
export function closeOthersOrder(count: number, active: number): number[] {
  if (!Number.isInteger(count) || count < 2) return [];
  if (!Number.isInteger(active) || active < 0 || active >= count) return [];
  return Array.from({ length: count }, (_, index) => index)
    .filter((index) => index !== active)
    .sort((a, b) => b - a);
}

/**
 * Which tab a drag started on, or `null` when the drag carries no tab index.
 *
 * `Number("")` is `0`, so a drop from somewhere else — selected text, a file,
 * a drag whose dataTransfer has no `text/plain` — read as *tab 0* and silently
 * moved the first tab to the drop target. Only a non-empty whole number names
 * a tab.
 */
export function draggedFrom(raw: string | null | undefined): number | null {
  if (raw === null || raw === undefined) return null;
  const text = raw.trim();
  if (text === "") return null;
  const n = Number(text);
  return Number.isInteger(n) && n >= 0 ? n : null;
}
