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
/// The lines of a sheet's log: what kind each is, and what it says with its links taken away.
fn log_lines(sheet:&str)->Vec<(String,String)> {
    let log=sheet.split("data-expedition-log>").nth(1).expect("the sheet has a log").split("</ol>").next().unwrap();
    log.split("<li data-line=\"").skip(1).map(|line|{let (kind,rest)=line.split_once('"').unwrap();(kind.to_owned(),plain(rest.split_once('>').unwrap().1.split("</li>").next().unwrap()))}).collect()
}
/// The fights a sheet's summary counts: won, run from, lost, unresolved.
fn summary_fights(sheet:&str)->[u32;4] {
    let Some(counts)=sheet.split("data-fights=\"").nth(1) else {return [0;4];};
    let counts:Vec<u32>=counts.split('"').next().unwrap().split(' ').map(|count|count.parse().unwrap()).collect();
    [counts[0],counts[1],counts[2],counts[3]]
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
    let lines=log_lines(&sheet(&ctx,Ref::Expedition(id)));
    let dead:Vec<_>=lines.iter().filter(|(_,said)|said.contains(" died in ")).map(|(_,said)|said.as_str()).collect();
    assert_eq!(dead.len(),2,"{lines:?}");
    for player in [1,2] {
        let name=history::player_name(&saved.world,&saved.content,PlayerId(player));
        assert!(dead.iter().any(|said|said.contains(&format!("{name} died in "))),"{name}: {dead:?}");
    }
}

#[test]
fn a_raids_sheet_tells_it_from_the_call_to_what_came_after_and_its_fight_opens_and_links_back() {
    let saved=raided();let ctx=context(&saved);
    let sheet=sheet(&ctx,Ref::Expedition(ExpeditionId(0)));let said=plain(&sheet);
    let name=|player:u32|history::player_name(&saved.world,&saved.content,PlayerId(player)).to_owned();
    let boss=proper_name(&saved.content.bosses[0].name);
    // The head: what it was, who, how it ended, what it came to.
    assert!(sheet.starts_with(&format!(" data-eyebrow=\"Raid · day 3\" data-title=\"Raid on {}\" data-kind=\"expedition\"",escape(&boss))),"{}",&sheet[..200]);
    assert!(sheet.contains("data-size=\"wide\" data-result=\"won\""));
    // The route is drawn before the log: the stops in the order they were walked, the boss's room as its own ground with the fall marked in it.
    let route=sheet.split("<h3>The route</h3><figure class=\"route\">").nth(1).expect("the sheet draws the route").split("</figure>").next().unwrap();
    assert_eq!(route.matches("class=\"tl-mark route-stop\"").count(),3,"out from the town, the boss's room, and home: {route}");
    assert!(route.contains("data-ground=\"boss\"")&&route.contains("<circle class=\"tl-boss\"")&&route.contains("data-ref=\"e0\" data-kind=\"battle\" data-result=\"won\""),"{route}");
    assert!(sheet.find("<h3>The route</h3>").unwrap()<sheet.find("<h3>The log, line by line (").expect("the log follows the route"));
    assert!(said.contains(&format!("Raid on {boss} set out from")));assert!(said.contains(&format!("and brought down {}, having got as far as",saved.content.bosses[0].name)));
    for fact in ["Set outDay 3 · 19:20","Out for5 hours","Went3 people","Came back3 of 3","Lostnobody","Fights1 won (1 kept)","1,800 XP · 699 col (600 XP and 233 col a head)"] {assert!(said.contains(fact),"{fact}: {said}");}
    assert_eq!(summary_fights(&sheet),[1,0,0,0]);
    // The call, who signed and what each made of it, the muster.
    assert!(said.contains(&format!("{} sounded the call against {boss} at",name(0)))&&said.contains("on day 1, to gather on day 3 at 18:00."));
    let signed=sheet.split("data-signed>").nth(1).unwrap().split("</ul>").next().unwrap();
    assert_eq!(signed.split("<li>").skip(1).map(|row|plain(row.split("</li>").next().unwrap())).collect::<Vec<_>>(),
        vec![format!("{}came",name(0)),format!("{}came",name(1)),format!("{}came",name(2)),format!("{}did not come",name(3)),format!("{}withdrew beforehand",name(4))]);
    assert!(said.contains(&format!("It mustered on day 3 at {} with 3 people: {}, {} and {}.",proper_name(&saved.content.locations[saved.content.population.start.index()].name),name(0),name(1),name(2))));
    // The plan, and whether it held.
    let plan=sheet.split("data-plan>").nth(1).unwrap().split("</ol>").next().unwrap();
    let phases:Vec<String>=plan.split("<li>").skip(1).map(|row|plain(row.split("</li>").next().unwrap())).collect();
    assert_eq!(phases.len(),2);
    assert!(phases[0].starts_with("Phase 1: expected ")&&phases[0].ends_with("90% sure. right"),"{}",phases[0]);
    assert!(phases[1].starts_with("Phase 2: expected ")&&phases[1].contains("60% sure. wrong it was "),"{}",phases[1]);
    // Who got what, from the fight's own receipt.
    assert_eq!(sheet.matches("data-reward-player=").count(),3);
    // The log, dated and in order: the march, the attempt, the fight, the fall, home.
    let lines=log_lines(&sheet);
    assert_eq!(lines.iter().map(|(kind,_)|kind.as_str()).collect::<Vec<_>>(),["came","event","fight","event","came"]);
    assert!(lines[0].1.starts_with("Day 3 · 21:00Reached ")&&lines[0].1.ends_with(", where one of them had never stood."),"{}",lines[0].1);
    assert!(lines[2].1.starts_with(&format!("Day 3 · 22:40Met {boss} at "))&&lines[2].1.contains("and won:")&&lines[2].1.contains("2 remedies used, 1,800 XP, 699 col."),"{}",lines[2].1);
    assert!(lines[4].1.starts_with("Day 4 · 00:20Came in to "),"{}",lines[4].1);
    // The fight's line opens the fight, and the fight's sheet names the outing it was fought on.
    let fight_line=sheet.split("<li data-line=\"fight\">").nth(1).unwrap().split("</li>").next().unwrap();
    assert!(fight_line.contains("data-ref=\"e0\" data-kind=\"battle\" data-result=\"won\""));
    let library=ctx.library();
    assert!(sheet_in(&library,"e0").contains(" in an expedition <a class=\"chip outing\" data-ref=\"x0\" data-kind=\"expedition\" data-result=\"won\">"),"the fight's summary names the outing it was fought on");
    // What came after: within a day of coming home, one of them left.
    let after=sheet.split("data-aftermath>").nth(1).expect("an aftermath").split("</ol>").next().unwrap();
    assert!(plain(after).contains(&format!("Day 4 · 05:20{}",name(1))),"{}",plain(after));
    // The page lists it among the raids, in the stretch it set out in.
    let listed=crate::report::expedition::section(&ctx,|_|true,"expeditions");
    assert!(listed.starts_with("<section id=\"expeditions\" class=\"works expeditions\">")&&crate::report::expedition::any(&ctx,|_|true));
    assert!(listed.contains("<h3>Fights with a boss</h3>")&&listed.contains("<li data-note=\"raid\"><span class=\"day\">Day 3</span>")&&listed.contains("data-ref=\"x0\""));
    assert!(plain(&listed).contains(&format!("on the raid against {boss}"))&&plain(&listed).contains(&name(0)),"{}",plain(&listed));
    assert!(listed.contains("<strong>The boss fell to a raid of 3.</strong>"),"a listed outing says why it is listed: {listed}");
    assert_eq!(crate::report::expedition::section(&ctx,|time|time<SimTime(4000),"expeditions"),"","an outing is listed in the stretch it set out in and no other");
    // A life that was on it carries its chip on the line that came of it.
    let life=sheet_in(&library,"p0");
    assert!(life.contains("data-ref=\"x0\""),"the raid is opened from the life of someone who was on it");
    // The raid's two sheets open each other: the march names its company, and the company each time it set out.
    assert!(sheet.contains("<dt>Company</dt><dd><a class=\"ref\" data-ref=\"r0\" data-kind=\"group\" data-result=\"won\">"),"the march opens its company");
    assert!(sheet_in(&library,"r0").contains("<h3>The march</h3><p class=\"fights\" data-marches><a class=\"chip outing\" data-ref=\"x0\" data-kind=\"expedition\" data-result=\"won\">"),"the company opens its march");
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
    assert_eq!(summary_fights(&sheet),[3,1,0,0]);
    for fact in ["Fights3 won · 1 run from","Found1 chest opened · 3 hidden things found","was driven off"] {assert!(said.contains(fact),"{fact}: {said}");}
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
    assert!(said.contains("This outing's log was not kept: its fights are counted above, and what follows is what the chronicle holds of it."));
    // Only what names this outing is in its log: one of the two who went arrived, and is named.
    let lines=log_lines(&sheet);
    let name=history::player_name(&saved.world,&saved.content,PlayerId(2));
    assert_eq!(lines.iter().map(|(kind,said)|(kind.as_str(),said.as_str())).collect::<Vec<_>>(),
        vec![("came",format!("Day 0 · 21:20{name} reached {}.",proper_name(&saved.content.locations[field.index()].name)).as_str()),("came",format!("Day 1 · 00:40{name} came in to {}.",proper_name(&saved.content.locations[town.index()].name)).as_str())]);
    // An outing the run no longer holds is not linked from anywhere.
    assert_eq!(ctx.expedition_chips(&[other],&mut std::collections::BTreeSet::new()),"");
}

#[test]
fn every_told_outing_of_a_real_run_has_a_sheet_whose_summary_agrees_with_its_log() {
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
        let lines=log_lines(&sheet);let tally=&expedition.tally;
        let ended=|word:&str|u32::try_from(lines.iter().filter(|(kind,said)|kind=="fight"&&said.contains(word)).count()).unwrap();
        // The head's counts are the tally's, and the log has a line for each of them.
        assert_eq!(summary_fights(&sheet),[u32::from(tally.won),u32::from(tally.fled),u32::from(tally.lost),u32::from(tally.stalled)]);
        assert_eq!([ended(" and won:"),ended(" and ran:"),ended(" and lost:"),ended(" and broke off")],summary_fights(&sheet),"expedition {}",expedition.id.0);
        assert_eq!(lines.iter().filter(|(_,said)|said.contains(" died in ")).count(),expedition.lost.len(),"each of its dead has a line");
        assert!(lines.windows(2).all(|pair|pair[0].1[..14]<=pair[1].1[..14]||pair[0].1.split(' ').nth(1)!=pair[1].1.split(' ').nth(1)),"lines are in the order of their minutes");
        // Every fight the run kept and the tab gives a sheet opens from its line, and says where it belongs.
        for logged in expedition.fights() {
            fights+=1;
            if saved.world.fights.iter().any(|kept|kept.id==logged)&&ctx.fight_budget().granted.contains(&logged) {
                assert!(sheet.contains(&format!("data-ref=\"e{}\" data-kind=\"battle\"",logged.0)),"fight {} opens from expedition {}",logged.0,expedition.id.0);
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
    let sheet=sheet(&ctx,Ref::Expedition(ExpeditionId(0)));let said=plain(&sheet);
    for fact in ["Went2 people","Came back2 of 2","Lostnobody"] {assert!(said.contains(fact),"{fact}: {said}");}
    let nerve=sheet.split("<h3>Nerve</h3>").nth(1).expect("a nerve table").split("</table>").next().unwrap();
    assert_eq!(nerve.matches("<tr>").count()-1,2,"the nerve table is of those who went: {nerve}");
    assert!(!nerve.contains(&format!("data-ref=\"{}\"",Ref::Player(PlayerId(2)).key())),"the one who stayed has no row: {nerve}");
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
    let summary=plain(summary.split("</h3>").next().unwrap());
    let name=|id:u32|history::player_name(&saved.world,&saved.content,PlayerId(id)).to_owned();
    assert!(summary.contains(&format!(" in the expeditions {} alone · came home and {} alone · came home in ",name(0),name(1))),"{summary}");
}

/// The lede says how deep an outing got by the level of its deepest place, and the route
/// drawing names the band that place stands on by the same number, a boss room too.
#[test]
fn the_route_names_a_boss_room_by_the_level_the_lede_gives_it() {
    let saved=raided();
    let expedition=&saved.world.expeditions[0];
    assert_eq!(saved.content.locations[expedition.deepest.index()].kind,a2_content::LocationKind::Boss);
    let depth=expedition.depth;
    let sheet=sheet(&context(&saved),Ref::Expedition(expedition.id));
    assert!(plain(&sheet).contains(&format!(", on level {depth}.")),"{}",plain(&sheet));
    assert!(sheet.contains(&format!(">Boss room, level {depth}</text>")),"the boss room's band names its level: {sheet}");
}
