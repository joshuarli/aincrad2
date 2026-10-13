//! An expedition's sheet, as the page shows it.
use super::*;
use a2_base::Permille;
use a2_base::ids::{BossId,CommitmentId,ExpeditionId,PartyId,RaidId};
use a2_protocol::{Proposal,Window};
use a2_sim::expedition::{Band,Detail,Ending,Expedition,LogEntry,Logged,Mark,Tally};
use a2_sim::state::{BreakReason,CPhase,Commitment,Duty,OStatus,Obligation,Raid};

/// What a fragment says with every tag taken away.
fn plain(html:&str)->String {
    let (mut out,mut inside)=(String::new(),false);
    for letter in html.chars() {match letter {'<'=>inside=true,'>'=>inside=false,_ if !inside=>out.push(letter),_=>{}}}
    out.replace("&#39;","'").replace("&amp;","&").replace("&quot;","\"")
}
/// What a sheet tells happened on the outing, a row each: what it says with its links taken away.
fn happened(sheet:&str)->Vec<String> {rows_of(sheet,"happened")}
/// The rows of one section of a sheet, as plain text.
fn rows_of(sheet:&str,key:&str)->Vec<String> {
    let Some(section)=super::section_of(sheet,key) else {return Vec::new();};
    section.split("<div class=\"row\">").skip(1).map(|row|plain(row.split("</div>").next().unwrap())).collect()
}
fn stamp(saved:&mut SavedRun,event:EventId,expedition:ExpeditionId,place:LocationId) {let recorded=&mut saved.world.chronicle[event.index()];recorded.expedition=Some(expedition);recorded.location=place;}

/// The fixture with a raid in it that was called, mustered three of the five who signed,
/// marched on the first floor's boss with a plan half right, brought it down and came
/// home; one of them walked off the day after.
pub(super) fn raided()->SavedRun {
    let mut saved=fixture();
    let (boss,id,town)=(BossId(0),ExpeditionId(0),saved.content.population.start);
    let room=saved.content.bosses[0].location;
    let people=vec![PlayerId(0),PlayerId(1),PlayerId(2)];
    let duty=|who:u32,status:OStatus|Obligation {who:PlayerId(who),duty:Duty::BePresent,status};
    saved.world.standing.commitments.push(Commitment {receipt:None,id:CommitmentId(0),created:SimTime(1500),created_by:PlayerId(0),recipient:PlayerId(0),proposal:Proposal::RaidSignup {boss},window:Window {start:SimTime(4320),end:SimTime(4380)},location:Some(town),
        obligations:vec![duty(0,OStatus::Met),duty(1,OStatus::Met),duty(2,OStatus::Met),duty(3,OStatus::Broken(BreakReason::NoShow)),duty(4,OStatus::Withdrawn)],phase:CPhase::Closed,via:None});
    let announced=event(&mut saved,"raid-announced",vec![PlayerId(0)],1500);saved.world.chronicle[announced.index()].commitment=Some(CommitmentId(0));
    let formed=event(&mut saved,"raid-formed",people.clone(),4380);saved.world.chronicle[formed.index()].commitment=Some(CommitmentId(0));
    // The plan: right about the first phase, wrong about the second.
    let phases:Vec<i32>=saved.content.bosses[0].phases.iter().map(|phase|i32::from(phase.pattern.0)).collect();
    saved.world.raids.push(Raid {id:RaidId(0),leader:PlayerId(0),members:people.clone(),active:false,muster:None,loot_cursor:0,boss});
    // Each of them holds that plan, as the surest of what the company holds.
    let kind=saved.content.runtime.fact(a2_content::runtime::FactName::BossPattern).expect("the pack has boss patterns");
    for &person in &people {for (phase,confidence) in [(1u32,900),(2,600)] {
        let key=a2_sim::state::FactKey {kind,a:u32::from(boss.0),b:phase};
        let belief=a2_sim::state::Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:phases[0],confidence:Permille::new(confidence),source:a2_sim::state::Source::Observed,hops:0,learned:SimTime::ZERO,contested:false};
        let held=&mut saved.world.players[person.index()].beliefs;let at=held.partition_point(|held|held.key<key);held.insert(at,belief);
    }}
    let arrived=event(&mut saved,"travel-arrived",people.clone(),4500);
    let outcome=won_boss_fight(&mut saved);
    let attempt=saved.world.fights[0].events[0];
    let fell=event(&mut saved,"boss-cleared",people.clone(),4600);saved.world.chronicle[fell.index()].value=0;
    let home=event(&mut saved,"travel-arrived",people.clone(),4700);
    let parted=event(&mut saved,"party-left",vec![PlayerId(1)],5000);
    for (event,place) in [(arrived,room),(attempt,room),(fell,room),(home,town)] {stamp(&mut saved,event,id,place);}
    saved.world.chronicle[attempt.index()].time=SimTime(4600);
    saved.world.chronicle.sort_by_key(|event|(event.time,event.id));
    let fight=&mut saved.world.fights[0];
    fight.time=SimTime(4600);fight.location=room;fight.expedition=Some(id);fight.raid=Some(RaidId(0));fight.events=vec![attempt,fell];
    fight.rewards=people.iter().map(|player|a2_sim::bridge::FightReward {player:*player,xp:600,col:233,loot:Vec::new()}).collect();
    saved.world.fight_count=1;
    // The boss's fall is what makes the company's go-in a clearing rather than a repelling.
    saved.world.bosses[0].fallen=Some((SimTime(4600),PlayerId(0)));
    let harm=u32::try_from(outcome.carryover[..3].iter().map(|carry|i64::from(carry.vitality_start-carry.vitality.max(0))).sum::<i64>().max(0)).unwrap();
    let line=|time:u32,what:Logged|LogEntry {time:SimTime(time),what};
    let log=vec![line(4500,Logged::Event {mark:Mark::Reached,event:arrived}),line(4600,Logged::Event {mark:Mark::BossAttempt,event:attempt}),
        line(4600,Logged::Fight {fight:FightId(0),place:room,monster:saved.world.fights[0].monster,count:1,boss:Some(boss),result:FightResult::Won,harm,remedies:2,xp:1800,col:699}),
        line(4600,Logged::Event {mark:Mark::BossFell,event:fell}),line(4700,Logged::Event {mark:Mark::Came,event:home})];
    let depth=saved.world.depth_of(room);saved.world.expeditions.push(Expedition {nerve:Vec::new(),id,started:SimTime(4400),ended:Some(SimTime(4700)),origin:town,deepest:room,depth,leader:PlayerId(0),purpose:None,company:Band::Raid {raid:RaidId(0),boss},members:people,lost:Vec::new(),
        ending:Ending::BossFell(boss),tally:Tally {won:1,kept:1,harm,remedies:2,xp:1800,col:699,reached:1,..Tally::default()},significance:200,detail:Some(Box::new(Detail {nerve:Vec::new(),path:vec![(SimTime(4500),room),(SimTime(4700),town)],log,unlogged:0}))});
    saved.world.expedition_count=1;saved.world.told=vec![id];saved.world.outings.ended=1;
    let _=parted;
    saved
}

#[test]
fn an_outing_that_lost_one_of_its_own_is_not_labelled_as_having_come_home() {
    let mut saved=raided();
    saved.world.expeditions[0].ending=Ending::Home;
    assert!(context(&saved).expedition_label(ExpeditionId(0)).ends_with("came home"),"an outing that lost nobody and ended at home came home");
    saved.world.expeditions[0].lost=vec![PlayerId(1)];
    let label=context(&saved).expedition_label(ExpeditionId(0));
    assert!(label.starts_with("Raid on ")&&!label.contains("came home"),"{label}");
}

#[test]
fn an_outing_with_no_sheet_names_its_leader_as_a_mention() {
    // A leader who has died is drawn as dead only where they are a mention.
    let mut saved=raided();
    saved.world.expeditions[0].ending=Ending::Home;
    saved.world.expeditions[0].company=Band::Alone;
    let ctx=context(&saved);
    let linked=ctx.expedition_label_linked(ExpeditionId(0));
    assert!(linked.contains(&format!("data-ref=\"{}\"",Ref::Player(PlayerId(0)).key())),"{linked}");
    assert_eq!(unlinked(&linked),escape(&ctx.expedition_label(ExpeditionId(0))));
}

#[test]
fn a_raids_sheet_says_how_it_went_in_who_answered_what_it_took_and_what_weighed_most_of_what_happened() {
    let saved=raided();let ctx=context(&saved);
    let sheet=sheet(&ctx,Ref::Expedition(ExpeditionId(0)));let said=plain(&sheet);
    let name=|player:u32|history::player_name(&saved.world,&saved.content,PlayerId(player)).to_owned();
    let boss=proper_name(&saved.content.bosses[0].name);
    // The head: what it was, who, how it ended.
    assert!(sheet.starts_with(&format!(" data-eyebrow=\"Raid · day 3\" data-title=\"Raid on {}\" data-kind=\"expedition\"",escape(&boss))),"{}",&sheet[..200]);
    assert!(sheet.contains("data-size=\"wide\" data-result=\"won\""));
    // The lede: the one tag, and when it was called and how much of the boss it knew (a plan half right).
    assert!(sheet.contains("<span class=\"tag good\">Boss fell</span>"),"{sheet}");
    assert!(said.contains("called it, on day 1. It went in having worked out 2 phases of the boss and been right about 1."),"{said}");
    assert!(sheet.contains("18:00 · called"),"the first stop is the call, at the hour it gathered: {sheet}");
    // The company it belonged to is a link in the lede, worded as the march it was, and the company opens the march back.
    assert!(sheet.contains("<a class=\"ref\" data-ref=\"r0\" data-kind=\"group\">The first march</a>, which took it."),"{sheet}");
    // What it came to, in two figures.
    for fact in ["Out for5 hours","Takings1,800 XP · 699 col"] {assert!(said.contains(fact),"{fact}: {said}");}
    for cut in ["Set out","Came back","Fights","Found","The route","The log, line by line"] {assert!(!said.contains(cut),"{cut} is cut: {said}");}
    // Who answered: the caller first, each with what they did.
    let people=rows_of(&sheet,"people");
    assert_eq!(people,vec![format!("{} called it · struck the last blow",name(0)),name(1),name(2)]);
    // What happened: stops, the call and then no more than four things, and the kept fight opens from its stop.
    let stops=super::section_of(&sheet,"happened").unwrap();
    let told=stops.matches("<p>").count();
    assert!((2..=5).contains(&told),"{stops}");
    assert!(stops.contains("data-ref=\"e0\" data-kind=\"battle\">The battle</a>"),"{stops}");
    // The fight's sheet names the outing it was fought on.
    let library=ctx.library();
    assert!(sheet_in(&library,"e0").contains("<dt>Expedition</dt><dd><a class=\"ref\" data-ref=\"x0\" data-kind=\"expedition\" data-result=\"won\">"),"the fight's facts name the outing it was fought on");
    // The page lists it among the raids, in the stretch it set out in.
    let listed=crate::report::expedition::section(&ctx,|_|true,"expeditions");
    assert!(listed.starts_with("<section id=\"expeditions\" class=\"works expeditions\">")&&crate::report::expedition::any(&ctx,|_|true));
    assert!(listed.contains("<h3>Fights with a boss</h3>")&&listed.contains("<li data-note=\"raid\"><span class=\"day\">Day 3</span>")&&listed.contains("data-ref=\"x0\""));
    assert!(plain(&listed).contains(&format!("on the raid against {boss}"))&&plain(&listed).contains(&name(0)),"{}",plain(&listed));
    assert!(listed.contains("<strong>The boss fell to a raid of 3.</strong>"),"a listed outing says why it is listed: {listed}");
    assert_eq!(crate::report::expedition::section(&ctx,|time|time<SimTime(4000),"expeditions"),"","an outing is listed in the stretch it set out in and no other");
    // A life that was on it names the company it mustered for beneath its columns, and the company opens each march.
    let life=sheet_in(&library,"p0");
    assert!(life.contains("data-ref=\"r0\""),"the raid's company is opened from the life of someone who was on it");
    // The company opens each time it set out.
    assert!(sheet_in(&library,"r0").contains("<h2>The marches</h2><div class=\"row\"><span><a class=\"ref\" data-ref=\"x0\" data-kind=\"expedition\">"),"the company opens its march");
}

/// A march whose name already says it came home does not say so again beside the name, in its company's list of marches.
#[test]
fn a_march_that_came_home_is_not_told_so_twice_in_its_companys_list() {
    let mut saved=raided();
    saved.world.expeditions[0].ending=Ending::Home;
    let ctx=context(&saved);
    let company=sheet(&ctx,Ref::Raid(RaidId(0)));
    let marches=plain(company.split("data-marches").nth(1).expect("the company lists its marches"));
    assert_eq!(marches.matches("came home").count(),1,"{marches}");
}

#[test]
fn an_outing_whose_log_was_not_kept_is_told_from_the_chronicle_and_says_so() {
    let mut saved=fixture();
    let (id,town)=(ExpeditionId(4),saved.content.population.start);
    let field=saved.content.locations.iter().find(|place|!place.safe).unwrap().id;
    let out=event(&mut saved,"travel-arrived",vec![PlayerId(2)],200);let back=event(&mut saved,"travel-arrived",vec![PlayerId(2)],400);
    let other=event(&mut saved,"travel-arrived",vec![PlayerId(3)],300);
    stamp(&mut saved,out,id,field);stamp(&mut saved,back,id,town);stamp(&mut saved,other,ExpeditionId(3),field);
    saved.world.expeditions.push(Expedition {nerve:Vec::new(),id,started:SimTime(180),ended:Some(SimTime(400)),origin:town,deepest:field,depth:0,leader:PlayerId(2),purpose:None,company:Band::Party(PartyId(0)),members:vec![PlayerId(2),PlayerId(5)],lost:Vec::new(),
        ending:Ending::Fled,tally:Tally {won:3,fled:1,harm:120,chests:1,finds:3,..Tally::default()},significance:2,detail:None});
    saved.world.expedition_count=5;saved.world.outings.ended=5;
    let ctx=context(&saved);
    let sheet=sheet(&ctx,Ref::Expedition(id));let said=plain(&sheet);
    assert!(sheet.contains("data-eyebrow=\"Party expedition · day 0\"")&&sheet.contains("data-result=\"retreated\""));
    // A party is told by where it set out and how it ended; with nothing taken there is no figure of takings.
    assert!(said.contains("Set out from")&&said.contains("and got as far as"),"{said}");
    assert!(said.contains("Out for")&&said.contains("Takingsnone"),"{said}");
    let listed=crate::report::expedition::section(&ctx,|_|true,"expeditions");
    assert!(listed.contains("data-ref=\"x4\"")&&listed.contains("<h3>What was found</h3>"),"an outing that found several hidden things is listed even outside the labyrinth");
    assert!(listed.contains("<strong>The most found: 3 hidden things.</strong>"),"{listed}");
    assert!(plain(&listed).contains("The history keeps 1 of them in this stretch."),"the count describes retained outings, rather than all five that ended");
    assert!(crate::report::expedition::any(&ctx,|_|true),"every listed outing has a chapter link in the guide");
    assert!(!crate::report::expedition::any(&ctx,|time|time<SimTime(180)),"the guide only covers the outings in its stretch");
    // The same outing with fewer finds is an ordinary one: nothing stands out, so there is no list.
    let mut ordinary=saved.clone();
    ordinary.world.expeditions[0].tally.finds=2;
    let quiet=context(&ordinary);
    assert_eq!(crate::report::expedition::section(&quiet,|_|true,"expeditions"),"");
    assert!(!crate::report::expedition::any(&quiet,|_|true));
    // Only what names this outing is told: one of the two who went arrived, and is named.
    let rows=happened(&sheet);
    let name=history::player_name(&saved.world,&saved.content,PlayerId(2));
    assert_eq!(rows,vec![format!("{name} reached {}.21:20",proper_name(&saved.content.locations[field.index()].name)),format!("{name} came in to {}.Day\u{a0}1 · 00:40",proper_name(&saved.content.locations[town.index()].name))]);
    // An outing the run no longer holds is not linked from anywhere.
    assert_eq!(ctx.outing_chips(&ctx.offered_outings(&[other],&mut std::collections::BTreeSet::new())),"");
}

#[test]
fn every_told_outing_of_a_real_run_has_a_sheet_whose_rows_agree_with_its_record() {
    let (pack,text)=battle();let content=crate::test_support::content();
    let world=corpus(1).clone();
    let meta=RunMeta {format:RUN_FORMAT,seed:1,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),battle_fingerprint:a2_sim::world::hex(&world.battle_fp),code:crate::storage::code_identity().unwrap(),players:u32::try_from(world.players.len()).unwrap(),day_cap:8,end_reason:"running".into(),final_hash:a2_sim::world::hex(&world.hash()),elapsed_micros:0,profile:None,floors:Vec::new()};
    let (story,story_program,recognised)=story_runtime(content,&world);
    let saved=SavedRun {release:crate::test_support::binding(),decisions:Vec::new(),root:"unused".into(),meta,content:content.clone(),battle:pack.clone(),text:text.clone(),codex:a2_content::codex::CodexPack {world_fingerprint:story.world_fingerprint,lore:Default::default()},story,story_program,recognised,world:world.into(),inputs:vec![],floors:vec![]};
    let ctx=context(&saved);
    let told:Vec<&Expedition>=saved.world.told.iter().filter(|id|ctx.expedition_budget().granted.contains(id)).map(|id|saved.world.expedition(*id).unwrap()).collect();
    assert!(told.len()>=5,"eight days of two hundred people leave outings worth telling: {}",told.len());
    let mut fights=0usize;
    for expedition in &told {
        let sheet=sheet(&ctx,Ref::Expedition(expedition.id));
        let rows=happened(&sheet);
        assert!(rows.len()<=5,"expedition {}: what happened is the five that weighed most",expedition.id.0);
        // Those who went are the rows of who went, each a link to their sheet.
        let people=rows_of(&sheet,"people");
        assert!(people.len()<=expedition.members.len(),"expedition {}",expedition.id.0);
        // Every fight the sheet opens was fought on this outing; one the run kept, the tab gave a sheet and
        // the five rows have room for is opened from them, since fights weigh most.
        let opened:Vec<u32>=sheet.split("data-ref=\"e").skip(1).map(|rest|rest.split('"').next().unwrap().parse().unwrap()).collect();
        for fight in &opened {assert!(expedition.fights().any(|logged|logged.0==*fight),"fight {fight} was fought on expedition {}",expedition.id.0);}
        let logged:Vec<_>=expedition.fights().collect();
        for fight in &logged {
            fights+=1;
            if logged.len()<=4&&saved.world.fights.iter().any(|kept|kept.id==*fight)&&ctx.fight_budget().granted.contains(fight) {
                assert!(opened.contains(&fight.0),"fight {} opens from expedition {}",fight.0,expedition.id.0);
            }
        }
    }
    // Retention is selective; the controlled raid fixture above verifies a kept fight opens.
    assert!(fights>0,"the real sample must exercise fight log consistency");
    let library=ctx.library();
    // Only a told outing was given a sheet above, so only its fights have entries to read.
    for fight in saved.world.fights.iter().filter(|fight|ctx.fight_budget().granted.contains(&fight.id)&&fight.expedition.is_some_and(|id|told.iter().any(|expedition|expedition.id==id))) {
        assert!(sheet_in(&library,&format!("e{}",fight.id.0)).contains(&format!("data-ref=\"x{}\"",fight.expedition.unwrap().0)),"fight {} names its outing",fight.id.0);
    }
}

#[test]
fn the_codex_states_each_kind_of_trap_with_its_numbers_and_its_wound_is_one_the_fight_rules_have() {
    let saved=fixture();let ctx=context(&saved);
    let kinds=a2_content::TrapKind::ALL;
    assert_eq!(saved.content.trap_kinds.len(),kinds.len());
    // A pit and a dart leave a wound, which the bridge has found by name in a person's body.
    assert_eq!(saved.world.links.trap_wounds.iter().map(|wound|wound.is_some()).collect::<Vec<_>>(),[true,true,false,false,false,false,false,false]);
    let entry=|kind|plain(&sheet(&ctx,Ref::Term(crate::report::codex::Term::Trap(kind))));
    let dart=entry(a2_content::TrapKind::Dart);
    for said in ["Dart trap","+ 300 walking or 700 searching, less the trap's difficulty, per thousand","Certain if anyone present believes it is set",
        "350+, for 72 hours","noticed while walking, it is walked round","-9% of maximum health","puncture in the left arm, open until dressed","Town Watch Beat (difficulty 350)"] {
        assert!(dart.contains(said),"{said}: {dart}");
    }
    let pit=entry(a2_content::TrapKind::Pit);
    assert!(pit.contains("never; once noticed it is walked round")&&pit.contains("+12% fatigue"),"{pit}");
    let alarm=entry(a2_content::TrapKind::Alarm);
    assert!(alarm.contains("1 more group of the place's creatures attacks"),"{alarm}");
    let gas=entry(a2_content::TrapKind::Gas);
    assert!(gas.contains("Gas-sick for 6 hours"),"{gas}");
}

/// Someone who left the raid where it began, as it set out, never went: the sheet counts those who set out, who they are, and who came back.
#[test]
fn those_who_left_a_raid_where_it_began_are_not_counted_among_those_who_went_or_came_back() {
    let mut saved=raided();
    let town=saved.content.population.start;
    let left=event(&mut saved,"raid-left",vec![PlayerId(2)],4400);
    stamp(&mut saved,left,ExpeditionId(0),town);
    saved.world.chronicle.sort_by_key(|event|(event.time,event.id));
    // The outing keeps a nerve row for everyone it set out with, the one who stayed behind too.
    let members=saved.world.expeditions[0].members.clone();
    saved.world.expeditions[0].nerve=members.iter().map(|player|a2_sim::expedition::MemberNerve {player:*player,entered:4,after:4,strain:0,eased:0}).collect();
    let ctx=context(&saved);
    let sheet=sheet(&ctx,Ref::Expedition(ExpeditionId(0)));
    // Those who answered are those who set out, and the one who stayed behind is neither answered nor in the nerve rows.
    assert_eq!(rows_of(&sheet,"people").len(),2,"{sheet}");
    let people=super::section_of(&sheet,"people").expect("a gauge of nerve beside each who went");
    assert_eq!(people.matches("class=\"meter nerve\"").count(),4,"two gauges, going in and at the end, for each who went: {people}");
    let stayed=format!("data-ref=\"{}\"",Ref::Player(PlayerId(2)).key());
    assert!(!people.contains(&stayed),"the one who stayed has no row: {sheet}");
}

/// The page's list puts a space between a sentence and the chip that opens its sheet.
#[test]
fn a_listed_outing_is_a_sentence_then_a_space_then_its_chip() {
    let saved=raided();let ctx=context(&saved);
    let listed=crate::report::expedition::section(&ctx,|_|true,"expeditions");
    let row=listed.split("<li data-note=\"raid\">").nth(1).expect("the raid is listed");
    let before=row.split("<a class=\"chip").next().unwrap();
    assert!(before.trim_end_matches("</span>").ends_with(' '),"{before}");
}

/// Two outings that meet the same creature fight it together, and each outing's log holds the
/// fight; the record keeps only the first. The fight's sheet names every outing it was fought
/// on, or one fighter's lone outing would be told as if it held the whole side.
#[test]
fn a_fight_two_outings_fought_together_names_both() {
    let mut saved=fixture();
    let (town,field)=(saved.content.population.start,saved.content.locations.iter().find(|place|!place.safe).unwrap().id);
    let mut fight=kept_fight(&saved,vec![]);fight.expedition=Some(ExpeditionId(0));fight.result=FightResult::Won;
    for (id,leader) in [(0,PlayerId(0)),(1,PlayerId(1))] {
        saved.world.expeditions.push(Expedition {nerve:Vec::new(),id:ExpeditionId(id),started:SimTime(50),ended:Some(SimTime(400)),origin:town,deepest:field,depth:0,leader,purpose:None,company:Band::Alone,members:vec![leader],lost:Vec::new(),
            ending:Ending::Home,tally:Tally {won:1,..Tally::default()},significance:1,detail:None});
    }
    // An outing that had ended before the fight was not one it was fought on.
    saved.world.expeditions.push(Expedition {nerve:Vec::new(),id:ExpeditionId(2),started:SimTime(10),ended:Some(SimTime(40)),origin:town,deepest:field,depth:0,leader:PlayerId(1),purpose:None,company:Band::Alone,members:vec![PlayerId(1)],lost:Vec::new(),
        ending:Ending::Home,tally:Tally::default(),significance:1,detail:None});
    saved.world.expedition_count=3;saved.world.outings.ended=3;
    saved.world.fights.push(fight);
    let summary=fight_sheet(&saved);
    let summary=plain(&summary);
    let name=|id:u32|history::player_name(&saved.world,&saved.content,PlayerId(id)).to_owned();
    assert!(summary.contains(&format!("Expedition{} alone · came home · {} alone · came home",name(0),name(1))),"{summary}");
}

/// A party's lede says where it set out and how far it got, the level of its deepest place told as the
/// outing's depth is told everywhere else.
#[test]
fn a_parties_lede_names_the_level_of_the_deepest_place_it_got_to() {
    let mut saved=raided();
    saved.world.expeditions[0].company=Band::Party(PartyId(0));
    let expedition=&saved.world.expeditions[0];
    assert_eq!(saved.content.locations[expedition.deepest.index()].kind,a2_content::LocationKind::Boss);
    let depth=expedition.depth;
    let sheet=sheet(&context(&saved),Ref::Expedition(expedition.id));
    assert!(plain(&sheet).contains(&format!(", on level {depth},")),"{}",plain(&sheet));
}

#[test]
fn two_who_died_in_the_same_minute_each_have_a_line_naming_them() {
    let mut saved=raided();
    let (id,room)=(ExpeditionId(0),saved.content.bosses[0].location);
    let fell:Vec<EventId>=[PlayerId(1),PlayerId(2)].into_iter().map(|player|{
        let death=event(&mut saved,"death",vec![player],4650);
        stamp(&mut saved,death,id,room);death
    }).collect();
    let expedition=&mut saved.world.expeditions[0];
    expedition.lost=vec![PlayerId(1),PlayerId(2)];
    let log=&mut expedition.detail.as_mut().unwrap().log;
    let at=log.len()-1;
    for death in fell.into_iter().rev() {log.insert(at,LogEntry {time:SimTime(4650),what:Logged::Event {mark:Mark::Death,event:death}});}
    let ctx=context(&saved);
    // A raid is told in stops, each a few paragraphs, and each death is a paragraph of its own.
    let sheet=sheet(&ctx,Ref::Expedition(id));
    let rows:Vec<String>=super::section_of(&sheet,"happened").expect("the raid is told in stops").split("<p>").skip(1).map(|told|plain(told.split("</p>").next().unwrap())).collect();
    let dead:Vec<_>=rows.iter().filter(|said|said.contains(" died in ")).map(String::as_str).collect();
    // The fixture's deaths fall after the outing ended, so the aftermath may list them too: what matters is that each is a line of its own naming the person, never one count under one name.
    assert!(!rows.iter().any(|said|said.contains("same minute")),"{rows:?}");
    for player in [1,2] {
        let name=history::player_name(&saved.world,&saved.content,PlayerId(player));
        assert!(dead.iter().any(|said|said.contains(&format!("{name} died in "))),"{name}: {dead:?}");
    }
}
