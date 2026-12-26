//! `girsa-plugin-validate <file.girsa-plugin>` — the check a plugin author and
//! CI run before publishing. Exit 0 and a short summary when the package is
//! acceptable; exit 1 and the refusal when it is not.

use girsa_plain::argv::{self, Argv};

const USAGE: &str = "usage: girsa-plugin-validate <file.girsa-plugin>

  Open a .girsa-plugin package and check its manifest, files and versions.
  Prints a one-line summary and exits 0 when the package is acceptable;
  exits 1 with the reason when it is refused.";

fn main() -> std::process::ExitCode {
    let typed: Vec<String> = std::env::args().skip(1).collect();
    if Argv::wants_help(&typed) {
        return argv::asked(USAGE);
    }
    let args = match Argv::of(typed, &[], &[]) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return argv::refuse(USAGE);
        }
    };
    let rest = args.from(0);
    let [path] = rest else {
        return argv::refuse(USAGE);
    };
    match girsa_plugin::Package::open(std::path::Path::new(path)) {
        Ok(package) => {
            println!(
                "{} {} — {} file(s), minAppVersion {}",
                package.manifest.id,
                package.manifest.version,
                package.files().len(),
                package.manifest.min_app_version
            );
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("refused: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
