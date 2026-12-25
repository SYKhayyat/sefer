//! The two lexical lookups, asked from the window (#22 items 1–2).
//!
//! `girsa_corpus::dictionary` owns both dictionaries and every rule about
//! them — which file, which normalizer, what a missing file means, which
//! absence is not an error. Nothing here decides anything: it names the file
//! the window asked for, hands the shelf's root to the loader, and carries the
//! answer back whole. The four states ([`girsa_corpus::dictionary::Answer`])
//! are serialised as they are, because *no file*, *refused*, *silent* and
//! *told* are four different things to say and the window must not have to
//! guess which one it got.

use crate::{Shared, State};

service! {
    dictionary_lookup_service, "dictionary_lookup", "dictionary",
    call: dictionary_lookup,
    required { kind: String, word: String }
    optional { }
    order { kind, word }
}

/// What this shelf's dictionary says of one word.
///
/// `kind` is `"aramaic"` for the Aramaic–Hebrew dictionary or `"acronyms"` for
/// rashei tevot. Anything else is refused by name rather than defaulted: the
/// two files answer different questions and a misspelled kind that silently
/// asked the other one would be a wrong answer under the right word.
pub(crate) fn dictionary_lookup(
    shared: tauri::State<'_, Shared>,
    kind: String,
    word: String,
) -> Result<serde_json::Value, String> {
    let state = shared.lock().map_err(|_| State::poisoned())?;
    // Read the root while the shelf is held and drop it again — the loader reads
    // a file of its own and does not need the shelf lock.
    let root = {
        let shelf = state.shelf()?;
        shelf.root().to_path_buf()
    };
    let answer = match kind.as_str() {
        "aramaic" => girsa_corpus::dictionary::aramaic::answer(&root, &word),
        "acronyms" => girsa_corpus::dictionary::acronyms::answer(&root, &word),
        other => {
            return Err(girsa_app::trouble::refuse(
                girsa_app::trouble::Code::NoSuch,
                format!("no such dictionary: {other}"),
            ))
        }
    };
    Ok(serde_json::json!({
        "kind": kind,
        "word": word,
        "key": girsa_hebrew::normalize(&word),
        "answer": answer,
    }))
}
