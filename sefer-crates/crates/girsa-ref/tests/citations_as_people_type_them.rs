//! Citations carrying what a keyboard or a paste adds to them.

use girsa_ref::{resolve, Lexicon};

const LEXICON: &str = include_str!("../lexicon/sefaria.tsv");

fn check(cases: &[(&str, &str)]) {
    let lexicon = Lexicon::from_tsv(LEXICON);
    for (typed, wanted) in cases {
        let found: Vec<String> = resolve(&lexicon, typed)
            .candidates()
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(found, [*wanted], "{typed:?}");
    }
}

#[test]
fn two_gereshes_are_a_gershayim() {
    check(&[
        ("ברכות ב ע''א", "girsa:bavli/berakhot/2a"),
        ("ברכות ב׳ ע׳׳ב", "girsa:bavli/berakhot/2b"),
        ("ברכות ט''ו:", "girsa:bavli/berakhot/15b"),
    ]);
}

#[test]
fn direction_marks_from_a_paste_are_not_part_of_the_citation() {
    check(&[
        ("\u{200F}ברכות ב.\u{200F}", "girsa:bavli/berakhot/2a"),
        ("\u{202B}ברכות ב:\u{202C}", "girsa:bavli/berakhot/2b"),
        ("ברכות ב\u{200F} ע\"ב", "girsa:bavli/berakhot/2b"),
    ]);
}

#[test]
fn a_range_may_end_on_the_other_side_of_the_same_daf() {
    check(&[
        ("ברכות ב ע\"א-ע\"ב", "girsa:bavli/berakhot/2a-2b"),
        ("ברכות ב ע״א–ע״ב", "girsa:bavli/berakhot/2a-2b"),
    ]);
}

#[test]
fn seif_katan_after_a_siman_is_a_label_and_not_the_number_160() {
    check(&[(
        "שו״ע או״ח סי׳ א׳ ס״ק ב׳",
        "girsa:shulchan-arukh/orach-chayim/1:2",
    )]);
}

#[test]
fn masechta_and_gemara_in_front_of_the_name_are_not_part_of_it() {
    check(&[
        ("מסכת ברכות ב.", "girsa:bavli/berakhot/2a"),
        ("גמ' ברכות ב:", "girsa:bavli/berakhot/2b"),
        ("גמרא ברכות ב.", "girsa:bavli/berakhot/2a"),
    ]);
}
