#[path = "../sdk_domains.rs"]
mod sdk_domains;

fn main() {
    if let Err(error) = sdk_domains::run_cli() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
