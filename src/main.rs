use std::process::ExitCode;

fn main() -> ExitCode {
    let command = clap::Command::new("context-evidence-kit")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Context Evidence Kit: 5 tools, one Rust executable")
        .subcommand_required(true)
        .arg_required_else_help(true);
    let command = command.subcommand(context_braid::cli::command().name("context-braid"));
    let command = command.subcommand(source_skim::cli::command().name("source-skim"));
    let command = command.subcommand(predicate_receipt::cli::command().name("predicate-receipt"));
    let command = command.subcommand(influence_cut::cli::command().name("influence-cut"));
    let command = command.subcommand(spanstamp::cli::command().name("spanstamp"));
    let matches = command.get_matches();
    match matches.subcommand() {
        Some(("context-braid", args)) => context_braid::cli::run_matches(args),
        Some(("source-skim", args)) => source_skim::cli::run_matches(args),
        Some(("predicate-receipt", args)) => predicate_receipt::cli::run_matches(args),
        Some(("influence-cut", args)) => influence_cut::cli::run_matches(args),
        Some(("spanstamp", args)) => spanstamp::cli::run_matches(args),
        _ => ExitCode::from(2),
    }
}
