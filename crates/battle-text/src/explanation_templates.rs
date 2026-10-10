//! Authored explanation wording, with typed mentions carried through template expansion.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use minijinja::{AutoEscape, Environment, UndefinedBehavior, Value, context};

use crate::mention::Marked;

const OPEN: char = '\u{1f}';
const CLOSE: char = '\u{1e}';

fn templates() -> &'static Environment<'static> {
    static TEMPLATES: OnceLock<Environment<'static>> = OnceLock::new();
    TEMPLATES.get_or_init(|| {
        let mut environment = Environment::new();
        environment.set_undefined_behavior(UndefinedBehavior::Strict);
        environment.set_auto_escape_callback(|_| AutoEscape::None);
        for (name, source) in [
            ("event", include_str!("../templates/explanation/event.jinja")),
            ("detail", include_str!("../templates/explanation/detail.jinja")),
            ("stat", include_str!("../templates/explanation/stat.jinja")),
            ("text", include_str!("../templates/explanation/text.jinja")),
            ("word", include_str!("../templates/explanation/word.jinja")),
        ] {
            assert!(!source.contains([OPEN, CLOSE]), "explanation template {name} contains a reserved delimiter");
            for (fragment, body) in definitions(source) {
                let key = format!("{name}/{fragment}");
                assert!(environment.get_template(&key).is_err(), "duplicate explanation template {key}");
                environment.add_template_owned(key.clone(), body.to_owned()).unwrap_or_else(|error| panic!("explanation template {key}: {error:#}"));
            }
        }
        environment
    })
}

/// Each catalog entry is one zero-argument Jinja macro on one line. Loading its body
/// separately compiles it once and avoids rebuilding the catalog for every trace line.
fn definitions(source: &str) -> impl Iterator<Item = (&str, &str)> {
    source.lines().map(str::trim).filter(|line| !line.is_empty()).map(|line| {
        let definition = line.strip_prefix("{% macro ").expect("an explanation entry starts with a macro definition");
        let (name, body) = definition.split_once("() -%}").expect("an explanation macro has no arguments and trims its leading space");
        assert!(!name.is_empty() && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_'), "invalid explanation macro name");
        let body = body.strip_suffix("{%- endmacro %}").expect("an explanation entry closes its macro and trims its trailing space");
        (name, body.trim())
    })
}

fn render_macro(group: &str, name: &str, values: Value) -> String {
    let key = format!("{group}/{name}");
    templates().get_template(&key).and_then(|template| template.render(values))
        .unwrap_or_else(|error| panic!("explanation template {group}.{name}: {error:#}"))
}

/// Fragment text is inserted only after the template has finished. Its bytes can contain
/// any delimiter or template syntax without becoming an instruction or another fragment.
pub(crate) fn fragment_token(index: usize) -> String { format!("{OPEN}{index}{CLOSE}") }

pub(crate) fn render(group: &str, name: &str, values: Value, fragments: &[(&str, Marked)]) -> Marked {
    let mentions = Value::from_pairs(fragments.iter().enumerate().map(|(index, (key, _))| (*key, Value::from(fragment_token(index)))));
    let rendered = render_macro(group, name, context! { ..values, ..mentions });
    expand(&rendered, fragments)
}

fn expand(rendered: &str, fragments: &[(&str, Marked)]) -> Marked {
    let mut said = Marked::default();
    let mut remaining = rendered;
    while let Some(start) = remaining.find(OPEN) {
        let literal = &remaining[..start];
        assert!(!literal.contains(CLOSE), "unmatched explanation fragment delimiter");
        said.push(literal);
        remaining = &remaining[start + OPEN.len_utf8()..];
        let end = remaining.find(CLOSE).expect("unclosed explanation fragment");
        let token = &remaining[..end];
        assert!(!token.is_empty() && token.bytes().all(|byte| byte.is_ascii_digit()), "invalid explanation fragment index");
        let index: usize = token.parse().expect("explanation fragment index fits");
        said.push(fragments.get(index).expect("explanation fragment index exists").1.clone());
        remaining = &remaining[end + CLOSE.len_utf8()..];
    }
    assert!(!remaining.contains(CLOSE), "unmatched explanation fragment delimiter");
    said.push(remaining);
    said
}

pub(crate) fn word(name: &str) -> &'static str {
    static WORDS: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    let words = WORDS.get_or_init(|| {
        definitions(include_str!("../templates/explanation/word.jinja")).map(|(name, _)| {
            (name.to_owned(), render_macro("word", name, context! {}))
        }).collect()
    });
    words.get(name).unwrap_or_else(|| panic!("unknown explanation word {name}"))
}

macro_rules! said {
    ($group:literal, $name:literal, {$($values:tt)*} $(, $key:ident => $fragment:expr)* $(,)?) => {
        $crate::explanation_templates::render($group, $name, minijinja::context! { $($values)* }, &[$((stringify!($key), $fragment.into())),*])
    };
}
pub(crate) use said;

#[cfg(test)]
mod tests {
    use super::*;
    use a2_battle::ActorId;
    use crate::mention::Mention;

    #[test]
    fn margin_explanations_preserve_full_unsigned_stream_counters() {
        for (counter,digits) in [(i64::MAX as u64+1,"9223372036854775808"),(u64::MAX,"18446744073709551615")] {
            let values=context! {attack=>10,aim=>0,defense=>2,helpless=>false,evasion=>"evasion",posture=>1000,posture_word=>"posture",perturbation_word=>"perturbation",perturbation=>0,stream=>1,actor=>3,counter,margin=>8,miss=>"miss",miss_below=>-1,graze=>"graze",precise=>"precise",precise_at=>10};
            let (text,spans)=render("detail","margin",values.clone(),&[]).into_parts();
            assert_eq!(text,format!("attack 10 − defense 2 (evasion at 1000‰ posture) + perturbation 0 [stream 1/actor 3/counter {digits}] = 8; miss below -1, graze below 0, precise from 10"));
            assert!(spans.is_empty());
            let adapted=context! {counter=>counter.to_string(),..values};
            assert_eq!(render("detail","margin",adapted,&[]).into_parts().0,text);
        }
    }

    #[test]
    fn fragments_keep_unicode_spans_and_literal_delimiters_when_repeated_and_reordered() {
        let actor = Marked::mention("ŉ <name> \u{1f}0\u{1e}", Mention::Combatant(ActorId(3)));
        let other = Marked::mention("狼", Mention::Combatant(ActorId(4)));
        let rendered = expand("\u{1f}1\u{1e} → \u{1f}0\u{1e}; \u{1f}0\u{1e}", &[("actor", actor), ("other", other)]);
        let (text, spans) = rendered.into_parts();
        assert_eq!(text, "狼 → ŉ <name> \u{1f}0\u{1e}; ŉ <name> \u{1f}0\u{1e}");
        assert_eq!(spans.len(), 3);
        assert_eq!(spans[0].mention, Mention::Combatant(ActorId(4)));
        assert_eq!(&text[spans[0].range.clone()], "狼");
        assert_eq!(&text[spans[1].range.clone()], "ŉ <name> \u{1f}0\u{1e}");
        assert_eq!(&text[spans[2].range.clone()], "ŉ <name> \u{1f}0\u{1e}");
    }

    #[test]
    #[should_panic(expected = "explanation template event.missing")]
    fn missing_templates_fail_loudly() { render("event", "missing", context! {}, &[]); }

    #[test]
    #[should_panic(expected = "explanation template event.guard_resolved")]
    fn missing_fields_fail_loudly() { render("event", "guard_resolved", context! {}, &[]); }
}
