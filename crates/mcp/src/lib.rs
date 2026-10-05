//! JSON-RPC transport for tools that read only a controller's subjective view.

use std::io::{self, BufRead, Write};

use a2_protocol::tools::{ActRequest, BeliefsQuery, EmptyQuery, JournalQuery, RelationshipsQuery};
use a2_protocol::{JournalEntry, Observation, Turn};
use serde::Deserialize;
use serde_json::{Value, json};

/// Harnesses advance the shared simulation through the same external-turn path.
pub trait ControllerSession {
    fn observation(&self) -> Result<Observation, String>;
    fn submit(&mut self, turn: Turn) -> Result<Observation, String>;
    fn journal(&self, days: Option<u32>) -> Result<Vec<JournalEntry>, String>;
    fn verbs(&self) -> Result<Value, String>;
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    jsonrpc: String,
    #[serde(default)]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

const MCP_VERSION: &str = "2025-11-25";

const TOOLS: &[(&str, &str)] = &[
    ("status", "Current subjective observation and action failures."),
    ("beliefs", "Your own beliefs, confidence and provenance; no objective facts."),
    ("relationships", "Your own relationship memories and dimensions."),
    ("commitments", "Your commitments and outstanding obligations."),
    ("journal", "Events witnessed by your player."),
    ("verbs", "All shared actions and acts with their generated parameter schemas."),
    ("act", "Submit one turn and advance to the next external decision or terminal state."),
];

fn error(id: Value, code: i32, message: impl Into<String>) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message.into()}})
}

fn tool_result(value: Value, failed: bool) -> Value {
    json!({"content":[{"type":"text","text":value.to_string()}],"structuredContent":{"data":value},"isError":failed})
}

enum InvocationError { Params(String), Execution(String) }
impl From<String> for InvocationError {
    fn from(message: String) -> Self { Self::Execution(message) }
}

fn parse_args<T: serde::de::DeserializeOwned>(args: Value) -> Result<T, InvocationError> {
    serde_json::from_value(args).map_err(|err| InvocationError::Params(err.to_string()))
}

fn invoke(session: &mut impl ControllerSession, name: &str, args: Value) -> Result<Value, InvocationError> {
    match name {
        "status" => {
            let _: EmptyQuery = parse_args(args)?;
            serde_json::to_value(session.observation()?).map_err(|err| InvocationError::Execution(err.to_string()))
        }
        "beliefs" => {
            let query: BeliefsQuery = parse_args(args)?;
            let observation = session.observation()?;
            let beliefs: Vec<_> = observation.beliefs.into_iter().filter(|belief| {
                query.kind.is_none_or(|kind| belief.fact.kind == kind)
                    && query.about.is_none_or(|about| belief.fact.a == about)
                    && query.min_confidence.is_none_or(|minimum| belief.confidence >= minimum)
            }).collect();
            serde_json::to_value(beliefs).map_err(|err| InvocationError::Execution(err.to_string()))
        }
        "relationships" => {
            let query: RelationshipsQuery = parse_args(args)?;
            let relationships: Vec<_> = session.observation()?.relationships.into_iter()
                .filter(|edge| query.player.is_none_or(|player| edge.player.id == player)).collect();
            serde_json::to_value(relationships).map_err(|err| InvocationError::Execution(err.to_string()))
        }
        "commitments" => {
            let _: EmptyQuery = parse_args(args)?;
            serde_json::to_value(session.observation()?.commitments).map_err(|err| InvocationError::Execution(err.to_string()))
        }
        "journal" => {
            let query: JournalQuery = parse_args(args)?;
            serde_json::to_value(session.journal(query.days)?).map_err(|err| InvocationError::Execution(err.to_string()))
        }
        "verbs" => {
            let _: EmptyQuery = parse_args(args)?;
            session.verbs().map_err(InvocationError::Execution)
        }
        "act" => {
            let request: ActRequest = parse_args(args)?;
            serde_json::to_value(session.submit(request.turn)?).map_err(|err| InvocationError::Execution(err.to_string()))
        }
        _ => Err(InvocationError::Params(format!("unknown tool: {name}"))),
    }
}

/// Returns no response for notifications; malformed messages receive JSON-RPC errors.
pub fn handle_line(session: &mut impl ControllerSession, line: &str) -> Option<Value> {
    let raw: Value = match serde_json::from_str(line) {
        Ok(raw) => raw,
        Err(err) => return Some(error(Value::Null, -32700, err.to_string())),
    };
    let notification = raw.get("id").is_none();
    let id = raw.get("id").cloned().unwrap_or(Value::Null);
    let request: Request = match serde_json::from_value(raw) {
        Ok(request) => request,
        Err(err) => return Some(error(id, -32600, err.to_string())),
    };
    if request.jsonrpc != "2.0" || request.id.as_ref().is_some_and(|id| !id.is_string() && !id.is_number()) {
        return Some(error(id, -32600, "expected JSON-RPC 2.0 with string or numeric request id"));
    }
    // Notifications cannot submit turns: mutations require a response-bearing request.
    if notification { return None; }
    let result = match request.method.as_str() {
        "initialize" => {
            let params = &request.params;
            if !params.get("protocolVersion").is_some_and(Value::is_string)
                || !params.get("capabilities").is_some_and(Value::is_object)
                || !params.get("clientInfo").is_some_and(|info| info.get("name").is_some_and(Value::is_string) && info.get("version").is_some_and(Value::is_string)) {
                return Some(error(id, -32602, "initialize requires protocolVersion, capabilities and clientInfo"));
            }
            Ok(json!({
            "protocolVersion":MCP_VERSION,
            "capabilities":{"tools":{"listChanged":false}},
            "serverInfo":{"name":"a2-mcp","version":env!("CARGO_PKG_VERSION")},
            "instructions":format!("Subjective controller protocol v{}. All turns use shared simulation rules. Enum variants without parameters are JSON strings; variants with parameters are objects with one variant-name key.", a2_protocol::PROTOCOL_VERSION)
        }))
        },
        "ping" => Ok(json!({})),
        "tools/list" => {
            let schemas = a2_protocol::codegen::tool_input_schemas();
            let tools: Vec<_> = TOOLS.iter().map(|(name, description)| {
                let schema = &schemas.iter().find(|(key, _)| key == name).expect("every tool has a schema").1;
                json!({"name":name,"description":description,"inputSchema":schema})
            }).collect();
            Ok(json!({"tools":tools}))
        }
        "tools/call" => {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Call {
                name: String,
                #[serde(default = "empty_object")] arguments: Value,
                #[serde(default)] _meta: Option<Value>,
            }
            fn empty_object() -> Value { json!({}) }
            let call: Call = match serde_json::from_value(request.params) {
                Ok(call) => call,
                Err(err) => return Some(error(id, -32602, err.to_string())),
            };
            match invoke(session, &call.name, call.arguments) {
                Ok(value) => Ok(tool_result(value, false)),
                Err(InvocationError::Execution(err)) => Ok(tool_result(json!({"error":err}), true)),
                Err(InvocationError::Params(err)) => return Some(error(id, -32602, err)),
            }
        }
        _ => Err((-32601, format!("unknown method: {}", request.method))),
    };
    Some(match result {
        Ok(result) => json!({"jsonrpc":"2.0","id":id,"result":result}),
        Err((code, message)) => error(id, code, message),
    })
}

/// MCP stdio uses one JSON-RPC message per line and keeps diagnostics off stdout.
pub fn serve(session: &mut impl ControllerSession, input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    for line in input.lines() {
        if let Some(response) = handle_line(session, &line?) {
            serde_json::to_writer(&mut output, &response)?;
            output.write_all(b"\n")?;
            output.flush()?;
        }
    }
    Ok(())
}

pub use a2_protocol::codegen::verb_parameter_schemas;

#[cfg(test)]
mod tests {
    use super::*;

    struct Unavailable { submitted: u32 }
    impl ControllerSession for Unavailable {
        fn observation(&self) -> Result<Observation, String> { Err("no pending decision".into()) }
        fn submit(&mut self, _: Turn) -> Result<Observation, String> {
            self.submitted += 1;
            Err("wrong pending player".into())
        }
        fn journal(&self, _: Option<u32>) -> Result<Vec<JournalEntry>, String> { Ok(vec![]) }
        fn verbs(&self) -> Result<Value, String> { Ok(json!([])) }
    }

    #[test]
    fn malformed_unknown_and_notifications_preserve_session() {
        let mut session = Unavailable { submitted: 0 };
        assert_eq!(handle_line(&mut session, "{").unwrap()["error"]["code"], -32700);
        assert_eq!(handle_line(&mut session, r#"{"jsonrpc":"2.0","id":1,"method":"truth"}"#).unwrap()["error"]["code"], -32601);
        assert!(handle_line(&mut session, r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).is_none());
        assert!(handle_line(&mut session, r#"{"jsonrpc":"2.0","method":"tools/call","params":{"name":"act","arguments":{"turn":{"acts":[],"action":{"wait":{"minutes":30}}}}}}"#).is_none());
        assert_eq!(session.submitted, 0);
        assert_eq!(handle_line(&mut session, r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#).unwrap()["id"], Value::Null);
        assert_eq!(handle_line(&mut session, r#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#).unwrap()["error"]["code"], -32600);
    }

    #[test]
    fn initialize_negotiates_the_supported_version() {
        let mut session = Unavailable { submitted: 0 };
        let request = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}});
        let response = handle_line(&mut session, &request.to_string()).unwrap();
        assert_eq!(response["result"]["protocolVersion"], MCP_VERSION);
        assert_eq!(response["result"]["capabilities"]["tools"]["listChanged"], false);
        let invalid = json!({"jsonrpc":"2.0","id":2,"method":"initialize","params":{}});
        assert_eq!(handle_line(&mut session, &invalid.to_string()).unwrap()["error"]["code"], -32602);
    }

    #[test]
    fn invalid_turn_is_rejected_before_submission_and_domain_error_is_visible() {
        let mut session = Unavailable { submitted: 0 };
        let request = |turn| json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"act","arguments":{"turn":turn}}}).to_string();
        let response = handle_line(&mut session, &request(json!({"acts":[],"action":{"hunt":{"hours":"three"}}}))).unwrap();
        assert_eq!(response["error"]["code"], -32602);
        assert_eq!(session.submitted, 0);
        let response = handle_line(&mut session, &request(json!({"acts":[],"action":{"wait":{"minutes":30}}}))).unwrap();
        assert_eq!(response["result"]["isError"], true);
        assert_eq!(response["result"]["structuredContent"]["data"]["error"], "wrong pending player");
        assert_eq!(session.submitted, 1);
    }

    #[test]
    fn all_shared_verbs_have_parameter_schemas_and_tools_match_generated_inputs() {
        let names: Vec<_> = verb_parameter_schemas().into_iter().map(|(name, _)| name).collect();
        let mut expected = vec!["travel", "rest", "hunt", "explore", "hang-out", "upgrade", "repair", "write-guide", "copy-guide", "fight-boss", "wait", "buy", "sell", "take-quest", "turn-in", "equip", "use", "read", "set-skill-slot", "set-policy", "tell", "propose", "reply", "withdraw", "leave-party", "announce-raid", "npc-service", "treat", "rest-to-heal", "craft-prosthetic", "battle-move"];
        expected.sort();
        assert_eq!(names, expected);
        let schemas = a2_protocol::codegen::tool_input_schemas();
        assert_eq!(schemas.iter().map(|(name, _)| *name).collect::<Vec<_>>(), TOOLS.iter().map(|(name, _)| *name).collect::<Vec<_>>());
        let act = &schemas.iter().find(|(name, _)| *name == "act").unwrap().1;
        assert_eq!(act["properties"]["turn"]["$ref"], "#/$defs/Turn");
        assert_eq!(act["$defs"]["Turn"]["properties"]["acts"]["maxItems"], json!(a2_protocol::MAX_ACTS_PER_TURN));
    }

    #[test]
    fn resolver_enforces_the_schema_act_limit_before_mutating() {
        use a2_base::ids::PlayerId;
        use a2_protocol::{Act, Action, Failure, MAX_ACTS_PER_TURN};
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/floor1");
        let content = a2_cardinal::compile(&path).unwrap();
        let mut world = a2_sim::World::new(&content,&a2_battle::BattlePack::default(),42);
        let player = PlayerId(0);
        let mut policy = world.observe(player).me.policy;
        policy.tavern_talk = 2;
        let act = Act::SetPolicy { policy: policy.clone() };
        let before = world.hash();
        let previous_failures = world.players[player.index()].failures.clone();
        let report = world.apply(player, Turn { acts: vec![act.clone(); MAX_ACTS_PER_TURN + 1], action: Action::Wait { minutes: 30 } });
        assert_eq!(report.action_failure, Some(Failure::InvalidParams));
        assert_eq!(world.observe(player).failures, vec![Failure::InvalidParams]);
        let mut causal_state = world.clone();
        causal_state.players[player.index()].failures = previous_failures;
        assert_eq!(causal_state.hash(), before);
        let report = world.apply(player, Turn { acts: vec![act; MAX_ACTS_PER_TURN], action: Action::Wait { minutes: 30 } });
        assert_eq!(report.action_failure, None);
        assert!(report.act_failures.is_empty());
        assert_eq!(world.observe(player).me.policy, policy);
    }

    #[test]
    fn authored_verbs_and_protocol_schemas_are_identical() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/floor1");
        let content = a2_cardinal::compile(&path).unwrap();
        let mut authored: Vec<_> = content.verbs.iter().map(|verb| verb.name.clone()).collect();
        authored.sort();
        let contract: Vec<_> = verb_parameter_schemas().into_iter().map(|(name, _)| name).collect();
        assert_eq!(authored, contract);
        assert!(content.verbs.iter().all(|verb| !verb.describe.is_empty()));
    }

    #[test]
    fn stdio_is_newline_delimited_and_flushes_each_response() {
        let mut session = Unavailable { submitted: 0 };
        let input = b"{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"ping\"}\n{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n";
        let mut output = Vec::new();
        serve(&mut session, &input[..], &mut output).unwrap();
        let response: Value = serde_json::from_slice(&output).unwrap();
        assert_eq!(response["id"], 7);
        assert_eq!(output.last(), Some(&b'\n'));
    }
}
