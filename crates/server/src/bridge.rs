use std::io::{self, Read, Write};
use std::path::Path;
use std::time::Duration;
use serde::{Deserialize, Serialize};
use a2_base::ids::PlayerId;
use a2_protocol::Observation;
use a2_release::Digest;
use a2_runtime::{AuthorityGeneration, Opportunity};
use crate::{Command, ControllerProfile, Event, Intent, Receipt, ReceiptState, RealmWriter, Store, MAX_COMMAND_BYTES, MAX_EVENT_PAGE};

pub const BRIDGE_PROTOCOL: u16 = 1;
pub const MAX_BRIDGE_FRAME_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_BRIDGE_REQUESTS: usize = 64;
pub const BRIDGE_DEADLINE_MILLIS: u64 = 5_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BridgeRequest {
    pub protocol: u16,
    pub realm: String,
    pub operation: BridgeOperation,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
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
    pub protocol: u16,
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
        serde_json::from_slice(&bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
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
    pub fn submit_bridge(&mut self, realm: &str, profile: &str, request_id: &str, command: &Command) -> Result<Receipt, BridgeError> {
        validate_identity(profile)?;
        validate_identity(request_id)?;
        let canonical = a2_release::canonical_json(command).map_err(|error|BridgeError::new(BridgeErrorCategory::InvalidInput,error.to_string()))?;
        if canonical.len()>MAX_COMMAND_BYTES {return Err(BridgeError::new(BridgeErrorCategory::InvalidInput,"command body exceeds 65536 bytes"));}
        let digest = Digest::of(&canonical).bytes().to_vec();
        let mut tx = self.client.transaction().map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error.to_string()))?;
        let head = tx.query_opt("SELECT mode FROM realm_head WHERE realm=$1 FOR UPDATE", &[&realm]).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error.to_string()))?.ok_or_else(||BridgeError::new(BridgeErrorCategory::UnavailableWriter,"realm is not available to the writer"))?;
        if let Some(row) = tx.query_opt("SELECT request_id,state,position,reason,result,payload_digest FROM command_requests WHERE realm=$1 AND principal=$2 AND request_id=$3", &[&realm,&profile,&request_id]).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error.to_string()))? {
            if row.get::<Vec<u8>>(5)!=digest {return Err(BridgeError::new(BridgeErrorCategory::Conflict,"request id already names a different command"));}
            return crate::receipt(&row).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error));
        }
        if head.get::<String>(0)!="running" {return Err(BridgeError::new(BridgeErrorCategory::UnavailableWriter,"realm is paused, recovering, or draining"));}
        if !crate::grant_matches(&mut tx,realm,profile,command.actor,command.generation).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error))? {
            return Err(BridgeError::new(BridgeErrorCategory::StaleControl,"command actor or generation differs from the current profile control"));
        }
        let pending:i64=tx.query_one("SELECT count(*) FROM command_requests WHERE realm=$1 AND state IN ('received','accepted')",&[&realm]).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error.to_string()))?.get(0);
        if pending>=crate::MAX_PENDING {return Err(BridgeError::new(BridgeErrorCategory::Busy,"command ingress is full; retry with the same request id"));}
        tx.execute("INSERT INTO command_requests (realm,principal,request_id,payload_digest,payload,state) VALUES ($1,$2,$3,$4,$5,'received')", &[&realm,&profile,&request_id,&digest,&canonical]).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error.to_string()))?;
        tx.commit().map_err(|error|BridgeError::new(BridgeErrorCategory::UnavailableWriter,format!("command acknowledgement is uncertain: {error}")))?;
        Ok(Receipt {request_id:request_id.into(),state:ReceiptState::Received,position:None,reason:None,result:None})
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
                self.validate_bridge_command(profile,command,true)?;
                let record=self.bridge_active_profile(profile)?;
                let identity=self.bridge_identity(&record)?;
                let receipt=self.store.submit_bridge(&self.realm,profile,request_id,command)?;
                Ok(BridgePayload::Receipt {identity,receipt})
            }
            BridgeOperation::SetStandingPlan {profile,request_id,command} => {
                self.validate_bridge_command(profile,command,false)?;
                let record=self.bridge_active_profile(profile)?;
                let identity=self.bridge_identity(&record)?;
                let receipt=self.store.submit_bridge(&self.realm,profile,request_id,command)?;
                Ok(BridgePayload::Receipt {identity,receipt})
            }
            BridgeOperation::GetReceipt {profile,request_id} => {
                crate::identity(request_id).map_err(|message|BridgeError::new(BridgeErrorCategory::InvalidInput,message))?;
                let record=self.bridge_profile(profile)?;
                let identity=self.bridge_identity(&record)?;
                let receipt=self.store.client.query_opt("SELECT request_id,state,position,reason,result FROM command_requests WHERE realm=$1 AND principal=$2 AND request_id=$3", &[&self.realm,&profile.as_str(),&request_id.as_str()]).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error.to_string()))?.as_ref().ok_or_else(||BridgeError::new(BridgeErrorCategory::MissingResource,"command receipt was not found for this profile")).and_then(|row|crate::receipt(row).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error)))?;
                Ok(BridgePayload::Receipt {identity,receipt})
            }
            BridgeOperation::Events {profile,cursor,limit} => {
                if *limit==0 || *limit>MAX_EVENT_PAGE {return Err(BridgeError::new(BridgeErrorCategory::InvalidInput,format!("event limit must be 1..={MAX_EVENT_PAGE}")));}
                let record=self.bridge_profile(profile)?;
                let identity=self.bridge_identity(&record)?;
                let (position,ordinal)=cursor.as_ref().map(parse_cursor).transpose()?.unwrap_or((0,-1));
                let events=self.store.events_since(&self.realm,profile,position,ordinal,*limit).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error))?;
                let next_cursor=events.last().map(|event|event_cursor(&self.realm,&event.id).map(EventCursor)).transpose()?.or_else(||cursor.clone());
                Ok(BridgePayload::Events {identity,events,cursor:next_cursor})
            }
        }
    }

    fn bridge_profile(&mut self, profile: &str) -> Result<ControllerProfile, BridgeError> {
        validate_identity(profile)?;
        self.store.profile(&self.realm,profile).map_err(|error|BridgeError::new(BridgeErrorCategory::Internal,error))?.ok_or_else(||BridgeError::new(BridgeErrorCategory::MissingProfile,"profile has no actor in this realm"))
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

    fn validate_bridge_command(&mut self, profile: &str, command: &Command, turn: bool) -> Result<(), BridgeError> {
        let record=self.bridge_active_profile(profile)?;
        if command.actor!=record.actor || Some(command.generation)!=record.generation {
            return Err(BridgeError::new(BridgeErrorCategory::StaleControl,"command actor or generation differs from the observed profile"));
        }
        if turn!=matches!(&command.intent,Intent::Act {..}) {
            return Err(BridgeError::new(BridgeErrorCategory::InvalidInput,"command variant does not match the bridge operation"));
        }
        Ok(())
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

    #[test]
    fn bridge_operation_tags_and_frames_keep_the_declared_wire_shape() {
        let request=BridgeRequest {protocol:BRIDGE_PROTOCOL,realm:"harbor".into(),operation:BridgeOperation::Profile {profile:"alice".into()}};
        let bytes=serde_json::to_vec(&request).unwrap();
        assert_eq!(bytes,br#"{"protocol":1,"realm":"harbor","operation":{"profile":{"profile":"alice"}}}"#);
        let mut frame=Vec::new();
        write_request_frame(&mut frame,&request).unwrap();
        assert_eq!(BridgeRequest::read_frame(&mut Cursor::new(frame)).unwrap().protocol,BRIDGE_PROTOCOL);
        let wrong_case=br#"{"protocol":1,"realm":"harbor","operation":{"Profile":{"profile":"alice"}}}"#;
        assert!(serde_json::from_slice::<BridgeRequest>(wrong_case).is_err());
        let response=BridgeResponse {protocol:BRIDGE_PROTOCOL,realm:"harbor".into(),result:Err(BridgeError::new(BridgeErrorCategory::MissingResource,"receipt is absent"))};
        let value=serde_json::to_value(response).unwrap();
        assert!(value["result"].get("Err").is_some());
        assert!(value["result"].get("err").is_none());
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
}
