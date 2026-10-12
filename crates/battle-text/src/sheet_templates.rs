//! The sheet's built-in presentation, shared with pages that supply another asset set.

use std::sync::OnceLock;
use std::fmt::{self, Write};
use minijinja::{AutoEscape, Environment, UndefinedBehavior, Value};

/// A sheet renders every piece of markup through the same caller-owned asset set.
pub trait Templates {
    fn render(&self, name: &str, values: Value) -> String;
}

macro_rules! templates {($($name:literal),* $(,)?)=>{[$((concat!("battle/",$name),include_str!(concat!("templates/",$name)))),*]};}

/// Canonical sources a page registers alongside its other templates.
pub const BUILT_IN_TEMPLATES: &[(&str, &str)] = &templates![
    "sheet.html", "deferred.html", "damage.html", "healing.html", "calc.html",
    "chips.html", "step.html",
    "orders.html", "rounds.html", "figure.html", "word.html",
];

pub(crate) fn html(markup: impl Into<String>) -> Value { Value::from_safe_string(markup.into()) }

struct BuiltIn(Environment<'static>);

impl Templates for BuiltIn {
    fn render(&self, name: &str, values: Value) -> String {
        self.0.get_template(name).and_then(|template| template.render(values))
            .unwrap_or_else(|error| panic!("template {name}: {error:#}"))
    }
}

pub fn built_in() -> &'static dyn Templates {
    static SET: OnceLock<BuiltIn> = OnceLock::new();
    SET.get_or_init(|| {
        let mut environment = html_environment("the sheet could not be written");
        for &(name, source) in BUILT_IN_TEMPLATES {
            environment.add_template_owned(name, source.lines().map(str::trim).collect::<String>())
                .unwrap_or_else(|error| panic!("template {name}: {error:#}"));
        }
        BuiltIn(environment)
    })
}

/// HTML templates share strict names, explicit safe markup and the text spelling used
/// by their surrounding renderers. The host supplies its own write-failure context.
pub fn html_environment(write_failure: &'static str) -> Environment<'static> {
    let mut environment = Environment::new();
    environment.set_undefined_behavior(UndefinedBehavior::Strict);
    environment.set_auto_escape_callback(|_| AutoEscape::Html);
    environment.set_formatter(move |out, state, value| {
        let result = if value.kind() == minijinja::value::ValueKind::Bool {
            out.write_str(if value.is_true() { "true" } else { "false" })
        } else if value.is_safe() || !matches!(state.auto_escape(), AutoEscape::Html) {
            write!(out, "{value}")
        } else if let Some(text) = value.as_str() {
            escape_into(out, text)
        } else {
            write!(Escaped(out), "{value}")
        };
        result.map_err(|_| minijinja::Error::new(minijinja::ErrorKind::WriteFailure, write_failure))
    });
    environment
}

/// Text is escaped into its final buffer so templates and repeated scalar tags do not
/// allocate an intermediate string. Explicit markup bypasses this writer.
pub fn escape_into(out: &mut impl fmt::Write, text: &str) -> fmt::Result {
    let mut start = 0;
    for (at, byte) in text.bytes().enumerate() {
        let replacement = match byte {
            b'&' => "&amp;", b'<' => "&lt;", b'>' => "&gt;", b'"' => "&quot;", b'\'' => "&#39;",
            _ => continue,
        };
        out.write_str(&text[start..at])?;
        out.write_str(replacement)?;
        start = at+1;
    }
    out.write_str(&text[start..])
}

struct Escaped<'a, 'b>(&'a mut minijinja::Output<'b>);
impl fmt::Write for Escaped<'_, '_> {
    fn write_str(&mut self, text: &str) -> fmt::Result { escape_into(self.0, text) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minijinja::context;

    #[test]
    fn deferred_references_preserve_unicode_and_missing_values_fail_loudly() {
        assert_eq!(built_in().render("battle/deferred.html", context! {key => "雪\"<&'", label => "狼\"<&'"}),
            "<m data-deferred-ref=\"雪&quot;&lt;&amp;&#39;\">狼&quot;&lt;&amp;&#39;</m>");
        let missing = std::panic::catch_unwind(|| built_in().render("battle/deferred.html", context! {label => "given"}));
        assert!(missing.is_err(), "a missing reference key must stop the render");
    }

    #[test]
    #[should_panic(expected="template battle/missing.html")]
    fn missing_templates_stop_the_standalone_sheet_render() {
        built_in().render("battle/missing.html", context! {});
    }

    #[test]
    fn deferred_references_escape_keys_and_labels() {
        assert_eq!(built_in().render("battle/deferred.html", context! {key => "a\"<&'", label => "b<&'"}),
            "<m data-deferred-ref=\"a&quot;&lt;&amp;&#39;\">b&lt;&amp;&#39;</m>");
    }

    #[test]
    fn figures_preserve_counted_and_quoted_attributes() {
        assert_eq!(built_in().render("battle/damage.html", context! {amount => 4, counted => true, emphasis => "high", label => "−4"}),
            "<span class=\"damage-value\" data-damage=\"4\" data-emphasis=\"high\">−4</span>");
        assert_eq!(built_in().render("battle/damage.html", context! {amount => 4, counted => false, emphasis => "usual", label => "−4"}),
            "<span class=\"damage-value\" data-emphasis=\"usual\">−4</span>");
    }

    #[test]
    fn recovery_remains_separate_from_the_recorded_line() {
        assert_eq!(built_in().render("battle/healing.html", context! {amount => 7, emphasis => "extreme"}),
            " <span class=\"healing-value\" data-healing=\"7\" data-emphasis=\"extreme\">+7 recovered</span>");
    }
}
