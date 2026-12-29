// The Ksav source that travels beside a copy, so that a paste back into Ksav
// gets the source again. A leaf: the paste path reads it from anywhere.

const ATTR = "data-ksav-source";
export const CARRIED_TYPE = "application/x-ksav-source";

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

export const payload = (source: string, line: boolean) => JSON.stringify({ k: key(), s: source, l: line });

/** The attribute that carries `source` inside HTML. */
export function carryAttribute(source: string, line = false): string {
  return `${ATTR}="${encodeURIComponent(payload(source, line))}"`;
}

export interface Carried {
  source: string;
  /** Copied with nothing selected: it pastes as a line of its own. */
  line: boolean;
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
