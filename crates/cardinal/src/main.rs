use std::path::PathBuf;

use clap::{Parser, Subcommand};
use miette::{IntoDiagnostic, Result};

#[derive(Parser)]
#[command(name = "a2-cardinal", about = "Compile aincrad2 content packs")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Compile a pack directory into a .pack file.
    Build {
        dir: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        overlay: Vec<PathBuf>,
    },
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::Build { dir, out, overlay } => {
            let pack = a2_cardinal::compile_with_overlays(&dir, &overlay)?;
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent).into_diagnostic()?;
            }
            std::fs::write(&out, pack.to_bytes()).into_diagnostic()?;
            #[allow(clippy::print_stdout)]
            {
                println!(
                    "{} {}",
                    a2_sim::world::hex(&pack.fingerprint()),
                    out.display()
                );
            }
            Ok(())
        }
    }
}
