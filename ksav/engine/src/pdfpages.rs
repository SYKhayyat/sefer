//! Selecting the pages of a TeX engine's PDF for a `pdf_pages` export (#121).
//!
//! The Typst route asks Typst's own PDF writer for a subset of pages
//! (`layout::pdf_options`). LuaLaTeX and ConTeXt have no such switch, so the
//! built PDF is rewritten here: a fresh PDF is written containing the selected
//! page objects and only the objects they reach. The original bytes are not
//! appended to or used as a base, so an excluded page's content cannot be
//! recovered by truncating the file.
//!
//! The input may use a classic cross-reference table or a cross-reference
//! stream, and objects may live in object streams — what recent LuaLaTeX
//! writes. Objects are copied out of object streams as ordinary indirect
//! objects, so the result needs neither xref streams nor object streams.
//! Anything this pass cannot faithfully handle (an encrypted file, a page tree
//! that does not name its children by reference, a kept object that points at
//! an excluded page) is refused with a plain message instead of producing a
//! half-working file.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::io::Write as _;
use std::ops::RangeInclusive;

use hayro_svg::hayro_syntax::object::dict::Dict;
use hayro_svg::hayro_syntax::object::{Array, MaybeRef, Name, Object, ObjectIdentifier, Stream};
use hayro_svg::hayro_syntax::{LoadPdfError, Pdf};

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

    /// Whether this selection names every page, so no rewriting is needed.
    fn unrestricted(&self) -> bool {
        self.ranges.is_none()
    }
}

/// Rewrite `pdf` so it holds only the selected pages and what they reach.
///
/// Returns the bytes unchanged when the spec names every page, or when every
/// page in the document happens to be selected.
pub(crate) fn trim(pdf: &[u8], selection: &PageSelection) -> Result<Vec<u8>, String> {
    if selection.unrestricted() {
        return Ok(pdf.to_vec());
    }
    refuse_encrypted(pdf)?;
    let doc = Pdf::new(pdf.to_vec()).map_err(|e| match e {
        LoadPdfError::Decryption(_) => {
            "the built PDF is encrypted; a page range cannot be exported from it".to_owned()
        }
        LoadPdfError::Invalid => "the built PDF could not be read as a PDF".to_owned(),
    })?;

    let root = doc.xref().root_id();
    let catalog = doc
        .xref()
        .get::<Dict<'_>>(root)
        .ok_or_else(|| "the built PDF has no catalog".to_owned())?;
    let pages_root: ObjectIdentifier = catalog
        .get_ref("Pages")
        .ok_or_else(|| "the built PDF has no page tree".to_owned())?
        .into();

    let mut page_tree_nodes = HashSet::new();
    let mut all_pages: Vec<(ObjectIdentifier, Vec<ObjectIdentifier>)> = Vec::new();
    let mut seen = HashSet::new();
    walk_pages(
        &doc,
        pages_root,
        &mut Vec::new(),
        &mut page_tree_nodes,
        &mut all_pages,
        &mut seen,
    )?;
    let total = all_pages.len();
    if total == 0 {
        return Err("the built PDF has no pages".to_owned());
    }

    let mut selected = Vec::new();
    let mut selected_ids = HashSet::new();
    let mut ancestors = HashMap::new();
    let mut all_page_ids = HashSet::new();
    for (index, (id, parents)) in all_pages.into_iter().enumerate() {
        all_page_ids.insert(id);
        if selection.includes(index + 1) {
            selected.push(id);
            selected_ids.insert(id);
            ancestors.insert(id, parents);
        }
    }
    if selected.is_empty() {
        return Err(format!(
            "pdf_pages named no page in this {total}-page document"
        ));
    }
    if selected.len() == total {
        return Ok(pdf.to_vec());
    }

    let mut reachable: HashSet<ObjectIdentifier> = selected_ids.clone();
    let mut queue: VecDeque<ObjectIdentifier> = selected.iter().copied().collect();

    // Keep the document information dictionary when the file has one; it
    // rarely reaches a page, and if it does the same page check refuses it.
    let trailer = latest_trailer_dict(pdf);
    let info = trailer.and_then(|d| ref_after(d, b"Info"));
    if let Some(info) = info {
        if reachable.insert(info) {
            queue.push_back(info);
        }
    }

    while let Some(id) = queue.pop_front() {
        if page_tree_nodes.contains(&id) {
            return Err(
                "the page range cannot be applied: a kept object points at the old page tree"
                    .to_owned(),
            );
        }
        if all_page_ids.contains(&id) && !selected_ids.contains(&id) {
            return Err(
                "the page range cannot be applied: a kept page links to a page outside the range"
                    .to_owned(),
            );
        }
        let object = doc.xref().get::<Object<'_>>(id).ok_or_else(|| {
            format!(
                "the built PDF refers to object {} it does not contain",
                id.obj_number
            )
        })?;
        let mut refs = Vec::new();
        if selected_ids.contains(&id) {
            collect_page_refs(
                &doc,
                &object,
                &id,
                ancestors.get(&id).map(Vec::as_slice).unwrap_or(&[]),
                &mut refs,
            )?;
        } else {
            collect_object_refs(&object, &mut refs)?;
        }
        for reference in refs {
            if page_tree_nodes.contains(&reference) {
                return Err(
                    "the page range cannot be applied: a kept object points at the old page tree"
                        .to_owned(),
                );
            }
            if all_page_ids.contains(&reference) && !selected_ids.contains(&reference) {
                return Err(
                    "the page range cannot be applied: a kept page links to a page outside the range"
                        .to_owned(),
                );
            }
            if reachable.insert(reference) {
                queue.push_back(reference);
            }
        }
    }

    write_fresh(
        &doc, root, pages_root, &selected, &ancestors, &reachable, info,
    )
}

/// The latest trailer dictionary (a classic trailer or an xref stream dict).
fn latest_trailer_dict(pdf: &[u8]) -> Option<&[u8]> {
    let at = rfind(pdf, b"startxref")?;
    let mut i = at + b"startxref".len();
    let off = parse_uint(pdf, &mut i)? as usize;
    if off >= pdf.len() {
        return None;
    }
    let at = skip_ws(pdf, off);
    if pdf.get(at..)?.starts_with(b"xref") {
        let trailer = find(&pdf[at..], b"trailer", 0).map(|rel| at + rel)?;
        let dict_at = skip_ws(pdf, trailer + b"trailer".len());
        return balanced_dict(pdf, dict_at).map(|(dict, _)| dict);
    }
    let mut i = at;
    parse_uint(pdf, &mut i)?;
    parse_uint(pdf, &mut i)?;
    i = skip_ws(pdf, i);
    if !pdf.get(i..)?.starts_with(b"obj") {
        return None;
    }
    i = skip_ws(pdf, i + 3);
    balanced_dict(pdf, i).map(|(dict, _)| dict)
}

fn refuse_encrypted(pdf: &[u8]) -> Result<(), String> {
    if let Some(dict) = latest_trailer_dict(pdf) {
        if has_key(dict, b"Encrypt") {
            return Err(
                "the built PDF is encrypted; a page range cannot be exported from it".to_owned(),
            );
        }
    }
    Ok(())
}

fn has_key(dict: &[u8], key: &[u8]) -> bool {
    let mut needle = Vec::with_capacity(key.len() + 1);
    needle.push(b'/');
    needle.extend_from_slice(key);
    let mut from = 0;
    while let Some(at) = find(dict, &needle, from) {
        let next = at + needle.len();
        if dict.get(next).is_none_or(|b| {
            b.is_ascii_whitespace() || matches!(b, b'<' | b'>' | b'[' | b']' | b'/' | b'(')
        }) {
            return true;
        }
        from = next;
    }
    false
}

/// The `N G R` reference after a dictionary key.
fn ref_after(dict: &[u8], key: &[u8]) -> Option<ObjectIdentifier> {
    let mut needle = Vec::with_capacity(key.len() + 1);
    needle.push(b'/');
    needle.extend_from_slice(key);
    let at = find(dict, &needle, 0)?;
    let mut i = at + needle.len();
    i = skip_ws(dict, i);
    let num = parse_uint(dict, &mut i)? as i32;
    i = skip_ws(dict, i);
    let gen = parse_uint(dict, &mut i)? as i32;
    i = skip_ws(dict, i);
    if dict.get(i) == Some(&b'R') {
        Some(ObjectIdentifier::new(num, gen))
    } else {
        None
    }
}

/// Walk the old page tree in page order, recording each page's id and the
/// `/Pages` ancestors whose inheritable entries it uses.
fn walk_pages(
    doc: &Pdf,
    node: ObjectIdentifier,
    ancestors: &mut Vec<ObjectIdentifier>,
    tree_nodes: &mut HashSet<ObjectIdentifier>,
    pages: &mut Vec<(ObjectIdentifier, Vec<ObjectIdentifier>)>,
    seen: &mut HashSet<ObjectIdentifier>,
) -> Result<(), String> {
    if !seen.insert(node) {
        return Err("the built PDF's page tree loops".to_owned());
    }
    let dict = doc
        .xref()
        .get::<Dict<'_>>(node)
        .ok_or_else(|| format!("page-tree object {} is missing", node.obj_number))?;
    let kind = dict.get::<Name<'_>>("Type");
    let is_pages = kind.as_deref() == Some(b"Pages".as_slice())
        || (kind.is_none() && dict.contains_key("Kids"));
    if is_pages {
        tree_nodes.insert(node);
        let kids = dict
            .get::<Array<'_>>("Kids")
            .ok_or_else(|| format!("page-tree object {} has no /Kids", node.obj_number))?;
        ancestors.push(node);
        for item in kids.raw_iter() {
            let MaybeRef::Ref(kid) = item else {
                return Err(format!(
                    "page-tree object {} holds a page directly, which cannot be trimmed",
                    node.obj_number
                ));
            };
            walk_pages(doc, kid.into(), ancestors, tree_nodes, pages, seen)?;
        }
        ancestors.pop();
    } else {
        pages.push((node, ancestors.clone()));
    }
    Ok(())
}

fn collect_object_refs(object: &Object<'_>, out: &mut Vec<ObjectIdentifier>) -> Result<(), String> {
    match object {
        Object::Dict(dict) => collect_dict_refs(dict, None, out),
        Object::Array(array) => collect_array_refs(array, out),
        Object::Stream(stream) => collect_stream_refs(stream, out),
        _ => Ok(()),
    }
}

fn collect_maybe_refs(
    value: &MaybeRef<Object<'_>>,
    out: &mut Vec<ObjectIdentifier>,
) -> Result<(), String> {
    match value {
        MaybeRef::Ref(r) => {
            out.push((*r).into());
            Ok(())
        }
        MaybeRef::NotRef(object) => collect_object_refs(object, out),
    }
}

fn collect_array_refs(array: &Array<'_>, out: &mut Vec<ObjectIdentifier>) -> Result<(), String> {
    for item in array.raw_iter() {
        collect_maybe_refs(&item, out)?;
    }
    Ok(())
}

fn collect_dict_refs(
    dict: &Dict<'_>,
    skip: Option<&[u8]>,
    out: &mut Vec<ObjectIdentifier>,
) -> Result<(), String> {
    for (key, value) in dict.entries() {
        if skip.is_some_and(|k| key.as_ref() == k) {
            continue;
        }
        collect_maybe_refs(&value, out)?;
    }
    Ok(())
}

fn collect_stream_refs(stream: &Stream<'_>, out: &mut Vec<ObjectIdentifier>) -> Result<(), String> {
    // `/Length` is rewritten as a direct number in the fresh file.
    collect_dict_refs(stream.dict(), Some(b"Length"), out)
}

const INHERITABLE: [&[u8]; 4] = [b"Resources", b"MediaBox", b"CropBox", b"Rotate"];

fn inherited_value<'a>(
    doc: &'a Pdf,
    page: &Dict<'a>,
    ancestors: &[ObjectIdentifier],
    key: &[u8],
) -> Option<MaybeRef<Object<'a>>> {
    if page.contains_key(key) {
        return None;
    }
    for id in ancestors.iter().rev() {
        if let Some(dict) = doc.xref().get::<Dict<'a>>(*id) {
            if let Some(value) = dict.get_raw::<Object<'a>>(key) {
                return Some(value);
            }
        }
    }
    None
}

fn collect_page_refs(
    doc: &Pdf,
    object: &Object<'_>,
    id: &ObjectIdentifier,
    ancestors: &[ObjectIdentifier],
    out: &mut Vec<ObjectIdentifier>,
) -> Result<(), String> {
    let Object::Dict(page) = object else {
        return Err(format!(
            "page-tree object {} is not a page dictionary",
            id.obj_number
        ));
    };
    collect_dict_refs(page, Some(b"Parent"), out)?;
    for key in INHERITABLE {
        if let Some(value) = inherited_value(doc, page, ancestors, key) {
            collect_maybe_refs(&value, out)?;
        }
    }
    Ok(())
}

/// Write a new PDF containing the selected pages and the reachable objects.
fn write_fresh(
    doc: &Pdf,
    root: ObjectIdentifier,
    pages_root: ObjectIdentifier,
    selected: &[ObjectIdentifier],
    ancestors: &HashMap<ObjectIdentifier, Vec<ObjectIdentifier>>,
    reachable: &HashSet<ObjectIdentifier>,
    info: Option<ObjectIdentifier>,
) -> Result<Vec<u8>, String> {
    let mut objects: BTreeMap<i32, (i32, Vec<u8>)> = BTreeMap::new();
    let mut put = |id: ObjectIdentifier, body: Vec<u8>| -> Result<(), String> {
        if objects.contains_key(&id.obj_number) {
            return Err(format!(
                "the built PDF uses object number {} twice",
                id.obj_number
            ));
        }
        objects.insert(id.obj_number, (id.gen_number, body));
        Ok(())
    };

    // The new catalog: only the page tree it now owns. Outlines, names and
    // other document-level tables can point at excluded pages, so they are
    // left behind rather than copied and risked.
    let mut catalog = Vec::new();
    catalog.extend_from_slice(b"<< /Type /Catalog /Pages ");
    let _ = write!(
        catalog,
        "{} {} R >>",
        pages_root.obj_number, pages_root.gen_number
    );
    put(root, catalog)?;

    // The new root page tree is flat; inheritable entries are copied onto each
    // page below so nothing is lost when old intermediate nodes are dropped.
    let mut tree = Vec::new();
    tree.extend_from_slice(b"<< /Type /Pages /Kids [");
    for id in selected {
        let _ = write!(tree, " {} {} R", id.obj_number, id.gen_number);
    }
    tree.extend_from_slice(b" ] /Count ");
    let _ = write!(tree, "{}", selected.len());
    tree.extend_from_slice(b" >>");
    put(pages_root, tree)?;

    let selected_set: HashSet<ObjectIdentifier> = selected.iter().copied().collect();
    let mut ordered: Vec<ObjectIdentifier> = reachable.iter().copied().collect();
    ordered.sort_by_key(|id| id.obj_number);

    for id in ordered {
        if id == root || id == pages_root {
            continue;
        }
        let object = doc.xref().get::<Object<'_>>(id).ok_or_else(|| {
            format!(
                "the built PDF refers to object {} it does not contain",
                id.obj_number
            )
        })?;
        let mut body = Vec::new();
        if selected_set.contains(&id) {
            write_page(
                &mut body,
                &object,
                &id,
                ancestors.get(&id).map(Vec::as_slice).unwrap_or(&[]),
                doc,
                pages_root,
            )?;
        } else {
            write_direct(&mut body, &object)?;
        }
        put(id, body)?;
    }

    let max = objects.keys().next_back().copied().unwrap_or(0);
    let mut out = Vec::new();
    out.extend_from_slice(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets: Vec<Option<(usize, i32)>> = vec![None; (max + 1) as usize];
    for (num, (gen, body)) in &objects {
        let offset = out.len();
        let _ = writeln!(out, "{num} {gen} obj");
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
        offsets[*num as usize] = Some((offset, *gen));
    }
    let xref_off = out.len();
    let _ = write!(out, "xref\n0 {}\n", max + 1);
    out.extend_from_slice(b"0000000000 65535 f \n");
    for entry in offsets.iter().skip(1) {
        match entry {
            Some((offset, gen)) => {
                let line = format!("{offset:010} {gen:05} n \n");
                out.extend_from_slice(line.as_bytes());
            }
            None => out.extend_from_slice(b"0000000000 65535 f \n"),
        }
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {} /Root {} {} R",
        max + 1,
        root.obj_number,
        root.gen_number
    );
    if let Some(info) = info {
        if objects.contains_key(&info.obj_number) {
            let _ = write!(out, " /Info {} {} R", info.obj_number, info.gen_number);
        }
    }
    out.extend_from_slice(b" >>\nstartxref\n");
    let _ = write!(out, "{xref_off}\n%%EOF\n");
    Ok(out)
}

fn write_page(
    out: &mut Vec<u8>,
    object: &Object<'_>,
    id: &ObjectIdentifier,
    ancestors: &[ObjectIdentifier],
    doc: &Pdf,
    pages_root: ObjectIdentifier,
) -> Result<(), String> {
    let Object::Dict(dict) = object else {
        return Err(format!(
            "page-tree object {} is not a page dictionary",
            id.obj_number
        ));
    };
    out.extend_from_slice(b"<<");
    for (key, value) in dict.entries() {
        if key.as_ref() == b"Parent" {
            continue;
        }
        out.push(b' ');
        write_name(out, key.as_ref());
        out.push(b' ');
        write_maybe(out, &value)?;
    }
    for key in INHERITABLE {
        if let Some(value) = inherited_value(doc, dict, ancestors, key) {
            out.push(b' ');
            write_name(out, key);
            out.push(b' ');
            write_maybe(out, &value)?;
        }
    }
    let _ = write!(
        out,
        " /Parent {} {} R >>",
        pages_root.obj_number, pages_root.gen_number
    );
    Ok(())
}

fn write_name(out: &mut Vec<u8>, name: &[u8]) {
    out.push(b'/');
    for &b in name {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.') {
            out.push(b);
        } else {
            let _ = write!(out, "#{b:02X}");
        }
    }
}

fn write_hex_string(out: &mut Vec<u8>, bytes: &[u8]) {
    out.push(b'<');
    for &b in bytes {
        let _ = write!(out, "{b:02X}");
    }
    out.push(b'>');
}

fn write_maybe(out: &mut Vec<u8>, value: &MaybeRef<Object<'_>>) -> Result<(), String> {
    match value {
        MaybeRef::Ref(r) => {
            let _ = write!(out, "{} {} R", r.obj_number, r.gen_number);
            Ok(())
        }
        MaybeRef::NotRef(object) => write_direct(out, object),
    }
}

fn write_direct(out: &mut Vec<u8>, object: &Object<'_>) -> Result<(), String> {
    match object {
        Object::Null(_) => out.extend_from_slice(b"null"),
        Object::Boolean(value) => out.extend_from_slice(if *value { b"true" } else { b"false" }),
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
            out.push(b'[');
            for item in array.raw_iter() {
                out.push(b' ');
                write_maybe(out, &item)?;
            }
            out.extend_from_slice(b" ]");
        }
        Object::Dict(dict) => write_dict(out, dict, &[])?,
        Object::Stream(stream) => write_stream(out, stream)?,
    }
    Ok(())
}

fn write_dict(out: &mut Vec<u8>, dict: &Dict<'_>, skip: &[&[u8]]) -> Result<(), String> {
    out.extend_from_slice(b"<<");
    for (key, value) in dict.entries() {
        if skip.iter().any(|k| key.as_ref() == *k) {
            continue;
        }
        out.push(b' ');
        write_name(out, key.as_ref());
        out.push(b' ');
        write_maybe(out, &value)?;
    }
    out.extend_from_slice(b" >>");
    Ok(())
}

fn write_stream(out: &mut Vec<u8>, stream: &Stream<'_>) -> Result<(), String> {
    let data = stream.raw_data();
    write_dict(out, stream.dict(), &[b"Length"])?;
    let _ = write!(out, " /Length {}\nstream\n", data.len());
    out.extend_from_slice(&data);
    out.extend_from_slice(b"\nendstream");
    Ok(())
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
    use flate2::read::ZlibDecoder;
    use flate2::write::ZlibEncoder;
    use flate2::Compression;
    use std::fmt::Write as _;
    use std::io::{Read, Write};

    fn inflate(data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let _ = ZlibDecoder::new(data).read_to_end(&mut out);
        out
    }

    fn deflate(data: &[u8]) -> Vec<u8> {
        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
        enc.write_all(data).unwrap();
        enc.finish().unwrap()
    }

    fn write_obj(out: &mut Vec<u8>, offsets: &mut HashMap<i32, usize>, num: i32, body: &[u8]) {
        let off = out.len();
        let _ = writeln!(out, "{num} 0 obj");
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
        offsets.insert(num, off);
    }

    /// A small PDF built the way recent LuaLaTeX writes one: a cross-reference
    /// stream, catalog/pages in an object stream, and Flate content streams.
    fn synthetic_pdf() -> Vec<u8> {
        let content = |marker: &str| deflate(format!("BT /F1 12 Tf ({marker}) Tj ET").as_bytes());
        let streams: [(i32, Vec<u8>); 3] = [
            (6, content("PAGE-ONE-VISIBLE")),
            (7, content("PAGE-TWO-SECRET")),
            (8, content("PAGE-THREE-VISIBLE")),
        ];

        let compressed: Vec<(i32, Vec<u8>)> = vec![
            (1, b"<< /Type /Catalog /Pages 2 0 R >>".to_vec()),
            (
                2,
                b"<< /Type /Pages /Kids [3 0 R 4 0 R 5 0 R] /Count 3 /MediaBox [0 0 200 200] >>"
                    .to_vec(),
            ),
            (
                4,
                b"<< /Type /Page /Parent 2 0 R /Contents 7 0 R >>".to_vec(),
            ),
            (
                5,
                b"<< /Type /Page /Parent 2 0 R /Contents 8 0 R >>".to_vec(),
            ),
        ];
        let mut header = String::new();
        let mut body = Vec::new();
        for (num, bytes) in &compressed {
            let _ = write!(header, "{num} {} ", body.len());
            body.extend_from_slice(bytes);
            body.push(b' ');
        }
        let first = header.len();
        let mut all = header.into_bytes();
        all.extend_from_slice(&body);
        let os_data = deflate(&all);

        let mut out = Vec::new();
        out.extend_from_slice(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n");
        let mut offsets = HashMap::new();

        write_obj(
            &mut out,
            &mut offsets,
            3,
            b"<< /Type /Page /Parent 2 0 R /Contents 6 0 R >>",
        );
        for (num, data) in &streams {
            let dict = format!("<< /Filter /FlateDecode /Length {} >>", data.len());
            let mut body = Vec::new();
            body.extend_from_slice(dict.as_bytes());
            body.extend_from_slice(b"\nstream\n");
            body.extend_from_slice(data);
            body.extend_from_slice(b"\nendstream");
            write_obj(&mut out, &mut offsets, *num, &body);
        }
        let os_dict = format!(
            "<< /Type /ObjStm /N {} /First {} /Filter /FlateDecode /Length {} >>",
            compressed.len(),
            first,
            os_data.len()
        );
        let mut objstm = Vec::new();
        objstm.extend_from_slice(os_dict.as_bytes());
        objstm.extend_from_slice(b"\nstream\n");
        objstm.extend_from_slice(&os_data);
        objstm.extend_from_slice(b"\nendstream");
        write_obj(&mut out, &mut offsets, 9, &objstm);

        // Cross-reference stream object 10 with /W [1 4 2].
        let size = 11usize;
        let mut xref = Vec::new();
        let off10 = out.len();
        offsets.insert(10, off10);
        for num in 0..size {
            let (kind, field2, field3) = match num {
                0 => (0u8, 0u32, 65535u16),
                1 => (2, 9, 0),
                2 => (2, 9, 1),
                3 => (1, offsets[&3] as u32, 0),
                4 => (2, 9, 2),
                5 => (2, 9, 3),
                6 => (1, offsets[&6] as u32, 0),
                7 => (1, offsets[&7] as u32, 0),
                8 => (1, offsets[&8] as u32, 0),
                9 => (1, offsets[&9] as u32, 0),
                10 => (1, off10 as u32, 0),
                _ => unreachable!(),
            };
            xref.push(kind);
            xref.extend_from_slice(&field2.to_be_bytes());
            xref.extend_from_slice(&field3.to_be_bytes());
        }
        let xref_data = deflate(&xref);
        let xref_dict = format!(
            "<< /Type /XRef /Size {size} /Root 1 0 R /W [1 4 2] /Filter /FlateDecode /Length {} >>",
            xref_data.len()
        );
        let _ = write!(out, "10 0 obj\n{xref_dict}\nstream\n");
        out.extend_from_slice(&xref_data);
        out.extend_from_slice(b"\nendstream\nendobj\n");
        let _ = write!(out, "startxref\n{off10}\n%%EOF\n");
        out
    }

    /// Every stream's raw and decompressed bytes, for the "not present" check.
    fn streams(pdf: &[u8]) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        let mut at = 0;
        while let Some(s) = find(pdf, b"stream", at) {
            let start = if pdf.get(s + 6) == Some(&b'\r') {
                s + 8
            } else if pdf.get(s + 6) == Some(&b'\n') {
                s + 7
            } else {
                at = s + 6;
                continue;
            };
            let Some(e) = find(pdf, b"endstream", start) else {
                break;
            };
            let raw = pdf[start..e].strip_suffix(b"\n").unwrap_or(&pdf[start..e]);
            out.push(raw.to_vec());
            out.push(inflate(raw));
            at = e + b"endstream".len();
        }
        out
    }

    fn contains(hay: &[u8], needle: &[u8]) -> bool {
        find(hay, needle, 0).is_some()
    }

    #[test]
    fn excluded_page_content_is_not_in_the_output_at_all() {
        let source = synthetic_pdf();
        let out = trim(&source, &PageSelection::parse("1,3").unwrap()).unwrap();
        assert!(out.starts_with(b"%PDF"));
        assert!(!contains(&out, b"PAGE-TWO-SECRET"));
        for data in streams(&out) {
            assert!(
                !contains(&data, b"PAGE-TWO-SECRET"),
                "excluded text survived in a stream"
            );
        }
        let mut found1 = false;
        let mut found3 = false;
        for data in streams(&out) {
            if contains(&data, b"PAGE-ONE-VISIBLE") {
                found1 = true;
            }
            if contains(&data, b"PAGE-THREE-VISIBLE") {
                found3 = true;
            }
        }
        assert!(found1 && found3, "kept pages' content is present");
        let doc = Pdf::new(out.clone()).expect("fresh PDF reads");
        assert_eq!(doc.pages().len(), 2);
        assert!(!contains(&out, b"/ObjStm"));
        assert!(!contains(&out, b"/XRef"));
    }

    #[test]
    fn an_encrypted_file_is_refused_plainly() {
        let mut source = synthetic_pdf();
        let at = find(&source, b"/Type /XRef", 0).unwrap();
        let enc = b"/Encrypt 99 0 R ";
        source.splice(at..at, enc.iter().copied());
        let err = trim(&source, &PageSelection::parse("1").unwrap()).unwrap_err();
        assert!(err.contains("encrypted"), "{err}");
    }

    #[test]
    fn a_range_naming_no_page_is_refused() {
        let source = synthetic_pdf();
        let err = trim(&source, &PageSelection::parse("9").unwrap()).unwrap_err();
        assert!(err.contains("no page in this 3-page document"), "{err}");
    }

    #[test]
    fn naming_every_page_returns_the_file_unchanged() {
        let source = synthetic_pdf();
        assert_eq!(
            trim(&source, &PageSelection::parse("1-3").unwrap()).unwrap(),
            source
        );
        assert_eq!(
            trim(&source, &PageSelection::parse("").unwrap()).unwrap(),
            source
        );
    }

    /// A two-page PDF with a classic cross-reference table.
    fn classic_pdf(link_to_second: bool) -> Vec<u8> {
        let contents = [(5, "CLASSIC-ONE-VISIBLE"), (6, "CLASSIC-TWO-SECRET")];
        let mut out = Vec::new();
        out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
        let mut offsets = HashMap::new();
        let mut add = |out: &mut Vec<u8>, num: i32, body: &[u8]| {
            offsets.insert(num, out.len());
            let _ = writeln!(out, "{num} 0 obj");
            out.extend_from_slice(body);
            out.extend_from_slice(
                b"
endobj
",
            );
        };
        add(&mut out, 1, b"<< /Type /Catalog /Pages 2 0 R >>");
        add(
            &mut out,
            2,
            b"<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>",
        );
        let annots = if link_to_second {
            b" /Annots [7 0 R]".as_slice()
        } else {
            b"".as_slice()
        };
        let mut page1 =
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Contents 5 0 R".to_vec();
        page1.extend_from_slice(annots);
        page1.extend_from_slice(b" >>");
        add(&mut out, 3, &page1);
        add(
            &mut out,
            4,
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Contents 6 0 R >>",
        );
        for (num, marker) in contents {
            let text = format!("BT /F1 12 Tf ({marker}) Tj ET");
            let body = format!(
                "<< /Filter /FlateDecode /Length {} >>
stream
",
                deflate(text.as_bytes()).len()
            );
            let mut whole = body.into_bytes();
            whole.extend_from_slice(&deflate(text.as_bytes()));
            whole.extend_from_slice(
                b"
endstream",
            );
            add(&mut out, num, &whole);
        }
        if link_to_second {
            add(
                &mut out,
                7,
                b"<< /Type /Annot /Subtype /Link /Rect [0 0 10 10] /Dest [4 0 R /Fit] >>",
            );
        }
        let xref = out.len();
        let max = if link_to_second { 7 } else { 6 };
        let _ = write!(
            out,
            "xref
0 {}
0000000000 65535 f 
",
            max + 1
        );
        for num in 1..=max {
            let _ = writeln!(out, "{:010} 00000 n ", offsets[&num]);
        }
        let _ = write!(
            out,
            "trailer
<< /Size {} /Root 1 0 R >>
startxref
{xref}
%%EOF
",
            max + 1
        );
        out
    }

    #[test]
    fn a_classic_xref_table_is_rewritten_fresh_too() {
        let source = classic_pdf(false);
        let out = trim(&source, &PageSelection::parse("1").unwrap()).unwrap();
        assert!(!contains(&out, b"CLASSIC-TWO-SECRET"));
        for data in streams(&out) {
            assert!(!contains(&data, b"CLASSIC-TWO-SECRET"));
        }
        let mut found = false;
        for data in streams(&out) {
            if contains(&data, b"CLASSIC-ONE-VISIBLE") {
                found = true;
            }
        }
        assert!(found);
        let doc = Pdf::new(out).expect("fresh PDF reads");
        assert_eq!(doc.pages().len(), 1);
    }

    #[test]
    fn a_kept_page_linking_to_an_excluded_page_is_refused() {
        let source = classic_pdf(true);
        let err = trim(&source, &PageSelection::parse("1").unwrap()).unwrap_err();
        assert!(err.contains("links to a page outside the range"), "{err}");
    }
}
