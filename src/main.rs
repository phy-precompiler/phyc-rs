//! CLI entry of `phyc`.

// imports
use clap::Parser;


/// A simple example demonstrating how to use the `clap` crate.
///
/// This struct defines the command-line arguments accepted by the program.
/// The `Parser` derive macro automatically generates the parsing logic.
#[derive(Parser)]
struct Args {
    /// Enable verbose mode.
    ///
    /// This creates two command-line flags:
    /// - `-v`  (short form)
    /// - `--verbose` (long form)
    #[arg(short, long)]
    verbose: bool,
}


/// Entry point of the program.
fn main() {
    // Parse command-line arguments into the `Args` struct.
    //
    // Example usage:
    // ```bash
    // cargo run -- --verbose
    // ```
    let args = Args::parse();

    // Print whether verbose mode is enabled.
    println!("verbose = {}", args.verbose);
}
