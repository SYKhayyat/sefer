//! The registry: every Girsa command that has left the per-command Tauri shell.
//!
//! Ksav's engine answers its whole surface through one `services` table and one
//! `ksav_call` Tauri command. This is the same arrangement for Girsa, a family
//! at a time: a command in `commands/` keeps its typed function and its tests,
//! loses `#[tauri::command]`, and declares a `service!` beside itself. The
//! generated TypeScript (`app/src/services.gen.ts`) is emitted from the facts
//! this table serialises, so the Rust and TypeScript pairings have one source.
//!
//! Commands still declared with `#[tauri::command]` — the families not yet
//! moved, the three that deliberately run on the window thread, and the
//! settings/session wiring another branch is changing — stay in the shell's
//! `generate_handler!` list. The surface test (`tools/commands.mjs`) covers
//! both sets and refuses a name that is in one and not the other.

use crate::Shared;

/// One declared parameter of a service, as the Rust function spells it.
///
/// `name` is the Rust parameter (snake_case); the wire key is its camelCase
/// twin, which `app/tools/emit-services.mjs` writes into the generated table.
/// `rust` is the declared type's own spelling, carried so the generated
/// TypeScript can type the value without a second hand-written list.
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub(crate) struct Param {
    pub name: &'static str,
    pub optional: bool,
    pub rust: &'static str,
}

/// One command the window can ask for through `girsa_call`.
pub(crate) type Call = for<'r, 'a> fn(tauri::State<'r, Shared>, &'a str) -> Result<String, String>;

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub(crate) struct Service {
    pub name: &'static str,
    pub family: &'static str,
    pub params: &'static [Param],
    pub call: Call,
}

/// The registry. One row per migrated command, and the only list of them.
#[rustfmt::skip]
pub(crate) const SERVICES: &[Service] = &[
    crate::commands::apparatus::lanes_at_service::SERVICE,
    crate::commands::apparatus::witnesses_on_service::SERVICE,
    crate::commands::apparatus::in_witness_service::SERVICE,
    crate::commands::apparatus::translations_on_service::SERVICE,
    crate::commands::apparatus::language_choices_service::SERVICE,
    crate::commands::apparatus::translation_languages_service::SERVICE,
    crate::commands::apparatus::set_side_by_side_service::SERVICE,
    crate::commands::apparatus::add_language_service::SERVICE,
    crate::commands::apparatus::remove_language_service::SERVICE,
    crate::commands::apparatus::hide_language_service::SERVICE,
    crate::commands::apparatus::unhide_language_service::SERVICE,
    crate::commands::apparatus::beside_service::SERVICE,
    crate::commands::buffer::buffers_service::SERVICE,
    crate::commands::buffer::buffer_open_service::SERVICE,
    crate::commands::buffer::buffer_save_service::SERVICE,
    crate::commands::buffer::buffer_rename_service::SERVICE,
    crate::commands::buffer::buffer_write_to_service::SERVICE,
    crate::commands::buffer::source_markup_service::SERVICE,
    crate::commands::buffer::buffer_to_ksav_service::SERVICE,
    crate::commands::chain::chain_walk_service::SERVICE,
    crate::commands::chain::chain_forks_service::SERVICE,
    crate::commands::cite::who_cites_service::SERVICE,
    crate::commands::cite::linkify_service::SERVICE,
    crate::commands::cite::cite_open_service::SERVICE,
    crate::commands::cite::ksav_presence_service::SERVICE,
    crate::commands::cite::send_to_ksav_service::SERVICE,
    crate::commands::cite::set_cite_style_service::SERVICE,
    crate::commands::corrections::fix_service::SERVICE,
    crate::commands::corrections::unfix_service::SERVICE,
    crate::commands::corrections::set_showing_service::SERVICE,
    crate::commands::corrections::fixes_service::SERVICE,
    crate::commands::desks::desks_service::SERVICE,
    crate::commands::desks::desk_keep_service::SERVICE,
    crate::commands::desks::desk_open_service::SERVICE,
    crate::commands::desks::desk_forget_service::SERVICE,
    crate::commands::dictionary::dictionary_lookup_service::SERVICE,
    crate::commands::export::export_sefer_service::SERVICE,
    crate::commands::following::moved_service::SERVICE,
    crate::commands::following::pick_service::SERVICE,
    crate::commands::luach::luach_service::SERVICE,
    crate::commands::luach::convert_date_service::SERVICE,
    crate::commands::luach::life_event_service::SERVICE,
    crate::commands::luach::set_shemos_service::SERVICE,
    crate::commands::luach::set_day_turns_at_service::SERVICE,
    crate::commands::measure::measure_units_service::SERVICE,
    crate::commands::measure::measure_convert_service::SERVICE,
    crate::commands::mefarshim::mefarshim_service::SERVICE,
    crate::commands::mefarshim::pair_alongside_service::SERVICE,
    crate::commands::mefarshim::choose_mefaresh_service::SERVICE,
    crate::commands::mefarshim::choose_the_usual_service::SERVICE,
    crate::commands::mefarshim::mefarshim_at_service::SERVICE,
    crate::commands::mefarshim::open_sefer_service::SERVICE,
    crate::commands::mefarshim::sefer_lines_service::SERVICE,
    crate::commands::mefarshim::sefer_contents_service::SERVICE,
    crate::commands::mefarshim::sefer_index_of_service::SERVICE,
    crate::commands::mefarshim::sefer_indices_of_service::SERVICE,
    crate::commands::panes::open_tab_service::SERVICE,
    crate::commands::panes::start_page_service::SERVICE,
    crate::commands::panes::set_start_page_service::SERVICE,
    crate::commands::panes::keep_mefarshim_service::SERVICE,
    crate::commands::panes::forget_mefarshim_service::SERVICE,
    crate::commands::panes::mefarshim_choices_service::SERVICE,
    crate::commands::panes::mefarshim_profiles_service::SERVICE,
    crate::commands::panes::choose_mefarshim_service::SERVICE,
    crate::commands::panes::open_set_service::SERVICE,
    crate::commands::panes::split_service::SERVICE,
    crate::commands::panes::move_pane_service::SERVICE,
    crate::commands::panes::close_pane_service::SERVICE,
    crate::commands::panes::close_tab_service::SERVICE,
    crate::commands::panes::focus_service::SERVICE,
    crate::commands::panes::set_follows_service::SERVICE,
    crate::commands::panes::set_ratio_service::SERVICE,
    crate::commands::panes::turn_split_service::SERVICE,
    crate::commands::panes::swap_split_service::SERVICE,
    crate::commands::panes::move_tab_service::SERVICE,
    crate::commands::panes::set_pointing_service::SERVICE,
    crate::commands::people::commentators_service::SERVICE,
    crate::commands::plugins::plugins_service::SERVICE,
    crate::commands::plugins::plugin_install_service::SERVICE,
    crate::commands::plugins::plugin_set_enabled_service::SERVICE,
    crate::commands::plugins::plugin_remove_service::SERVICE,
    crate::commands::plugins::plugin_store_service::SERVICE,
    crate::commands::plugins::plugin_store_install_service::SERVICE,
    crate::commands::plugins::plugin_run_service::SERVICE,
    crate::commands::proof::proof_page_service::SERVICE,
    crate::commands::proof::set_proof_level_service::SERVICE,
    crate::commands::questions::query_keep_service::SERVICE,
    crate::commands::questions::queries_service::SERVICE,
    crate::commands::questions::query_recall_service::SERVICE,
    crate::commands::questions::query_forget_service::SERVICE,
    crate::commands::questions::folders_service::SERVICE,
    crate::commands::questions::folder_edit_service::SERVICE,
    crate::commands::questions::folder_hold_service::SERVICE,
    crate::commands::questions::folder_forget_service::SERVICE,
    crate::commands::questions::tags_service::SERVICE,
    crate::commands::questions::export_layer_service::SERVICE,
    crate::commands::queue::suspects_service::SERVICE,
    crate::commands::queue::suspect_at_service::SERVICE,
    crate::commands::queue::suspect_decide_service::SERVICE,
    crate::commands::queue::page_suspects_service::SERVICE,
    crate::commands::report::save_report_service::SERVICE,
    crate::commands::scans::scan_service::SERVICE,
    crate::commands::scans::scan_reading_service::SERVICE,
    crate::commands::scans::scan_read_page_service::SERVICE,
    crate::commands::scans::scan_ocr_page_service::SERVICE,
    crate::commands::scans::scan_queue_service::SERVICE,
    crate::commands::scans::scan_queue_prioritise_service::SERVICE,
    crate::commands::scans::scan_queue_pause_service::SERVICE,
    crate::commands::scans::scan_words_service::SERVICE,
    crate::commands::scans::scan_fix_service::SERVICE,
    crate::commands::scans::scan_mark_service::SERVICE,
    crate::commands::scans::scan_marks_service::SERVICE,
    crate::commands::scans::scan_gap_service::SERVICE,
    crate::commands::scans::scan_at_service::SERVICE,
    crate::commands::scans::scan_map_service::SERVICE,
    crate::commands::scans::scan_forget_service::SERVICE,
    crate::commands::scans::scan_page_of_service::SERVICE,
    crate::commands::scans::scan_copy_service::SERVICE,
    crate::commands::updates::check_for_update_service::SERVICE,
    crate::commands::updates::open_releases_service::SERVICE,
    crate::commands::updates::library_update_service::SERVICE,
    crate::commands::updates::refresh_library_service::SERVICE,
    crate::commands::yours::yours_service::SERVICE,
    crate::commands::yours::notes_service::SERVICE,
    crate::commands::yours::note_write_service::SERVICE,
    crate::commands::yours::clip_here_service::SERVICE,
    crate::commands::yours::note_read_service::SERVICE,
    crate::commands::yours::note_edit_service::SERVICE,
    crate::commands::yours::note_forget_service::SERVICE,
    crate::commands::yours::mark_here_service::SERVICE,
    crate::commands::yours::mark_forget_service::SERVICE,
    crate::commands::yours::marks_in_service::SERVICE,
    crate::commands::yours::marks_service::SERVICE,
    crate::commands::yours::bookmarks_service::SERVICE,
];

/// The service with this name, if there is one.
pub(crate) fn find(name: &str) -> Option<Service> {
    SERVICES
        .iter()
        .copied()
        .find(|service| service.name == name)
}

/// Call a service by name, from the one `girsa_call` Tauri command.
pub(crate) fn call(
    name: &str,
    shared: tauri::State<'_, Shared>,
    body: &str,
) -> Result<String, String> {
    match find(name) {
        Some(service) => (service.call)(shared, body),
        None => Err(girsa_app::trouble::refuse(
            girsa_app::trouble::Code::NoSuch,
            format!("no such command: {name}"),
        )),
    }
}

/// Read the JSON arguments a service was called with.
///
/// An empty body is the empty object, the same shape `ksav_call` gives a
/// service that takes nothing — a transport that sends "" rather than "{}" is
/// asking the same question.
pub(crate) fn parse_args<T: serde::de::DeserializeOwned>(body: &str) -> Result<T, String> {
    let text = if body.trim().is_empty() { "{}" } else { body };
    serde_json::from_str(text).map_err(|e| {
        girsa_app::trouble::refuse(
            girsa_app::trouble::Code::NoSuch,
            format!("the arguments could not be read: {e}"),
        )
    })
}

/// Serialise a service's answer.
pub(crate) fn write<T: serde::Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string(value).map_err(|e| {
        girsa_app::trouble::refuse(
            girsa_app::trouble::Code::NoSuch,
            format!("the answer could not be written: {e}"),
        )
    })
}

/// A command's `Result`, serialised, with its refusal passed through.
pub(crate) fn answer<T: serde::Serialize>(out: Result<T, String>) -> Result<String, String> {
    match out {
        Ok(value) => write(&value),
        Err(why) => Err(why),
    }
}

/// The registry as JSON, for `app/tools/emit-services.mjs` and its fence.
///
/// Built from the same `SERVICES` table `find` reads, so the emitted TypeScript
/// cannot describe a service the shell does not answer.
#[cfg(test)]
pub(crate) fn services_json() -> String {
    #[derive(serde::Serialize)]
    struct ParamFact {
        name: &'static str,
        optional: bool,
        rust: String,
    }

    // `stringify!` keeps the tokens' spacing (`Vec < DrawnRow >`), which is
    // no use to a generator that wants the type's own spelling.
    fn compact_type(text: &str) -> String {
        text.chars().filter(|c| !c.is_whitespace()).collect()
    }

    #[derive(serde::Serialize)]
    struct ServiceFact {
        name: &'static str,
        family: &'static str,
        params: Vec<ParamFact>,
    }

    #[derive(serde::Serialize)]
    struct Facts {
        services: Vec<ServiceFact>,
    }

    let services: Vec<ServiceFact> = SERVICES
        .iter()
        .map(|service| ServiceFact {
            name: service.name,
            family: service.family,
            params: service
                .params
                .iter()
                .map(|param| ParamFact {
                    name: param.name,
                    optional: param.optional,
                    rust: compact_type(param.rust),
                })
                .collect(),
        })
        .collect();
    match serde_json::to_string_pretty(&Facts { services }) {
        Ok(mut text) => {
            text.push('\n');
            text
        }
        Err(e) => format!("{{\"error\": \"{e}\"}}\n"),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn the_committed_services_are_this_crates_services() {
        let wanted = services_json();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("services.gen.json");
        if std::env::var_os("GIRSA_BLESS").is_some() {
            assert!(
                std::env::var_os("CI").is_none(),
                "GIRSA_BLESS rewrites the artefact this test checks, so it is refused in CI",
            );
            std::fs::write(&path, &wanted).expect("write services.gen.json");
        }
        let have = std::fs::read_to_string(&path).unwrap_or_default();
        assert_eq!(
            have, wanted,
            "app/src-tauri/services.gen.json is stale — rewrite it with GIRSA_BLESS=1 cargo test --lib the_committed_services_are_this_crates_services, then run node tools/emit-services.mjs in app/",
        );
    }

    #[test]
    fn every_service_is_named_once_and_found_by_name() {
        let mut seen = std::collections::BTreeSet::new();
        for service in SERVICES {
            assert!(
                seen.insert(service.name),
                "two services named {}",
                service.name
            );
            assert!(service
                .name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'));
            assert!(
                find(service.name).is_some(),
                "{} is not found by name",
                service.name
            );
            let mut params = std::collections::BTreeSet::new();
            for param in service.params {
                assert!(
                    params.insert(param.name),
                    "{}: two params named {}",
                    service.name,
                    param.name
                );
            }
        }
        assert!(find("no_such_command_at_all").is_none());
    }
}
