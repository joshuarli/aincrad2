//! Filter expressions in function-call form: `ge(plus, 1)`, `and(ne(b, s), hidden(what-first))`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    Integer(i32),
    Name(String),
    Call { name: String, args: Vec<Source> },
}

pub(crate) const COMPARISONS: &[&str] = &["eq", "ne", "lt", "le", "ge", "gt"];

pub(crate) fn parse(source: &str) -> Result<Source, String> {
    let mut parser = Parser { source, at: 0 };
    let expression = parser.expression()?;
    parser.space();
    if parser.at != source.len() { return Err(format!("unexpected `{}`", &source[parser.at..])); }
    Ok(expression)
}

struct Parser<'a> { source: &'a str, at: usize }

impl Parser<'_> {
    fn peek(&self) -> Option<char> { self.source[self.at..].chars().next() }
    fn space(&mut self) { while self.peek().is_some_and(|c| c.is_ascii_whitespace()) { self.at += 1; } }

    fn expression(&mut self) -> Result<Source, String> {
        self.space();
        let start = self.at;
        if self.peek().is_some_and(|c| c.is_ascii_digit() || c == '-') {
            self.at += 1;
            while self.peek().is_some_and(|c| c.is_ascii_digit()) { self.at += 1; }
            return self.source[start..self.at].parse().map(Source::Integer).map_err(|_| format!("`{}` is not an integer", &self.source[start..self.at]));
        }
        while self.peek().is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ':' | '.')) { self.at += 1; }
        if start == self.at { return Err(self.peek().map_or_else(|| "expected a value".to_owned(), |c| format!("unexpected `{c}`"))); }
        let name = self.source[start..self.at].to_owned();
        self.space();
        if self.peek() != Some('(') { return Ok(Source::Name(name)); }
        self.at += 1;
        let mut args = Vec::new();
        loop {
            args.push(self.expression()?);
            self.space();
            match self.peek() {
                Some(',') => self.at += 1,
                Some(')') => { self.at += 1; break; }
                _ => return Err("expected `,` or `)`".into()),
            }
        }
        let arity_fits = match name.as_str() {
            "and" | "or" => args.len() >= 2,
            name if COMPARISONS.contains(&name) || name == "member" => args.len() == 2,
            // `not`, and every content table.
            _ => args.len() == 1,
        };
        if !arity_fits { return Err(format!("`{name}` has the wrong number of arguments")); }
        Ok(Source::Call { name, args })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_nest_and_malformed_sources_are_refused() {
        let name = |text: &str| Source::Name(text.into());
        assert_eq!(parse("and(ne(b, s), hidden(what-first))").unwrap(), Source::Call { name: "and".into(), args: vec![
            Source::Call { name: "ne".into(), args: vec![name("b"), name("s")] },
            Source::Call { name: "hidden".into(), args: vec![name("what-first")] },
        ] });
        assert_eq!(parse("ge(plus, -3)").unwrap(), Source::Call { name: "ge".into(), args: vec![name("plus"), Source::Integer(-3)] });
        for bad in ["", "eq(a)", "eq(a, b", "eq(a, b) c", "and(a)", "hidden(a, b)", "-"] { assert!(parse(bad).is_err(), "{bad}"); }
    }
}
