//! The reader for content files. The format is KDL, but only the part of it the content
//! uses: nodes with positional arguments and `key=value` properties whose values are
//! quoted strings, plain decimal integers, `#true`/`#false` or bare words, `{ }` children,
//! `//` comments, and newline or `;` between nodes. Everything else KDL has (slashdash,
//! block comments, raw and multi-line strings, type annotations, floats, hex and
//! underscored numbers, `#null`, line continuations) is refused with its line and column
//! rather than read as something it is not.

use std::fmt;
use std::ops::Range;

/// Content arithmetic is signed; the upper unsigned range is retained for seeds
/// and native budgets. Parsed nonnegative values through i64::MAX use Integer.
#[derive(Clone, Debug, PartialEq)]
pub enum Value { String(String), Integer(i64), UnsignedInteger(u64), Bool(bool) }

impl Value {
    pub fn as_string(&self) -> Option<&str> { if let Value::String(text) = self { Some(text) } else { None } }
    pub fn as_integer(&self) -> Option<i64> { if let Value::Integer(number) = self { Some(*number) } else { None } }
    /// Nonnegative integers retain the full seed and native-budget domain.
    pub fn as_unsigned_integer(&self) -> Option<u64> {
        match self { Value::Integer(number) => u64::try_from(*number).ok(), Value::UnsignedInteger(number) => Some(*number), _ => None }
    }
    pub fn as_bool(&self) -> Option<bool> { if let Value::Bool(flag) = self { Some(*flag) } else { None } }
}

impl From<String> for Value { fn from(text: String) -> Value { Value::String(text) } }

/// A positional argument (no name) or a property.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry { name: Option<String>, value: Value, value_span: Range<usize> }

impl Entry {
    pub fn name(&self) -> Option<&str> { self.name.as_deref() }
    pub fn value(&self) -> &Value { &self.value }
    /// The value token in normalized source text; synthetic entries have no source span.
    pub fn value_span(&self) -> Range<usize> { self.value_span.clone() }
}

/// `children` is `None` for a node written without braces and `Some` (possibly empty) for one written with them.
#[derive(Clone, Debug, PartialEq)]
pub struct Node { name: String, entries: Vec<Entry>, children: Option<Vec<Node>>, line: usize, span: Range<usize> }

impl Node {
    /// A node that was not read from a file: it has no line and no source text.
    pub fn new(name: &str) -> Node { Node { name: name.to_owned(), entries: Vec::new(), children: None, line: 0, span: 0..0 } }
    /// Adds a positional argument.
    pub fn push(&mut self, value: impl Into<Value>) { self.entries.push(Entry { name: None, value: value.into(), value_span: 0..0 }); }
    pub fn name(&self) -> &str { &self.name }
    pub fn entries(&self) -> &[Entry] { &self.entries }
    pub fn children(&self) -> Option<&[Node]> { self.children.as_deref() }
    pub fn ensure_children(&mut self) -> &mut Vec<Node> { self.children.get_or_insert_with(Vec::new) }
    /// The line the node's name is on, counting from 1.
    pub fn line(&self) -> usize { self.line }
    /// Where the node is in the text it was read from: its name through its closing brace or last entry.
    pub fn span(&self) -> Range<usize> { self.span.clone() }
    /// The `index`th positional argument; properties are not counted.
    pub fn arg(&self, index: usize) -> Option<&Value> { self.entries.iter().filter(|entry| entry.name.is_none()).nth(index).map(Entry::value) }
    pub fn prop(&self, name: &str) -> Option<&Value> { self.entries.iter().find(|entry| entry.name.as_deref() == Some(name)).map(Entry::value) }
    pub(crate) fn arg_mut(&mut self, index: usize) -> Option<&mut Value> { self.entries.iter_mut().filter(|entry| entry.name.is_none()).nth(index).map(|entry| &mut entry.value) }
    pub(crate) fn prop_mut(&mut self, name: &str) -> Option<&mut Value> { self.entries.iter_mut().find(|entry| entry.name.as_deref() == Some(name)).map(|entry| &mut entry.value) }
    pub(crate) fn push_prop(&mut self, name: &str, value: Value) { self.entries.push(Entry {name:Some(name.to_owned()),value,value_span:0..0}); }
}

/// Where and why a file was refused; the line and column count from 1.
#[derive(Debug, PartialEq)]
pub struct ParseError { pub line: usize, pub column: usize, pub message: String }

impl fmt::Display for ParseError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result { write!(out, "{}:{}: {}", self.line, self.column, self.message) }
}

pub fn parse(text: &str) -> Result<Vec<Node>, ParseError> {
    let mut reader = Reader { text, at: 0, line: 1, line_start: 0 };
    reader.nodes(None)
}

/// Characters that end a bare word.
fn ends_word(c: char) -> bool { c.is_whitespace() || matches!(c, '\\' | '/' | '(' | ')' | '{' | '}' | ';' | '[' | ']' | '"' | '#' | '=') }

#[derive(Clone, Copy)]
struct Mark { line: usize, at: usize, line_start: usize }

struct Reader<'t> { text: &'t str, at: usize, line: usize, line_start: usize }

impl Reader<'_> {
    fn peek(&self) -> Option<char> {
        match self.text.as_bytes().get(self.at) { Some(byte) if *byte < 0x80 => Some(*byte as char), Some(_) => self.text[self.at..].chars().next(), None => None }
    }
    fn peek_second(&self) -> Option<char> { self.text[self.at..].chars().nth(1) }
    fn at_newline(&self) -> bool {
        let bytes = self.text.as_bytes();
        match bytes.get(self.at) { Some(b'\n') => true, Some(b'\r') => bytes.get(self.at + 1) == Some(&b'\n'), _ => false }
    }
    fn bump(&mut self) {
        let bytes = self.text.as_bytes();
        match bytes.get(self.at) {
            Some(b'\n') => { self.at += 1; self.line += 1; self.line_start = self.at; }
            Some(b'\r') if bytes.get(self.at + 1) == Some(&b'\n') => { self.at += 2; self.line += 1; self.line_start = self.at; }
            Some(byte) if *byte < 0x80 => self.at += 1,
            Some(_) => if let Some(c) = self.peek() { self.at += c.len_utf8(); },
            None => {}
        }
    }
    /// A place to report from later. The column is counted only when an error is built, since
    /// almost every mark is never reported.
    fn mark(&self) -> Mark { Mark { line: self.line, at: self.at, line_start: self.line_start } }
    fn refuse(&self, mark: Mark, message: impl Into<String>) -> ParseError {
        ParseError { line: mark.line, column: self.text[mark.line_start..mark.at].chars().count() + 1, message: message.into() }
    }
    fn error<T>(&self, message: impl Into<String>) -> Result<T, ParseError> { Err(self.refuse(self.mark(), message)) }

    /// Spaces, tabs and a `//` comment, up to but not including the newline. Says whether there was any.
    fn skip_inline(&mut self) -> Result<bool, ParseError> {
        let start = self.at;
        loop {
            match self.peek() {
                Some(' ' | '\t') => self.bump(),
                Some('/') => match self.peek_second() {
                    Some('/') => while self.peek().is_some() && !self.at_newline() { self.bump(); },
                    Some('-') => return self.error("`/-` (slashdash) is not supported by this reader"),
                    Some('*') => return self.error("`/*` (block comments) is not supported by this reader; use `//`"),
                    _ => return self.error("unexpected `/`"),
                },
                Some('\\') => return self.error("`\\` (line continuation) is not supported by this reader"),
                Some(c) if c.is_whitespace() && !self.at_newline() => return self.error(format!("unsupported whitespace character {c:?}; use spaces and tabs")),
                _ => return Ok(self.at > start),
            }
        }
    }

    /// The nodes up to the end of the text, or, inside braces opened at `open`, up to their closing brace.
    fn nodes(&mut self, open: Option<Mark>) -> Result<Vec<Node>, ParseError> {
        let mut nodes = Vec::new();
        loop {
            self.skip_inline()?;
            match self.peek() {
                None => return match open { None => Ok(nodes), Some(open) => Err(self.refuse(open, "`{` is never closed")) },
                Some('}') if open.is_some() => { self.bump(); return Ok(nodes); }
                Some('}') => return self.error("`}` closes no `{`"),
                Some(';') => self.bump(),
                Some(_) if self.at_newline() => self.bump(),
                Some(_) => nodes.push(self.node()?),
            }
        }
    }

    fn node(&mut self) -> Result<Node, ParseError> {
        let (start, line) = (self.at, self.line);
        let name = match self.peek() {
            Some('"') => self.quoted()?,
            _ => self.bare_name()?,
        };
        let mut node = Node { name, entries: Vec::new(), children: None, line, span: start..self.at };
        loop {
            let separated = self.skip_inline()?;
            match self.peek() {
                None | Some(';' | '}') => break,
                Some(_) if self.at_newline() => break,
                Some('{') => {
                    let open = self.mark();
                    self.bump();
                    node.children = Some(self.nodes(Some(open))?);
                    node.span.end = self.at;
                    self.skip_inline()?;
                    return match self.peek() {
                        None | Some(';' | '}') => Ok(node),
                        Some(_) if self.at_newline() => Ok(node),
                        Some(c) => self.error(format!("unexpected `{c}` after the closing `}}`: a node ends there")),
                    };
                }
                Some(c) if !separated => return self.error(format!("expected a space before `{c}`")),
                Some(_) => {
                    let at = self.mark();
                    let entry = self.entry()?;
                    if let Some(name) = entry.name().filter(|name| node.prop(name).is_some()) { return Err(self.refuse(at, format!("property `{name}` is given twice"))); }
                    node.entries.push(entry);
                    node.span.end = self.at;
                }
            }
        }
        Ok(node)
    }

    /// One argument or one property.
    fn entry(&mut self) -> Result<Entry, ParseError> {
        let at = self.mark();
        let start = self.at;
        let first = self.value()?;
        let first_span = start..self.at;
        let followed_by_equals = { let before = (self.at, self.line, self.line_start); self.skip_inline()?; let found = self.peek() == Some('='); (self.at, self.line, self.line_start) = before; found };
        if !followed_by_equals { return Ok(Entry { name: None, value: first, value_span: first_span }); }
        let Value::String(name) = first else { return Err(self.refuse(at, "a property name is a word or a quoted string".to_owned())) };
        self.skip_inline()?;
        self.bump();
        self.skip_inline()?;
        if self.peek().is_none_or(|c| self.at_newline() || ";{}".contains(c)) { return self.error(format!("property `{name}` has no value")); }
        let start = self.at;
        let value = self.value()?;
        Ok(Entry { name: Some(name), value, value_span: start..self.at })
    }

    fn value(&mut self) -> Result<Value, ParseError> {
        match self.peek() {
            Some('"') => Ok(Value::String(self.quoted()?)),
            Some('#') => {
                let at = self.mark();
                self.bump();
                let word = self.word();
                match word.as_str() {
                    "true" => Ok(Value::Bool(true)),
                    "false" => Ok(Value::Bool(false)),
                    "null" => Err(self.refuse(at, "`#null` is not supported by this reader".to_owned())),
                    _ if word.is_empty() && matches!(self.peek(), Some('"' | '#')) => Err(self.refuse(at, "raw strings are not supported by this reader".to_owned())),
                    _ => Err(self.refuse(at, format!("`#{word}` is not supported by this reader; only `#true` and `#false`"))),
                }
            }
            Some('(') => self.error("type annotations are not supported by this reader"),
            Some(c @ ('{' | '}' | ')' | '[' | ']' | '=' | ';')) => self.error(format!("expected a value, found `{c}`")),
            _ => {
                let at = self.mark();
                let word = self.word();
                if word.is_empty() { return self.error("expected a value"); }
                let digits = word.strip_prefix(['+', '-']).unwrap_or(&word);
                if digits.starts_with(|c: char| c.is_ascii_digit()) || digits.strip_prefix('.').is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit())) {
                    let refusal = if digits.chars().all(|c| c.is_ascii_digit()) { None }
                        else if digits.starts_with("0x") || digits.starts_with("0o") || digits.starts_with("0b") || digits.contains('_') { Some("hex, octal, binary and underscored numbers are not supported by this reader") }
                        else if digits.contains(['.', 'e', 'E']) { Some("floats are not supported by this reader") }
                        else { Some("a number is a plain decimal integer") };
                    if let Some(message) = refusal { return Err(self.refuse(at, message.to_owned())); }
                    return word.parse::<i64>().map(Value::Integer)
                        .or_else(|_| word.parse::<u64>().map(Value::UnsignedInteger))
                        .map_err(|_| self.refuse(at, format!("`{word}` is outside the supported integer range -9223372036854775808..=18446744073709551615")));
                }
                if matches!(word.as_str(), "true" | "false" | "null" | "inf" | "-inf" | "nan") { return Err(self.refuse(at, format!("`{word}` must be written `#{word}` or quoted; a bare word cannot be a keyword"))); }
                Ok(Value::String(word))
            }
        }
    }

    /// A run of word characters, possibly empty.
    fn word(&mut self) -> String {
        let start = self.at;
        while self.peek().is_some_and(|c| !ends_word(c)) { self.bump(); }
        self.text[start..self.at].to_owned()
    }

    fn bare_name(&mut self) -> Result<String, ParseError> {
        if let Some(c) = self.peek().filter(|c| ends_word(*c)) { return self.error(format!("expected a node name, found `{c}`")); }
        let at = self.mark();
        match self.value()? {
            Value::String(name) => Ok(name),
            _ => Err(self.refuse(at, "a node name is a word or a quoted string".to_owned())),
        }
    }

    /// A double-quoted string on one line; `\"`, `\\`, `\n` and `\t` are the escapes.
    fn quoted(&mut self) -> Result<String, ParseError> {
        let at = self.mark();
        if self.text[self.at..].starts_with("\"\"\"") { return self.error("multi-line strings are not supported by this reader"); }
        self.bump();
        let mut out = String::new();
        loop {
            match self.peek() {
                None => return Err(self.refuse(at, "string is never closed".to_owned())),
                Some(_) if self.at_newline() => return Err(self.refuse(at, "string is never closed on its line".to_owned())),
                Some('"') => { self.bump(); return Ok(out); }
                Some('\\') => {
                    self.bump();
                    match self.peek() {
                        Some('"') => out.push('"'),
                        Some('\\') => out.push('\\'),
                        Some('n') => out.push('\n'),
                        Some('t') => out.push('\t'),
                        other => return self.error(format!("unsupported escape `\\{}`; the escapes are \\\" \\\\ \\n \\t", other.map(String::from).unwrap_or_default())),
                    }
                    self.bump();
                }
                Some(c) => { out.push(c); self.bump(); }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(text: &str) -> Node { let mut nodes = parse(text).unwrap(); assert_eq!(nodes.len(), 1, "{text:?}"); nodes.remove(0) }
    fn refused(text: &str) -> (usize, usize, String) { let error = parse(text).expect_err(text); (error.line, error.column, error.message) }
    fn string(text: &str) -> Value { Value::String(text.to_owned()) }

    #[test]
    fn integer_tokens_outside_the_supported_domain_are_refused() {
        for token in ["-9223372036854775809","18446744073709551616","+18446744073709551616"] {
            assert!(parse(&format!("number {token}")).is_err(),"{token}");
        }
    }

    #[test]
    fn decimal_integers_preserve_signed_and_unsigned_boundaries() {
        for (text, signed, unsigned) in [
            ("-9223372036854775808", Some(i64::MIN), None),
            ("9223372036854775807", Some(i64::MAX), Some(i64::MAX as u64)),
            ("+9223372036854775807", Some(i64::MAX), Some(i64::MAX as u64)),
            ("+9223372036854775808", None, Some(1u64 << 63)),
            ("18446744073709551615", None, Some(u64::MAX)),
            ("+18446744073709551615", None, Some(u64::MAX)),
            ("9223372036854775808", None, Some(1u64 << 63)),
            ("+00042", Some(42), Some(42)),
            ("+0", Some(0), Some(0)),
            ("-0", Some(0), Some(0)),
        ] {
            let node=one(&format!("number {text} value={text}"));
            for value in [node.arg(0).unwrap(),node.prop("value").unwrap()] {
                assert_eq!(value.as_integer(),signed,"{text}");
                assert_eq!(value.as_unsigned_integer(),unsigned,"{text}");
            }
        }
        for text in ["-9223372036854775809","18446744073709551616","+18446744073709551616"] {
            let (line,column,message)=refused(&format!("number {text}"));
            assert_eq!((line,column),(1,8));
            assert!(message.contains("outside the supported integer range"),"{message}");
        }
    }

    #[test]
    fn integer_spans_and_errors_use_bytes_and_unicode_scalar_columns() {
        let text="é 1\r\n名 -9223372036854775808 value=18446744073709551615\r\n";
        let mut nodes=parse(text).unwrap();
        assert_eq!(nodes[1].line(),2);
        assert_eq!(&text[nodes[1].span()],"名 -9223372036854775808 value=18446744073709551615");
        assert_eq!(&text[nodes[1].entries()[0].value_span()],"-9223372036854775808");
        assert_eq!(&text[nodes[1].entries()[1].value_span()],"18446744073709551615");
        let span=nodes[1].entries()[0].value_span();
        let node_span=nodes[1].span();
        *nodes[1].arg_mut(0).unwrap()=Value::Integer(7);
        *nodes[1].prop_mut("value").unwrap()=Value::Integer(9);
        nodes[1].push_prop("synthetic",Value::Integer(3));
        assert_eq!(nodes[1].arg(0).and_then(Value::as_integer),Some(7));
        assert_eq!(nodes[1].entries()[0].value_span(),span);
        assert_eq!(nodes[1].span(),node_span);
        assert_eq!(nodes[1].entries()[2].value_span(),0..0);
        assert_eq!(refused("é 1\r\n名 18446744073709551616").0,2);
        assert_eq!(refused("é 1\r\n名 18446744073709551616").1,3);
        assert_eq!(refused("é 1\r\n名 a=1 a=2").1,7);
        assert_eq!(refused("é 名=18446744073709551616").1,5);
        let nested="é { 名 -1 value=9223372036854775808; }";
        let parent=one(nested);
        let child=&parent.children().unwrap()[0];
        assert_eq!(&nested[parent.span()],nested);
        assert_eq!(&nested[child.span()],"名 -1 value=9223372036854775808");
        assert_eq!(&nested[child.entries()[1].value_span()],"9223372036854775808");
    }

    #[test]
    fn numeric_narrowing_keeps_the_existing_decimal_dialect() {
        for text in [".5","-.5","1e3","+0x10","1_000","1abc"] {
            assert!(parse(&format!("number {text}")).is_err(),"{text}");
        }
        for text in ["+","-","--1"] {
            assert_eq!(one(&format!("word {text}")).arg(0),Some(&string(text)));
        }
    }

    #[test]
    fn every_value_kind_is_read() {
        let node = one("item \"a b\" 42 -7 #true #false word-like");
        let values: Vec<_> = node.entries().iter().map(|entry| entry.value().clone()).collect();
        assert_eq!(values, [string("a b"), Value::Integer(42), Value::Integer(-7), Value::Bool(true), Value::Bool(false), string("word-like")]);
        assert_eq!((node.name(), node.line(), node.children()), ("item", 1, None));
    }

    #[test]
    fn properties_are_named_and_do_not_count_as_arguments() {
        let node = one("hit \"sword\" power=14 channel=\"slash\" 3 gate=#true");
        assert_eq!((node.arg(0), node.arg(1), node.arg(2)), (Some(&string("sword")), Some(&Value::Integer(3)), None));
        assert_eq!((node.prop("power"), node.prop("channel"), node.prop("gate"), node.prop("missing")), (Some(&Value::Integer(14)), Some(&string("slash")), Some(&Value::Bool(true)), None));
        assert_eq!(node.entries()[1].name(), Some("power"));
        assert_eq!(one("n \"k\"=1 key = 2").entries().iter().map(Entry::name).collect::<Vec<_>>(), [Some("k"), Some("key")]);
    }

    #[test]
    fn children_nest_and_an_empty_block_differs_from_none() {
        let node = one("outer 1 {\n  inner \"x\" {\n    leaf 2\n  }\n  other\n}\n");
        let inner = &node.children().unwrap()[0];
        assert_eq!((inner.name(), inner.line(), inner.children().unwrap()[0].line()), ("inner", 2, 3));
        assert_eq!(node.children().unwrap()[1].children(), None);
        assert_eq!(one("empty {}").children(), Some(&[][..]));
    }

    #[test]
    fn comments_semicolons_and_blank_lines_separate_nodes() {
        let nodes = parse("// first\na 1 // trailing\n\n  // indented\nb 2; c 3\nd {\n  // inside\n  e\n}\n").unwrap();
        assert_eq!(nodes.iter().map(|node| (node.name(), node.line())).collect::<Vec<_>>(), [("a", 2), ("b", 5), ("c", 5), ("d", 6)]);
        assert_eq!(nodes[0].entries().len(), 1);
        assert_eq!(parse("").unwrap(), []);
        assert_eq!(one("a;").name(), "a");
    }

    #[test]
    fn string_escapes_are_read() {
        assert_eq!(one(r#"a "q\"b\\c\nd\te""#).arg(0), Some(&string("q\"b\\c\nd\te")));
    }

    #[test]
    fn crlf_is_a_newline_and_counts_lines() {
        let nodes = parse("a 1\r\nb {\r\n  c\r\n}\r\nd\r\n").unwrap();
        assert_eq!(nodes.iter().map(|node| node.line()).collect::<Vec<_>>(), [1, 2, 5]);
        assert_eq!(nodes[1].children().unwrap()[0].line(), 3);
    }

    #[test]
    fn a_node_knows_its_text() {
        let text = "// c\nfoo \"a\"  b=1  // note\nbar {\n  baz\n}  // end\n";
        let nodes = parse(text).unwrap();
        assert_eq!((&text[nodes[0].span()], &text[nodes[1].span()]), ("foo \"a\"  b=1", "bar {\n  baz\n}"));
    }

    #[test]
    fn what_is_not_in_the_subset_is_refused_where_it_is() {
        assert_eq!(refused("a \"never closed\nb"), (1, 3, "string is never closed on its line".to_owned()));
        assert_eq!(refused("a \"never closed"), (1, 3, "string is never closed".to_owned()));
        assert_eq!(refused("a {\n  b {\n  }\n"), (1, 3, "`{` is never closed".to_owned()));
        assert_eq!(refused("a\n}\n"), (2, 1, "`}` closes no `{`".to_owned()));
        assert_eq!(refused("a 1\nb 2.5"), (2, 3, "floats are not supported by this reader".to_owned()));
        assert_eq!(refused("a 1\n/- b 2"), (2, 1, "`/-` (slashdash) is not supported by this reader".to_owned()));
        assert_eq!(refused("a key=\nb"), (1, 7, "property `key` has no value".to_owned()));
        assert_eq!(refused("a {\n}  b"), (2, 4, "unexpected `b` after the closing `}`: a node ends there".to_owned()));
        assert_eq!(refused("a 1 /* x */"), (1, 5, "`/*` (block comments) is not supported by this reader; use `//`".to_owned()));
        assert_eq!(refused("a #null"), (1, 3, "`#null` is not supported by this reader".to_owned()));
        assert_eq!(refused("a 0x10"), (1, 3, "hex, octal, binary and underscored numbers are not supported by this reader".to_owned()));
        assert_eq!(refused("a (u8)1"), (1, 3, "type annotations are not supported by this reader".to_owned()));
        assert_eq!(refused("a \"x\\q\""), (1, 6, "unsupported escape `\\q`; the escapes are \\\" \\\\ \\n \\t".to_owned()));
        assert_eq!(refused("a true"), (1, 3, "`true` must be written `#true` or quoted; a bare word cannot be a keyword".to_owned()));
        assert_eq!(refused("a x=1 y=2 x=3"), (1, 11, "property `x` is given twice".to_owned()));
        assert_eq!(refused("a 1 \\\n 2").2, "`\\` (line continuation) is not supported by this reader");
    }

    /// Everything authored in the repository, overlays and test fixtures included, stays inside what the reader accepts.
    #[test]
    fn every_kdl_file_in_the_repository_is_readable() {
        fn walk(dir: &std::path::Path, found: &mut usize) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() { walk(&path, found); }
                else if path.extension().is_some_and(|extension| extension == "kdl") {
                    parse(&std::fs::read_to_string(&path).unwrap()).unwrap_or_else(|error| panic!("{}:{error}", path.display()));
                    *found += 1;
                }
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut found = 0;
        for tree in ["content", "tests", "experiments"] { walk(&root.join(tree), &mut found); }
        assert!(found > 200, "found {found} files");
    }
}
