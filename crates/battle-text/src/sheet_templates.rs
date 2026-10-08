//! The sheet's built-in presentation, shared with pages that supply another asset set.

use std::sync::OnceLock;
use minijinja::{AutoEscape, Environment, UndefinedBehavior, Value};

/// A sheet renders every piece of markup through the same caller-owned asset set.
pub trait Templates {
    fn render(&self, name: &str, values: Value) -> String;
}

macro_rules! templates {($($name:literal),* $(,)?)=>{[$((concat!("battle/",$name),include_str!(concat!("templates/",$name)))),*]};}

/// Canonical sources a page registers alongside its other templates.
pub const BUILT_IN_TEMPLATES: &[(&str, &str)] = &templates![
    "sheet.html", "deferred.html", "damage.html", "healing.html", "calc.html",
    "chips.html", "step.html", "between.html", "ledger.html", "stress.html",
    "opening.html", "orders.html", "tide.html",
];

pub(crate) fn html(markup: impl Into<String>) -> Value { Value::from_safe_string(markup.into()) }

struct BuiltIn(Environment<'static>);

impl Templates for BuiltIn {
    fn render(&self, name: &str, values: Value) -> String {
        self.0.get_template(name).and_then(|template| template.render(values))
            .unwrap_or_else(|error| panic!("template {name}: {error:#}"))
    }
}

pub(crate) fn built_in() -> &'static dyn Templates {
    static SET: OnceLock<BuiltIn> = OnceLock::new();
    SET.get_or_init(|| {
        let mut environment = Environment::new();
        environment.set_undefined_behavior(UndefinedBehavior::Strict);
        environment.set_auto_escape_callback(|_| AutoEscape::Html);
        // Preserve the sheet's text escaping and the Boolean attributes read by its page.
        environment.set_formatter(|out, state, value| {
            if value.kind() == minijinja::value::ValueKind::Bool {
                out.write_str(if value.is_true() { "true" } else { "false" })
            } else if value.is_safe() || !matches!(state.auto_escape(), AutoEscape::Html) {
                write!(out, "{value}")
            } else {
                if let Some(text) = value.as_str() { write_escaped(out, text) }
                else { write_escaped(out, &value.to_string()) }
            }.map_err(|_| minijinja::Error::new(minijinja::ErrorKind::WriteFailure, "the sheet could not be written"))
        });
        for &(name, source) in BUILT_IN_TEMPLATES {
            environment.add_template_owned(name, source.lines().map(str::trim).collect::<String>())
                .unwrap_or_else(|error| panic!("template {name}: {error:#}"));
        }
        BuiltIn(environment)
    })
}

fn write_escaped(out: &mut impl std::fmt::Write, text: &str) -> std::fmt::Result {
    let mut start = 0;
    for (at, character) in text.char_indices() {
        let replacement = match character {
            '&' => "&amp;", '<' => "&lt;", '>' => "&gt;", '"' => "&quot;", '\'' => "&#39;",
            _ => continue,
        };
        out.write_str(&text[start..at])?;
        out.write_str(replacement)?;
        start = at+character.len_utf8();
    }
    out.write_str(&text[start..])
}

#[cfg(test)]
mod tests {
    use super::*;
    use minijinja::context;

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
