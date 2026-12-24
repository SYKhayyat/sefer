//! `girsa-plugin-validate <file.girsa-plugin>` — the check a plugin author and
//! CI run before publishing. Exit 0 and a short summary when the package is
//! acceptable; exit 1 and the refusal when it is not.

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: girsa-plugin-validate <file.girsa-plugin>");
        std::process::exit(2);
    };
    if args.next().is_some() {
        eprintln!("usage: girsa-plugin-validate <file.girsa-plugin>");
        std::process::exit(2);
    }
    match girsa_plugin::Package::open(std::path::Path::new(&path)) {
        Ok(package) => {
            println!(
                "{} {} — {} file(s), minAppVersion {}",
                package.manifest.id,
                package.manifest.version,
                package.files().len(),
                package.manifest.min_app_version
            );
        }
        Err(e) => {
            eprintln!("refused: {e}");
            std::process::exit(1);
        }
    }
}
