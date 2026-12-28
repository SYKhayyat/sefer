//! What day it is, and what is being learned on it.
//!
//! Moved out of `lib.rs` whole (#68): the banner that introduced it there is this
//! file's title, and the text under it is unchanged. Nothing here decides
//! anything — see the note at the top of `lib.rs` for why that rule is not
//! negotiable.

use crate::{Shared, State};

service! {
    luach_service, "luach", "luach",
    call: luach,
    required { year: i32, month: u32, day: u32, hour: u8 }
    optional { }
    order { year, month, day, hour }
}

/// What day it is, and what is being learned on it (`girsa_app::luach`).
///
/// **The window says which day**, and that is the whole of why this takes three
/// numbers instead of reading a clock. `std::time` knows the number of seconds
/// since 1970 and nothing at all about the reader's timezone; a Rust-side
/// `today` would be UTC, which is the previous evening in New York and three in
/// the morning in Yerushalayim. The webview has the machine's own calendar, so
/// it is asked.
///
/// Each limud is marked for whether its sefer is actually on this shelf, so the
/// window can offer the daf without promising a sefer nobody imported.
pub(crate) fn luach(
    shared: tauri::State<'_, Shared>,
    year: i32,
    month: u32,
    day: u32,
    hour: u8,
) -> Result<girsa_app::luach::Luach, String> {
    let state = shared.lock().map_err(|_| State::poisoned())?;
    // The hour comes from the same clock the date does, and the turnover is a
    // setting rather than a calculation — `girsa_app::luach::at` argues why.
    let mut luach = girsa_app::luach::at(
        girsa_app::luach::Civil { year, month, day },
        hour,
        state.session.day_turns_at,
    );
    if let Ok(shelf) = state.shelf() {
        for limud in luach.today.iter_mut().chain(luach.tomorrow.iter_mut()) {
            limud.here = shelf.work(&limud.slug).is_some();
        }
        // H4: the parasha card opens the Chumash at its first verse. The slug
        // the corpus uses is `genesis`, and a shelf that spells the Chumash
        // differently is found by its title — the same way a sefer is found
        // everywhere else. When the Chumash is not here, `here` stays false and
        // the window offers nothing rather than opening a page nobody has.
        if let Some(weekly) = luach.weekly.as_mut() {
            for part in weekly.parts.iter_mut() {
                if let Some(slug) = chumash_on(&shelf, &part.sefer_slug) {
                    part.here = true;
                    part.reference = format!("girsa:{slug}/{}:{}", part.chapter, part.verse);
                }
            }
        }
    }
    Ok(luach)
}

/// The Chumash's slug on this shelf: `genesis` when it is there, or the work
/// whose Hebrew or English name is the sefer the parasha is in.
fn chumash_on(shelf: &girsa_app::shelf::Shelf, slug: &str) -> Option<String> {
    if shelf.work(slug).is_some() {
        return Some(slug.to_string());
    }
    let sefer = girsa_app::parasha::Sefer::named(slug)?;
    shelf
        .works()
        .iter()
        .find(|work| {
            work.he_title == sefer.said() || work.en_title.eq_ignore_ascii_case(sefer.en())
        })
        .map(|work| work.slug.clone())
}

service! {
    convert_date_service, "convert_date", "luach",
    bare: convert_date,
    required { mode: String, year: i32, month: u32, day: u32 }
    optional { }
    order { mode, year, month, day }
}

/// Convert a date between the civil and Hebrew calendars (H3).
///
/// `mode` is `"civil"` or `"hebrew"`; anything else is refused by name. An
/// impossible date — 30 February, Adar II in a common year — is refused rather
/// than nudged to the nearest day that exists.
pub(crate) fn convert_date(
    mode: String,
    year: i32,
    month: u32,
    day: u32,
) -> Result<girsa_app::dates::DateAnswer, String> {
    let answer = match mode.as_str() {
        "civil" => girsa_app::dates::from_civil(girsa_app::luach::Civil { year, month, day }),
        "hebrew" => girsa_app::dates::from_hebrew(girsa_app::luach::Hebrew { year, month, day }),
        other => {
            return Err(girsa_app::trouble::refuse(
                girsa_app::trouble::Code::NoSuch,
                format!("no such date kind: {other}"),
            ))
        }
    };
    answer.map_err(|e| girsa_app::trouble::refuse(girsa_app::trouble::Code::NoSuch, e))
}

service! {
    life_event_service, "life_event", "luach",
    bare: life_event,
    required {
        kind: String, mode: String, year: i32, month: u32, day: u32,
        today_year: i32, today_month: u32, today_day: u32
    }
    optional { }
    order { kind, mode, year, month, day, today_year, today_month, today_day }
}

/// A lifecycle date from the Hebrew calendar (H3): a yahrzeit, a bar or bat
/// mitzvah, and the days a mourner counts from the day of passing.
///
/// `mode` is `"civil"` or `"hebrew"`, as `convert_date` takes it; the today
/// numbers are the window's own date, for the same reason the luach takes a
/// date rather than reading a clock. An impossible date is refused rather than
/// nudged, and an unknown kind by name.
#[allow(clippy::too_many_arguments)]
pub(crate) fn life_event(
    kind: String,
    mode: String,
    year: i32,
    month: u32,
    day: u32,
    today_year: i32,
    today_month: u32,
    today_day: u32,
) -> Result<girsa_app::dates::LifeAnswer, String> {
    let date = match mode.as_str() {
        "civil" => girsa_app::dates::from_civil(girsa_app::luach::Civil { year, month, day }),
        "hebrew" => girsa_app::dates::from_hebrew(girsa_app::luach::Hebrew { year, month, day }),
        other => {
            return Err(girsa_app::trouble::refuse(
                girsa_app::trouble::Code::NoSuch,
                format!("no such date kind: {other}"),
            ))
        }
    }
    .map_err(|e| girsa_app::trouble::refuse(girsa_app::trouble::Code::NoSuch, e))?;
    girsa_app::dates::life_of(
        &kind,
        &date,
        girsa_app::luach::Civil {
            year: today_year,
            month: today_month,
            day: today_day,
        },
    )
    .map_err(|e| girsa_app::trouble::refuse(girsa_app::trouble::Code::NoSuch, e))
}

service! {
    set_shemos_service, "set_shemos", "luach",
    call: set_shemos,
    required { shemos: String }
    optional { }
    order { shemos }
}

/// How the shemos are written (`girsa_app::shemos`).
///
/// > *"i would like if you could add a feature that every יהוה or אל or אלהים
/// > or anything like that could optionally not be written as a shem hashem."*
///
/// A page with a shem on it may not be thrown away, and neither may a printout
/// of one. Every sefer solves it by changing a letter, and so does this — on
/// the page, in the search results, in a quote and in an export, which is three
/// surfaces more than Otzaria's own setting covers.
pub(crate) fn set_shemos(shared: tauri::State<'_, Shared>, shemos: String) -> Result<(), String> {
    let Some(shemos) = girsa_app::shemos::Shemos::named(&shemos) else {
        // Refused by name rather than defaulted, for the reason `set_pointing`
        // gives: a window sending a spelling this project does not write has a
        // wiring bug, and quietly drawing the shemos as they stand is how it
        // would never be found.
        return Err(girsa_app::trouble::refuse(
            girsa_app::trouble::Code::NoSuch,
            format!("no such setting for the shemos: {shemos}"),
        ));
    };
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    state.session.shemos = shemos;
    state.try_save()?;
    Ok(())
}

service! {
    set_day_turns_at_service, "set_day_turns_at", "luach",
    call: set_day_turns_at,
    required { hour: u8 }
    optional { }
    order { hour }
}

/// The hour the daf turns over, where the reader is standing.
///
/// Refused outside 0–23 rather than clamped, for the reason `set_shemos` gives:
/// a window sending 25 has a wiring bug, and a silently clamped 23 is how it
/// would never be found.
pub(crate) fn set_day_turns_at(shared: tauri::State<'_, Shared>, hour: u8) -> Result<(), String> {
    if hour > 23 {
        return Err(girsa_app::trouble::refuse(
            girsa_app::trouble::Code::NoSuch,
            format!("an hour is 0 to 23, not {hour}"),
        ));
    }
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    state.session.day_turns_at = hour;
    state.try_save()?;
    Ok(())
}
