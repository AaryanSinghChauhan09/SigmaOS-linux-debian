// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! sigmaos-linux-debian — Debian control stanza and dpkg query helper CLI.

use sigmaos_linux_debian::{DebControl, DebPriority, DebSection, DpkgQuery};
use std::env;
use std::process::ExitCode;

const USAGE: &str = "usage: sigmaos-linux-debian <command> [args]\n\
         commands:\n\
         \x20 control <pkg> <version> <arch> <maintainer> <desc>\n\
         \x20 query <pkg>\n\
         \x20 list-cmd";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "-h" | "--help" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        "control" => {
            if args.len() < 6 {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
            let ctrl = DebControl::new(
                &args[1],
                &args[2],
                &args[3],
                &args[4],
                &args[5],
                DebPriority::Optional,
                DebSection::Utils,
                Vec::new(),
            );
            print!("{}", ctrl.to_control_file());
            ExitCode::SUCCESS
        }
        "query" => {
            let Some(pkg) = args.get(1) else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            let q = DpkgQuery::new(pkg);
            println!("status: {}", q.status_command());
            println!("install: {}", q.install_command());
            ExitCode::SUCCESS
        }
        "list-cmd" => {
            println!("{}", DpkgQuery::list_command());
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("sigmaos-linux-debian: unknown command: {other}");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
