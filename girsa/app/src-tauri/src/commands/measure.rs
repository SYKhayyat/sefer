//! The shiurim converter (G7): the measures of the Mishnah and Shulchan Arukh,
//! as the window's tools drawer asks for them.
//!
//! The arithmetic and every rule about it live in `girsa_app::measure`. Nothing
//! here decides anything: the two commands name the table to the window and
//! hand back both readings of one quantity under the two published anchors, with
//! each reading's source and the caveat that arithmetic is not a pesak.
//!
//! A converter is not a posek, and the answer says so on every conversion — the
//! caveat is part of the answer rather than a sentence the window remembers to
//! draw.

service! {
    measure_units_service, "measure_units", "measure",
    plain: measure_units,
    required { }
    optional { }
    order { }
}

/// Every measure this converter knows, in the table's order (G7).
pub(crate) fn measure_units() -> Vec<girsa_app::measure::Named> {
    girsa_app::measure::units()
}

service! {
    measure_convert_service, "measure_convert", "measure",
    bare: measure_convert,
    required { value: f64, from: String }
    optional { to: String }
    order { value, from, to }
}

/// The answer a conversion carries: both readings, and the sentence that names
/// the limit (G7).
#[derive(Debug, serde::Serialize)]
pub(crate) struct MeasureAnswer {
    /// "These are published measure conversions, not a pesak…" — one string,
    /// owned by `girsa_app::measure`.
    pub caveat: &'static str,
    /// R. Chaim Naeh's reading and the Chazon Ish's, in that order.
    pub readings: Vec<girsa_app::measure::Conversion>,
}

/// Convert a quantity of one measure under both published readings (G7).
///
/// `to` is one measure to convert into; without it every measure of the same
/// kind is listed. The opinions are never chosen for the reader: both rows are
/// returned, each naming itself and its source.
///
/// # Errors
///
/// If a measure is not in the table, if the two measures are of different kinds,
/// or if the quantity is not a finite non-negative number. Each is refused with
/// a name the window can turn into a sentence.
pub(crate) fn measure_convert(
    value: f64,
    from: String,
    to: Option<String>,
) -> Result<MeasureAnswer, String> {
    let to = to.filter(|target| !target.trim().is_empty());
    let readings = girsa_app::measure::convert_both(value, &from, to.as_deref())
        .map_err(|e| girsa_app::trouble::refuse(girsa_app::trouble::Code::NoSuch, e.to_string()))?;
    Ok(MeasureAnswer {
        caveat: girsa_app::measure::CAVEAT,
        readings,
    })
}
