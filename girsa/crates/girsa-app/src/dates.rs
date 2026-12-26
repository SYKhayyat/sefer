//! Converting between the Hebrew and civil calendars (H3).
//!
//! Both calendars already live in [`crate::luach`] for today's luach, and this
//! module is the same arithmetic asked a reader's question instead of the
//! clock's: a civil date answers with its Hebrew date, and a Hebrew date
//! answers with its civil date. No location and no clock are involved, and a
//! date that does not exist is refused rather than moved to one that does.

use serde::Serialize;

use crate::luach::{
    civil_from_fixed, day_of_week, fixed_from_civil, fixed_from_hebrew, hebrew_from_fixed,
    is_leap_year, last_day_of_month, last_month_of_year, weekday_name, Civil, Hebrew, Rd,
};

/// One date on both calendars, with the words for each (H3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DateAnswer {
    pub civil: Civil,
    pub hebrew: Hebrew,
    /// The Hebrew date written the way a luach writes it — `כ״ז אב תשפ״ו`.
    pub hebrew_said: String,
    /// The civil date as `YYYY-MM-DD`; the window may present it its own way.
    pub civil_said: String,
    /// The day of the week, said — `יום שלישי`.
    pub weekday: String,
}

fn answer(rd: i64) -> DateAnswer {
    let civil = civil_from_fixed(rd);
    let hebrew = hebrew_from_fixed(rd);
    DateAnswer {
        civil_said: format!("{:04}-{:02}-{:02}", civil.year, civil.month, civil.day),
        hebrew_said: hebrew.said(),
        weekday: weekday_name(day_of_week(rd)).to_string(),
        civil,
        hebrew,
    }
}

/// A civil date, answered on both calendars.
///
/// # Errors
///
/// When the date does not exist on the Gregorian calendar — February 30, or a
/// year outside 1–9999.
pub fn from_civil(date: Civil) -> Result<DateAnswer, String> {
    if !(1..=9999).contains(&date.year)
        || !(1..=12).contains(&date.month)
        || date.day == 0
        || date.day > 31
    {
        return Err(format!(
            "no such date: {}-{}-{}",
            date.year, date.month, date.day
        ));
    }
    let rd = fixed_from_civil(date);
    if civil_from_fixed(rd) != date {
        return Err(format!(
            "no such date: {}-{}-{}",
            date.year, date.month, date.day
        ));
    }
    Ok(answer(rd))
}

/// A Hebrew date, answered on both calendars.
///
/// Months are numbered from Nisan as [`Hebrew`] documents: Tishrei is 7, and in
/// a leap year Adar I is 12 and Adar II is 13.
///
/// # Errors
///
/// When the date does not exist — a 30th of a 29-day month, Adar II in a common
/// year, or a year outside 1–9999.
pub fn from_hebrew(date: Hebrew) -> Result<DateAnswer, String> {
    if !(1..=9999).contains(&date.year)
        || !(1..=last_month_of_year(date.year)).contains(&date.month)
        || date.day == 0
        || date.day > last_day_of_month(date.month, date.year)
    {
        return Err(format!(
            "no such Hebrew date: {}-{}-{}{}",
            date.year,
            date.month,
            date.day,
            if is_leap_year(date.year) {
                " (leap)"
            } else {
                ""
            }
        ));
    }
    let rd = fixed_from_hebrew(date);
    if hebrew_from_fixed(rd) != date {
        return Err(format!(
            "no such Hebrew date: {}-{}-{}",
            date.year, date.month, date.day
        ));
    }
    Ok(answer(rd))
}

/// One date a lifecycle question asks about, and what it is called.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LifeLine {
    /// `yahrzeit`, `barMitzvah`, `batMitzvah`, `shivaEnds`, `shloshim`.
    pub key: &'static str,
    pub answer: DateAnswer,
    /// A place where the arithmetic had to move the date, said rather than
    /// hidden: `adar` (a leap-year Adar), `shortMonth` (a 30th that does not
    /// exist that year). `None` is the ordinary case.
    pub note: Option<&'static str>,
}

/// What a lifecycle question was asked and what the calendar answers (H3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LifeAnswer {
    pub kind: &'static str,
    /// The date the reader typed, on both calendars.
    pub input: DateAnswer,
    pub lines: Vec<LifeLine>,
}

/// The Hebrew anniversary of a Hebrew date in `year`, with its month mapped
/// and its day clamped where the year cannot carry it.
///
/// The mapping is the one every luach follows for a yahrzeit and a bar
/// mitzvah: Adar in a common year is Adar in `year` (Adar ב in a leap one,
/// because that is the Adar next to Nisan), Adar א stays Adar א, and Adar ב
/// falls back to Adar when `year` is common. The 30th of Cheshvan or Kislev in
/// a deficient year is kept on the 29th, and the same for Adar א; the caller
/// is told (`shortMonth`) rather than quietly dropped.
fn anniversary(date: Hebrew, year: i32) -> (Hebrew, Option<&'static str>) {
    let leap = is_leap_year(year);
    let source_leap = is_leap_year(date.year);
    let (month, mut note) = match date.month {
        13 => (
            if leap { 13 } else { 12 },
            if leap { None } else { Some("adar") },
        ),
        12 if source_leap => (12, if leap { None } else { Some("adar") }),
        12 => (
            if leap { 13 } else { 12 },
            if leap { Some("adar") } else { None },
        ),
        other => (other, None),
    };
    let last = last_day_of_month(month, year);
    let day = if date.day > last {
        note = Some("shortMonth");
        last
    } else {
        date.day
    };
    (Hebrew { year, month, day }, note)
}

/// The first occurrence of a Hebrew date's anniversary on or after `today`.
fn next_anniversary(date: Hebrew, today: Rd) -> (Hebrew, Option<&'static str>) {
    let mut year = hebrew_from_fixed(today).year;
    loop {
        let (at, note) = anniversary(date, year);
        if fixed_from_hebrew(at) >= today {
            return (at, note);
        }
        year += 1;
    }
}

/// The lifecycle dates over a calendar (H3): yahrzeit, bar/bat mitzvah and the
/// dates a mourner marks from the day of passing.
///
/// # Errors
///
/// When `kind` is not one of `yahrzeit`, `bar`, `bat` or `aveilut`.
pub fn life_of(kind: &str, input: &DateAnswer, today: Civil) -> Result<LifeAnswer, String> {
    let today_rd = fixed_from_civil(today);
    let birth = input.hebrew;
    let lines = match kind {
        "yahrzeit" => {
            let (at, note) = next_anniversary(birth, today_rd);
            vec![LifeLine {
                key: "yahrzeitNext",
                answer: answer(fixed_from_hebrew(at)),
                note,
            }]
        }
        "bar" | "bat" => {
            let years = if kind == "bar" { 13 } else { 12 };
            let (at, note) = anniversary(birth, birth.year + years);
            vec![LifeLine {
                key: if kind == "bar" {
                    "barMitzvah"
                } else {
                    "batMitzvah"
                },
                answer: answer(fixed_from_hebrew(at)),
                note,
            }]
        }
        "aveilut" => {
            let (at, note) = next_anniversary(birth, today_rd);
            vec![
                LifeLine {
                    key: "shivaEnds",
                    answer: answer(fixed_from_hebrew(birth) + 6),
                    note: None,
                },
                LifeLine {
                    key: "shloshim",
                    answer: answer(fixed_from_hebrew(birth) + 29),
                    note: None,
                },
                LifeLine {
                    key: "yahrzeitNext",
                    answer: answer(fixed_from_hebrew(at)),
                    note,
                },
            ]
        }
        other => return Err(format!("no such life event: {other}")),
    };
    Ok(LifeAnswer {
        kind: match kind {
            "yahrzeit" => "yahrzeit",
            "bar" => "bar",
            "bat" => "bat",
            _ => "aveilut",
        },
        input: input.clone(),
        lines,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn both_calendars_convert_and_round_trip() {
        let rosh = from_hebrew(Hebrew {
            year: 5785,
            month: 7,
            day: 1,
        })
        .unwrap();
        assert_eq!(
            rosh.civil,
            Civil {
                year: 2024,
                month: 10,
                day: 3
            }
        );
        assert_eq!(rosh.weekday, "יום חמישי");
        assert!(rosh.hebrew_said.contains("תשרי"), "{}", rosh.hebrew_said);

        let back = from_civil(Civil {
            year: 2024,
            month: 10,
            day: 3,
        })
        .unwrap();
        assert_eq!(
            back.hebrew,
            Hebrew {
                year: 5785,
                month: 7,
                day: 1
            }
        );
        assert_eq!(back.civil_said, "2024-10-03");

        let tu = from_civil(Civil {
            year: 2020,
            month: 1,
            day: 5,
        })
        .unwrap();
        assert_eq!(
            tu.hebrew,
            Hebrew {
                year: 5780,
                month: 10,
                day: 8
            }
        );
        assert_eq!(tu.hebrew_said, "ח' טבת תש\"פ");
    }

    #[test]
    fn a_date_that_does_not_exist_is_refused_not_nudged() {
        assert!(from_civil(Civil {
            year: 2023,
            month: 2,
            day: 29
        })
        .is_err());
        assert!(from_civil(Civil {
            year: 2024,
            month: 2,
            day: 30
        })
        .is_err());
        assert!(from_hebrew(Hebrew {
            year: 5785,
            month: 13,
            day: 1
        })
        .is_err());
        assert!(from_hebrew(Hebrew {
            year: 5784,
            month: 13,
            day: 1
        })
        .is_ok());
        assert!(from_hebrew(Hebrew {
            year: 5785,
            month: 1,
            day: 31
        })
        .is_err());
        assert!(from_hebrew(Hebrew {
            year: 5785,
            month: 1,
            day: 30
        })
        .is_ok());
    }

    fn today(year: i32, month: u32, day: u32) -> Civil {
        Civil { year, month, day }
    }

    #[test]
    fn a_yahrzeit_is_the_next_hebrew_anniversary_and_never_a_past_one() {
        let death = from_hebrew(Hebrew {
            year: 5780,
            month: 8,
            day: 12,
        })
        .unwrap();
        let answer = life_of("yahrzeit", &death, today(2024, 1, 1)).unwrap();
        assert_eq!(answer.kind, "yahrzeit");
        let line = &answer.lines[0];
        assert_eq!(line.key, "yahrzeitNext");
        // 12 Cheshvan 5784 was 27 October 2023, before 1 Jan 2024; the first
        // anniversary on or after that day is 12 Cheshvan 5785.
        assert_eq!(
            line.answer.hebrew,
            Hebrew {
                year: 5785,
                month: 8,
                day: 12
            }
        );
        assert!(line.note.is_none());
        // The day after that anniversary is the next year's.
        let at = answer.lines[0].answer.civil;
        let rd_after = fixed_from_civil(Civil {
            year: at.year,
            month: at.month,
            day: at.day,
        }) + 1;
        let next = life_of("yahrzeit", &death, civil_from_fixed(rd_after)).unwrap();
        assert_eq!(next.lines[0].answer.hebrew.year, 5786);
    }

    #[test]
    fn an_adar_date_is_carried_to_the_right_adar_and_said_out_loud() {
        // 5783 is a common year: 10 Adar 5783. 5784 is leap, and the
        // anniversary falls in Adar ב, which is the Adar next to Nisan.
        let death = from_hebrew(Hebrew {
            year: 5783,
            month: 12,
            day: 10,
        })
        .unwrap();
        let answer = life_of("yahrzeit", &death, today(2024, 1, 1)).unwrap();
        assert_eq!(
            answer.lines[0].answer.hebrew,
            Hebrew {
                year: 5784,
                month: 13,
                day: 10
            }
        );
        assert_eq!(answer.lines[0].note, Some("adar"));
        // And a date in Adar ב of a leap year falls back to Adar in a common
        // year, which is the same rule from the other side.
        let (at, note) = anniversary(
            Hebrew {
                year: 5784,
                month: 13,
                day: 10,
            },
            5785,
        );
        assert_eq!(at.month, 12);
        assert_eq!(note, Some("adar"));
    }

    #[test]
    fn a_thirtieth_that_does_not_exist_is_kept_on_the_twenty_ninth_not_dropped() {
        // 5781 is 353 days: Cheshvan has 29. A yahrzeit on 30 Cheshvan 5780
        // therefore falls on 29 Cheshvan 5781, and says why.
        let (at, note) = anniversary(
            Hebrew {
                year: 5780,
                month: 8,
                day: 30,
            },
            5781,
        );
        assert_eq!(
            at,
            Hebrew {
                year: 5781,
                month: 8,
                day: 29
            }
        );
        assert_eq!(note, Some("shortMonth"));
    }

    #[test]
    fn bar_and_bat_mitzvah_are_thirteen_and_twelve_hebrew_years() {
        let birth = from_hebrew(Hebrew {
            year: 5775,
            month: 3,
            day: 20,
        })
        .unwrap();
        let bar = life_of("bar", &birth, today(2025, 1, 1)).unwrap();
        assert_eq!(bar.lines[0].key, "barMitzvah");
        assert_eq!(
            bar.lines[0].answer.hebrew,
            Hebrew {
                year: 5788,
                month: 3,
                day: 20
            }
        );
        let bat = life_of("bat", &birth, today(2025, 1, 1)).unwrap();
        assert_eq!(bat.lines[0].key, "batMitzvah");
        assert_eq!(bat.lines[0].answer.hebrew.year, 5787);
        // The Hebrew and civil dates both come back, so the card can say it
        // the way the reader writes a date.
        assert!(bat.lines[0].answer.hebrew_said.contains("סיון"));
        assert_eq!(bat.lines[0].answer.civil.year, 2027);
    }

    #[test]
    fn aveilut_counts_the_shiva_and_shloshim_from_the_day_itself() {
        let passing = from_hebrew(Hebrew {
            year: 5785,
            month: 5,
            day: 10,
        })
        .unwrap();
        let answer = life_of("aveilut", &passing, today(2025, 4, 1)).unwrap();
        assert_eq!(answer.lines.len(), 3);
        let keys: Vec<&str> = answer.lines.iter().map(|l| l.key).collect();
        assert_eq!(keys, ["shivaEnds", "shloshim", "yahrzeitNext"]);
        let rd = fixed_from_hebrew(Hebrew {
            year: 5785,
            month: 5,
            day: 10,
        });
        let shiva = answer.lines[0].answer.civil;
        assert_eq!(
            fixed_from_civil(Civil {
                year: shiva.year,
                month: shiva.month,
                day: shiva.day
            }),
            rd + 6
        );
        let shloshim = answer.lines[1].answer.civil;
        assert_eq!(
            fixed_from_civil(Civil {
                year: shloshim.year,
                month: shloshim.month,
                day: shloshim.day
            }),
            rd + 29
        );
        assert_eq!(
            answer.lines[2].answer.hebrew,
            Hebrew {
                year: 5785,
                month: 5,
                day: 10
            }
        );
    }

    #[test]
    fn an_unknown_life_event_is_refused_not_guessed() {
        let birth = from_hebrew(Hebrew {
            year: 5785,
            month: 7,
            day: 1,
        })
        .unwrap();
        assert!(life_of("birthday", &birth, today(2025, 1, 1)).is_err());
    }
}
