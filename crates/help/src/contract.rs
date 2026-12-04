//! Checks of a command's built help against the design-cli contract: the pieces a unit test
//! needs to read the help text (`entries`, `examples`) and the whole battery an integration
//! test runs against the built executable (`assert_help_contract`).
use std::path::PathBuf;
use std::process::Command;

use crate::OWNED_TOOL_FOOTER;

/// What a command printed and how it ended.
pub struct Output {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// One command of the help's `Commands:` section: its words, and its usage line with its
/// description lines.
pub struct Entry {
    pub path: Vec<String>,
    pub text: String,
}

/// The built command's identity and the maintainer line its footer must carry.
pub struct Spec<'a> {
    /// Path of the built executable (`env!("CARGO_BIN_EXE_...")`).
    pub bin: &'a str,
    /// The command's name as a user types it.
    pub tool: &'a str,
    /// The exact first footer line: `Maintained by Joshua Li: https://github.com/OWNER/REPO`.
    pub maintainer: &'a str,
    /// Whether the command prints its help when run with no arguments (a server that works bare does not).
    pub bare_prints_help: bool,
    /// A command that takes positionals and options directly, with no subcommands: its help has an
    /// `Arguments:` section in place of `Commands:`.
    pub single: bool,
}

fn scratch(tool: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("a2-help-{tool}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("scratch directory");
    dir
}

/// Runs `bin` in an empty scratch directory with no database configured.
///
/// # Panics
/// When the executable cannot be started.
#[must_use]
pub fn run(bin: &str, tool: &str, args: &[&str]) -> Output {
    let output = Command::new(bin)
        .args(args)
        .current_dir(scratch(tool))
        .env_remove("A2_DATABASE_URL")
        .env_remove("DATABASE_URL")
        .stdin(std::process::Stdio::null())
        .output()
        .expect("the built command starts");
    Output { code: output.status.code(), stdout: String::from_utf8_lossy(&output.stdout).into_owned(), stderr: String::from_utf8_lossy(&output.stderr).into_owned() }
}

fn section<'a>(help: &'a str, header: &str) -> Vec<&'a str> {
    help.lines().skip_while(|line| *line != header).skip(1).take_while(|line| !line.is_empty()).collect()
}

fn indent(line: &str) -> usize { line.len() - line.trim_start().len() }

fn word(token: &str) -> bool {
    token.chars().next().is_some_and(|first| first.is_ascii_lowercase()) && token.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Every command of the `Commands:` section: an entry starts at two spaces of indent, and its
/// words are the leading lowercase words of that line (`release build`, `serve`).
#[must_use]
pub fn entries(help: &str) -> Vec<Entry> {
    let mut found: Vec<Entry> = Vec::new();
    for line in section(help, "Commands:") {
        if indent(line) == 2 {
            let path = line.split_whitespace().take_while(|token| word(token)).map(str::to_owned).collect();
            found.push(Entry { path, text: line.trim().to_owned() });
        } else if let Some(last) = found.last_mut() {
            last.text.push('\n');
            last.text.push_str(line.trim());
        }
    }
    found
}

/// Splits an example the way a shell would for plain words and quotes.
fn words(line: &str) -> Vec<String> {
    let (mut words, mut current, mut quote, mut open) = (Vec::new(), String::new(), None, false);
    for c in line.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => current.push(c),
            (None, '\'' | '"') => { quote = Some(c); open = true; }
            (None, c) if c.is_whitespace() => if open || !current.is_empty() { words.push(std::mem::take(&mut current)); open = false; },
            (None, c) => current.push(c),
        }
    }
    if open || !current.is_empty() { words.push(current); }
    words
}

/// The arguments of every example of the `Examples:` section, without the command name.
///
/// # Panics
/// When an example line does not start with `tool`.
#[must_use]
pub fn examples(help: &str, tool: &str) -> Vec<Vec<String>> {
    section(help, "Examples:").into_iter().map(|line| {
        let mut words = words(line.trim());
        assert_eq!(words.first().map(String::as_str), Some(tool), "an example starts with the command name: {line}");
        words.remove(0);
        words
    }).collect()
}

/// The entry an example belongs to: the one with the longest word path that begins it.
#[must_use]
pub fn entry_of<'a>(entries: &'a [Entry], args: &[String]) -> Option<&'a Entry> {
    entries.iter().filter(|entry| entry.path.len() <= args.len() && entry.path.iter().zip(args).all(|(a, b)| a == b)).max_by_key(|entry| entry.path.len())
}

fn flags(args: &[String]) -> Vec<String> {
    args.iter().filter(|arg| arg.starts_with('-') && arg.chars().nth(1).is_some_and(|c| c.is_ascii_alphabetic() || c == '-'))
        .map(|arg| arg.split('=').next().unwrap_or(arg).to_owned()).collect()
}

/// An example's option that no part of the help documents, if there is one: the option must
/// appear in its own command's entry or in a section other than the commands and examples.
#[must_use]
pub fn undocumented_option(help: &str, args: &[String]) -> Option<String> {
    let entries = entries(help);
    let own = entry_of(&entries, args).map(|entry| entry.path.clone());
    let own_text: String = entries.iter().filter(|entry| Some(&entry.path) == own.as_ref()).map(|entry| entry.text.as_str()).collect::<Vec<_>>().join("\n");
    let mut elsewhere = String::new();
    let mut skipping = false;
    for line in help.lines() {
        if !line.starts_with(' ') && !line.is_empty() { skipping = line == "Commands:" || line == "Examples:"; }
        if !skipping || line.is_empty() { elsewhere.push_str(line); elsewhere.push('\n'); }
    }
    flags(args).into_iter().find(|flag| !own_text.contains(flag.as_str()) && !elsewhere.contains(flag.as_str()))
}

/// The commands whose entry has no description line.
#[must_use]
pub fn undescribed(help: &str) -> Vec<String> {
    entries(help).into_iter().filter(|entry| entry.text.lines().count() < 2).map(|entry| entry.path.join(" ")).collect()
}

/// Panics unless the built command's help meets the contract.
///
/// The top-level help is the complete reference: usage, commands with a description each, the
/// common options, one example per command, and the owned-tool footer once at its end. Every
/// command accepts `-h` and `--help` and prints that same page offline, writing nothing. A bare
/// invocation prints it (unless the tool does work bare). A usage error exits 2 on standard error
/// with no footer.
///
/// # Panics
/// On the first violated rule, naming it.
pub fn assert_help_contract(spec: &Spec) {
    let Spec { bin, tool, maintainer, bare_prints_help, single } = *spec;
    let ask = |args: &[&str]| run(bin, tool, args);
    let top = ask(&["-h"]);
    assert_eq!(top.code, Some(0), "-h exits 0: {}", top.stderr);
    assert!(top.stderr.is_empty(), "-h writes nothing to stderr: {}", top.stderr);
    let help = top.stdout.as_str();
    assert_eq!(ask(&["--help"]).stdout, help, "--help prints what -h prints");
    if bare_prints_help {
        let bare = ask(&[]);
        assert_eq!((bare.code, bare.stdout.as_str()), (Some(0), help), "a bare invocation prints the help and exits 0");
    }

    // Shape and order: description, usage, commands, options, examples, footer.
    assert!(help.lines().next().is_some_and(|line| !line.is_empty() && !line.starts_with(' ')), "the help opens with a description");
    let position = |needle: &str| help.lines().position(|line| line == needle || line.starts_with(needle)).unwrap_or_else(|| panic!("the help has no '{needle}' line"));
    let (usage, commands, options, examples_at) = (position(&format!("Usage: {tool}")), position(if single { "Arguments:" } else { "Commands:" }), position("Options:"), position("Examples:"));
    assert!(usage < commands && commands < options && options < examples_at, "usage, commands, options, examples in that order");
    assert!(help.contains("-h, --help"), "the common options are listed");

    // Footer: exactly once, at the end, as the contract words it.
    assert!(OWNED_TOOL_FOOTER.starts_with(maintainer), "the footer names {maintainer}");
    assert!(help.ends_with(&format!("\n\n{OWNED_TOOL_FOOTER}")), "the help ends with the owned-tool footer");
    assert_eq!(help.matches("Maintained by Joshua Li:").count(), 1, "the footer appears once");
    assert_eq!(help.matches("Procedure: https://github.com/joshuarli/usr/blob/main/dotfiles/base/.agents/instructions/owned-tools.md").count(), 1);

    // Every command is described, shown by an example, and answers -h and --help with the same page.
    let entries = if single { Vec::new() } else { entries(help) };
    assert!(single || !entries.is_empty(), "the help lists commands");
    assert!(single || undescribed(help).is_empty(), "every command has a description: {:?}", undescribed(help));
    let shown = examples(help, tool);
    assert!(!shown.is_empty(), "the help shows examples");
    for entry in &entries {
        assert!(shown.iter().any(|example| entry_of(&entries, example).is_some_and(|owner| owner.path == entry.path)), "no example for '{}'", entry.path.join(" "));
        for flag in ["-h", "--help"] {
            let mut args: Vec<&str> = entry.path.iter().map(String::as_str).collect();
            args.push(flag);
            let page = ask(&args);
            assert_eq!((page.code, page.stdout.as_str(), page.stderr.as_str()), (Some(0), help, ""), "{tool} {}", args.join(" "));
        }
    }
    for example in &shown {
        assert_eq!(undocumented_option(help, example), None, "{tool} {}", example.join(" "));
        let mut args: Vec<&str> = example.iter().map(String::as_str).collect();
        args.push("--help");
        let page = ask(&args);
        assert_eq!((page.code, page.stdout.as_str()), (Some(0), help), "--help after the arguments of '{tool} {}'", example.join(" "));
    }

    // Usage errors: exit 2, a message on stderr that names the argument and the help, no footer.
    let second: &[&str] = if single { &["one", "two", "three"] } else { &["no-such-command"] };
    for arguments in [&["--no-such-option"][..], second] {
        let failed = ask(arguments);
        assert_eq!(failed.code, Some(2), "{tool} {}", arguments.join(" "));
        assert!(failed.stdout.is_empty(), "a usage error prints nothing to stdout");
        let named = arguments.last().expect("an argument");
        assert!(failed.stderr.contains(named) && failed.stderr.contains("--help"), "the error names the argument and the help: {}", failed.stderr);
        assert!(!failed.stderr.contains("Maintained by Joshua Li:"), "the footer is only in the help");
    }

    // Asking for help wrote nothing.
    let leftovers = std::fs::read_dir(scratch(tool)).expect("scratch directory").count();
    assert_eq!(leftovers, 0, "help and usage errors write no state");
    std::fs::remove_dir(scratch(tool)).expect("the empty scratch directory is removed");
}
