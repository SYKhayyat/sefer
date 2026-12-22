//! Update Girsa itself from a signed release carried on a USB stick.
//!
//! ```sh
//! cargo run -p girsa-app --bin girsa-update -- /media/usb/girsa --check
//! cargo run -p girsa-app --bin girsa-update -- /media/usb/girsa
//! ```
//!
//! The folder holds three files: `girsa-update-<target>.json`, the `.sig`
//! beside it, and the installer the signed manifest names. Nothing is fetched:
//! the signature is checked against the Ed25519 public key compiled into the
//! build ([`girsa_app::update::RELEASE_PUBLIC_KEY_HEX`]), the manifest's
//! version has to be newer than this application's, its platform has to be
//! this one, and the installer's SHA-256 has to be the one the manifest signed.
//! Then the platform's own installer is started with the verified file.
//!
//! It is one gesture somebody makes, never a background check — the same rule
//! `girsa_app::newer` follows. `--check` runs every check and launches nothing.
//!
//! Until the owner creates the release key and compiles its public half into
//! the build, every run refuses and says so: the refusal is the honest answer,
//! not a failure to look for an update.

// A tool that prints a report. The library it calls does not print.
#![allow(clippy::print_stderr, clippy::print_stdout)]

use std::path::Path;
use std::process::ExitCode;

use girsa_app::update;
use girsa_plain::argv::{self, Argv};

const USAGE: &str = "\
usage: girsa-update <folder> [--check]

  <folder>   a folder holding girsa-update-<target>.json, the .sig beside it,
             and the installer the signed manifest names
  --check    verify the signature, version, platform and installer hash, and
             stop before launching anything

The signing key has to be compiled into this build. With none configured
nothing is verified and nothing is launched.";

fn main() -> ExitCode {
    let typed: Vec<String> = std::env::args().skip(1).collect();
    if Argv::wants_help(&typed) {
        return argv::asked(USAGE);
    }
    let args = match Argv::of(typed, &["--check"], &[]) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return argv::refuse(USAGE);
        }
    };
    if args.words().len() != 1 {
        return argv::refuse(USAGE);
    }
    let folder = Path::new(args.words()[0].as_str());
    let Some(running) = update::app_version() else {
        eprintln!(
            "this build does not say what version it is: \
             app/src-tauri/tauri.conf.json has no version"
        );
        return ExitCode::FAILURE;
    };

    if args.switch("--check") {
        match update::verify_in(folder, &running) {
            Ok(found) => {
                println!(
                    "verified Girsa {} for {}: {}",
                    found.release.version,
                    found.release.target,
                    found.installer.display()
                );
                println!("sha256 {} — not launching (--check)", found.release.sha256);
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        }
    } else {
        match update::apply_in(folder, &running) {
            Ok(applied) => {
                println!(
                    "verified Girsa {} for {}: {}",
                    applied.release.version,
                    applied.release.target,
                    applied.installer.display()
                );
                println!("handed to: {}", applied.handed_to);
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        }
    }
}
