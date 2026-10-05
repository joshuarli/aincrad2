use std::fmt;

/// Why content did not compile, in one line: `path:line: message` for a rule broken by
/// a declaration, `path:line:column: message` for a file that is not readable as KDL.
pub struct Error { message: String }

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn new(message: impl fmt::Display) -> Error { Error { message: message.to_string() } }

    /// Says what was being done when this happened: `parsing ids.lock: <message>`.
    pub fn context(self, doing: impl fmt::Display) -> Error { Error { message: format!("{doing}: {}", self.message) } }
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result { out.write_str(&self.message) }
}

/// The same line as `Display`, so `unwrap` and `expect` print what a user would see.
impl fmt::Debug for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result { out.write_str(&self.message) }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Error { Error::new(error) }
}
