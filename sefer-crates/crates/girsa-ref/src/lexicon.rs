//! Every way a sefer is written, and which sefer it is.
//!
//! This is the resolver's whole vocabulary, and it already existed: Sefaria
//! ships a schema per work carrying `titleVariants` and `heTitleVariants`.
//! `Shulchan_Arukh,_Orach_Chayim.json` alone has 44 of them —
//!
//! ```text
//! שולחן ערוך אורח חיים · שו"ע או"ח · שו״ע או״ח · שו”ע או”ח · שלחן ערוך או"ח
//! או"ח · או״ח · או”ח · אורח חיים · S.A. O.C. · SA OC · OC · O.C. · O.Ch.
//! Shulchan Aruch, Orach Chaim · Shulhan Arukh OH · Orakh Hayim · …
//! ```
//!
//! — across 6,595 works, in both languages, machine-readable. spec.md §4.3 is
//! largely downstream of that file.
//!
//! Variants are keyed by their normal form (`girsa_hebrew::normalize`), so
//! which gershayim character the reader typed never reaches this map.
//!
//! # One variant, several seforim
//!
//! `או"ח` is Orach Chayim, and it is also the Orach Chayim volume of the Tur,
//! of the Arukh HaShulchan, and of a hundred sets of responsa. The map holds
//! **all** of them, and the resolver hands the reader a choice. Storing one and
//! calling it the answer is the guess BUILDER rule 6 forbids, and it is exactly
//! how a citation quietly lands in the wrong sefer.

use std::collections::BTreeMap;
use std::path::Path;

use girsa_hebrew::normalize;

/// A work the lexicon knows about.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Work {
    /// The ref slug — `shulchan-arukh/orach-chayim`.
    pub slug: String,
    /// How to print it in Hebrew — `שולחן ערוך, אורח חיים`.
    pub he_title: String,
    /// How to print it in English — `Shulchan Arukh, Orach Chayim`.
    pub en_title: String,
}

/// Title variant → the works that could be meant.
#[derive(Debug, Clone, Default)]
pub struct Lexicon {
    by_variant: BTreeMap<String, Vec<usize>>,
    works: Vec<Work>,
    /// How many words the longest variant is, so the resolver knows how far to
    /// look before giving up rather than trying every split of the input.
    longest_variant_words: usize,
}

impl Lexicon {
    /// Load the generated lexicon.
    ///
    /// One row per variant: `variant \t slug \t he-title \t en-title`. Lines
    /// starting with `#` are comments. A malformed row is skipped rather than
    /// failing the load — a lexicon that refuses to load leaves the reader with
    /// no resolver at all, which is worse than one missing a title.
    #[must_use]
    pub fn from_tsv(tsv: &str) -> Self {
        let mut lexicon = Self::default();
        // For each slug: its work row and how canonical that row is. A row with
        // the title columns filled in beats one that fell back to the variant
        // and the slug; a row whose variant is one of the titles it carries
        // beats an alias row; and a longer title beats a shorter abbreviation.
        // The generated lexicon repeats the canonical titles on every row, so
        // this only decides anything for a hand-written or damaged file — which
        // is exactly where first-seen used to turn a short variant into the
        // work's title.
        let mut index_of: BTreeMap<String, (usize, (u8, u8, usize))> = BTreeMap::new();

        for line in tsv.lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let mut fields = line.split('\t');
            let (Some(variant), Some(slug)) = (fields.next(), fields.next()) else {
                continue;
            };
            if variant.trim().is_empty() || slug.trim().is_empty() {
                continue;
            }
            let he_field = fields.next().filter(|field| !field.trim().is_empty());
            let en_field = fields.next().filter(|field| !field.trim().is_empty());
            let he_title = he_field.unwrap_or(variant);
            let en_title = en_field.unwrap_or(slug);
            let rank = (
                u8::from(he_field.is_some()) + u8::from(en_field.is_some()),
                u8::from(
                    he_field.is_some_and(|he| variant.trim() == he.trim())
                        || en_field.is_some_and(|en| variant.trim() == en.trim()),
                ),
                he_title.chars().count() + en_title.chars().count(),
            );

            let index = match index_of.get(slug).copied() {
                Some((index, old)) => {
                    if rank > old {
                        if let Some(work) = lexicon.works.get_mut(index) {
                            work.he_title = he_title.to_string();
                            work.en_title = en_title.to_string();
                        }
                        index_of.insert(slug.to_string(), (index, rank));
                    }
                    index
                }
                None => {
                    lexicon.works.push(Work {
                        slug: slug.to_string(),
                        he_title: he_title.to_string(),
                        en_title: en_title.to_string(),
                    });
                    let index = lexicon.works.len() - 1;
                    index_of.insert(slug.to_string(), (index, rank));
                    index
                }
            };

            lexicon.insert(variant, index);
        }
        lexicon
    }

    /// The lexicon a corpus root ships — both halves of it, as one map.
    ///
    /// **One accessor, both applications.** Girsa's loader reads the shipped
    /// half here, and so does Ksav when it has a corpus root in hand; a second
    /// reader of the two files is how the two applications come to disagree
    /// about whether a sefer is called `Brachos`. The personal layer is Girsa's
    /// (`girsa-corpus`'s `Titles`), which layers its own rows on top of
    /// [`shipped_tsv`] with [`join_rows`].
    ///
    /// # Errors
    ///
    /// If `lexicon.tsv` is not in `root`. A missing `lexicon-otzaria.tsv` is
    /// survivable and deliberately so: it costs the 978 Otzaria-only works, and
    /// a citation into one of them then does not resolve — the honest outcome
    /// for a shelf that was never imported from Otzaria.
    pub fn from_root(root: &Path) -> Result<Self, std::io::Error> {
        Ok(Self::from_tsv(&shipped_tsv(root)?))
    }

    fn insert(&mut self, variant: &str, work: usize) {
        let key = normalize(variant);
        if key.is_empty() {
            return;
        }
        let words = key.split_whitespace().count();
        self.longest_variant_words = self.longest_variant_words.max(words);

        let entry = self.by_variant.entry(key).or_default();
        if !entry.contains(&work) {
            entry.push(work);
        }
    }

    /// Add a work and its variants. Used by the personal layer for a reader's
    /// own seforim (spec.md §5) and by tests.
    pub fn add(&mut self, work: Work, variants: &[&str]) {
        let index = match self.works.iter().position(|w| w.slug == work.slug) {
            Some(i) => i,
            None => {
                self.works.push(work);
                self.works.len() - 1
            }
        };
        for v in variants {
            self.insert(v, index);
        }
    }

    /// Every work a title could mean. Empty if the title is unknown.
    ///
    /// More than one is the normal case, not an error — see the module note.
    #[must_use]
    pub fn lookup(&self, title: &str) -> Vec<&Work> {
        let key = normalize(title);
        self.by_variant
            .get(&key)
            .map(|indices| indices.iter().filter_map(|i| self.works.get(*i)).collect())
            .unwrap_or_default()
    }

    /// How many works are known.
    #[must_use]
    pub fn len(&self) -> usize {
        self.works.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.works.is_empty()
    }

    /// How many distinct spellings are known.
    #[must_use]
    pub fn variant_count(&self) -> usize {
        self.by_variant.len()
    }

    /// The word count of the longest title, which bounds the resolver's search.
    #[must_use]
    pub fn longest_variant_words(&self) -> usize {
        self.longest_variant_words.max(1)
    }
}

/// The rows a corpus root ships, ready for [`Lexicon::from_tsv`].
///
/// `lexicon.tsv` is required; `lexicon-otzaria.tsv` is read when it is there.
/// The two are joined by [`join_rows`], never concatenated bare: a
/// `lexicon.tsv` that did not happen to end in a newline would glue its last
/// title onto Otzaria's first and produce one row naming neither work.
///
/// # Errors
///
/// If `lexicon.tsv` is not there. That is a corpus which has not been
/// imported, and every citation into it would go unresolved — which reads
/// exactly like a shelf that does not have the sefer, so it is refused with the
/// path instead of answered empty.
pub fn shipped_tsv(root: &Path) -> Result<String, std::io::Error> {
    let mut tsv = std::fs::read_to_string(root.join("lexicon.tsv"))?;
    if let Ok(more) = std::fs::read_to_string(root.join("lexicon-otzaria.tsv")) {
        join_rows(&mut tsv, &more);
    }
    Ok(tsv)
}

/// Join one file's rows onto another's, with a line between them.
pub fn join_rows(tsv: &mut String, more: &str) {
    if !tsv.is_empty() && !tsv.ends_with('\n') {
        tsv.push('\n');
    }
    tsv.push_str(more);
}

#[cfg(test)]
mod tests {
    // A panic in a test is a failure report. The workspace bans these in
    // library code, where a panic would take the reader's window with it.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn sample() -> Lexicon {
        Lexicon::from_tsv(
            "שולחן ערוך אורח חיים\tshulchan-arukh/orach-chayim\tשולחן ערוך, אורח חיים\tShulchan Arukh, Orach Chayim\n\
             שו\"ע או\"ח\tshulchan-arukh/orach-chayim\tשולחן ערוך, אורח חיים\tShulchan Arukh, Orach Chayim\n\
             או\"ח\tshulchan-arukh/orach-chayim\tשולחן ערוך, אורח חיים\tShulchan Arukh, Orach Chayim\n\
             או\"ח\ttur/orach-chayim\tטור, אורח חיים\tTur, Orach Chayim\n\
             ברכות\tbavli/berakhot\tברכות\tBerakhot\n",
        )
    }

    #[test]
    fn a_title_finds_its_work() {
        let lex = sample();
        let found = lex.lookup("שולחן ערוך אורח חיים");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].slug, "shulchan-arukh/orach-chayim");
    }

    #[test]
    fn which_gershayim_was_typed_never_reaches_the_map() {
        let lex = sample();
        for spelling in ["שו\"ע או\"ח", "שו״ע או״ח", "שו”ע או”ח"] {
            assert_eq!(lex.lookup(spelling).len(), 1, "{spelling}");
        }
    }

    #[test]
    fn a_variant_two_seforim_share_returns_both() {
        // או"ח is Orach Chayim in the Shulchan Arukh and in the Tur. Returning
        // one of them would be a guess.
        let lex = sample();
        let found = lex.lookup("או\"ח");
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn an_unknown_title_returns_nothing_rather_than_the_nearest_thing() {
        assert!(sample().lookup("קרן אורה").is_empty());
    }

    #[test]
    fn a_malformed_row_is_skipped_and_the_rest_still_loads() {
        let lex = Lexicon::from_tsv(
            "ברכות\tbavli/berakhot\nrubbish-with-no-tab\n\t\nשבת\tbavli/shabbat\n",
        );
        assert_eq!(lex.len(), 2);
    }

    /// The shared accessor: both halves of a root, joined by a line.
    ///
    /// `lexicon.tsv` is written without a trailing newline on purpose: bare
    /// concatenation glues the last Sefaria row onto the first Otzaria row and
    /// both works go missing at once.
    #[test]
    fn a_root_s_lexicon_is_both_halves_joined_by_a_line() {
        let dir = std::env::temp_dir().join("girsa-lexicon-from-root");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("lexicon.tsv"),
            "ברכות\tbavli/berakhot\tברכות\tBerakhot",
        )
        .unwrap();
        std::fs::write(
            dir.join("lexicon-otzaria.tsv"),
            "אור החיים\totzaria/or-hachaim\tאור החיים\tOr HaChaim\n",
        )
        .unwrap();

        let lexicon = Lexicon::from_root(&dir).unwrap();
        assert_eq!(lexicon.lookup("ברכות").len(), 1, "the last Sefaria row");
        assert_eq!(
            lexicon.lookup("אור החיים").len(),
            1,
            "the first Otzaria row"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A root with no lexicon is an error, not an empty vocabulary: an empty
    /// lexicon resolves nothing and reads like a shelf that lacks the sefer.
    #[test]
    fn a_root_with_no_lexicon_is_refused_and_not_answered_empty() {
        let dir = std::env::temp_dir().join("girsa-lexicon-from-root-bare");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(Lexicon::from_root(&dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_short_variant_row_does_not_become_the_work_s_title() {
        // A row that carries only a variant and a slug falls back to the
        // variant as the Hebrew title and the slug as the English one. When a
        // canonical row for the same slug follows, its titles win instead of
        // the first-seen short variant's.
        let lex = Lexicon::from_tsv(
            "שו\"ע או\"ח\tshulchan-arukh/orach-chayim\n\
             שולחן ערוך, אורח חיים\tshulchan-arukh/orach-chayim\tשולחן ערוך, אורח חיים\tShulchan Arukh, Orach Chayim\n",
        );
        let found = lex.lookup("שו\"ע או\"ח");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].he_title, "שולחן ערוך, אורח חיים");
        assert_eq!(found[0].en_title, "Shulchan Arukh, Orach Chayim");
    }
}
