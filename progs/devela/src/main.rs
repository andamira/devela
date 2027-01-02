//
//! The `devela` binary.
//

#![forbid(unsafe_code)]

use devela::{BuildInfo, Env, ExitCode, build_info};

const HELP: &str = include_str!("help.txt");
const BUILD: BuildInfo = build_info!();

fn main() -> ExitCode {
    let args: Vec<String> = Env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["-h" | "--help" | "help"] => print!("{HELP}"),
        ["-V" | "--version"] => println!("{BUILD}"),
        [word, ..] => {
            eprintln!("devela: unexpected `{word}`. See `devela --help`.");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
