//! Verification wire v1: strict JSON Lines. The rules are in `verification/protocol/SPEC.md`;
//! the Lean oracle implements the same grammar independently.
//!
//! Nothing here decides what an operation means. This module parses and encodes
//! records and nothing more.

use std::fmt;

use crate::ops::{self, BoundOp};
use crate::profiles::Profile;

pub const VERSION: u32 = 1;
pub const MAX_LINE_BYTES: usize = 4096;
pub const MAX_DEPTH: usize = 8;

/// Every reason a record is refused at the protocol level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorCode {
    Oversized,
    EmptyRecord,
    MalformedJson,
    MalformedNumber,
    TooDeep,
    ExtraRecord,
    DuplicateKey,
    WrongType,
    MissingKey,
    UnknownKey,
    KeyOrder,
    UnknownVersion,
    BadId,
    UnknownProfile,
    UnknownOp,
    OutOfRange,
}

impl ErrorCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Oversized => "oversized",
            Self::EmptyRecord => "empty-record",
            Self::MalformedJson => "malformed-json",
            Self::MalformedNumber => "malformed-number",
            Self::TooDeep => "too-deep",
            Self::ExtraRecord => "extra-record",
            Self::DuplicateKey => "duplicate-key",
            Self::WrongType => "wrong-type",
            Self::MissingKey => "missing-key",
            Self::UnknownKey => "unknown-key",
            Self::KeyOrder => "key-order",
            Self::UnknownVersion => "unknown-version",
            Self::BadId => "bad-id",
            Self::UnknownProfile => "unknown-profile",
            Self::UnknownOp => "unknown-op",
            Self::OutOfRange => "out-of-range",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

type Parsed<T> = Result<T, ErrorCode>;

/// A parsed JSON value. Objects keep document order and duplicates; numbers keep their
/// digits because the wire never needs their numeric value in the JSON layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

struct Scanner<'a> {
    s: &'a [u8],
    i: usize,
}

impl Scanner<'_> {
    fn ws(&mut self) {
        while matches!(self.s.get(self.i), Some(b' ' | b'\t')) {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }

    fn value(&mut self, depth: usize) -> Parsed<Json> {
        self.ws();
        match self.peek() {
            Some(b'{') => self.object(depth + 1),
            Some(b'[') => self.array(depth + 1),
            Some(b'"') => self.string().map(Json::Str),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(b't') => self.literal(b"true", Json::Bool(true)),
            Some(b'f') => self.literal(b"false", Json::Bool(false)),
            Some(b'n') => self.literal(b"null", Json::Null),
            _ => Err(ErrorCode::MalformedJson),
        }
    }

    fn literal(&mut self, word: &[u8], value: Json) -> Parsed<Json> {
        if self.s[self.i..].starts_with(word) {
            self.i += word.len();
            Ok(value)
        } else {
            Err(ErrorCode::MalformedJson)
        }
    }

    fn number(&mut self) -> Parsed<Json> {
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.i += 1;
        }
        match self.peek() {
            Some(b'0') => {
                self.i += 1;
                if matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err(ErrorCode::MalformedNumber);
                }
            }
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.i += 1;
                }
            }
            _ => return Err(ErrorCode::MalformedNumber),
        }
        if matches!(self.peek(), Some(b'.' | b'e' | b'E')) {
            return Err(ErrorCode::MalformedNumber);
        }
        Ok(Json::Num(String::from_utf8_lossy(&self.s[start..self.i]).into_owned()))
    }

    fn string(&mut self) -> Parsed<String> {
        self.i += 1; // opening quote
        let start = self.i;
        loop {
            match self.peek() {
                Some(b'"') => {
                    let out = String::from_utf8_lossy(&self.s[start..self.i]).into_owned();
                    self.i += 1;
                    return Ok(out);
                }
                Some(0x20..=0x21 | 0x23..=0x5b | 0x5d..=0x7e) => self.i += 1,
                _ => return Err(ErrorCode::MalformedJson),
            }
        }
    }

    fn array(&mut self, depth: usize) -> Parsed<Json> {
        if depth > MAX_DEPTH {
            return Err(ErrorCode::TooDeep);
        }
        self.i += 1;
        let mut items = Vec::new();
        self.ws();
        if self.peek() == Some(b']') {
            self.i += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.value(depth)?);
            self.ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(b']') => {
                    self.i += 1;
                    return Ok(Json::Arr(items));
                }
                _ => return Err(ErrorCode::MalformedJson),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Parsed<Json> {
        if depth > MAX_DEPTH {
            return Err(ErrorCode::TooDeep);
        }
        self.i += 1;
        let mut members = Vec::new();
        self.ws();
        if self.peek() == Some(b'}') {
            self.i += 1;
            return Ok(Json::Obj(members));
        }
        loop {
            self.ws();
            if self.peek() != Some(b'"') {
                return Err(ErrorCode::MalformedJson);
            }
            let key = self.string()?;
            self.ws();
            if self.peek() != Some(b':') {
                return Err(ErrorCode::MalformedJson);
            }
            self.i += 1;
            let v = self.value(depth)?;
            members.push((key, v));
            self.ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(b'}') => {
                    self.i += 1;
                    return Ok(Json::Obj(members));
                }
                _ => return Err(ErrorCode::MalformedJson),
            }
        }
    }
}

fn first_duplicate(v: &Json) -> bool {
    match v {
        Json::Obj(members) => {
            for (i, (k, _)) in members.iter().enumerate() {
                if members[..i].iter().any(|(p, _)| p == k) {
                    return true;
                }
            }
            members.iter().any(|(_, m)| first_duplicate(m))
        }
        Json::Arr(items) => items.iter().any(first_duplicate),
        _ => false,
    }
}

/// Stages 1 to 4 of the record rules: size, emptiness, syntax, trailing records, duplicates.
pub fn parse_record(line: &str) -> Parsed<Json> {
    if line.len() > MAX_LINE_BYTES {
        return Err(ErrorCode::Oversized);
    }
    if line.trim_matches([' ', '\t']).is_empty() {
        return Err(ErrorCode::EmptyRecord);
    }
    let mut sc = Scanner { s: line.as_bytes(), i: 0 };
    let value = sc.value(0)?;
    sc.ws();
    match sc.peek() {
        None => {}
        Some(b'{') => return Err(ErrorCode::ExtraRecord),
        Some(_) => return Err(ErrorCode::MalformedJson),
    }
    if first_duplicate(&value) {
        return Err(ErrorCode::DuplicateKey);
    }
    Ok(value)
}

/// The result classes of one step of the model. The payload of `Applied` is an object
/// the operation owns; classes are short kebab-case tokens the operation names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultClass {
    Applied(Json),
    Refused(String),
    Yielded,
    Ended,
    IntegrityFailure(String),
}

/// A request that parsed: the operation's arguments are decoded and checked.
pub struct Request {
    pub id: String,
    pub profile: Profile,
    pub op: &'static str,
    pub bound: Box<dyn BoundOp>,
}

pub(crate) fn keys_exact(members: &[(String, Json)], expected: &[&str]) -> Parsed<()> {
    if members.iter().any(|(k, _)| !expected.contains(&k.as_str())) {
        return Err(ErrorCode::UnknownKey);
    }
    if expected.iter().any(|e| !members.iter().any(|(k, _)| k == e)) {
        return Err(ErrorCode::MissingKey);
    }
    if members.iter().map(|(k, _)| k.as_str()).ne(expected.iter().copied()) {
        return Err(ErrorCode::KeyOrder);
    }
    Ok(())
}

pub(crate) fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Exact decimal i64: `0` or `-?[1-9][0-9]*`, no `+`, no `-0`, within i64.
pub(crate) fn parse_i64(s: &str) -> Parsed<i64> {
    let digits = s.strip_prefix('-').unwrap_or(s);
    let well_formed = match digits.as_bytes() {
        [b'0'] => s == "0",
        [b'1'..=b'9', rest @ ..] => rest.iter().all(u8::is_ascii_digit),
        _ => false,
    };
    if !well_formed {
        return Err(ErrorCode::MalformedNumber);
    }
    s.parse::<i64>().map_err(|_| ErrorCode::OutOfRange)
}

pub fn parse_request(line: &str) -> Parsed<Request> {
    let Json::Obj(top) = parse_record(line)? else {
        return Err(ErrorCode::WrongType);
    };
    match top.iter().find(|(k, _)| k == "v") {
        None => return Err(ErrorCode::MissingKey),
        Some((_, Json::Num(n))) if n == "1" => {}
        Some((_, Json::Num(_))) => return Err(ErrorCode::UnknownVersion),
        Some(_) => return Err(ErrorCode::WrongType),
    }
    keys_exact(&top, &["v", "id", "profile", "op"])?;
    let Json::Str(id) = &top[1].1 else { return Err(ErrorCode::WrongType) };
    if !valid_id(id) {
        return Err(ErrorCode::BadId);
    }
    let Json::Str(profile) = &top[2].1 else { return Err(ErrorCode::WrongType) };
    let profile = Profile::of_id(profile).ok_or(ErrorCode::UnknownProfile)?;
    let Json::Obj(op) = &top[3].1 else { return Err(ErrorCode::WrongType) };
    let [(name, body)] = op.as_slice() else { return Err(ErrorCode::WrongType) };
    let entry = ops::find_pure(name).ok_or(ErrorCode::UnknownOp)?;
    let Json::Obj(_) = body else { return Err(ErrorCode::WrongType) };
    let bound = entry.bind(body)?;
    Ok(Request { id: id.clone(), profile, op: entry.name(), bound })
}

/// A canonical result object: the variant name and its body.
pub fn encode_result(o: &ResultClass) -> String {
    match o {
        ResultClass::Applied(body) => format!("{{\"applied\":{}}}", encode_json(body)),
        ResultClass::Refused(c) => format!("{{\"refused\":{{\"class\":\"{c}\"}}}}"),
        ResultClass::Yielded => "{\"yielded\":{}}".to_string(),
        ResultClass::Ended => "{\"ended\":{}}".to_string(),
        ResultClass::IntegrityFailure(c) => {
            format!("{{\"integrity-failure\":{{\"class\":\"{c}\"}}}}")
        }
    }
}

/// Compact JSON of a parsed value, in document order. Strings need no escaping: the
/// grammar admits no character that has one.
pub fn encode_json(v: &Json) -> String {
    match v {
        Json::Null => "null".to_string(),
        Json::Bool(b) => b.to_string(),
        Json::Num(n) => n.clone(),
        Json::Str(s) => format!("\"{s}\""),
        Json::Arr(items) => {
            format!("[{}]", items.iter().map(encode_json).collect::<Vec<_>>().join(","))
        }
        Json::Obj(ms) => format!(
            "{{{}}}",
            ms.iter()
                .map(|(k, v)| format!("\"{k}\":{}", encode_json(v)))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Response {
    pub id: String,
    pub profile: Profile,
    pub implementation: String,
    pub outcome: ResultClass,
}

pub fn encode_response(r: &Response) -> String {
    format!(
        "{{\"v\":{VERSION},\"id\":\"{}\",\"profile\":\"{}\",\"impl\":\"{}\",\"result\":{}}}",
        r.id,
        r.profile.id(),
        r.implementation,
        encode_result(&r.outcome)
    )
}

pub fn encode_error(code: ErrorCode, line: usize) -> String {
    format!("{{\"v\":{VERSION},\"error\":{{\"code\":\"{code}\",\"line\":{line}}}}}")
}

pub fn encode_request(r: &Request) -> String {
    format!(
        "{{\"v\":{VERSION},\"id\":\"{}\",\"profile\":\"{}\",\"op\":{{\"{}\":{}}}}}",
        r.id,
        r.profile.id(),
        r.op,
        r.bound.encode_args()
    )
}

/// A response line as read back from a peer: either a result or a protocol error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    Result(Response),
    Error { code: String, line: u64 },
}

fn valid_class(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Strictly parses one response record. Errors here are protocol failures of the peer.
pub fn parse_reply(line: &str) -> Parsed<Reply> {
    let Json::Obj(top) = parse_record(line)? else {
        return Err(ErrorCode::WrongType);
    };
    match top.iter().find(|(k, _)| k == "v") {
        Some((_, Json::Num(n))) if n == "1" => {}
        Some((_, Json::Num(_))) => return Err(ErrorCode::UnknownVersion),
        _ => return Err(ErrorCode::WrongType),
    }
    if top.len() == 2 {
        keys_exact(&top, &["v", "error"])?;
        let Json::Obj(e) = &top[1].1 else { return Err(ErrorCode::WrongType) };
        keys_exact(e, &["code", "line"])?;
        let (Json::Str(code), Json::Num(n)) = (&e[0].1, &e[1].1) else {
            return Err(ErrorCode::WrongType);
        };
        let line = n.parse::<u64>().map_err(|_| ErrorCode::OutOfRange)?;
        return Ok(Reply::Error { code: code.clone(), line });
    }
    keys_exact(&top, &["v", "id", "profile", "impl", "result"])?;
    let (Json::Str(id), Json::Str(profile), Json::Str(implementation), Json::Obj(result)) =
        (&top[1].1, &top[2].1, &top[3].1, &top[4].1)
    else {
        return Err(ErrorCode::WrongType);
    };
    let profile = Profile::of_id(profile).ok_or(ErrorCode::UnknownProfile)?;
    let [(variant, body)] = result.as_slice() else { return Err(ErrorCode::WrongType) };
    let Json::Obj(fields) = body else { return Err(ErrorCode::WrongType) };
    let class = |fields: &[(String, Json)]| -> Parsed<String> {
        keys_exact(fields, &["class"])?;
        let Json::Str(s) = &fields[0].1 else { return Err(ErrorCode::WrongType) };
        if valid_class(s) { Ok(s.clone()) } else { Err(ErrorCode::UnknownKey) }
    };
    let outcome = match variant.as_str() {
        "applied" => ResultClass::Applied(body.clone()),
        "refused" => ResultClass::Refused(class(fields)?),
        "integrity-failure" => ResultClass::IntegrityFailure(class(fields)?),
        "yielded" => {
            keys_exact(fields, &[])?;
            ResultClass::Yielded
        }
        "ended" => {
            keys_exact(fields, &[])?;
            ResultClass::Ended
        }
        _ => return Err(ErrorCode::UnknownKey),
    };
    Ok(Reply::Result(Response {
        id: id.clone(),
        profile,
        implementation: implementation.clone(),
        outcome,
    }))
}
