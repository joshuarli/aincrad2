//! Lossless saved chronicle encoding. Dictionaries belong to the file, never World.
use a2_base::{SimTime,ids::*};
use a2_protocol::{FactRef,Reason,ReasonRef};
use a2_sim::{ChronicleEvent,state::FactKey};
use serde::{Deserialize,Serialize};

const MAGIC:&[u8;4]=b"A2CH";
pub const CODEC_VERSION:u8=4;
const COMPRESSED_CODEC_VERSION:u8=3;
const LEGACY_CODEC_VERSION:u8=2;
const MAX_DECODED_CHRONICLE_BYTES:usize=512*1024*1024;
type Result<T>=std::result::Result<T,Error>;

#[derive(Debug)]
pub struct Error(String);
impl std::fmt::Display for Error {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {f.write_str(&self.0)}
}
impl std::error::Error for Error {}
impl From<postcard::Error> for Error {
    fn from(error:postcard::Error)->Self {Self(format!("invalid chronicle dictionary row: {error}"))}
}
fn invalid(message:&str)->Error {Error(message.into())}

#[derive(Deserialize)]
struct Header {kind:ChronicleKindId,actors:Vec<PlayerId>,location:LocationId}
#[derive(Serialize)]
struct HeaderRef<'a> {kind:ChronicleKindId,actors:&'a [PlayerId],location:LocationId}
#[derive(Clone,Copy,Serialize,Deserialize)]
struct Tail {item:Option<ItemId>,commitment:Option<CommitmentId>,fact:Option<FactKey>,value:i32,second:Option<i32>,expedition:Option<ExpeditionId>}
#[derive(Serialize,Deserialize)]
enum Reference {
    Consideration {id:ConsiderationId,name:u32},
    Belief(FactRef),
    Memory {about:PlayerId,slot:u8},
    Commitment(CommitmentId),
    Event,
    Trait(TraitId),
    Appeal(PlayerId),
    Condition(ConditionId),
    Impression {impression:ImpressionId,about:PlayerId},
    ExpectedAnswer {of:PlayerId,class:a2_protocol::ProposalClass},
}
#[derive(Serialize,Deserialize)]
struct TemplateReason {reference:Reference,weight:i32}

#[derive(Default)]
struct Dictionary {entries:hashbrown::HashMap<Vec<u8>,u32>}
impl Dictionary {
    fn intern(&mut self,row:Vec<u8>)->Result<u32> {
        if let Some(&id)=self.entries.get(&row) {return Ok(id);}
        let id=u32::try_from(self.entries.len()).map_err(|_|invalid("chronicle dictionary exceeds identifier range"))?;
        self.entries.insert(row,id);Ok(id)
    }
    fn write(&self,out:&mut Vec<u8>)->Result<()> {
        write_u32(out,u32::try_from(self.entries.len()).map_err(|_|invalid("chronicle dictionary exceeds identifier range"))?);
        // Lookup order is immaterial; emitted rows follow their first appearance IDs.
        let mut rows=self.entries.iter().collect::<Vec<_>>();rows.sort_unstable_by_key(|(_,id)|**id);
        for (row,_) in rows {
            write_u32(out,u32::try_from(row.len()).map_err(|_|invalid("chronicle dictionary row exceeds length range"))?);
            out.extend_from_slice(row);
        }
        Ok(())
    }
}

fn write_u32(out:&mut Vec<u8>,mut value:u32) {
    while value>=128 {out.push(((value&127) as u8)|128);value>>=7;}
    out.push(value as u8);
}
struct Reader<'a> {remaining:&'a [u8]}
impl<'a> Reader<'a> {
    fn bytes(&mut self,count:usize)->Result<&'a [u8]> {
        let (bytes,tail)=self.remaining.split_at_checked(count).ok_or_else(||invalid("truncated chronicle storage"))?;
        self.remaining=tail;Ok(bytes)
    }
    fn integer(&mut self)->Result<u32> {
        let mut value=0;
        for shift in [0,7,14,21,28] {
            let byte=self.bytes(1)?[0];
            if shift==28&&byte>15 {return Err(invalid("chronicle integer exceeds identifier range"));}
            value|=u32::from(byte&127)<<shift;
            if byte&128==0 {
                if shift>0&&byte==0 {return Err(invalid("noncanonical chronicle integer"));}
                return Ok(value);
            }
        }
        Err(invalid("invalid chronicle integer"))
    }
    fn dictionary<T>(&mut self,parse:impl Fn(&[u8])->Result<T>)->Result<Vec<T>> {
        let count=self.integer()?;
        if u64::from(count)>self.remaining.len() as u64 {return Err(invalid("chronicle dictionary count exceeds remaining bytes"));}
        let mut rows=Vec::new();
        for _ in 0..count {let length=self.integer()?;rows.push(parse(self.bytes(length as usize)?)?);}
        Ok(rows)
    }
}
fn parse<T:for<'de> Deserialize<'de>>(bytes:&[u8])->Result<T> {
    let (value,tail)=postcard::take_from_bytes(bytes)?;
    if !tail.is_empty() {return Err(invalid("trailing bytes in chronicle dictionary row"));}
    Ok(value)
}
fn row<T>(rows:&[T],index:u32)->Result<&T> {rows.get(index as usize).ok_or_else(||invalid("invalid chronicle dictionary index"))}

// A delta is a distance on the complete identifier range. Wider intermediates keep
// arithmetic checked while preserving forward references and decreasing timestamps.
const IDENTIFIER_RANGE:u64=1u64<<32;
fn relative(value:u32,previous:u32)->u32 {
    let distance=if value>=previous {u64::from(value-previous)} else {IDENTIFIER_RANGE-u64::from(previous-value)};
    u32::try_from(distance).expect("identifier distance fits its range")
}
fn advance(previous:u32,distance:u32)->u32 {
    let sum=u64::from(previous)+u64::from(distance);
    u32::try_from(if sum>=IDENTIFIER_RANGE {sum-IDENTIFIER_RANGE} else {sum}).expect("decoded identifier fits its range")
}
fn retreat(previous:u32,distance:u32)->u32 {
    if previous>=distance {previous-distance} else {u32::try_from(IDENTIFIER_RANGE-u64::from(distance-previous)).expect("decoded identifier fits its range")}
}

/// Encodes every event field and ordered reason. Dense IDs are implicit; other typed
/// histories carry their original IDs. The envelope and every dictionary count toward
/// the returned storage size, independently of canonical World serialization.
pub fn encode<E:std::borrow::Borrow<ChronicleEvent>>(events:impl ExactSizeIterator<Item=E>+Clone,fingerprint:&[u8;32])->Result<Vec<u8>> {
    let count=u32::try_from(events.len()).map_err(|_|invalid("chronicle exceeds event identifier range"))?;
    let explicit_ids=events.clone().enumerate().any(|(index,event)|event.borrow().id.0!=index as u32);
    let mut headers=Dictionary::default();let mut tails=Dictionary::default();let mut reasons=Dictionary::default();let mut names=Dictionary::default();
    let mut body=Vec::new();let mut previous_time=0;
    for event in events {
        let event=event.borrow();
        if explicit_ids {write_u32(&mut body,event.id.0);}
        // Modular deltas are a reversible integer representation, including decreasing
        // times and forward/self references. They do not impose causal validity rules.
        write_u32(&mut body,relative(event.time.0,previous_time));previous_time=event.time.0;
        write_u32(&mut body,headers.intern(postcard::to_allocvec(&HeaderRef {kind:event.kind,actors:&event.actors,location:event.location})?)?);
        write_u32(&mut body,tails.intern(postcard::to_allocvec(&Tail {item:event.item,commitment:event.commitment,fact:event.fact,value:event.value,second:event.second,expedition:event.expedition})?)?);
        let mut template=Vec::new();let mut causes=Vec::new();
        for reason in &event.reasons {
            let reference=match &reason.reference {
                ReasonRef::Consideration {id,name}=>Reference::Consideration {id:*id,name:names.intern(name.as_bytes().to_vec())?},
                ReasonRef::Belief(fact)=>Reference::Belief(fact.clone()),
                ReasonRef::Memory {about,slot}=>Reference::Memory {about:*about,slot:*slot},
                ReasonRef::Commitment(id)=>Reference::Commitment(*id),
                ReasonRef::Event(id)=>{causes.push(relative(event.id.0,id.0));Reference::Event},
                ReasonRef::Trait(id)=>Reference::Trait(*id),
                ReasonRef::Appeal(id)=>Reference::Appeal(*id),
                ReasonRef::Condition(id)=>Reference::Condition(*id),
                ReasonRef::Impression {impression,about}=>Reference::Impression {impression:*impression,about:*about},
                ReasonRef::ExpectedAnswer {of,class}=>Reference::ExpectedAnswer {of:*of,class:*class},
            };
            template.push(TemplateReason {reference,weight:reason.weight});
        }
        write_u32(&mut body,reasons.intern(postcard::to_allocvec(&template)?)?);
        for cause in causes {write_u32(&mut body,cause);}
    }
    let mut payload=Vec::new();payload.push(u8::from(explicit_ids));write_u32(&mut payload,count);
    headers.write(&mut payload)?;tails.write(&mut payload)?;reasons.write(&mut payload)?;names.write(&mut payload)?;
    payload.extend_from_slice(&body);
    let compressed=zstd::bulk::compress(&payload,3).map_err(|_|invalid("chronicle compression failed"))?;
    let mut out=MAGIC.to_vec();out.push(CODEC_VERSION);out.extend_from_slice(fingerprint);out.extend_from_slice(&compressed);Ok(out)
}

fn decompress(payload:&[u8])->Result<Vec<u8>> {
    use miniz_oxide::{DataFormat,MZFlush,MZStatus,inflate::stream::{InflateState,inflate}};
    const OUTPUT_CHUNK:usize=32*1024;
    let mut state=InflateState::new_boxed(DataFormat::Raw);
    let mut decoded=Vec::new();let mut consumed=0;
    loop {
        let mut chunk=[0;OUTPUT_CHUNK];
        let result=inflate(&mut state,&payload[consumed..],&mut chunk,MZFlush::None);
        let status=result.status.map_err(|_|invalid("invalid compressed chronicle storage"))?;
        consumed=consumed.checked_add(result.bytes_consumed).ok_or_else(||invalid("chronicle storage length overflow"))?;
        let written=result.bytes_written;
        if decoded.len().checked_add(written).is_none_or(|length|length>MAX_DECODED_CHRONICLE_BYTES) {return Err(invalid("decoded chronicle storage exceeds 512 MiB"));}
        decoded.extend_from_slice(&chunk[..written]);
        if status==MZStatus::StreamEnd {
            if consumed!=payload.len() {return Err(invalid("trailing bytes in compressed chronicle storage"));}
            return Ok(decoded);
        }
        if result.bytes_consumed==0&&written==0 {return Err(invalid("truncated compressed chronicle storage"));}
    }
}

fn decompress_zstd(payload:&[u8])->Result<Vec<u8>> {
    let frame_size=zstd::zstd_safe::find_frame_compressed_size(payload).map_err(|_|invalid("invalid compressed chronicle storage"))?;
    if frame_size!=payload.len() {return Err(invalid("trailing bytes in compressed chronicle storage"));}
    let size=zstd::stream::decompressed_size(payload).ok_or_else(||invalid("chronicle frame has no decoded length"))?;
    if size>MAX_DECODED_CHRONICLE_BYTES as u64 {return Err(invalid("decoded chronicle storage exceeds 512 MiB"));}
    zstd::bulk::decompress(payload,size as usize).map_err(|_|invalid("invalid compressed chronicle storage"))
}

/// Decodes the supported codecs for the expected content pack. Corrupt envelopes,
/// rows, dictionary references, truncated bodies and trailing bytes are errors.
pub fn decode(bytes:&[u8],fingerprint:&[u8;32])->Result<Vec<ChronicleEvent>> {
    let mut input=Reader {remaining:bytes};
    if input.bytes(4)?!=MAGIC {return Err(invalid("invalid chronicle storage marker"));}
    let version=input.bytes(1)?[0];
    if input.bytes(32)?!=fingerprint {return Err(invalid("chronicle content fingerprint mismatch"));}
    match version {
        LEGACY_CODEC_VERSION=>decode_payload_v3(input.remaining),
        COMPRESSED_CODEC_VERSION=>decode_payload_v3(&decompress(input.remaining)?),
        CODEC_VERSION=>decode_payload_v3(&decompress_zstd(input.remaining)?),
        _=>Err(invalid("unsupported chronicle storage version")),
    }
}

fn decode_payload_v3(bytes:&[u8])->Result<Vec<ChronicleEvent>> {
    let mut input=Reader {remaining:bytes};
    let explicit_ids=match input.bytes(1)?[0] {0=>false,1=>true,_=>return Err(invalid("invalid chronicle storage flags"))};
    let count=input.integer()?;
    let headers:Vec<Header>=input.dictionary(parse)?;
    let tails:Vec<Tail>=input.dictionary(parse)?;
    let templates:Vec<Vec<TemplateReason>>=input.dictionary(parse)?;
    let names:Vec<String>=input.dictionary(|bytes|String::from_utf8(bytes.to_vec()).map_err(|_|invalid("invalid UTF-8 chronicle consideration name")))?;
    for template in &templates {for reason in template {if let Reference::Consideration {name,..}=&reason.reference {row(&names,*name)?;}}}
    if u64::from(count)>input.remaining.len() as u64/4 {return Err(invalid("chronicle event count exceeds remaining bytes"));}
    let mut events=Vec::new();let mut time=0u32;
    for index in 0..count {
        let id=EventId(if explicit_ids {input.integer()?} else {index});
        time=advance(time,input.integer()?);
        let header=row(&headers,input.integer()?)?;let tail=row(&tails,input.integer()?)?;let template=row(&templates,input.integer()?)?;
        let mut reasons=Vec::new();
        for reason in template {
            let reference=match &reason.reference {
                Reference::Consideration {id,name}=>ReasonRef::Consideration {id:*id,name:row(&names,*name)?.clone()},
                Reference::Belief(fact)=>ReasonRef::Belief(fact.clone()),
                Reference::Memory {about,slot}=>ReasonRef::Memory {about:*about,slot:*slot},
                Reference::Commitment(id)=>ReasonRef::Commitment(*id),
                Reference::Event=>ReasonRef::Event(EventId(retreat(id.0,input.integer()?))),
                Reference::Trait(id)=>ReasonRef::Trait(*id),
                Reference::Appeal(id)=>ReasonRef::Appeal(*id),
                Reference::Condition(id)=>ReasonRef::Condition(*id),
                Reference::Impression {impression,about}=>ReasonRef::Impression {impression:*impression,about:*about},
                Reference::ExpectedAnswer {of,class}=>ReasonRef::ExpectedAnswer {of:*of,class:*class},
            };
            reasons.push(Reason {reference,weight:reason.weight});
        }
        events.push(ChronicleEvent {id,time:SimTime(time),kind:header.kind,actors:header.actors.clone(),location:header.location,reasons,item:tail.item,commitment:tail.commitment,fact:tail.fact,value:tail.value,second:tail.second,expedition:tail.expedition});
    }
    if !input.remaining.is_empty() {return Err(invalid("trailing bytes in chronicle storage"));}
    Ok(events)
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    use a2_protocol::{FactRef,Reason,ReasonRef};
    use a2_sim::{ChronicleEvent,state::FactKey};

    fn event(id:u32,time:u32)->ChronicleEvent {
        ChronicleEvent {id:EventId(id),time:SimTime(time),kind:ChronicleKindId(u16::MAX),actors:vec![PlayerId(u32::MAX),PlayerId(1),PlayerId(u32::MAX)],location:LocationId(u16::MAX),
            reasons:vec![
                Reason {reference:ReasonRef::Consideration {id:ConsiderationId(u16::MAX),name:"exact\0名".into()},weight:i32::MIN},
                Reason {reference:ReasonRef::Belief(FactRef {kind:FactKindId(u16::MAX),a:u32::MAX,b:7}),weight:i32::MAX},
                Reason {reference:ReasonRef::Memory {about:PlayerId(u32::MAX),slot:u8::MAX},weight:-1},
                Reason {reference:ReasonRef::Commitment(CommitmentId(u32::MAX)),weight:0},
                Reason {reference:ReasonRef::Event(EventId(u32::MAX)),weight:1},
                Reason {reference:ReasonRef::Event(EventId(0)),weight:-17},
                Reason {reference:ReasonRef::Trait(TraitId(u16::MAX)),weight:31},
                Reason {reference:ReasonRef::Appeal(PlayerId(u32::MAX)),weight:2},
                Reason {reference:ReasonRef::Condition(ConditionId(u16::MAX)),weight:-3},
                Reason {reference:ReasonRef::Impression {impression:ImpressionId(u16::MAX),about:PlayerId(u32::MAX)},weight:-300},
                Reason {reference:ReasonRef::ExpectedAnswer {of:PlayerId(u32::MAX),class:a2_protocol::ProposalClass::Command},weight:-100}],
            item:Some(ItemId(u32::MAX)),commitment:Some(CommitmentId(u32::MAX)),fact:Some(FactKey {kind:FactKindId(u16::MAX),a:u32::MAX,b:0}),value:i32::MIN,second:Some(i32::MAX),expedition:Some(ExpeditionId(u32::MAX))}
    }
    fn legacy_payload(events:&[ChronicleEvent])->Vec<u8> {
        let count=u32::try_from(events.len()).unwrap();
        let explicit_ids=events.iter().enumerate().any(|(index,event)|event.id.0!=index as u32);
        let mut headers=Dictionary::default();let mut tails=Dictionary::default();let mut reasons=Dictionary::default();let mut names=Dictionary::default();
        let mut body=Vec::new();let mut previous_time=0;
        for event in events {
            if explicit_ids {write_u32(&mut body,event.id.0);}
            write_u32(&mut body,relative(event.time.0,previous_time));previous_time=event.time.0;
            write_u32(&mut body,headers.intern(postcard::to_allocvec(&HeaderRef {kind:event.kind,actors:&event.actors,location:event.location}).unwrap()).unwrap());
            write_u32(&mut body,tails.intern(postcard::to_allocvec(&Tail {item:event.item,commitment:event.commitment,fact:event.fact,value:event.value,second:event.second,expedition:event.expedition}).unwrap()).unwrap());
            let mut template=Vec::new();let mut causes=Vec::new();
            for reason in &event.reasons {
                let reference=match &reason.reference {
                    ReasonRef::Consideration {id,name}=>Reference::Consideration {id:*id,name:names.intern(name.as_bytes().to_vec()).unwrap()},
                    ReasonRef::Belief(fact)=>Reference::Belief(fact.clone()),
                    ReasonRef::Memory {about,slot}=>Reference::Memory {about:*about,slot:*slot},
                    ReasonRef::Commitment(id)=>Reference::Commitment(*id),
                    ReasonRef::Event(id)=>{causes.push(relative(event.id.0,id.0));Reference::Event},
                    ReasonRef::Trait(id)=>Reference::Trait(*id),
                    ReasonRef::Appeal(id)=>Reference::Appeal(*id),
                    ReasonRef::Condition(id)=>Reference::Condition(*id),
                    ReasonRef::Impression {impression,about}=>Reference::Impression {impression:*impression,about:*about},
                    ReasonRef::ExpectedAnswer {of,class}=>Reference::ExpectedAnswer {of:*of,class:*class},
                };
                template.push(TemplateReason {reference,weight:reason.weight});
            }
            write_u32(&mut body,reasons.intern(postcard::to_allocvec(&template).unwrap()).unwrap());
            for cause in causes {write_u32(&mut body,cause);}
        }
        let mut payload=Vec::new();payload.push(u8::from(explicit_ids));write_u32(&mut payload,count);
        headers.write(&mut payload).unwrap();tails.write(&mut payload).unwrap();reasons.write(&mut payload).unwrap();names.write(&mut payload).unwrap();
        payload.extend_from_slice(&body);payload
    }
    fn legacy_version(version:u8,events:&[ChronicleEvent],fingerprint:&[u8;32])->Vec<u8> {
        let mut encoded=MAGIC.to_vec();encoded.push(version);encoded.extend_from_slice(fingerprint);
        let payload=legacy_payload(events);
        if version==COMPRESSED_CODEC_VERSION {encoded.extend_from_slice(&miniz_oxide::deflate::compress_to_vec(&payload,6));}
        else {encoded.extend_from_slice(&payload);}
        encoded
    }

    #[test]
    fn exact_roundtrip_preserves_all_typed_slots_reasons_and_unusual_references() {
        for events in [vec![],vec![event(0,0),event(1,u32::MAX),event(2,7)],vec![event(u32::MAX,1),event(1,0)]] {
            let encoded=encode(events.iter(),&[7;32]).unwrap();
            let restored=decode(&encoded,&[7;32]).unwrap();
            assert_eq!(postcard::to_allocvec(&restored).unwrap(),postcard::to_allocvec(&events).unwrap());
            assert_eq!(encode(restored.iter(),&[7;32]).unwrap(),encoded);
            assert_eq!(decode(&legacy_version(LEGACY_CODEC_VERSION,&events,&[7;32]),&[7;32]).unwrap(),events);
            assert_eq!(decode(&legacy_version(COMPRESSED_CODEC_VERSION,&events,&[7;32]),&[7;32]).unwrap(),events);
        }
    }

    #[test]
    fn dictionaries_preserve_names_even_when_one_id_has_different_names() {
        let mut second=event(1,1);
        if let ReasonRef::Consideration {name,..}=&mut second.reasons[0].reference {*name="different".into();}
        let events=vec![event(0,0),second];
        assert_eq!(decode(&encode(events.iter(),&[0;32]).unwrap(),&[0;32]).unwrap(),events);
        let repeated=(0..200).map(|id|event(id,id)).collect::<Vec<_>>();
        assert!(encode(repeated.iter(),&[0;32]).unwrap().len()<postcard::to_allocvec(&repeated).unwrap().len());
    }

    #[test]
    fn absent_slots_empty_vectors_and_multiple_causal_distances_are_exact() {
        let mut first=event(0,9);first.actors.clear();first.reasons.clear();first.item=None;first.commitment=None;first.fact=None;first.second=None;first.expedition=None;
        let mut second=first.clone();second.id=EventId(1);
        second.reasons=vec![Reason {reference:ReasonRef::Event(EventId(0)),weight:1},Reason {reference:ReasonRef::Event(EventId(1)),weight:0}];
        let mut third=second.clone();third.id=EventId(2);
        let events=vec![first,second,third];
        assert_eq!(decode(&encode(events.iter(),&[0;32]).unwrap(),&[0;32]).unwrap(),events);
    }

    #[test]
    fn invalid_dictionary_rows_and_indices_are_rejected() {
        let mut encoded=legacy_version(LEGACY_CODEC_VERSION,&[event(0,0)],&[0;32]);
        let mut input=Reader {remaining:&encoded};input.bytes(38).unwrap();input.integer().unwrap();
        for _ in 0..4 {input.dictionary(|row|Ok(row.to_vec())).unwrap();}
        let body=encoded.len()-input.remaining.len();
        encoded[body+1]=127;
        assert!(decode(&encoded,&[0;32]).unwrap_err().to_string().contains("dictionary index"));
        let mut malformed=MAGIC.to_vec();malformed.push(LEGACY_CODEC_VERSION);malformed.extend_from_slice(&[0;32]);malformed.extend_from_slice(&[0,0,1,1,0,0,0,0]);
        assert!(decode(&malformed,&[0;32]).unwrap_err().to_string().contains("dictionary row"));
    }

    #[test]
    fn malformed_envelopes_truncation_and_trailing_bytes_fail_explicitly() {
        let encoded=encode([event(0,0)].iter(),&[9;32]).unwrap();
        for length in 0..encoded.len() {assert!(decode(&encoded[..length],&[9;32]).is_err(),"accepted truncated length {length}");}
        assert!(decode(&encoded,&[8;32]).unwrap_err().to_string().contains("fingerprint"));
        let mut wrong=encoded.clone();wrong[4]=u8::MAX;
        assert!(decode(&wrong,&[9;32]).unwrap_err().to_string().contains("version"));
        let mut trailing=encoded;trailing.push(0);
        assert!(decode(&trailing,&[9;32]).unwrap_err().to_string().contains("trailing"));
    }
}
