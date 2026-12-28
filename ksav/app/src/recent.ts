// The last few commands, for the "that felt off" record (`felt.ts`).
//
// No imports: the command doors (`macros.ts`) call it, and it must be callable
// from anywhere without creating a cycle. Memory only, gone with the session.

export interface RecentCommand {
  /** When it ran, in epoch milliseconds. */
  at: number;
  /** The action id, or `insert:<snippet>` for an insertion with no action. */
  id: string;
}

const RECENT_MAX = 20;
const SNIPPET_CHARS = 80;

const ring: RecentCommand[] = [];

/** Remember a command. Typed text is never given to this. */
export function rememberCommand(id: string): void {
  // The command that writes the record is not part of what happened before it.
  if (id === "thatFeltOff") return;
  ring.push({ at: Date.now(), id });
  if (ring.length > RECENT_MAX) ring.shift();
}

export function rememberSnippet(snippet: string): void {
  if (snippet) rememberCommand("insert:" + snippet.slice(0, SNIPPET_CHARS));
}

/** Oldest first. */
export function recentCommands(): RecentCommand[] {
  return ring.map((c) => ({ ...c }));
}
