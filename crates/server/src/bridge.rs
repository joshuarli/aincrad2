use std::io::{self, Read, Write};
use std::path::Path;
use std::time::Duration;
use serde::{Deserialize, Serialize};
use a2_base::ids::PlayerId;
use a2_protocol::{Observation, PROTOCOL_VERSION};
use a2_release::Digest;
use a2_runtime::{AuthorityGeneration, Opportunity};
use crate::{Command, ControllerProfile, Event, Intent, Receipt, RealmWriter, Store, MAX_COMMAND_BYTES, MAX_EVENT_PAGE};

pub const BRIDGE_PROTOCOL: u32 = PROTOCOL_VERSION;
pub const MAX_BRIDGE_FRAME_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_BRIDGE_REQUESTS: usize = 64;
pub const BRIDGE_DEADLINE_MILLIS: u64 = 5_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BridgeRequest {
    pub protocol: u32,
    pub realm: String,
    pub operation: BridgeOperation,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum BridgeOperation {
    Profile { profile: String },
    Observe { profile: String },
    Opportunities { profile: String },
    SubmitTurn { profile: String, request_id: String, command: Command },
    SetStandingPlan { profile: String, request_id: String, command: Command },
    GetReceipt { profile: String, request_id: String },
    Events { profile: String, cursor: Option<EventCursor>, limit: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EventCursor(pub String);

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BridgeResponse {
    pub protocol: u32,
    pub realm: String,
    pub result: Result<BridgePayload, BridgeError>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BridgePayload {
    Profile { identity: BridgeIdentity, active: bool },
    Observation { identity: BridgeIdentity, observation: Observation },
    Opportunities { identity: BridgeIdentity, opportunities: Vec<Opportunity> },
    Receipt { identity: BridgeIdentity, receipt: Receipt },
    Events { identity: BridgeIdentity, events: Vec<Event>, cursor: Option<EventCursor> },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BridgeIdentity {
    pub release: Digest,
    pub actor: PlayerId,
    pub generation: AuthorityGeneration,
    pub position: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BridgeErrorCategory {
    InvalidInput,
    MissingProfile,
    StaleControl,
    Conflict,
    ExpiredOpportunity,
    IncompatibleVersion,
    Busy,
    UnavailableWriter,
    MissingResource,
    Internal,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BridgeError {
    pub category: BridgeErrorCategory,
    pub retryable: bool,
    pub message: String,
}

impl BridgeError {
    pub fn new(category: BridgeErrorCategory, message: impl Into<String>) -> Self {
        let retryable = matches!(category, BridgeErrorCategory::Busy | BridgeErrorCategory::UnavailableWriter);
        Self { category, retryable, message: message.into() }
    }
}

pub fn validate_identity(value: &str) -> Result<(), BridgeError> {
    crate::identity(value).map_err(|message|BridgeError::new(BridgeErrorCategory::InvalidInput,message))
}

pub fn validate_command_json(source:&serde_json::Value)->Result<Command,BridgeError> {
    let bytes=serde_json::to_vec(source).map_err(|error|BridgeError::new(BridgeErrorCategory::InvalidInput,error.to_string()))?;
    if bytes.len()>MAX_COMMAND_BYTES {return Err(BridgeError::new(BridgeErrorCategory::InvalidInput,"command body exceeds 65536 bytes"));}
    let command:Command=serde_json::from_value(source.clone()).map_err(|error|BridgeError::new(BridgeErrorCategory::InvalidInput,error.to_string()))?;
    let typed=serde_json::to_value(&command).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error.to_string()))?;
    crate::reject_unknown_fields(source,&typed).map_err(|message|BridgeError::new(BridgeErrorCategory::InvalidInput,message))?;
    let canonical=a2_release::canonical_json(&command).map_err(|error|BridgeError::new(BridgeErrorCategory::InvalidInput,error.to_string()))?;
    if canonical.len()>MAX_COMMAND_BYTES {return Err(BridgeError::new(BridgeErrorCategory::InvalidInput,"canonical command body exceeds 65536 bytes"));}
    Ok(command)
}

fn decode_request(bytes:&[u8])->Result<BridgeRequest,BridgeError> {
    let request:BridgeRequest=serde_json::from_slice(bytes).map_err(|error|BridgeError::new(BridgeErrorCategory::InvalidInput,error.to_string()))?;
    let source:serde_json::Value=serde_json::from_slice(bytes).map_err(|error|BridgeError::new(BridgeErrorCategory::InvalidInput,error.to_string()))?;
    if let Some(operations)=source.get("operation").and_then(serde_json::Value::as_object) {
        if operations.len()==1 {
            let operation=operations.values().next().expect("one operation exists");
            if let Some(command)=operation.get("command") {validate_command_json(command)?;}
        }
    }
    Ok(request)
}

impl BridgeRequest {
    pub fn read_frame(reader: &mut impl Read) -> io::Result<Self> {
        let mut header = [0; 4];
        reader.read_exact(&mut header)?;
        let length = usize::try_from(u32::from_be_bytes(header)).map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "bridge frame length exceeds platform limit"))?;
        if length == 0 || length > MAX_BRIDGE_FRAME_BYTES {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "bridge frame length is outside the allowed range"));
        }
        let mut bytes = vec![0; length];
        reader.read_exact(&mut bytes)?;
        decode_request(&bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.message))
    }
}

impl BridgeResponse {
    pub fn read_frame(reader: &mut impl Read) -> io::Result<Self> {
        let mut header = [0; 4];
        reader.read_exact(&mut header)?;
        let length = usize::try_from(u32::from_be_bytes(header)).map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "bridge frame length exceeds platform limit"))?;
        if length == 0 || length > MAX_BRIDGE_FRAME_BYTES {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "bridge frame length is outside the allowed range"));
        }
        let mut bytes = vec![0; length];
        reader.read_exact(&mut bytes)?;
        serde_json::from_slice(&bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    }
}

pub fn write_request_frame(writer: &mut impl Write, request: &BridgeRequest) -> Result<(), BridgeError> {
    let bytes=serde_json::to_vec(request).map_err(|error|BridgeError::new(BridgeErrorCategory::InvalidInput,error.to_string()))?;
    if bytes.is_empty() || bytes.len()>MAX_BRIDGE_FRAME_BYTES {return Err(BridgeError::new(BridgeErrorCategory::InvalidInput,"bridge request exceeds 8388608 bytes"));}
    let length=u32::try_from(bytes.len()).map_err(|error|BridgeError::new(BridgeErrorCategory::InvalidInput,error.to_string()))?;
    writer.write_all(&length.to_be_bytes()).and_then(|()|writer.write_all(&bytes)).and_then(|()|writer.flush()).map_err(|error|BridgeError::new(BridgeErrorCategory::UnavailableWriter,error.to_string()))
}

#[cfg(unix)]
pub fn call(path: &Path, request: &BridgeRequest) -> Result<BridgeResponse, BridgeError> {
    use std::os::unix::net::UnixStream;
    let mut stream=UnixStream::connect(path).map_err(|error|BridgeError::new(BridgeErrorCategory::UnavailableWriter,error.to_string()))?;
    let deadline=Duration::from_millis(BRIDGE_DEADLINE_MILLIS);
    stream.set_read_timeout(Some(deadline)).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error.to_string()))?;
    stream.set_write_timeout(Some(deadline)).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error.to_string()))?;
    write_request_frame(&mut stream,request)?;
    let response=BridgeResponse::read_frame(&mut stream).map_err(|error|BridgeError::new(BridgeErrorCategory::UnavailableWriter,error.to_string()))?;
    if response.protocol!=BRIDGE_PROTOCOL {return Err(BridgeError::new(BridgeErrorCategory::IncompatibleVersion,"writer bridge response protocol version is unsupported"));}
    if response.realm!=request.realm {return Err(BridgeError::new(BridgeErrorCategory::Internal,"writer bridge response names a different realm"));}
    Ok(response)
}

#[cfg(not(unix))]
pub fn call(_path: &Path, _request: &BridgeRequest) -> Result<BridgeResponse, BridgeError> {
    Err(BridgeError::new(BridgeErrorCategory::UnavailableWriter,"Unix-domain writer RPC is supported on macOS and Linux"))
}

pub fn write_frame(writer: &mut impl Write, response: &BridgeResponse) -> io::Result<()> {
    let mut bytes = serde_json::to_vec(response).map_err(io::Error::other)?;
    if bytes.len() > MAX_BRIDGE_FRAME_BYTES {
        bytes = serde_json::to_vec(&BridgeResponse {
            protocol: BRIDGE_PROTOCOL,
            realm: response.realm.clone(),
            result: Err(BridgeError::new(BridgeErrorCategory::Internal, "bridge response exceeds 8388608 bytes")),
        }).map_err(io::Error::other)?;
    }
    let length = u32::try_from(bytes.len()).map_err(io::Error::other)?;
    writer.write_all(&length.to_be_bytes())?;
    writer.write_all(&bytes)?;
    writer.flush()
}

impl Store {
    pub(crate) fn submit_bridge(&mut self, realm: &str, profile: &str, request_id: &str, command: &Command, epoch:i64, position:i64) -> Result<Receipt, BridgeError> {
        self.submit_command(realm,profile,request_id,command,Some((epoch,position)))
    }
}

impl RealmWriter {
    pub fn execute_bridge(&mut self, request: BridgeRequest) -> BridgeResponse {
        let realm=self.realm.clone();
        let result=self.execute_bridge_operation(&request);
        BridgeResponse { protocol:BRIDGE_PROTOCOL, realm, result }
    }

    fn execute_bridge_operation(&mut self, request: &BridgeRequest) -> Result<BridgePayload, BridgeError> {
        if request.protocol!=BRIDGE_PROTOCOL {return Err(BridgeError::new(BridgeErrorCategory::IncompatibleVersion,"bridge protocol version is unsupported"));}
        if request.realm!=self.realm {return Err(BridgeError::new(BridgeErrorCategory::InvalidInput,"request realm does not match this writer"));}
        if self.session.is_none() {return Err(BridgeError::new(BridgeErrorCategory::UnavailableWriter,"writer requires recovery"));}
        match &request.operation {
            BridgeOperation::Profile {profile} => {
                let record=self.bridge_profile(profile)?;
                let identity=self.bridge_identity(&record)?;
                let active=record.active&&record.principal.as_deref()==Some(profile.as_str());
                Ok(BridgePayload::Profile {identity,active})
            }
            BridgeOperation::Observe {profile} => {
                let record=self.bridge_active_profile(profile)?;
                let identity=self.bridge_identity(&record)?;
                let observation=self.observe(profile,record.actor,record.generation.expect("active profile has generation")).map_err(|error|BridgeError::new(BridgeErrorCategory::UnavailableWriter,error))?.clone();
                Ok(BridgePayload::Observation {identity,observation})
            }
            BridgeOperation::Opportunities {profile} => {
                let record=self.bridge_active_profile(profile)?;
                let identity=self.bridge_identity(&record)?;
                let opportunities=self.opportunities(profile,record.actor,record.generation.expect("active profile has generation")).map_err(|error|BridgeError::new(BridgeErrorCategory::UnavailableWriter,error))?;
                Ok(BridgePayload::Opportunities {identity,opportunities})
            }
            BridgeOperation::SubmitTurn {profile,request_id,command} => {
                let record=self.validate_bridge_command(profile,command,true)?;
                let identity=self.bridge_identity(&record)?;
                let receipt=self.store.submit_bridge(&self.realm,profile,request_id,command,self.epoch,self.position)?;
                Ok(BridgePayload::Receipt {identity,receipt})
            }
            BridgeOperation::SetStandingPlan {profile,request_id,command} => {
                let record=self.validate_bridge_command(profile,command,false)?;
                let identity=self.bridge_identity(&record)?;
                let receipt=self.store.submit_bridge(&self.realm,profile,request_id,command,self.epoch,self.position)?;
                Ok(BridgePayload::Receipt {identity,receipt})
            }
            BridgeOperation::GetReceipt {profile,request_id} => {
                let (record,receipt)=self.bridge_receipt(profile,request_id)?;
                let identity=self.bridge_identity(&record)?;
                Ok(BridgePayload::Receipt {identity,receipt})
            }
            BridgeOperation::Events {profile,cursor,limit} => {
                if *limit==0 || *limit>MAX_EVENT_PAGE {return Err(BridgeError::new(BridgeErrorCategory::InvalidInput,format!("event limit must be 1..={MAX_EVENT_PAGE}")));}
                let (position,ordinal)=cursor.as_ref().map(parse_cursor).transpose()?.unwrap_or((0,-1));
                let (record,events)=self.bridge_events(profile,position,ordinal,*limit)?;
                let identity=self.bridge_identity(&record)?;
                let next_cursor=events.last().map(|event|event_cursor(&self.realm,&event.id).map(EventCursor)).transpose()?.or_else(||cursor.clone());
                Ok(BridgePayload::Events {identity,events,cursor:next_cursor})
            }
        }
    }

    fn bridge_profile(&mut self, profile: &str) -> Result<ControllerProfile, BridgeError> {
        validate_identity(profile)?;
        let mut tx=self.store.client.transaction().map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error.to_string()))?;
        crate::fence(&mut tx,&self.realm,self.epoch,self.position).map_err(|_|BridgeError::new(BridgeErrorCategory::UnavailableWriter,"realm writer is fenced or its committed position changed"))?;
        let record=crate::profile_in(&mut tx,&self.realm,profile).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error))?.ok_or_else(||BridgeError::new(BridgeErrorCategory::MissingProfile,"profile has no actor in this realm"))?;
        tx.commit().map_err(|error|BridgeError::new(BridgeErrorCategory::UnavailableWriter,error.to_string()))?;
        Ok(record)
    }

    fn bridge_receipt(&mut self,profile:&str,request_id:&str)->Result<(ControllerProfile,Receipt),BridgeError> {
        validate_identity(profile)?;
        validate_identity(request_id)?;
        let mut tx=self.store.client.transaction().map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error.to_string()))?;
        crate::fence(&mut tx,&self.realm,self.epoch,self.position).map_err(|_|BridgeError::new(BridgeErrorCategory::UnavailableWriter,"realm writer is fenced or its committed position changed"))?;
        let record=crate::profile_in(&mut tx,&self.realm,profile).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error))?.ok_or_else(||BridgeError::new(BridgeErrorCategory::MissingProfile,"profile has no actor in this realm"))?;
        let row=tx.query_opt("SELECT request_id,state,normalized_order,position,reason,result FROM command_requests WHERE realm=$1 AND principal=$2 AND request_id=$3",&[&self.realm,&profile,&request_id]).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error.to_string()))?.ok_or_else(||BridgeError::new(BridgeErrorCategory::MissingResource,"command receipt was not found for this profile"))?;
        let receipt=crate::receipt(&row).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error))?;
        tx.commit().map_err(|error|BridgeError::new(BridgeErrorCategory::UnavailableWriter,error.to_string()))?;
        Ok((record,receipt))
    }

    fn bridge_events(&mut self,profile:&str,position:i64,ordinal:i32,limit:u32)->Result<(ControllerProfile,Vec<Event>),BridgeError> {
        validate_identity(profile)?;
        let mut tx=self.store.client.transaction().map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error.to_string()))?;
        crate::fence(&mut tx,&self.realm,self.epoch,self.position).map_err(|_|BridgeError::new(BridgeErrorCategory::UnavailableWriter,"realm writer is fenced or its committed position changed"))?;
        let record=crate::profile_in(&mut tx,&self.realm,profile).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error))?.ok_or_else(||BridgeError::new(BridgeErrorCategory::MissingProfile,"profile has no actor in this realm"))?;
        let rows=tx.query("SELECT position,ordinal,payload FROM outbox WHERE realm=$1 AND principal=$2 AND (position,ordinal)>($3,$4) ORDER BY position,ordinal LIMIT $5",&[&self.realm,&profile,&position,&ordinal,&i64::from(limit)]).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error.to_string()))?;
        let events=rows.into_iter().map(|row|Ok(Event{id:format!("{}:{}:{}",self.realm,row.get::<i64>(0),row.get::<i32>(1)),payload:crate::decode(&row.get::<Vec<u8>>(2)).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error))?})).collect::<Result<Vec<_>,BridgeError>>()?;
        tx.commit().map_err(|error|BridgeError::new(BridgeErrorCategory::UnavailableWriter,error.to_string()))?;
        Ok((record,events))
    }

    fn bridge_active_profile(&mut self, profile: &str) -> Result<ControllerProfile, BridgeError> {
        let record=self.bridge_profile(profile)?;
        if !record.active || record.principal.as_deref()!=Some(profile) || record.generation.is_none() {
            return Err(BridgeError::new(BridgeErrorCategory::StaleControl,"profile no longer owns an active control generation"));
        }
        Ok(record)
    }

    fn bridge_identity(&self, record: &ControllerProfile) -> Result<BridgeIdentity, BridgeError> {
        let generation=record.generation.ok_or_else(||BridgeError::new(BridgeErrorCategory::Internal,"profile has no authority generation"))?;
        Ok(BridgeIdentity {release:self.release.id(),actor:record.actor,generation,position:self.position.to_string()})
    }

    fn validate_bridge_command(&mut self, profile: &str, command: &Command, turn: bool) -> Result<ControllerProfile, BridgeError> {
        if turn!=matches!(&command.intent,Intent::Act {..}) {
            return Err(BridgeError::new(BridgeErrorCategory::InvalidInput,"command variant does not match the bridge operation"));
        }
        let record=self.bridge_profile(profile)?;
        if command.actor!=record.actor {
            return Err(BridgeError::new(BridgeErrorCategory::StaleControl,"command actor differs from the claimed profile actor"));
        }
        Ok(record)
    }
}

fn parse_cursor(cursor: &EventCursor) -> Result<(i64,i32),BridgeError> {
    let (position,ordinal)=cursor.0.split_once(':').ok_or_else(||BridgeError::new(BridgeErrorCategory::InvalidInput,"event cursor has an invalid shape"))?;
    let position=position.parse::<i64>().map_err(|_|BridgeError::new(BridgeErrorCategory::InvalidInput,"event cursor position is invalid"))?;
    let ordinal=ordinal.parse::<i32>().map_err(|_|BridgeError::new(BridgeErrorCategory::InvalidInput,"event cursor ordinal is invalid"))?;
    if position<0 || ordinal<0 {return Err(BridgeError::new(BridgeErrorCategory::InvalidInput,"event cursor values must be nonnegative"));}
    Ok((position,ordinal))
}

fn event_cursor(realm: &str, event_id: &str) -> Result<String,BridgeError> {
    event_id.strip_prefix(&format!("{realm}:")).map(str::to_owned).ok_or_else(||BridgeError::new(BridgeErrorCategory::Internal,"event identity belongs to a different realm"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use serde_json::json;

    #[test]
    fn bridge_operation_tags_and_frames_keep_the_declared_wire_shape() {
        let request=BridgeRequest {protocol:BRIDGE_PROTOCOL,realm:"harbor".into(),operation:BridgeOperation::Profile {profile:"alice".into()}};
        let bytes=serde_json::to_vec(&request).unwrap();
        assert_eq!(bytes,format!(r#"{{"protocol":{},"realm":"harbor","operation":{{"profile":{{"profile":"alice"}}}}}}"#,a2_protocol::PROTOCOL_VERSION).as_bytes());
        let mut frame=Vec::new();
        write_request_frame(&mut frame,&request).unwrap();
        assert_eq!(BridgeRequest::read_frame(&mut Cursor::new(frame)).unwrap().protocol,BRIDGE_PROTOCOL);
        let wrong_case=format!(r#"{{"protocol":{},"realm":"harbor","operation":{{"Profile":{{"profile":"alice"}}}}}}"#,a2_protocol::PROTOCOL_VERSION);
        assert!(serde_json::from_str::<BridgeRequest>(&wrong_case).is_err());
        let response=BridgeResponse {protocol:BRIDGE_PROTOCOL,realm:"harbor".into(),result:Err(BridgeError::new(BridgeErrorCategory::MissingResource,"receipt is absent"))};
        let value=serde_json::to_value(response).unwrap();
        assert!(value["result"].get("Err").is_some());
        assert!(value["result"].get("err").is_none());
    }

    #[test]
    fn shared_bridge_fixtures_roundtrip_through_server_serde() {
        let request:BridgeRequest=serde_json::from_str(include_str!("../../../tests/conformance/bridge-request.json")).unwrap();
        let expected_request:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/bridge-request.json")).unwrap();
        assert_eq!(serde_json::to_value(request).unwrap(),expected_request);
        let response:BridgeResponse=serde_json::from_str(include_str!("../../../tests/conformance/bridge-response.json")).unwrap();
        let expected_response:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/bridge-response.json")).unwrap();
        assert_eq!(serde_json::to_value(response).unwrap(),expected_response);
        let mut invalid=expected_request;
        invalid["operation"]["profile"]["unexpected"]=json!(true);
        assert!(serde_json::from_value::<BridgeRequest>(invalid).is_err());
    }

    #[test]
    fn bridge_frames_reject_zero_oversized_and_truncated_payloads() {
        let mut zero=Cursor::new(0u32.to_be_bytes());
        assert_eq!(BridgeRequest::read_frame(&mut zero).unwrap_err().kind(),io::ErrorKind::InvalidData);
        let mut oversized=Cursor::new(u32::try_from(MAX_BRIDGE_FRAME_BYTES+1).unwrap().to_be_bytes());
        assert_eq!(BridgeRequest::read_frame(&mut oversized).unwrap_err().kind(),io::ErrorKind::InvalidData);
        let mut truncated=Cursor::new([0,0,0,4,b'{']);
        assert_eq!(BridgeRequest::read_frame(&mut truncated).unwrap_err().kind(),io::ErrorKind::UnexpectedEof);
    }

    #[test]
    fn framed_commands_reject_unknown_fields_that_typed_deserialization_ignores() {
        let command=json!({
            "actor":0,
            "generation":0,
            "not_before":{"minute":0,"subminute_millis":0},
            "expires":null,
            "intent":{"act":{"opportunity":0,"turn":{"acts":[],"action":"explore"}}}
        });
        assert!(validate_command_json(&command).is_ok());
        let mut invalid=command;
        invalid["not_before"]["ignored"]=json!(true);
        assert_eq!(validate_command_json(&invalid).unwrap_err().category,BridgeErrorCategory::InvalidInput);
        let request=json!({"protocol":BRIDGE_PROTOCOL,"realm":"harbor","operation":{"submit-turn":{"profile":"alice","request_id":"r1","command":invalid}}});
        let payload=serde_json::to_vec(&request).unwrap();
        let mut frame=u32::try_from(payload.len()).unwrap().to_be_bytes().to_vec();
        frame.extend(payload);
        assert_eq!(BridgeRequest::read_frame(&mut Cursor::new(frame)).unwrap_err().kind(),io::ErrorKind::InvalidData);
    }

    #[test]
    fn framed_commands_reject_duplicate_nested_fields_before_value_normalization() {
        let request=format!(r#"{{"protocol":{},"realm":"harbor","operation":{{"submit-turn":{{"profile":"alice","request_id":"r1","command":{{"actor":0,"actor":0,"generation":0,"not_before":{{"minute":0,"subminute_millis":0}},"expires":null,"intent":{{"act":{{"opportunity":0,"turn":{{"acts":[],"action":"explore"}}}}}}}}}}}}}}"#,BRIDGE_PROTOCOL);
        let payload=request.as_bytes();let mut frame=u32::try_from(payload.len()).unwrap().to_be_bytes().to_vec();frame.extend_from_slice(payload);
        assert_eq!(BridgeRequest::read_frame(&mut Cursor::new(frame)).unwrap_err().kind(),io::ErrorKind::InvalidData);
    }
}
