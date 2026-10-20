use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use a2_base::ids::{LocationId, PlayerId, RecipeId};
use a2_base::{Permille, SimInstant, SimTime, Station};
use a2_content::runtime::FactName;
use a2_content::{IngredientNeed, Made, Opens, RecipeDef};
use a2_protocol::{Action, Act, Proposal, Turn, Window};
use a2_release::{EngineDescriptor, load};
use a2_runtime::GameSession;
use a2_sim::ledger::Source as LedgerSource;
use a2_sim::{Belief, Source as BeliefSource, World};

pub fn run_cli() -> Result<(), Box<dyn Error>> {
    let mut values = std::env::args().skip(1);
    let mut release_path = None;
    let mut output = None;
    let mut seed = None;
    let mut actor = None;
    while let Some(flag) = values.next() {
        let value = values.next().ok_or_else(|| format!("missing value after {flag}"))?;
        match flag.as_str() {
            "--release" => release_path = Some(PathBuf::from(value)),
            "--output" => output = Some(PathBuf::from(value)),
            "--seed" => seed = Some(value.parse::<u64>()?),
            "--actor" => actor = Some(PlayerId(value.parse::<u32>()?)),
            _ => return Err(format!("unknown option {flag}").into()),
        }
    }
    let release = load(&release_path.ok_or("--release is required")?, &EngineDescriptor::current())?;
    let output = output.ok_or("--output is required")?;
    let seed = seed.ok_or("--seed is required")?;
    let actor = actor.ok_or("--actor is required")?;
    let content = release.packs().content();
    let battle = release.packs().battle();
    if actor.index() >= usize::from(content.population.count) {
        return Err(format!("actor {} is outside the release population", actor.0).into());
    }
    if content.population.count < 4 {
        return Err("SDK domain fixtures need at least four authored people".into());
    }
    fs::create_dir_all(&output)?;
    let session = domain_session(content, battle, seed, actor)?;
    let hidden_kind = content.runtime.fact(FactName::VendorPrice).ok_or("release has no vendor-price fact")?;
    let vendor = content.vendors.iter().find(|vendor| vendor.location == content.population.start)
        .ok_or("start town has no authored vendor")?;
    let stock = vendor.stock.first().ok_or("start town vendor has no authored stock")?;
    let hidden_key = a2_sim::FactKey { kind: hidden_kind, a: u32::from(vendor.location.0), b: u32::from(stock.item.0) };
    let hidden_truth = session.world.truth(&hidden_key).ok_or("start town stock has no vendor-price truth")?;
    let hidden_actor = PlayerId((actor.0 + 3) % u32::from(content.population.count));
    let (paired_a, paired_b) = paired_hidden_sessions(&session, actor, hidden_actor, hidden_key, hidden_truth)?;
    write_checkpoint(content, battle, &output.join("sdk-domains.checkpoint"), &session)?;
    write_checkpoint(content, battle, &output.join("sdk-hidden-a.checkpoint"), &paired_a)?;
    write_checkpoint(content, battle, &output.join("sdk-hidden-b.checkpoint"), &paired_b)?;
    Ok(())
}

fn domain_session(
    content: &a2_content::Content,
    battle: &a2_battle::BattlePack,
    seed: u64,
    actor: PlayerId,
) -> Result<GameSession, Box<dyn Error>> {
    let hub = content.population.start;
    if !content.locations[hub.index()].safe || content.town(hub).is_none() {
        return Err("population start must be an authored safe town for SDK domain fixtures".into());
    }
    let mut world = World::new(content, battle, seed);
    world.setup_external(actor, u16::try_from(actor.0)?)?;
    let hp_max = world.players[actor.index()].body.hp_max;
    if hp_max < 2 { return Err("fixture actor needs at least two health to stage recovery".into()); }
    world.players[actor.index()].body.hp = hp_max - 1;
    world.players[actor.index()].map.stand_in(hub);
    let known_edge = content.edges.iter()
        .filter(|edge| edge.opens == Opens::Always && !edge.hidden && edge.from == hub)
        .min_by_key(|edge| (edge.minutes, edge.id))
        .ok_or("start town has no authored open route")?;
    let destination = known_edge.to;
    world.players[actor.index()].map.draw(known_edge.id, true);
    world.players[actor.index()].map.stand_in(destination);
    world.players[actor.index()].map.stand_in(hub);
    let affordable = content.vendors.iter()
        .filter(|vendor| vendor.location == hub)
        .flat_map(|vendor| vendor.stock.iter().map(move |stock| (vendor.id, stock)))
        .filter(|(_, stock)| u32::from(stock.price) <= world.players[actor.index()].wallet)
        .min_by_key(|(_, stock)| stock.price)
        .ok_or("start town has no affordable authored vendor stock")?;
    let price_kind = content.runtime.fact(FactName::VendorPrice).ok_or("release has no vendor-price fact")?;
    let stock_kind = affordable.1.item;
    let price_key = a2_sim::FactKey { kind: price_kind, a: u32::from(hub.0), b: u32::from(stock_kind.0) };
    let price = world.truth(&price_key).ok_or("affordable stock has no vendor-price truth")?;
    insert_belief(&mut world, actor, price_key, price, BeliefSource::Observed, Permille::ONE);
    world.players[actor.index()].making.recipes.clear();
    let recipe = stage_recipe(&mut world, actor, hub, Station::Kitchen)?;
    let party_sender = PlayerId((actor.0 + 1) % u32::from(content.population.count));
    let raid_sender = PlayerId((actor.0 + 2) % u32::from(content.population.count));
    for sender in [party_sender, raid_sender] {
        let person = &mut world.players[sender.index()];
        person.body.location = hub;
        person.map.stand_in(hub);
    }
    let party = world.apply(party_sender, Turn {
        acts: vec![Act::Propose { to: actor, proposal: Proposal::PartyInvite, via: None }],
        action: Action::Wait { minutes: 180 },
    });
    check_report("party invitation", &party)?;
    let boss = content.bosses.iter()
        .find(|boss| content.runtime.floor_of(boss.location) == content.runtime.floor_of(hub))
        .ok_or("start town's floor has no authored boss for a raid signup")?;
    let raid = world.apply(actor, Turn {
        acts: vec![Act::AnnounceRaid {
            boss: boss.id,
            at: hub,
            window: Window { start: SimTime(300), end: SimTime(360) },
        }],
        action: Action::Wait { minutes: 30 },
    });
    check_report("raid announcement", &raid)?;
    let signup = world.apply(raid_sender, Turn {
        acts: vec![Act::Propose { to: actor, proposal: Proposal::RaidSignup { boss: boss.id }, via: None }],
        action: Action::Wait { minutes: 180 },
    });
    check_report("raid signup invitation", &signup)?;
    let hidden_actor = PlayerId((actor.0 + 3) % u32::from(content.population.count));
    let hidden_wait = world.apply(hidden_actor, Turn { acts: Vec::new(), action: Action::Wait { minutes: 180 } });
    check_report("paired hidden actor wait", &hidden_wait)?;
    world.validate_invariants()?;
    let mut session = GameSession::new(world);
    loop {
        if !session.advance_through(SimInstant::ZERO, 1024)?.more_due { break; }
    }
    session.world.validate_invariants()?;
    let observation = session.observe(actor)?;
    if observation.battle.is_some()
        || observation.me.hp >= observation.me.hp_max
        || observation.here.vendors.is_empty()
        || observation.here.players.iter().all(|person| person.player == actor)
        || observation.inbox.iter().filter(|message| matches!(message.content, a2_protocol::MessageContent::Proposal(_))).count() < 2
        || !observation.me.making.recipes.contains(&recipe)
        || observation.here.life.stations.iter().all(|station| station.station != content.recipes[recipe.index()].station)
        || !observation.map.ways.iter().any(|way| way.from == hub && way.to == destination && way.open)
        || !observation.map.places.contains(&destination)
        || !session.opportunities().iter().any(|opportunity| opportunity.actor == actor)
    {
        return Err("start-town checkpoint does not expose every SDK domain helper input".into());
    }
    Ok(session)
}

fn stage_recipe(world: &mut World, actor: PlayerId, hub: LocationId, station: Station) -> Result<RecipeId, Box<dyn Error>> {
    let candidates: Vec<RecipeDef> = world.content.recipes.iter()
        .filter(|recipe| recipe.station == station && recipe.batch_days == 0 && !recipe.needs_cask && recipe.keys.is_empty())
        .filter(|recipe| recipe.minutes <= 120)
        .filter(|recipe| !matches!(recipe.makes, Made::Tempering { .. }))
        .filter(|recipe| world.content.public_station(hub, recipe.station).is_some())
        .filter(|recipe| recipe.ingredients.iter().all(|(ingredient, _)| ingredient_kind(&world.content, *ingredient).is_some()))
        .cloned()
        .collect();
    for recipe in candidates {
        let mut candidate = world.clone();
        if stage_recipe_inputs(&mut candidate, actor, &recipe).is_ok() {
            *world = candidate;
            world.learn_recipe(actor, recipe.id);
            let player = &mut world.players[actor.index()];
            player.slots = [Some(recipe.craft), None, None];
            player.proficiency.insert(recipe.craft, Permille::ONE);
            return Ok(recipe.id);
        }
    }
    Err("start town has no authored recipe with resources that fit an ordinary actor".into())
}

fn stage_recipe_inputs(world: &mut World, actor: PlayerId, recipe: &RecipeDef) -> Result<(), Box<dyn Error>> {
    for &(stock, amount) in &recipe.fuel {
        if amount > 0 { world.add_stock(actor, stock, amount, Some(LedgerSource::Birth)).map_err(|failure| format!("recipe fuel: {failure:?}"))?; }
    }
    for &(part, amount) in &recipe.parts {
        if amount > 0 {
            let amount = u8::try_from(amount).map_err(|_| "recipe part amount exceeds fixture bounds")?;
            world.add_parts(actor, part, amount, Some(LedgerSource::Birth)).map_err(|failure| format!("recipe part: {failure:?}"))?;
        }
    }
    for &(need, amount) in &recipe.ingredients {
        let kind = ingredient_kind(&world.content, need).ok_or("recipe has no authored ingredient for its food group")?;
        world.add_graded(actor, kind, 1, amount, Some(LedgerSource::Birth)).map_err(|failure| format!("recipe ingredient: {failure:?}"))?;
    }
    Ok(())
}

fn ingredient_kind(content: &a2_content::Content, need: IngredientNeed) -> Option<a2_base::ids::ItemKindId> {
    match need {
        IngredientNeed::Item(kind) => Some(kind),
        IngredientNeed::AnyOf(group) => content.ingredients.iter().find(|ingredient| ingredient.group == group).map(|ingredient| ingredient.item),
    }
}

fn paired_hidden_sessions(
    original: &GameSession,
    actor: PlayerId,
    hidden_actor: PlayerId,
    key: a2_sim::FactKey,
    truth: i32,
) -> Result<(GameSession, GameSession), Box<dyn Error>> {
    let speaker = PlayerId((hidden_actor.0 + 1) % u32::try_from(original.world.players.len())?);
    let mut left = original.clone();
    let mut right = original.clone();
    insert_belief(&mut left.world, hidden_actor, key, truth, BeliefSource::Told(speaker), Permille::new(600));
    insert_belief(&mut right.world, hidden_actor, key, truth.saturating_add(1), BeliefSource::Told(speaker), Permille::new(600));
    if left.observe(actor)? != right.observe(actor)? {
        return Err("paired hidden belief changed the actor's Rust observation".into());
    }
    left.world.validate_invariants()?;
    right.world.validate_invariants()?;
    Ok((left, right))
}

fn insert_belief(world: &mut World, actor: PlayerId, key: a2_sim::FactKey, value: i32, source: BeliefSource, confidence: Permille) {
    let learned = world.time;
    let beliefs = &mut world.players[actor.index()].beliefs;
    let belief = Belief {
        learned_event: None,
        origin: None,
        evidence: Default::default(),
        key,
        value,
        confidence,
        source,
        hops: 1,
        learned,
        contested: false,
    };
    match beliefs.binary_search_by_key(&key, |held| held.key) {
        Ok(index) => beliefs[index] = belief,
        Err(index) => beliefs.insert(index, belief),
    }
}

fn check_report(name: &str, report: &a2_protocol::TurnReport) -> Result<(), Box<dyn Error>> {
    if report.action_failure.is_some() || !report.act_failures.is_empty() {
        return Err(format!("fixture could not stage {name}: {report:?}").into());
    }
    Ok(())
}

fn write_checkpoint(
    content: &a2_content::Content,
    battle: &a2_battle::BattlePack,
    path: &PathBuf,
    session: &GameSession,
) -> Result<(), Box<dyn Error>> {
    session.world.validate_invariants()?;
    let bytes = session.checkpoint();
    let restored = GameSession::restore(content, battle, &bytes)?;
    if restored.checkpoint() != bytes {
        return Err("SDK domain checkpoint changed during restore".into());
    }
    let mut file = OpenOptions::new().create_new(true).write(true).open(path)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    Ok(())
}
