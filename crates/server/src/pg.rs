//! Minimal synchronous PostgreSQL client for the durable store.
//!
//! It speaks protocol 3.0 over a plain `TcpStream` with no async runtime. Statements
//! with parameters use the extended query protocol: one round trip parses and describes
//! the unnamed statement so the server infers every `$n` type, a second binds binary
//! parameters, executes and returns binary rows. Statement batches use the simple query
//! protocol. The scope is what the store needs: trust authentication only, no TLS, no
//! COPY, no notifications, no arrays, no cancellation, and only the value types listed
//! on `ToSql` and `FromSql`. Anything outside it is refused with an error, never guessed.
//!
//! The frontend messages are built with `postgres_protocol`. Backend messages are decoded
//! here: the protocol crate's decoded bodies are only readable through the
//! `fallible-iterator` trait, which this crate does not depend on.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;
use postgres_protocol::message::frontend;
use postgres_protocol::{types, IsNull, Oid};

const BOOL: Oid = 16;
const BYTEA: Oid = 17;
const NAME: Oid = 19;
const INT8: Oid = 20;
const INT4: Oid = 23;
const TEXT: Oid = 25;
const BPCHAR: Oid = 1042;
const VARCHAR: Oid = 1043;
const TEXT_TYPES: [Oid; 4] = [TEXT, VARCHAR, BPCHAR, NAME];
const DEFAULT_PORT: u16 = 5432;
/// PostgreSQL refuses any single value over 1 GB, so a larger backend message can only
/// be a corrupt length; refusing it avoids allocating whatever the length claims.
const MAX_MESSAGE_BYTES: usize = (1 << 30) + (1 << 20);

/// Where and as whom to connect, parsed from a `postgres://` URL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub user: String,
    /// Absent means the server's default, a database named like the user.
    pub dbname: Option<String>,
    pub application_name: Option<String>,
}

impl Config {
    /// Parses `postgres://USER[:PASSWORD]@HOST[:PORT][/DBNAME][?application_name=NAME]`
    /// (`postgresql://` too; user, database and parameter values may be percent-encoded).
    /// The password is ignored because the client authenticates by trust only. Unix
    /// sockets, several hosts and every other parameter are refused.
    pub fn parse(url: &str) -> Result<Self, Error> {
        let rest = url.strip_prefix("postgres://").or_else(|| url.strip_prefix("postgresql://"))
            .ok_or_else(|| usage("database URL must start with postgres:// or postgresql://"))?;
        let (rest, query) = match rest.split_once('?') { Some((rest, query)) => (rest, Some(query)), None => (rest, None) };
        let (authority, path) = match rest.split_once('/') { Some((authority, path)) => (authority, Some(path)), None => (rest, None) };
        let (userinfo, endpoint) = authority.rsplit_once('@').ok_or_else(|| usage("database URL must name a user"))?;
        let user = percent_decode(userinfo.split_once(':').map_or(userinfo, |(user, _)| user))?;
        if user.is_empty() { return Err(usage("database URL must name a user")); }
        let (host, port) = match endpoint.strip_prefix('[') {
            Some(bracketed) => {
                let (host, after) = bracketed.split_once(']').ok_or_else(|| usage("database URL has an unclosed [ in its host"))?;
                if after.is_empty() { (host, None) } else { (host, Some(after.strip_prefix(':').ok_or_else(|| usage("database URL has text after its bracketed host"))?)) }
            }
            None => match endpoint.rsplit_once(':') { Some((host, port)) => (host, Some(port)), None => (endpoint, None) },
        };
        if host.is_empty() { return Err(usage("database URL must name a TCP host; Unix sockets are not supported")); }
        if host.contains(',') { return Err(usage("database URL names several hosts; only one is supported")); }
        let port = match port { Some(port) => port.parse().map_err(|_| usage(format!("database URL port {port:?} is not a TCP port")))?, None => DEFAULT_PORT };
        let dbname = path.filter(|path| !path.is_empty()).map(percent_decode).transpose()?;
        let mut application_name = None;
        for pair in query.into_iter().flat_map(|query| query.split('&')) {
            let (key, value) = pair.split_once('=').ok_or_else(|| usage(format!("database URL parameter {pair:?} has no value")))?;
            match key {
                "application_name" if application_name.is_none() => application_name = Some(percent_decode(value)?),
                "application_name" => return Err(usage("database URL repeats application_name")),
                _ => return Err(usage(format!("database URL parameter {key:?} is not supported"))),
            }
        }
        Ok(Self { host: host.to_owned(), port, user, dbname, application_name })
    }
}

fn percent_decode(text: &str) -> Result<String, Error> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = bytes.get(index + 1..index + 3).and_then(|hex| std::str::from_utf8(hex).ok()).and_then(|hex| u8::from_str_radix(hex, 16).ok())
                .ok_or_else(|| usage(format!("database URL component {text:?} has a malformed percent escape")))?;
            decoded.push(hex);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).map_err(|_| usage(format!("database URL component {text:?} is not UTF-8 once decoded")))
}

/// The fields of a server ErrorResponse that callers act on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerError {
    /// Non-localized severity: ERROR, FATAL or PANIC.
    pub severity: String,
    /// SQLSTATE, for example `23505` for a unique violation or `40001` for a serialization failure.
    pub code: String,
    pub message: String,
    pub detail: Option<String>,
    pub hint: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The server refused a statement. Unless the severity is FATAL or PANIC the
    /// connection is ready for the next statement; an open transaction is aborted and
    /// accepts only a rollback.
    Server(ServerError),
    /// The transport failed or timed out, or the server sent something this client does
    /// not speak. The connection refuses every later call.
    Connection(String),
    /// The caller asked for something the statement cannot give: another parameter count
    /// or type, a row count it did not return, a type this client does not convert.
    Usage(String),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Server(error) => write!(formatter, "PostgreSQL {}: {}", error.code, error.message),
            Self::Connection(message) => write!(formatter, "PostgreSQL connection failure: {message}"),
            Self::Usage(message) => write!(formatter, "PostgreSQL usage error: {message}"),
        }
    }
}

impl std::error::Error for Error {}

fn usage(message: impl Into<String>) -> Error { Error::Usage(message.into()) }

/// One connection. Every call is a blocking round trip bounded by the I/O timeout given
/// to `connect`; after a transport failure the connection refuses further calls.
pub struct Client {
    stream: BufReader<TcpStream>,
    parameters: BTreeMap<String, String>,
    /// Transaction status from the last ReadyForQuery: `I` idle, `T` in a transaction,
    /// `E` in a failed transaction.
    status: u8,
    broken: Option<String>,
}

impl Client {
    /// Connects and completes startup. `connect_timeout` bounds each TCP connection
    /// attempt; `io_timeout` bounds every later wait for the server to accept bytes or
    /// send the next ones, so a stalled server fails the call instead of hanging it.
    pub fn connect(url: &str, connect_timeout: Duration, io_timeout: Duration) -> Result<Self, Error> {
        let config = Config::parse(url)?;
        let addresses = (config.host.as_str(), config.port).to_socket_addrs()
            .map_err(|error| Error::Connection(format!("cannot resolve {}: {error}", config.host)))?;
        let mut last = format!("{} resolves to no address", config.host);
        let mut stream = None;
        for address in addresses {
            match TcpStream::connect_timeout(&address, connect_timeout) {
                Ok(connected) => { stream = Some(connected); break; }
                Err(error) => last = format!("{address}: {error}"),
            }
        }
        let stream = stream.ok_or_else(|| Error::Connection(format!("cannot connect to {}:{}: {last}", config.host, config.port)))?;
        let configured = stream.set_read_timeout(Some(io_timeout)).and_then(|()| stream.set_write_timeout(Some(io_timeout))).and_then(|()| stream.set_nodelay(true));
        configured.map_err(|error| Error::Connection(format!("cannot configure socket: {error}")))?;
        let mut client = Self { stream: BufReader::new(stream), parameters: BTreeMap::new(), status: b'I', broken: None };
        client.start(&config)?;
        Ok(client)
    }

    fn start(&mut self, config: &Config) -> Result<(), Error> {
        // Text values cross the wire in the client encoding; `receive` refuses any change.
        let mut parameters = vec![("user", config.user.as_str()), ("client_encoding", "UTF8")];
        if let Some(dbname) = &config.dbname { parameters.push(("database", dbname)); }
        if let Some(name) = &config.application_name { parameters.push(("application_name", name)); }
        // The frontend builders write into the protocol crate's buffer type; inferring it
        // keeps `bytes` out of this crate's direct dependencies.
        let mut out = Default::default();
        frontend::startup_message(parameters, &mut out).map_err(|error| usage(format!("startup parameters: {error}")))?;
        self.write(&out)?;
        match self.receive()? {
            Backend::Authentication { code: 0, .. } => {}
            Backend::Authentication { code, data } => {
                return Err(self.fail(format!("server requires {} authentication; this client supports trust authentication only", authentication_method(code, &data))));
            }
            Backend::ErrorResponse(error) => return Err(self.server_error(error)),
            other => return Err(self.unexpected(&other, "authentication")),
        }
        loop {
            match self.receive()? {
                // Cancellation is not supported, so the cancel key is not kept.
                Backend::BackendKeyData => {}
                Backend::ReadyForQuery(status) => { self.status = status; break; }
                Backend::ErrorResponse(error) => return Err(self.server_error(error)),
                other => return Err(self.unexpected(&other, "startup")),
            }
        }
        match self.parameters.get("client_encoding").map(String::as_str) {
            Some("UTF8") => Ok(()),
            other => Err(self.fail(format!("server client_encoding is {other:?}; UTF8 is required"))),
        }
    }

    /// A run-time parameter the server reported, such as `server_version` or `application_name`.
    pub fn parameter(&self, name: &str) -> Option<&str> { self.parameters.get(name).map(String::as_str) }

    /// Runs one or more `;`-separated statements without parameters. Rows they return are
    /// discarded. The first server error is returned after the whole batch is answered.
    pub fn batch_execute(&mut self, sql: &str) -> Result<(), Error> {
        self.simple(sql).map(|_| ())
    }

    /// Runs one statement and returns the number of rows its command tag reports (zero
    /// for commands whose tag carries no count).
    pub fn execute(&mut self, sql: &str, parameters: &[&dyn ToSql]) -> Result<u64, Error> {
        let (_, tag) = self.run(sql, parameters)?;
        Ok(affected_rows(&tag))
    }

    pub fn query(&mut self, sql: &str, parameters: &[&dyn ToSql]) -> Result<Vec<Row>, Error> {
        Ok(self.run(sql, parameters)?.0)
    }

    pub fn query_one(&mut self, sql: &str, parameters: &[&dyn ToSql]) -> Result<Row, Error> {
        let mut rows = self.query(sql, parameters)?;
        if rows.len() != 1 { return Err(usage(format!("query returned {} rows where exactly one was expected", rows.len()))); }
        Ok(rows.remove(0))
    }

    pub fn query_opt(&mut self, sql: &str, parameters: &[&dyn ToSql]) -> Result<Option<Row>, Error> {
        let mut rows = self.query(sql, parameters)?;
        if rows.len() > 1 { return Err(usage(format!("query returned {} rows where at most one was expected", rows.len()))); }
        Ok(rows.pop())
    }

    /// Opens a transaction that rolls back unless `Transaction::commit` succeeds.
    pub fn transaction(&mut self) -> Result<Transaction<'_>, Error> {
        self.usable()?;
        if self.status != b'I' { return Err(usage("a transaction is already open on this connection")); }
        self.batch_execute("BEGIN")?;
        Ok(Transaction { client: self, finished: false })
    }

    fn simple(&mut self, sql: &str) -> Result<Option<String>, Error> {
        self.usable()?;
        let mut out = Default::default();
        frontend::query(sql, &mut out).map_err(|error| usage(format!("statement text: {error}")))?;
        self.write(&out)?;
        let mut tag = None;
        let mut failure = None;
        loop {
            match self.receive()? {
                Backend::RowDescription(_) | Backend::DataRow { .. } | Backend::EmptyQueryResponse => {}
                Backend::CommandComplete(completed) => tag = Some(completed),
                Backend::ErrorResponse(error) => {
                    let error = self.server_error(error);
                    if self.broken.is_some() { return Err(error); }
                    failure.get_or_insert(error);
                }
                Backend::ReadyForQuery(status) => { self.status = status; break; }
                other => return Err(self.unexpected(&other, "a simple query response")),
            }
        }
        match failure { Some(error) => Err(error), None => Ok(tag) }
    }

    fn run(&mut self, sql: &str, parameters: &[&dyn ToSql]) -> Result<(Vec<Row>, String), Error> {
        self.usable()?;
        let mut out = Default::default();
        frontend::parse("", sql, std::iter::empty(), &mut out).map_err(|error| usage(format!("statement text: {error}")))?;
        frontend::describe(b'S', "", &mut out).map_err(|error| usage(format!("describe: {error}")))?;
        frontend::sync(&mut out);
        self.write(&out)?;
        let (parameter_types, columns) = self.describe_response()?;
        // Values are checked against the inferred types before anything else is sent, so
        // a mismatch leaves no half-bound statement behind.
        if parameter_types.len() != parameters.len() {
            return Err(usage(format!("statement takes {} parameters; {} supplied", parameter_types.len(), parameters.len())));
        }
        let values = parameters.iter().zip(&parameter_types).enumerate()
            .map(|(index, (value, ty))| value.to_sql(*ty).map_err(|error| usage(format!("parameter ${}: {error}", index + 1))))
            .collect::<Result<Vec<_>, _>>()?;
        let mut out = Default::default();
        let bound = frontend::bind("", "", values.iter().map(|_| 1), values.iter(), |value, buffer| match value {
            Some(bytes) => { buffer.extend_from_slice(bytes); Ok(IsNull::No) }
            None => Ok(IsNull::Yes),
        }, [1], &mut out);
        bound.map_err(|error| usage(match error {
            frontend::BindError::Conversion(error) => format!("bind: {error}"),
            frontend::BindError::Serialization(error) => format!("bind: {error}"),
        }))?;
        frontend::execute("", 0, &mut out).map_err(|error| usage(format!("execute: {error}")))?;
        frontend::sync(&mut out);
        self.write(&out)?;
        let mut rows = Vec::new();
        let mut tag = None;
        let mut failure = None;
        loop {
            match self.receive()? {
                Backend::BindComplete => {}
                Backend::DataRow { body, fields } => {
                    if fields.len() != columns.len() { return Err(self.fail(format!("data row has {} fields; the statement describes {}", fields.len(), columns.len()))); }
                    rows.push(Row { columns: columns.clone(), body, fields });
                }
                Backend::CommandComplete(completed) => tag = Some(completed),
                Backend::EmptyQueryResponse => tag = Some(String::new()),
                Backend::ErrorResponse(error) => {
                    let error = self.server_error(error);
                    if self.broken.is_some() { return Err(error); }
                    failure.get_or_insert(error);
                }
                Backend::ReadyForQuery(status) => { self.status = status; break; }
                other => return Err(self.unexpected(&other, "an execute response")),
            }
        }
        if let Some(error) = failure { return Err(error); }
        let tag = tag.ok_or_else(|| self.fail("statement finished without a completion tag"))?;
        Ok((rows, tag))
    }

    fn describe_response(&mut self) -> Result<(Vec<Oid>, Arc<[Oid]>), Error> {
        let mut parameters = None;
        let mut columns = None;
        let mut failure = None;
        loop {
            match self.receive()? {
                Backend::ParseComplete => {}
                Backend::ParameterDescription(types) => parameters = Some(types),
                Backend::RowDescription(types) => columns = Some(types),
                Backend::NoData => columns = Some(Vec::new()),
                Backend::ErrorResponse(error) => {
                    let error = self.server_error(error);
                    if self.broken.is_some() { return Err(error); }
                    failure.get_or_insert(error);
                }
                Backend::ReadyForQuery(status) => { self.status = status; break; }
                other => return Err(self.unexpected(&other, "a describe response")),
            }
        }
        if let Some(error) = failure { return Err(error); }
        match (parameters, columns) {
            (Some(parameters), Some(columns)) => Ok((parameters, columns.into())),
            _ => Err(self.fail("statement description lacks its parameter or row description")),
        }
    }

    fn usable(&self) -> Result<(), Error> {
        match &self.broken {
            Some(reason) => Err(Error::Connection(format!("connection unusable after an earlier failure: {reason}"))),
            None => Ok(()),
        }
    }

    fn fail(&mut self, reason: impl Into<String>) -> Error {
        let reason = reason.into();
        self.broken = Some(reason.clone());
        Error::Connection(reason)
    }

    fn server_error(&mut self, error: ServerError) -> Error {
        // The server closes the session after FATAL or PANIC; no ReadyForQuery follows.
        if matches!(error.severity.as_str(), "FATAL" | "PANIC") {
            self.broken = Some(format!("server ended the session: {} {}", error.code, error.message));
        }
        Error::Server(error)
    }

    fn unexpected(&mut self, message: &Backend, during: &str) -> Error {
        self.fail(format!("unexpected {} during {during}", message.name()))
    }

    fn write(&mut self, bytes: &[u8]) -> Result<(), Error> {
        let socket = self.stream.get_mut();
        let written = socket.write_all(bytes).and_then(|()| socket.flush());
        written.map_err(|error| self.fail(format!("cannot send to server: {}", describe_io(&error))))
    }

    /// The next message a call must handle. Notices are informational and dropped;
    /// parameter changes are recorded.
    fn receive(&mut self) -> Result<Backend, Error> {
        loop {
            let (tag, body) = read_frame(&mut self.stream).map_err(|error| self.fail(format!("cannot read from server: {}", describe_io(&error))))?;
            match decode(tag, body).map_err(|error| self.fail(error))? {
                Backend::Notice => {}
                Backend::ParameterStatus { name, value } => {
                    if name == "client_encoding" && value != "UTF8" { return Err(self.fail(format!("server changed client_encoding to {value}; UTF8 is required"))); }
                    self.parameters.insert(name, value);
                }
                Backend::Notification => return Err(self.fail("unexpected notification: this client never listens")),
                other => return Ok(other),
            }
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        if self.broken.is_none() {
            let mut out = Default::default();
            frontend::terminate(&mut out);
            // Terminate only spares the server log an unexpected-EOF line; the session
            // ends when the socket closes whether or not it arrives.
            let _ = self.stream.get_mut().write_all(&out);
        }
    }
}

fn describe_io(error: &io::Error) -> String {
    match error.kind() {
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => format!("no progress within the I/O timeout ({error})"),
        io::ErrorKind::UnexpectedEof => "server closed the connection".into(),
        _ => error.to_string(),
    }
}

fn affected_rows(tag: &str) -> u64 {
    tag.rsplit(' ').next().and_then(|count| count.parse().ok()).unwrap_or(0)
}

fn authentication_method(code: i32, data: &[u8]) -> String {
    match code {
        2 => "Kerberos V5".into(),
        3 => "cleartext password".into(),
        5 => "MD5 password".into(),
        6 => "SCM credential".into(),
        7 => "GSSAPI".into(),
        8 => "GSSAPI continuation".into(),
        9 => "SSPI".into(),
        10 => {
            let mechanisms: Vec<_> = data.split(|byte| *byte == 0).filter(|name| !name.is_empty()).map(String::from_utf8_lossy).collect();
            format!("SASL ({})", mechanisms.join(", "))
        }
        11 | 12 => "SASL continuation".into(),
        _ => format!("unknown method {code}"),
    }
}

/// A transaction on a borrowed connection. Dropping it without `commit` rolls back.
pub struct Transaction<'a> {
    client: &'a mut Client,
    finished: bool,
}

impl Transaction<'_> {
    pub fn execute(&mut self, sql: &str, parameters: &[&dyn ToSql]) -> Result<u64, Error> { self.client.execute(sql, parameters) }
    pub fn query(&mut self, sql: &str, parameters: &[&dyn ToSql]) -> Result<Vec<Row>, Error> { self.client.query(sql, parameters) }
    pub fn query_one(&mut self, sql: &str, parameters: &[&dyn ToSql]) -> Result<Row, Error> { self.client.query_one(sql, parameters) }
    pub fn query_opt(&mut self, sql: &str, parameters: &[&dyn ToSql]) -> Result<Option<Row>, Error> { self.client.query_opt(sql, parameters) }

    /// Commits. A transport failure here leaves the outcome unknown: the server may have
    /// committed before the reply was lost.
    pub fn commit(mut self) -> Result<(), Error> {
        self.finished = true;
        // The server answers COMMIT of an aborted transaction with a ROLLBACK tag and no error.
        match self.client.simple("COMMIT")? {
            Some(tag) if tag == "COMMIT" => Ok(()),
            tag => Err(usage(format!("COMMIT was answered with {tag:?}: the transaction had failed and was rolled back"))),
        }
    }
}

impl Drop for Transaction<'_> {
    fn drop(&mut self) {
        if self.finished || self.client.broken.is_some() { return; }
        // Drop cannot report a failed rollback; marking the connection broken makes the
        // next call report it instead of running in an unknown transaction state.
        if let Err(error) = self.client.batch_execute("ROLLBACK") {
            if self.client.broken.is_none() { self.client.broken = Some(format!("rollback failed: {error}")); }
        }
    }
}

/// One result row, holding binary values and the column types the statement described.
pub struct Row {
    columns: Arc<[Oid]>,
    body: Vec<u8>,
    fields: Vec<Option<Range<usize>>>,
}

/// Shows column types and size only: rows can hold whole checkpoints.
impl fmt::Debug for Row {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Row").field("columns", &self.columns).field("bytes", &self.body.len()).finish()
    }
}

impl Row {
    /// Decodes column `index`. Panics when the column does not exist, is NULL for a
    /// non-`Option` type, or has a server type `T` does not decode: each is a mismatch
    /// between a statement and its caller, not a condition to handle at run time.
    pub fn get<T: FromSql>(&self, index: usize) -> T {
        self.try_get(index).unwrap_or_else(|error| panic!("{error}"))
    }

    fn try_get<T: FromSql>(&self, index: usize) -> Result<T, Error> {
        let ty = *self.columns.get(index).ok_or_else(|| usage(format!("column {index} does not exist; the row has {}", self.columns.len())))?;
        let raw = self.fields[index].clone().map(|range| &self.body[range]);
        T::from_sql(ty, raw).map_err(|error| usage(format!("column {index}: {error}")))
    }
}

fn type_name(ty: Oid) -> String {
    match ty {
        BOOL => "boolean".into(),
        BYTEA => "bytea".into(),
        NAME => "name".into(),
        INT8 => "bigint".into(),
        INT4 => "integer".into(),
        TEXT => "text".into(),
        BPCHAR => "character".into(),
        VARCHAR => "character varying".into(),
        _ => format!("type oid {ty}"),
    }
}

fn mismatch<T: ?Sized>(ty: Oid) -> String {
    format!("Rust type {} does not convert to or from PostgreSQL {}", std::any::type_name::<T>(), type_name(ty))
}

/// A value bound as a statement parameter, written in binary for the type the server
/// inferred for its placeholder. Implemented for `i64` (bigint), `i32` (integer),
/// `bool`, `&str` and `String` (text, varchar, char, name), `Vec<u8>` (bytea), and
/// `Option` of those for NULL. Any other server type is refused before the statement runs.
pub trait ToSql {
    /// The binary form, or `None` for NULL.
    fn to_sql(&self, ty: Oid) -> Result<Option<Vec<u8>>, String>;
    fn accepts(ty: Oid) -> bool where Self: Sized;
}

impl ToSql for i64 {
    fn to_sql(&self, ty: Oid) -> Result<Option<Vec<u8>>, String> {
        if !<Self as ToSql>::accepts(ty) { return Err(mismatch::<Self>(ty)); }
        Ok(Some(self.to_be_bytes().to_vec()))
    }
    fn accepts(ty: Oid) -> bool { ty == INT8 }
}

impl ToSql for i32 {
    fn to_sql(&self, ty: Oid) -> Result<Option<Vec<u8>>, String> {
        if !<Self as ToSql>::accepts(ty) { return Err(mismatch::<Self>(ty)); }
        Ok(Some(self.to_be_bytes().to_vec()))
    }
    fn accepts(ty: Oid) -> bool { ty == INT4 }
}

impl ToSql for bool {
    fn to_sql(&self, ty: Oid) -> Result<Option<Vec<u8>>, String> {
        if !<Self as ToSql>::accepts(ty) { return Err(mismatch::<Self>(ty)); }
        Ok(Some(vec![u8::from(*self)]))
    }
    fn accepts(ty: Oid) -> bool { ty == BOOL }
}

impl ToSql for &str {
    fn to_sql(&self, ty: Oid) -> Result<Option<Vec<u8>>, String> {
        if !<Self as ToSql>::accepts(ty) { return Err(mismatch::<Self>(ty)); }
        Ok(Some(self.as_bytes().to_vec()))
    }
    fn accepts(ty: Oid) -> bool { TEXT_TYPES.contains(&ty) }
}

impl ToSql for String {
    fn to_sql(&self, ty: Oid) -> Result<Option<Vec<u8>>, String> {
        if !<Self as ToSql>::accepts(ty) { return Err(mismatch::<Self>(ty)); }
        Ok(Some(self.as_bytes().to_vec()))
    }
    fn accepts(ty: Oid) -> bool { TEXT_TYPES.contains(&ty) }
}

impl ToSql for Vec<u8> {
    fn to_sql(&self, ty: Oid) -> Result<Option<Vec<u8>>, String> {
        if !<Self as ToSql>::accepts(ty) { return Err(mismatch::<Self>(ty)); }
        Ok(Some(self.clone()))
    }
    fn accepts(ty: Oid) -> bool { ty == BYTEA }
}

impl<T: ToSql> ToSql for Option<T> {
    fn to_sql(&self, ty: Oid) -> Result<Option<Vec<u8>>, String> {
        match self {
            Some(value) => value.to_sql(ty),
            None if T::accepts(ty) => Ok(None),
            None => Err(mismatch::<Self>(ty)),
        }
    }
    fn accepts(ty: Oid) -> bool { T::accepts(ty) }
}

/// A value decoded from a binary result column. Implemented for `i64` (bigint), `i32`
/// (integer), `bool`, `String` (text, varchar, char, name), `Vec<u8>` (bytea), and
/// `Option` of those for nullable columns.
pub trait FromSql: Sized {
    fn from_sql(ty: Oid, raw: Option<&[u8]>) -> Result<Self, String>;
    fn accepts(ty: Oid) -> bool;
}

fn present<T: FromSql>(ty: Oid, raw: Option<&[u8]>) -> Result<&[u8], String> {
    if !T::accepts(ty) { return Err(mismatch::<T>(ty)); }
    raw.ok_or_else(|| format!("NULL cannot decode as {}; use Option", std::any::type_name::<T>()))
}

impl FromSql for i64 {
    fn from_sql(ty: Oid, raw: Option<&[u8]>) -> Result<Self, String> { types::int8_from_sql(present::<Self>(ty, raw)?).map_err(|error| error.to_string()) }
    fn accepts(ty: Oid) -> bool { ty == INT8 }
}

impl FromSql for i32 {
    fn from_sql(ty: Oid, raw: Option<&[u8]>) -> Result<Self, String> { types::int4_from_sql(present::<Self>(ty, raw)?).map_err(|error| error.to_string()) }
    fn accepts(ty: Oid) -> bool { ty == INT4 }
}

impl FromSql for bool {
    fn from_sql(ty: Oid, raw: Option<&[u8]>) -> Result<Self, String> { types::bool_from_sql(present::<Self>(ty, raw)?).map_err(|error| error.to_string()) }
    fn accepts(ty: Oid) -> bool { ty == BOOL }
}

impl FromSql for String {
    fn from_sql(ty: Oid, raw: Option<&[u8]>) -> Result<Self, String> { types::text_from_sql(present::<Self>(ty, raw)?).map(str::to_owned).map_err(|error| error.to_string()) }
    fn accepts(ty: Oid) -> bool { TEXT_TYPES.contains(&ty) }
}

impl FromSql for Vec<u8> {
    fn from_sql(ty: Oid, raw: Option<&[u8]>) -> Result<Self, String> { Ok(types::bytea_from_sql(present::<Self>(ty, raw)?).to_vec()) }
    fn accepts(ty: Oid) -> bool { ty == BYTEA }
}

impl<T: FromSql> FromSql for Option<T> {
    fn from_sql(ty: Oid, raw: Option<&[u8]>) -> Result<Self, String> {
        match raw {
            Some(raw) => T::from_sql(ty, Some(raw)).map(Some),
            None if T::accepts(ty) => Ok(None),
            None => Err(mismatch::<Self>(ty)),
        }
    }
    fn accepts(ty: Oid) -> bool { T::accepts(ty) }
}

/// Backend messages this client acts on, decoded from one frame.
#[derive(Debug, PartialEq, Eq)]
enum Backend {
    Authentication { code: i32, data: Vec<u8> },
    BackendKeyData,
    BindComplete,
    CommandComplete(String),
    DataRow { body: Vec<u8>, fields: Vec<Option<Range<usize>>> },
    EmptyQueryResponse,
    ErrorResponse(ServerError),
    NoData,
    Notice,
    Notification,
    ParameterDescription(Vec<Oid>),
    ParameterStatus { name: String, value: String },
    ParseComplete,
    ReadyForQuery(u8),
    /// Column type OIDs in column order.
    RowDescription(Vec<Oid>),
}

impl Backend {
    fn name(&self) -> &'static str {
        match self {
            Self::Authentication { .. } => "Authentication",
            Self::BackendKeyData => "BackendKeyData",
            Self::BindComplete => "BindComplete",
            Self::CommandComplete(_) => "CommandComplete",
            Self::DataRow { .. } => "DataRow",
            Self::EmptyQueryResponse => "EmptyQueryResponse",
            Self::ErrorResponse(_) => "ErrorResponse",
            Self::NoData => "NoData",
            Self::Notice => "NoticeResponse",
            Self::Notification => "NotificationResponse",
            Self::ParameterDescription(_) => "ParameterDescription",
            Self::ParameterStatus { .. } => "ParameterStatus",
            Self::ParseComplete => "ParseComplete",
            Self::ReadyForQuery(_) => "ReadyForQuery",
            Self::RowDescription(_) => "RowDescription",
        }
    }
}

/// Reads one tagged backend frame: a tag byte, a big-endian length that counts itself,
/// and the body.
fn read_frame(reader: &mut impl Read) -> io::Result<(u8, Vec<u8>)> {
    let mut header = [0u8; 5];
    reader.read_exact(&mut header)?;
    let length = u32::from_be_bytes([header[1], header[2], header[3], header[4]]);
    let length = usize::try_from(length).ok().filter(|length| (4..=MAX_MESSAGE_BYTES).contains(length))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, format!("backend message length {length} is out of range")))?;
    let mut body = vec![0; length - 4];
    reader.read_exact(&mut body)?;
    Ok((header[0], body))
}

fn decode(tag: u8, body: Vec<u8>) -> Result<Backend, String> {
    if tag == b'D' {
        let fields = data_row_fields(&body)?;
        return Ok(Backend::DataRow { body, fields });
    }
    let mut cursor = Cursor { bytes: &body, position: 0 };
    let message = match tag {
        b'R' => { let code = cursor.i32()?; Backend::Authentication { code, data: cursor.rest().to_vec() } }
        b'K' => { cursor.i32()?; cursor.i32()?; Backend::BackendKeyData }
        b'2' => Backend::BindComplete,
        b'C' => Backend::CommandComplete(cursor.text()?),
        b'I' => Backend::EmptyQueryResponse,
        b'E' => Backend::ErrorResponse(server_error(&mut cursor)?),
        b'n' => Backend::NoData,
        b'N' => { server_error(&mut cursor)?; Backend::Notice }
        b'A' => { cursor.rest(); Backend::Notification }
        b't' => { let count = cursor.u16()?; Backend::ParameterDescription((0..count).map(|_| cursor.u32()).collect::<Result<_, _>>()?) }
        b'S' => Backend::ParameterStatus { name: cursor.text()?, value: cursor.text()? },
        b'1' => Backend::ParseComplete,
        b'Z' => match cursor.u8()? {
            status @ (b'I' | b'T' | b'E') => Backend::ReadyForQuery(status),
            status => return Err(format!("ReadyForQuery carries unknown transaction status {status}")),
        },
        b'T' => {
            let count = cursor.u16()?;
            let mut types = Vec::with_capacity(usize::from(count));
            for _ in 0..count {
                cursor.cstr()?; // name
                cursor.u32()?; // table
                cursor.u16()?; // column number
                types.push(cursor.u32()?);
                cursor.u16()?; // type size
                cursor.i32()?; // type modifier
                cursor.u16()?; // format: text until bound, so not checked here
            }
            Backend::RowDescription(types)
        }
        b'G' | b'H' | b'W' | b'd' | b'c' => return Err("COPY is not supported by this client".into()),
        b'v' => return Err("server negotiated a protocol version other than 3.0".into()),
        b's' => return Err("portal suspended, but this client never limits rows".into()),
        _ => return Err(format!("unknown backend message tag {:?}", char::from(tag))),
    };
    cursor.finish(tag)?;
    Ok(message)
}

fn data_row_fields(body: &[u8]) -> Result<Vec<Option<Range<usize>>>, String> {
    let mut cursor = Cursor { bytes: body, position: 0 };
    let count = cursor.u16()?;
    let mut fields = Vec::with_capacity(usize::from(count));
    for _ in 0..count {
        let length = cursor.i32()?;
        if length == -1 { fields.push(None); continue; }
        let length = usize::try_from(length).map_err(|_| format!("DataRow field length {length} is negative"))?;
        let start = cursor.position;
        cursor.take(length)?;
        fields.push(Some(start..cursor.position));
    }
    cursor.finish(b'D')?;
    Ok(fields)
}

/// ErrorResponse and NoticeResponse fields. Their text is decoded lossily so that a
/// message in an unexpected encoding still reaches the caller instead of hiding behind
/// a decoding failure.
fn server_error(cursor: &mut Cursor<'_>) -> Result<ServerError, String> {
    let (mut localized, mut severity, mut code, mut message, mut detail, mut hint) = (None, None, None, None, None, None);
    loop {
        let field = cursor.u8()?;
        if field == 0 { break; }
        let value = String::from_utf8_lossy(cursor.cstr()?).into_owned();
        match field {
            b'S' => localized = Some(value),
            b'V' => severity = Some(value),
            b'C' => code = Some(value),
            b'M' => message = Some(value),
            b'D' => detail = Some(value),
            b'H' => hint = Some(value),
            _ => {}
        }
    }
    Ok(ServerError {
        severity: severity.or(localized).ok_or("server error lacks a severity")?,
        code: code.ok_or("server error lacks a SQLSTATE")?,
        message: message.ok_or("server error lacks a message")?,
        detail,
        hint,
    })
}

struct Cursor<'a> { bytes: &'a [u8], position: usize }

impl<'a> Cursor<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], String> {
        let end = self.position.checked_add(count).filter(|end| *end <= self.bytes.len()).ok_or("backend message ends early")?;
        let taken = &self.bytes[self.position..end];
        self.position = end;
        Ok(taken)
    }
    fn u8(&mut self) -> Result<u8, String> { Ok(self.take(1)?[0]) }
    fn u16(&mut self) -> Result<u16, String> { let bytes = self.take(2)?; Ok(u16::from_be_bytes([bytes[0], bytes[1]])) }
    fn u32(&mut self) -> Result<u32, String> { let bytes = self.take(4)?; Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])) }
    fn i32(&mut self) -> Result<i32, String> { let bytes = self.take(4)?; Ok(i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])) }
    fn cstr(&mut self) -> Result<&'a [u8], String> {
        let rest = &self.bytes[self.position..];
        let end = rest.iter().position(|byte| *byte == 0).ok_or("backend string lacks its terminator")?;
        self.position += end + 1;
        Ok(&rest[..end])
    }
    fn text(&mut self) -> Result<String, String> {
        String::from_utf8(self.cstr()?.to_vec()).map_err(|_| "backend string is not UTF-8".into())
    }
    fn rest(&mut self) -> &'a [u8] {
        let rest = &self.bytes[self.position..];
        self.position = self.bytes.len();
        rest
    }
    fn finish(&self, tag: u8) -> Result<(), String> {
        if self.position == self.bytes.len() { Ok(()) } else { Err(format!("backend message {:?} has {} trailing bytes", char::from(tag), self.bytes.len() - self.position)) }
    }
}

#[cfg(test)]
mod tests;
