#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use std::io::{Cursor, Write};
use std::path::PathBuf;

fn leb_u32(mut n: u32) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let byte = (n & 0x7f) as u8;
        n >>= 7;
        if n == 0 {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
    out
}

fn leb_i32(n: i32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut value = n;
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        let done = (value == 0 && byte & 0x40 == 0) || (value == -1 && byte & 0x40 != 0);
        if done {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
    out
}

fn section(id: u8, body: &[u8]) -> Vec<u8> {
    let mut out = vec![id];
    out.extend(leb_u32(body.len() as u32));
    out.extend_from_slice(body);
    out
}

fn encode_vec(items: &[Vec<u8>]) -> Vec<u8> {
    let mut out = leb_u32(items.len() as u32);
    for item in items {
        out.extend_from_slice(item);
    }
    out
}

fn string(text: &str) -> Vec<u8> {
    let mut out = leb_u32(text.len() as u32);
    out.extend_from_slice(text.as_bytes());
    out
}

/// A one-function module with a `run` handler, `memory` export and data at
/// offset 0.
struct Wasm {
    imports: Vec<(&'static str, &'static str, u32)>,
    body: Vec<u8>,
    data: Vec<u8>,
    min_pages: u32,
}

impl Wasm {
    fn build(&self) -> Vec<u8> {
        let mut out = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
        // type 0: () -> i32; type 1: (i32, i32) -> i32; type 2: (4 xi32) -> i32
        let ty0 = vec![0x60, 0x00, 0x01, 0x7f];
        let ty1 = vec![0x60, 0x02, 0x7f, 0x7f, 0x01, 0x7f];
        let ty2 = vec![0x60, 0x04, 0x7f, 0x7f, 0x7f, 0x7f, 0x01, 0x7f];
        out.extend(section(1, &encode_vec(&[ty0, ty1, ty2])));

        let mut imports = leb_u32(self.imports.len() as u32);
        for (m, n, ty) in &self.imports {
            imports.extend(string(m));
            imports.extend(string(n));
            imports.push(0x00); // func
            imports.extend(leb_u32(*ty));
        }
        out.extend(section(2, &imports));

        // one defined function, type 0
        out.extend(section(3, &encode_vec(&[leb_u32(0)])));

        let mut mem = leb_u32(1);
        mem.push(0x00);
        mem.extend(leb_u32(self.min_pages));
        out.extend(section(5, &mem));

        let run_index = self.imports.len() as u32;
        let mut exports = leb_u32(2);
        exports.extend(string("memory"));
        exports.push(0x02);
        exports.extend(leb_u32(0));
        exports.extend(string("run"));
        exports.push(0x00);
        exports.extend(leb_u32(run_index));
        out.extend(section(7, &exports));

        let mut body = vec![0x00]; // no locals
        body.extend_from_slice(&self.body);
        body.push(0x0b);
        let mut functions = leb_u32(1);
        functions.extend(leb_u32(body.len() as u32));
        functions.extend_from_slice(&body);
        out.extend(section(10, &functions));

        if !self.data.is_empty() {
            let mut seg = leb_u32(1);
            seg.push(0x00); // memory 0, active
            seg.push(0x41); // i32.const
            seg.extend(leb_i32(0));
            seg.push(0x0b); // end
            seg.extend(leb_u32(self.data.len() as u32));
            seg.extend_from_slice(&self.data);
            out.extend(section(11, &seg));
        }
        out
    }
}

fn i32_const(value: i32) -> Vec<u8> {
    let mut out = vec![0x41];
    out.extend(leb_i32(value));
    out
}

fn call(index: u32) -> Vec<u8> {
    let mut out = vec![0x10];
    out.extend(leb_u32(index));
    out
}

fn manifest_with(permissions: &str, commands: &str) -> String {
    format!(
        r#"{{
  "schemaVersion": 1,
  "id": "org.example.runner",
  "name": "Runner test",
  "version": "1.0.0",
  "minAppVersion": "0.1.0",
  "permissions": {permissions},
  "contributes": {{
    "commands": [ {commands} ]
  }}
}}"#
    )
}

fn install_wasm(name: &str, manifest: &str, wasm: &[u8]) -> (PathBuf, Registry) {
    let personal =
        std::env::temp_dir().join(format!("girsa-runner-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&personal);
    std::fs::create_dir_all(&personal).unwrap();
    let bytes = {
        let mut out = Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut out);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            writer.start_file("manifest.json", options).unwrap();
            writer.write_all(manifest.as_bytes()).unwrap();
            writer.start_file("run.wasm", options).unwrap();
            writer.write_all(wasm).unwrap();
            writer.finish().unwrap();
        }
        out.into_inner()
    };
    let path = personal.join("package.girsa-plugin");
    std::fs::write(&path, bytes).unwrap();
    let registry = Registry::new(&personal);
    registry.install(&path, "0.1.2").unwrap();
    (personal, registry)
}

struct EchoBridge;
impl Bridge for EchoBridge {
    fn call(&self, command: &str, args: &str) -> Result<String, String> {
        Ok(format!("{command}:{args}"))
    }
}

#[test]
fn a_command_emits_and_returns_zero() {
    let wasm = Wasm {
        imports: vec![("girsa", "emit", 1)],
        body: {
            let mut b = Vec::new();
            b.extend(i32_const(0));
            b.extend(i32_const(5));
            b.extend(call(0));
            b.push(0x1a);
            b.extend(i32_const(0));
            b
        },
        data: b"hello".to_vec(),
        min_pages: 1,
    };
    let manifest = manifest_with(
        "{}",
        r#"{ "name": "greet", "title": "Greet", "handler": "run", "module": "run.wasm" }"#,
    );
    let (personal, registry) = install_wasm("emit", &manifest, &wasm.build());
    let outcome = run_command(&registry, "org.example.runner", "greet", None).unwrap();
    assert_eq!(outcome.status, 0);
    assert_eq!(outcome.output, "hello");
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn storage_is_refused_without_the_permission_and_allowed_with_it() {
    let mut body = Vec::new();
    body.extend(i32_const(0));
    body.extend(i32_const(1));
    body.extend(i32_const(1));
    body.extend(i32_const(1));
    body.extend(call(0));
    let wasm = Wasm {
        imports: vec![("girsa", "storage_set", 2)],
        body,
        data: b"kv".to_vec(),
        min_pages: 1,
    };
    let commands = r#"{ "name": "save", "title": "Save", "handler": "run", "module": "run.wasm" }"#;
    let manifest = manifest_with(r#"{ "storage": false }"#, commands);
    let (personal, registry) = install_wasm("storage-deny", &manifest, &wasm.build());
    let outcome = run_command(&registry, "org.example.runner", "save", None).unwrap();
    assert_eq!(outcome.status, -2);
    assert!(registry.kv_get("org.example.runner", "k").is_err());
    let _ = std::fs::remove_dir_all(&personal);

    let manifest = manifest_with(r#"{ "storage": true }"#, commands);
    let (personal, registry) = install_wasm("storage-allow", &manifest, &wasm.build());
    let outcome = run_command(&registry, "org.example.runner", "save", None).unwrap();
    assert_eq!(outcome.status, 0);
    assert_eq!(
        registry.kv_get("org.example.runner", "k").unwrap(),
        Some("v".to_string())
    );
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_bridge_command_needs_both_the_permission_and_a_bridge() {
    let mut body = Vec::new();
    body.extend(i32_const(0));
    body.extend(i32_const(6));
    body.extend(i32_const(6));
    body.extend(i32_const(3));
    body.extend(call(0));
    let wasm = Wasm {
        imports: vec![("girsa", "call", 2)],
        body,
        data: b"searchq=1".to_vec(),
        min_pages: 1,
    };
    let commands = r#"{ "name": "ask", "title": "Ask", "handler": "run", "module": "run.wasm" }"#;
    let manifest = manifest_with(r#"{ "commands": [] }"#, commands);
    let (personal, registry) = install_wasm("bridge-deny", &manifest, &wasm.build());
    let outcome = run_command(
        &registry,
        "org.example.runner",
        "ask",
        Some(Arc::new(EchoBridge)),
    )
    .unwrap();
    assert_eq!(outcome.status, -2);
    let _ = std::fs::remove_dir_all(&personal);

    let manifest = manifest_with(r#"{ "commands": ["search"] }"#, commands);
    let (personal, registry) = install_wasm("bridge-allow", &manifest, &wasm.build());
    let outcome = run_command(
        &registry,
        "org.example.runner",
        "ask",
        Some(Arc::new(EchoBridge)),
    )
    .unwrap();
    assert_eq!(outcome.status, 0);
    let _ = std::fs::remove_dir_all(&personal);

    let manifest = manifest_with(r#"{ "commands": ["search"] }"#, commands);
    let (personal, registry) = install_wasm("bridge-none", &manifest, &wasm.build());
    let outcome = run_command(&registry, "org.example.runner", "ask", None).unwrap();
    assert_eq!(outcome.status, -3);
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn fetch_refuses_a_host_not_on_the_allowlist() {
    let url = b"https://evil.example/x";
    let mut body = Vec::new();
    body.extend(i32_const(0));
    body.extend(i32_const(url.len() as i32));
    body.extend(call(0));
    let wasm = Wasm {
        imports: vec![("girsa", "fetch", 1)],
        body,
        data: url.to_vec(),
        min_pages: 1,
    };
    let commands = r#"{ "name": "get", "title": "Get", "handler": "run", "module": "run.wasm" }"#;
    let manifest = manifest_with(r#"{ "network": ["example.org"] }"#, commands);
    let (personal, registry) = install_wasm("fetch-deny", &manifest, &wasm.build());
    let outcome = run_command(&registry, "org.example.runner", "get", None).unwrap();
    assert_eq!(outcome.status, -1);
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_loop_runs_out_of_fuel_instead_of_hanging() {
    let mut body = vec![0x03, 0x40, 0x0c, 0x00, 0x0b];
    body.extend(i32_const(0));
    let wasm = Wasm {
        imports: vec![],
        body,
        data: vec![],
        min_pages: 1,
    };
    let commands = r#"{ "name": "spin", "title": "Spin", "handler": "run", "module": "run.wasm" }"#;
    let manifest = manifest_with("{}", commands);
    let (personal, registry) = install_wasm("fuel", &manifest, &wasm.build());
    let err = run_command(&registry, "org.example.runner", "spin", None).unwrap_err();
    assert!(err.to_string().contains("fuel"), "{err}");
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn an_undeclared_import_fails_instantiation() {
    let wasm = Wasm {
        imports: vec![("wasi_snapshot_preview1", "fd_write", 2)],
        body: i32_const(0),
        data: vec![],
        min_pages: 1,
    };
    let commands = r#"{ "name": "run", "title": "Run", "handler": "run", "module": "run.wasm" }"#;
    let manifest = manifest_with("{}", commands);
    let (personal, registry) = install_wasm("import", &manifest, &wasm.build());
    let err = run_command(&registry, "org.example.runner", "run", None).unwrap_err();
    assert!(matches!(err, RunError::Failed(_)), "{err}");
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_disabled_plugin_does_not_run() {
    let wasm = Wasm {
        imports: vec![],
        body: i32_const(0),
        data: vec![],
        min_pages: 1,
    };
    let commands = r#"{ "name": "run", "title": "Run", "handler": "run", "module": "run.wasm" }"#;
    let manifest = manifest_with("{}", commands);
    let (personal, registry) = install_wasm("off", &manifest, &wasm.build());
    registry.set_enabled("org.example.runner", false).unwrap();
    let err = run_command(&registry, "org.example.runner", "run", None).unwrap_err();
    assert!(matches!(err, RunError::Disabled(_)), "{err}");
    let _ = std::fs::remove_dir_all(&personal);
}
