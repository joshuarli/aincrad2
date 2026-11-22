//! Passive experiment evidence, framed independently of causal snapshots.
use super::*;
use a2_base::ids::{LocationId,SkillId};
use a2_sim::tuning_trace::TuningEvent;
use serde_json::{Value,json};
use std::fs::{File,OpenOptions};
use std::io::{Read,Seek,Write};

const FORMAT:u32=2;
const FILE:&str="tuning.bin";

#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct InitialPlayer {
    player:PlayerId,alive:bool,pub(super) level:u8,pub(super) location:LocationId,proficiency:Vec<(SkillId,u16)>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Header {
    format:u32,seed:u64,code:String,content:[u8;32],battle:[u8;32],pub(super) initial_minute:u32,
    initial_hash:[u8;32],pub(super) players:Vec<InitialPlayer>,
}
#[derive(Debug,Serialize,Deserialize)]
enum Frame {
    Header(Header),
    Sample {from_minute:u32,through_minute:u32,events:Vec<TuningEvent>},
    Final {minute:u32,final_hash:[u8;32],event_count:u64,progression:String},
}

pub(super) struct Writer {
    file:File,through_minute:u32,event_count:u64,progression:progression_health::Recorder,
}
impl Writer {
    pub(super) fn begin(root:&Path,world:&mut World)->Result<Self> {
        world.enable_tuning_trace()?;
        let header=Header {format:FORMAT,seed:world.seed,code:storage::code_identity()?,content:world.content_fp,battle:world.battle_fp,
            initial_minute:world.time.0,initial_hash:world.hash(),players:world.players.iter().map(|player|InitialPlayer {
                player:player.id,alive:player.is_alive(),level:player.body.level,location:player.body.location,
                proficiency:world.content.skills.iter().map(|skill|(skill.id,player.proficiency.get(&skill.id).map_or(0,|value|value.get()))).collect(),
            }).collect()};
        let file=OpenOptions::new().write(true).create_new(true).open(root.join(FILE))?;
        let mut writer=Self {file,through_minute:world.time.0,event_count:0,progression:progression_health::Recorder::new(world)};
        writer.append(&Frame::Header(header))?;
        Ok(writer)
    }
    fn append(&mut self,frame:&Frame)->Result<()> {
        let bytes=postcard::to_allocvec(frame)?;
        self.file.write_all(&u32::try_from(bytes.len())?.to_le_bytes())?;
        self.file.write_all(&bytes)?;self.file.write_all(blake3::hash(&bytes).as_bytes())?;
        self.file.flush()?;Ok(())
    }
    fn sample_events(&mut self,world:&World,events:Vec<TuningEvent>)->Result<()> {
        if world.time.0<self.through_minute {return Err("tuning sample clock moved backward".into());}
        self.event_count=self.event_count.checked_add(u64::try_from(events.len())?).ok_or("tuning event count overflow")?;
        self.progression.consume_events(&events);self.progression.sample(world);
        self.append(&Frame::Sample {from_minute:self.through_minute,through_minute:world.time.0,events})?;
        self.through_minute=world.time.0;Ok(())
    }
    pub(super) fn sample(&mut self,world:&mut World)->Result<()> {
        let events=world.take_tuning_trace();self.sample_events(world,events)
    }
    /// Closes the evidence and returns the final world's hash, which it records and the caller
    /// needs again: hashing a long run's world takes hundreds of milliseconds, so it is done once.
    pub(super) fn finish(mut self,world:&mut World)->Result<[u8;32]> {
        let events=world.finish_tuning_trace();self.sample_events(world,events)?;
        let final_hash=world.hash();
        self.append(&Frame::Final {minute:world.time.0,final_hash,event_count:self.event_count,
            progression:serde_json::to_string(&self.progression.report())?})?;
        Ok(final_hash)
    }
}

pub(super) struct Evidence {
    header:Header,
    pub events:Vec<TuningEvent>,
    pub progression:Value,
}
impl Evidence {
    pub(super) fn from_minute(&self)->u32 {self.header.initial_minute}
    pub(super) fn passive_gate_records(&self)->bool {self.header.format==2}
}
fn frame(file:&mut File)->Result<Option<Frame>> {
    let mut length=[0;4];if file.read(&mut length[..1])?==0 {return Ok(None);}
    file.read_exact(&mut length[1..])?;let length=u32::from_le_bytes(length);
    let position=file.stream_position()?;
    if u64::from(length)+32>file.metadata()?.len().checked_sub(position).ok_or("invalid tuning stream position")? {return Err("truncated tuning frame".into());}
    let mut bytes=vec![0;usize::try_from(length)?];file.read_exact(&mut bytes)?;
    let mut checksum=[0;32];file.read_exact(&mut checksum)?;
    if blake3::hash(&bytes).as_bytes()!=&checksum {return Err("tuning frame checksum mismatch".into());}
    Ok(Some(postcard::from_bytes(&bytes)?))
}
fn event_minute(event:&TuningEvent)->u32 {
    event.time().0
}
pub(super) fn read(saved:&SavedRun)->Result<Option<Evidence>> {
    let mut events=Vec::new();
    Ok(read_samples(&saved.root,&saved.meta,&saved.world,|sample|events.extend(sample))?
        .map(|(header,progression)|Evidence {header,events,progression}))
}

pub(super) fn read_samples(root:&Path,meta:&storage::RunMeta,world:&World,mut sample_events:impl FnMut(Vec<TuningEvent>))->Result<Option<(Header,Value)>> {
    let path=root.join(FILE);if !path.exists() {return Ok(None);}
    let mut file=File::open(&path)?;
    let Some(Frame::Header(header))=frame(&mut file)? else {return Err("tuning evidence has no header".into());};
    if !matches!(header.format,1|2)||header.seed!=meta.seed||header.code!=meta.code||header.content!=world.content_fp||header.battle!=world.battle_fp||header.players.len()!=world.players.len() {
        return Err("tuning evidence identity differs from saved run".into());
    }
    for (index,player) in header.players.iter().enumerate() {
        if player.player.index()!=index||player.level==0||player.location.index()>=world.content.locations.len()||player.proficiency.len()!=world.content.skills.len()||player.proficiency.iter().enumerate().any(|(index,(skill,points))|skill.index()!=index||*points>1000) {
            return Err("invalid initial tuning actor state".into());
        }
    }
    let mut count=0u64;let mut through=header.initial_minute;let mut final_record=None;
    while let Some(record)=frame(&mut file)? {
        if final_record.is_some() {return Err("tuning evidence continues after its final record".into());}
        match record {
            Frame::Header(_)=>return Err("duplicate tuning header".into()),
            Frame::Sample {from_minute,through_minute,events:sample}=>{
                if from_minute!=through||through_minute<from_minute||through_minute>world.time.0||sample.iter().any(|event|{let minute=event_minute(event);minute<from_minute||minute>through_minute}) {
                    return Err("tuning evidence has a gap or invalid event clock".into());
                }
                count=count.checked_add(u64::try_from(sample.len())?).ok_or("tuning event count overflow")?;
                sample_events(sample);through=through_minute;
            },
            Frame::Final {minute,final_hash,event_count,progression}=>{
                if minute!=through||minute!=world.time.0||final_hash!=world.hash()||event_count!=count {return Err("tuning final record differs from saved outcome".into());}
                final_record=Some(serde_json::from_str(&progression)?);
            },
        }
    }
    let progression=final_record.ok_or("tuning evidence has no completed final record")?;
    Ok(Some((header,progression)))
}

#[derive(Default)]
struct Learning {
    points:u64,uses:u32,timed_minutes:u64,untimed_uses:u32,instant_uses:u32,
}
impl Learning {
    fn add(&mut self,points:u16,minutes:Option<u32>)->Result<()> {
        self.points=self.points.checked_add(u64::from(points)).ok_or("learning points overflow")?;
        self.uses=self.uses.checked_add(1).ok_or("learning uses overflow")?;
        match minutes {Some(minutes)=>{
            self.timed_minutes=self.timed_minutes.checked_add(u64::from(minutes)).ok_or("practice time overflow")?;
            if minutes==0 {self.instant_uses=self.instant_uses.checked_add(1).ok_or("instant practice count overflow")?;}
        },None=>self.untimed_uses=self.untimed_uses.checked_add(1).ok_or("untimed practice count overflow")?};Ok(())
    }
    fn json(&self)->Value {
        json!({"actual_points":self.points,"uses":self.uses,"known_practice_minutes":self.timed_minutes,
            "unmeasured_duration_uses":self.untimed_uses,"instantaneous_uses":self.instant_uses,
            "points_per_hour":if self.untimed_uses==0&&self.timed_minutes>0 {Some(self.points as f64*60.0/self.timed_minutes as f64)} else {None},
            "rate_unavailable":if self.untimed_uses>0 {Some("practice durations missing")} else if self.timed_minutes==0 {Some("zero timed practice denominator")} else {None}})
    }
}
struct SkillTrack {current:u16,total:Learning,sources:BTreeMap<String,Learning>,attained:BTreeSet<usize>}

pub(super) fn learning(world:&World,evidence:Option<&Evidence>)->Result<Value> {
    let Some(evidence)=evidence else {return Ok(json!({"available":false,"reason":"run predates passive tuning capture; first attainment and source history cannot be reconstructed from clear snapshots"}));};
    let Some(scale)=world.content.runtime.scale(a2_content::runtime::ScaleName::SkillProficiency).map(|id|&world.content.scales[id.index()]) else {return Ok(json!({"available":false,"reason":"saved pack has no skill proficiency scale"}));};
    let mut tracks=BTreeMap::<(PlayerId,SkillId),SkillTrack>::new();let mut attainment=Vec::new();let mut slot_changes=Vec::new();let mut skill_losses=Vec::new();
    for player in &evidence.header.players {
        for &(skill,points) in &player.proficiency {
            let mut track=SkillTrack {current:points,total:Learning::default(),sources:BTreeMap::new(),attained:BTreeSet::new()};
            for (index,rung) in scale.rungs.iter().enumerate().filter(|(_,rung)|i32::from(points)>=rung.at) {
                track.attained.insert(index);
                attainment.push(json!({"player":player.player,"skill_id":skill,"skill":world.content.skills[skill.index()].name,
                    "rank":rung.rank,"word":rung.word,"threshold":rung.at,"minute":evidence.header.initial_minute,"source":"initial-state",
                    "cumulative_known_practice_minutes":0,"unmeasured_duration_uses":0,"learned_points":0}));
            }
            tracks.insert((player.player,skill),track);
        }
    }
    for event in &evidence.events {
        if let TuningEvent::SkillLost {time,player,skill,before,cause}=event {
            let track=tracks.get_mut(&(*player,*skill)).ok_or("skill loss references unknown actor or skill")?;
            if *before!=track.current {return Err("skill loss disagrees with preceding proficiency".into());}
            track.current=0;
            skill_losses.push(json!({"minute":time.0,"player":player,"skill_id":skill,"lost_points":before,"cause":cause}));
            continue;
        }
        if let TuningEvent::SkillSlotChanged {time,player,slot,before,after,reset_proficiency}=event {
            if !tracks.contains_key(&(*player,*after)) {return Err("skill slot event references unknown actor or skill".into());}
            if let Some(skill)=before {
                let track=tracks.get_mut(&(*player,*skill)).ok_or("skill reset references unknown actor or skill")?;
                if let Some(points)=reset_proficiency {
                    if *points!=track.current {return Err("skill reset disagrees with preceding proficiency".into());}
                    track.current=0;
                }
            } else if reset_proficiency.is_some() {return Err("skill reset has no preceding skill".into());}
            slot_changes.push(json!({"minute":time.0,"player":player,"slot":slot,"before":before,"after":after,"lost_points":reset_proficiency}));
            continue;
        }
        let TuningEvent::SkillGain {time,player,skill,before,after,source,practice_minutes}=event else {continue;};
        let track=tracks.get_mut(&(*player,*skill)).ok_or("learning event references unknown actor or skill")?;
        if *before!=track.current||after<before||*after>1000 {return Err(format!("learning trace disagrees at minute {} for actor {} skill {}: recorded {}→{}, preceding {}, source {:?}",time.0,player.0,skill.0,before,after,track.current,source).into());}
        let points=after-before;track.current=*after;track.total.add(points,*practice_minutes)?;
        let source=serde_json::to_value(source)?.as_str().ok_or("learning source is not a name")?.to_owned();
        track.sources.entry(source.clone()).or_default().add(points,*practice_minutes)?;
        for (index,rung) in scale.rungs.iter().enumerate().filter(|(_,rung)|i32::from(*after)>=rung.at) {
            if !track.attained.insert(index) {continue;}
            attainment.push(json!({"player":player,"skill_id":skill,"skill":world.content.skills[skill.index()].name,
                "rank":rung.rank,"word":rung.word,"threshold":rung.at,"minute":time.0,"source":source,
                "cumulative_known_practice_minutes":track.total.timed_minutes,"unmeasured_duration_uses":track.total.untimed_uses,
                "instantaneous_uses":track.total.instant_uses,"learned_points":track.total.points}));
        }
    }
    let mut people=Vec::new();
    for ((player,skill),track) in tracks {
        let final_points=world.players[player.index()].proficiency.get(&skill).map_or(0,|points|points.get());
        if final_points!=track.current {return Err(format!("learning trace misses proficiency changes for actor {} skill {}",player.0,skill.0).into());}
        if track.total.uses==0&&track.current==0 {continue;}
        people.push(json!({"player":player,"skill_id":skill,"skill":world.content.skills[skill.index()].name,"final_points":track.current,
            "lifetime":track.total.json(),"sources":track.sources.into_iter().map(|(source,counts)|(source,counts.json())).collect::<BTreeMap<_,_>>()}));
    }
    Ok(json!({"available":true,"from_minute":evidence.header.initial_minute,"through_minute":world.time.0,
        "observation":"actual slotted proficiency changes and first authored-rank crossings; casualties retain attainment; zero-time uses and missing practice durations remain separate",
        "first_attainment":attainment,"slot_changes":slot_changes,"skill_losses":skill_losses,"practice":people}))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn world()->World {let content=crate::test_support::content();World::new(content,&a2_battle::BattlePack::default(),1)}
    fn header(world:&World)->Header {Header {format:FORMAT,seed:world.seed,code:"fixture".into(),content:world.content_fp,battle:world.battle_fp,initial_minute:0,initial_hash:world.hash(),
        players:world.players.iter().map(|player|InitialPlayer {player:player.id,alive:player.is_alive(),level:player.body.level,location:player.body.location,proficiency:world.content.skills.iter().map(|skill|(skill.id,0)).collect()}).collect()}}
    #[test]
    fn first_attainment_uses_authored_threshold_and_retains_instantaneous_learning() {
        let mut world=world();let skill=world.content.skills[0].id;
        let scale=world.content.runtime.scale(a2_content::runtime::ScaleName::SkillProficiency).unwrap();
        let threshold=world.content.scales[scale.index()].rungs.iter().find(|rung|rung.rank.as_deref()==Some("II")).unwrap().at;
        let points=u16::try_from(threshold).unwrap();
        let evidence=Evidence {header:header(&world),events:vec![TuningEvent::SkillGain {time:SimTime(42),player:PlayerId(0),skill,before:0,after:points,source:a2_sim::tuning_trace::SkillLearningSource::Treatment,practice_minutes:Some(0)}],progression:json!({})};
        world.players[0].proficiency.insert(skill,a2_base::Permille::new(threshold));world.time=SimTime(42);
        let report=learning(&world,Some(&evidence)).unwrap();
        let ii=report["first_attainment"].as_array().unwrap().iter().find(|row|row["rank"]=="II").unwrap();
        assert_eq!(ii["minute"],42);assert_eq!(ii["source"],"treatment");assert_eq!(ii["instantaneous_uses"],1);
        assert!(report["practice"][0]["lifetime"]["points_per_hour"].is_null());
    }
    #[test]
    fn missing_capture_is_not_an_empty_attainment_history() {assert_eq!(learning(&world(),None).unwrap()["available"],false);}
    #[test]
    fn losing_a_slotted_skill_preserves_its_first_attainment_history() {
        let mut world=world();let skill=world.content.skills[0].id;let replacement=world.content.skills[1].id;
        let scale=world.content.runtime.scale(a2_content::runtime::ScaleName::SkillProficiency).unwrap();
        let points=u16::try_from(world.content.scales[scale.index()].rungs.iter().find(|rung|rung.rank.as_deref()==Some("II")).unwrap().at).unwrap();
        let evidence=Evidence {header:header(&world),events:vec![
            TuningEvent::SkillGain {time:SimTime(42),player:PlayerId(0),skill,before:0,after:points,source:a2_sim::tuning_trace::SkillLearningSource::Treatment,practice_minutes:Some(0)},
            TuningEvent::SkillSlotChanged {time:SimTime(43),player:PlayerId(0),slot:0,before:Some(skill),after:replacement,reset_proficiency:Some(points)},
        ],progression:json!({})};
        world.time=SimTime(43);
        let report=learning(&world,Some(&evidence)).unwrap();
        assert_eq!(report["first_attainment"].as_array().unwrap().iter().filter(|row|row["rank"]=="II").count(),1);
        assert_eq!(report["practice"][0]["final_points"],0);
        assert_eq!(report["slot_changes"][0]["lost_points"],points);
    }
    #[test]
    fn nerve_skill_loss_is_a_causal_loss_and_not_negative_learning() {
        let mut world=world();let skill=world.content.skills[0].id;
        let scale=world.content.runtime.scale(a2_content::runtime::ScaleName::SkillProficiency).unwrap();
        let points=u16::try_from(world.content.scales[scale.index()].rungs.iter().find(|rung|rung.rank.as_deref()==Some("II")).unwrap().at).unwrap();
        let evidence=Evidence {header:header(&world),events:vec![
            TuningEvent::SkillGain {time:SimTime(42),player:PlayerId(0),skill,before:0,after:points,source:a2_sim::tuning_trace::SkillLearningSource::Treatment,practice_minutes:Some(0)},
            TuningEvent::SkillLost {time:SimTime(43),player:PlayerId(0),skill,before:points,cause:EventId(7)},
        ],progression:json!({})};world.time=SimTime(43);
        let report=learning(&world,Some(&evidence)).unwrap();
        assert_eq!(report["first_attainment"].as_array().unwrap().iter().filter(|row|row["rank"]=="II").count(),1);
        assert_eq!(report["skill_losses"][0]["cause"],7);
        assert_eq!(report["practice"][0]["final_points"],0);
    }
    #[test]
    fn checksum_rejects_corrupt_frame_before_observation() {
        let path=std::env::temp_dir().join(format!("a2-tuning-frame-{}",std::process::id()));
        let bytes=postcard::to_allocvec(&Frame::Sample {from_minute:0,through_minute:1,events:Vec::new()}).unwrap();
        let mut file=File::create(&path).unwrap();file.write_all(&u32::try_from(bytes.len()).unwrap().to_le_bytes()).unwrap();file.write_all(&bytes).unwrap();file.write_all(&[0;32]).unwrap();drop(file);
        assert!(frame(&mut File::open(&path).unwrap()).unwrap_err().to_string().contains("checksum"));fs::remove_file(path).unwrap();
    }
}
