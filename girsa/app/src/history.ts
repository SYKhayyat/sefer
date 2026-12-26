// The return context behind *back* (D6).
//
// Following a link, a commentary, a contents row or a citation is a navigation:
// the reader was somewhere, with a panel open, and the new place is not what
// they meant to keep. A per-tab stack of return points makes going back a
// stack rather than a guess, and restoring the links panel at the passage it
// was showing is part of the same point as the passage itself.

/** Where the reader was, and what was open beside them. */
export interface ReturnPoint {
  /** The tab and focused pane they were reading. */
  tab: number;
  pane: number;
  slug: string;
  at: string | null;
  /** Whether the links panel was open, and the place it showed. */
  linksOpen: boolean;
  linksAt: string | null;
}

/** Two return points say the same thing — used to avoid a back press that goes nowhere. */
export function sameReturn(a: ReturnPoint, b: ReturnPoint): boolean {
  return (
    a.tab === b.tab &&
    a.pane === b.pane &&
    a.slug === b.slug &&
    a.at === b.at &&
    a.linksOpen === b.linksOpen &&
    a.linksAt === b.linksAt
  );
}

/** A bounded stack per tab. The newest point is last. */
export class Backs {
  private readonly stacks = new Map<number, ReturnPoint[]>();
  private readonly cap: number;

  constructor(cap = 40) {
    this.cap = Math.max(1, cap);
  }

  push(tab: number, point: ReturnPoint): void {
    const stack = this.stacks.get(tab) ?? [];
    const top = stack[stack.length - 1];
    if (top && sameReturn(top, point)) return;
    stack.push(point);
    while (stack.length > this.cap) stack.shift();
    this.stacks.set(tab, stack);
  }

  peek(tab: number): ReturnPoint | null {
    const stack = this.stacks.get(tab);
    return stack && stack.length > 0 ? stack[stack.length - 1]! : null;
  }

  pop(tab: number): ReturnPoint | null {
    const stack = this.stacks.get(tab);
    if (!stack || stack.length === 0) return null;
    const point = stack.pop()!;
    if (stack.length === 0) this.stacks.delete(tab);
    return point;
  }

  depth(tab: number): number {
    return this.stacks.get(tab)?.length ?? 0;
  }

  /**
   * One tab was closed at this index. Its own stack goes, every tab after it
   * moves down one with its history, and each return point's record of which
   * tab it belongs to is updated — closing one tab is not a reason to forget
   * where the reader was in all the others (#112).
   */
  closed(at: number): void {
    const moved = new Map<number, ReturnPoint[]>();
    for (const [tab, stack] of this.stacks) {
      if (tab === at) continue;
      const next = tab > at ? tab - 1 : tab;
      moved.set(
        next,
        stack.map((point) => ({ ...point, tab: next })),
      );
    }
    this.stacks.clear();
    for (const [tab, stack] of moved) this.stacks.set(tab, stack);
  }

  /**
   * One tab was dragged from `from` to `to`. Its stack goes with it, every
   * other tab whose index shifted moves with its own stack, and each return
   * point's record of which tab it belongs to is updated.
   *
   * Reordering a tab does not change what anybody was reading, so it is not a
   * reason to forget it (#111). `closeTabAt` has `closed` for the same reason.
   */
  moved(from: number, to: number): void {
    if (from === to) return;
    const now = (tab: number): number => {
      if (tab === from) return to;
      if (from < to) return tab > from && tab <= to ? tab - 1 : tab;
      return tab >= to && tab < from ? tab + 1 : tab;
    };
    const reordered = new Map<number, ReturnPoint[]>();
    for (const [tab, stack] of this.stacks) {
      const next = now(tab);
      reordered.set(
        next,
        stack.map((point) => ({ ...point, tab: next })),
      );
    }
    this.stacks.clear();
    for (const [tab, stack] of reordered) this.stacks.set(tab, stack);
  }

  clear(tab?: number): void {
    if (tab === undefined) this.stacks.clear();
    else this.stacks.delete(tab);
  }
}
