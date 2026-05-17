use clap::Parser;

mod crapifier;
mod crapifiers;
mod error;
mod io;
mod pipeline;

fn main() {
    let cli = pipeline::Cli::parse();
    if let Err(e) = pipeline::run(cli) {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
