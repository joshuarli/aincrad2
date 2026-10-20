use a2_server::bridge::BridgeErrorCategory;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fmt::{self, Display, Formatter};

pub(crate) fn status_code(category: BridgeErrorCategory) -> u16 {
    match category {
        BridgeErrorCategory::InvalidInput => 400,
        BridgeErrorCategory::MissingProfile | BridgeErrorCategory::MissingResource => 404,
        BridgeErrorCategory::StaleControl
        | BridgeErrorCategory::Conflict
        | BridgeErrorCategory::ExpiredOpportunity => 409,
        BridgeErrorCategory::IncompatibleVersion => 426,
        BridgeErrorCategory::Busy | BridgeErrorCategory::UnavailableWriter => 503,
        BridgeErrorCategory::Internal => 500,
    }
}

fn public_message(category: BridgeErrorCategory) -> &'static str {
    match category {
        BridgeErrorCategory::InvalidInput => "request is invalid",
        BridgeErrorCategory::MissingProfile => "profile does not exist",
        BridgeErrorCategory::MissingResource => "resource does not exist",
        BridgeErrorCategory::StaleControl => "profile control changed; observe again",
        BridgeErrorCategory::Conflict => "request conflicts with current realm state",
        BridgeErrorCategory::ExpiredOpportunity => "opportunity expired; observe again",
        BridgeErrorCategory::IncompatibleVersion => "protocol version is incompatible",
        BridgeErrorCategory::Busy => "gateway capacity is full; retry the same request",
        BridgeErrorCategory::UnavailableWriter => "realm writer is unavailable",
        BridgeErrorCategory::Internal => "gateway failed to process the request",
    }
}

#[derive(Debug)]
pub struct GatewayError {
    category: BridgeErrorCategory,
    detail: Option<String>,
    source: Option<Box<dyn Error + Send + Sync>>,
}

impl GatewayError {
    pub(crate) fn new(category: BridgeErrorCategory) -> Self {
        Self { category, detail: None, source: None }
    }

    pub(crate) fn with_detail(category: BridgeErrorCategory, detail: impl Into<String>) -> Self {
        Self { category, detail: Some(detail.into()), source: None }
    }

    pub(crate) fn with_source<E>(category: BridgeErrorCategory, source: E) -> Self
    where
        E: Error + Send + Sync + 'static,
    {
        Self { category, detail: None, source: Some(Box::new(source)) }
    }

    pub fn category(&self) -> BridgeErrorCategory {
        self.category
    }

    pub fn status_code(&self) -> u16 {
        status_code(self.category)
    }

    pub fn public_message(&self) -> &'static str {
        public_message(self.category)
    }

    pub(crate) fn diagnostic(&self) -> String {
        match (&self.detail, &self.source) {
            (Some(detail), _) => format!("{}: {detail}", self.public_message()),
            (None, Some(source)) => format!("{}: {source}", self.public_message()),
            (None, None) => self.public_message().to_owned(),
        }
    }
}

impl Display for GatewayError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.public_message())
    }
}

impl Error for GatewayError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source.as_deref().map(|source| source as &(dyn Error + 'static))
    }
}

#[derive(Debug)]
pub(crate) struct BridgeCause {
    category: BridgeErrorCategory,
    retryable: bool,
    message: String,
}

impl From<a2_server::bridge::BridgeError> for BridgeCause {
    fn from(error: a2_server::bridge::BridgeError) -> Self {
        Self {
            category: error.category,
            retryable: error.retryable,
            message: error.message,
        }
    }
}

impl Display for BridgeCause {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:?} retryable={} {}", self.category, self.retryable, self.message)
    }
}

impl Error for BridgeCause {}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GatewayCommand {
    pub protocol: u32,
    pub command: a2_server::Command,
}

#[derive(Debug, Serialize)]
pub struct GatewayEnvelope {
    pub protocol: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realm: Option<String>,
    pub result: GatewayResult,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GatewayResult {
    Ok(a2_server::bridge::BridgePayload),
    Err(GatewayFailure),
}

#[derive(Debug, Serialize)]
pub struct GatewayFailure {
    pub category: BridgeErrorCategory,
    pub message: &'static str,
}

impl GatewayEnvelope {
    pub(crate) fn success(realm: String, payload: a2_server::bridge::BridgePayload) -> Self {
        Self {
            protocol: a2_protocol::PROTOCOL_VERSION,
            realm: Some(realm),
            result: GatewayResult::Ok(payload),
        }
    }

    pub(crate) fn failure(realm: Option<String>, error: &GatewayError) -> Self {
        Self {
            protocol: a2_protocol::PROTOCOL_VERSION,
            realm,
            result: GatewayResult::Err(GatewayFailure {
                category: error.category,
                message: error.public_message(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_categories_have_the_gateway_status_contract() {
        for (category, status) in [
            (BridgeErrorCategory::InvalidInput, 400),
            (BridgeErrorCategory::MissingProfile, 404),
            (BridgeErrorCategory::MissingResource, 404),
            (BridgeErrorCategory::StaleControl, 409),
            (BridgeErrorCategory::Conflict, 409),
            (BridgeErrorCategory::ExpiredOpportunity, 409),
            (BridgeErrorCategory::IncompatibleVersion, 426),
            (BridgeErrorCategory::Busy, 503),
            (BridgeErrorCategory::UnavailableWriter, 503),
            (BridgeErrorCategory::Internal, 500),
        ] {
            assert_eq!(status_code(category), status);
        }
    }

    #[test]
    fn public_error_envelopes_keep_protocol_and_typed_result_tags() {
        let error = GatewayError::new(BridgeErrorCategory::ExpiredOpportunity);
        let bytes = serde_json::to_vec(&GatewayEnvelope::failure(Some("local".into()), &error)).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(value["protocol"], a2_protocol::PROTOCOL_VERSION);
        assert_eq!(value["realm"], "local");
        assert_eq!(value["result"]["err"]["category"], "expired-opportunity");
    }
}
