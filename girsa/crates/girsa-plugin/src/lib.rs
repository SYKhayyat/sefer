//! Plugins without a webview sandbox: a `.girsa-plugin` is a zip carrying a
//! manifest and a module, and everything it may do is declared in the manifest
//! before it is installed.
//!
//! # The shape
//!
//! Otzaria's plugin system runs each plugin's HTML in a protected WebView with
//! an injected SDK object. Girsa already has one bridge — `girsa_call` over a
//! services table — so the idea worth taking is the declaration, not the
//! sandbox: a plugin names the bridge commands it calls, the hosts it may
//! reach, and whether it keeps private storage. Nothing undeclared is granted.
//!
//! * [`manifest`] — the manifest format and its validation.
//! * [`package`] — opening and checking the zip, with no path escaping it.
//! * [`store`] — the catalogue protocol: versioned releases, `minAppVersion`,
//!   ratings and download counts, fetched only when its button is pressed.
//! * [`registry`] — installed plugins under `personal/plugins/`, their
//!   lifecycle events and their private key-value storage.
//! * [`runner`] — running a contributed command in a WebAssembly sandbox
//!   that links only the capabilities the manifest grants.
//!
//! The store panel browses and judges compatibility, and a release is
//! downloaded, checked (checksum, package, id and version) and only then
//! installed.

pub mod manifest;
pub mod package;
pub mod registry;
pub mod runner;
pub mod store;

pub use manifest::{Manifest, Permissions, PluginCommand, Refusal, ToolTab};
pub use package::{Package, PackageError};
pub use registry::{Installed, LifecycleEvent, PluginError, Registry};
pub use runner::{Bridge, RunError, RunOutcome};
pub use store::{Release, StoreError, StoreIndex, StorePlugin};
