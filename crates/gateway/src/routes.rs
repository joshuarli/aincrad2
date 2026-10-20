use a2_server::MAX_EVENT_PAGE;
use a2_server::bridge::BridgeErrorCategory;

const MAX_CURSOR_BYTES: usize = 256;
const MAX_EVENT_QUERY_BYTES: usize = MAX_CURSOR_BYTES * 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Identity(String);

impl Identity {
    fn parse(value: &str) -> Result<Self, RouteError> {
        a2_server::bridge::validate_identity(value)
            .map_err(|_| RouteError::InvalidInput("identity must use the server's local identity format"))?;
        Ok(Self(value.to_owned()))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum GatewayRoute {
    Profile { realm: Identity, profile: Identity },
    Observation { realm: Identity, profile: Identity },
    Opportunities { realm: Identity, profile: Identity },
    Events { realm: Identity, profile: Identity, cursor: Option<String>, limit: u32 },
    SubmitCommand { realm: Identity, profile: Identity, request_id: Identity },
    Join { realm: Identity, profile: Identity, request_id: Identity },
    Receipt { realm: Identity, profile: Identity, request_id: Identity },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RouteError {
    InvalidInput(&'static str),
    NotFound,
    MethodNotAllowed,
}

impl RouteError {
    pub(crate) fn category(self) -> BridgeErrorCategory {
        match self {
            Self::InvalidInput(_) | Self::MethodNotAllowed => BridgeErrorCategory::InvalidInput,
            Self::NotFound => BridgeErrorCategory::MissingResource,
        }
    }

    pub(crate) fn message(self) -> &'static str {
        match self {
            Self::InvalidInput(message) => message,
            Self::NotFound => "route does not exist",
            Self::MethodNotAllowed => "method is not allowed for this resource",
        }
    }
}

impl GatewayRoute {
    pub(crate) fn parse(
        method: &str,
        path: &str,
        query: Option<&str>,
        idempotency_key: Option<&str>,
    ) -> Result<Self, RouteError> {
        let segments: Vec<&str> = path.strip_prefix('/').ok_or(RouteError::NotFound)?.split('/').collect();
        if segments.len() < 5 || segments[0] != "v1" || segments[1] != "realms" || segments[3] != "profiles" {
            return Err(RouteError::NotFound);
        }
        let realm = Identity::parse(segments[2])?;
        let profile = Identity::parse(segments[4])?;
        match &segments[5..] {
            [] if method == "GET" && query.is_none() => Ok(Self::Profile { realm, profile }),
            [] if method == "GET" => Err(RouteError::InvalidInput("profile does not accept query parameters")),
            [] => Err(RouteError::MethodNotAllowed),
            ["observation"] if method == "GET" && query.is_none() => Ok(Self::Observation { realm, profile }),
            ["observation"] if method == "GET" => Err(RouteError::InvalidInput("observation does not accept query parameters")),
            ["observation"] => Err(RouteError::MethodNotAllowed),
            ["opportunities"] if method == "GET" && query.is_none() => Ok(Self::Opportunities { realm, profile }),
            ["opportunities"] if method == "GET" => Err(RouteError::InvalidInput("opportunities does not accept query parameters")),
            ["opportunities"] => Err(RouteError::MethodNotAllowed),
            ["events"] if method == "GET" => {
                let (cursor, limit) = parse_event_query(query)?;
                Ok(Self::Events { realm, profile, cursor, limit })
            }
            ["events"] => Err(RouteError::MethodNotAllowed),
            ["commands"] if method == "POST" => {
                if query.is_some() {
                    return Err(RouteError::InvalidInput("commands does not accept query parameters"));
                }
                let request_id = Identity::parse(idempotency_key.ok_or(RouteError::InvalidInput("Idempotency-Key header is required"))?)?;
                Ok(Self::SubmitCommand { realm, profile, request_id })
            }
            ["commands"] => Err(RouteError::MethodNotAllowed),
            ["join"] if method == "POST" => {
                if query.is_some() {
                    return Err(RouteError::InvalidInput("join does not accept query parameters"));
                }
                let request_id = Identity::parse(idempotency_key.ok_or(RouteError::InvalidInput("Idempotency-Key header is required"))?)?;
                Ok(Self::Join { realm, profile, request_id })
            }
            ["join"] => Err(RouteError::MethodNotAllowed),
            ["commands", request_id] if method == "GET" => {
                if query.is_some() {
                    return Err(RouteError::InvalidInput("receipt lookup does not accept query parameters"));
                }
                Ok(Self::Receipt { realm, profile, request_id: Identity::parse(request_id)? })
            }
            ["commands", _] => Err(RouteError::MethodNotAllowed),
            _ => Err(RouteError::NotFound),
        }
    }

    pub(crate) fn realm(&self) -> &Identity {
        match self {
            Self::Profile { realm, .. }
            | Self::Observation { realm, .. }
            | Self::Opportunities { realm, .. }
            | Self::Events { realm, .. }
            | Self::SubmitCommand { realm, .. }
            | Self::Join { realm, .. }
            | Self::Receipt { realm, .. } => realm,
        }
    }

    pub(crate) fn profile(&self) -> &Identity {
        match self {
            Self::Profile { profile, .. }
            | Self::Observation { profile, .. }
            | Self::Opportunities { profile, .. }
            | Self::Events { profile, .. }
            | Self::SubmitCommand { profile, .. }
            | Self::Join { profile, .. }
            | Self::Receipt { profile, .. } => profile,
        }
    }
}

fn parse_event_query(query: Option<&str>) -> Result<(Option<String>, u32), RouteError> {
    let Some(query) = query else { return Ok((None, MAX_EVENT_PAGE)); };
    if query.is_empty() || query.len() > MAX_EVENT_QUERY_BYTES {
        return Err(RouteError::InvalidInput("event query is empty or too long"));
    }

    let mut cursor = None;
    let mut limit = None;
    for pair in query.split('&') {
        let Some((key, value)) = pair.split_once('=') else {
            return Err(RouteError::InvalidInput("event query parameters require values"));
        };
        match key {
            "cursor" if cursor.is_none() => {
                cursor = Some(parse_cursor(value)?);
            }
            "limit" if limit.is_none() => {
                limit = Some(parse_limit(value)?);
            }
            "cursor" | "limit" => {
                return Err(RouteError::InvalidInput("event query parameter is repeated"));
            }
            _ => return Err(RouteError::InvalidInput("event query parameter is unknown")),
        }
    }

    Ok((cursor, limit.unwrap_or(MAX_EVENT_PAGE)))
}

fn parse_cursor(value: &str) -> Result<String, RouteError> {
    if value.is_empty() || value.len() > MAX_CURSOR_BYTES * 3 {
        return Err(RouteError::InvalidInput("cursor must be 1..=256 visible ASCII characters"));
    }
    let encoded = value.as_bytes();
    let mut decoded = Vec::with_capacity(encoded.len());
    let mut index = 0;
    while index < encoded.len() {
        match encoded[index] {
            b'%' => {
                let high = encoded.get(index + 1).and_then(|byte| hex_digit(*byte));
                let low = encoded.get(index + 2).and_then(|byte| hex_digit(*byte));
                let (Some(high), Some(low)) = (high, low) else {
                    return Err(RouteError::InvalidInput("cursor must be 1..=256 visible ASCII characters"));
                };
                decoded.push((high << 4) | low);
                index += 3;
            }
            b'+' => {
                decoded.push(b' ');
                index += 1;
            }
            byte => {
                decoded.push(byte);
                index += 1;
            }
        }
        if decoded.len() > MAX_CURSOR_BYTES {
            return Err(RouteError::InvalidInput("cursor must be 1..=256 visible ASCII characters"));
        }
    }
    if decoded.is_empty() || !decoded.iter().all(u8::is_ascii_graphic) {
        return Err(RouteError::InvalidInput("cursor must be 1..=256 visible ASCII characters"));
    }
    String::from_utf8(decoded).map_err(|_| RouteError::InvalidInput("cursor must be 1..=256 visible ASCII characters"))
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn parse_limit(value: &str) -> Result<u32, RouteError> {
    let limit = value.parse::<u32>().map_err(|_| RouteError::InvalidInput("limit must be between one and the maximum event page"))?;
    if limit == 0 || limit > MAX_EVENT_PAGE {
        return Err(RouteError::InvalidInput("limit must be between one and the maximum event page"));
    }
    Ok(limit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_routes_require_the_expected_method_and_identity_shape() {
        assert!(matches!(
            GatewayRoute::parse("GET", "/v1/realms/local/profiles/alice", None, None),
            Ok(GatewayRoute::Profile { .. })
        ));
        assert_eq!(
            GatewayRoute::parse("POST", "/v1/realms/local/profiles/alice/observation", None, None),
            Err(RouteError::MethodNotAllowed)
        );
        assert_eq!(
            GatewayRoute::parse("GET", "/v1/realms/local/profiles/a%2Falice", None, None),
            Err(RouteError::InvalidInput("identity must use the server's local identity format"))
        );
    }

    #[test]
    fn event_routes_parse_bounded_resume_cursors() {
        assert_eq!(
            GatewayRoute::parse("GET", "/v1/realms/local/profiles/alice/events", None, None),
            Ok(GatewayRoute::Events {
                realm: Identity("local".into()),
                profile: Identity("alice".into()),
                cursor: None,
                limit: MAX_EVENT_PAGE,
            })
        );
        assert!(matches!(
            GatewayRoute::parse(
                "GET",
                "/v1/realms/local/profiles/alice/events",
                Some("cursor=81:4&limit=12"),
                None
            ),
            Ok(GatewayRoute::Events {
                cursor: Some(cursor),
                limit: 12,
                ..
            }) if cursor == "81:4"
        ));
        assert!(matches!(
            GatewayRoute::parse(
                "GET",
                "/v1/realms/local/profiles/alice/events",
                Some("cursor=81%3A4"),
                None
            ),
            Ok(GatewayRoute::Events { cursor: Some(cursor), .. }) if cursor == "81:4"
        ));
        let maximum_encoded_cursor = format!("cursor={}", "%41".repeat(MAX_CURSOR_BYTES));
        assert!(matches!(
            GatewayRoute::parse(
                "GET",
                "/v1/realms/local/profiles/alice/events",
                Some(&maximum_encoded_cursor),
                None
            ),
            Ok(GatewayRoute::Events { cursor: Some(cursor), .. }) if cursor.len() == MAX_CURSOR_BYTES
        ));
        for query in [
            "cursor=",
            "cursor=bad%20cursor",
            "cursor=local:81:4&limit=4294967295",
            "limit=1&limit=2",
            "unknown=1",
        ] {
            assert!(matches!(
                GatewayRoute::parse("GET", "/v1/realms/local/profiles/alice/events", Some(query), None),
                Err(RouteError::InvalidInput(_))
            ));
        }
        let oversized_encoded_cursor = format!("cursor={}", "%41".repeat(MAX_CURSOR_BYTES + 1));
        assert!(matches!(
            GatewayRoute::parse(
                "GET",
                "/v1/realms/local/profiles/alice/events",
                Some(&oversized_encoded_cursor),
                None
            ),
            Err(RouteError::InvalidInput(_))
        ));
    }

    #[test]
    fn command_routes_require_an_idempotency_key_and_receipts_keep_identity_in_path() {
        assert!(matches!(
            GatewayRoute::parse("POST", "/v1/realms/local/profiles/alice/commands", None, Some("req-1")),
            Ok(GatewayRoute::SubmitCommand { request_id: Identity(id), .. }) if id == "req-1"
        ));
        assert_eq!(
            GatewayRoute::parse("POST", "/v1/realms/local/profiles/alice/commands", None, None),
            Err(RouteError::InvalidInput("Idempotency-Key header is required"))
        );
        assert!(matches!(
            GatewayRoute::parse("GET", "/v1/realms/local/profiles/alice/commands/req-1", None, None),
            Ok(GatewayRoute::Receipt { request_id: Identity(id), .. }) if id == "req-1"
        ));
    }

    #[test]
    fn join_routes_require_post_idempotency_and_no_query() {
        assert!(matches!(
            GatewayRoute::parse("POST", "/v1/realms/local/profiles/alice/join", None, Some("join-1")),
            Ok(GatewayRoute::Join { request_id: Identity(id), .. }) if id == "join-1"
        ));
        assert_eq!(
            GatewayRoute::parse("POST", "/v1/realms/local/profiles/alice/join", None, None),
            Err(RouteError::InvalidInput("Idempotency-Key header is required"))
        );
        assert_eq!(
            GatewayRoute::parse("POST", "/v1/realms/local/profiles/alice/join", Some("actor=1"), Some("join-1")),
            Err(RouteError::InvalidInput("join does not accept query parameters"))
        );
        assert_eq!(
            GatewayRoute::parse("GET", "/v1/realms/local/profiles/alice/join", None, None),
            Err(RouteError::MethodNotAllowed)
        );
    }
}
