//! The parallels lane and the compare desk (#47).
//!
//! Two adapters over `girsa_app::parallels`, which is where the relation lives:
//! the lane answers *what is claimed parallel to this place*, and the compare
//! desk puts two refs side by side only when the graph says they are parallel.
//! Nothing here reads the words of either place to decide that; the answer is
//! the relation and its provenance, as `girsa_app` resolved it.
//!
//! The refused comparison is returned as its own sentence, the same one
//! `Refused` gives the MCP tool, so the window and a program cannot say two
//! different things about why two places are not shown together.

use girsa_app::parallels::{self, Refused};
use girsa_app::trouble::{refuse, Code};
use girsa_app::view::{ComparedRow, ComparedSide, LinkRow, Parallels};
use girsa_corpus::segment::SegmentId;

use crate::{clipboard, hold, Copied, Shared, State};

/// The parallels offered on one place (#47).
///
/// The lane is the outgoing and incoming `parallel-to` claims touching the
/// place, after the reader's layer: a rejected claim is not offered. The rows
/// are the ordinary link rows, so the panel can show the provenance and the
/// machine-found mark exactly as it does for every other kind of link.
#[tauri::command(async)]
pub(crate) fn parallels(shared: tauri::State<'_, Shared>, at: String) -> Result<Parallels, String> {
    let at: SegmentId = at.parse().map_err(|e| format!("{e}"))?;
    hold(&shared, at.work())?;
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let (standing, language) = {
        let sefer = state.sefer(at.work())?;
        let nth = sefer
            .position_of(&at)
            .ok_or_else(|| refuse(Code::NoSuch, format!("{at} is not in this sefer")))?;
        let standing = sefer.standing(&sefer.segments[nth].id);
        (standing, state.session.language)
    };
    let shelf = state.shelf()?;
    let lane = parallels::at(&shelf, &standing);
    let rows: Vec<LinkRow> = lane
        .parallels
        .iter()
        .map(|link| {
            let preview = state
                .open
                .peek(&link.work)
                .and_then(|open| {
                    girsa_app::link_words::words_at(
                        open,
                        &link.other.from,
                        state.session.pointing,
                        state.session.shemos,
                    )
                })
                .map(|text| girsa_app::enough::first_words(&text));
            LinkRow::of(link, language, preview, link.class)
        })
        .collect();
    Ok(Parallels {
        parallels: rows,
        incoming_unknown: lane.incoming_unknown,
        incoming_damaged: lane.incoming_damaged,
    })
}

/// Two places side by side, or the refusal in its own words (#47).
///
/// The comparison is nothing but its pair of refs: each is followed to where
/// its words are today through the redirect table, so a re-segmentation of
/// either sefer is followed rather than showing whatever now stands at the old
/// address.
#[tauri::command(async)]
pub(crate) fn compare(
    shared: tauri::State<'_, Shared>,
    left: String,
    right: String,
) -> Result<ComparedRow, String> {
    let left: SegmentId = left.parse().map_err(|e| format!("{e}"))?;
    let right: SegmentId = right.parse().map_err(|e| format!("{e}"))?;
    hold(&shared, left.work())?;
    hold(&shared, right.work())?;
    let state = shared.lock().map_err(|_| State::poisoned())?;
    let shelf = state.shelf()?;
    let compared = girsa_app::parallels::compare(&shelf, &left, &right).map_err(refusal)?;
    let names = state.names(&shelf);
    let side = |side: &parallels::Side| {
        let named = names.of(&side.at);
        let said = named.said();
        ComparedSide {
            asked: side.asked.to_string(),
            at: side.at.to_string(),
            moved: side.moved(),
            work: side.at.work().to_string(),
            title: named.title,
            address: named.address,
            said,
            text: as_printed(&side.text, state.session.shemos, state.session.pointing),
        }
    };
    Ok(ComparedRow {
        left: side(&compared.left),
        right: side(&compared.right),
        method: compared.claim.edge.method.as_str(),
        confidence: compared.claim.confidence(),
        confirmed: compared.claim.confirmed,
        curated: compared.claim.is_curated(),
        mine: compared.claim.mine,
        label: compared.claim.edge.source_label.clone(),
    })
}

/// Copy a comparison as one Source Packet (#47).
///
/// The left place is quoted and the right one rides in `related`, the same
/// packet `Compared::packet` builds. The kept mefarshim and the quoted
/// sources travel too, as on every other packet the shell produces, so a
/// document receiving the pair opens the right companions beside it.
#[tauri::command(async)]
pub(crate) fn compare_copy(
    shared: tauri::State<'_, Shared>,
    left: String,
    right: String,
) -> Result<Copied, String> {
    let left: SegmentId = left.parse().map_err(|e| format!("{e}"))?;
    let right: SegmentId = right.parse().map_err(|e| format!("{e}"))?;
    hold(&shared, left.work())?;
    hold(&shared, right.work())?;
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let pointing = state.session.pointing;
    let shemos = state.session.shemos;
    let style = state.session.cite;
    let mut sent = {
        let shelf = state.shelf()?;
        let compared = girsa_app::parallels::compare(&shelf, &left, &right).map_err(refusal)?;
        compared
            .packet(&shelf, style, pointing, shemos)
            .map_err(refusal)?
    };
    crate::state::carry_quoted_sources(&mut state, &mut sent.packet, pointing, shemos);
    Ok(Copied {
        display: sent.display().to_string(),
        reference: sent.packet.reference.clone(),
        lines: sent.packet.text.lines().count(),
        put: clipboard::put(&sent),
    })
}

/// A side's words as a pane prints them: the reader's shemos and pointing,
/// markup off, and a line break as a space.
fn as_printed(
    stored: &str,
    shemos: girsa_app::shemos::Shemos,
    pointing: girsa_app::session::Pointing,
) -> String {
    let written = girsa_app::shemos::written(stored, shemos);
    girsa_app::display::Shown::of(&written, pointing).spaced().0
}

/// The refusal as the window should say it.
///
/// `Refused` is its own error type with a sentence per way a comparison is
/// not shown; `girsa_app` already decided which one applies. The shell repeats
/// none of the decision, and only names it so the window can say it in the
/// reader's language.
fn refusal(why: Refused) -> String {
    let code = match &why {
        Refused::NotOnShelf(_) => Code::NoSefer,
        Refused::WillNotOpen { .. } => Code::WillNotOpen,
        Refused::NoSuchPlace(_) => Code::NoSuch,
        Refused::Gone(_) => Code::PlaceGone,
        Refused::OnePlace(_) => Code::OnePlace,
        Refused::Unjoined | Refused::NotParallel { .. } => Code::NotParallel,
        Refused::Rejected => Code::ParallelRejected,
    };
    refuse(code, why)
}

#[cfg(test)]
mod tests {
    use super::as_printed;
    use girsa_app::session::Pointing;
    use girsa_app::shemos::Shemos;

    #[test]
    fn a_compared_side_is_printed_without_its_markup() {
        let printed = as_printed("<b>אָמַר</b><br>רבא", Shemos::AsWritten, Pointing::Plain);
        assert_eq!(printed, "אמר רבא");
    }
}
