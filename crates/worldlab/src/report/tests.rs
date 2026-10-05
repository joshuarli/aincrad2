use super::*;
use crate::storage::{RunMeta,RUN_FORMAT};
use a2_base::{SimTime,ids::FightId};
use a2_sim::bridge::{FightRecord,FightResult};
use a2_sim::{World,state::{ChronicleEvent,EndReason}};

/// The shipped battle rules and their narration, compiled once.
fn battle()->&'static (a2_battle::BattlePack,a2_battle_text::NarrationPack) {
    static PACKS:std::sync::OnceLock<(a2_battle::BattlePack,a2_battle_text::NarrationPack)>=std::sync::OnceLock::new();
    PACKS.get_or_init(||{
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let pack=a2_cardinal::battle::compile_battle_unlocked(&root.join("content")).unwrap().0;
        let text=a2_cardinal::battle::text::compile_text_unlocked(&root.join("content"),&pack).unwrap().0;
        (pack,text)
    })
}
fn fixture()->SavedRun {
    let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    content.population.count=6;content.population.beta_count=0;
    let (pack,text)=battle();
    let mut world=World::new(&content,pack,1);world.chronicle.clear();world.time=SimTime(14400);world.ended=Some(EndReason::Stalled);
    let meta=RunMeta {format:RUN_FORMAT,seed:1,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),battle_fingerprint:a2_sim::world::hex(&world.battle_fp),code:crate::storage::code_identity().unwrap(),players:6,day_cap:10,end_reason:"Stalled".into(),final_hash:a2_sim::world::hex(&world.hash()),elapsed_micros:0};
    SavedRun {root:"unused".into(),meta,content,battle:pack.clone(),text:text.clone(),world,inputs:vec![]}
}
fn event(saved:&mut SavedRun,name:&str,actors:Vec<PlayerId>,time:u32)->EventId {
    let id=EventId(saved.world.chronicle.len() as u32);
    saved.world.chronicle.push(ChronicleEvent {id,time:SimTime(time),kind:saved.content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id,actors,location:saved.content.population.start,reasons:vec![],item:None,commitment:None,value:0});id
}
/// An encounter the run kept: the first two players, the first hurt, against two hill wolves.
fn kept_fight(saved:&SavedRun,events:Vec<EventId>)->FightRecord {
    use a2_base::ids::{EpisodeId,MonsterId};
    let mut world=saved.world.clone();world.players[0].body.hp=world.players[0].body.hp_max/3;
    let monster=MonsterId(u16::try_from(saved.content.monsters.iter().position(|monster|monster.name=="Hill Wolf").unwrap()).unwrap());
    let players=vec![PlayerId(0),PlayerId(1)];
    let setup=world.encounter_setup(&players,monster,2,EpisodeId(9),0);
    let outcome=a2_battle::resolve(&saved.battle,&setup,&mut a2_battle::Doctrine::new(&saved.battle),a2_battle::Recorder::Off);
    FightRecord {id:FightId(0),time:SimTime(100),episode:EpisodeId(9),encounter_index:0,location:saved.content.population.start,raid:None,monster,count:2,players,setup,boss:None,result:FightResult::Defeated,events,significance:1000,digest:outcome.state_digest,choices:Vec::new()}
}
/// An attempt on the floor boss the run kept: the first player alone, beaten.
fn boss_fight(saved:&SavedRun,events:Vec<EventId>)->FightRecord {
    use a2_base::ids::{EpisodeId,MonsterId};
    let players=vec![PlayerId(0)];
    let setup=saved.world.boss_setup(&players,BossId(0),EpisodeId(9),0);
    let outcome=a2_battle::resolve(&saved.battle,&setup,&mut a2_battle::Doctrine::new(&saved.battle),a2_battle::Recorder::Off);
    FightRecord {id:FightId(0),time:SimTime(100),episode:EpisodeId(9),encounter_index:0,location:saved.content.population.start,raid:None,monster:MonsterId(0),count:1,players,setup,boss:Some(BossId(0)),result:FightResult::Defeated,events,significance:1000,digest:outcome.state_digest,choices:Vec::new()}
}
fn context(saved:&SavedRun)->Ctx<'_> {
    let scores=history::significance_scores(&saved.world,&saved.content);
    Ctx::new(saved,Standings::new(saved),BiographyIndex::new(&saved.world,&saved.content,&scores))
}
/// The inert template for one sheet, after requesting its mention.
fn sheet(ctx:&Ctx,target:Ref)->String {
    ctx.mention(target);let library=ctx.library();
    library.split(&format!("data-sheet=\"{}\"",target.key())).nth(1).expect("the mention queued its sheet").split("</template>").next().unwrap().to_owned()
}
fn fight_sheet(saved:&SavedRun)->String {sheet(&context(saved),Ref::Fight(FightId(0)))}
/// What a fragment says once its links are taken away, so a passage can be read as prose.
fn unlinked(html:&str)->String {
    let mut out=String::new();let mut rest=html;
    while let Some(start)=rest.find("<a ") {
        out.push_str(&rest[..start]);
        let end=start+rest[start..].find('>').expect("a link tag closes");
        rest=&rest[end+1..];
    }
    out.push_str(rest);out.replace("</a>","")
}
/// The panels of a fight sheet: what the summary tier says, what the blow by blow says, and
/// the calculations opened inside it.
fn panels(sheet:&str)->(String,String,String) {
    let summary=sheet.split("data-tier-panel=\"summary\"").nth(1).expect("a summary tier").split("data-tier-panel=\"full\"").next().unwrap().to_owned();
    let full=sheet.split("data-tier-panel=\"full\"").nth(1).expect("a full tier").to_owned();
    let calculations=full.split("<div class=\"calc\">").skip(1).map(|calc|calc.split("</div>").next().unwrap()).collect::<String>();
    (summary,full,calculations)
}
fn sheet_in<'a>(html:&'a str,key:&str)->&'a str {
    html.split(&format!("data-sheet=\"{key}\"")).nth(1).expect("the sheet is in the library").split("</template>").next().unwrap()
}

#[test]
fn a_fatal_fight_sheet_is_told_from_the_record_and_escapes_every_name() {
    let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    saved.content.names[saved.world.players[0].name.index()]="<fighter & friend>".into();
    let weapon=saved.world.players[0].weapon.unwrap();let kind=saved.world.items[weapon.index()].kind;
    saved.content.items[kind.index()].name="<old & blade>".into();
    saved.world.fights.push(kept_fight(&saved,vec![death]));
    saved.content.monsters[saved.world.fights[0].monster.index()].name="<enemy & teeth>".into();
    let html=render(&saved);
    assert!(html.contains("Fatal battle"));
    assert!(html.contains("data-kind=\"battle\" data-result=\"defeated\""));
    assert_eq!(html.matches("data-sheet=\"e0\"").count(),1,"one sheet per fight, however often it is mentioned");
    let sheet=fight_sheet(&saved);
    assert!(sheet.contains("data-result=\"defeated\">Defeated"));
    let monster=Ref::Monster(saved.world.fights[0].monster);
    assert!(unlinked(&sheet).contains("2 fighters faced &lt;enemy &amp; Teeth&gt; ×2"));
    assert!(sheet.contains(&format!("faced <a class=\"ref\" href=\"#{0}\" data-ref=\"{0}\"",monster.key())),"the creature faced is a link");
    assert!(sheet.contains("&lt;fighter &amp; friend&gt;"));assert!(!html.contains("<fighter & friend>"));
    assert!(unlinked(&sheet).contains("&lt;old &amp; Blade&gt; (100 of 100)"),"what was carried is named as the world names it: {sheet}");
    assert!(sheet.contains("333‰ strength")&&sheet.contains("1000‰ strength"),"each fighter enters at the strength they had");
    // The telling is the narrator's, from the fight resolved again.
    let told=sheet.split("data-battle-sheet").nth(1).expect("the narrated fragment is embedded");
    assert!(told.contains("&lt;fighter &amp; friend&gt;"),"the narrator is given the world's names, escaped");
    assert!(told.contains("hill wol"),"what they fought is called by its kind");
    assert!(!told.contains('{')&&!told.contains('}'));
}
#[test]
fn a_fight_sheet_switches_tiers_and_keeps_each_calculation_inside_its_blow() {
    let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    saved.world.fights.push(kept_fight(&saved,vec![death]));
    let sheet=fight_sheet(&saved);
    assert_eq!(sheet.matches("data-battle-sheet").count(),1);
    for hook in ["data-tier-text=\"headline\"","data-tier=\"summary\"","data-tier=\"full\"","data-tier-panel=\"summary\"","data-tier-panel=\"full\" hidden"] {assert!(sheet.contains(hook),"missing {hook}");}
    let full=sheet.split("data-tier-panel=\"full\"").nth(1).unwrap();
    assert!(full.matches("<details class=\"hit\"").count()>=2,"blows expand in place");
    assert_eq!(full.matches("<details class=\"hit\"").count(),full.matches("<div class=\"calc\">").count(),"every expandable blow carries its own calculation and nothing else does");
    assert!(full.contains("<section class=\"round\"><h4>Exchange 1</h4>"));
    assert!(!sheet.contains("recorded event #"));
    // The report's script switches tiers inside a sheet shown in the inspector.
    assert!(include_str!("app.js").contains("[data-battle-sheet] [data-tier]"));
}
#[test]
fn a_linked_hunting_retreat_preserves_the_fight_victory() {
    let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    let retreat=event(&mut saved,"retreated",vec![PlayerId(0),PlayerId(1)],100);
    saved.world.players[0].life=a2_sim::state::Life::Dead {at:SimTime(100),event:death};
    let mut fight=kept_fight(&saved,vec![death]);fight.result=FightResult::Won;
    let note="Hunting ended with a retreat after this victory.";
    saved.world.fights.push(fight.clone());
    assert!(!fight_sheet(&saved).contains(note),"an unrelated retreat cannot explain this fight");
    fight.events.push(retreat);saved.world.fights[0]=fight.clone();
    let sheet=fight_sheet(&saved);
    assert!(sheet.contains("data-result=\"won\">Victory"));assert!(sheet.contains(note));
    fight.result=FightResult::Defeated;saved.world.fights[0]=fight;assert!(!fight_sheet(&saved).contains(note));
}
#[test]
fn fight_chips_use_explicit_event_ids_and_deduplicate_each_fight() {
    let mut saved=fixture();
    saved.world.fights.push(boss_fight(&saved,vec![EventId(901),EventId(902)]));
    let mut hunt=kept_fight(&saved,vec![EventId(903)]);hunt.id=FightId(1);saved.world.fights.push(hunt);
    let ctx=context(&saved);
    assert_eq!(ctx.fights(&[EventId(901),EventId(902),EventId(901)],&mut BTreeSet::new()).matches("class=\"chip\"").count(),1);
    assert_eq!(ctx.fights(&[EventId(901),EventId(903)],&mut BTreeSet::new()).matches("class=\"chip\"").count(),2,"a boss attempt and a kept encounter are separate fights");
    assert!(ctx.fights(&[EventId(903)],&mut BTreeSet::new()).contains("data-ref=\"e1\""));
    assert!(ctx.fights(&[EventId(0)],&mut BTreeSet::new()).is_empty());
    let mut shown=BTreeSet::new();
    assert!(!ctx.fights(&[EventId(902)],&mut shown).is_empty());
    assert!(ctx.fights(&[EventId(901)],&mut shown).is_empty(),"a fight already shown is not repeated");
    assert!(ctx.library().contains("data-battle-sheet"),"a fight that was linked has its sheet");
}
#[test]
fn boss_and_raid_attempts_are_labelled_and_linked_from_lives_and_chapters() {
    use a2_base::ids::RaidId;
    for raid in [None,Some(RaidId(0))] {
        let mut saved=fixture();let attempt=event(&mut saved,"boss-attempt",vec![PlayerId(0)],100);
        let mut fight=boss_fight(&saved,vec![attempt]);fight.raid=raid;fight.result=FightResult::Fled;
        saved.world.fights.push(fight);let html=render(&saved);
        let label=if raid.is_some() {"Raid battle"} else {"Boss battle"};
        assert!(html.contains(&format!("{label} · Retreated</a>")),"the chip says what kind of fight it was");
        let sheet=fight_sheet(&saved);
        assert!(unlinked(&sheet).contains("One fighter faced Illfang the Kobold Lord."),"a boss is named, not counted: {sheet}");
        let boss_paragraph=html.split("The floor boss was challenged").nth(1).unwrap().split("</p>").next().unwrap();
        assert!(boss_paragraph.contains("class=\"chip\""),"chapter text keeps a link to the boss fight");
        assert!(sheet_in(&html,"p0").contains("class=\"chip\""),"the life story links the same fight");
    }
}
#[test]
fn a_boss_fight_sheet_tells_the_turns_the_fight_took() {
    use a2_base::ids::{EpisodeId,MonsterId};
    let mut saved=fixture();let attempt=event(&mut saved,"boss-attempt",vec![PlayerId(0),PlayerId(1),PlayerId(2)],100);
    let players=vec![PlayerId(0),PlayerId(1),PlayerId(2)];
    for player in &players {let body=&mut saved.world.players[player.index()].body;body.level=11;}
    // The first seeded attempt these three win: far enough to have seen everything he does.
    let (setup,outcome)=(0..200).find_map(|episode|{
        let setup=saved.world.boss_setup(&players,BossId(0),EpisodeId(episode),0);
        let outcome=a2_battle::resolve(&saved.battle,&setup,&mut a2_battle::Doctrine::new(&saved.battle),a2_battle::Recorder::Off);
        (!outcome.carryover[3].alive).then_some((setup,outcome))
    }).expect("three of the eleventh level beat him in some attempt");
    saved.world.fights.push(FightRecord {id:FightId(0),time:SimTime(100),episode:EpisodeId(9),encounter_index:0,location:saved.content.population.start,raid:None,monster:MonsterId(0),count:1,players,setup,boss:Some(BossId(0)),result:FightResult::Won,events:vec![attempt],significance:1000,digest:outcome.state_digest,choices:Vec::new()});
    let linked=fight_sheet(&saved);let sheet=unlinked(&linked);
    let told=|any:&[&str]|any.iter().any(|words|sheet.contains(words));
    assert!(sheet.contains("the Kobold Lord")&&!sheet.contains("the illfang"),"the telling calls him what people call him");
    assert!(told(&["backed to the middle of the room","gave ground for the first time","drew back, covered up"]),"past half he holds back, and the sheet says so");
    assert!(told(&["came through it at a run","with its poleaxe leveled","Armor rang on stone"]),"his sentinel is seen arriving");
    assert!(told(&["It was no longer the company against one","did not mean to finish this alone","what the stories meant by the lord"]),"and what its coming means is said");
    assert!(told(&["drew the long blade from its back","came on with the long blade","What the Kobold Lord drew in its place was longer"]),"the last quarter is marked");
    assert!(told(&["That was the blow that ended","had struck last","the last blow had a name on it"]),"and so is whose blow ended it");
    assert!(!sheet.contains("Something outside the fight")&&!sheet.contains("omeone"),"nothing in it is unnamed");
    // Everyone in it is a link: the lord and the guard he called, in the summary, the blow by blow and the calculations.
    let guard=Ref::Monster(saved.content.bosses[0].sentinel);
    let (summary,full,calculations)=panels(&linked);
    for (panel,label) in [(&summary,"summary"),(&full,"blow by blow"),(&calculations,"calculations")] {
        assert!(panel.contains(&format!("data-ref=\"{}\"",Ref::Boss(BossId(0)).key())),"the lord is a link in the {label}");
        assert!(panel.contains(&format!("data-ref=\"{}\"",Ref::Player(PlayerId(0)).key())),"a fighter is a link in the {label}");
    }
    assert!(full.contains(&format!("data-ref=\"{}\"",guard.key())),"the guard who arrives is a link");
    let ctx=context(&saved);ctx.mention(Ref::Fight(FightId(0)));
    let library=ctx.library();
    for target in [Ref::Boss(BossId(0)),guard,Ref::Player(PlayerId(0))] {assert_eq!(library.matches(&format!("data-sheet=\"{}\"",target.key())).count(),1,"{target:?} has one sheet");}
    assert!(sheet_in(&library,&guard.key()).contains("Level"),"a creature has a sheet of its own");
}
#[test]
fn chapter_fight_chips_deduplicate_across_paragraphs_without_receipt_ids() {
    let mut saved=fixture();let attempt=event(&mut saved,"boss-attempt",vec![PlayerId(0)],100);
    saved.world.fights.push(boss_fight(&saved,vec![attempt]));
    let mut chapter=Chapter::new("The attempt");
    chapter.add("The party entered the arena.".into(),[attempt]);
    chapter.add("The party withdrew.".into(),[attempt]);
    let scores=history::significance_scores(&saved.world,&saved.content);
    let html=html(&saved,&[chapter],"Stalled",&scores,&[]);
    let chapter=html.split("<section id=\"chapter-0\">").nth(1).unwrap().split("</section>").next().unwrap();
    assert_eq!(chapter.matches("class=\"chip\"").count(),1);
    assert!(!chapter.contains("event-0")&&!chapter.contains("recorded event #0"));
}
#[test]
fn routine_hunts_have_no_battle_details_and_levels_need_no_chronicle_events() {
    let mut saved=fixture();event(&mut saved,"hunt",vec![PlayerId(0)],100);saved.world.players[0].body.level=8;
    let html=render(&saved);
    assert!(!html.contains("class=\"chip\""));assert!(html.contains("highest level reached was 8"));
    assert!(!html.contains("first level gain"));assert!(!html.contains("latest on day"));
}
#[test]
fn repeated_mentions_share_one_link_and_one_sheet_that_reaches_nested_entities() {
    let mut saved=fixture();saved.content.names[saved.world.players[0].name.index()]="<reader> & friend".into();
    let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    saved.world.fights.push(kept_fight(&saved,vec![death]));
    let ctx=context(&saved);
    let link=ctx.mention(Ref::Player(PlayerId(0)));
    assert_eq!(rich(&ctx,"Before \0P0\0 & after \0P0\0"),format!("Before {link} &amp; after {link}"));
    assert!(link.contains("&lt;reader&gt; &amp; friend</a>"));
    let library=ctx.library();
    assert_eq!(library.matches("data-sheet=\"p0\"").count(),1);
    // The life story links the fight, and the fight links its place: both sheets exist.
    assert_eq!(library.matches("data-sheet=\"e0\"").count(),1);
    assert!(library.contains(&format!("data-sheet=\"l{}\"",saved.content.population.start.0)));
}
#[test]
fn history_is_offline_escaped_repeatable_and_honest_about_stalling() {
    let mut saved=fixture();
    saved.content.names[saved.world.players[0].name.index()]="<script>alert('name')</script>".into();
    event(&mut saved,"death",vec![PlayerId(0)],100);
    event(&mut saved,"intention-change",vec![PlayerId(1)],101);
    let before=saved.world.hash();let html=render(&saved);
    assert_eq!(html,render(&saved));assert_eq!(before,saved.world.hash());
    assert!(html.contains("Stalled"));assert!(html.contains("The floor remained uncleared"));
    assert!(html.contains("&lt;script&gt;alert(&#39;name&#39;)&lt;/script&gt;"));
    assert_eq!(html.matches("<script").count(),1,"only the embedded reading interface script executes");assert!(!html.contains("src=\"http"));assert!(!html.contains("href=\"http"));
    assert!(!html.contains("[intention-change]"));
    assert!(!html.contains("Recorded evidence"));
    assert!(!html.contains("Run provenance"));
    assert!(!html.contains("Final world"));
    assert!(!html.contains("Code</dt>"));
    assert!(!html.contains("Written from the recorded world"));
    assert!(!html.contains("No invented dialogue or unrecorded motives"));
    assert!(!html.contains("not an MVP acceptance report"));
    assert!(!html.contains("Event significance uses the final snapshot's relationships"));
    assert!(!html.contains("Historical causal claims above require explicit event links"));
    assert!(!html.contains(&saved.meta.code));
    assert!(!html.contains(&saved.meta.content_fingerprint));
    assert!(!html.contains(&saved.meta.final_hash));
}
#[test]
fn entities_render_as_links_with_detail_sheets_in_one_inspector() {
    let mut saved=fixture();
    event(&mut saved,"death",vec![PlayerId(0)],100);
    let html=render(&saved);
    assert!(html.contains("class=\"ref\" href=\"#p0\" data-ref=\"p0\" data-kind=\"player\""),"players are links that open their life");
    assert!(html.contains("data-kind=\"location\""),"locations are links");
    assert!(html.contains("data-tip=\""),"mentions carry a one-line preview");
    assert_eq!(html.matches("<aside").count(),1,"all detail opens in one inspector");
    let player=sheet_in(&html,"p0");
    assert!(player.contains("Life story")&&player.contains("Equipment")&&player.contains("Pack"),"the sheet carries the biography the MVP thesis is judged by");
    let name=&saved.content.names[saved.world.players[0].name.index()];
    assert!(html.contains(&format!("data-title=\"{}\"",escape(name))),"sheet titles carry the escaped name");
    assert!(!html.contains("class=\"pill"),"hover cards are gone");
}
#[test]
fn server_ranks_use_cumulative_xp_and_include_fallen_players() {
    let mut saved=fixture();
    saved.content.tuning.xp_per_level=100;
    for player in &mut saved.world.players {player.body.level=1;player.body.xp=0;}
    saved.world.players[0].body.xp=99;
    saved.world.players[1].body.level=2;
    saved.world.players[2].body.level=2;
    saved.world.players[2].body.xp=1;
    let death=event(&mut saved,"death",vec![PlayerId(2)],100);
    saved.world.players[2].life=a2_sim::state::Life::Dead {at:SimTime(100),event:death};
    let standings=Standings::new(&saved);
    assert_eq!(standings.order,vec![PlayerId(2),PlayerId(1),PlayerId(0),PlayerId(3),PlayerId(4),PlayerId(5)]);
    assert_eq!(standings.players[2],Standing {rank:1,xp:101,strength:4});
    assert_eq!(standings.players[0].xp,99);
    assert_eq!(standings.players[5].strength,0);
    let html=render(&saved);
    assert!(html.contains("<h2>The ten strongest</h2>"));
    assert!(html.contains("data-ref=\"p2\" data-kind=\"player\" data-tier=\"4\" data-rank=\"1\" data-medal=\"gold\""));
    let sheet=sheet_in(&html,"p2");
    assert!(sheet.contains("<dt>Server rank</dt><dd>#1</dd>")&&sheet.contains("<dt>Total XP</dt><dd>101</dd>"));
    assert!(html.contains("Level 2 · Fallen"));
}
#[test]
fn standings_list_ten_players_and_every_mention_shares_the_rank() {
    let mut saved=fixture();
    saved.content.population.count=12;saved.world=World::new(&saved.content,&a2_battle::BattlePack::default(),1);saved.world.chronicle.clear();
    for (index,player) in saved.world.players.iter_mut().enumerate() {player.body.xp=u32::try_from(index).unwrap();}
    event(&mut saved,"death",vec![PlayerId(11)],100);
    let html=render(&saved);
    let board=html.split("<ol class=\"board\">").nth(1).unwrap().split("</ol>").next().unwrap();
    assert_eq!(board.matches("<li data-rank=").count(),10);
    assert!(board.contains("data-ref=\"p11\"")&&board.contains("data-medal=\"gold\""));
    assert!(!board.contains("data-ref=\"p1\""));
    assert!(html.matches("data-ref=\"p11\" data-kind=\"player\" data-tier=\"4\" data-rank=\"1\" data-medal=\"gold\"").count()>=2);
}
#[test]
fn xp_totals_group_digits() {
    for (value,text) in [(0,"0"),(999,"999"),(1000,"1,000"),(11013,"11,013"),(1234567,"1,234,567")] {assert_eq!(grouped(value),text);}
}
#[test]
fn equipment_links_keep_authored_rarity_instance_details_and_escaping() {
    let mut saved=fixture();
    let weapon=saved.world.players[0].weapon.unwrap();
    let kind=saved.world.items[weapon.index()].kind;
    saved.content.items[kind.index()].rarity=a2_content::ItemRarity::Epic;
    saved.content.items[kind.index()].name="<forged & blade>".into();
    saved.world.items[weapon.index()].plus=3;saved.world.items[weapon.index()].durability=17;
    let html=render(&saved);
    assert!(sheet_in(&html,"p0").contains("data-kind=\"item\" data-rarity=\"epic\""));
    assert!(html.contains("&lt;forged &amp; Blade&gt; +3"));
    let gear=sheet_in(&html,&format!("g{}",weapon.0));
    assert!(gear.contains("<dt>Durability</dt><dd>17 /"));assert!(gear.contains("<dt>Upgrade</dt><dd>+3</dd>"));
    assert!(!html.contains("<forged & blade>"));
}
#[test]
fn podium_players_carry_rank_styling_in_mentions_and_sheets() {
    let mut saved=fixture();
    for (index,player) in saved.world.players.iter_mut().enumerate() {player.body.xp=u32::try_from(index).unwrap();}
    event(&mut saved,"death",vec![PlayerId(5)],100);event(&mut saved,"death",vec![PlayerId(0)],101);
    let html=render(&saved);
    assert!(html.contains("data-ref=\"p5\" data-kind=\"player\" data-tier=\"4\" data-rank=\"1\" data-medal=\"gold\""));
    assert!(html.contains("data-sheet=\"p5\" data-eyebrow=\"Player · rank #1\" data-title=")&&html.contains(" data-rank=\"1\" data-medal=\"gold\">"));
    let fourth=html.split("data-sheet=\"p2\"").nth(1).unwrap().split('>').next().unwrap();
    assert!(fourth.contains("data-rank=\"4\"")&&!fourth.contains("data-medal"),"ranks four to ten are marked but have no medal: {fourth}");
}
#[test]
fn the_design_system_adapts_to_color_scheme_motion_and_print() {
    let html=render(&fixture());
    for needle in ["prefers-color-scheme: dark","prefers-reduced-motion: reduce","@media print","--rarity-legendary:","--tier-4:","--medal-gold:","--hp-saturation:"] {assert!(html.contains(needle),"{needle}");}
}
#[test]
fn recurring_group_narrative_has_real_joint_hunts_and_deduplicated_cast() {
    let mut saved=fixture();
    for time in 1..=5 {event(&mut saved,"party-hunt",vec![PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3)],time);}
    let html=render(&saved);
    assert_eq!(html.matches("A recurring hunting group").count(),1);
    assert!(html.contains("five joint hunts"));
    assert!(!html.contains("id=\"event-4\""));
}
#[test]
fn betrayal_requires_recorded_causal_evidence_not_adjacent_events() {
    let mut saved=fixture();
    let broken=event(&mut saved,"commitment-broken",vec![PlayerId(1),PlayerId(0)],10);
    let refusal=event(&mut saved,"commitment-refused",vec![PlayerId(0),PlayerId(1)],20);
    assert!(!render(&saved).contains("earlier broken promise"));
    saved.world.chronicle[refusal.index()].reasons.push(a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(broken),weight:-500});
    assert!(render(&saved).contains("earlier broken promise"));
}

/// Fights the simulation itself chose to keep, told by the narrator, must read as well as the
/// calibration scenarios do: two seeded worlds run for their first eight days supply the corpus.
#[test]
fn kept_fights_from_real_runs_are_narrated_within_the_quality_bounds() {
    use a2_battle::{EventKind,Recorder};
    use a2_battle_text::{narrate,Reading,Source,Tier,Viewpoint};
    use a2_battlelab::bounds;
    let content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    let (pack,text)=battle();
    let (mut weighty,mut kept,mut fights,mut told_deaths)=(0u64,0u64,0usize,0usize);
    let (mut recalled,mut recallable,mut lines)=(0u64,0u64,0usize);
    let mut kinds=BTreeSet::new();let mut missed=std::collections::BTreeMap::new();
    for seed in [1,2] {
        let mut world=World::new(&content,pack,seed);world.run_until(SimTime(8*1440));
        world.validate_invariants().unwrap();
        assert!(world.fights.len()>=10,"seed {seed} kept only {} fights",world.fights.len());
        let meta=RunMeta {format:RUN_FORMAT,seed,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),battle_fingerprint:a2_sim::world::hex(&world.battle_fp),code:crate::storage::code_identity().unwrap(),players:u32::try_from(world.players.len()).unwrap(),day_cap:8,end_reason:"running".into(),final_hash:a2_sim::world::hex(&world.hash()),elapsed_micros:0};
        let saved=SavedRun {root:"unused".into(),meta,content:content.clone(),battle:pack.clone(),text:text.clone(),world,inputs:vec![]};
        let ctx=context(&saved);
        // What the tellings recall from before each fight is in the dossier, or this fails naming the sentence.
        let recollection=a2_analysis::fights::recollection(&saved.world,&saved.content,text).unwrap();
        recalled+=u64::from(recollection.citing);recallable+=u64::from(recollection.kept);
        // Shapes promoted into lives are the narrator's finished sentences about people who were there.
        let promoted=a2_analysis::fights::promoted(&saved.world,&saved.content,text);
        for line in &promoted {
            let fight=saved.world.fights.iter().find(|fight|fight.id==line.fight).expect("promoted from a kept fight");
            assert!(fight.players.contains(&line.player)&&line.time==fight.time&&line.evidence==fight.events&&line.weight>=text.promote_threshold,"seed {seed}: {line:?}");
            assert!(!line.text.trim().is_empty()&&!line.text.contains('{'),"seed {seed}: {}",line.text);
        }
        assert_eq!(promoted,a2_analysis::fights::promoted(&saved.world,&saved.content,text),"promotion reads and changes nothing");
        lines+=promoted.len();
        for fight in &saved.world.fights {
            let outcome=a2_analysis::fights::replay(pack,fight);
            assert_eq!(outcome.state_digest,fight.digest,"seed {seed} fight {}: the record resolves to the fight that was fought",fight.id.0);
            assert_eq!(outcome.log_digest,a2_battle::resolve(pack,&fight.setup,&mut a2_battle::Doctrine::new(pack),Recorder::Log).log_digest,"the trace changes nothing in the log");
            let dossier=a2_analysis::fights::dossier(&saved.world,&saved.content,fight);
            let reading=Reading::new(Source {pack,text,setup:&fight.setup,dossier:&dossier,log:&outcome.log,trace:outcome.trace.as_ref()});
            let (headline,summary,full)=(narrate(&reading,Tier::Headline,Viewpoint::Omniscient),narrate(&reading,Tier::Summary,Viewpoint::Omniscient),narrate(&reading,Tier::Full,Viewpoint::Omniscient));
            let label=format!("seed {seed} fight {}",fight.id.0);
            assert!(!headline.sentences.is_empty()&&!summary.sentences.is_empty()&&summary.sentences.len()<=full.sentences.len(),"{label}: three tiers");
            assert!(summary.sentences.len()<=bounds::PARTY_SUMMARY_SENTENCES,"{label}: a summary of {} sentences",summary.sentences.len());
            for narration in [&headline,&summary,&full] {
                for sentence in &narration.sentences {assert!(!sentence.text.trim().is_empty()&&!sentence.text.contains('{')&&!sentence.text.contains('}'),"{label}: `{}`",sentence.text);}
                if let Some(pair)=narration.sentences.windows(2).find(|pair|pair[0].text==pair[1].text) {panic!("{label}: `{}` is said twice in a row",pair[0].text);}
            }
            let distinct:BTreeSet<&str>=full.sentences.iter().map(|sentence|sentence.text.as_str()).collect();
            let repeats=(full.sentences.len()-distinct.len())*1000/full.sentences.len().max(1);
            assert!(repeats<bounds::REPEATED_SHARE,"{label}: {repeats}‰ of the full telling repeats itself:\n{}",full.sentences.iter().map(|sentence|sentence.text.as_str()).collect::<Vec<_>>().join("\n"));
            for event in &outcome.log.events {
                if let EventKind::Died {actor,..}=event.kind&&fight.player(actor).is_some() {assert!(summary.covers(event.id),"{label}: a death the summary does not tell");told_deaths+=1;}
            }
            let heavy:BTreeSet<a2_battle::EventId>=reading.beats.iter().filter(|beat|beat.significance>=text.beat_threshold).flat_map(|beat|beat.evidence.iter().copied()).collect();
            weighty+=heavy.len() as u64;kept+=heavy.iter().filter(|event|summary.covers(**event)).count() as u64;
            for beat in reading.beats.iter().filter(|beat|beat.significance>=text.beat_threshold) {let lost=beat.evidence.iter().filter(|event|!summary.covers(**event)).count();if lost>0 {*missed.entry(beat.key.to_owned()).or_insert(0usize)+=lost;}}
            kinds.extend(reading.beats.iter().map(|beat|beat.key.to_owned()));
            // The report shows the same fight as one sheet with its three tellings.
            let sheet=sheet(&ctx,Ref::Fight(fight.id));
            assert_eq!(sheet.matches("data-battle-sheet").count(),1,"{label}");
            for hook in ["data-tier-text=\"headline\"","data-tier-panel=\"summary\"","data-tier-panel=\"full\""] {assert!(sheet.contains(hook),"{label}: missing {hook}");}
            fights+=1;
        }
    }
    assert!(told_deaths>=5,"the corpus holds deaths to tell: {told_deaths}");
    let share=kept*1000/weighty.max(1);
    assert!(share>=bounds::SUMMARY_COVERAGE,"summaries of {fights} kept fights cover {share}‰ of weighty events; uncovered by beat kind: {missed:?}");
    assert!(kinds.len()>=bounds::BEAT_KINDS,"only {} beat kinds across {fights} kept fights",kinds.len());
    assert!(recalled*1000>=recallable*bounds::CALLBACK_SHARE,"only {recalled} of {recallable} summaries recall anything from before the fight");
    assert!(lines>0,"no story shape in {fights} kept fights weighed enough to enter a life");
}
#[test]
fn a_kept_fights_every_entity_is_a_link_in_each_tier_and_in_the_calculation() {
    let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    saved.content.names[saved.world.players[0].name.index()]="<fighter & friend>".into();
    saved.content.names[saved.world.players[1].name.index()]="<second & mate>".into();
    let weapon=saved.world.players[1].weapon.unwrap();let kind=saved.world.items[weapon.index()].kind;
    saved.content.items[kind.index()].name="<old & blade>".into();
    saved.world.fights.push(kept_fight(&saved,vec![death]));
    let monster=saved.world.fights[0].monster;
    saved.content.monsters[monster.index()].name="<enemy & teeth>".into();
    let sheet=fight_sheet(&saved);
    let ctx=context(&saved);
    // The expected markup is the report's own link, under the words the telling uses.
    let fighter=|player:u32,words:&str|ctx.mention_as(Ref::Player(PlayerId(player)),words);
    let creature=ctx.mention_as(Ref::Monster(monster),"hill wolf");
    let blade=ctx.mention_as(Ref::Gear(weapon),"<old & blade>");
    assert!(creature.contains("data-kind=\"monster\"")&&creature.contains(">hill wolf</a>"));
    let (summary,full,calculations)=panels(&sheet);
    for (panel,label) in [(&summary,"summary"),(&full,"blow by blow"),(&calculations,"calculation")] {
        assert!(panel.contains(&fighter(0,"<fighter & friend>")),"the first fighter is a player link in the {label}");
        assert!(panel.contains(&fighter(1,"<second & mate>")),"the second fighter is a player link in the {label}");
        assert!(panel.contains(&creature),"the creature is a link in the {label}");
        assert!(panel.contains(&blade),"a named weapon is a link to the very piece in the {label}");
        assert!(!panel.contains("<fighter")&&!panel.contains("<second")&&!panel.contains("<old")&&!panel.contains("<enemy"),"hostile names are escaped in the {label}");
        assert!(!panel.contains("hill-wolf"),"the {label} uses names, not engine keys");
    }
    // The headline links as well, and a possessive leaves the name whole.
    assert!(sheet.split("data-tier-text=\"headline\"").nth(1).unwrap().split("</h3>").next().unwrap().contains("data-ref="));
    assert!(full.contains(&format!("{}&#39;s",fighter(0,"<fighter & friend>")))||full.contains(&format!("{}&#39;s",fighter(1,"<second & mate>"))),"a name with its possessive after it stays one link");
    assert!(!full.contains("&amp;amp;")&&!full.contains("&amp;lt;"),"names are escaped exactly once");
    // However often they are mentioned, each is one sheet in the library, and the library reaches the creature.
    ctx.mention(Ref::Fight(FightId(0)));
    let library=ctx.library();
    for target in [Ref::Player(PlayerId(0)),Ref::Player(PlayerId(1)),Ref::Monster(monster),Ref::Gear(weapon)] {
        assert_eq!(library.matches(&format!("data-sheet=\"{}\"",target.key())).count(),1,"{target:?} has one sheet");
    }
    let creature_sheet=sheet_in(&library,&Ref::Monster(monster).key());
    assert!(creature_sheet.contains("data-title=\"&lt;enemy &amp; Teeth&gt;\""),"the creature's sheet carries the world's name for it");
    assert!(creature_sheet.contains("<dt>Level</dt>")&&creature_sheet.contains("<dt>Drops</dt>"));
}
#[test]
fn links_inside_a_sheet_open_through_the_same_inspector_as_links_in_the_story() {
    let script=include_str!("app.js");
    // One handler serves every [data-ref], inside a template's sheet or outside it, and a link
    // inside the inspector slides a new pane over the current one.
    assert!(script.contains("event.target.closest('[data-ref]')"));
    assert!(script.contains("if (!inspector.contains(from))"));
    assert!(script.contains("sheet.content.cloneNode(true)"));
}
#[test]
fn a_life_story_links_the_people_and_places_it_names() {
    let mut saved=fixture();saved.content.names[saved.world.players[0].name.index()]="<reader> & friend".into();
    event(&mut saved,"death",vec![PlayerId(0),PlayerId(1)],100);
    let start=saved.content.population.start;let place=saved.content.locations[start.index()].name.clone();
    let ctx=context(&saved);
    ctx.mention(Ref::Player(PlayerId(1)));
    let library=ctx.library();
    let story=sheet_in(&library,"p1").split("<h3>Life story</h3>").nth(1).unwrap().split("<h3>").next().unwrap();
    let told=format!("{} died in {}.",ctx.mention_as(Ref::Player(PlayerId(0)),"<reader> & friend"),ctx.mention_as(Ref::Location(start),&place));
    assert!(story.contains(&told),"the other player and the place are links in the story: {story}");
    assert!(!story.contains("<reader>"));
}
/// What a world records of a fight is the engine's state digest with recording off. The
/// same fight resolved with the log on, and with the full trace on, must reach the same
/// state: recording observes a fight and never takes part in it.
#[test]
fn every_kept_fight_of_a_real_run_ends_the_same_under_every_recorder() {
    use a2_battle::Recorder;
    let content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    let (pack,_)=battle();
    let mut checked=0;
    for seed in [3,4] {
        let mut world=World::new(&content,pack,seed);world.run_until(SimTime(8*1440));
        for fight in &world.fights {
            for recorder in [Recorder::Off,Recorder::Log,Recorder::Full] {
                let outcome=fight.resolve(pack,recorder);
                assert_eq!(outcome.state_digest,fight.digest,"seed {seed}, fight {:?} under {recorder:?}",fight.id);
            }
            checked+=1;
        }
    }
    assert!(checked>=20,"only {checked} kept fights to check");
}
