//! The links on the line you are standing on, and what you have said about
//! them.
//!
//! spec.md §8.3, BUILDER.md W23. Two halves: finding the edges that touch a
//! segment at all, and putting your repair layer over them.
//!
//! # Finding them without reading four million edges
//!
//! An edge is stored **once, in the shard of the work it points from** (§8.2),
//! so the outgoing half is one file: the shard of the sefer you are reading.
//! The incoming half is the hard one — *who comments on this se'if* is the
//! reverse direction, and answering it honestly would mean opening seven
//! thousand shards.
//!
//! It does not, because W28's `inbound.jsonl` holds every edge that lands on a
//! work, filed under that work. So the incoming half is **one more file**, and
//! that cache is the difference between a sidebar and a spinner.
//!
//! Until W28 the incoming half read the shards of every work the companions
//! cache listed as joined to this one — which was a handful to a few dozen
//! files, and was capped: `girsa-companions` keeps the top 200 works per sefer,
//! so a line in Berakhot, which is joined to 1,600 works, could have its rarer
//! commentaries silently missing. One file has no cap.
//!
//! When the cache is not there, the incoming half is **empty and says so**
//! rather than being quietly short: a link sidebar missing half its links is
//! indistinguishable, from the reader's chair, from a sefer nobody comments on.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use girsa_corpus::segment::Ordinal;
use girsa_corpus::standing::{Moved, Moves, Standing};
use girsa_link::repair::{Repaired, Repairs};
use girsa_link::{inbound, store, Anchor, EdgeType};

use crate::session::Pointing;
use crate::shelf::Shelf;

/// One link on a segment, from that segment's point of view.
#[derive(Debug, Clone)]
pub struct Link {
    /// The edge as it stands after your layer, and what it was before.
    pub repaired: Repaired,
    /// Whether this segment is the end the edge points **from**.
    pub outgoing: bool,
    /// The other end, **where its words are now**.
    ///
    /// The name the row was stored under is still in `repaired`, which is what
    /// names the edge in your layer.
    pub other: Anchor,
    /// The sefer at the other end, as the shelf names it.
    pub work: String,
    pub he_title: String,
    /// The same sefer's other name, so the window can print whichever the reader
    /// asked for (W41) without going back to the shelf per row.
    pub en_title: String,
    /// What kind of book speaks at the other end (D2, E3).
    ///
    /// Read off the work's own taxonomy — [`girsa_corpus::taxonomy::class_of`]
    /// — and never stored on an edge or tagged per link: a link says *how* two
    /// places are joined (`EdgeType`), and this says *what kind of sefer* the
    /// far end is, which is a fact about the sefer and the same on every edge
    /// that lands in it. A far end the shelf does not know is `other`.
    ///
    /// It is carried here rather than worked out by each caller because every
    /// surface that lists links asks the same question — the window's panel,
    /// the MCP `links` tool — and two places asking the shelf separately is how
    /// two answers to it get invented.
    pub class: &'static str,
    /// True when the far work is not on this shelf at all (E6, E4).
    ///
    /// The edge is still a real edge and still listed; what the reader must
    /// not be promised is that following it opens a sefer they don't have.
    pub outside: bool,
    pub address: String,
    /// Which words of **the segment you are standing on** this link is about
    /// (spec.md §8.4, W24), as characters of the text the pane drew.
    ///
    /// `None` when nothing says: the link is on the whole segment, which is
    /// what the shipped data addresses and what most links will say forever.
    pub span: Option<std::ops::Range<usize>>,
    /// Whether the other end is a place its sefer **no longer has**.
    ///
    /// Upstream deleted it and the importer wrote that down. There is nowhere
    /// to follow it to, so the link is still listed, under the sefer alone:
    /// `address` is empty, because the address it had may be the address of
    /// the se'if that moved up into its place, and printing that would cite
    /// words nobody quoted.
    pub gone: bool,
    /// Whether the words this link was pinned on, **on the segment you are
    /// standing on**, are not in it any more.
    ///
    /// Set by [`place`] and false until it has run. Without it a pin whose
    /// words were deleted reads exactly like a link on the whole segment.
    pub lost: bool,
}

impl Link {
    /// How the far end is cited, for the row.
    #[must_use]
    pub fn said(&self) -> String {
        if self.address.is_empty() {
            self.he_title.clone()
        } else {
            format!("{} {}", self.he_title, self.address)
        }
    }
}

/// What was asked, and what could not be answered.
#[derive(Debug, Clone)]
pub struct Touching {
    pub links: Vec<Link>,
    /// True when there is no companions cache, so the incoming half of the
    /// answer is missing. Shown, never swallowed.
    pub incoming_unknown: bool,
    /// True when the landing index **exists and could not be used**, so every
    /// row was gated instead.
    ///
    /// **Not the same answer as `incoming_unknown`, and saying so is the point.**
    /// That is the cache being absent, which costs the incoming half and is
    /// fixed by building it. This is the cache being present and wrong, which
    /// costs the same answers and a great deal more time on every panel, and is
    /// fixed by `girsa-link-types` re-indexing one work (#56). Before this the
    /// two were one `Option` and a reader had no way to know which they had.
    pub incoming_damaged: bool,
}

/// The links touching a segment: outgoing, incoming, and the ones you drew.
///
/// Sorted the way a reader wants to see them — the strongest claim first, then
/// by the sefer's name, so the list is stable between two openings of the same
/// line.
///
/// `at` is a [`Standing`] rather than an id, and that is the whole of W6's
/// promise reaching the graph: an edge is stored under the name its endpoint had
/// when the row was written, and a corpus update can cut that segment into
/// pieces, fold it into its neighbour, or put a new se'if beside it whose name
/// is spelled like one of its pieces. `Open::standing` is what knows which.
#[must_use]
pub fn touching(shelf: &Shelf, repairs: &Repairs, at: &Standing) -> Touching {
    let root = shelf.root();

    // Which rows are worth understanding. Both files are read whole either way —
    // the cost that mattered was never the disk, it was building an `Edge` out
    // of every row in a 27 MB shard to keep sixty of them. The gate is text and
    // is generous; `names` below is still the only thing that decides.
    //
    // A repair that re-anchored an edge can have moved it onto this line from
    // somewhere its stored ends do not mention, so those rows are let through by
    // name and re-tested after the layer is applied. Skipping that would drop
    // exactly the links a reader moved by hand.
    let mut wanted = store::Landing::naming(at);
    for moved in repairs.moved_from() {
        wanted.also_moved(moved);
    }

    // Outgoing: one file, the shard of the sefer you are reading.
    let mine = read_shard(root, at.at().work(), &wanted);
    let mut far = FarEnds::default();
    let mut links = Vec::new();
    for repaired in repairs.apply(mine) {
        if repaired.edge.from.names(at) {
            links.push(link(shelf, &mut far, repaired, true));
            continue;
        }
        // An edge whose two ends are in one work is written into that work's
        // shard and deliberately **not** into its inbound cache — the shard
        // already holds it. So this file is the only place it can be found
        // from its far end, and the panel used to skip it there: standing on
        // the line a same-work link points at showed nothing.
        if repaired.edge.to.names(at) {
            links.push(link(shelf, &mut far, repaired, false));
        }
    }
    finish(shelf, repairs, at, links, &mut far)
}

/// The links touching each of a run of places, reading the shard once.
///
/// A window of a commentary asks this of every line in it, and the outgoing
/// half of each answer is the same file. Read once per window, not once per
/// line: the gate takes the union of every place's names and the exact test
/// (`names`) still decides what belongs to each. The answer is in the order
/// asked, one [`Touching`] per standing.
///
/// The places must all be in the same work — a window is of one sefer — and a
/// list across two works would read the first work's shard for both. The
/// caller that breaks that rule gets what it asked for; nothing in the window
/// does.
#[must_use]
pub fn touching_each(shelf: &Shelf, repairs: &Repairs, ats: &[Standing]) -> Vec<Touching> {
    let Some(first) = ats.first() else {
        return Vec::new();
    };
    let root = shelf.root();
    let mut wanted = store::Landing::naming(first);
    for at in &ats[1..] {
        wanted.also_naming(&store::Landing::naming(at));
    }
    for moved in repairs.moved_from() {
        wanted.also_moved(moved);
    }
    let mine: Vec<Repaired> = repairs.apply(read_shard(root, first.at().work(), &wanted));
    // Which lines each name belongs to, worked out once. Every edge in `mine`
    // is then placed on the lines it names instead of being tested against
    // every line in the window: the other order is k × m anchor tests, which
    // is quadratic in the window for a shard whose rows grow with it.
    let mut by_name: BTreeMap<(String, Ordinal), Vec<usize>> = BTreeMap::new();
    for (i, at) in ats.iter().enumerate() {
        for name in at.names() {
            by_name
                .entry((name.work().to_string(), name.ordinal().clone()))
                .or_default()
                .push(i);
        }
    }
    let mut per_at: Vec<Vec<Link>> = (0..ats.len()).map(|_| Vec::new()).collect();
    let mut far = FarEnds::default();
    for repaired in &mine {
        let mut outgoing: Vec<usize> = Vec::new();
        matching_ats(&repaired.edge.from, &by_name, &mut outgoing);
        for &i in &outgoing {
            per_at[i].push(link(shelf, &mut far, repaired.clone(), true));
        }
        // The same rule `touching` keeps: an edge whose two ends are in one
        // work is only in this shard. A window that asked for the outgoing
        // half alone lost it from the end it points at. An edge that already
        // went out from this line is not added again from its far end.
        let mut incoming: Vec<usize> = Vec::new();
        matching_ats(&repaired.edge.to, &by_name, &mut incoming);
        for i in incoming {
            if !outgoing.contains(&i) {
                per_at[i].push(link(shelf, &mut far, repaired.clone(), false));
            }
        }
    }
    let mut out = Vec::with_capacity(ats.len());
    for (i, at) in ats.iter().enumerate() {
        let links = std::mem::take(&mut per_at[i]);
        out.push(finish(shelf, repairs, at, links, &mut far));
    }
    out
}

/// The lines an anchor names, by the same rule as [`Anchor::names`].
///
/// A point is one set lookup on the name it was written under. A run covers
/// the names between its ends in reading order, which is the ordinal range of
/// its work.
fn matching_ats(
    anchor: &Anchor,
    by_name: &BTreeMap<(String, Ordinal), Vec<usize>>,
    out: &mut Vec<usize>,
) {
    let work = anchor.from.work().to_string();
    let Some(to) = &anchor.to else {
        if let Some(ats) = by_name.get(&(work, anchor.from.ordinal().clone())) {
            out.extend_from_slice(ats);
        }
        return;
    };
    for (_, ats) in
        by_name.range((work.clone(), anchor.from.ordinal().clone())..=(work, to.ordinal().clone()))
    {
        out.extend_from_slice(ats);
    }
    out.sort_unstable();
    out.dedup();
}

/// The links touching one place, with the outgoing half already read.
fn finish(
    shelf: &Shelf,
    repairs: &Repairs,
    at: &Standing,
    mut links: Vec<Link>,
    far: &mut FarEnds,
) -> Touching {
    let root = shelf.root();

    // Incoming: the edges that land on this sefer, from the cache that holds
    // them under it.
    //
    // Whether the cache exists at all is a different question from whether it
    // lists anything for this sefer, and answering the first with the second
    // would tell a reader "nothing links here" when the truth is "I have not
    // been told what does".
    //
    // The index knows where rows land and can read a few kilobytes instead of
    // twenty-seven megabytes — but it knows it from the rows as *stored*, and a
    // re-anchored edge is precisely one that is not where its row says. So a
    // reader who has moved a link by hand takes the gate over the whole file,
    // which finds it. Slower for them, and the same answers for everyone: both
    // paths hand what they find to the same `names` test below.
    let incoming_unknown = !inbound::built(root);

    // **Absent is not damaged**, and before this they were one `Option`. A
    // shelf nobody ever indexed is not broken; a shelf whose index has a torn
    // row in it is, and the two want different repairs — one command either way,
    // but you cannot pick the right one if you cannot tell them apart (#56).
    //
    // A reader who has moved a link by hand is neither: no index over stored
    // rows can serve them, and that is their own doing rather than something to
    // be handed a repair command for.
    let indexed = if repairs.moves_anything() {
        None
    } else {
        match inbound::read_at(root, at.at().work(), at) {
            Ok(edges) => Some(edges),
            Err(why) => {
                eprintln!(
                    "the landing index for {} is unusable: {why}",
                    at.at().work()
                );
                None
            }
        }
    };
    let incoming_damaged = indexed.is_none()
        && !repairs.moves_anything()
        && !matches!(
            inbound::Landings::of(root, at.at().work()),
            Err(inbound::Unusable::Absent)
        );
    let onto = indexed.unwrap_or_else(|| {
        let mut wanted = store::Landing::naming(at);
        for moved in repairs.moved_from() {
            wanted.also_moved(moved);
        }
        inbound::read_landing(root, at.at().work(), &wanted).unwrap_or_default()
    });

    for repaired in repairs.apply(onto) {
        if !repaired.edge.to.names(at) {
            continue;
        }
        links.push(link(shelf, far, repaired, false));
    }

    // …the ones you drew, which are in no shard at all…
    for repaired in repairs.drawn_touching(at) {
        let outgoing = repaired.edge.from.names(at);
        links.push(link(shelf, far, repaired, outgoing));
    }

    // …and what you have written about this line (W27).
    //
    // This is the whole of spec.md §11's claim, and it is four lines because it
    // has to be: a note's edge is a `girsa_link::Edge` like the four million
    // Sefaria seeded, so *what have I written that touches this sugya* is
    // answered here, by this function, in the same list and the same sort —
    // not by a second panel with a second idea of what a connection is.
    //
    // Through `repairs.apply` like everything else, so a note's edge can be
    // retyped or rejected by W23's layer; and `mine`, because you wrote it.
    for repaired in repairs.apply(shelf.notes().edges_touching(at)) {
        let outgoing = repaired.edge.from.names(at);
        let mut repaired = repaired;
        repaired.mine = true;
        links.push(link(shelf, far, repaired, outgoing));
    }

    // Commentary first, then everything else (W37).
    //
    // > *"kishuri i cant tell what is going on. it is hard to read."*
    //
    // A line of Gemara can have four commentaries on it and forty seforim that
    // cite it, and the list was sorted by confidence — so a `references` edge
    // somebody scored at 0.9 stood above Rashi. *Somebody wrote about this line*
    // and *somebody mentioned this line* are different enough that ranking them
    // together is what made the panel unreadable.
    links.sort_by(|a, b| {
        commentary_first(&a.repaired.edge.edge_type)
            .cmp(&commentary_first(&b.repaired.edge.edge_type))
            .then_with(|| {
                b.repaired
                    .confidence()
                    .partial_cmp(&a.repaired.confidence())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| a.repaired.edge.edge_type.cmp(&b.repaired.edge.edge_type))
            .then_with(|| a.he_title.cmp(&b.he_title))
            .then_with(|| a.other.from.cmp(&b.other.from))
    });
    Touching {
        links,
        incoming_unknown,
        incoming_damaged,
    }
}

/// How many stored links leave each segment of one sefer (E2).
///
/// Read once when the reader turns on the margin count, never per drawn line.
/// The result is keyed by the segment id the pane draws, and the count is of
/// edges after the reader's repair layer — the same graph the links panel
/// reads, just counted in one pass instead of one line at a time.
#[must_use]
pub fn outgoing_counts(shelf: &Shelf, slug: &str) -> std::collections::BTreeMap<String, usize> {
    let mut counts = std::collections::BTreeMap::new();
    let root = shelf.root();
    let edges = store::read_edges_landing(
        &store::edges_path(root, slug),
        &store::Landing::everything(),
    )
    .unwrap_or_default();
    for repaired in shelf.repairs().apply(edges) {
        if repaired.edge.from.from.work() != slug {
            continue;
        }
        add_anchor(&mut counts, &repaired.edge.from);
    }
    counts
}

fn add_anchor(counts: &mut std::collections::BTreeMap<String, usize>, anchor: &Anchor) {
    *counts.entry(anchor.from.to_string()).or_default() += 1;
    if let Some(far) = &anchor.to {
        if far != &anchor.from {
            *counts.entry(far.to_string()).or_default() += 1;
        }
    }
}

/// Which band a link sorts into: what somebody *wrote about* this line, then what
/// merely *mentions* it.
///
/// Two bands and not a full ordering of the eight edge types, because that is the
/// distinction a reader is actually making when they open the panel. Within a band
/// the old order stands.
fn commentary_first(kind: &girsa_link::EdgeType) -> u8 {
    match kind {
        girsa_link::EdgeType::CommentsOn | girsa_link::EdgeType::Translates => 0,
        _ => 1,
    }
}

fn read_shard(root: &Path, slug: &str, wanted: &store::Landing) -> Vec<girsa_link::Edge> {
    store::read_edges_landing(&store::edges_path(root, slug), wanted).unwrap_or_default()
}

/// Which words of the segment you are standing on a link is about, where
/// anything says (spec.md §8.4, W24).
///
/// Three sources and no fourth: **you pinned it**, **the volume the base text
/// came from says so**, or the commentary at the far end declares a dibur
/// hamatchil that is in this line exactly once. A link with none of them is on
/// the whole segment, which is what the shipped data addresses.
///
/// # Both of its inputs, and why there are two texts
///
/// `at` is a [`Standing`] and not an id. A pin and a mined anchor are both
/// written down under the name the place had when they were recorded, and
/// `#7.1` is what a **cut** of `#7` mints *and* what upstream **inserting** a
/// se'if after `#7` is named — `SegmentId::covers`, which is what this asked
/// until now, cannot tell those apart. `girsa_corpus::standing` is the whole
/// argument.
///
/// **The two predicates happened to agree on every input this can be given**, and
/// that is worth saying rather than leaving implied: an inserted se'if is not
/// reachable by the link either, because the edge is stored under `#7` and
/// `Anchor::names` already asks `Standing`. So `covers` was not producing a
/// witnessed misplacement here — it was right by a property of `Standing`'s
/// walk that nothing states, and the walk is free to change. The words half is
/// where the damage was: on a piece of a cut parent that does not hold them,
/// `covers` said yes and the raw offsets drew a twenty-character highlight over
/// the wrong line. `girsa_corpus::span` holds the cut/insertion disagreement
/// itself, in `a_mark_belonging_to_another_seif_places_nothing`.
///
/// `base` is what the pane drew and `printed` is what is on disk, and the two
/// are different texts for any segment you have corrected. The mined anchor's
/// offsets are a position in `printed` — they come out of the raw sefer text at
/// ingest — so they are read there, and the **words** they name are what gets
/// found again in `base`. `girsa_corpus::span::Anchored` is the one rule, and
/// `Mark::place` and `Layer::apply` already go through it.
///
/// The far end's words are only looked at when that sefer is **already open** —
/// the panel is not entitled to read forty seforim off the disk to decorate a
/// list, and the case where this matters is the one where the commentary is in
/// the column beside you anyway.
#[must_use]
pub fn span_on(
    link: &Link,
    at: &Standing,
    base: &str,
    printed: &str,
    anchors: &[girsa_corpus::anchors::Anchor],
    far: Option<&crate::shelf::Open>,
    pointing: Pointing,
) -> Option<std::ops::Range<usize>> {
    if let Some(placed) = link
        .repaired
        .pinned
        .as_ref()
        .and_then(|pin| pin.place(at, base))
    {
        return Some(placed.span);
    }
    // The anchors mined at ingest, **before** anything that needs the far sefer
    // open. `girsa_corpus::anchors` records where each commentary attaches —
    // 43,883 of them in Shulchan Arukh Orach Chayim alone — and nothing read
    // them, while `spans.rs` opened by saying *"nothing in the shipped data says
    // which words"*. Two files, one spec section, one saying the datum exists
    // and one saying it does not.
    //
    // First because it is the better answer and not merely a cheaper one: it is
    // what the volume itself said, rather than a phrase found by searching, and
    // it works for a commentary the reader has **not opened** — which is exactly
    // when a span is worth most, since the words are what would tell them
    // whether to open it.
    //
    // The commentator is matched by the shelf's English title, which is how the
    // corpus spells the name inside the anchor.
    if let Some(placed) = crate::spans::anchor_span(anchors, at.at(), printed, &link.en_title)
        .and_then(|bound| bound.place(at, base))
    {
        return Some(placed.span);
    }
    let far = far?;
    let commentary = far
        .position_of(&link.other.from)
        .and_then(|nth| far.segments.get(nth))?;
    crate::spans::dibur_span(base, &commentary.text, pointing)
}

/// Put a link on the words it is about, and say when it cannot be.
///
/// [`span_on`], and one thing it has no way to return: that the reader pinned
/// this link on words of **this** line and the line no longer has them. A pin
/// on the other end of the link is not that, and neither is a link nobody
/// pinned.
pub fn place(
    link: &mut Link,
    at: &Standing,
    base: &str,
    printed: &str,
    anchors: &[girsa_corpus::anchors::Anchor],
    far: Option<&crate::shelf::Open>,
    pointing: Pointing,
) {
    link.lost = link
        .repaired
        .pinned
        .as_ref()
        .is_some_and(|pin| at.named_by(&pin.at) && pin.place(at, base).is_none());
    link.span = span_on(link, at, base, printed, anchors, far, pointing);
}

/// Keep the links that touch a highlight.
///
/// A link whose words are known and are **not** these words goes; a link with no
/// span stays, because it is on the whole segment and the whole segment includes
/// what was highlighted. Dropping those would be answering "which links are on
/// these words" with "the ones I happen to know the words of".
#[must_use]
pub fn touching_words(links: Vec<Link>, span: std::ops::Range<usize>) -> Vec<Link> {
    links
        .into_iter()
        .filter(|link| {
            link.span
                .as_ref()
                .is_none_or(|on| on.start < span.end && span.start < on.end)
        })
        .collect()
}

/// Where the far ends of one panel's links are now (#45).
///
/// An edge is stored under the names its ends had when the row was written.
/// [`Standing`] settles that for the end the reader is on. The other end is a
/// place in a sefer that is usually not open, and the stored name can be out
/// of date in two ways: upstream folded the se'if into its neighbour and it is
/// not a place at all, or upstream put a se'if above it and it is the same
/// place under the next address. Printed as stored, the first is a se'if the
/// sefer does not have and the second is somebody else's se'if.
///
/// [`Shelf::moves`] knows both without opening the sefer. It is asked once for
/// each work of a panel and the answer held here, so 280 rows are not 280
/// locks.
#[derive(Default)]
struct FarEnds {
    moves: HashMap<String, std::sync::Arc<Moves>>,
}

impl FarEnds {
    /// The anchor as it stands now, or as it was stored where nothing says.
    ///
    /// A name that went to several places is cited at the first of them, and a
    /// run ends at the last, which is where `Open::position_of` lands when the
    /// sefer is opened there. A name upstream dropped keeps the name it was
    /// stored under: its words are nowhere, and the nearest surviving place is
    /// somebody else's. The second answer says so, and is true only when every
    /// end of the anchor is gone, so a run that lost one end is still a run.
    fn now(&mut self, shelf: &Shelf, stored: &Anchor) -> (Anchor, bool) {
        let slug = stored.from.work();
        let moves = self
            .moves
            .entry(slug.to_string())
            .or_insert_with(|| shelf.moves(slug));
        let gone = moves.of(&stored.from) == Moved::Gone
            && stored
                .to
                .as_ref()
                .is_none_or(|end| moves.of(end) == Moved::Gone);
        let from = match moves.of(&stored.from) {
            Moved::To(places) => places.into_iter().next(),
            Moved::Still | Moved::Gone => None,
        };
        let to = stored.to.as_ref().and_then(|end| match moves.of(end) {
            Moved::To(places) => places.into_iter().next_back(),
            Moved::Still | Moved::Gone => None,
        });
        if from.is_none() && to.is_none() {
            return (stored.clone(), gone);
        }
        let from = from.unwrap_or_else(|| stored.from.clone());
        let now = match to.or_else(|| stored.to.clone()) {
            Some(to) if from <= to => Anchor::span(from, to),
            Some(_) | None => Anchor::point(from),
        };
        (now, gone)
    }
}

fn link(shelf: &Shelf, far: &mut FarEnds, repaired: Repaired, outgoing: bool) -> Link {
    let (other, gone) = far.now(
        shelf,
        if outgoing {
            &repaired.edge.to
        } else {
            &repaired.edge.from
        },
    );
    let work = other.from.work().to_string();
    let named = shelf.work(&work);
    let he_title = named.map_or_else(|| work.clone(), |w| w.he_title.clone());
    let en_title = named.map_or_else(|| work.clone(), |w| w.en_title.clone());
    let class = named.map_or("other", girsa_corpus::taxonomy::class_of);
    let outside = named.is_none();
    Link {
        // **Through the one formatter**, like the margin of a line and like a
        // chain hop. This was `SegmentId::address()` — the id's own spelling of
        // where it is, which `sending::printed_address` exists to stop anybody
        // showing a person — so a links panel on Yoreh De'ah listed
        // `טור yoreh_deah:1:1` and `טורי זהב על שולחן ערוך אבן העזר 156:2`:
        // Latin digits and a colon in a Hebrew panel, on every row.
        //
        // The style is the reader's, and it is not reachable here: `Link` is
        // built from the graph and the shelf, neither of which holds a
        // preference. `HebrewFull` is what the margin of every line already
        // uses, so a row and the line it points at say the place the same way.
        address: named.filter(|_| !gone).map_or_else(
            || {
                if gone {
                    String::new()
                } else {
                    other.from.address()
                }
            },
            |work| {
                crate::sending::printed_address_in(
                    work,
                    Some(&shelf.sections(&work.slug)),
                    &other.from,
                    girsa_cite::CiteStyle::HebrewFull,
                )
            },
        ),
        other,
        work,
        he_title,
        en_title,
        class,
        outside,
        outgoing,
        repaired,
        span: None,
        gone,
        lost: false,
    }
}

/// One sefer's share of one corpus class (D2).
///
/// The second level of the drilldown: *which seforim in this class speak on
/// this line, and how many times each*.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SeferInClass {
    pub work: String,
    /// The sefer's Hebrew title, as the shelf has it — the name the MCP answers
    /// use for a sefer; a surface with a language picks its own name for the
    /// row it draws from `Link::he_title`/`Link::en_title`.
    pub title: String,
    pub links: usize,
}

/// One corpus class and the sefarim speaking in it, with counts (D2, E3).
///
/// The first level of the drilldown: *what kinds of sefer are talking about
/// this line, and how much does each kind say*. The third level is the link
/// rows themselves, whose words are [`crate::link_words`]'s answer.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ClassGroup {
    /// One of [`girsa_corpus::taxonomy::CLASSES`].
    pub class: &'static str,
    /// How many link rows the whole class holds.
    pub links: usize,
    /// The seforim inside the class, in the order they first spoke.
    pub sefarim: Vec<SeferInClass>,
}

/// The links grouped the way the panel drills: class first, then sefer, with
/// counts (D2, E3).
///
/// Classes come in the deliberate order of [`girsa_corpus::taxonomy::CLASSES`]
/// — commentaries, targumim, the canonical kinds in the order a reader learns
/// them, `other` last — and a class with no rows is not returned. Inside a
/// class the seforim keep the order they first appeared in, so the caller's
/// own ordering (the lens, the pin) is what decides who speaks first.
///
/// The grouping is over the rows the caller already filtered, so a lens that
/// keeps one kind of claim is counted as what it let through, not as what was
/// there before it.
#[must_use]
pub fn by_class(links: &[Link]) -> Vec<ClassGroup> {
    let mut groups: Vec<ClassGroup> = Vec::new();
    for link in links {
        let found = groups.iter().position(|group| group.class == link.class);
        let at = match found {
            Some(at) => at,
            None => {
                groups.push(ClassGroup {
                    class: link.class,
                    links: 0,
                    sefarim: Vec::new(),
                });
                groups.len() - 1
            }
        };
        let group = &mut groups[at];
        group.links += 1;
        let seen = group
            .sefarim
            .iter()
            .position(|sefer| sefer.work == link.work);
        match seen {
            Some(sefer) => group.sefarim[sefer].links += 1,
            None => group.sefarim.push(SeferInClass {
                work: link.work.clone(),
                title: link.he_title.clone(),
                links: 1,
            }),
        }
    }
    let rank = |class: &str| {
        girsa_corpus::taxonomy::CLASSES
            .iter()
            .position(|known| *known == class)
            .unwrap_or(girsa_corpus::taxonomy::CLASSES.len())
    };
    groups.sort_by_key(|group| rank(group.class));
    groups
}

/// One kind of link, and what a reader is shown for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Named {
    /// The word on the wire — [`EdgeType::as_str`].
    pub key: &'static str,
    /// What it is called in the window.
    pub title: &'static str,
}

/// Every kind of link, labelled, strongest claim first.
///
/// # Why the labels are here and not in the window
///
/// `linksview.ts` held them, as a lookup table with a `?? kind` fallback — so
/// **a tenth edge type would print an English slug into a Hebrew interface**,
/// silently, and the first anyone knew of it would be `parallel-to` in a
/// sidebar. Twenty lines above that table, the same file draws the lenses from
/// a labelled list Rust sends, and asks nothing about what a lens is.
///
/// This is that list. The window draws whatever is on it; adding a kind is one
/// row of `EdgeType::ALL` and one line here, and there is no third place that
/// has to hear about it.
#[must_use]
pub fn kinds() -> Vec<Named> {
    EdgeType::ALL
        .into_iter()
        .map(|kind| Named {
            key: kind.as_str(),
            title: match kind {
                EdgeType::CommentsOn => "מפרש",
                EdgeType::Quotes => "מצטט",
                EdgeType::Paraphrases => "מביא",
                EdgeType::Codifies => "פוסק",
                EdgeType::Disputes => "חולק",
                EdgeType::Emends => "מגיה",
                EdgeType::ParallelTo => "מקביל",
                EdgeType::Translates => "מתרגם",
                EdgeType::References => "קשור",
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    // A panic in a test is a failure report. The workspace denies these in
    // library code, where a panic would take the reader's window with it.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use girsa_corpus::segment::Ordinal;
    use girsa_corpus::segment::SegmentId;
    use girsa_link::{Edge, EdgeType, Method};

    fn id(work: &str, n: u32) -> SegmentId {
        SegmentId::new(work, vec!["1".into(), n.to_string()], Ordinal::root(n))
    }

    #[test]
    fn a_link_counts_both_of_its_endpoints_once() {
        let mut counts = std::collections::BTreeMap::new();
        add_anchor(
            &mut counts,
            &Anchor::span(id("bavli/berakhot", 3), id("bavli/berakhot", 4)),
        );
        add_anchor(&mut counts, &Anchor::point(id("bavli/berakhot", 9)));
        assert_eq!(counts.get(&id("bavli/berakhot", 3).to_string()), Some(&1));
        assert_eq!(counts.get(&id("bavli/berakhot", 4).to_string()), Some(&1));
        assert_eq!(counts.get(&id("bavli/berakhot", 9).to_string()), Some(&1));
        assert_eq!(counts.len(), 3);
    }

    #[test]
    fn what_was_written_about_this_line_comes_before_what_merely_mentions_it() {
        // W37. The panel used to sort by confidence alone, so a `references` edge
        // scored at 0.9 stood above Rashi at 0.8 — and *somebody wrote about this
        // line* and *somebody mentioned this line* are not the same claim.
        use girsa_link::EdgeType;
        assert!(commentary_first(&EdgeType::CommentsOn) < commentary_first(&EdgeType::References));
        assert!(commentary_first(&EdgeType::Translates) < commentary_first(&EdgeType::References));
        // A targum is what somebody wrote about the pasuk; a parallel sugya is
        // not, however strong the link.
        assert_eq!(
            commentary_first(&EdgeType::CommentsOn),
            commentary_first(&EdgeType::Translates)
        );
        assert_eq!(
            commentary_first(&EdgeType::ParallelTo),
            commentary_first(&EdgeType::References)
        );
    }

    /// A work with the categories the corpus would file it under.
    fn classed(slug: &str, categories: &[&str]) -> girsa_corpus::work::Work {
        let mut work = crate::shelf::tests::work(slug);
        work.categories = categories.iter().map(|c| (*c).to_string()).collect();
        work
    }

    #[test]
    fn a_link_carries_the_class_of_the_book_at_the_other_end() {
        // D2, E3. The class is derived from the far work's own taxonomy and not
        // stored on the edge: an edge says *how* two places are joined, and
        // *what kind of sefer is speaking* is a fact about the sefer, the same
        // on every edge that lands in it.
        let mut rashi = classed(
            "bavli/rashi-on-berakhot",
            &["Talmud", "Bavli", "Rishonim on Talmud"],
        );
        rashi.commentary_on = vec![girsa_corpus::work::BaseText {
            slug: "mishnah/berakhot".into(),
            mapping: girsa_corpus::work::Mapping::ManyToOne,
        }];
        let shelf = crate::shelf::tests::shelf_of(
            vec![
                classed("mishnah/berakhot", &["Mishnah", "Seder Zeraim"]),
                rashi,
                classed("onkelos", &["Tanakh", "Targum"]),
                classed(
                    "shulchan-arukh/orach-chayim",
                    &["Halakhah", "Shulchan Arukh"],
                ),
            ],
            &crate::shelf::tests::scratch("girsa-links-class"),
        );
        let repairs = Repairs::nowhere();
        let here = id("mishnah/berakhot", 1);
        let class_of_edge_to = |work: &str| {
            let edge = Edge {
                from: Anchor::point(here.clone()),
                to: Anchor::point(id(work, 1)),
                edge_type: EdgeType::CommentsOn,
                method: Method::SefariaSeed,
                direction: girsa_link::Direction::NotRecorded,
                source_label: "commentary".into(),
            };
            let repaired = repairs.apply(vec![edge]).remove(0);
            link(&shelf, &mut FarEnds::default(), repaired, true).class
        };
        assert_eq!(class_of_edge_to("bavli/rashi-on-berakhot"), "mefarshim");
        assert_eq!(class_of_edge_to("onkelos"), "targum");
        assert_eq!(class_of_edge_to("shulchan-arukh/orach-chayim"), "halacha");
        // An end the shelf has never heard of is `other`, not dropped and not
        // guessed at.
        assert_eq!(class_of_edge_to("nowhere/sefer"), "other");
    }

    #[test]
    fn a_link_into_a_work_not_on_the_shelf_is_marked_outside() {
        // E6, E4: kept and flagged, never silently dropped.
        let repairs = Repairs::nowhere();
        let edge = Edge {
            from: Anchor::point(id("mishnah/berakhot", 1)),
            to: Anchor::point(id("nowhere/sefer", 1)),
            edge_type: EdgeType::CommentsOn,
            method: Method::SefariaSeed,
            direction: girsa_link::Direction::NotRecorded,
            source_label: "commentary".into(),
        };
        let shelf = crate::shelf::tests::shelf_of(
            vec![crate::shelf::tests::work("mishnah/berakhot")],
            &crate::shelf::tests::scratch("girsa-links-outside"),
        );
        let repaired = repairs.apply(vec![edge]).remove(0);
        let link = link(&shelf, &mut FarEnds::default(), repaired, true);
        assert!(link.outside, "an absent work is marked outside");
        assert_eq!(link.class, "other");
        assert_eq!(link.work, "nowhere/sefer");
    }

    #[test]
    fn links_group_by_class_then_sefer_with_counts() {
        // D2, E3. The drilldown: classes in the deliberate order with their
        // counts, and inside each class the sefarim that speak with theirs.
        let mut rashi = classed(
            "bavli/rashi-on-berakhot",
            &["Talmud", "Bavli", "Rishonim on Talmud"],
        );
        rashi.commentary_on = vec![girsa_corpus::work::BaseText {
            slug: "mishnah/berakhot".into(),
            mapping: girsa_corpus::work::Mapping::ManyToOne,
        }];
        let mut tosafot = classed(
            "bavli/tosafot-on-berakhot",
            &["Talmud", "Bavli", "Rishonim on Talmud"],
        );
        tosafot.commentary_on = vec![girsa_corpus::work::BaseText {
            slug: "mishnah/berakhot".into(),
            mapping: girsa_corpus::work::Mapping::ManyToOne,
        }];
        let shelf = crate::shelf::tests::shelf_of(
            vec![
                classed("mishnah/berakhot", &["Mishnah", "Seder Zeraim"]),
                rashi,
                tosafot,
                classed("onkelos", &["Tanakh", "Targum"]),
                classed(
                    "shulchan-arukh/orach-chayim",
                    &["Halakhah", "Shulchan Arukh"],
                ),
            ],
            &crate::shelf::tests::scratch("girsa-links-by-class"),
        );
        let repairs = Repairs::nowhere();
        let here = id("mishnah/berakhot", 1);
        let one = |to: &str, kind: EdgeType| {
            let edge = Edge {
                from: Anchor::point(here.clone()),
                to: Anchor::point(id(to, 1)),
                edge_type: kind,
                method: Method::SefariaSeed,
                direction: girsa_link::Direction::NotRecorded,
                source_label: "commentary".into(),
            };
            let repaired = repairs.apply(vec![edge]).remove(0);
            link(&shelf, &mut FarEnds::default(), repaired, true)
        };
        let links = vec![
            one("bavli/rashi-on-berakhot", EdgeType::CommentsOn),
            one("bavli/tosafot-on-berakhot", EdgeType::CommentsOn),
            one("bavli/rashi-on-berakhot", EdgeType::Quotes),
            one("onkelos", EdgeType::Translates),
            one("shulchan-arukh/orach-chayim", EdgeType::References),
        ];
        let grouped = by_class(&links);
        assert_eq!(
            grouped
                .iter()
                .map(|group| (group.class, group.links))
                .collect::<Vec<_>>(),
            [("mefarshim", 3), ("targum", 1), ("halacha", 1)]
        );
        assert_eq!(
            grouped[0]
                .sefarim
                .iter()
                .map(|sefer| (sefer.work.as_str(), sefer.links))
                .collect::<Vec<_>>(),
            [
                ("bavli/rashi-on-berakhot", 2),
                ("bavli/tosafot-on-berakhot", 1)
            ]
        );
        assert_eq!(grouped[1].sefarim[0].work, "onkelos");
        assert_eq!(grouped[1].sefarim[0].title, "onkelos");
        // Nothing in, nothing out — not one empty class.
        assert!(by_class(&[]).is_empty());
    }

    #[test]
    fn a_pin_on_words_a_correction_shifted_lands_on_them_and_says_when_they_are_gone() {
        let at = id("bavli/berakhot", 3);
        let standing = Standing::derived(&at, |one| *one == at, |_| Vec::new());
        let edge = Edge {
            from: Anchor::point(at.clone()),
            to: Anchor::point(id("rambam/berakhot", 5)),
            edge_type: EdgeType::CommentsOn,
            method: Method::ByHand,
            direction: girsa_link::Direction::Declared,
            source_label: String::new(),
        };
        let mut link = Link {
            repaired: Repaired {
                edge,
                shipped: None,
                confirmed: false,
                rejected: false,
                mine: true,
                changed: vec!["drawn"],
                pinned: Some(girsa_corpus::span::Anchored::new(at.clone(), 1..3, "כא")),
                who: None,
                when: None,
            },
            outgoing: true,
            other: Anchor::point(id("rambam/berakhot", 5)),
            work: "rambam/berakhot".into(),
            he_title: "רמב\"ם".into(),
            en_title: "Rambam".into(),
            class: "other",
            outside: false,
            address: String::new(),
            span: None,
            gone: false,
            lost: false,
        };

        // A correction above the pinned words moves them; the pin is found by
        // the words it was made on, not by its old offsets.
        place(
            &mut link,
            &standing,
            "אבכא",
            "אבכא",
            &[],
            None,
            Pointing::Full,
        );
        assert_eq!(
            link.span,
            Some(2..4),
            "the pin lands on the words it was made on"
        );
        assert!(!link.lost, "the words are still in the line");

        // The words removed: the pin is not quietly moved to other letters.
        place(
            &mut link,
            &standing,
            "אבגד",
            "אבגד",
            &[],
            None,
            Pointing::Full,
        );
        assert_eq!(link.span, None, "the pin is not placed on other words");
        assert!(link.lost, "the panel is told the marked words are gone");
    }

    #[test]
    fn a_link_names_the_end_that_is_not_the_one_you_are_standing_on() {
        let repairs = Repairs::nowhere();
        let edge = Edge {
            from: Anchor::point(id("mishnah/berakhot", 1)),
            to: Anchor::point(id("rambam/berakhot", 5)),
            edge_type: EdgeType::CommentsOn,
            method: Method::SefariaSeed,
            direction: girsa_link::Direction::NotRecorded,
            source_label: "commentary".into(),
        };
        let shelf = crate::shelf::tests::shelf_of(
            vec![
                crate::shelf::tests::work("mishnah/berakhot"),
                crate::shelf::tests::work("rambam/berakhot"),
            ],
            &crate::shelf::tests::scratch("girsa-links-test"),
        );

        let repaired = repairs.apply(vec![edge.clone()]).remove(0);
        let outgoing = link(&shelf, &mut FarEnds::default(), repaired.clone(), true);
        assert_eq!(outgoing.work, "rambam/berakhot");
        // **Printed, not spelled.** This asserted `"1:5"` — the id's own
        // spelling of where it is, which `sending::printed_address` exists to
        // keep away from a reader, and which put `טור yoreh_deah:1:1` and
        // `טורי זהב על שולחן ערוך אבן העזר 156:2` on every row of a Hebrew
        // panel. A work whose schema names no level, as this fixture's does
        // not, still gets its numbers said in Hebrew letters, because that is
        // what every other surface in the application says.
        assert_eq!(outgoing.address, "א' ה'");

        let incoming = link(&shelf, &mut FarEnds::default(), repaired, false);
        assert_eq!(incoming.work, "mishnah/berakhot");
        assert_eq!(incoming.address, "א' א'");
    }

    #[test]
    fn a_link_inside_one_work_is_seen_from_both_of_its_ends() {
        // An edge whose two ends are in one work is written into that work's
        // outgoing shard and deliberately not into the inbound cache — the
        // shard already holds it. The panel read the shard for edges *from*
        // this line and the cache for edges *to* it, so standing on the far
        // end of an internal link showed nothing at all.
        let root =
            std::env::temp_dir().join(format!("girsa-links-internal-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("works")).expect("scratch");
        let work = crate::shelf::tests::work("mishnah/berakhot");
        std::fs::write(
            root.join("works/index.jsonl"),
            format!("{}\n", serde_json::to_string(&work).expect("a work")),
        )
        .expect("the work index");
        let shelf = Shelf::open(&root, &root.join("personal")).expect("the shelf opens");

        let before = id("mishnah/berakhot", 3);
        let after = id("mishnah/berakhot", 4);
        let edge = Edge {
            from: Anchor::point(before.clone()),
            to: Anchor::point(after.clone()),
            edge_type: EdgeType::CommentsOn,
            method: Method::SefariaSeed,
            direction: girsa_link::Direction::NotRecorded,
            source_label: "commentary".into(),
        };
        let mut writer = girsa_link::store::Writer::default();
        writer.push(&edge);
        writer.flush(&root).expect("writes the shard");

        let found = touching(&shelf, shelf.repairs(), &Standing::just(after.clone()));
        let rows: Vec<&Link> = found
            .links
            .iter()
            .filter(|row| row.repaired.edge == edge)
            .collect();
        assert_eq!(rows.len(), 1, "the link is on the line once");
        assert!(!rows[0].outgoing, "it points at this line, not from it");
        assert_eq!(rows[0].other.from, before, "and names the other end");

        let from_the_start = touching(&shelf, shelf.repairs(), &Standing::just(before));
        let rows: Vec<&Link> = from_the_start
            .links
            .iter()
            .filter(|row| row.repaired.edge == edge)
            .collect();
        assert_eq!(
            rows.len(),
            1,
            "it is still on the line once from the near end"
        );
        assert!(rows[0].outgoing);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_window_of_links_does_not_cost_lines_times_shard() {
        // A window of k lines asks the links of every line at once, reading the
        // shard once. The first version read the shard once and then, for each
        // line, tested every admitted edge against that line: k × m anchor
        // tests, which is quadratic in the window when m grows with k. A window
        // of a commentary on a large shard felt it. The edges are now placed on
        // their lines once by ordinal.
        //
        // Four times the lines is about 4× when each edge is placed once and
        // about 16× when every line walks every edge. The allowance is 8×.
        const ALLOWED: f64 = 8.0;
        const LINES: u32 = 600;
        const PER_LINE: u32 = 4;
        let root =
            std::env::temp_dir().join(format!("girsa-links-window-cost-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("works")).expect("scratch");
        let work = crate::shelf::tests::work("mishnah/berakhot");
        std::fs::write(
            root.join("works/index.jsonl"),
            format!("{}\n", serde_json::to_string(&work).expect("a work")),
        )
        .expect("the work index");
        let shelf = Shelf::open(&root, &root.join("personal")).expect("the shelf opens");
        let mut writer = girsa_link::store::Writer::default();
        for n in 1..=LINES {
            for k in 0..PER_LINE {
                writer.push(&Edge {
                    from: Anchor::point(id("mishnah/berakhot", n)),
                    to: Anchor::point(id("commentary/other", LINES * PER_LINE + n * PER_LINE + k)),
                    edge_type: EdgeType::CommentsOn,
                    method: Method::SefariaSeed,
                    direction: girsa_link::Direction::NotRecorded,
                    source_label: "commentary".into(),
                });
            }
        }
        writer.flush(&root).expect("writes the shard");
        let window = |k: u32| -> Vec<Standing> {
            (1..=k)
                .map(|n| Standing::just(id("mishnah/berakhot", n)))
                .collect()
        };
        let small = window(150);
        let large = window(LINES);
        let timed = |ats: &[Standing]| {
            let began = std::time::Instant::now();
            let found = touching_each(&shelf, shelf.repairs(), ats);
            let took = began.elapsed();
            assert_eq!(found.len(), ats.len());
            assert!(
                found.iter().all(|one| one.links.len() == PER_LINE as usize),
                "every line of the window has its own links"
            );
            took
        };
        let mut best_small: Option<std::time::Duration> = None;
        let mut best_large: Option<std::time::Duration> = None;
        for _ in 0..5 {
            let one = timed(&small);
            let four = timed(&large);
            if best_small.is_none_or(|had| one < had) {
                best_small = Some(one);
            }
            if best_large.is_none_or(|had| four < had) {
                best_large = Some(four);
            }
        }
        let small = best_small.expect("five runs happened");
        let large = best_large.expect("five runs happened");
        let ratio = large.as_secs_f64() / small.as_secs_f64().max(f64::MIN_POSITIVE);
        println!(
            "links over 600 lines ({PER_LINE} edges each): 150 lines took {small:?}, 600 took {large:?} — {ratio:.1}×"
        );
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            ratio < ALLOWED,
            "four times the window cost {ratio:.1}× the links ({small:?} → {large:?}); \
             placing each edge once is about 4× and walking every edge per line is about 16×"
        );
    }

    #[test]
    fn a_window_of_lines_sees_a_same_work_link_from_both_ends() {
        // The window path built each line's links from the shard's outgoing
        // end alone, so the same-work link the single-line panel was taught to
        // see from its far end was missing from every line of a window.
        let root = std::env::temp_dir().join("girsa-links-window-internal");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("works")).expect("scratch");
        let work = crate::shelf::tests::work("mishnah/berakhot");
        std::fs::write(
            root.join("works/index.jsonl"),
            format!("{}\n", serde_json::to_string(&work).expect("a work")),
        )
        .expect("the work index");
        let shelf = Shelf::open(&root, &root.join("personal")).expect("the shelf opens");

        let before = id("mishnah/berakhot", 3);
        let after = id("mishnah/berakhot", 4);
        let edge = Edge {
            from: Anchor::point(before.clone()),
            to: Anchor::point(after.clone()),
            edge_type: EdgeType::CommentsOn,
            method: Method::SefariaSeed,
            direction: girsa_link::Direction::NotRecorded,
            source_label: "commentary".into(),
        };
        let mut writer = girsa_link::store::Writer::default();
        writer.push(&edge);
        writer.flush(&root).expect("writes the shard");

        let ats = [
            Standing::just(before.clone()),
            Standing::just(after.clone()),
        ];
        let found = touching_each(&shelf, shelf.repairs(), &ats);
        assert_eq!(found.len(), 2);
        let from_before: Vec<&Link> = found[0]
            .links
            .iter()
            .filter(|row| row.repaired.edge == edge)
            .collect();
        assert_eq!(from_before.len(), 1, "the near end still has it");
        assert!(from_before[0].outgoing);
        let from_after: Vec<&Link> = found[1]
            .links
            .iter()
            .filter(|row| row.repaired.edge == edge)
            .collect();
        assert_eq!(from_after.len(), 1, "and the far end has it too");
        assert!(!from_after[0].outgoing);

        let _ = std::fs::remove_dir_all(&root);
    }
}
