use super::*;
use crate::state::{Belief, FactKey, Opening, Source};
use a2_release::{EngineDescriptor, LoadedPacks};

/// Everybody in the world, and the company its guild can send: twice what a lord above the tenth floor asks for.
const SURVIVORS: u16 = 48;
const RAID_SIZE: u32 = 24;
/// A band registers as a guild at this size, and takes on the rest as one.
const FOUNDERS: u32 = 5;
/// The same guild with a few to spare.
const WITH_RESERVES: u32 = 36;
const LEADER: PlayerId = PlayerId(0);

#[test]
#[ignore = "requires A2_RELEASE_FIXTURE built with --players 48 --floors 100"]
fn synthetic_late_societies() {
    let root = std::env::var_os("A2_RELEASE_FIXTURE").expect("set A2_RELEASE_FIXTURE");
    let release = a2_release::load(std::path::Path::new(&root), &EngineDescriptor::current()).unwrap();
    let content = release.packs().content();
    assert_eq!(content.population.count, SURVIVORS);
    assert_eq!(content.floors.len(), 100);
    for number in [45, 68, 95] {
        eprintln!("synthetic floor {number}");
        let (mut world, boss) = synthetic_guild(release.packs(), number, u64::from(number), RAID_SIZE);
        world.validate_invariants().unwrap();
        let mut restored = World::restore(&world.content, &world.battle, &world.snapshot()).unwrap();
        assert_eq!(restored.hash(), world.hash());
        muster_and_fight(&mut restored, boss);
        restored.validate_invariants().unwrap();
        voluntary_raid(world.clone(), boss, "town");
        for member in (0..RAID_SIZE).map(PlayerId) {
            map_floor(&mut world, content, member, boss);
            if member == LEADER {
                let led = voluntary_raid(world.clone(), boss, "leader mapped");
                if number == 95 { assert_guild_muster(&led, boss); }
            }
        }
        let mapped = voluntary_raid(world, boss, "guild mapped");
        if number == 68 { assert_guild_muster(&mapped, boss); }
    }
    for seed in 1..=8 {
        eprintln!("synthetic floor 68 seed {seed}");
        let (mut world, boss) = synthetic_guild(release.packs(), 68, seed, RAID_SIZE);
        for member in (0..RAID_SIZE).map(PlayerId) {
            map_floor(&mut world, content, member, boss);
        }
        voluntary_raid(world, boss, "guild mapped");
    }
}

fn assert_guild_muster(world: &World, boss: BossId) {
    assert!(world.standing.commitments.iter().any(|call| {
        call.proposal == Proposal::RaidSignup { boss } && call.created_by.0 < RAID_SIZE
            && call.obligations.iter().filter(|duty| duty.who.0 < RAID_SIZE
                && duty.status == crate::state::OStatus::Met).count()
                >= usize::from(world.content.bosses[boss.index()].raid_min_size)
    }));
    assert!(world.raids.iter().any(|raid| raid.boss == boss));
}

#[test]
#[ignore = "requires A2_RELEASE_FIXTURE built with --players 48 --floors 100"]
fn synthetic_late_reserves() {
    let root = std::env::var_os("A2_RELEASE_FIXTURE").expect("set A2_RELEASE_FIXTURE");
    let release = a2_release::load(std::path::Path::new(&root), &EngineDescriptor::current()).unwrap();
    let content = release.packs().content();
    for size in [RAID_SIZE, WITH_RESERVES, u32::from(SURVIVORS)] {
        let (mut world, boss) = synthetic_guild(release.packs(), 68, 68, size);
        eprintln!("reserves {size}");
        map_floor(&mut world, content, LEADER, boss);
        if size == WITH_RESERVES { week(world.clone(), boss, "leader mapped"); }
        for member in (1..size).map(PlayerId) {
            map_floor(&mut world, content, member, boss);
        }
        let completed = week(world.clone(), boss, "guild mapped");
        if size != WITH_RESERVES { continue; }
        assert_guild_victory(&completed, boss, size);
        let mut disrupted = world.clone();
        let absent = PlayerId(4);
        let rest = disrupted.apply(absent, Turn { acts: vec![], action: Action::Rest { hours: 6 } });
        assert_eq!(rest.action_failure, None);
        assert_eq!(disrupted.players[absent.index()].activity.as_ref().unwrap().ends, SimTime(360));
        week(disrupted, boss, "guild mapped with one resting");
        prior_meetings(&mut world, size);
        week(world, boss, "after meetings");
    }
}

fn assert_guild_victory(world: &World, boss: BossId, size: u32) {
    use crate::instrumentation::Stage::*;
    for stage in [BossMuster, BossRoom, BossAttempt, BossWin] {
        assert!(world.tallies.boss(boss, stage).passed > 0, "{}", stage.name());
    }
    let fight = world.fights.iter().find(|fight| fight.boss == Some(boss)
        && fight.result == crate::bridge::FightResult::Won).expect("voluntary boss victory");
    let target = &world.content.bosses[boss.index()];
    assert_eq!(fight.location, target.location);
    let raid = fight.raid.expect("raid victory");
    assert_eq!(world.raids[raid.index()].boss, boss);
    assert!(world.expeditions_of_raid(raid).any(|trip| Some(trip.id) == fight.expedition
        && trip.origin != target.location && trip.started < fight.started));
    assert!(fight.players.iter().filter(|id| id.0 < size).count() >= usize::from(target.raid_min_size));
    assert!(world.bosses[boss.index()].fallen.is_some());
    assert_eq!(fight.resolve(&world.battle, a2_battle::Recorder::Off).state_digest, fight.digest);
}

fn prior_meetings(world: &mut World, size: u32) {
    let at = world.players[LEADER.index()].body.location;
    for a in 0..size {
        for b in a+1..size {
            let (from, to) = (PlayerId(a), PlayerId(b));
            let window = Window { start: SimTime::ZERO, end: SimTime(1) };
            world.propose(from, to, Proposal::Meet { at, window }, None).unwrap();
            let message = *world.players[to.index()].standing.inbox.last().unwrap();
            world.reply(to, message, true).unwrap();
            assert!(world.players[from.index()].party.is_some());
            assert_eq!(world.players[from.index()].party, world.players[to.index()].party);
            world.leave_party(to);
            for (member, peer) in [(from, to), (to, from)] {
                let relation = world.players[member.index()].relations.iter().find(|r| r.to == peer).unwrap();
                assert!(relation.trust.get() > 0);
            }
        }
    }
    world.unschedule(|event| matches!(event, EventKind::Wake { .. }));
    for player in (0..u32::from(SURVIVORS)).map(PlayerId) {
        let generation = world.players[player.index()].wake_gen;
        world.schedule(SimTime::ZERO, EventKind::Wake { player, generation });
    }
}

fn week(world: World, boss: BossId, start: &str) -> World {
    let mut world = voluntary_raid(world, boss, start);
    let spent = world.players.iter().map(|player| player.larder.tally.spent_food).collect::<Vec<_>>();
    let end = SimTime(7 * 24 * 60);
    if world.run_until_floor_falls(end) {
        for fight in world.fights.iter().filter(|fight| fight.boss == Some(boss)) {
            for &id in &fight.players {
                let extra = world.players[id.index()].larder.tally.spent_food - spent[id.index()];
                eprintln!("{id:?} fought at {:?}, spent {extra} on food from day two to clear", fight.started);
            }
        }
        world.run_until(end);
    }
    assert_eq!(world.time, end);
    world.validate_invariants().unwrap();
    report(&world, boss, "day seven");
    for raid in world.raids.iter().filter(|raid| raid.boss == boss) {
        for trip in world.expeditions_of_raid(raid.id) {
            eprintln!("raid {:?} left {:?} with {:?}, ended {:?} {:?}",
                raid.id, trip.started, trip.members, trip.ended, trip.ending);
        }
    }
    world
}

fn map_floor(world: &mut World, content: &Content, member: PlayerId, boss: BossId) {
    let room = content.bosses[boss.index()].location;
    let floor = content.runtime.floor_of(room);
    for edge in content.edges.iter().filter(|edge| !content.is_retired(edge.id)
        && content.runtime.floor_of(edge.from) == floor && content.runtime.floor_of(edge.to) == floor) {
        world.chart_way(member, edge);
    }
    assert!(world.players[member.index()].map.shows(room));
}

fn voluntary_raid(mut world: World, boss: BossId, start: &str) -> World {
    world.validate_invariants().unwrap();
    for player in (0..u32::from(SURVIVORS)).map(PlayerId) {
        let target = crate::agent::believed_standing_boss(&world.observe(player), &world.content);
        assert_eq!(target.map(|(id, _)| id), Some(boss));
    }
    let end = SimTime(2 * 24 * 60);
    world.run_until(end);
    assert_eq!(world.time, end);
    world.validate_invariants().unwrap();
    report(&world, boss, start);
    world
}

fn report(world: &World, boss: BossId, start: &str) {
    use crate::instrumentation::Stage::*;
    eprintln!("{start}, guild {:?}", world.groups[0].members);
    for entry in &world.groups[0].ledger {
        if let Some(reason) = entry.reason {
            eprintln!("{:?} left at {:?} for {reason:?}", entry.who, entry.at);
        }
    }
    for stage in [BossDesired, BossCallCandidate, BossCalled, BossSignupCandidate, BossSignup,
        CommitmentCandidate, CommitmentAccepted, BossArrival, BossMuster, MusterBriefing,
        BossRoom, BossAttempt, BossWin] {
        let counts = world.tallies.boss(boss, stage);
        eprintln!("{} {}/{} {:?}", stage.name(), counts.passed, counts.attempts, counts.reasons);
    }
    let mut calls = 0;
    let mut signatures = 0;
    for call in world.standing.commitments.iter().filter(|c| c.proposal == Proposal::RaidSignup { boss }) {
        calls += 1;
        eprintln!("caller {:?} at {:?}, meeting {:?}, {:?}", call.created_by,
            call.created, call.window.start, call.phase);
        for duty in call.obligations.iter().filter(|duty| duty.who != call.created_by) {
            signatures += 1;
            eprintln!("signer {:?} {:?}", duty.who, duty.status);
        }
    }
    assert_eq!(world.tallies.boss(boss, BossCalled).passed, calls);
    assert_eq!(world.tallies.boss(boss, CommitmentAccepted).passed, signatures);
    let mut attempts = 0;
    for fight in world.fights.iter().filter(|fight| fight.boss == Some(boss)) {
        attempts += 1;
        let warned = fight.setup.opening.as_ref().map(|opening| &opening.warned);
        eprintln!("fighters {:?} {:?} warned {warned:?}", fight.players, fight.result);
    }
    assert_eq!(world.tallies.boss(boss, BossAttempt).passed, attempts);
}

fn synthetic_guild(packs: &LoadedPacks, number: u8, seed: u64, size: u32) -> (World, BossId) {
    let content = packs.content();
    let rung = ladder::rung(number).unwrap();
    let floor = content.floors.iter().find(|f| f.number == number).unwrap();
    let boss = &content.bosses[floor.boss.unwrap().index()];
    assert_eq!(boss.raid_min_level, u16::from(rung.lord_level));
    let mut world = World::new_shared(content.clone(), packs.battle().clone(), seed);
    let opening = Some(Opening { at: SimTime::ZERO, by: None });
    for (state, built) in world.floors.iter_mut().zip(&content.floors) {
        if built.number > number { continue; }
        state.opened = opening;
        state.reached = opening;
    }
    let order = content.runtime.boss_order();
    let prior = &order[..order.iter().position(|&id| id == boss.id).unwrap()];
    for &id in prior {
        let state = &mut world.bosses[id.index()];
        state.fallen = Some((SimTime::ZERO, LEADER));
        state.hp = 0;
        state.life = a2_battle::LifeState::Dead;
    }

    let (vendor, food) = floor.vendors.iter().find_map(|id| {
        let shop = &content.vendors[id.index()];
        shop.stock.iter().find(|s| content.items[s.item.index()].name == "Flour")
            .map(|stock| (shop, stock.item))
    }).unwrap();
    assert_eq!(content.runtime.floor_of(vendor.location), number);
    let gear = [ItemKind::Weapon, ItemKind::Armor].map(|kind| {
        floor.items.iter().copied().find(|id| {
            let item = &content.items[id.index()];
            item.kind == kind && item.buy_price > 0 && !content.is_retired(*id)
        }).unwrap()
    });
    let supplied = world.ledger.items[food.index()].entered();
    let savings = rung.prices.unwrap().kill_pay.least;
    for raw in 0..u32::from(SURVIVORS) {
        let id = PlayerId(raw);
        let player = &mut world.players[id.index()];
        player.body.location = vendor.location;
        player.body.level = if raw < size { rung.lord_level } else { rung.new_levels.least };
        player.body.hp_max = content.tuning.hp_at_level(player.body.level)
            * u32::from(content.cast_combat_multiplier(id).get());
        player.body.hp = player.body.hp_max;
        player.wallet += savings;
        world.money_initial += u64::from(savings);
        world.ledger.money_source(crate::ledger::MoneySource::Birth, u64::from(savings));
        world.chart_here(id);
        for &fallen in prior {
            world.learn_fallen(id, fallen);
        }
        for kind in gear {
            let item = world.create_item(kind, id, crate::ledger::Source::Birth);
            world.apply_act(id, Act::Equip { item }).unwrap();
        }
        let before = world.players[id.index()].wallet;
        world.apply_act(id, Act::Buy { vendor: vendor.id, item: food, qty: 2 }).unwrap();
        assert!(world.players[id.index()].wallet < before);
        if (1..size).contains(&raw) {
            world.ensure_relationship(LEADER, id);
            world.ensure_relationship(id, LEADER);
            crate::guilds::tests::accept(&mut world, LEADER, id);
            if raw + 1 == FOUNDERS {
                world.charter(GroupId(0));
                let roomy = content.guilds.levels.iter().position(|level| u32::from(level.members) >= size).expect("a guild may grow to this size");
                world.groups[0].guild.level = u8::try_from(roomy).unwrap();
                world.groups[0].guild.rule = Some(GuildRule::Founder);
                if size > FOUNDERS { world.set_guild_policy(LEADER, 0, true, false).unwrap(); }
            }
        }
    }
    assert_eq!(world.ledger.items[food.index()].entered() - supplied, 2 * u64::from(SURVIVORS));
    assert_eq!(world.groups[0].members, (0..size).map(PlayerId).collect::<Vec<_>>());
    if size > FOUNDERS { world.set_guild_policy(LEADER, 0, false, false).unwrap(); }
    world.give_purse(LEADER, rung.bed_price).unwrap();
    let key = FactKey { kind: content.runtime.fact(FactName::BossPattern).unwrap(), a: u32::from(boss.id.0), b: 1 };
    world.learn(LEADER, Belief {
        key, value: i32::from(boss.phases[0].pattern.0), confidence: Permille::ONE,
        source: Source::Observed, learned: SimTime::ZERO, hops: 0, contested: false,
        learned_event: None, evidence: Default::default(),
    });
    (world, boss.id)
}

fn muster_and_fight(world: &mut World, boss: BossId) {
    let town = world.players[0].body.location;
    let members = (0..RAID_SIZE).map(PlayerId).collect::<Vec<_>>();
    let end = SimTime(1);
    world.announce_raid(LEADER, boss, town, Window { start: SimTime(1), end }).unwrap();
    for &id in &members[1..] {
        world.propose(id, LEADER, Proposal::RaidSignup { boss }, None).unwrap();
        let message = *world.players[0].standing.inbox.last().unwrap();
        world.reply(LEADER, message, true).unwrap();
    }
    world.unschedule(|event| matches!(event, EventKind::Wake { .. }));
    while world.raids.is_empty() && world.advance_bounded(end, 1) != 0 {}
    assert_eq!(world.raids.len(), 1);
    assert_eq!(world.raids[0].members, members);
    assert!(!world.boss_preparation(boss, &members).is_empty());
    let room = world.content.bosses[boss.index()].location;
    for &id in &members {
        world.players[id.index()].body.location = room;
        world.chart_here(id);
    }
    world.attempt_boss(LEADER, EpisodeId(world.next_episode));
    let fight = &world.fights[0];
    assert_eq!(fight.players, members);
    assert_eq!(fight.boss, Some(boss));
    assert_eq!(fight.raid, Some(RaidId(0)));
    assert_eq!(fight.result, crate::bridge::FightResult::Won);
    assert!(world.bosses[boss.index()].fallen.is_some());
    assert_eq!(fight.resolve(&world.battle, a2_battle::Recorder::Off).state_digest, fight.digest);
    eprintln!("raid {:?}, {} survivors", fight.result, world.players.iter().filter(|p| p.is_alive()).count());
    let survivor = PlayerId(RAID_SIZE);
    let total = |world: &World| {
        let body = &world.players[survivor.index()].body;
        world.content.tuning.total_xp(body.level, body.xp)
    };
    let before = total(world);
    let gain = world.gain_xp(survivor, world.content.bosses[boss.index()].xp);
    assert_eq!(total(world), before + u64::from(gain));
}
