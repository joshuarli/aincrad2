use std::error::Error;
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use a2_base::ids::PlayerId;
use a2_base::{SimInstant, SimTime};
use a2_protocol::SessionOpportunity;
use a2_release::{Digest, EngineDescriptor, load};
use a2_runtime::AuthorityGeneration;
use a2_server::{RealmWriter, Store};
use serde::{Deserialize, Serialize};

const PREPARED_MARGIN_MILLIS: u64 = 15_000;

pub type FixtureResult<T> = Result<T, Box<dyn Error>>;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileControl {
    pub profile: String,
    pub actor: PlayerId,
    pub generation: AuthorityGeneration,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prepared {
    pub realm: String,
    pub seed: u64,
    pub release_id: String,
    pub alice: ProfileControl,
    pub bob: ProfileControl,
    pub alice_opportunity: SessionOpportunity,
    pub bob_opportunity: SessionOpportunity,
    pub initial_position: i64,
    pub initial_now: SimInstant,
    pub initial_digest_hex: String,
}

pub struct PrepareLiveArgs {
    pub server_binary: PathBuf,
    pub database_url: String,
    pub release: PathBuf,
    pub realm: String,
    pub seed: u64,
    pub alice_profile: String,
    pub alice_actor: PlayerId,
    pub bob_profile: String,
    pub bob_actor: PlayerId,
    pub prepared_state: PathBuf,
}

impl PrepareLiveArgs {
    pub fn parse(values: impl Iterator<Item = String>) -> FixtureResult<Self> {
        let mut values = values;
        let mut server_binary = None;
        let mut database_url = None;
        let mut release = None;
        let mut realm = None;
        let mut seed = None;
        let mut alice_profile = None;
        let mut alice_actor = None;
        let mut bob_profile = None;
        let mut bob_actor = None;
        let mut prepared_state = None;
        while let Some(flag) = values.next() {
            let value = values.next().ok_or_else(|| format!("missing value after {flag}"))?;
            match flag.as_str() {
                "--server-binary" => server_binary = Some(PathBuf::from(value)),
                "--database-url" => database_url = Some(value),
                "--release" => release = Some(PathBuf::from(value)),
                "--realm" => realm = Some(value),
                "--seed" => seed = Some(value.parse::<u64>()?),
                "--alice-profile" => alice_profile = Some(value),
                "--alice-actor" => alice_actor = Some(PlayerId(value.parse::<u32>()?)),
                "--bob-profile" => bob_profile = Some(value),
                "--bob-actor" => bob_actor = Some(PlayerId(value.parse::<u32>()?)),
                "--prepared-state" => prepared_state = Some(PathBuf::from(value)),
                _ => return Err(format!("unknown option {flag}").into()),
            }
        }
        Ok(Self {
            server_binary: server_binary.ok_or("--server-binary is required")?,
            database_url: database_url.ok_or("--database-url is required")?,
            release: release.ok_or("--release is required")?,
            realm: realm.ok_or("--realm is required")?,
            seed: seed.ok_or("--seed is required")?,
            alice_profile: alice_profile.ok_or("--alice-profile is required")?,
            alice_actor: alice_actor.ok_or("--alice-actor is required")?,
            bob_profile: bob_profile.ok_or("--bob-profile is required")?,
            bob_actor: bob_actor.ok_or("--bob-actor is required")?,
            prepared_state: prepared_state.ok_or("--prepared-state is required")?,
        })
    }
}

pub struct VerifyLiveArgs {
    pub server_binary: PathBuf,
    pub database_url: String,
    pub prepared_state: PathBuf,
    pub fault_record: PathBuf,
}

impl VerifyLiveArgs {
    pub fn parse(values: impl Iterator<Item = String>) -> FixtureResult<Self> {
        let mut values = values;
        let mut server_binary = None;
        let mut database_url = None;
        let mut prepared_state = None;
        let mut fault_record = None;
        while let Some(flag) = values.next() {
            let value = values.next().ok_or_else(|| format!("missing value after {flag}"))?;
            match flag.as_str() {
                "--server-binary" => server_binary = Some(PathBuf::from(value)),
                "--database-url" => database_url = Some(value),
                "--prepared-state" => prepared_state = Some(PathBuf::from(value)),
                "--fault-record" => fault_record = Some(PathBuf::from(value)),
                _ => return Err(format!("unknown option {flag}").into()),
            }
        }
        Ok(Self {
            server_binary: server_binary.ok_or("--server-binary is required")?,
            database_url: database_url.ok_or("--database-url is required")?,
            prepared_state: prepared_state.ok_or("--prepared-state is required")?,
            fault_record: fault_record.ok_or("--fault-record is required")?,
        })
    }
}

pub fn prepare_live(arguments: PrepareLiveArgs) -> FixtureResult<Prepared> {
    validate_identity(&arguments.realm)?;
    validate_identity(&arguments.alice_profile)?;
    validate_identity(&arguments.bob_profile)?;
    if arguments.alice_actor == arguments.bob_actor || arguments.alice_profile == arguments.bob_profile {
        return Err(invalid("Alice and Bob must have distinct profile and actor identities").into());
    }

    let release = load(&arguments.release, &EngineDescriptor::current())?;
    let release_id = release.id().hex();
    let mut store = Store::connect_nominated_build(&arguments.database_url, &arguments.server_binary)?;
    store.migrate()?;
    store.initialize(&arguments.realm, &arguments.release, arguments.seed)?;
    let mut writer = RealmWriter::take_over(store, &arguments.realm)?;
    writer.advance(SimInstant::ZERO)?;
    let alice_generation = writer.claim_profile(&arguments.alice_profile, arguments.alice_actor)?;
    let alice = ProfileControl {
        profile: arguments.alice_profile,
        actor: arguments.alice_actor,
        generation: alice_generation,
    };
    let bob_generation = writer.claim_profile(&arguments.bob_profile, arguments.bob_actor)?;
    let bob = ProfileControl {
        profile: arguments.bob_profile,
        actor: arguments.bob_actor,
        generation: bob_generation,
    };

    assert_safe_profile(&mut writer, &alice, &release)?;
    assert_safe_profile(&mut writer, &bob, &release)?;
    let alice_opportunity = current_noncombat_opportunity(&mut writer, &alice)?;
    let bob_opportunity = current_noncombat_opportunity(&mut writer, &bob)?;
    if alice_opportunity.cutoff != bob_opportunity.cutoff {
        return Err(invalid("the fixture actors must expose the same ordinary decision cutoff").into());
    }
    let target = subtract_millis(alice_opportunity.cutoff, PREPARED_MARGIN_MILLIS)?;
    if target <= writer.now()? {
        return Err(invalid("the shared opportunity does not leave enough time for the paced decision window").into());
    }
    writer.advance(target)?;
    let initial_now = writer.now()?;
    if initial_now != target {
        return Err(invalid("realm preparation did not reach the requested simulation horizon").into());
    }
    assert_safe_profile(&mut writer, &alice, &release)?;
    assert_safe_profile(&mut writer, &bob, &release)?;
    let current_opportunity = current_noncombat_opportunity(&mut writer, &alice)?;
    let current_bob_opportunity = current_noncombat_opportunity(&mut writer, &bob)?;
    if current_opportunity.id != alice_opportunity.id
        || current_opportunity.cutoff != alice_opportunity.cutoff
        || current_opportunity.generation != alice.generation
        || remaining_millis(current_opportunity.cutoff, initial_now)? < PREPARED_MARGIN_MILLIS
        || current_bob_opportunity.id != bob_opportunity.id
        || current_bob_opportunity.cutoff != alice_opportunity.cutoff
        || current_bob_opportunity.generation != bob.generation
        || remaining_millis(current_bob_opportunity.cutoff, initial_now)? < PREPARED_MARGIN_MILLIS
    {
        return Err(invalid("Alice and Bob do not share the prepared live decision window").into());
    }

    let prepared = Prepared {
        realm: arguments.realm,
        seed: arguments.seed,
        release_id,
        alice,
        bob,
        alice_opportunity: current_opportunity,
        bob_opportunity: current_bob_opportunity,
        initial_position: writer.position(),
        initial_now,
        initial_digest_hex: Digest::from(writer.digest()?).hex(),
    };
    write_prepared(&arguments.prepared_state, &prepared)?;
    drop(writer);
    Ok(prepared)
}

pub fn run_cli() -> FixtureResult<()> {
    let arguments = PrepareLiveArgs::parse(env::args().skip(1))?;
    let prepared = prepare_live(arguments)?;
    println!("{}", serde_json::to_string(&serde_json::json!({
        "realm": prepared.realm,
        "release_id": prepared.release_id,
        "alice_profile": prepared.alice.profile,
        "alice_actor": prepared.alice.actor,
        "bob_profile": prepared.bob.profile,
        "bob_actor": prepared.bob.actor,
        "cutoff": prepared.alice_opportunity.cutoff,
    }))?);
    Ok(())
}

fn current_noncombat_opportunity(writer: &mut RealmWriter, control: &ProfileControl) -> FixtureResult<SessionOpportunity> {
    writer.observe(&control.profile, control.actor, control.generation)?;
    writer.opportunities(&control.profile, control.actor, control.generation)?
        .into_iter()
        .find(|opportunity| opportunity.actor == control.actor
            && opportunity.generation == control.generation
            && opportunity.encounter.is_none())
        .ok_or_else(|| invalid("profile has no current non-combat opportunity").into())
}

fn assert_safe_profile(writer: &mut RealmWriter, control: &ProfileControl, release: &a2_release::LoadedRelease) -> FixtureResult<()> {
    let observation = writer.observe(&control.profile, control.actor, control.generation)?;
    let location = release.packs().content().locations.get(observation.me.location.index())
        .ok_or_else(|| invalid("profile observation references a missing location"))?;
    if !location.safe || observation.battle.is_some() {
        return Err(invalid("fixture profile must be in a safe location without an active battle").into());
    }
    Ok(())
}

fn write_prepared(path: &PathBuf, prepared: &Prepared) -> FixtureResult<()> {
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let bytes = serde_json::to_vec(prepared)?;
    let mut file = OpenOptions::new().create_new(true).write(true).open(path)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    Ok(())
}

fn validate_identity(value: &str) -> FixtureResult<()> {
    a2_server::bridge::validate_identity(value).map_err(|error| invalid(error.message).into())
}

fn remaining_millis(later: SimInstant, earlier: SimInstant) -> FixtureResult<u64> {
    let later = u64::from(later.minute.0) * 60_000 + u64::from(later.subminute_millis);
    let earlier = u64::from(earlier.minute.0) * 60_000 + u64::from(earlier.subminute_millis);
    later.checked_sub(earlier).ok_or_else(|| invalid("Alice opportunity cutoff precedes the prepared horizon").into())
}

fn subtract_millis(instant: SimInstant, millis: u64) -> FixtureResult<SimInstant> {
    let total = u64::from(instant.minute.0) * 60_000 + u64::from(instant.subminute_millis);
    let remaining = total.checked_sub(millis).ok_or_else(|| invalid("opportunity cutoff is earlier than the preparation margin"))?;
    let minute = u32::try_from(remaining / 60_000).map_err(|_| invalid("simulation minute overflow"))?;
    let subminute = u16::try_from(remaining % 60_000).map_err(|_| invalid("simulation fraction overflow"))?;
    Ok(SimInstant::new(SimTime(minute), subminute)?)
}

fn invalid(message: impl Into<String>) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, message.into())
}
