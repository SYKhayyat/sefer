//! Selecting the pages of a TeX engine's PDF for a `pdf_pages` export (#121).
//!
//! The Typst route asks Typst's own PDF writer for a subset of pages
//! (`layout::pdf_options`). LuaLaTeX and ConTeXt have no such switch, and the
//! TeX side of the house must read the same setting with the same grammar and
//! the same refusal. Making the TeX source ask the engine to skip pages would
//! need a Lua callback in LuaLaTeX and a different one in ConTeXt, neither of
//! which this crate can run in its tests. So the built PDF is trimmed here:
//! the page range is read exactly as the Typst route reads it, and the page
//! tree of the finished PDF is narrowed to the selected pages.
//!
//! # An incremental update, not a rewrite
//!
//! The pages the writer keeps stay the very same objects: content streams,
//! fonts, annotations, links and destinations are untouched. An incremental
//! update redefines only the `/Pages` node(s) whose `/Kids` lists changed —
//! through the PDF's own incremental cross-reference section, pointing back at
//! the previous one with `/Prev`. The original file is still the base; a PDF
//! reader that supports incremental updates (every one does) sees the narrowed
//! tree, and nothing else in the file moved.
//!
//! The alternative — rebuilding the file from its parsed objects — is what
//! `pdftext` does for `/ToUnicode` streams, and it would drop everything this
//! pass does not name (outlines, page labels, metadata, tagged content). The
//! incremental update keeps all of it, and the pages that remain are the pages
//! the engine laid out, byte for byte.

use std::fmt::Write as _;
use std::ops::RangeInclusive;

use hayro_svg::hayro_syntax::object::dict::Dict;
use hayro_svg::hayro_syntax::object::{Array, MaybeRef, Name, ObjRef, Object, ObjectIdentifier};
use hayro_svg::hayro_syntax::Pdf;

use crate::config::{page_ranges_for_export, parse_page_spec, PageBound};

/// A parsed `pdf_pages` spec: `None` ranges is an export of every page.
#[derive(Debug, Clone)]
pub(crate) struct PageSelection {
    ranges: Option<Vec<RangeInclusive<PageBound>>>,
}

impl PageSelection {
    /// Read a spec with the Typst route's own parser and refusal.
    pub(crate) fn parse(spec: &str) -> Result<Self, String> {
        Ok(Self {
            ranges: page_ranges_for_export(&parse_page_spec(spec))?,
        })
    }

    /// Whether a one-indexed page belongs in the export.
    fn includes(&self, page: usize) -> bool {
        let Some(ranges) = &self.ranges else {
            return true;
        };
        ranges.iter().any(|range| {
            let after = range.start().is_none_or(|start| page >= start.get());
            let before = range.end().is_none_or(|end| page <= end.get());
            after && before
        })
    }

    /// Whether this selection names every page, so no trimming is needed.
    fn unrestricted(&self) -> bool {
        self.ranges.is_none()
    }
}

/// Narrow `pdf` to the selected pages.
///
/// Returns the bytes unchanged when the spec names every page and also when
/// every page in the document matches the ranges (for example `1-` on a
/// three-page file): no update is written for a no-op.
pub(crate) fn trim(pdf: &[u8], selection: &PageSelection) -> Result<Vec<u8>, String> {
    if selection.unrestricted() {
        return Ok(pdf.to_vec());
    }
    let doc =
        Pdf::new(pdf.to_vec()).map_err(|e| format!("the built PDF could not be read: {e:?}"))?;
    let root = doc.xref().root_id();
    let catalog = doc
        .xref()
        .get::<Dict>(root)
        .ok_or_else(|| "the built PDF has no catalog".to_owned())?;
    let pages = catalog
        .get_ref("Pages")
        .ok_or_else(|| "the built PDF has no page tree".to_owned())?;

    let mut update = Update::default();
    let mut counter = 0usize;
    let outcome = prune(&doc, pages, selection, &mut counter, &mut update)?
        .ok_or_else(|| format!("pdf_pages named no page in this {counter}-page document"))?;
    if !outcome.changed {
        return Ok(pdf.to_vec());
    }
    let trailer = updated_trailer(pdf, root)?;
    Ok(append_update(pdf, &update.objects, &trailer))
}

/// What pruning one page-tree node did to its leaves.
struct Pruned {
    /// The object reference the parent's `/Kids` keeps.
    node: ObjRef,
    /// How many leaves the kept subtree holds.
    count: usize,
    /// Whether the node's own dictionary has to be redefined.
    changed: bool,
}

#[derive(Default)]
struct Update {
    /// `(object number, generation, new dictionary body)`.
    objects: Vec<(i32, i32, String)>,
}

/// Walk the page tree below `node`, keeping selected leaves.
///
/// Returns `None` when no leaf below `node` is selected and the node must be
/// dropped from its parent's `/Kids`. A page leaf is untouched. A `/Pages`
/// node with changed kids is serialized again with its other entries intact
/// (so `/MediaBox`, `/Resources`, `/Rotate` and `/Parent` inheritance keeps
/// working) and recorded as an incremental update.
fn prune(
    doc: &Pdf,
    node: ObjRef,
    selection: &PageSelection,
    counter: &mut usize,
    update: &mut Update,
) -> Result<Option<Pruned>, String> {
    let id: ObjectIdentifier = node.into();
    let dict = doc
        .xref()
        .get::<Dict>(id)
        .ok_or_else(|| format!("page-tree object {} is missing", node.obj_number))?;
    let kind = dict.get::<Name>("Type");
    let is_pages = kind.as_deref() == Some(b"Pages".as_slice());
    if !is_pages {
        *counter += 1;
        if selection.includes(*counter) {
            return Ok(Some(Pruned {
                node,
                count: 1,
                changed: false,
            }));
        }
        return Ok(None);
    }

    let kids = dict
        .get::<Array>("Kids")
        .ok_or_else(|| format!("page-tree object {} has no /Kids", node.obj_number))?;
    let mut kept: Vec<ObjRef> = Vec::new();
    let mut count = 0usize;
    let mut any_changed = false;
    for item in kids.raw_iter() {
        let MaybeRef::Ref(kid) = item else {
            return Err(format!(
                "page-tree object {} holds a page directly, which cannot be trimmed",
                node.obj_number
            ));
        };
        match prune(doc, kid, selection, counter, update)? {
            Some(child) => {
                kept.push(child.node);
                count += child.count;
                any_changed |= child.changed;
            }
            None => any_changed = true,
        }
    }
    if kept.is_empty() {
        return Ok(None);
    }
    if !any_changed {
        return Ok(Some(Pruned {
            node,
            count,
            changed: false,
        }));
    }

    // Re-emit the node's own dictionary. `/Count` is rewritten; `/Kids` is
    // replaced; every other entry, `/Parent` included, is copied as it was.
    let mut body = String::new();
    write_dict(&mut body, &dict, Some((&kept, count)))?;
    update
        .objects
        .push((node.obj_number, node.gen_number, body));
    Ok(Some(Pruned {
        node,
        count,
        changed: true,
    }))
}

fn write_name(out: &mut String, name: &[u8]) {
    out.push('/');
    for &b in name {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.') {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "#{b:02X}");
        }
    }
}

fn write_hex_string(out: &mut String, bytes: &[u8]) {
    out.push('<');
    for &b in bytes {
        let _ = write!(out, "{b:02X}");
    }
    out.push('>');
}

fn write_object(out: &mut String, value: &MaybeRef<Object<'_>>) -> Result<(), String> {
    match value {
        MaybeRef::Ref(r) => {
            let _ = write!(out, "{} {} R", r.obj_number, r.gen_number);
            Ok(())
        }
        MaybeRef::NotRef(object) => write_direct(out, object),
    }
}

fn write_direct(out: &mut String, object: &Object<'_>) -> Result<(), String> {
    match object {
        Object::Null(_) => out.push_str("null"),
        Object::Boolean(value) => out.push_str(if *value { "true" } else { "false" }),
        Object::Number(n) => {
            let value = n.as_f64();
            if value.fract() == 0.0 && value.abs() < 9.0e15 {
                let _ = write!(out, "{}", n.as_i64());
            } else {
                let _ = write!(out, "{value}");
            }
        }
        Object::String(s) => write_hex_string(out, s.as_bytes()),
        Object::Name(name) => write_name(out, name.as_ref()),
        Object::Array(array) => {
            out.push('[');
            for item in array.raw_iter() {
                out.push(' ');
                write_object(out, &item)?;
            }
            out.push_str(" ]");
        }
        Object::Dict(dict) => write_dict(out, dict, None)?,
        Object::Stream(_) => {
            return Err("a page-tree dictionary holds an unexpected stream".to_owned());
        }
    }
    Ok(())
}

/// Write a dictionary, optionally replacing `/Kids` and `/Count` with `new`.
fn write_dict(
    out: &mut String,
    dict: &Dict<'_>,
    new: Option<(&[ObjRef], usize)>,
) -> Result<(), String> {
    out.push_str("<<");
    for (key, value) in dict.entries() {
        if new.is_some() && matches!(key.as_ref(), b"Kids" | b"Count") {
            continue;
        }
        out.push(' ');
        write_name(out, key.as_ref());
        out.push(' ');
        write_object(out, &value)?;
    }
    if let Some((kids, count)) = new {
        out.push_str(" /Kids [");
        for kid in kids {
            let _ = write!(out, " {} {} R", kid.obj_number, kid.gen_number);
        }
        out.push_str(" ]");
        let _ = write!(out, " /Count {count}");
    }
    out.push_str(" >>");
    Ok(())
}

/// The trailer of the incremental update: the file's own trailer dictionary
/// with `/Prev` pointing at its cross-reference section.
///
/// Keeping the original dictionary keeps `/Size`, `/Root`, `/Info` and `/ID`
/// as the producer wrote them. A file whose latest cross-reference section is
/// a stream has no `trailer` keyword to copy, so its `/Size` is read from the
/// stream dictionary and the rest is rebuilt from the catalog reference.
fn updated_trailer(pdf: &[u8], root: ObjectIdentifier) -> Result<Vec<u8>, String> {
    let marker =
        rfind(pdf, b"startxref").ok_or_else(|| "the built PDF has no startxref".to_owned())?;
    let old_off = parse_uint(pdf, &mut (marker + b"startxref".len()))
        .ok_or_else(|| "the built PDF has an unreadable startxref".to_owned())?
        as usize;
    if old_off >= pdf.len() {
        return Err("the built PDF's startxref points past the end".to_owned());
    }
    let at = skip_ws(pdf, old_off);
    if pdf.get(at..).is_some_and(|b| b.starts_with(b"xref")) {
        let trailer_at = find(&pdf[at..marker], b"trailer", 0)
            .map(|rel| at + rel)
            .ok_or_else(|| "the built PDF's xref table has no trailer".to_owned())?;
        let dict_at = skip_ws(pdf, trailer_at + b"trailer".len());
        let (dict, _) = balanced_dict(pdf, dict_at)
            .ok_or_else(|| "the built PDF's trailer is not a dictionary".to_owned())?;
        if find(dict, b"/Size", 0).is_none() || find(dict, b"/Root", 0).is_none() {
            return Err("the built PDF's trailer has no /Size or /Root".to_owned());
        }
        if dict.len() < 2 || !dict.ends_with(b">>") {
            return Err("the built PDF's trailer is malformed".to_owned());
        }
        let mut out = dict[..dict.len() - 2].to_vec();
        out.extend_from_slice(format!(" /Prev {old_off} >>").as_bytes());
        return Ok(out);
    }
    // A cross-reference stream: `N G obj << … >> stream … endstream`.
    let mut i = at;
    let _num = parse_uint(pdf, &mut i)
        .ok_or_else(|| "the built PDF's xref stream has no object number".to_owned())?;
    let _gen = parse_uint(pdf, &mut i)
        .ok_or_else(|| "the built PDF's xref stream has no generation".to_owned())?;
    i = skip_ws(pdf, i);
    if !pdf.get(i..).is_some_and(|b| b.starts_with(b"obj")) {
        return Err("the built PDF's xref stream is malformed".to_owned());
    }
    i = skip_ws(pdf, i + 3);
    let (dict, _) = balanced_dict(pdf, i)
        .ok_or_else(|| "the built PDF's xref stream has no dictionary".to_owned())?;
    let size_at = find(dict, b"/Size", 0)
        .ok_or_else(|| "the built PDF's xref stream has no /Size".to_owned())?;
    let size = parse_uint(dict, &mut (size_at + b"/Size".len()))
        .ok_or_else(|| "the built PDF's xref stream /Size is unreadable".to_owned())?;
    Ok(format!(
        "<< /Size {size} /Root {} {} R /Prev {old_off} >>",
        root.obj_number, root.gen_number
    )
    .into_bytes())
}

/// Append the redefined objects, a new classic cross-reference section that
/// supersedes only those entries, and the trailer.
fn append_update(pdf: &[u8], objects: &[(i32, i32, String)], trailer: &[u8]) -> Vec<u8> {
    let mut out = pdf.to_vec();
    if !matches!(out.last(), Some(b'\n' | b'\r')) {
        out.push(b'\n');
    }
    let mut objects: Vec<&(i32, i32, String)> = objects.iter().collect();
    objects.sort_by_key(|(num, _, _)| *num);
    let mut offsets: Vec<(i32, i32, usize)> = Vec::with_capacity(objects.len());
    for (num, gen, body) in objects {
        let offset = out.len();
        out.extend_from_slice(format!("{num} {gen} obj\n{body}\nendobj\n").as_bytes());
        offsets.push((*num, *gen, offset));
    }
    let xref_off = out.len();
    out.extend_from_slice(b"xref\n");
    for (num, gen, offset) in offsets {
        out.extend_from_slice(format!("{num} 1\n{offset:010} {gen:05} n \n").as_bytes());
    }
    out.extend_from_slice(b"trailer\n");
    out.extend_from_slice(trailer);
    out.extend_from_slice(format!("\nstartxref\n{xref_off}\n%%EOF\n").as_bytes());
    out
}

fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if from > hay.len() || needle.is_empty() {
        return None;
    }
    hay[from..]
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|at| from + at)
}

fn rfind(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    (0..=hay.len() - needle.len())
        .rev()
        .find(|&i| &hay[i..i + needle.len()] == needle)
}

fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n' | b'\x0c' | b'\0')
}

fn skip_ws(pdf: &[u8], mut i: usize) -> usize {
    while i < pdf.len() && is_ws(pdf[i]) {
        i += 1;
    }
    i
}

fn parse_uint(pdf: &[u8], i: &mut usize) -> Option<u64> {
    let start = skip_ws(pdf, *i);
    let mut at = start;
    while at < pdf.len() && pdf[at].is_ascii_digit() {
        at += 1;
    }
    if at == start {
        return None;
    }
    let value = std::str::from_utf8(&pdf[start..at]).ok()?.parse().ok()?;
    *i = at;
    Some(value)
}

/// The dictionary starting at `at` and the offset just past its closing `>>`.
fn balanced_dict(pdf: &[u8], at: usize) -> Option<(&[u8], usize)> {
    let mut depth = 0usize;
    let mut i = at;
    while i + 1 < pdf.len() {
        if pdf[i] == b'<' && pdf[i + 1] == b'<' {
            depth += 1;
            i += 2;
        } else if pdf[i] == b'>' && pdf[i + 1] == b'>' {
            depth = depth.checked_sub(1)?;
            i += 2;
            if depth == 0 {
                return Some((&pdf[at..i], i));
            }
        } else {
            i += 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Assemble a classic-xref PDF from `(object number, body)` pairs.
    fn pdf_bytes(objects: &[(u32, &str)], root: u32) -> Vec<u8> {
        let max = objects.iter().map(|(n, _)| *n).max().unwrap_or(0);
        let mut out = b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec();
        let mut offsets = std::collections::HashMap::new();
        for (num, body) in objects {
            offsets.insert(*num, out.len());
            out.extend_from_slice(format!("{num} 0 obj\n{body}\nendobj\n").as_bytes());
        }
        let xref = out.len();
        out.extend_from_slice(format!("xref\n0 {}\n", max + 1).as_bytes());
        out.extend_from_slice(b"0000000000 65535 f \n");
        for num in 1..=max {
            match offsets.get(&num) {
                Some(&off) => {
                    out.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
                }
                None => out.extend_from_slice(b"0000000000 00000 f \n"),
            }
        }
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root {root} 0 R >>\nstartxref\n{xref}\n%%EOF\n",
                max + 1
            )
            .as_bytes(),
        );
        out
    }

    fn three_pages() -> Vec<u8> {
        pdf_bytes(
            &[
                (1, "<< /Type /Catalog /Pages 2 0 R >>"),
                (
                    2,
                    "<< /Type /Pages /Kids [3 0 R 4 0 R 5 0 R] /Count 3 \
                     /MediaBox [0 0 200 300] >>",
                ),
                (3, "<< /Type /Page /Parent 2 0 R /Annots [6 0 R] >>"),
                (4, "<< /Type /Page /Parent 2 0 R >>"),
                (5, "<< /Type /Page /Parent 2 0 R >>"),
                (6, "<< /Type /Annot /Subtype /Link /Rect [0 0 10 10] >>"),
            ],
            1,
        )
    }

    fn trimmed(pdf: &[u8], spec: &str) -> Result<Vec<u8>, String> {
        let selection = PageSelection::parse(spec)?;
        trim(pdf, &selection)
    }

    fn page_count(pdf: &[u8]) -> usize {
        Pdf::new(pdf.to_vec()).unwrap().pages().len()
    }

    #[test]
    fn a_range_keeps_only_the_pages_it_names() {
        let full = three_pages();
        for (spec, want) in [
            ("2", vec![2usize]),
            ("1,3", vec![1, 3]),
            ("3,1", vec![1, 3]),
            ("2-3", vec![2, 3]),
            ("-2", vec![1, 2]),
            ("2-", vec![2, 3]),
            ("1,,3", vec![1, 3]),
        ] {
            let out = trimmed(&full, spec).unwrap_or_else(|e| panic!("{spec:?}: {e}"));
            assert_eq!(page_count(&out), want.len(), "{spec:?}");
            let doc = Pdf::new(out).unwrap();
            let pages = doc.pages();
            // The pages kept are the original ones: page 1 still carries its
            // annotation, and every page inherits the root MediaBox.
            for (i, page) in pages.iter().enumerate() {
                assert_eq!(page.base_dimensions(), (200.0, 300.0), "{spec:?} page {i}");
            }
            if want.contains(&1) {
                assert!(
                    pages[0].raw().get::<Array>("Annots").is_some(),
                    "{spec:?} dropped page 1's annotation"
                );
            }
        }
    }

    #[test]
    fn a_spec_that_keeps_every_page_returns_the_file_untouched() {
        let full = three_pages();
        assert_eq!(trimmed(&full, "").unwrap(), full);
        assert_eq!(trimmed(&full, "   ").unwrap(), full);
        assert_eq!(trimmed(&full, "1-").unwrap(), full);
        assert_eq!(trimmed(&full, "1-9").unwrap(), full);
        assert_eq!(trimmed(&full, "1,2,3").unwrap(), full);
    }

    #[test]
    fn a_spec_the_typst_route_refuses_is_refused_with_the_same_words() {
        for spec in ["0", "0-5", "9-2", "x", "-"] {
            let typst = page_ranges_for_export(&parse_page_spec(spec)).unwrap_err();
            let here = PageSelection::parse(spec).unwrap_err();
            assert_eq!(here, typst, "{spec:?}");
        }
    }

    #[test]
    fn a_range_past_the_document_is_an_error_not_the_whole_file() {
        let full = three_pages();
        let err = trimmed(&full, "5-9").unwrap_err();
        assert!(err.contains("no page"), "{err}");
        assert!(PageSelection::parse("1,x").unwrap().includes(1));
    }

    #[test]
    fn a_nested_page_tree_keeps_parent_and_inherited_attributes() {
        let full = pdf_bytes(
            &[
                (1, "<< /Type /Catalog /Pages 2 0 R >>"),
                (
                    2,
                    "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 3 /MediaBox [0 0 200 300] >>",
                ),
                (
                    3,
                    "<< /Type /Pages /Parent 2 0 R /Kids [5 0 R 6 0 R] /Count 2 >>",
                ),
                (4, "<< /Type /Pages /Parent 2 0 R /Kids [7 0 R] /Count 1 >>"),
                (5, "<< /Type /Page /Parent 3 0 R >>"),
                (6, "<< /Type /Page /Parent 3 0 R >>"),
                (7, "<< /Type /Page /Parent 4 0 R >>"),
            ],
            1,
        );
        assert_eq!(page_count(&full), 3);
        // Page 2 is the second leaf under node 3: node 3 stays with one kid,
        // node 4 goes, and the root points straight at node 3.
        let out = trimmed(&full, "2").unwrap();
        let tail = out[full.len()..].to_vec();
        let doc = Pdf::new(out).unwrap();
        assert_eq!(doc.pages().len(), 1);
        assert_eq!(doc.pages()[0].base_dimensions(), (200.0, 300.0));
        assert!(
            tail.starts_with(b"2 0 obj"),
            "the root was not redefined first"
        );
        assert!(
            find(&tail, b"\n3 0 obj\n", 0).is_some(),
            "node 3 was not redefined"
        );
        assert!(
            find(&tail, b"4 0 obj", 0).is_none(),
            "dropped node 4 was redefined"
        );
        drop(doc);
    }

    #[test]
    fn a_real_three_page_pdf_trims_and_still_renders() {
        let compiled = crate::compile_parts(
            "שלום\n#מעבר_עמוד\nעולם\n#מעבר_עמוד\nסוף",
            &crate::DocConfig::default(),
            &crate::assets::Assets::default(),
            crate::Wants {
                pdf: true,
                ..Default::default()
            },
            &Default::default(),
        );
        let full = compiled.pdf.expect("three-page PDF");
        assert_eq!(page_count(&full), 3);
        let out = trimmed(&full, "2").expect("trim");
        assert_eq!(page_count(&out), 1);
        let svg = crate::pdfsvg::pages_svg(&out).expect("trimmed PDF renders");
        assert_eq!(svg.len(), 1);
        assert!(svg[0].contains("<svg"), "empty page render");
        assert_eq!(crate::pdftext::duplicate_cluster_glyphs(&out), 0);
    }
}
