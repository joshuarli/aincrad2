use super::*;
use crate::storage::{RunMeta,RUN_FORMAT};
use a2_base::{SimTime,ids::BattleId};
use a2_sim::{World,state::{BattleCombatant,BattleEnemy,BattleEquipment,BattleHit,BattleRecord,BattleResult,BattleStep,ChronicleEvent,EndReason}};

fn fixture()->SavedRun {
    let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/floor1")).unwrap();
    content.population.count=6;content.population.beta_count=0;
    let mut world=World::new(&content,1);world.chronicle.clear();world.time=SimTime(14400);world.ended=Some(EndReason::Stalled);
    let meta=RunMeta {format:RUN_FORMAT,seed:1,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),code:crate::storage::code_identity().unwrap(),players:6,day_cap:10,end_reason:"Stalled".into(),final_hash:a2_sim::world::hex(&world.hash()),elapsed_micros:0};
    SavedRun {root:"unused".into(),meta,content,world,inputs:vec![]}
}
fn event(saved:&mut SavedRun,name:&str,actors:Vec<PlayerId>,time:u32)->EventId {
    let id=EventId(saved.world.chronicle.len() as u32);
    saved.world.chronicle.push(ChronicleEvent {id,time:SimTime(time),kind:saved.content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id,actors,location:saved.content.population.start,reasons:vec![],item:None,commitment:None,value:0});id
}
fn recorded_battle(saved:&SavedRun,events:Vec<EventId>)->BattleRecord {
    use a2_base::{Permille,ids::{EpisodeId,MonsterId}};
    use a2_sim::state::BattleParticipant;
    let item=saved.world.players[0].weapon.unwrap();let kind=saved.world.items[item.index()].kind;
    BattleRecord {id:BattleId(0),time:SimTime(100),episode:EpisodeId(9),encounter_index:Some(0),location:saved.content.population.start,raid:None,
        enemy:BattleEnemy::Monster {kind:MonsterId(0),count:2,level:5,hp:91,attack:40,defense:12},
        participants:vec![BattleParticipant {player:PlayerId(0),level:7,hp:31,hp_max:80,fatigue:613,attack:37,defense:19,combat_proficiency:450,searching_proficiency:120,potion_count:1,potion_below:Permille::new(600),retreat_below:Permille::new(200),
            weapon:Some(BattleEquipment {item,kind,plus:3,durability:17,attack:22,defense:0}),armor:None}],
        steps:vec![BattleStep::Hit(BattleHit {exchange:1,phase:None,attacker:BattleCombatant::Monster(0),target:BattleCombatant::Player(PlayerId(0)),attack:40,defense:19,variance:1000,multiplier:1000,surprise:true,damage:11,hp_before:31,hp_after:20}),
            BattleStep::Potion {player:PlayerId(0),item:saved.content.population.potion,healed:13,hp_before:20,hp_after:33},
            BattleStep::Hit(BattleHit {exchange:2,phase:None,attacker:BattleCombatant::Monster(1),target:BattleCombatant::Player(PlayerId(0)),attack:40,defense:19,variance:1000,multiplier:1000,surprise:false,damage:40,hp_before:33,hp_after:0}),
            BattleStep::Death {player:PlayerId(0),event:events[0]}],events,result:BattleResult::Defeated}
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
fn battle_sheet(saved:&SavedRun)->String {sheet(&context(saved),Ref::Battle(BattleId(0)))}
fn sheet_in<'a>(html:&'a str,key:&str)->&'a str {
    html.split(&format!("data-sheet=\"{key}\"")).nth(1).expect("the sheet is in the library").split("</template>").next().unwrap()
}

#[test]
fn fatal_battle_sheet_uses_recorded_state_and_preserves_order_and_escaping() {
    let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    saved.content.names[saved.world.players[0].name.index()]="<fighter & friend>".into();
    saved.content.monsters[0].name="<enemy & teeth>".into();
    let weapon=saved.world.players[0].weapon.unwrap();let kind=saved.world.items[weapon.index()].kind;
    saved.content.items[kind.index()].name="<old & blade>".into();saved.content.items[kind.index()].rarity=a2_content::ItemRarity::Rare;
    saved.world.battles.push(recorded_battle(&saved,vec![death]));
    // The sheet shows equipment as it stood in the fight, not as it is now.
    saved.world.items[weapon.index()].plus=0;saved.world.items[weapon.index()].durability=2;
    let html=render(&saved);
    assert!(html.contains("Fatal battle"));
    let sheet=battle_sheet(&saved);
    assert!(sheet.contains("Level 7</span>"));assert!(sheet.contains("HP 31 / 80"));
    assert!(sheet.contains("<dt>Fatigue</dt><dd>613</dd>"));
    assert!(sheet.contains("<dt>Attack</dt><dd>37</dd>"));assert!(sheet.contains("<dt>Combat</dt><dd>450‰</dd>"));assert!(sheet.contains("<dt>Searching</dt><dd>120‰</dd>"));
    assert!(sheet.contains("&lt;old &amp; Blade&gt; +3</span> · durability 17 · attack 22"));
    assert!(sheet.contains("&lt;enemy &amp; Teeth&gt; ×2"));assert!(sheet.contains("<dt>HP each</dt><dd>91</dd>"));
    assert!(sheet.contains("&lt;fighter &amp; friend&gt;"));assert!(!html.contains("<fighter & friend>"));
    let log=sheet.split("<div class=\"log\">").nth(1).unwrap();
    let hit=log.find("−11<").unwrap();let heal=log.find("drank").unwrap();let fatal=log.find("−40<").unwrap();let died=log.find("fell.").unwrap();
    assert!(hit<heal&&heal<fatal&&fatal<died);
    assert!(sheet.contains("data-result=\"defeated\">Defeated"));
    assert!(html.contains("data-kind=\"battle\" data-result=\"defeated\""));
}
#[test]
fn combat_log_keeps_the_calculation_inside_each_hit_until_opened() {
    let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    saved.world.battles.push(recorded_battle(&saved,vec![death]));
    let sheet=battle_sheet(&saved);
    let log=sheet.split("<div class=\"log\">").nth(1).unwrap();
    assert_eq!(log.matches("<details class=\"hit\"").count(),2,"each hit expands in place");
    assert!(log.contains("<h4>Round 1</h4>")&&log.contains("<h4>Round 2</h4>"));
    assert!(log.contains("data-direction=\"taken\""));
    assert!(log.contains("HP 31 → 20")&&log.contains("HP 33 → 0"));
    assert!(log.contains("<dt>Rolled damage</dt><dd>40</dd>"));
    assert!(log.contains("<dt>Applied</dt><dd>min(40, HP 33) = 33</dd>"));assert!(log.contains("<dt>Overkill</dt><dd>7</dd>"));
    assert!(log.contains("Base: max(attack 40 − defense 19, 1)."));
    assert!(log.contains("Variance: max(floor(base × 1000 / 1000), 1)."));
    assert!(log.contains("Bonus: floor(variance result × 1000 / 1000)."));
    assert_eq!(log.matches("caught its target off guard").count(),1,"surprise is explained for the ambush hit only");
    assert!(!log.contains("Exchange")&&!log.contains("recorded event #"));
}
#[test]
fn boss_damage_details_use_the_recorded_attack_cap() {
    let mut saved=fixture();let attempt=event(&mut saved,"boss-attempt",vec![PlayerId(0)],100);
    let mut battle=recorded_battle(&saved,vec![attempt]);
    battle.enemy=BattleEnemy::Boss {kind:BossId(0),hp:500};
    battle.steps=vec![BattleStep::Hit(BattleHit {exchange:1,phase:Some(1),attacker:BattleCombatant::Player(PlayerId(0)),target:BattleCombatant::Boss,attack:118,defense:0,variance:1000,multiplier:1000,surprise:false,damage:10,hp_before:10,hp_after:0})];
    saved.world.battles.push(battle);
    let sheet=battle_sheet(&saved);
    assert!(sheet.contains("min(attack 118, remaining HP 10) = 10 damage"));
    assert!(sheet.contains("<dt>Resolved damage</dt><dd>10</dd>")&&sheet.contains("<dt>Overkill</dt><dd>0</dd>"));
    assert!(sheet.contains("data-direction=\"dealt\""));
    assert!(!sheet.contains("Base: max"));
}
#[test]
fn a_linked_hunting_retreat_preserves_the_battle_victory() {
    let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    let retreat=event(&mut saved,"retreated",vec![PlayerId(0),PlayerId(1)],100);
    saved.world.players[0].life=a2_sim::state::Life::Dead {at:SimTime(100),event:death};
    let mut battle=recorded_battle(&saved,vec![death]);battle.result=BattleResult::Won;
    let mut survivor=battle.participants[0].clone();survivor.player=PlayerId(1);battle.participants.push(survivor);
    let note="Hunting ended with a retreat after this victory.";
    saved.world.battles.push(battle.clone());
    assert!(!battle_sheet(&saved).contains(note),"an unrelated retreat cannot explain this battle");
    battle.events.push(retreat);saved.world.battles[0]=battle.clone();
    let sheet=battle_sheet(&saved);
    assert!(sheet.contains("data-result=\"won\">Victory"));assert!(sheet.contains(note));
    battle.result=BattleResult::Defeated;saved.world.battles[0]=battle;assert!(!battle_sheet(&saved).contains(note));
}
#[test]
fn fight_chips_use_explicit_event_ids_and_deduplicate_each_fight() {
    let mut saved=fixture();saved.world.battles.push(recorded_battle(&saved,vec![EventId(901),EventId(902)]));
    let ctx=context(&saved);
    assert_eq!(ctx.fights(&[EventId(901),EventId(902),EventId(901)],&mut BTreeSet::new()).matches("class=\"chip\"").count(),1);
    assert!(ctx.fights(&[EventId(0)],&mut BTreeSet::new()).is_empty());
    let mut shown=BTreeSet::new();
    assert!(!ctx.fights(&[EventId(902)],&mut shown).is_empty());
    assert!(ctx.fights(&[EventId(901)],&mut shown).is_empty(),"a fight already shown is not repeated");
    assert!(ctx.library().contains("HP 31 → 20"));
}
#[test]
fn chapter_fight_chips_deduplicate_across_paragraphs_without_receipt_ids() {
    let mut saved=fixture();let attempt=event(&mut saved,"boss-attempt",vec![PlayerId(0)],100);
    saved.world.battles.push(recorded_battle(&saved,vec![attempt]));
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
fn boss_and_raid_beats_link_their_phase_records_in_lives_and_chapters() {
    use a2_base::{Permille,ids::{PatternId,RaidId}};
    for raid in [None,Some(RaidId(0))] {
        let mut saved=fixture();let attempt=event(&mut saved,"boss-attempt",vec![PlayerId(0)],100);
        let mut battle=recorded_battle(&saved,vec![attempt]);battle.raid=raid;
        battle.enemy=BattleEnemy::Boss {kind:BossId(0),hp:500};battle.result=BattleResult::Retreated;
        battle.steps=vec![BattleStep::Phase {phase:1,pattern:PatternId(0),hp:500,attack:49,targets:2,surprise:true,prepared_pattern:Some(0),prepared_confidence:Some(Permille::new(750))}];
        saved.world.battles.push(battle);let html=render(&saved);
        let label=if raid.is_some() {"Raid battle"} else {"Boss battle"};
        assert!(html.contains(&format!("{label} · Retreated</a>")));
        let sheet=battle_sheet(&saved);
        assert!(sheet.contains("HP 500 · attack 49 · 2 targets · surprised"),"phase facts stay visible in the log");
        assert!(sheet.contains("hefts a heavy axe"),"the phase banner uses the pattern's authored introduction");
        assert!(sheet.contains(if raid.is_some() {"The raid was caught off guard."} else {"The fighters were caught off guard."}));
        assert!(sheet.contains("at 750‰ confidence"));
        let boss_paragraph=html.split("The floor boss was challenged").nth(1).unwrap().split("</p>").next().unwrap();
        assert!(boss_paragraph.contains("class=\"chip\""),"chapter text keeps a link to the boss fight");
        assert!(sheet_in(&html,"p0").contains("class=\"chip\""),"the life story links the same fight");
    }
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
    saved.world.battles.push(recorded_battle(&saved,vec![death]));
    let ctx=context(&saved);
    let link=ctx.mention(Ref::Player(PlayerId(0)));
    assert_eq!(rich(&ctx,"Before \0P0\0 & after \0P0\0"),format!("Before {link} &amp; after {link}"));
    assert!(link.contains("&lt;reader&gt; &amp; friend</a>"));
    let library=ctx.library();
    assert_eq!(library.matches("data-sheet=\"p0\"").count(),1);
    // The life story links the fight, and the fight links its place: both sheets exist.
    assert_eq!(library.matches("data-sheet=\"f0\"").count(),1);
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
    saved.content.population.count=12;saved.world=World::new(&saved.content,1);saved.world.chronicle.clear();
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
/// The verbs one strike offers for a damage share, found the way an author reads the pack.
fn tier_verbs<'a>(saved:&'a SavedRun,strike:&str,tier:usize)->&'a [String] {
    &saved.content.strikes.iter().find(|s|s.name==strike).unwrap().tiers[tier].verbs
}
#[test]
fn blows_use_the_attackers_authored_strike_and_name_weapons_once() {
    let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    let mut battle=recorded_battle(&saved,vec![death]);
    // The fighter lands two sword blows, then a third that drops the monster.
    let player_hit=|exchange,damage,before,after|BattleStep::Hit(BattleHit {exchange,phase:None,attacker:BattleCombatant::Player(PlayerId(0)),target:BattleCombatant::Monster(0),attack:37,defense:12,variance:1000,multiplier:1000,surprise:false,damage,hp_before:before,hp_after:after});
    battle.steps=vec![player_hit(1,3,91,88),player_hit(2,12,88,76),player_hit(3,76,76,0)];
    saved.world.battles.push(battle);
    let sheet=battle_sheet(&saved);
    let log=sheet.split("<div class=\"log\">").nth(1).unwrap();
    let lines:Vec<_>=log.split("<span class=\"line\">").skip(1).map(|line|line.split("</span></span>").next().unwrap()).collect();
    assert_eq!(lines.len(),3);
    // 3 of 91 health is a graze, 12 of 91 a deep cut, and the killing blow uses a finisher.
    assert!(tier_verbs(&saved,"slash",0).iter().any(|verb|lines[0].contains(&format!(" {verb} "))),"{}",lines[0]);
    assert!(tier_verbs(&saved,"slash",2).iter().any(|verb|lines[1].contains(&format!(" {verb} "))),"{}",lines[1]);
    let finishers=&saved.content.strikes.iter().find(|s|s.name=="slash").unwrap().finishers;
    assert!(finishers.iter().any(|verb|lines[2].contains(&format!(" {verb} "))),"{}",lines[2]);
    assert!(!lines.iter().any(|line|line.contains(" hit ")),"no blow falls back to a generic verb");
    assert_eq!(log.matches(" with <span class=\"gear\"").count(),1,"the weapon is named with the first blow only");
    assert!(lines[0].contains(" with <span class=\"gear\""));
}
#[test]
fn monsters_and_boss_patterns_strike_in_their_own_idiom() {
    let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    saved.world.battles.push(recorded_battle(&saved,vec![death]));
    let sheet=battle_sheet(&saved);
    let boar:Vec<_>=saved.content.strikes.iter().find(|s|s.name=="gore").unwrap().tiers.iter().flat_map(|tier|&tier.verbs).chain(&saved.content.strikes.iter().find(|s|s.name=="gore").unwrap().finishers).collect();
    // Monster 0 is a boar: its hits are gores, never sword talk.
    let log=sheet.split("<div class=\"log\">").nth(1).unwrap();
    assert!(boar.iter().any(|verb|log.contains(&format!(" {verb} "))));
    assert!((0..4).all(|tier|!tier_verbs(&saved,"slash",tier).iter().any(|verb|log.contains(&format!(" {verb} ")))));
}
#[test]
fn boss_health_bars_measure_the_phase_pool_not_the_whole_fight() {
    use a2_base::{Permille,ids::PatternId};
    let mut saved=fixture();let attempt=event(&mut saved,"boss-attempt",vec![PlayerId(0)],100);
    let mut battle=recorded_battle(&saved,vec![attempt]);
    battle.enemy=BattleEnemy::Boss {kind:BossId(0),hp:2500};
    battle.steps=vec![BattleStep::Phase {phase:1,pattern:PatternId(0),hp:500,attack:49,targets:1,surprise:false,prepared_pattern:None,prepared_confidence:Some(Permille::new(0))},
        BattleStep::Hit(BattleHit {exchange:1,phase:Some(1),attacker:BattleCombatant::Player(PlayerId(0)),target:BattleCombatant::Boss,attack:100,defense:0,variance:1000,multiplier:1000,surprise:false,damage:100,hp_before:500,hp_after:400})];
    saved.world.battles.push(battle);
    let sheet=battle_sheet(&saved);
    assert!(sheet.contains("style=\"--before:100;--after:80\""),"a phase starts with a full bar: {sheet}");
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
