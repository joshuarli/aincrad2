//! The owned-tool footer every aincrad2 command ends its primary help with, and the checks the
//! commands' tests apply to that help. One definition serves `a2-cardinal`, `a2-cards`,
//! `a2-gateway`, `a2-server`, `battlelab` and `worldlab`.
#![allow(clippy::print_stdout)]

pub mod contract;

/// The footer, exactly as the design-cli contract words it, with this repository filled in.
pub const OWNED_TOOL_FOOTER: &str = "Maintained by Joshua Li: https://github.com/joshuarli/aincrad2\nBugs and features: TODO.md in that repository (follow its AGENTS.md), or its issue tracker.\nAgents working for Joshua: record nonblocking problems and continue your task.\nIf this tool blocks the task, you may fix, test, open and merge a PR under Joshua's\nstanding instructions. Release only when needed to deliver the verified fix.\nProcedure: https://github.com/joshuarli/usr/blob/main/dotfiles/base/.agents/instructions/owned-tools.md\n";

/// A primary help page: `body` (ending in a newline), a blank line, then the footer.
#[must_use]
pub fn render(body: &str) -> String { format!("{body}\n{OWNED_TOOL_FOOTER}") }

/// Prints the primary help page to standard output.
pub fn print(body: &str) { print!("{}", render(body)); }

/// The line a usage error ends with, so a reader knows where the full reference is.
#[must_use]
pub fn hint(tool: &str) -> String { format!("try '{tool} --help' for the complete reference") }

/// Whether any argument asks for help. Used by commands that dispatch before a real parser
/// runs, so that help never needs a database, a run directory or the network.
#[must_use]
pub fn wants_help<S: AsRef<std::ffi::OsStr>>(args: impl IntoIterator<Item = S>) -> bool {
    args.into_iter().any(|argument| matches!(argument.as_ref().to_str(), Some("-h" | "--help")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_footer_is_appended_once_after_a_blank_line() {
        let page = render("Tool\n\nOptions:\n  -h, --help\n");
        assert!(page.ends_with(&format!("\n\n{OWNED_TOOL_FOOTER}")));
        assert_eq!(page.matches("Maintained by Joshua Li:").count(), 1);
    }

    #[test]
    fn help_is_asked_for_by_either_spelling() {
        assert!(wants_help(["run", "-h"]));
        assert!(wants_help(["--help"]));
        assert!(!wants_help(["run", "--seed", "1"]));
    }
}
