//! worldlab (`docs/mvp/worldlab.md`). M0 implements `run`; the other commands
//! land with the milestones that produce their data.

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use miette::Result;

#[derive(Parser)]
#[command(
    name = "worldlab",
    about = "Run, inspect, explain and compare aincrad2 simulations"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Run one seed and print the final world hash.
    Run {
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Content pack directory to compile and use.
        #[arg(long, default_value = "content/floor1")]
        content: PathBuf,
    },
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::Run { seed, content } => {
            let pack = a2_cardinal::compile(&content)?;
            let world = a2_sim::World::new(&pack, seed);
            #[allow(clippy::print_stdout)]
            {
                println!("{}", a2_sim::world::hex(&world.hash()));
            }
            Ok(())
        }
    }
}
