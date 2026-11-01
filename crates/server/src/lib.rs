//! Durable application boundary around one private authoritative session.

use std::collections::BTreeMap;
use std::path::Path;
use a2_base::ids::{PlayerId, SceneId};
use a2_content::{SceneDescription, TilePoint};
use a2_protocol::{LifecycleEvent, Observation, Turn, TurnReport};
use a2_release::{Digest, EngineDescriptor, LoadedRelease};
use a2_runtime::{AuthorityGeneration, GameSession, NormalizedInput, SessionInput, SimInstant, StandingPlan};
use pg::{Client, Row, Transaction};
use serde::{Deserialize, Serialize};

pub mod pg;
pub mod bridge;

pub type Result<T> = std::result::Result<T, String>;
pub const MAX_COMMAND_BYTES: usize = 64 * 1024;
pub const MAX_PENDING: i64 = 1024;
pub const MAX_BATCH: i64 = 64;
pub const MAX_OUTBOX_PENDING: i64 = 4096;
pub const MAX_WORK: u32 = 4096;
pub const MAX_ADMISSION_POPULATION:u16=1000;
pub use a2_protocol::MAX_EVENT_PAGE;
pub const MAX_DATABASE_WAIT_MILLIS:u64=5000;
/// A database connection that neither accepts nor sends bytes for this long while a
/// reply is due is treated as lost. It exceeds the statement and lock timeouts so a slow
/// statement reports its own SQL error before the connection is given up.
pub const MAX_DATABASE_SILENCE_MILLIS:u64=15000;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Command {
    pub actor: PlayerId,
    pub generation: AuthorityGeneration,
    pub not_before: SimInstant,
    pub expires: Option<SimInstant>,
    pub intent: Intent,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Intent { Act { opportunity: u32, turn: Turn }, SetPlan { plan: StandingPlan }, Move { scene: SceneId, to: TilePoint } }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReceiptState { Received, Accepted, Applied, Rejected, Superseded, Expired }
impl ReceiptState {
    pub fn terminal(self) -> bool { matches!(self, Self::Applied | Self::Rejected | Self::Superseded | Self::Expired) }
    fn name(self) -> &'static str { match self { Self::Received=>"received", Self::Accepted=>"accepted", Self::Applied=>"applied", Self::Rejected=>"rejected", Self::Superseded=>"superseded", Self::Expired=>"expired" } }
    fn parse(value: &str) -> Result<Self> { match value { "received"=>Ok(Self::Received), "accepted"=>Ok(Self::Accepted), "applied"=>Ok(Self::Applied), "rejected"=>Ok(Self::Rejected), "superseded"=>Ok(Self::Superseded), "expired"=>Ok(Self::Expired), _=>Err(format!("invalid durable receipt state {value}")) } }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Receipt { pub request_id: String, pub state: ReceiptState, pub normalized_order:Option<u32>, pub position: Option<String>, pub reason: Option<String>, pub result:Option<TurnReport> }
#[derive(Clone, Debug, Serialize)]
pub struct Health { pub realm: String, pub epoch: String, pub position: String, pub horizon: SimInstant, pub mode: String, pub pending: i64, pub unpublished: i64 }
/// One player as the local operator sees the committed realm. This is not a controller
/// view: it names the location and activity, and no client route serves it.
#[derive(Clone, Debug, Serialize)]
pub struct RosterActor { pub id: PlayerId, pub name: String, pub location: a2_base::ids::LocationId, pub location_name: String, pub controller: String, pub alive: bool, pub activity: Option<a2_protocol::Action>, pub activity_ends: Option<a2_base::SimTime>, pub tile: Option<TilePoint> }
#[derive(Clone, Debug, Serialize)]
pub struct RealmRoster { pub realm: String, pub release: Digest, pub position: String, pub horizon: SimInstant, pub players: Vec<RosterActor> }
#[derive(Clone, Debug, Serialize)]
pub struct SceneTarget { pub kind: String, pub label: String, pub at: TilePoint, pub reachable: bool }
#[derive(Clone, Debug, Serialize)]
pub struct SceneCheck { pub scene: SceneDescription, pub walkable_tiles: usize, pub targets: Vec<SceneTarget>, pub reachable: bool }
#[derive(Clone, Debug, Serialize)]
pub struct RealmScenes { pub realm: String, pub release: Digest, pub position: String, pub scenes: Vec<SceneCheck> }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event { pub id: String, pub payload: PublicationPayload }
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum PublicationPayload {
    Receipt(Receipt),
    Join(bridge::JoinReceipt),
    ProjectionRef {actor:PlayerId,generation:AuthorityGeneration,position:String,release:Digest},
    Lifecycle(LifecycleEvent),
}
#[derive(PartialEq,Eq)]
struct Projection {principal:String,generation:AuthorityGeneration,observation:Observation}
#[derive(Clone,Debug,Serialize)]
pub struct Publication {pub principal:String,pub event:Event}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ControllerProfile {pub profile:String,pub actor:PlayerId,pub generation:Option<AuthorityGeneration>,pub active:bool,pub principal:Option<String>}

pub struct Store { client: Client, build_id:String, build_path:String }
impl Store {
    pub fn connect(url: &str) -> Result<Self> {
        Self::connect_nominated_build(url,&std::env::current_exe().map_err(|error|error.to_string())?)
    }
    /// Differential test hosts can nominate the exact server binary under test.
    /// Deployed hosts use connect, which binds recovery to their own executable.
    pub fn connect_nominated_build(url:&str,executable:&Path)->Result<Self> {
        let build_path=std::fs::canonicalize(executable).map_err(|error|error.to_string())?.to_str().ok_or("executable path is not UTF-8")?.to_string();
        let mut file=std::fs::File::open(&build_path).map_err(|error|error.to_string())?;
        let mut hash=blake3::Hasher::new();use std::io::Read;let mut buffer=[0u8;64*1024];
        loop {let count=file.read(&mut buffer).map_err(|error|error.to_string())?;if count==0{break;}hash.update(&buffer[..count]);}
        let build_id=hash.finalize().to_hex().to_string();
        let mut client=Client::connect(url,std::time::Duration::from_millis(MAX_DATABASE_WAIT_MILLIS),std::time::Duration::from_millis(MAX_DATABASE_SILENCE_MILLIS)).map_err(db)?;
        client.batch_execute("SET synchronous_commit=on; SET statement_timeout=5000; SET lock_timeout=5000").map_err(db)?;
        Ok(Self{client,build_id,build_path})
    }
    pub fn migrate(&mut self) -> Result<()> { self.client.batch_execute(include_str!("../schema.sql")).map_err(db) }
    pub fn initialize(&mut self, realm: &str, release_path: &Path, seed: u64) -> Result<()> {
        identity(realm)?;
        let release = a2_release::load(release_path, &EngineDescriptor::current()).map_err(|error|error.to_string())?;
        let session = GameSession::new(a2_sim::World::new_shared(release.packs().content().clone(), release.packs().battle().clone(), seed).told_in(release.packs().telling().clone()));
        let mut tx = self.client.transaction().map_err(db)?;
        register_release(&mut tx, &release, release_path)?;
        tx.execute("INSERT INTO runtime_builds (build_id,engine_identity,executable_path) VALUES ($1,$2,$3) ON CONFLICT (build_id) DO NOTHING", &[&self.build_id,&EngineDescriptor::current().semantics_source_id.hex(),&self.build_path]).map_err(db)?;
        let horizon = encode(&session.now())?;
        let digest = session.digest().to_vec();
        tx.execute("INSERT INTO realm_head (realm,epoch,position,next_order,release_id,horizon,execution_digest,mode,runtime_build_id) VALUES ($1,1,0,1,$2,$3,$4,'recovering',$5)", &[&realm, &release.id().hex(), &horizon, &digest,&self.build_id]).map_err(db)?;
        let checkpoint = write_checkpoint(&mut tx, realm, 0, 1, &release.id().hex(), &session)?;
        tx.execute("UPDATE realm_head SET checkpoint=$2 WHERE realm=$1", &[&realm, &checkpoint]).map_err(db)?;
        tx.commit().map_err(db)
    }
    pub fn health(&mut self, realm: &str) -> Result<Health> {
        // One MVCC statement reads a committed boundary without waiting for
        // a speculative writer's row lock, including during slow persistence.
        let head=self.client.query_one("SELECT epoch,position,horizon,mode,(SELECT count(*) FROM command_requests WHERE realm=$1 AND state IN ('received','accepted')),(SELECT count(*) FROM outbox WHERE realm=$1 AND NOT delivered) FROM realm_head WHERE realm=$1", &[&realm]).map_err(db)?;
        Ok(Health { realm:realm.into(), epoch:head.get::<i64>(0).to_string(), position:head.get::<i64>(1).to_string(), horizon:decode(head.get::<Vec<u8>>(2).as_slice())?, mode:head.get(3), pending:head.get(4), unpublished:head.get(5) })
    }
    /// Read the committed realm at its journal head without taking the writer's fence or
    /// advancing anything. The recovery replay is the same one `serve` performs, so this
    /// also proves a checkpoint and its journal can be loaded by this executable.
    pub fn roster(&mut self, realm: &str) -> Result<RealmRoster> {
        let (release, session, position, _) = recover(self, realm)?;
        let content = release.packs().content();
        let players = session.world.players.iter().map(|player| {
            let location = player.body.location;
            let controller = match player.controller { a2_sim::Controller::Heuristic => "heuristic", a2_sim::Controller::External(_) => "external" };
            RosterActor {
                id: player.id,
                name: content.names[player.name.index()].clone(),
                location,
                location_name: content.locations[location.index()].name.clone(),
                controller: controller.into(),
                alive: player.is_alive(),
                activity: player.activity.as_ref().map(|activity| activity.action.clone()),
                activity_ends: player.activity.as_ref().map(|activity| activity.ends),
                tile: session.world.scene_status(player.id, session.now()).map(|scene| scene.self_actor.position),
            }
        }).collect();
        Ok(RealmRoster { realm: realm.into(), release: release.id(), position: position.to_string(), horizon: session.now(), players })
    }
    /// Validate every compiled scene in the realm's archived release and prove each
    /// spawn, anchor and exit is reachable from the first spawn.
    pub fn scenes(&mut self, realm: &str) -> Result<RealmScenes> {
        let (release, _, position, _) = recover(self, realm)?;
        let content = release.packs().content();
        let mut scenes = Vec::new();
        for scene in &content.scenes {
            scene.validate_geometry()?;
            scene.validate_targets(content)?;
            let description = scene.description(content)?;
            let start = scene.spawns.first().ok_or("scene has no spawn")?.at;
            let mut targets = Vec::new();
            for spawn in &scene.spawns {
                targets.push(SceneTarget { kind: "spawn".into(), label: spawn.name.clone(), at: spawn.at, reachable: scene.path(start, spawn.at).is_some() });
            }
            for (anchor, described) in scene.anchors.iter().zip(&description.anchors) {
                targets.push(SceneTarget { kind: anchor.kind.name().into(), label: described.label.clone(), at: anchor.at, reachable: scene.path(start, anchor.at).is_some() });
            }
            for (exit, described) in scene.exits.iter().zip(&description.exits) {
                targets.push(SceneTarget { kind: "exit".into(), label: described.to_name.clone(), at: exit.at, reachable: scene.path(start, exit.at).is_some() });
            }
            let reachable = targets.iter().all(|target| target.reachable);
            if !reachable {
                return Err(format!("scene {} has a target unreachable from its first spawn", description.scene.0));
            }
            scenes.push(SceneCheck { walkable_tiles: scene.tiles.iter().filter(|tile| tile.walkable()).count(), scene: description, targets, reachable });
        }
        if scenes.is_empty() {
            return Err("realm release has no compiled scene".into());
        }
        Ok(RealmScenes { realm: realm.into(), release: release.id(), position: position.to_string(), scenes })
    }
    pub fn receipt(&mut self, realm: &str, principal: &str, request_id: &str) -> Result<Receipt> {
        self.client.query_opt("SELECT request_id,state,normalized_order,position,reason,result FROM command_requests WHERE realm=$1 AND principal=$2 AND request_id=$3", &[&realm,&principal,&request_id]).map_err(db)?.as_ref().ok_or_else(||"receipt not found for principal".into()).and_then(receipt)
    }
    pub fn profile(&mut self,realm:&str,profile:&str)->Result<Option<ControllerProfile>> {
        identity(profile)?;
        self.client.query_opt("SELECT p.actor,g.generation,g.active,g.principal FROM controller_profiles p LEFT JOIN control_grants g ON g.realm=p.realm AND g.actor=p.actor WHERE p.realm=$1 AND p.profile=$2",&[&realm,&profile]).map_err(db)?.map(|row|profile_record(profile,row)).transpose()
    }
    pub fn submit(&mut self, realm: &str, principal: &str, request_id: &str, bytes: &[u8]) -> Result<Receipt> {
        identity(principal)?; identity(request_id)?;
        if bytes.len()>MAX_COMMAND_BYTES { return Err("command body exceeds 65536 bytes".into()); }
        let command: Command = a2_release::decode_json(bytes,"command").map_err(|error|error.to_string())?;
        let source:serde_json::Value=serde_json::from_slice(bytes).map_err(|error|error.to_string())?;
        bridge::validate_command_json(&source).map_err(|error|error.message)?;
        self.submit_command(realm,principal,request_id,&command,None).map_err(|error|error.message)
    }
    pub(crate) fn submit_command(&mut self,realm:&str,principal:&str,request_id:&str,command:&Command,writer_fence:Option<(i64,i64)>)->std::result::Result<Receipt,bridge::BridgeError> {
        bridge::validate_identity(principal)?;
        bridge::validate_identity(request_id)?;
        let canonical=a2_release::canonical_json(command).map_err(|error|bridge::BridgeError::new(bridge::BridgeErrorCategory::InvalidInput,error.to_string()))?;
        if canonical.len()>MAX_COMMAND_BYTES {return Err(bridge::BridgeError::new(bridge::BridgeErrorCategory::InvalidInput,"canonical command body exceeds 65536 bytes"));}
        let digest=Digest::of(&canonical).bytes().to_vec();
        let mut tx=self.client.transaction().map_err(|error|bridge::BridgeError::new(bridge::BridgeErrorCategory::Internal,db(error)))?;
        let head=if let Some((epoch,position))=writer_fence {
            fence(&mut tx,realm,epoch,position).map_err(|_|bridge::BridgeError::new(bridge::BridgeErrorCategory::UnavailableWriter,"realm writer is fenced or its committed position changed"))?
        } else {
            tx.query_opt("SELECT mode FROM realm_head WHERE realm=$1 FOR UPDATE",&[&realm]).map_err(|error|bridge::BridgeError::new(bridge::BridgeErrorCategory::Internal,db(error)))?.ok_or_else(||bridge::BridgeError::new(bridge::BridgeErrorCategory::UnavailableWriter,"realm is not available to the writer"))?
        };
        if let Some(row)=tx.query_opt("SELECT request_id,state,normalized_order,position,reason,result,payload_digest FROM command_requests WHERE realm=$1 AND principal=$2 AND request_id=$3",&[&realm,&principal,&request_id]).map_err(|error|bridge::BridgeError::new(bridge::BridgeErrorCategory::Internal,db(error)))? {
            if row.get::<Vec<u8>>(6)!=digest {return Err(bridge::BridgeError::new(bridge::BridgeErrorCategory::Conflict,"request-id conflict: original payload differs"));}
            return receipt(&row).map_err(|error|bridge::BridgeError::new(bridge::BridgeErrorCategory::Internal,error));
        }
        if head.get::<String>(0)!="running" {return Err(bridge::BridgeError::new(bridge::BridgeErrorCategory::UnavailableWriter,"realm is paused, recovering, or draining"));}
        if writer_fence.is_some() {
            let profile_actor=tx.query_opt("SELECT actor FROM controller_profiles WHERE realm=$1 AND profile=$2",&[&realm,&principal]).map_err(|error|bridge::BridgeError::new(bridge::BridgeErrorCategory::Internal,db(error)))?.ok_or_else(||bridge::BridgeError::new(bridge::BridgeErrorCategory::MissingProfile,"profile has no actor in this realm"))?.get::<i64>(0);
            if profile_actor!=i64::from(command.actor.0) || !grant_matches(&mut tx,realm,principal,command.actor,command.generation).map_err(|error|bridge::BridgeError::new(bridge::BridgeErrorCategory::Internal,error))? {
                return Err(bridge::BridgeError::new(bridge::BridgeErrorCategory::StaleControl,"command actor or generation differs from the current profile control"));
            }
        } else if !grant_matches(&mut tx,realm,principal,command.actor,command.generation).map_err(|error|bridge::BridgeError::new(bridge::BridgeErrorCategory::Internal,error))? {
            return Err(bridge::BridgeError::new(bridge::BridgeErrorCategory::StaleControl,"control grant revoked or belongs to another principal"));
        }
        let pending:i64=tx.query_one("SELECT count(*) FROM command_requests WHERE realm=$1 AND state IN ('received','accepted')",&[&realm]).map_err(|error|bridge::BridgeError::new(bridge::BridgeErrorCategory::Internal,db(error)))?.get(0);
        if pending>=MAX_PENDING {return Err(bridge::BridgeError::new(bridge::BridgeErrorCategory::Busy,"command ingress full; retry with the same request-id"));}
        tx.execute("INSERT INTO command_requests (realm,principal,request_id,payload_digest,payload,state) VALUES ($1,$2,$3,$4,$5,'received')",&[&realm,&principal,&request_id,&digest,&canonical]).map_err(|error|bridge::BridgeError::new(bridge::BridgeErrorCategory::Internal,db(error)))?;
        tx.commit().map_err(|error|bridge::BridgeError::new(bridge::BridgeErrorCategory::UnavailableWriter,format!("command acknowledgement is uncertain: {}",db(error))))?;
        Ok(Receipt {request_id:request_id.into(),state:ReceiptState::Received,normalized_order:None,position:None,reason:None,result:None})
    }
    /// Delivery acknowledgements never mutate gameplay. A lost acknowledgement
    /// repeats the same durable event identity on the next bounded read.
    pub fn events(&mut self, realm: &str, principal: &str, limit: u32) -> Result<Vec<Event>> {
        if limit==0 || limit>MAX_EVENT_PAGE { return Err(format!("event limit must be 1..={MAX_EVENT_PAGE}")); }
        self.client.query("SELECT position,ordinal,payload FROM outbox WHERE realm=$1 AND principal=$2 AND NOT delivered ORDER BY position,ordinal LIMIT $3", &[&realm,&principal,&i64::from(limit)]).map_err(db)?.into_iter().map(|row| Ok(Event{id:format!("{}:{}:{}",realm,row.get::<i64>(0),row.get::<i32>(1)),payload:decode(&row.get::<Vec<u8>>(2))?})).collect()
    }
    /// Clients resume their own cursor independently of the publication gateway.
    /// An offline client therefore cannot hold the gateway's outbox queue open.
    pub fn events_since(&mut self,realm:&str,principal:&str,position:i64,ordinal:i32,limit:u32)->Result<Vec<Event>> {
        if limit==0 || limit>MAX_EVENT_PAGE {return Err(format!("event limit must be 1..={MAX_EVENT_PAGE}"));}
        self.client.query("SELECT position,ordinal,payload FROM outbox WHERE realm=$1 AND principal=$2 AND (position,ordinal)>($3,$4) ORDER BY position,ordinal LIMIT $5", &[&realm,&principal,&position,&ordinal,&i64::from(limit)]).map_err(db)?.into_iter().map(|row|Ok(Event{id:format!("{}:{}:{}",realm,row.get::<i64>(0),row.get::<i32>(1)),payload:decode(&row.get::<Vec<u8>>(2))?})).collect()
    }
    pub fn publications(&mut self,realm:&str,limit:u32)->Result<Vec<Publication>> {
        if limit==0 || limit>MAX_EVENT_PAGE {return Err(format!("publication limit must be 1..={MAX_EVENT_PAGE}"));}
        self.client.query("SELECT position,ordinal,principal,payload FROM outbox WHERE realm=$1 AND NOT delivered ORDER BY position,ordinal LIMIT $2", &[&realm,&i64::from(limit)]).map_err(db)?.into_iter().map(|row|Ok(Publication{principal:row.get(2),event:Event{id:format!("{}:{}:{}",realm,row.get::<i64>(0),row.get::<i32>(1)),payload:decode(&row.get::<Vec<u8>>(3))?}})).collect()
    }
    pub fn acknowledge(&mut self, realm: &str, principal: &str, position: i64, ordinal: i32) -> Result<()> {
        let count=self.client.execute("UPDATE outbox SET delivered=true WHERE realm=$1 AND principal=$2 AND position=$3 AND ordinal=$4", &[&realm,&principal,&position,&ordinal]).map_err(db)?;
        if count!=1 { return Err("event not found for principal".into()); }
        Ok(())
    }
}

pub(crate) fn profile_in(tx:&mut Transaction<'_>,realm:&str,profile:&str)->Result<Option<ControllerProfile>> {
    identity(profile)?;
    tx.query_opt("SELECT p.actor,g.generation,g.active,g.principal FROM controller_profiles p LEFT JOIN control_grants g ON g.realm=p.realm AND g.actor=p.actor WHERE p.realm=$1 AND p.profile=$2",&[&realm,&profile]).map_err(db)?.map(|row|profile_record(profile,row)).transpose()
}

fn profile_record(profile:&str,row:Row)->Result<ControllerProfile> {
    Ok(ControllerProfile {
        profile:profile.into(),
        actor:PlayerId(u32::try_from(row.get::<i64>(0)).map_err(|_|"profile actor is outside PlayerId range")?),
        generation:row.get::<Option<i64>>(1).map(|value|u32::try_from(value).map(AuthorityGeneration).map_err(|_|"profile generation is outside u32 range")).transpose()?,
        active:row.get::<Option<bool>>(2).unwrap_or(false),
        principal:row.get(3),
    })
}

#[derive(Serialize, Deserialize)]
struct Batch { inputs: Vec<NormalizedInput>, through: SimInstant, budget: u32 }
struct Transition { principal:String, request_id:String, state:ReceiptState, order:Option<u32>, reason:Option<String>, result:Option<TurnReport> }

/// Only this owner mutates the session. Failure discards the private working
/// session and blocks reads until checkpoint replay proves a committed state.
pub struct RealmWriter {
    store: Store,
    realm: String,
    epoch: i64,
    position: i64,
    next_order: u32,
    release: LoadedRelease,
    session: Option<GameSession>,
    projections: BTreeMap<PlayerId, Projection>,
}
impl RealmWriter {
    pub fn take_over(mut store: Store, realm: &str) -> Result<Self> {
        let mut tx=store.client.transaction().map_err(db)?;
        let previous_mode:String=tx.query_one("SELECT mode FROM realm_head WHERE realm=$1 FOR UPDATE",&[&realm]).map_err(db)?.get(0);
        let row=tx.query_one("UPDATE realm_head SET epoch=epoch+1,mode='recovering' WHERE realm=$1 RETURNING epoch,position,next_order,release_id,last_commit,horizon", &[&realm]).map_err(db)?;
        let epoch:i64=row.get(0);
        tx.execute("INSERT INTO ownership_history (realm,epoch,frozen_since,horizon) SELECT realm,epoch,last_commit,horizon FROM realm_head WHERE realm=$1", &[&realm]).map_err(db)?;
        tx.commit().map_err(db)?;
        let (release,session,position,next_order)=recover(&mut store,realm)?;
        let mut writer=Self {store,realm:realm.into(),epoch,position,next_order,release,session:Some(session),projections:BTreeMap::new()};
        let mode=if matches!(previous_mode.as_str(),"paused"|"draining") || writer.session.as_ref().ok_or("writer requires recovery")?.is_paused(){"paused"}else{"running"};
        writer.refresh_projections()?;
        writer.set_mode(mode)?;
        Ok(writer)
    }
    pub fn epoch(&self)->i64 {self.epoch}
    pub fn position(&self)->i64 {self.position}
    pub fn now(&self)->Result<SimInstant> { Ok(self.session.as_ref().ok_or("writer requires recovery")?.now()) }
    pub fn digest(&self)->Result<[u8;32]> { Ok(self.session.as_ref().ok_or("writer requires recovery")?.digest()) }
    pub fn observe(&mut self, principal:&str, actor:PlayerId, generation:AuthorityGeneration)->Result<&Observation> {
        let mut tx=self.store.client.transaction().map_err(db)?;
        fence(&mut tx,&self.realm,self.epoch,self.position)?;
        require_grant(&mut tx,&self.realm,principal,actor,generation)?;
        tx.commit().map_err(db)?;
        self.projections.get(&actor).map(|projection|&projection.observation).ok_or_else(||"no committed observation for actor".into())
    }
    pub fn opportunities(&mut self,principal:&str,actor:PlayerId,generation:AuthorityGeneration)->Result<Vec<a2_runtime::Opportunity>> {
        let mut tx=self.store.client.transaction().map_err(db)?;
        fence(&mut tx,&self.realm,self.epoch,self.position)?;
        require_grant(&mut tx,&self.realm,principal,actor,generation)?;
        tx.commit().map_err(db)?;
        Ok(self.session.as_ref().ok_or("writer requires recovery")?.opportunities().into_iter().filter(|opportunity|opportunity.actor==actor).collect())
    }
    pub fn pause(&mut self)->Result<()> {self.change_pause(true)}
    pub fn resume(&mut self)->Result<()> {self.change_pause(false)}
    fn change_pause(&mut self,paused:bool)->Result<()> {
        let result=self.pause_inner(paused);
        if result.is_err(){self.session=None;self.projections.clear();}
        result
    }
    fn pause_inner(&mut self,paused:bool)->Result<()> {
        let now=self.now()?;
        let next_order=self.next_order.checked_add(1).ok_or("input order exhausted")?;
        let batch=Batch{inputs:vec![NormalizedInput{at:now,after:self.session.as_ref().ok_or("writer requires recovery")?.position(),order:self.next_order,input:SessionInput::Pause{paused}}],through:now,budget:MAX_WORK};
        let mut tx=self.store.client.transaction().map_err(db)?;
        fence(&mut tx,&self.realm,self.epoch,self.position)?;
        let session=self.session.as_mut().ok_or("writer requires recovery")?;
        let result=apply_batch(session,&batch)?;
        let mut transitions=Vec::new();
        collect_outcomes(&mut tx,&self.realm,result.outcomes,&mut transitions)?;
        let projections=persist_batch(&mut tx,&self.realm,self.epoch,self.position,&self.release,&batch,session,&transitions,&result.lifecycle_events,next_order,&self.projections)?;
        let mode=if paused || result.more_due {"paused"}else{"running"};
        tx.execute("UPDATE realm_head SET mode=$2 WHERE realm=$1", &[&self.realm,&mode]).map_err(db)?;
        tx.commit().map_err(db)?;
        self.position+=1;self.next_order=next_order;self.projections=projections;
        Ok(())
    }
    pub fn drain(&mut self)->Result<()> {
        self.set_mode("draining")?;
        // Future commands retain their accepted positions across restart. Drain
        // never advances to future deadlines just to empty the ingress queue.
        loop {
            let result=self.commit_batch(self.now()?,true);
            if result.is_err(){self.session=None;self.projections.clear();}
            result?;
            let received:i64=self.store.client.query_one("SELECT count(*) FROM command_requests WHERE realm=$1 AND state='received'", &[&self.realm]).map_err(db)?.get(0);
            if received==0 {break;}
        }
        self.change_pause(true)?;
        self.checkpoint()

    }
    fn set_mode(&mut self,mode:&str)->Result<()> {
        let mut tx=self.store.client.transaction().map_err(db)?;
        fence(&mut tx,&self.realm,self.epoch,self.position)?;
        tx.execute("UPDATE realm_head SET mode=$2 WHERE realm=$1", &[&self.realm,&mode]).map_err(db)?;
        tx.commit().map_err(db)
    }
    pub fn control(&mut self,principal:&str,actor:PlayerId,active:bool)->Result<AuthorityGeneration> {
        self.control_inner(principal,actor,active,None)
    }
    pub fn claim_profile(&mut self,profile:&str,actor:PlayerId)->Result<AuthorityGeneration> {
        self.control_inner(profile,actor,true,Some(profile))
    }
    fn control_inner(&mut self,principal:&str,actor:PlayerId,active:bool,claim:Option<&str>)->Result<AuthorityGeneration> {
        let mut speculative=false;
        let result=(|| {
            identity(principal)?;
            if let Some(profile)=claim {identity(profile)?;}
            let now=self.now()?;
            let mut tx=self.store.client.transaction().map_err(db)?;
            fence(&mut tx,&self.realm,self.epoch,self.position)?;
            let session=self.session.as_ref().ok_or("writer requires recovery")?;
            let player=session.world.players.get(actor.index()).ok_or("unknown actor")?;
            if active&&!player.is_alive() {return Err("cannot control a dead actor".into());}
            if let Some(profile)=claim {
                if tx.query_opt("SELECT 1 FROM controller_profiles WHERE realm=$1 AND (profile=$2 OR actor=$3)",&[&self.realm,&profile,&i64::from(actor.0)]).map_err(db)?.is_some() {
                    return Err("profile or actor already has a lifetime profile claim".into());
                }
                if tx.query_opt("SELECT 1 FROM control_grants WHERE realm=$1 AND actor=$2 AND active",&[&self.realm,&i64::from(actor.0)]).map_err(db)?.is_some() {
                    return Err("actor already has an active controller".into());
                }
            }
            let controlled=count(&mut tx,"SELECT count(*) FROM control_grants WHERE realm=$1 AND active",&self.realm)?;
            if count(&mut tx,"SELECT count(*) FROM outbox WHERE realm=$1 AND NOT delivered",&self.realm)? > MAX_OUTBOX_PENDING-controlled-1 {
                tx.execute("UPDATE realm_head SET mode='paused' WHERE realm=$1", &[&self.realm]).map_err(db)?;
                tx.commit().map_err(db)?;
                self.change_pause(true)?;
                return Err("realm paused: outbox delivery backlog".into());
            }
            let previous=tx.query_opt("SELECT generation,principal FROM control_grants WHERE realm=$1 AND actor=$2", &[&self.realm,&i64::from(actor.0)]).map_err(db)?;
            if !active && previous.as_ref().is_none_or(|row|row.get::<String>(1)!=principal) {return Err("control grant not owned by principal".into());}
            let generation=AuthorityGeneration(u32::try_from(previous.as_ref().map_or(1,|row|row.get::<i64>(0)+1)).map_err(|_|"authority generation exhausted")?);
            let input=if active {SessionInput::TakeControl{actor,generation}} else {SessionInput::RevokeControl{actor,generation}};
            let normalized=NormalizedInput{at:now,after:session.position(),order:self.next_order,input};
            let batch=Batch{inputs:vec![normalized],through:now,budget:MAX_WORK};
            speculative=true;
            let session=self.session.as_mut().ok_or("writer requires recovery")?;
            let result=apply_batch(session,&batch)?;
            result.outcomes.iter().find(|outcome|outcome.order==self.next_order).ok_or("control input did not execute")?.result.as_ref().map_err(Clone::clone)?;
            let mut transitions=Vec::new();
            collect_outcomes(&mut tx,&self.realm,result.outcomes,&mut transitions)?;
            tx.execute("INSERT INTO control_grants (realm,actor,principal,generation,active) VALUES ($1,$2,$3,$4,$5) ON CONFLICT (realm,actor) DO UPDATE SET principal=EXCLUDED.principal,generation=EXCLUDED.generation,active=EXCLUDED.active", &[&self.realm,&i64::from(actor.0),&principal,&i64::from(generation.0),&active]).map_err(db)?;
            if let Some(profile)=claim {
                tx.execute("INSERT INTO controller_profiles (realm,profile,actor) VALUES ($1,$2,$3)",&[&self.realm,&profile,&i64::from(actor.0)]).map_err(db)?;
            }
            let next_order=self.next_order.checked_add(1).ok_or("input order exhausted")?;
            let committed=persist_batch(&mut tx,&self.realm,self.epoch,self.position,&self.release,&batch,session,&transitions,&result.lifecycle_events,next_order,&self.projections).and_then(|projections|tx.commit().map_err(db).map(|()|projections));
            let projections=committed.map_err(|error|format!("control commit uncertain; recovery required: {error}"))?;
            self.position+=1;self.next_order=next_order;self.projections=projections;
            Ok(generation)
        })();
        if speculative&&result.is_err() {self.session=None;self.projections.clear();}
        result
    }
    pub fn advance(&mut self,through:SimInstant)->Result<()> {
        let result=self.commit_batch(through,false);
        if result.is_err(){self.session=None;self.projections.clear();}
        result
    }
    fn commit_batch(&mut self,through:SimInstant,draining:bool)->Result<()> {
        let now=self.now()?;
        if through<now {return Err("simulation horizon cannot rewind".into());}
        let mut tx=self.store.client.transaction().map_err(db)?;
        let head=fence(&mut tx,&self.realm,self.epoch,self.position)?;
        let mode:String=head.get(0);
        if mode!="running" && !(draining&&mode=="draining") {return Err(format!("realm mode is {mode}"));}
        let controlled=count(&mut tx,"SELECT count(*) FROM control_grants WHERE realm=$1 AND active",&self.realm)?;
        let accepted=count(&mut tx,"SELECT count(*) FROM command_requests WHERE realm=$1 AND state='accepted'",&self.realm)?;
        if count(&mut tx,"SELECT count(*) FROM outbox WHERE realm=$1 AND NOT delivered",&self.realm)? > MAX_OUTBOX_PENDING-MAX_BATCH*2-controlled-accepted {
            tx.execute("UPDATE realm_head SET mode='paused' WHERE realm=$1", &[&self.realm]).map_err(db)?;
            tx.commit().map_err(db)?;
            self.change_pause(true)?;
            return Err("realm paused: outbox delivery backlog".into());
        }
        let rows=tx.query("SELECT principal,request_id,payload FROM command_requests WHERE realm=$1 AND state='received' ORDER BY principal,request_id LIMIT $2", &[&self.realm,&MAX_BATCH]).map_err(db)?;
        let mut inputs=Vec::new();let mut transitions=Vec::new();let mut next_order=self.next_order;
        for row in rows {
            let principal:String=row.get(0);let request_id:String=row.get(1);
            let command:Command=a2_release::decode_json(&row.get::<Vec<u8>>(2),"durable command").map_err(|error|error.to_string())?;
            let denied=if grant_matches(&mut tx,&self.realm,&principal,command.actor,command.generation)?{None}else{Some("control grant revoked or belongs to another principal".into())};
            let at=command.not_before.max(through);
            let expired=command.expires.is_some_and(|expires|expires<=at);
            if denied.is_some() || expired {
                transitions.push(Transition{principal,request_id,state:if expired{ReceiptState::Expired}else{ReceiptState::Rejected},order:None,reason:if expired{Some("command deadline elapsed".into())}else{denied},result:None});continue;
            }
            // Expiry is an admission deadline. Once accepted, the runtime owns
            // the reserved position and revalidates authority at execution.
            let input=match command.intent {Intent::Act{opportunity,turn}=>SessionInput::Act{actor:command.actor,generation:command.generation,opportunity,turn},Intent::SetPlan{plan}=>SessionInput::SetPlan{actor:command.actor,generation:command.generation,plan},Intent::Move{scene,to}=>SessionInput::MoveTo{actor:command.actor,generation:command.generation,scene,to}};
            inputs.push(NormalizedInput{at,after:self.session.as_ref().ok_or("writer requires recovery")?.position(),order:next_order,input});
            transitions.push(Transition{principal,request_id,state:ReceiptState::Accepted,order:Some(next_order),reason:None,result:None});
            next_order=next_order.checked_add(1).ok_or("input order exhausted")?;
        }
        let batch=Batch{inputs,through,budget:MAX_WORK};
        let session=self.session.as_mut().ok_or("writer requires recovery")?;
        let result=match apply_batch(session,&batch) {Ok(result)=>result,Err(error)=>{self.session=None;self.projections.clear();return Err(format!("batch staging failed; recovery required: {error}"));}};
        collect_outcomes(&mut tx,&self.realm,result.outcomes,&mut transitions)?;
        let pause=result.more_due;
        let committed=persist_batch(&mut tx,&self.realm,self.epoch,self.position,&self.release,&batch,session,&transitions,&result.lifecycle_events,next_order,&self.projections).and_then(|projections|{
            if pause {tx.execute("UPDATE realm_head SET mode='paused' WHERE realm=$1", &[&self.realm]).map_err(db)?;}
            tx.commit().map_err(db).map(|()|projections)
        });
        let projections=committed.map_err(|error|format!("batch commit uncertain; reconnect and reconcile durable position: {error}"))?;
        self.position+=1;self.next_order=next_order;self.projections=projections;
        if pause {self.change_pause(true)?;return Err("realm paused: simulation work budget exhausted".into());}
        Ok(())
    }
    pub fn publications(&mut self)->Result<Vec<Publication>> {self.store.publications(&self.realm,64)}
    pub fn acknowledge_publication(&mut self,publication:&Publication)->Result<()> {
        let parts:Vec<_>=publication.event.id.rsplitn(3,':').collect();
        if parts.len()!=3 || parts[2]!=self.realm {return Err("publication identity belongs to another realm".into());}
        self.store.acknowledge(&self.realm,&publication.principal,parts[1].parse().map_err(|_|"invalid publication position")?,parts[0].parse().map_err(|_|"invalid publication ordinal")?)
    }
    pub fn checkpoint(&mut self)->Result<()> {
        let mut tx=self.store.client.transaction().map_err(db)?;
        fence(&mut tx,&self.realm,self.epoch,self.position)?;
        let session=self.session.as_ref().ok_or("writer requires recovery")?;
        let checkpoint=write_checkpoint(&mut tx,&self.realm,self.position,self.epoch,&self.release.id().hex(),session)?;
        tx.execute("UPDATE realm_head SET checkpoint=$2 WHERE realm=$1", &[&self.realm,&checkpoint]).map_err(db)?;
        tx.commit().map_err(db)
    }
    fn refresh_projections(&mut self)->Result<()> {
        self.projections.clear();
        let mut tx=self.store.client.transaction().map_err(db)?;
        let projections=project(&mut tx,&self.realm,self.session.as_ref().ok_or("writer requires recovery")?)?;
        tx.commit().map_err(db)?;self.projections=projections;Ok(())
    }

}

fn project(tx:&mut Transaction<'_>,realm:&str,session:&GameSession)->Result<BTreeMap<PlayerId,Projection>> {
    let rows=tx.query("SELECT actor,principal,generation FROM control_grants WHERE realm=$1 AND active ORDER BY actor",&[&realm]).map_err(db)?;
    let mut projections=BTreeMap::new();
    for row in rows {
        let actor=PlayerId(u32::try_from(row.get::<i64>(0)).map_err(|_|"invalid durable actor")?);
        let generation=AuthorityGeneration(u32::try_from(row.get::<i64>(2)).map_err(|_|"invalid durable control generation")?);
        projections.insert(actor,Projection{principal:row.get(1),generation,observation:session.observe(actor)?});
    }
    Ok(projections)
}
fn collect_outcomes(tx:&mut Transaction<'_>,realm:&str,outcomes:Vec<a2_runtime::InputOutcome>,transitions:&mut Vec<Transition>)->Result<()> {
    for outcome in outcomes {
        let owner=transitions.iter().find(|item|item.order==Some(outcome.order)).map(|item|(item.principal.clone(),item.request_id.clone()));
        let owner=match owner {Some(owner)=>Some(owner),None=>tx.query_opt("SELECT principal,request_id FROM command_requests WHERE realm=$1 AND normalized_order=$2 AND state='accepted'", &[&realm,&i64::from(outcome.order)]).map_err(db)?.map(|row|(row.get(0),row.get(1)))};
        if let Some((principal,request_id))=owner {
            let state=match outcome.stage {
                a2_runtime::InputStage::Scheduled=>ReceiptState::Accepted,
                a2_runtime::InputStage::Applied=>ReceiptState::Applied,
                a2_runtime::InputStage::Rejected=>ReceiptState::Rejected,
                a2_runtime::InputStage::Superseded=>ReceiptState::Superseded,
            };
            if state!=ReceiptState::Accepted {
                let (result,reason)=match outcome.result {Ok(report)=>(report,None),Err(error)=>(None,Some(error))};
                transitions.push(Transition{principal,request_id,state,order:Some(outcome.order),reason,result});
            }
        }
    }
    Ok(())
}
fn apply_batch(session:&mut GameSession,batch:&Batch)->Result<a2_runtime::AdvanceResult> {
    for input in &batch.inputs {session.submit_normalized(input.clone())?;}
    session.advance_through(batch.through,batch.budget)
}
fn persist_batch(tx:&mut Transaction<'_>,realm:&str,epoch:i64,position:i64,release:&LoadedRelease,batch:&Batch,session:&GameSession,transitions:&[Transition],lifecycle_events:&[LifecycleEvent],next_order:u32,previous:&BTreeMap<PlayerId,Projection>)->Result<BTreeMap<PlayerId,Projection>> {
    let position=position.checked_add(1).ok_or("realm position exhausted")?;
    let projections=project(tx,realm,session)?;
    let changed:Vec<_>=projections.iter().filter(|(actor,projection)|previous.get(actor)!=Some(*projection)).collect();
    let pending=count(tx,"SELECT count(*) FROM outbox WHERE realm=$1 AND NOT delivered",realm)?;
    let profiles=tx.query("SELECT actor,profile FROM controller_profiles WHERE realm=$1",&[&realm]).map_err(db)?;
    let principals:BTreeMap<_,_>=profiles.into_iter().map(|row|Ok((PlayerId(u32::try_from(row.get::<i64>(0)).map_err(|_|"invalid durable claimed actor")?),row.get::<String>(1)))).collect::<Result<_>>()?;
    let lifecycle_publications:Vec<_>=lifecycle_events.iter().filter_map(|event|principals.get(&event.actor).map(|principal|(principal,event))).collect();
    let lifecycle_count=lifecycle_publications.len();
    let additions=i64::try_from(transitions.len()+lifecycle_count+changed.len()).map_err(|_|"publication count overflow")?;
    if pending.checked_add(additions).ok_or("publication count overflow")?>MAX_OUTBOX_PENDING {return Err("realm publication queue full; drain gateway before resuming".into());}
    let payload=encode(batch)?;let payload_digest=Digest::of(&payload).bytes().to_vec();let execution_digest=session.digest().to_vec();
    tx.execute("INSERT INTO journal_batches (realm,position,epoch,release_id,payload,payload_digest,execution_digest) VALUES ($1,$2,$3,$4,$5,$6,$7)", &[&realm,&position,&epoch,&release.id().hex(),&payload,&payload_digest,&execution_digest]).map_err(db)?;
    for (ordinal,item) in transitions.iter().enumerate() {
        let order=item.order.map(i64::from);
        let count=tx.execute("UPDATE command_requests SET state=$4,normalized_order=COALESCE($5,normalized_order),position=$6,reason=$7,result=$8 WHERE realm=$1 AND principal=$2 AND request_id=$3 AND state IN ('received','accepted')", &[&realm,&item.principal,&item.request_id,&item.state.name(),&order,&position,&item.reason,&item.result.as_ref().map(encode).transpose()?]).map_err(db)?;
        if count!=1 {return Err("receipt transition lost its durable request".into());}
        let receipt=Receipt{request_id:item.request_id.clone(),state:item.state,normalized_order:item.order,position:Some(position.to_string()),reason:item.reason.clone(),result:item.result.clone()};
        tx.execute("INSERT INTO outbox (realm,position,ordinal,principal,payload) VALUES ($1,$2,$3,$4,$5)", &[&realm,&position,&i32::try_from(ordinal).map_err(|_|"outbox ordinal overflow")?,&item.principal,&encode(&PublicationPayload::Receipt(receipt))?]).map_err(db)?;
    }
    for (index,(principal,event)) in lifecycle_publications.into_iter().enumerate() {
        let ordinal=i32::try_from(transitions.len()+index).map_err(|_|"outbox ordinal overflow")?;
        tx.execute("INSERT INTO outbox (realm,position,ordinal,principal,payload) VALUES ($1,$2,$3,$4,$5)",&[&realm,&position,&ordinal,principal,&encode(&PublicationPayload::Lifecycle(event.clone()))?]).map_err(db)?;
    }
    for (index,(actor,projection)) in changed.into_iter().enumerate() {
        let ordinal=i32::try_from(transitions.len()+lifecycle_count+index).map_err(|_|"outbox ordinal overflow")?;
        let payload=PublicationPayload::ProjectionRef{actor:*actor,generation:projection.generation,position:position.to_string(),release:release.id()};
        tx.execute("INSERT INTO outbox (realm,position,ordinal,principal,payload) VALUES ($1,$2,$3,$4,$5)",&[&realm,&position,&ordinal,&projection.principal,&encode(&payload)?]).map_err(db)?;
    }
    let horizon=encode(&session.now())?;
    let count=tx.execute("UPDATE realm_head SET position=$3,next_order=$4,horizon=$5,execution_digest=$6,last_commit=clock_timestamp() WHERE realm=$1 AND epoch=$2 AND position=$7", &[&realm,&epoch,&position,&i64::from(next_order),&horizon,&execution_digest,&(position-1)]).map_err(db)?;
    if count!=1 {return Err("writer fenced or committed position changed".into());}
    Ok(projections)
}
fn recover(store:&mut Store,realm:&str)->Result<(LoadedRelease,GameSession,i64,u32)> {
    let mut tx=store.client.transaction().map_err(db)?;
    let head=tx.query_one("SELECT h.position,h.next_order,h.release_id,h.execution_digest,r.artifact_path,r.manifest_digest,r.engine_identity,c.position,c.snapshot,c.snapshot_digest,c.execution_digest,c.release_id,h.runtime_build_id FROM realm_head h JOIN releases r USING(release_id) JOIN checkpoints c ON c.id=h.checkpoint AND c.realm=h.realm WHERE h.realm=$1 FOR SHARE OF h", &[&realm]).map_err(|error|format!("realm checkpoint/release missing: {}",db(error)))?;
    if head.get::<String>(12)!=store.build_id {return Err(format!("runtime build mismatch: realm requires archived server {}; host is {}",head.get::<String>(12),store.build_id));}
    let release_id:String=head.get(2);let path:String=head.get(4);
    let release=a2_release::load(Path::new(&path),&EngineDescriptor::current()).map_err(|error|format!("missing or incompatible archived release {release_id} at {path}: {error}"))?;
    if release.id().hex()!=release_id || release.manifest_digest().hex()!=head.get::<String>(5) || EngineDescriptor::current().semantics_source_id.hex()!=head.get::<String>(6) || head.get::<String>(11)!=release_id {return Err("archived release identity differs from durable realm".into());}
    let snapshot:Vec<u8>=head.get(8);
    if Digest::of(&snapshot).bytes().as_slice()!=head.get::<Vec<u8>>(9) {return Err("checkpoint byte digest mismatch".into());}
    let mut session=GameSession::restore(release.packs().content(),release.packs().battle(),&snapshot)?;
    session.world.set_telling(release.packs().telling().clone());
    if session.digest().as_slice()!=head.get::<Vec<u8>>(10) {return Err("checkpoint execution digest mismatch".into());}
    let position:i64=head.get(0);let mut replayed:i64=head.get(7);
    while replayed<position {
    let rows=tx.query("SELECT position,release_id,payload,payload_digest,execution_digest FROM journal_batches WHERE realm=$1 AND position>$2 AND position<=$3 ORDER BY position LIMIT 64", &[&realm,&replayed,&position]).map_err(db)?;
    if rows.is_empty(){return Err(format!("missing journal segment after {replayed}"));}
    for row in rows {
        replayed=replayed.checked_add(1).ok_or("journal position exhausted")?;
        if row.get::<i64>(0)!=replayed || row.get::<String>(1)!=release_id {return Err(format!("journal gap or release mismatch at {replayed}"));}
        let bytes:Vec<u8>=row.get(2);
        if Digest::of(&bytes).bytes().as_slice()!=row.get::<Vec<u8>>(3) {return Err(format!("journal payload corruption at {replayed}"));}
        let batch:Batch=decode(&bytes)?;
        apply_batch(&mut session,&batch).map_err(|error|format!("journal replay failed at {replayed}: {error}"))?;
        if session.digest().as_slice()!=row.get::<Vec<u8>>(4) {return Err(format!("replay execution divergence at {replayed}"));}
    }
    }
    if replayed!=position || session.digest().as_slice()!=head.get::<Vec<u8>>(3) {return Err("realm head differs from verified replay".into());}
    let next_order=u32::try_from(head.get::<i64>(1)).map_err(|_|"input order exhausted")?;
    tx.commit().map_err(db)?;
    Ok((release,session,position,next_order))
}
fn register_release(tx:&mut Transaction<'_>,release:&LoadedRelease,path:&Path)->Result<()> {
    let path=std::fs::canonicalize(path).map_err(|error|error.to_string())?.to_str().ok_or("release path is not UTF-8")?.to_string();
    let release_id=release.id().hex();let manifest=release.manifest_digest().hex();let engine=EngineDescriptor::current().semantics_source_id.hex();
    tx.execute("INSERT INTO releases (release_id,manifest_digest,engine_identity,artifact_path) VALUES ($1,$2,$3,$4) ON CONFLICT (release_id) DO NOTHING", &[&release_id,&manifest,&engine,&path]).map_err(db)?;
    let row=tx.query_one("SELECT manifest_digest,engine_identity FROM releases WHERE release_id=$1", &[&release_id]).map_err(db)?;
    if row.get::<String>(0)!=manifest || row.get::<String>(1)!=engine {return Err("immutable release registration conflict".into());}
    Ok(())
}
fn write_checkpoint(tx:&mut Transaction<'_>,realm:&str,position:i64,epoch:i64,release_id:&str,session:&GameSession)->Result<i64> {
    let snapshot=session.checkpoint();let hash=Digest::of(&snapshot).bytes().to_vec();let digest=session.digest().to_vec();
    Ok(tx.query_one("INSERT INTO checkpoints (realm,position,epoch,release_id,snapshot,snapshot_digest,execution_digest) VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING id", &[&realm,&position,&epoch,&release_id,&snapshot,&hash,&digest]).map_err(db)?.get(0))
}
fn fence(tx:&mut Transaction<'_>,realm:&str,epoch:i64,position:i64)->Result<Row> {
    let row=tx.query_one("SELECT mode,epoch,position FROM realm_head WHERE realm=$1 FOR UPDATE", &[&realm]).map_err(db)?;
    if row.get::<i64>(1)!=epoch || row.get::<i64>(2)!=position {return Err("writer fenced or committed position changed".into());}
    Ok(row)
}
fn grant_matches(tx:&mut Transaction<'_>,realm:&str,principal:&str,actor:PlayerId,generation:AuthorityGeneration)->Result<bool> {
    let row=tx.query_opt("SELECT principal,generation,active FROM control_grants WHERE realm=$1 AND actor=$2", &[&realm,&i64::from(actor.0)]).map_err(db)?;
    Ok(row.is_some_and(|row|row.get::<String>(0)==principal && row.get::<i64>(1)==i64::from(generation.0) && row.get::<bool>(2)))
}
fn require_grant(tx:&mut Transaction<'_>,realm:&str,principal:&str,actor:PlayerId,generation:AuthorityGeneration)->Result<()> {
    if !grant_matches(tx,realm,principal,actor,generation)? {return Err("control grant revoked or belongs to another principal".into());}
    Ok(())
}
fn receipt(row:&Row)->Result<Receipt> {Ok(Receipt{request_id:row.get(0),state:ReceiptState::parse(&row.get::<String>(1))?,normalized_order:row.get::<Option<i64>>(2).map(|value|u32::try_from(value).map_err(|_|"durable normalized order is outside u32 range")).transpose()?,position:row.get::<Option<i64>>(3).map(|value|value.to_string()),reason:row.get(4),result:row.get::<Option<Vec<u8>>>(5).map(|bytes|decode(&bytes)).transpose()?})}
fn count(tx:&mut Transaction<'_>,sql:&str,realm:&str)->Result<i64> {Ok(tx.query_one(sql,&[&realm]).map_err(db)?.get(0))}
fn reject_unknown_fields(source:&serde_json::Value,typed:&serde_json::Value)->Result<()> {
    match (source,typed) {
        (serde_json::Value::Object(source),serde_json::Value::Object(typed))=>for (key,value) in source {reject_unknown_fields(value,typed.get(key).ok_or_else(||format!("unknown command field {key}"))?)?;},
        (serde_json::Value::Array(source),serde_json::Value::Array(typed))=>for (source,typed) in source.iter().zip(typed) {reject_unknown_fields(source,typed)?;},
        _=>{},
    }
    Ok(())
}
fn identity(value:&str)->Result<()> { if value.is_empty() || value.len()>128 || !value.bytes().all(|byte|byte.is_ascii_alphanumeric() || matches!(byte,b'-'|b'_'|b'.')) {return Err("identity must be 1..=128 ASCII letters, digits, dot, dash, or underscore".into());} Ok(()) }
fn db(error:pg::Error)->String { error.to_string() }
fn encode<T:Serialize>(value:&T)->Result<Vec<u8>> {postcard::to_allocvec(value).map_err(|error|error.to_string())}
fn decode<T:serde::de::DeserializeOwned>(bytes:&[u8])->Result<T> {let (value,remaining)=postcard::take_from_bytes(bytes).map_err(|error|error.to_string())?;if !remaining.is_empty(){return Err("trailing durable record bytes".into());}Ok(value)}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn terminal_receipts_cannot_be_confused_with_durable_admission() {
        for state in [ReceiptState::Received,ReceiptState::Accepted] {assert!(!state.terminal());}
        for state in [ReceiptState::Applied,ReceiptState::Rejected,ReceiptState::Superseded,ReceiptState::Expired] {assert!(state.terminal());}
    }
}
