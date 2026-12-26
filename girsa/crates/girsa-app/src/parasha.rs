//! Parashat hashavua: the weekly sidra and where its first verse is printed (H4).
//!
//! # A schedule, not a table of dates
//!
//! The parashiyot are read in order on every Shabbat the year has to give them,
//! and the year decides how many of the seven allowed pairs are joined to make
//! the cycle end on Haazinu. Nothing here asks where the reader is standing:
//! the schedule is the **diaspora** order (Simchat Torah on 23 Tishrei), which
//! is what most of the corpus's readers keep and what a local application can
//! know without a question. Where a year differs in Israel the difference is a
//! single day of Yom Tov and a handful of combinations; the window may say which
//! order it follows, and taking a location is not on the table (spec.md §14).
//!
//! # The rules, all three of them
//!
//! 1. A Shabbat that falls on Yom Tov or Chol Hamoed has a festival reading and
//!    no weekly sidra: Tishrei 1–2 and 10, Sukkot 15–23, Pesach 15–22, and
//!    Shavuot 6–7 (the second day is kept in the diaspora).
//! 2. The four Vayikra pairs — Vayakhel–Pekudei, Tazria–Metzora,
//!    Achrei Mot–Kedoshim, Behar–Bechukotai — are read together in a common
//!    year and apart in a leap year, which is the whole reason a leap year has
//!    room for them.
//! 3. Nitzavim–Vayeilech are read together when Rosh Hashanah of the coming
//!    year falls on Thursday or Shabbat (so that only one Shabbat lies between
//!    Rosh Hashanah and Yom Kippur), and Chukat–Balak together when the second
//!    day of Shavuot falls on Shabbat. Matot–Masei takes the remaining place
//!    whenever the count still needs one pair joined.
//!
//! The count is checked, not assumed: a year whose candidates and combinations
//! do not agree is answered with no sidra rather than with the wrong one.

use serde::Serialize;

use crate::luach::{
    civil_from_fixed, day_of_week, fixed_from_hebrew, hebrew_from_fixed, is_leap_year,
    weekday_name, Civil, Hebrew, Rd,
};

/// One of the five seforim of the Chumash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sefer {
    Bereshit,
    Shemot,
    Vayikra,
    Bamidbar,
    Devarim,
}

impl Sefer {
    /// The Hebrew name — also the name of the work on a Sefaria shelf.
    #[must_use]
    pub const fn said(self) -> &'static str {
        match self {
            Self::Bereshit => "בראשית",
            Self::Shemot => "שמות",
            Self::Vayikra => "ויקרא",
            Self::Bamidbar => "במדבר",
            Self::Devarim => "דברים",
        }
    }

    /// The English name.
    #[must_use]
    pub const fn en(self) -> &'static str {
        match self {
            Self::Bereshit => "Genesis",
            Self::Shemot => "Exodus",
            Self::Vayikra => "Leviticus",
            Self::Bamidbar => "Numbers",
            Self::Devarim => "Deuteronomy",
        }
    }

    /// The slug the corpus uses for this Chumash.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Bereshit => "genesis",
            Self::Shemot => "exodus",
            Self::Vayikra => "leviticus",
            Self::Bamidbar => "numbers",
            Self::Devarim => "deuteronomy",
        }
    }

    /// The sefer a slug names, if it is one of these five.
    #[must_use]
    pub fn named(slug: &str) -> Option<Self> {
        match slug {
            "genesis" => Some(Self::Bereshit),
            "exodus" => Some(Self::Shemot),
            "leviticus" => Some(Self::Vayikra),
            "numbers" => Some(Self::Bamidbar),
            "deuteronomy" => Some(Self::Devarim),
            _ => None,
        }
    }
}

/// One parasha: its name and where it begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parasha {
    /// The Hebrew name as a card names it.
    pub said: &'static str,
    /// The English name.
    pub en: &'static str,
    pub sefer: Sefer,
    /// The first verse: perek and pasuk.
    pub chapter: u32,
    pub verse: u32,
}

const fn p(
    said: &'static str,
    en: &'static str,
    sefer: Sefer,
    chapter: u32,
    verse: u32,
) -> Parasha {
    Parasha {
        said,
        en,
        sefer,
        chapter,
        verse,
    }
}

/// The fifty-four parashiyot in the order they are read, Bereshit through
/// Vezot Haberakhah.
///
/// The first verse of each is the verse the oleh is called up for, numbered as
/// the Hebrew Tanakh numbers it (Sefaria's `Genesis 32:4`, not the King James's
/// `32:3`). The last is read on Simchat Torah, not on an ordinary Shabbat, and
/// is here because a table of the sidrot that stopped at Haazinu would be a
/// table somebody had shortened on purpose.
pub const PARASHIYOT: &[Parasha] = &[
    p("בראשית", "Bereshit", Sefer::Bereshit, 1, 1),
    p("נח", "Noach", Sefer::Bereshit, 6, 9),
    p("לך לך", "Lech-Lecha", Sefer::Bereshit, 12, 1),
    p("וירא", "Vayera", Sefer::Bereshit, 18, 1),
    p("חיי שרה", "Chayei Sara", Sefer::Bereshit, 23, 1),
    p("תולדות", "Toldot", Sefer::Bereshit, 25, 19),
    p("ויצא", "Vayetzei", Sefer::Bereshit, 28, 10),
    p("וישלח", "Vayishlach", Sefer::Bereshit, 32, 4),
    p("וישב", "Vayeshev", Sefer::Bereshit, 37, 1),
    p("מקץ", "Miketz", Sefer::Bereshit, 41, 1),
    p("ויגש", "Vayigash", Sefer::Bereshit, 44, 18),
    p("ויחי", "Vayechi", Sefer::Bereshit, 47, 28),
    p("שמות", "Shemot", Sefer::Shemot, 1, 1),
    p("וארא", "Vaera", Sefer::Shemot, 6, 2),
    p("בא", "Bo", Sefer::Shemot, 10, 1),
    p("בשלח", "Beshalach", Sefer::Shemot, 13, 17),
    p("יתרו", "Yitro", Sefer::Shemot, 18, 1),
    p("משפטים", "Mishpatim", Sefer::Shemot, 21, 1),
    p("תרומה", "Terumah", Sefer::Shemot, 25, 1),
    p("תצוה", "Tetzaveh", Sefer::Shemot, 27, 20),
    p("כי תשא", "Ki Tisa", Sefer::Shemot, 30, 11),
    p("ויקהל", "Vayakhel", Sefer::Shemot, 35, 1),
    p("פקודי", "Pekudei", Sefer::Shemot, 38, 21),
    p("ויקרא", "Vayikra", Sefer::Vayikra, 1, 1),
    p("צו", "Tzav", Sefer::Vayikra, 6, 2),
    p("שמיני", "Shemini", Sefer::Vayikra, 9, 1),
    p("תזריע", "Tazria", Sefer::Vayikra, 12, 1),
    p("מצורע", "Metzora", Sefer::Vayikra, 14, 1),
    p("אחרי מות", "Achrei Mot", Sefer::Vayikra, 16, 1),
    p("קדושים", "Kedoshim", Sefer::Vayikra, 19, 1),
    p("אמור", "Emor", Sefer::Vayikra, 21, 1),
    p("בהר", "Behar", Sefer::Vayikra, 25, 1),
    p("בחקתי", "Bechukotai", Sefer::Vayikra, 26, 3),
    p("במדבר", "Bamidbar", Sefer::Bamidbar, 1, 1),
    p("נשא", "Nasso", Sefer::Bamidbar, 4, 21),
    p("בהעלתך", "Beha'alotcha", Sefer::Bamidbar, 8, 1),
    p("שלח", "Sh'lach", Sefer::Bamidbar, 13, 1),
    p("קרח", "Korach", Sefer::Bamidbar, 16, 1),
    p("חקת", "Chukat", Sefer::Bamidbar, 19, 1),
    p("בלק", "Balak", Sefer::Bamidbar, 22, 2),
    p("פינחס", "Pinchas", Sefer::Bamidbar, 25, 10),
    p("מטות", "Matot", Sefer::Bamidbar, 30, 2),
    p("מסעי", "Masei", Sefer::Bamidbar, 33, 1),
    p("דברים", "Devarim", Sefer::Devarim, 1, 1),
    p("ואתחנן", "Vaetchanan", Sefer::Devarim, 3, 23),
    p("עקב", "Eikev", Sefer::Devarim, 7, 12),
    p("ראה", "Re'eh", Sefer::Devarim, 11, 26),
    p("שופטים", "Shoftim", Sefer::Devarim, 16, 18),
    p("כי תצא", "Ki Teitzei", Sefer::Devarim, 21, 10),
    p("כי תבוא", "Ki Tavo", Sefer::Devarim, 26, 1),
    p("נצבים", "Nitzavim", Sefer::Devarim, 29, 9),
    p("וילך", "Vayeilech", Sefer::Devarim, 31, 1),
    p("האזינו", "Ha'Azinu", Sefer::Devarim, 32, 1),
    p("וזאת הברכה", "Vezot Haberakhah", Sefer::Devarim, 33, 1),
];

/// How many sidrot are read on ordinary Shabbatot: Bereshit through Haazinu.
/// Vezot Haberakhah is read on Simchat Torah and is not one of them.
const THROUGH_HAAZINU: usize = 53;

/// The first index of each pair that may be joined.
const VAYAKHEL_PEKUDEI: usize = 21;
const TAZRIA_METZORA: usize = 26;
const ACHREI_KEDOSHIM: usize = 28;
const BEHAR_BECHUKOTAI: usize = 31;
const CHUKAT_BALAK: usize = 38;
const MATOT_MASEI: usize = 41;
const NITZAVIM_VAYEILECH: usize = 50;

/// One part of a week's reading, with where it opens on a shelf.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WeeklyPart {
    pub said: String,
    pub en: String,
    /// The Chumash: `בראשית`, and the slug the corpus names it by.
    pub sefer: String,
    pub sefer_en: String,
    pub sefer_slug: String,
    pub chapter: u32,
    pub verse: u32,
    /// `girsa:genesis/1:1`. Set by the shell, which knows the shelf.
    pub reference: String,
    /// Whether the Chumash is on this shelf. Set by the shell like
    /// [`crate::luach::Limud::here`].
    pub here: bool,
}

/// The coming Shabbat and what is read on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Weekly {
    /// The Shabbat's civil date.
    pub civil: Civil,
    /// The Shabbat's Hebrew date, said — `כ״ז אב תשפ״ו`.
    pub hebrew: String,
    /// `שבת קודש`.
    pub weekday: String,
    /// One part, or two when the sidrot are joined.
    pub parts: Vec<WeeklyPart>,
}

fn part(parasha: &Parasha) -> WeeklyPart {
    WeeklyPart {
        said: parasha.said.to_string(),
        en: parasha.en.to_string(),
        sefer: parasha.sefer.said().to_string(),
        sefer_en: parasha.sefer.en().to_string(),
        sefer_slug: parasha.sefer.slug().to_string(),
        chapter: parasha.chapter,
        verse: parasha.verse,
        reference: format!(
            "girsa:{}/{}:{}",
            parasha.sefer.slug(),
            parasha.chapter,
            parasha.verse
        ),
        here: false,
    }
}

/// Whether a Shabbat carries a festival reading instead of the weekly sidra.
fn is_festival(rd: Rd) -> bool {
    let h = hebrew_from_fixed(rd);
    match h.month {
        7 => matches!(h.day, 1 | 2 | 10) || (15..=23).contains(&h.day),
        1 => (15..=22).contains(&h.day),
        3 => h.day == 6 || h.day == 7,
        _ => false,
    }
}

/// The Shabbatot of a year's cycle that carry a weekly sidra.
///
/// The cycle starts on the first Shabbat after Simchat Torah (23 Tishrei) and
/// ends before the next Simchat Torah; the festival Shabbatot in between are
/// left out.
fn candidates(year: i32) -> Vec<Rd> {
    let simchat = fixed_from_hebrew(Hebrew {
        year,
        month: 7,
        day: 23,
    });
    let mut rd = simchat + 1;
    while day_of_week(rd) != 6 {
        rd += 1;
    }
    let end = fixed_from_hebrew(Hebrew {
        year: year + 1,
        month: 7,
        day: 23,
    });
    let mut out = Vec::new();
    while rd < end {
        if !is_festival(rd) {
            out.push(rd);
        }
        rd += 7;
    }
    out
}

/// Which pairs a year joins, or `None` when the count does not agree.
fn joined(year: i32, shabbatot: usize) -> Option<Vec<bool>> {
    if shabbatot > THROUGH_HAAZINU {
        return None;
    }
    let needed = THROUGH_HAAZINU - shabbatot;
    let mut joined = vec![false; PARASHIYOT.len()];
    if !is_leap_year(year) {
        for at in [
            VAYAKHEL_PEKUDEI,
            TAZRIA_METZORA,
            ACHREI_KEDOSHIM,
            BEHAR_BECHUKOTAI,
        ] {
            joined[at] = true;
        }
    }
    // The second day of Shavuot, which is a festival in the diaspora.
    let shavuot = fixed_from_hebrew(Hebrew {
        year,
        month: 3,
        day: 7,
    });
    if day_of_week(shavuot) == 6 {
        joined[CHUKAT_BALAK] = true;
    }
    let rosh_hashanah = fixed_from_hebrew(Hebrew {
        year: year + 1,
        month: 7,
        day: 1,
    });
    if matches!(day_of_week(rosh_hashanah), 4 | 6) {
        joined[NITZAVIM_VAYEILECH] = true;
    }
    let used = joined.iter().filter(|yes| **yes).count();
    if needed == used + 1 {
        joined[MATOT_MASEI] = true;
    } else if needed != used {
        return None;
    }
    Some(joined)
}

/// Every Shabbat of a Hebrew year's cycle with the parashiyot read on it.
fn schedule(year: i32) -> Option<Vec<(Rd, Vec<&'static Parasha>)>> {
    let shabbatot = candidates(year);
    let joined = joined(year, shabbatot.len())?;
    let mut out = Vec::with_capacity(shabbatot.len());
    let mut at = 0usize;
    for rd in shabbatot {
        if at >= THROUGH_HAAZINU {
            return None;
        }
        if joined[at] {
            let pair = PARASHIYOT.get(at..at + 2)?;
            out.push((rd, vec![&pair[0], &pair[1]]));
            at += 2;
        } else {
            out.push((rd, vec![PARASHIYOT.get(at)?]));
            at += 1;
        }
    }
    (at == THROUGH_HAAZINU).then_some(out)
}

/// What is read on this Shabbat, or `None` when it is a festival or the date
/// is not a Shabbat.
fn reading_on(rd: Rd) -> Option<Vec<&'static Parasha>> {
    if day_of_week(rd) != 6 {
        return None;
    }
    let year = hebrew_from_fixed(rd).year;
    for cycle in [year - 1, year] {
        if let Some(schedule) = schedule(cycle) {
            if let Some((_, parts)) = schedule.into_iter().find(|(day, _)| *day == rd) {
                return Some(parts);
            }
        }
    }
    None
}

/// The coming Shabbat's parasha — today's when today is Shabbat and carries a
/// weekly sidra, otherwise the next Shabbat that does.
///
/// A festival Shabbat is stepped over rather than named.
#[must_use]
pub fn coming(rd: Rd) -> Option<Weekly> {
    let mut shabbat = rd + Rd::from((6 - day_of_week(rd) + 7) % 7);
    for _ in 0..8 {
        if let Some(parts) = reading_on(shabbat) {
            let hebrew = hebrew_from_fixed(shabbat);
            return Some(Weekly {
                civil: civil_from_fixed(shabbat),
                hebrew: hebrew.said(),
                weekday: weekday_name(day_of_week(shabbat)).to_string(),
                parts: parts.into_iter().map(part).collect(),
            });
        }
        shabbat += 7;
    }
    None
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::luach::{fixed_from_civil, weekday_name};

    fn civil(year: i32, month: u32, day: u32) -> Rd {
        fixed_from_civil(Civil { year, month, day })
    }

    fn names(rd: Rd) -> Vec<String> {
        reading_on(rd)
            .unwrap_or_else(|| panic!("{} has a sidra", weekday_name(day_of_week(rd))))
            .into_iter()
            .map(|p| p.en.to_string())
            .collect()
    }

    #[test]
    fn the_table_is_the_whole_chumash_in_order() {
        assert_eq!(PARASHIYOT.len(), 54);
        assert_eq!(PARASHIYOT[0].en, "Bereshit");
        assert_eq!(PARASHIYOT[53].en, "Vezot Haberakhah");
        // Every parasha has a verse, and each sefer appears as its own sefer.
        for parasha in PARASHIYOT {
            assert!(parasha.chapter >= 1 && parasha.verse >= 1);
        }
        // The first verse of each is in the right Chumash and chapter order.
        let mut last = (0u8, 0u32, 0u32);
        for parasha in PARASHIYOT {
            let key = (parasha.sefer as u8, parasha.chapter, parasha.verse);
            assert!(key > last, "{} is out of order", parasha.en);
            last = key;
        }
    }

    #[test]
    fn every_year_in_two_centuries_has_a_schedule_that_lands_on_haazinu() {
        for year in 5700..5900 {
            let scheduled = schedule(year).unwrap_or_else(|| panic!("{year} has no schedule"));
            let total: usize = scheduled.iter().map(|(_, p)| p.len()).sum();
            assert_eq!(total, THROUGH_HAAZINU, "{year}");
            let (last, parts) = scheduled.last().expect("a last Shabbat");
            assert_eq!(parts[0].en, "Ha'Azinu", "{year}");
            assert_eq!(hebrew_from_fixed(*last).year, year + 1);
        }
    }

    #[test]
    fn the_sidra_starts_right_after_simchat_torah_and_bereshit_is_the_first() {
        // 5785: Simchat Torah was 23 Tishrei (24 October 2024, a Thursday), so
        // the first Shabbat of the cycle was 26 October 2024.
        assert_eq!(names(civil(2024, 10, 26)), ["Bereshit"]);
        assert_eq!(names(civil(2024, 11, 2)), ["Noach"]);
        // 5784 was a leap year and began later: 14 October 2023.
        assert_eq!(names(civil(2023, 10, 14)), ["Bereshit"]);
    }

    #[test]
    fn the_pairs_are_joined_where_the_year_type_needs_them() {
        // 5785 is a common year: the four Vayikra pairs are read together and
        // Nitzavim–Vayeilech are not (Rosh Hashanah 5786 is a Tuesday).
        assert_eq!(names(civil(2025, 3, 22)), ["Vayakhel", "Pekudei"]);
        assert_eq!(names(civil(2025, 4, 26)), ["Tazria", "Metzora"]);
        assert_eq!(names(civil(2025, 5, 3)), ["Achrei Mot", "Kedoshim"]);
        assert_eq!(names(civil(2025, 5, 17)), ["Behar", "Bechukotai"]);
        assert_eq!(names(civil(2025, 9, 20)), ["Nitzavim"]);
        assert_eq!(names(civil(2025, 9, 27)), ["Vayeilech"]);
        // 5784 is a leap year: those pairs are separate, and Matot–Masei and
        // Nitzavim–Vayeilech are the pairs that are joined.
        assert_eq!(names(civil(2024, 4, 13)), ["Tazria"]);
        assert_eq!(names(civil(2024, 9, 28)), ["Nitzavim", "Vayeilech"]);
        assert_eq!(names(civil(2024, 10, 5)), ["Ha'Azinu"]);
        // 5783 (common, Rosh Hashanah 5784 on Shabbat, second day of Shavuot
        // on Shabbat) joins all seven possible pairs, Chukat–Balak among them.
        assert_eq!(names(civil(2023, 7, 1)), ["Chukat", "Balak"]);
        assert_eq!(names(civil(2023, 9, 9)), ["Nitzavim", "Vayeilech"]);
    }

    #[test]
    fn a_festival_shabbat_has_no_weekly_sidra_and_the_card_steps_over_it() {
        // 5785: 19 April 2025 was the seventh day of Pesach, a Shabbat.
        assert!(reading_on(civil(2025, 4, 19)).is_none());
        // 5783: 27 May 2023 was the second day of Shavuot.
        assert!(reading_on(civil(2023, 5, 27)).is_none());
        // The card asks for the next Shabbat that has one. From the Pesach
        // Shabbat that is a week later, and from a weekday it is the coming
        // Shabbat.
        assert_eq!(
            coming(civil(2025, 4, 19)).expect("a week").parts[0].en,
            "Tazria"
        );
        assert_eq!(
            coming(civil(2025, 4, 20)).expect("next Shabbat").civil,
            Civil {
                year: 2025,
                month: 4,
                day: 26
            }
        );
    }

    #[test]
    fn the_card_names_the_first_verse_and_the_days_sentence() {
        let week = coming(civil(2024, 10, 20)).expect("a parasha");
        assert_eq!(week.civil.year, 2024);
        assert_eq!(week.civil.month, 10);
        assert_eq!(week.civil.day, 26);
        assert_eq!(week.weekday, "שבת קודש");
        assert!(week.hebrew.contains("תשרי"), "{}", week.hebrew);
        let part = &week.parts[0];
        assert_eq!(part.said, "בראשית");
        assert_eq!(part.reference, "girsa:genesis/1:1");
        assert!(!part.here);
    }
}
