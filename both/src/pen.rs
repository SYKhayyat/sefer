//! The pen half of the combined build, behind the `pen` feature.
//!
//! Ksav's engine in the same process as the library. A document compiles with
//! no corpus installed, which is the half of the combined build's promise that
//! a writer notices first: the pen is not a library feature.

/// Compile a Ksav document with the default settings.
///
/// This is `ksav_engine::compile` with the default [`ksav_engine::DocConfig`],
/// which is what a new document opens with — the same call the server, the
/// desktop shell and the browser build all reach through the service registry.
#[must_use]
pub fn compile_document(body: &str) -> ksav_engine::Compiled {
    ksav_engine::compile(body, &ksav_engine::DocConfig::default())
}

/// The bundled fonts, so the combined build can say what it carries without
/// reaching into the engine's private constants.
#[must_use]
pub fn bundled_font_names() -> Vec<&'static str> {
    ksav_engine::BUNDLED_FONTS
        .iter()
        .map(|(name, _)| *name)
        .collect()
}
