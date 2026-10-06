use std::fmt;

/// Why content did not compile, in one line: `path:line: message` for a rule broken by
/// a declaration, `path:line:column: message` for a file that is not readable as KDL.
pub struct Error { message: String, io: Option<std::io::Error> }

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn new(message: impl fmt::Display) -> Error { Error { message: message.to_string(), io: None } }

    /// Says what was being done when this happened: `parsing ids.lock: <message>`.
    pub fn context(mut self, doing: impl fmt::Display) -> Error { self.message=format!("{doing}: {}",self.message);self }

    /// IO failures are environmental failures, distinct from rejected authored values.
    pub fn is_io(&self) -> bool { self.io.is_some() }
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result { out.write_str(&self.message) }
}

/// The same line as `Display`, so `unwrap` and `expect` print what a user would see.
impl fmt::Debug for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result { out.write_str(&self.message) }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { self.io.as_ref().map(|error|error as &(dyn std::error::Error + 'static)) }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Error { Error {message:error.to_string(),io:Some(error)} }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as _;
    #[test]
    fn missing_compile_input_is_an_io_failure() {
        let absent=std::env::temp_dir().join(format!("a2-missing-compile-input-{}",std::process::id())).join("absent");
        let error=crate::compile(&absent).unwrap_err();assert!(error.is_io());assert!(error.source().unwrap().is::<std::io::Error>());
    }

    #[test]
    fn context_preserves_io_classification_and_cause() {
        let error=Error::from(std::io::Error::new(std::io::ErrorKind::PermissionDenied,"denied")).context("reading content").context("compiling world");
        assert!(error.is_io());assert_eq!(error.to_string(),"compiling world: reading content: denied");
        assert_eq!(error.source().unwrap().downcast_ref::<std::io::Error>().unwrap().kind(),std::io::ErrorKind::PermissionDenied);
        let invalid=Error::new("number outside its range").context("compiling world");assert!(!invalid.is_io());assert!(invalid.source().is_none());
    }
}
