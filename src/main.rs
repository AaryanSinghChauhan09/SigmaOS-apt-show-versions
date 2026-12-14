//! SigmaOS-apt-show-versions — report installed vs candidate versions.
//!
//! Reads the dpkg status database (`--status PATH`, default
//! `/var/lib/dpkg/status` or `$SIGMAOS_DPKG_STATUS`) and the APT
//! package lists (`--lists DIR`, default `/var/lib/apt/lists` or
//! `$SIGMAOS_APT_LISTS`). Emits `name=installed` or
//! `name=installed,candidate` lines; `-u`/`--upgradable` restricts to
//! packages with a newer candidate.

use std::path::PathBuf;
use std::process::ExitCode;

use apt_show_versions::compare;
use sigmaos_dpkg::StatusDb;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("apt-show-versions: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: apt-show-versions [-u|--upgradable] [--status PATH] [--lists DIR]\n\
         \n\
         Reports `name=installed[,candidate]` for every installed package.\n\
         Without --lists, candidate equals installed.";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let mut upgradable_only = false;
    let mut status_path = std::env::var("SIGMAOS_DPKG_STATUS")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/var/lib/dpkg/status"));
    let mut lists_dir = std::env::var("SIGMAOS_APT_LISTS")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/var/lib/apt/lists"));
    let mut have_lists = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-u" | "--upgradable" => upgradable_only = true,
            "--status" => {
                i += 1;
                match args.get(i) {
                    Some(p) => status_path = PathBuf::from(p),
                    None => usage(),
                }
            }
            "--lists" => {
                i += 1;
                match args.get(i) {
                    Some(d) => {
                        lists_dir = PathBuf::from(d);
                        have_lists = true;
                    }
                    None => usage(),
                }
            }
            "--no-lists" => have_lists = false,
            a if a.starts_with('-') => {
                eprintln!("apt-show-versions: unknown option: {a}");
                usage();
            }
            _ => usage(),
        }
        i += 1;
    }

    let db = match StatusDb::load_status_file(&status_path) {
        Ok(d) => d,
        Err(e) => return fail(format!("cannot load {}: {e}", status_path.display())),
    };

    // Load candidate versions from apt lists when requested (or when the
    // default lists dir exists and --no-lists was not given).
    let cache = if have_lists || (!args.iter().any(|a| a == "--no-lists") && lists_dir.is_dir()) {
        match sigmaos_apt_cache::load_dir(&lists_dir) {
            Ok(c) => Some(c),
            Err(e) => {
                eprintln!("apt-show-versions: warning: cannot load lists: {e}");
                None
            }
        }
    } else {
        None
    };

    let mut names = db.package_names();
    names.sort_unstable();
    use std::io::Write;
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    for name in names {
        let installed = db
            .get(name)
            .map(|p| p.version.to_string())
            .unwrap_or_default();
        let candidate = cache
            .as_ref()
            .and_then(|c| {
                c.records(name)
                    .into_iter()
                    .map(|r| r.version.clone())
                    .max_by(|a, b| compare(a, b))
            })
            .unwrap_or_else(|| installed.clone());
        let upgradable = compare(&candidate, &installed) == std::cmp::Ordering::Greater;
        if upgradable_only && !upgradable {
            continue;
        }
        let line = if candidate == installed {
            format!("{name}={installed}\n")
        } else {
            format!("{name}={installed},{candidate}\n")
        };
        if out.write_all(line.as_bytes()).is_err() {
            // Downstream closed the pipe (e.g. `| head`): exit quietly.
            return ExitCode::SUCCESS;
        }
    }
    let _ = out.flush();
    ExitCode::SUCCESS
}
