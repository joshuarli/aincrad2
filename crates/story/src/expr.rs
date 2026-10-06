use std::collections::{BTreeMap, BTreeSet};
use crate::model::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Expr {
    Integer(i32),
    Name(String),
    Call { name: String, args: Vec<Expr> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ExprError { Unexpected(char), Expected(&'static str), Trailing, Integer }

pub(crate) fn parse(source: &str) -> Result<Expr, ExprError> {
    let mut parser = Parser { source, at: 0 };
    let expression = parser.expression()?;
    parser.space();
    if parser.at != source.len() { return Err(ExprError::Trailing); }
    Ok(expression)
}

impl Expr {
    pub fn names(&self, out: &mut BTreeSet<String>) {
        match self {
            Self::Integer(_) => {}
            Self::Name(name) => { out.insert(name.clone()); }
            Self::Call { args, .. } => for arg in args { arg.names(out); },
        }
    }
}

struct Parser<'a> { source: &'a str, at: usize }

impl Parser<'_> {
    fn space(&mut self) { while self.source.as_bytes().get(self.at).is_some_and(u8::is_ascii_whitespace) { self.at += 1; } }

    fn expression(&mut self) -> Result<Expr, ExprError> {
        self.space();
        if self.at >= self.source.len() { return Err(ExprError::Expected("value")); }
        let start = self.at;
        if self.peek().is_some_and(|c| c.is_ascii_digit() || c == '-') {
            if self.peek() == Some('-') { self.at += 1; if !self.peek().is_some_and(|c| c.is_ascii_digit()) { return Err(ExprError::Unexpected('-')); } }
            while self.peek().is_some_and(|c| c.is_ascii_digit()) { self.at += 1; }
            return self.source[start..self.at].parse().map(Expr::Integer).map_err(|_| ExprError::Integer);
        }
        while self.peek().is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ':' | '.')) { self.at += 1; }
        if start == self.at { return Err(ExprError::Unexpected(self.peek().unwrap())); }
        let name = self.source[start..self.at].to_owned();
        self.space();
        if self.peek() != Some('(') { return Ok(Expr::Name(name)); }
        self.at += 1;
        let mut args = Vec::new();
        loop {
            self.space();
            if self.peek() == Some(')') { self.at += 1; break; }
            args.push(self.expression()?);
            self.space();
            match self.peek() {
                Some(',') => self.at += 1,
                Some(')') => { self.at += 1; break; }
                Some(c) => return Err(ExprError::Unexpected(c)),
                None => return Err(ExprError::Expected(")")),
            }
        }
        let arity = match name.as_str() {
            "eq" | "ne" | "lt" | "le" | "ge" | "gt" => 2,
            "and" | "or" => return if args.len() >= 2 { Ok(Expr::Call { name, args }) } else { Err(ExprError::Expected("two or more arguments")) },
            "not" => 1,
            _ => 1,
        };
        if args.len() != arity { return Err(ExprError::Expected("the right number of arguments")); }
        Ok(Expr::Call { name, args })
    }

    fn peek(&self) -> Option<char> { self.source[self.at..].chars().next() }
}

pub(crate) fn evaluate(
    expression: &Expr,
    bindings: &BTreeMap<String, Value>,
    current: &crate::model::Event,
    named_events: &BTreeMap<String, crate::model::Event>,
    constants: &BTreeMap<String, Value>,
    tables: &BTreeMap<String, Vec<Value>>,
) -> Result<Value, String> {
    match expression {
        Expr::Integer(value) => Ok(Value::Number(*value)),
        Expr::Name(name) => {
            if let Some(value) = constants.get(name) { return Ok(value.clone()); }
            if let Some((stage, field)) = name.split_once('.') {
                let event = named_events.get(stage).ok_or_else(|| format!("stage `{stage}` is not bound"))?;
                return event.value(field).ok_or_else(|| format!("stage `{stage}` has no field `{field}`"));
            }
            current.value(name).or_else(|| bindings.get(name).cloned()).ok_or_else(|| format!("`{name}` is not bound and is not a field of this event"))
        }
        Expr::Call { name, args } if matches!(name.as_str(), "eq" | "ne" | "lt" | "le" | "ge" | "gt" | "and" | "or" | "not") => {
            let values = args.iter().map(|arg| evaluate(arg, bindings, current, named_events, constants, tables)).collect::<Result<Vec<_>, _>>()?;
            match name.as_str() {
                "eq" => Ok(Value::Bool(values[0] == values[1])),
                "ne" => Ok(Value::Bool(values[0] != values[1])),
                "lt" | "le" | "ge" | "gt" => {
                    let (Value::Number(left), Value::Number(right)) = (&values[0], &values[1]) else { return Err(format!("`{name}` orders numbers only")); };
                    Ok(Value::Bool(match name.as_str() { "lt" => left < right, "le" => left <= right, "ge" => left >= right, _ => left > right }))
                }
                "and" => Ok(Value::Bool(values.iter().all(is_true))),
                "or" => Ok(Value::Bool(values.iter().any(is_true))),
                "not" => Ok(Value::Bool(!is_true(&values[0]))),
                _ => unreachable!(),
            }
        }
        Expr::Call { name, args } => {
            let value = evaluate(&args[0], bindings, current, named_events, constants, tables)?;
            let table = tables.get(name).ok_or_else(|| format!("unknown content table `{name}`"))?;
            Ok(Value::Bool(table.contains(&value)))
        }
    }
}

fn is_true(value: &Value) -> bool { matches!(value, Value::Bool(true)) }

/// Parses content ids in `domain:name` form into the same value used by event fields.
pub(crate) fn constant_key(domain: &str, name: &str) -> String { format!("{domain}:{name}") }
