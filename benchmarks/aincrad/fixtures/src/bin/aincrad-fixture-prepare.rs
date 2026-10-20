#[path = "../prepare.rs"]
mod prepare;

fn main() {
    if let Err(error) = prepare::run_cli() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
