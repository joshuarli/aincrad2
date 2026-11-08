use super::*;
use super::render as compact_render;
use crate::storage::{RunMeta,RUN_FORMAT};
use a2_analysis::scales;
use a2_content::runtime::ScaleName;
use a2_content::Origin;
use a2_base::{SimTime,ids::FightId};
use a2_sim::bridge::{FightRecord,FightResult};
use a2_sim::{World,state::{ChronicleEvent,EndReason}};

mod board;
mod crime;
mod effects;
mod expedition;
mod economy;
mod injuries;
mod people;
mod livelihood;
mod no_dropdowns;
mod knowledge;
mod ledger;
mod places;
mod redundancy;
mod sheet_text;
mod things;
mod told_threads;
mod ties;
mod timeline;
mod why;
mod whimsy;
mod work_bouts;

fn render(saved:&SavedRun)->String { super::sheets::as_templates(&super::fragments::expand_for_test(&compact_render(saved))) }

/// A real run of the shipped world with two tabs, and its page: the first of sixteen seeds
/// whose first two days leave floor 1 standing and whose sixth leaves floor 2 standing with someone dead, where floor 1's boss is then recorded as
/// fallen to the strongest of the living (the world's own doing of it: the boss's state,
/// the way up, the chronicle), then on through the sixth day with floor 2 open and
/// unfinished. Nothing else of the run is touched.
fn climb()->&'static (SavedRun,String) {
    static CLIMB:std::sync::OnceLock<(SavedRun,String)>=std::sync::OnceLock::new();
    CLIMB.get_or_init(||{
        let content=crate::test_support::content();let (pack,text)=battle();
        let boss=content.floors[0].boss.expect("the first floor has a boss");
        let (seed,first,world)=(1..=16).filter_map(|seed|{
        let mut world=crate::test_support::told_world(content,pack,seed);world.run_until(SimTime(2*1440));
        if world.bosses[boss.index()].fallen.is_some()||world.floors[1].opened.is_some() {return None;}
        let by=world.players.iter().filter(|player|player.is_alive()).max_by_key(|player|(player.body.level,std::cmp::Reverse(player.id))).unwrap().id;
        // A recorded fall requires terminal physiology as well as the chronicle's claim.
        world.bosses[boss.index()].fallen=Some((world.time,by));world.bosses[boss.index()].life=a2_battle::LifeState::Dead;
        world.bosses[boss.index()].hp=0;world.bosses[boss.index()].engaged_by=None;
        // What a boss's fall ends with it: the time it was to recover in, and every company gathered against it.
        world.queue.retain(|_,event|!matches!(event,a2_sim::state::EventKind::BossReset {boss:pending} if *pending==boss));
        let gathered:Vec<_>=world.raids.iter_mut().filter(|raid|raid.boss==boss&&raid.active).map(|raid|{raid.active=false;raid.members.clone()}).collect();
        for member in gathered.into_iter().flatten() {world.players[member.index()].raid=None;}
        world.floors[1].opened=Some(a2_sim::state::Opening {at:world.time,by:Some(by)});
        let id=EventId(u32::try_from(world.chronicle.len()).unwrap());
        world.chronicle.push(ChronicleEvent {id,time:world.time,kind:content.chronicle_kinds.iter().find(|kind|kind.name=="boss-cleared").unwrap().id,actors:vec![by],location:content.bosses[boss.index()].location,reasons:vec![],item:None,commitment:None,value:i32::from(boss.0),expedition:None,fact:None,second:None});
        world.validate_invariants().unwrap();
        let first=crate::storage::FloorSnapshot {floor:1,boss,time:world.time,world:world.clone().into()};
        world.run_until(SimTime(6*1440));
        let second=content.floors[1].boss.expect("the second floor has a boss");
        (world.bosses[second.index()].fallen.is_none()&&world.players.iter().any(|player|!player.is_alive())).then_some((seed,first,world))
        }).next().expect("a seed leaves floor 1 standing for its first two days and floor 2 through its sixth, with someone dead by then");
        let meta=RunMeta {run_mode:a2_sim::barrier::RunMode::Serial,format:RUN_FORMAT,seed,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),battle_fingerprint:a2_sim::world::hex(&world.battle_fp),code:crate::storage::code_identity().unwrap(),players:u32::try_from(world.players.len()).unwrap(),day_cap:6,end_reason:"running".into(),final_hash:a2_sim::world::hex(&world.hash()),elapsed_micros:0,profile:None,floors:Vec::new()};
        let content=world.content.as_ref().clone();let (story,story_program,recognised)=story_runtime(&content,&world);
        let saved=SavedRun {release:crate::test_support::binding(),decisions:Vec::new(),root:"unused".into(),meta,content,battle:pack.clone(),text:text.clone(),codex:a2_content::codex::CodexPack {world_fingerprint:story.world_fingerprint,lore:Default::default()},story,story_program,recognised,world:world.into(),inputs:vec![],floors:vec![first]};
        let html=render(&saved);
        (saved,html)
    })
}

/// An episode folds later events of its last stage into its evidence, past the event
/// that completed it. A floor tab from before those later events must leave the match
/// to later tabs rather than read its evidence against a chronicle that ends earlier.
#[test]
fn a_match_resting_on_events_past_a_tab_is_told_on_later_tabs_only() {
    let (saved, _) = climb();
    let floor_moment = saved.floors[0].world.chronicle.len();
    assert!(floor_moment < saved.world.chronicle.len());
    let last = EventId(u32::try_from(saved.world.chronicle.len() - 1).unwrap());
    // Completed early, resting on the run's last event too.
    let mut crossed = saved.clone();
    let mut doctored = crossed.recognised.matches.iter()
        .find(|matched| matched.evidence.first().is_some_and(|first| first.index() < floor_moment))
        .expect("the run holds a match that begins before the clear").clone();
    doctored.completed = doctored.evidence[0];
    if !doctored.evidence.contains(&last) { doctored.evidence.push(last); }
    let (pattern, completed) = (doctored.pattern, doctored.completed);
    crossed.recognised.matches = vec![doctored];
    let tabs = super::tabs(&crossed);
    for tab in &tabs {
        assert!(tab.saved.recognised.matches.iter().all(|held| held.evidence.iter().chain(std::iter::once(&held.completed)).all(|id| id.index() < tab.saved.world.chronicle.len())), "{} tells only what had happened", tab.key);
    }
    let floor = tabs.iter().find(|tab| tab.key == "floor-1").expect("a floor tab");
    let world = tabs.iter().find(|tab| tab.key == "world").expect("a world tab");
    assert!(!floor.saved.recognised.matches.iter().any(|held| held.pattern == pattern && held.completed == completed));
    assert!(world.saved.recognised.matches.iter().any(|held| held.pattern == pattern && held.completed == completed));
}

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
fn story_runtime(content:&a2_content::Content,world:&World)->(a2_story::StoryPack,a2_story::Program,a2_analysis::stories::Recognised) {
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let story=a2_cardinal::story::compile(&root,&[],content).unwrap();
    let program=story.program().unwrap();
    let recognised=a2_analysis::stories::Recognised::of(&program,world,content).unwrap();
    (story,program,recognised)
}
fn fixture()->SavedRun {
    static FIXTURE:std::sync::OnceLock<SavedRun>=std::sync::OnceLock::new();
    FIXTURE.get_or_init(make_fixture).clone()
}
fn make_fixture()->SavedRun {
    // A world of the first floor alone: its one floor is the whole of its history, and a
    // test that wants a floor above it writes one of its own.
    let first=crate::test_support::first_floor();
    let mut content=first.content.clone();
    // Six anonymous people: the fixture's fights and sheets are told of whoever the seed deals.
    content.population.count=6;content.population.cast=false;
    let (pack,text)=(&first.battle,&first.text);
    let mut world=crate::test_support::told_world(&content,pack,1);world.chronicle.clear();world.time=SimTime(14400);world.ended=Some(EndReason::Stalled);
    let meta=RunMeta {run_mode:a2_sim::barrier::RunMode::Serial,format:RUN_FORMAT,seed:1,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),battle_fingerprint:a2_sim::world::hex(&world.battle_fp),code:crate::storage::code_identity().unwrap(),players:6,day_cap:10,end_reason:"Stalled".into(),final_hash:a2_sim::world::hex(&world.hash()),elapsed_micros:0,profile:None,floors:Vec::new()};
    let (story,story_program,recognised)=story_runtime(&content,&world);
    SavedRun {release:crate::test_support::binding(),decisions:Vec::new(),root:"unused".into(),meta,content,battle:pack.clone(),text:text.clone(),codex:a2_content::codex::CodexPack {world_fingerprint:story.world_fingerprint,lore:Default::default()},story,story_program,recognised,world:world.into(),inputs:vec![],floors:vec![]}
}

/// The worlds of the floors a corpus run completed, as a saved run keeps them: each as the run stood when its boss fell.
fn floors_completed(world:&World,seed:u64)->Vec<crate::storage::FloorSnapshot> {
    static THEN:std::sync::OnceLock<std::sync::Mutex<BTreeMap<(u64,u32,u32),crate::storage::FloorSnapshot>>>=std::sync::OnceLock::new();
    let cache=THEN.get_or_init(Default::default);
    floors::clears(world,world.content.as_ref()).into_iter().map(|clear|{
        let key=(seed,u32::from(clear.floor),clear.time.0);
        // The lock is not held while the world is played to the clear, so tests that need different floors play theirs side by side.
        // Two that need the same one both play it; the run is the same either way.
        if let Some(kept)=cache.lock().unwrap().get(&key) {return kept.clone();}
        let mut then=crate::test_support::told_world(crate::test_support::content(),&battle().0,seed);
        then.run_until(clear.time);
        let snapshot=crate::storage::FloorSnapshot {floor:clear.floor,boss:clear.boss,time:clear.time,world:then.into()};
        cache.lock().unwrap().entry(key).or_insert(snapshot).clone()
    }).collect()
}
/// Recorded fights from a fixed eight-day corpus, reused without rerunning decisions.
fn corpus(seed:u64)->&'static World {
    static WORLDS:[std::sync::OnceLock<World>;4]=[const {std::sync::OnceLock::new()};4];
    WORLDS[usize::try_from(seed-1).unwrap()].get_or_init(||{
        let mut world=crate::test_support::told_world(crate::test_support::content(),&battle().0,seed);
        world.run_until(SimTime(8*1440));world
    })
}
/// An unchanged native corpus with the packs and metadata its Fame drawing needs.
/// No authored floor fall or replacement belief history is injected into the simulation.
fn fame_fixture()->&'static SavedRun {
    static FAME:std::sync::OnceLock<SavedRun>=std::sync::OnceLock::new();
    FAME.get_or_init(|| {
        let world=corpus(1).clone();world.validate_invariants().unwrap();
        let content=world.content.as_ref().clone();let (pack,text)=battle();
        let meta=RunMeta {run_mode:a2_sim::barrier::RunMode::Serial,
            format:RUN_FORMAT,seed:world.seed,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),
            battle_fingerprint:a2_sim::world::hex(&world.battle_fp),code:crate::storage::code_identity().unwrap(),
            players:u32::try_from(world.players.len()).unwrap(),day_cap:8,
            end_reason:world.ended.as_ref().map_or_else(||"running".into(),|reason|format!("{reason:?}")),
            final_hash:a2_sim::world::hex(&world.hash()),elapsed_micros:0,profile:None,floors:Vec::new(),
        };
        let (story,story_program,recognised)=story_runtime(&content,&world);
        let floors=floors_completed(&world,world.seed);
        SavedRun {release:crate::test_support::binding(),decisions:Vec::new(),root:"unused".into(),meta,content,battle:pack.clone(),text:text.clone(),
            codex:a2_content::codex::CodexPack {world_fingerprint:story.world_fingerprint,lore:Default::default()},
            story,story_program,recognised,world:world.into(),inputs:vec![],floors}
    })
}
/// Reads the run's chronicle for stories again, after a test has written events into it.
/// The events must then be ones a world could record, each with what its kind requires.
fn recognise_again(saved:&mut SavedRun) {saved.recognised=a2_analysis::stories::Recognised::of(&saved.story_program,&saved.world,&saved.content).unwrap();}
fn event(saved:&mut SavedRun,name:&str,actors:Vec<PlayerId>,time:u32)->EventId {
    let id=EventId(saved.world.chronicle.len() as u32);
    saved.world.chronicle.push(ChronicleEvent {id,time:SimTime(time),kind:saved.content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id,actors,location:saved.content.population.start,reasons:vec![],item:None,commitment:None,value:0,expedition:None,fact:None,second:None});id
}
/// An encounter the run kept: the first two players, the first hurt, against two hill wolves.
fn kept_fight(saved:&SavedRun,events:Vec<EventId>)->FightRecord {kept_fight_of(saved,events,9)}
/// The same fight as another episode rolls it. Which blows land, and so which words the
/// telling reaches for, differ by episode.
fn kept_fight_of(saved:&SavedRun,events:Vec<EventId>,episode:u32)->FightRecord {
    use a2_base::ids::{EpisodeId,MonsterId};
    let mut world=saved.world.clone();world.players[0].body.hp=world.players[0].body.hp_max/3;
    // The fight told here is the one two plain bodies fight, whatever sheets this seed dealt them.
    for player in world.players.iter_mut().take(2) {player.sheet.traits.clear();}
    let monster=MonsterId(u16::try_from(saved.content.monsters.iter().position(|monster|monster.name=="Hill Wolf").unwrap()).unwrap());
    let players=vec![PlayerId(0),PlayerId(1)];
    let setup=world.encounter_setup(&players,monster,2,EpisodeId(episode),0);
    let outcome=a2_battle::resolve(&saved.battle,&setup,&mut a2_battle::Doctrine::new(&saved.battle),a2_battle::Recorder::Off);
    FightRecord {boundaries:Vec::new(),id:FightId(0),started:SimTime(100),time:SimTime(100),episode:EpisodeId(episode),encounter_index:0,location:saved.content.population.start,raid:None,monster,count:2,players,setup,boss:None,result:FightResult::Defeated,events,significance:1000,digest:outcome.state_digest,choices:Vec::new(),rewards:Vec::new(),expedition:None}
}
/// An attempt on the floor boss the run kept: the first player alone, beaten.
fn boss_fight(saved:&SavedRun,events:Vec<EventId>)->FightRecord {boss_attempt(saved,BossId(0),events)}
/// An attempt the run kept on the given boss, floor or field: the first player alone, beaten.
fn boss_attempt(saved:&SavedRun,boss:BossId,events:Vec<EventId>)->FightRecord {
    use a2_base::ids::{EpisodeId,MonsterId};
    let players=vec![PlayerId(0)];
    let setup=saved.world.boss_setup(&players,boss,EpisodeId(9),0);
    let outcome=a2_battle::resolve(&saved.battle,&setup,&mut a2_battle::Doctrine::new(&saved.battle),a2_battle::Recorder::Off);
    FightRecord {boundaries:Vec::new(),id:FightId(0),started:SimTime(100),time:SimTime(100),episode:EpisodeId(9),encounter_index:0,location:saved.content.population.start,raid:None,monster:MonsterId(0),count:1,players,setup,boss:Some(boss),result:FightResult::Defeated,events,significance:1000,digest:outcome.state_digest,choices:Vec::new(),rewards:Vec::new(),expedition:None}
}
/// A context that gives everyone the full sheet, as a world of ordinary size does; a test of the
/// brief sheet says otherwise.
fn context(saved:&SavedRun)->Ctx<'_> {
    let scores=history::significance_scores(&saved.world,&saved.content);
    let mut ctx=Ctx::new(saved,Standings::new(saved),std::rc::Rc::new(BiographyIndex::new(&saved.world,&saved.content,&scores)));
    ctx.all_full=true;
    ctx
}
/// The inert template for one sheet, after requesting its mention.
/// One section of a sheet, as the skeleton lays it out: its body, up to where it closes. A section with no heading has none to skip.
fn section_of<'a>(sheet:&'a str,key:&str)->Option<&'a str> {
    let rest=sheet.split(&format!("data-section=\"{key}\"")).nth(1)?;
    let rest=rest.split_once('>')?.1;
    let body=rest.strip_prefix("<h2>").map_or(rest,|after|after.split_once("</h2>").expect("a section's heading closes").1);
    Some(body.split_once("</section>").expect("a section closes").0)
}
/// The words a section is headed by.
fn lead_of<'a>(sheet:&'a str,key:&str)->Option<&'a str> {
    let rest=sheet.split(&format!("data-section=\"{key}\"")).nth(1)?;
    rest.split_once('>')?.1.strip_prefix("<h2>")?.split_once("</h2>").map(|(lead,_)|lead)
}
fn sheet(ctx:&Ctx,target:Ref)->String {
    ctx.mention(target);let library=ctx.library();let key=ctx.key(target);
    sheet_in(&library,&key).to_owned()
}
fn fight_sheet(saved:&SavedRun)->String {sheet(&context(saved),Ref::Fight(FightId(0)))}
fn hydrated_fight_sheet(saved:&SavedRun)->String {
    let ctx=context(saved);let fight=&saved.world.fights[0];
    let deferred=ctx.fight_sheet(fight).body;let legacy=ctx.legacy_fight_sheet(fight).body;
    hydrate_deferred_from_legacy(&deferred,&legacy)
}
fn hydrate_deferred_from_legacy(deferred:&str,legacy:&str)->String {
    let mut rendered=String::new();let mut rest=deferred;
    const START:&str="<m data-deferred-ref=\"";const END:&str="</m>";
    while let Some(at)=rest.find(START) {
        rendered.push_str(&rest[..at]);
        let key_start=at+START.len();let key_end=key_start+rest[key_start..].find('\"').expect("deferred key closes");
        let key=&rest[key_start..key_end];let label_start=key_end+2;
        let label_end=label_start+rest[label_start..].find(END).expect("deferred mention closes");
        let label=&rest[label_start..label_end];let ref_needle=format!("data-ref=\"{key}\"");
        let term_needle=format!("data-term=\"{key}\"");
        let needle=if key.contains('-') {term_needle} else {ref_needle};
        let mut search=0;let mut found=None;
        while let Some(relative)=legacy[search..].find(&needle) {
            let key_at=search+relative;
            let tag_start=legacy[..key_at].rfind("<a ").expect("a reference has an anchor");
            let tag_end=key_at+legacy[key_at..].find('>').expect("a reference anchor closes");
            let content_end=tag_end+1+legacy[tag_end+1..].find("</a>").expect("a reference anchor ends");
            if &legacy[tag_end+1..content_end]==label {found=Some(&legacy[tag_start..content_end+4]);break;}
            search=key_at+needle.len();
        }
        rendered.push_str(found.expect("every deferred reference has its legacy anchor"));
        rest=&rest[label_end+END.len()..];
    }
    rendered.push_str(rest);rendered
}
/// What a fragment says once its links are taken away, so a passage can be read as prose.
/// A link is an entity's or a term's alike.
fn unlinked(html:&str)->String {
    let mut out=String::new();let mut rest=html;
    while let Some(start)=rest.find("<a ") {
        out.push_str(&rest[..start]);
        let end=start+rest[start..].find('>').expect("a link tag closes");
        rest=&rest[end+1..];
    }
    out.push_str(rest);
    // A later mention in the same card is the same words and opens nothing: read as the words.
    let mut out=out.replace("</a>","");
    while let Some(start)=out.find("<span class=\"ref quiet\"").or_else(||out.find("<span class=\"quiet\"")) {
        let end=start+out[start..].find('>').expect("a quiet mention's tag closes");
        let close=end+out[end..].find("</span>").expect("a quiet mention closes");
        out=format!("{}{}{}",&out[..start],&out[end+1..close],&out[close+"</span>".len()..]);
    }
    out
}
/// The parts of a fight sheet: the blow by blow, which is the whole sheet, and the
/// calculations opened inside it.
/// A link as a fighter's card carries it: the name kept inside the link, set apart from the picture the page draws.
fn pictured(link:&str)->String {
    let open=link.find('>').expect("a link has an opening tag")+1;let close=link.rfind("</a>").expect("a link closes");
    format!("{}<span class=\"name\">{}</span>{}",&link[..open],&link[open..close],&link[close..])
}
fn panels(sheet:&str)->(String,String) {
    let calculations=sheet.split("<dl class=\"calc\">").skip(1).map(|calc|calc.split("</dl>").next().unwrap()).collect::<String>();
    // The telling is what follows the summary and the fighters' cards, which add up the same blows in their own way.
    let told=sheet.split("data-battle-sheet").nth(1).unwrap_or(sheet);
    (told.to_owned(),calculations)
}
/// The words of some markup, its tags dropped.
fn without_tags(html:&str)->String {
    let mut out=String::new();let mut inside=false;
    for c in html.chars() {match c {'<'=>inside=true,'>'=>inside=false,_ if !inside=>out.push(c),_=>{}}}
    out
}
fn sheet_in<'a>(html:&'a str,key:&str)->&'a str {
    let own=html.split(&format!("data-sheet=\"{key}\"")).nth(1).expect("the sheet is in the library").split("</template>").next().unwrap();
    // A term folded into another sheet is read where it is kept: under its own head, with its tooltip for its opening line.
    let Some(parent)=own.split(" data-parent=\"").nth(1).map(|rest|rest.split('"').next().unwrap()) else {return own;};
    let (head,_)=own.split_once('>').unwrap();
    Box::leak(format!("{head}>{}",folded_sheet(sheet_in(html,parent),key,own)).into_boxed_str())
}
/// What a folded term would have had for a sheet: its tooltip for an opening line, then the block it is kept in.
/// `own` is the term's own template, which carries the tooltip.
fn folded_sheet(kept:&str,key:&str,own:&str)->String {
    // A term is kept either as a block under its heading or as an entry of a glossary, a name and its gist over its facts.
    let tip=own.split("data-tip=\"").nth(1).map_or("",|rest|rest.split('"').next().unwrap());
    let found=kept.find(&format!("<div class=\"fold\" data-fold=\"{key}\">")).map(|at|(at,false))
        .or_else(||kept.find(&format!("<div class=\"gent\" data-fold=\"{key}\"")).map(|at|(at,true)));
    // A term the sheet it is kept under draws itself (a part of a body, a creature's natural weapon) has no block there:
    // what it says of itself is its tooltip.
    let Some((opening,entry))=found else {
        assert!(own.contains(" data-parent="),"a folded term is held where it is folded");
        return format!("<p class=\"lede\">{tip}</p>");
    };
    let from=opening+kept[opening..].find('>').expect("a block opens")+1;
    let (mut depth,mut end)=(1,from);
    while depth>0 {
        let close=kept[end..].find("</div>").expect("a block closes");
        match kept[end..].find("<div").filter(|open|*open<close) {
            Some(open)=>{depth+=1;end+=open+"<div".len();},
            None=>{depth-=1;end+=close+"</div>".len();},
        }
    }
    let fold=&kept[from..end-"</div>".len()];
    if entry {
        // The entry's head holds its name, its kind and its gist; its facts follow.
        let (head,rest)=fold.split_once("</div>").expect("an entry has a head");
        let gist=head.split("<span class=\"detail gist\">").nth(1).and_then(|gist|gist.strip_suffix("</span>")).unwrap_or("");
        return if gist.is_empty() {format!("<p class=\"lede\">{tip}</p>{rest}")} else {format!("<p class=\"lede\">{gist}</p>{rest}")};
    }
    let body=fold.split_once("</h4>").map_or(fold,|(_,rest)|rest);
    // A term whose opening line carries links keeps it in the block; the others have it in the tooltip alone.
    if body.starts_with("<p class=\"lede\">") {body.to_owned()} else {format!("<p class=\"lede\">{tip}</p>{body}")}
}
/// The tooltip text an entry's template carries; a term carries none, for its tooltip is the sheet's opening line.
fn tip_of<'a>(library:&'a str,key:&str)->&'a str {
    sheet_in(library,key).split("data-tip=\"").nth(1).expect("an entry carries its tooltip").split('"').next().unwrap()
}
/// What hovering over a mention of an entry says, as plain text.
fn tooltip(library:&str,key:&str)->String {
    let carried=tip_of(library,key);
    if !carried.is_empty() {return carried.to_owned();}
    let sheet=sheet_in(library,key);
    unlinked(sheet.split_once("<p class=\"lede\">").expect("an entry without tooltip text opens with a lede").1.split("</p>").next().unwrap())
}
/// An attempt on the floor boss by three of the eleventh level that they win: far enough
/// to have seen everything he does, his guard's arrival included.
fn won_boss_fight(saved:&mut SavedRun)->a2_battle::Outcome {
    use a2_base::ids::{EpisodeId,MonsterId};
    let attempt=event(saved,"boss-attempt",vec![PlayerId(0),PlayerId(1),PlayerId(2)],100);
    let players=vec![PlayerId(0),PlayerId(1),PlayerId(2)];
    for player in &players {let body=&mut saved.world.players[player.index()].body;body.level=11;}
    let nodachi=a2_battle::EquipmentId(saved.battle.equipment.iter().position(|equipment|equipment.name=="lord-nodachi").unwrap() as u16);
    let (setup,outcome)=(0..200).find_map(|episode|{
        let setup=saved.world.boss_setup(&players,BossId(0),EpisodeId(episode),0);
        let outcome=a2_battle::resolve(&saved.battle,&setup,&mut a2_battle::Doctrine::new(&saved.battle),a2_battle::Recorder::Log);
        let drawn=outcome.log.events.iter().any(|event|matches!(event.kind,a2_battle::EventKind::WeaponDrawn {actor:a2_battle::ActorId(3),equipment,..} if equipment==nodachi));
        (!outcome.carryover[3].alive&&drawn).then_some((setup,outcome))
    }).expect("three of the eleventh level beat him after his last-quarter weapon draw in some attempt");
    saved.world.fights.push(FightRecord {boundaries:Vec::new(),id:FightId(0),started:SimTime(100),time:SimTime(100),episode:EpisodeId(9),encounter_index:0,location:saved.content.population.start,raid:None,monster:MonsterId(0),count:1,players,setup,boss:Some(BossId(0)),result:FightResult::Won,events:vec![attempt],significance:1000,digest:outcome.state_digest,choices:Vec::new(),rewards:Vec::new(),expedition:None});
    outcome
}

/// Someone downed by one creature's blow who then bleeds out from another's wound was felled by the first blow: the
/// death that follows credits the wound's maker, but it is no blow, so it is not the last one.
#[test]
fn the_last_blow_is_the_one_that_felled_not_the_bleeding_out_that_followed() {
    use a2_battle::{ActorId,ChannelId,Event,EventId,EventKind};
    let event=|id:u32,kind|Event {id:EventId(id),tick:937,cause:None,kind};
    let (victim,wounder,felling)=(ActorId(0),ActorId(2),ActorId(4));
    let downed=event(1,EventKind::Downed {actor:victim,by:Some(felling)});
    let died=event(2,EventKind::Died {actor:victim,by:Some(wounder)});
    assert_eq!(super::fight::last_blow(&[downed.clone(),died.clone()]),Some(felling),"a death after going down is the wound bleeding out");
    let finishing=event(3,EventKind::DamageApplied {target:victim,by:Some(wounder),part:None,channel:ChannelId(0),amount:3,vitality:3});
    assert_eq!(super::fight::last_blow(&[downed,finishing,died]),Some(wounder),"a blow struck after going down, then death, is the last blow");
}

/// A reserve the script would bring in only if a condition held, which the fight never met, is on
/// the record as an entrant but never took part: the fighters are those the fight carried out.
#[test]
fn a_reserve_the_fight_never_called_in_is_not_among_its_fighters() {
    use a2_battle::expr::Predicate;use a2_battle::{ScriptAction,ScriptStep,ScriptWhen};
    let mut saved=fixture();
    won_boss_fight(&mut saved);
    let fight=&mut saved.world.fights[0];
    let (template,after)=fight.setup.script.iter().find_map(|step|match &step.action {ScriptAction::Spawn(combatant)=>Some(((**combatant).clone(),step.when.clone())),_=>None}).expect("the boss calls in a guard");
    let ScriptWhen::Once(watched,_)=after else {panic!("the guard comes in on a condition")};
    let last=a2_analysis::fights::entrants(fight).map(|combatant|combatant.id.0).max().unwrap();
    let reserve=a2_battle::CombatantSetup {id:a2_battle::ActorId(last+1),..template};
    let reserve_id=reserve.id;
    fight.setup.script.push(ScriptStep {when:ScriptWhen::Once(watched,Predicate::Not(Box::new(Predicate::True))),action:ScriptAction::Spawn(Box::new(reserve))});
    let outcome=a2_analysis::fights::replay(&saved.battle,fight);
    assert!(outcome.carryover.iter().all(|carry|carry.actor!=reserve_id),"the reserve never entered the fight");
    saved.world.fights[0].digest=outcome.state_digest;
    let fight=&saved.world.fights[0];
    let rows=super::fight::tally(&saved.battle,fight,&outcome);
    assert_eq!(rows.len(),outcome.carryover.len());
    let sheet=fight_sheet(&saved);
    let roster=sheet.split("data-roster").nth(1).unwrap().split("data-battle-sheet").next().unwrap();
    assert_eq!(roster.matches("data-actor=\"").count(),rows.len());
    assert!(!roster.contains(&format!("data-actor=\"{}\"",reserve_id.0)));
}

#[test]
fn a_fatal_fight_sheet_is_told_from_the_record_and_escapes_every_name() {
    let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    saved.content.names[saved.world.players[0].name.index()]="<fighter & friend>".into();
    let weapon=saved.world.players[0].weapon.unwrap();let kind=saved.world.items[weapon.index()].kind;
    saved.content.items[kind.index()].name="<old & blade>".into();
    let pushed_fight=kept_fight(&saved,vec![death]);saved.world.fights.push(pushed_fight);
    saved.content.monsters[saved.world.fights[0].monster.index()].name="<enemy & teeth>".into();
    let html=render(&saved);
    assert!(html.contains("Fatal battle"));
    assert!(html.contains("data-kind=\"battle\" data-result=\"defeated\""));
    assert_eq!(html.matches("data-sheet=\"e0\"").count(),1,"one sheet per fight, however often it is mentioned");
    let sheet=fight_sheet(&saved);
    assert!(!sheet.contains("Defeated</span>"),"the sheet names no result as a pill");
    let monster=Ref::Monster(saved.world.fights[0].monster);
    assert!(sheet.contains("Against &lt;enemy &amp; Teeth&gt; ×2"),"the title names the enemy, escaped");
    assert!(sheet.contains(&format!("against two <a class=\"ref\" data-ref=\"{0}\" data-kind=\"monster\">hill wolves</a>",monster.key())),"the creature faced is a link");
    assert!(sheet.contains("&lt;fighter &amp; friend&gt;"));assert!(!html.contains("<fighter & friend>"));
    assert!(!sheet.contains("Carried"),"what a fighter carried is not a fact of the fight: {sheet}");
    assert!(!sheet.contains("Entered with"),"no one here carried a condition into the fight");
    // The telling is the narrator's, from the fight resolved again.
    let told=sheet.split("data-battle-sheet").nth(1).expect("the narrated fragment is embedded");
    assert!(told.contains("&lt;fighter &amp; friend&gt;"),"the narrator is given the world's names, escaped");
    assert!(told.contains("hill wol"),"what they fought is called by its kind");
    assert!(!told.contains('{')&&!told.contains('}'));
}
#[test]
fn a_fight_sheet_switches_tiers_and_keeps_each_calculation_inside_its_blow() {
    let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    let pushed_fight=kept_fight(&saved,vec![death]);saved.world.fights.push(pushed_fight);
    let sheet=fight_sheet(&saved);
    assert_eq!(sheet.matches("data-battle-sheet").count(),1);
    assert!(!sheet.contains("<button"),"the sheet has no tiers to switch between");
    let full=sheet.as_str();
    assert!(full.matches("<details class=\"hit\"").count()>=2,"blows carry their calculation under them");
    assert_eq!(full.matches("<details class=\"hit\"").count(),full.matches("<dl class=\"calc\">").count(),"every blow carries its own calculation and nothing else does");
    assert_eq!(full.matches("<details class=\"hit\" open>").count(),1,"the calculation of the blow that brought the last one down is the one left open");
    assert!(full.contains("<section class=\"round\"><h3>")&&full.contains("<ol class=\"log\">"),"the log is in rounds");
    assert!(!unlinked(full).contains("<h4>Exchange "),"the tick-spaced log is one continuous timeline");
    assert!(!sheet.contains("recorded event #"));
}

#[test]
fn deferred_fight_references_expand_to_the_legacy_html_byte_for_byte() {
    let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    let pushed_fight=kept_fight(&saved,vec![death]);saved.world.fights.push(pushed_fight);
    let fight=&saved.world.fights[0];
    let deferred=context(&saved).fight_sheet(fight).body;
    let legacy=context(&saved).legacy_fight_sheet(fight).body;
    assert!(deferred.contains("<m data-deferred-ref="),"entity links in calculations are represented by keyed markers");
    assert!(!legacy.contains("<m data-deferred-ref="));
    assert_eq!(hydrate_deferred_from_legacy(&deferred,&legacy),legacy,"expanding every keyed marker restores the complete legacy fight sheet byte-for-byte");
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
    assert!(!sheet.contains("Victory</span>"),"the sheet names no result as a pill");assert!(sheet.contains(note));
    fight.result=FightResult::Defeated;saved.world.fights[0]=fight;assert!(!fight_sheet(&saved).contains(note));
}
#[test]
fn fight_labels_use_death_event_ids_and_preserve_boss_and_raid_priority() {
    let mut saved=fixture();event(&mut saved,"death",vec![PlayerId(0)],100);
    saved.world.chronicle.last_mut().unwrap().id=EventId(903);
    let mut fight=kept_fight(&saved,vec![EventId(903)]);
    assert_eq!(super::fight::label(&context(&saved),&fight),"Fatal battle");
    fight.events=vec![EventId(0)];
    assert_eq!(super::fight::label(&context(&saved),&fight),"Hard battle");
    fight.events=vec![EventId(903)];fight.boss=Some(BossId(0));
    assert_eq!(super::fight::label(&context(&saved),&fight),"Boss battle");
    fight.raid=Some(a2_base::ids::RaidId(0));
    assert_eq!(super::fight::label(&context(&saved),&fight),"Raid battle");
}

#[test]
fn fight_chips_use_explicit_event_ids_and_deduplicate_each_fight() {
    let mut saved=fixture();
    let pushed_fight=boss_fight(&saved,vec![EventId(901),EventId(902)]);saved.world.fights.push(pushed_fight);
    let mut hunt=kept_fight(&saved,vec![EventId(903)]);hunt.id=FightId(1);saved.world.fights.push(hunt);
    let ctx=context(&saved);
    assert_eq!(ctx.fights(&[EventId(901),EventId(902),EventId(901)],&mut BTreeSet::new()).matches("class=\"chip\"").count(),1);
    assert_eq!(ctx.fights(&[EventId(901),EventId(903)],&mut BTreeSet::new()).matches("class=\"chip\"").count(),2,"a boss attempt and a kept encounter are separate fights");
    assert!(ctx.fights(&[EventId(903)],&mut BTreeSet::new()).contains("data-ref=\"e1\""));
    assert!(ctx.fights(&[EventId(0)],&mut BTreeSet::new()).is_empty());
    assert!(ctx.fights(&[EventId(u32::MAX)],&mut BTreeSet::new()).is_empty());
    let chips=ctx.fights(&[EventId(903),EventId(902),EventId(901),EventId(903)],&mut BTreeSet::new());
    assert!(chips.find("data-ref=\"e0\"").unwrap()<chips.find("data-ref=\"e1\"").unwrap(),"fight chips follow recorded fight order regardless of evidence order");
    let mut shown=BTreeSet::new();
    assert!(!ctx.fights(&[EventId(902)],&mut shown).is_empty());
    assert!(ctx.fights(&[EventId(901)],&mut shown).is_empty(),"a fight already shown is not repeated");
    assert!(ctx.library().contains("data-battle-sheet"),"a fight that was linked has its sheet");
}
/// Chips stand side by side by the page's layout, but their words are also read as text (copied, searched, read aloud),
/// where they must not run into one another.
#[test]
fn two_chips_in_a_row_are_separated_in_the_text_as_well_as_by_the_layout() {
    let mut saved=fixture();
    let pushed_fight=boss_fight(&saved,vec![EventId(901)]);saved.world.fights.push(pushed_fight);
    let mut hunt=kept_fight(&saved,vec![EventId(903)]);hunt.id=FightId(1);saved.world.fights.push(hunt);
    let ctx=context(&saved);
    let chips=ctx.fights(&[EventId(901),EventId(903)],&mut BTreeSet::new());
    assert_eq!(chips.matches("class=\"chip\"").count(),2);
    let second=chips.match_indices("class=\"chip\"").nth(1).unwrap().0;
    let opening=chips[..second].rfind("<a ").expect("a chip is a link");
    assert!(chips[..opening].ends_with("</a> "),"a space between the chips: {chips}");
}
/// A chronicle event of a named kind about something its value names, where it happened.
fn work_event(saved:&mut SavedRun,name:&str,actors:Vec<PlayerId>,time:u32,value:i32,location:LocationId)->EventId {
    let id=event(saved,name,actors,time);
    let recorded=saved.world.chronicle.last_mut().unwrap();recorded.value=value;recorded.location=location;id
}
#[test]
fn a_rare_work_is_listed_with_its_sheet_and_a_common_one_is_left_to_the_tallies() {
    let mut saved=fixture();let start=saved.content.population.start;
    let chest=saved.content.chests[0].clone();
    let opened=work_event(&mut saved,"chest-opened",vec![PlayerId(2)],3000,i32::from(chest.id.0),chest.location);
    saved.world.chests[chest.id.index()].opened_by=Some(PlayerId(2));
    // Thirty practice bouts among six people are nobody's news.
    for bout in 0..30 {work_event(&mut saved,"spar",vec![PlayerId(bout%6),PlayerId((bout+1)%6)],3100+bout,1,start);}
    let ctx=context(&saved);
    // The list is one row for the work: a link to its sheet, and its day.
    let rows=ctx.shelf_rows(works::Shelf::Events,|_|true,|_|true);
    let listed=format!("{rows:?}");
    assert_eq!(rows.iter().map(|(_,rows)|rows.len()).sum::<usize>(),1,"one work is notable: {listed}");
    assert!(listed.contains(&format!("data-ref=\"w{}\" data-kind=\"work\" data-field=\"finds\"",opened.0))&&listed.contains("'day': 2")&&!listed.contains("practice bout"),"{listed}");
    assert!(ctx.shelf_rows(works::Shelf::Events,|time|time.0<3000,|_|true).is_empty(),"a stretch with nothing notable has no list");
    let library=ctx.library();let sheet=sheet_in(&library,&format!("w{}",opened.0));
    // Who and where are in the opening line, which says them with their links: a row would say them again.
    assert!(!sheet.contains("<dt>Who</dt>")&&!sheet.contains("<dt>Where</dt>"),"{sheet}");
    assert!(sheet.contains("<p class=\"lede\"><a class=\"ref\" data-ref=\"p2\"")&&sheet.contains("data-ref=\"l4\""),"{sheet}");
    for said in ["<dt>When</dt><dd>Day 2, 20:00</dd>","<dt>How rare</dt><dd>The only one in this world</dd>","<span class=\"detail\">What it held</span>",&format!("<span>1 of {} in this world at the end of the run</span>",saved.content.chests.len())] {
        assert!(sheet.contains(said),"{said}: {sheet}");
    }
    assert!(sheet.contains("data-kind=\"work\"")&&sheet.contains("data-field=\"finds\""));
    assert!(tip_of(&library,&format!("w{}",opened.0)).starts_with("Day 2 · "));
    // A person's sheet tells their life and what they hold and leaves works to the tab's own list of them and to their own
    // sheets, so a work is on it neither as a chip nor under a Notable events section.
    let finder_sheet=sheet_in(&library,"p2");
    assert_eq!(finder_sheet.matches(&format!("<a class=\"chip work\" data-ref=\"w{}\"",opened.0)).count(),0,"{finder_sheet}");
    assert!(!finder_sheet.contains("<h3>Notable events</h3>"),"a section with nothing left to offer is not written");
    assert!(!sheet_in(&library,"p1").contains("<h3>Notable events</h3>"));
    // The page lists it after its chapters and names the section in its guide.
    let scores=history::significance_scores(&saved.world,&saved.content);
    let page=one_tab(&saved,&[],&scores);
    assert!(page.contains("<section id=\"records\" class=\"records-ledger\">")&&page.contains("<h2>Notable events</h2>")&&page.contains("<a href=\"#section-records\" data-chapter=\"records\">Records</a>"),"the list is part of the Records destination");
}

#[test]
fn a_direct_boss_reward_is_told_as_an_award() {
    let saved=fixture();
    let ctx=context(&saved);
    let boss=saved.content.bosses[0].id;
    let told=ctx.origin(Origin::BossReward(boss));
    assert!(told.contains("awarded by") && told.contains(&format!("data-ref=\"b{}\"",boss.0)),"{told}");
}

#[test]
fn a_work_is_listed_in_the_tab_of_the_stretch_it_happened_in() {
    let (mut saved,first,_)=two_floors();
    // The second floor never fell: the run stopped on it, and a chest was opened there on day 8.
    saved.world.chronicle.pop();saved.world.ended=Some(EndReason::Stalled);
    let chest=saved.content.chests[0].clone();
    let opened=work_event(&mut saved,"chest-opened",vec![PlayerId(1)],8*1440,i32::from(chest.id.0),chest.location);
    saved.floors=vec![first];
    let html=render(&saved);
    // A floor's tab names its sections under its own name; the world's stand bare.
    let (guide,story)=tab_panels(&html,"world");
    assert!(story.contains("<section id=\"records\" class=\"records-ledger\">")&&story.contains("<h2>Notable events</h2>")&&story.contains(&format!("data-ref=\"w{}\"",opened.0)));
    assert!(guide.contains("<a href=\"#section-records\" data-chapter=\"records\">Records</a>"),"the list is part of the Records destination");
    let (guide,story)=tab_panels(&html,"floor-2");
    assert!(!story.contains("<h2>Notable events</h2>")&&!story.contains("<h2>Outings that stood out</h2>")&&!guide.contains("data-chapter=\"floor-2/events\"")&&!guide.contains("data-chapter=\"floor-2/expeditions\""),"a floor's front page has no heading for notable stories");
    let (guide,story)=tab_panels(&html,"floor-1");
    assert!(!story.contains("<h2>Notable events</h2>")&&!guide.contains("Notable events"),"nothing notable had happened when floor 1 fell");
    let key=format!("w{}",opened.0);
    let serving:Vec<_>=templates(&html).into_iter().filter(|(known,_,_)|*known==key).map(|(_,serves,_)|serves).collect();
    assert_eq!(serving.len(),1,"the sheet is stored once, whatever tabs open it");
    assert!(entry_in(&html,"floor-2",&key).contains("<dt>When</dt><dd>Day 8, "));
}
#[test]
fn a_work_sheet_gives_the_rule_and_the_figures_the_work_came_by() {
    let mut saved=fixture();let content=saved.content.clone();let start=content.population.start;
    // A trophy from a real water: the fish its table gives first.
    let water=&content.waters[0];let line=&water.catches[0];
    let trophy=work_event(&mut saved,"trophy-catch",vec![PlayerId(1)],2000,i32::from(line.fish.0),water.location);
    let broken=content.leisure.broken.as_ref().unwrap();
    let broke=work_event(&mut saved,"nerve-broken",vec![PlayerId(3)],3000,i32::from(broken.at)+7,start);
    work_event(&mut saved,"outing-kept",vec![PlayerId(3),PlayerId(4)],4000,0,start);
    work_event(&mut saved,"nerve-mended",vec![PlayerId(3)],3000+4*1440,12,start);
    let ctx=context(&saved);
    let fish=sheet(&ctx,Ref::Work(trophy));
    for said in [format!("fishing {} or better",line.min_proficiency),format!("one better for each {} of fishing past {}",content.angling.grade_step,line.min_proficiency),format!("fished in {} at the end of the run",water.name),"<span class=\"detail\">The fish</span>".to_owned()] {
        assert!(unlinked(&fish).contains(&said),"{said}: {fish}");
    }
    let nerve=sheet(&ctx,Ref::Work(broke));let read=unlinked(&nerve);
    assert!(read.contains(&format!("stress at {}; a nerve breaks at {}",broken.at+7,broken.at)),"{read}");
    assert!(read.contains("<span>an outing kept</span><span class=\"detail\">What was done about it</span>"),"{read}");
    assert!(read.contains("<span>mended on day 6, 4 days later, at stress 12</span><span class=\"detail\">How it ended</span>"),"{read}");
    // The mending is the same story and is told there, not as a work of its own.
    assert!(read.contains("<h2>The rest of it</h2>")&&read.contains("found their nerve again"));
}
/// Every figure of the page sets its thousands apart, a price told in a chronicle sentence among them.
#[test]
fn a_price_in_a_told_event_sets_its_thousands_apart() {
    let mut saved=fixture();
    let id=event(&mut saved,"buy",vec![PlayerId(0)],0);
    saved.world.chronicle[id.index()].value=1203;
    let ctx=context(&saved);
    let said=unlinked(&ctx.told_event(&saved.world.chronicle[id.index()]));
    assert!(said.contains("paid 1,203 col for"),"{said}");
}
/// A boss's advised power and a remedy's lasting condition are figures like any other: thousands set apart.
#[test]
fn a_boss_power_and_a_condition_length_set_their_thousands_apart() {
    let mut saved=fixture();
    saved.content.bosses[0].recommended_power=3000;
    let boss=saved.content.bosses[0].id;
    let said=sheet(&context(&saved),Ref::Boss(boss));
    assert!(said.contains("advised power 3,000")&&!said.contains("advised power 3000"),"{said}");
    assert!(said.contains("<dt>Advised power</dt><dd>3,000</dd>"),"the sheet's own figure is grouped too: {said}");
    let remedy=saved.content.remedies.iter().find(|remedy|remedy.condition.is_some()).expect("the shipped shelf has a remedy that leaves a condition").clone();
    let condition=remedy.condition.expect("it leaves one");
    saved.content.conditions[condition.index()].lasts_minutes=1440;
    let kind=remedy.item;
    saved.world.players[0].inventory.insert(kind,1);
    let said=unlinked(sheet(&context(&saved),Ref::Kind(kind)).as_str());
    assert!(said.contains("(1,440 minutes)"),"{said}");
}

#[test]
fn a_boss_sheet_names_each_reinforcement_species_and_its_count() {
    let mut saved=fixture();
    let boss=saved.content.bosses[0].id;
    let species:Vec<_>=saved.world.links.monsters.iter().filter_map(|species|*species).take(2).collect();
    assert_eq!(species.len(),2);
    let mapping=saved.world.links.bosses[boss.index()].expect("the first floor boss has a battle mapping");
    let phase=&mut saved.battle.bridge.as_mut().expect("the battle pack has boss rules").bosses[usize::from(mapping)].phases[0];
    phase.reinforcements=vec![
        a2_battle::pack::BossReinforcement {species:species[0],count:2,per_raiders:0},
        a2_battle::pack::BossReinforcement {species:species[1],count:1,per_raiders:3},
    ];
    let sheet=sheet(&context(&saved),Ref::Boss(boss));
    for species in species {
        let key=Ref::Term(Term::Rule(a2_analysis::told::Rule::Species(species))).key();
        assert!(sheet.contains(&format!("data-term=\"{key}\"")),"reinforcement species {species:?} is linked: {sheet}");
    }
    assert!(sheet.contains("×2")&&sheet.contains("for every 3 raiders"),"counts and scaling are shown: {sheet}");
}
#[test]
fn a_fact_in_a_chronicle_keeps_the_telling_words_and_links_each_named_argument() {
    let mut saved=fixture();
    let place=saved.content.population.start;
    let id=event(&mut saved,"fact-sold",vec![PlayerId(0),PlayerId(1)],0);
    let recorded=&mut saved.world.chronicle[id.index()];
    recorded.fact=Some(a2_sim::state::FactKey {kind:saved.content.runtime.fact(a2_content::runtime::FactName::LocationExists).unwrap(),a:u32::from(place.0),b:0});
    recorded.value=340;
    let ctx=context(&saved);
    let recorded=&saved.world.chronicle[id.index()];
    let linked=ctx.told_event(recorded);
    assert_eq!(unlinked(&linked),escape(&a2_analysis::history::sentence(&saved.world,recorded,&[])));
    assert!(linked.contains(&ctx.mention(Ref::Location(place))),"{linked}");
    for actor in &recorded.actors {assert!(linked.contains(&ctx.mention(Ref::Player(*actor))),"{linked}");}
}
#[test]
fn linked_grief_uses_the_record_to_distinguish_standing_over_the_dead_from_hearing_later() {
    let mut base=fixture();let place=base.content.population.start;
    let death=event(&mut base,"death",vec![PlayerId(1)],1000);
    base.world.players[1].life=a2_sim::state::Life::Dead {at:SimTime(1000),event:death};
    let elsewhere=base.content.locations.iter().find(|location|location.id!=place).unwrap().id;
    for (minute,location) in [(1030,place),(1200,place),(1030,elsewhere)] {
        let mut saved=base.clone();let id=event(&mut saved,"grief",vec![PlayerId(0),PlayerId(1)],minute);
        saved.world.chronicle[id.index()].location=location;
        let ctx=context(&saved);let recorded=&saved.world.chronicle[id.index()];let linked=ctx.told_event(recorded);
        assert_eq!(unlinked(&linked),escape(&a2_analysis::history::sentence(&saved.world,recorded,&[])),"minute {minute} location {}",location.0);
        for actor in &recorded.actors {assert!(linked.contains(&ctx.mention(Ref::Player(*actor))),"{linked}");}
    }
}
#[test]
fn a_work_is_told_in_the_chronicles_own_words_with_what_it_names_as_links() {
    let content=crate::test_support::content();let (pack,text)=battle();
    let mut told=0;
    for seed in [1,2] {
        let world=corpus(seed).clone();let (story,story_program,recognised)=story_runtime(&content,&world);
        let run=SavedRun {release:crate::test_support::binding(),decisions:Vec::new(),root:"unused".into(),meta:fixture().meta,content:content.clone(),battle:pack.clone(),text:text.clone(),codex:a2_content::codex::CodexPack {world_fingerprint:story.world_fingerprint,lore:Default::default()},story,story_program,recognised,world:world.into(),inputs:vec![],floors:vec![]};
        let ctx=context(&run);
        for work in a2_analysis::works::notable(&run.world,&run.content) {
            for id in std::iter::once(work.event).chain(work.story.iter().copied()) {
                let recorded=&run.world.chronicle[id.index()];
                // A death in another story is said plainly, and a trade by what it came to.
                if matches!(run.content.chronicle_kinds[recorded.kind.index()].name.as_str(),"death"|"fair-trade") {continue;}
                let plain=escape(&history::sentence(&run.world,recorded,&[])).replace(" ()","");
                let linked=ctx.told_event(recorded);
                // The page and the plain history sentence set thousands apart alike.
                assert_eq!(unlinked(&linked),plain,"seed {seed} event {}",id.0);
                assert!(recorded.actors.is_empty()||linked.contains("data-kind=\"player\""),"{linked}");
                told+=1;
            }
            // Every sheet a real run asks for can be written.
            ctx.mention(Ref::Work(work.event));
        }
        assert!(ctx.library().contains("data-kind=\"work\""));
    }
    assert!(told>20,"two eight-day runs tell only {told} events of notable works");
}
#[test]
fn boss_and_raid_attempts_are_labelled_and_linked_from_lives_and_chapters() {
    use a2_base::ids::RaidId;
    for raid in [None,Some(RaidId(0))] {
        let mut saved=fixture();let attempt=event(&mut saved,"boss-attempt",vec![PlayerId(0)],100);
        let mut fight=boss_fight(&saved,vec![attempt]);fight.raid=raid;fight.result=FightResult::Fled;
        saved.world.fights.push(fight);let html=render(&saved);
        let label=if raid.is_some() {"Raid battle"} else {"Boss battle"};
        assert!(html.contains(&format!("{label} · "))&&html.contains(" · Retreated</a>"),"the chip says what kind of fight it was, against what, and how it ended");
        let sheet=fight_sheet(&saved);
        assert!(sheet.contains("data-title=\"Against Illfang the Kobold Lord\"")&&!sheet.contains("Kobold Lord ×"),"a boss is named, not counted: {sheet}");
        let story=html.split("<template").next().unwrap();
        assert!(story.contains(&format!("data-ref=\"{}\"",Ref::Fight(FightId(0)).key())),"the chapters keep a link to the boss fight");
        assert!(!sheet_in(&html,"p0").contains("class=\"chip\""),"a person's life leaves the fights to the battle sheets and the hunts");
    }
}
#[test]
fn a_fight_roster_omits_a_planned_summon_that_never_entered() {
    use a2_battle::{ActorId,EventKind,Recorder,ScriptAction,ScriptStep,ScriptWhen};
    let mut saved=fixture();let mut fight=kept_fight(&saved,Vec::new());
    let mut late=fight.setup.combatants.last().unwrap().clone();
    late.id=ActorId(fight.setup.combatants.iter().map(|actor|actor.id.0).max().unwrap().checked_add(1).unwrap());
    let late_id=late.id;
    fight.setup.script.push(ScriptStep {when:ScriptWhen::At(fight.setup.limits.max_ticks.checked_add(1).unwrap()),action:ScriptAction::Spawn(Box::new(late))});
    let outcome=a2_battle::resolve(&saved.battle,&fight.setup,&mut a2_battle::Doctrine::new(&saved.battle),Recorder::Full);
    assert!(!outcome.carryover.iter().any(|carry|carry.actor==late_id));
    assert!(!outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::Summoned {actor,..} if actor==late_id)),"the planned arrival never occurred");
    fight.digest=outcome.state_digest;saved.world.fights.push(fight);
    let fight=&saved.world.fights[0];let ctx=context(&saved);
    let roster=ctx.fight_sheet(fight).body;
    assert_eq!(roster.matches("data-actor=\"").count(),outcome.carryover.len());
    assert!(!roster.contains(&format!("data-actor=\"{}\"",late_id.0)));
    let rows=super::fight::tally(&saved.battle,fight,&outcome);
    for (row,carry) in rows.iter().zip(&outcome.carryover) {assert_eq!((row.actor,row.start,row.end,row.max,row.state,row.kills),(carry.actor,carry.vitality_start,carry.vitality,carry.vitality_max,carry.status,carry.kills));}
    let dossier=a2_analysis::fights::DossierIndex::new(&saved.world,&saved.content).dossier(fight);
    let reading=a2_battle_text::Reading::new(a2_battle_text::Source {pack:&saved.battle,text:&saved.text,setup:&fight.setup,dossier:&dossier,log:&outcome.log,trace:outcome.trace.as_ref()});
    assert_eq!(reading.source.entrants().count(),outcome.carryover.len(),"narration uses actual entrants too");
    assert!(reading.source.entrant(late_id).is_none());
    let mut incomplete=outcome.clone();let missing=fight.setup.combatants[0].id;incomplete.carryover.retain(|carry|carry.actor!=missing);
    assert!(std::panic::catch_unwind(||super::fight::tally(&saved.battle,fight,&incomplete)).is_err(),"missing statistics for an actual entrant remain an integrity failure");
}

/// The figure of a fight draws each move the log numbers once, and the caption under a line that told the tide is gone.
#[test]
fn a_fights_moves_are_drawn_once_as_a_figure_numbered_as_the_log_numbers_them() {
    let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    let pushed_fight=kept_fight(&saved,vec![death]);saved.world.fights.push(pushed_fight);
    let sheet=fight_sheet(&saved);
    let figure=sheet.split("<figure class=\"figure fight-overview\">").nth(1).expect("the fight is drawn as a figure").split("</figure>").next().unwrap();
    let (told,_)=panels(&sheet);
    let moves=told.matches("<span class=\"n us\">").count()+told.matches("<span class=\"n them\">").count();
    assert!(moves>0,"the fight has moves: {told}");
    assert_eq!(figure.matches("<rect class=\"bar").count()+figure.matches("<circle").count(),moves,"a column for each move, a bar or a hollow dot for a miss");
    assert!(figure.contains("Damage of each move, the party up and the"));
    assert!(!told.contains("The tide turned")&&!told.contains("class=\"tide\""),"the tide is the figure's, not a line under a move");
    assert!(!told.contains("Opening"),"what they carried in is on the card: {told}");
}

#[test]
fn a_boss_fight_sheet_tells_the_turns_the_fight_took() {
    let mut saved=fixture();won_boss_fight(&mut saved);
    let linked=hydrated_fight_sheet(&saved);let sheet=unlinked(&linked);
    let told=|any:&[&str]|any.iter().any(|words|sheet.contains(words));
    assert!(sheet.contains("the Kobold Lord")&&!sheet.contains("the illfang"),"the telling calls him what people call him");
    assert!(told(&["backed to the middle of the room","gave ground for the first time","drew back, covered up"]),"past half he holds back, and the sheet says so");
    assert!(told(&["came through it at a run","with its poleaxe leveled","Armor rang on stone"]),"his sentinel is seen arriving");
    assert!(told(&["It was no longer the company against one","did not mean to finish this alone","what the stories meant by the lord"]),"and what its coming means is said");
    let fight=&saved.world.fights[0];
    let outcome=a2_analysis::fights::replay(&saved.battle,fight);
    let nodachi=a2_battle::EquipmentId(saved.battle.equipment.iter().position(|equipment|equipment.name=="lord-nodachi").unwrap() as u16);
    assert!(outcome.log.events.iter().any(|event|matches!(event.kind,a2_battle::EventKind::WeaponDrawn {actor:a2_battle::ActorId(3),equipment,..} if equipment==nodachi)),"the fixture reaches the lord's last-quarter weapon draw");
    assert!(told(&["drew the long blade from its back","came on with the long blade","What the Kobold Lord drew in its place was longer"]),"the last-quarter draw is told by the lord's own weapon-drawn phrase");
    assert!(told(&["That was the blow that ended","had struck last","the last blow had a name on it"]),"and so is whose blow ended it");
    assert!(!sheet.contains("Something outside the fight")&&!sheet.contains("omeone"),"nothing in it is unnamed");
    // Everyone in it is a link: the lord and the guard he called, in the summary, the blow by blow and the calculations.
    let guard=Ref::Monster(saved.content.bosses[0].sentinel);
    let (full,calculations)=panels(&linked);
    for (panel,label) in [(&full,"blow by blow"),(&calculations,"calculations")] {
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
    let pushed_fight=boss_fight(&saved,vec![attempt]);saved.world.fights.push(pushed_fight);
    let mut chapter=Chapter::new("The attempt");
    chapter.add("The party entered the arena.".into(),[attempt]);
    chapter.add("The party withdrew.".into(),[attempt]);
    let scores=history::significance_scores(&saved.world,&saved.content);
    let html=super::fragments::expand_for_test(&one_tab(&saved,&[chapter],&scores));
    let chapter=html.split("<section id=\"chapter-0\">").nth(1).unwrap().split("</section>").next().unwrap();
    assert_eq!(chapter.matches("class=\"chip\"").count(),1);
    assert!(!chapter.contains("event-0")&&!chapter.contains("recorded event #0"));
}
#[test]
fn routine_hunts_have_no_battle_details_and_levels_need_no_chronicle_events() {
    let mut saved=fixture();event(&mut saved,"hunt",vec![PlayerId(0)],100);saved.world.players[0].body.level=8;
    let html=render(&saved);
    assert!(!html.contains("<a class=\"chip\"")&&!html.contains("<button class=\"chip\""),"a hunt with no fight kept has nothing to open");
    assert!(!html.contains("first level gain"));assert!(!html.contains("latest on day"));
}
#[test]
fn a_persons_sheet_shows_their_map_and_what_they_know_of_the_people_they_know() {
    let mut saved=fixture();
    let (start,smith)=(saved.content.population.start,saved.content.careers[0].id);
    // The second player knows the first: what they do, where they were last seen, and that they are dead.
    saved.world.players[1].relations=vec![a2_sim::state::Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(0),familiarity:a2_base::Permille::new(400),trust:a2_base::Signed::new(0),affinity:a2_base::Signed::new(0),respect:a2_base::Permille::ZERO,friend:true,last_contact:0,memories:Vec::new(),
        seen:Some(a2_protocol::Sighting {at:start,time:SimTime(4*1440)}),dead:true,occupation:Some(smith)}];
    let ctx=context(&saved);
    let sheet=unlinked(&sheet(&ctx,Ref::Player(PlayerId(1))));
    // Of the people they know, the ones they know best are named once; where they were seen and the map of where they have stood are no part of the sheet.
    assert!(sheet.contains("<span class=\"detail\">Knows well</span>")&&sheet.contains(&saved.content.names[saved.world.players[0].name.index()]),"the person they know best is named: {sheet}");
    assert!(!sheet.contains(" ways known")&&!sheet.contains("last seen in"),"what is only a place and a day is not told: {sheet}");
    let _=start;
}

#[test]
fn repeated_mentions_share_one_link_and_one_sheet_that_reaches_nested_entities() {
    let mut saved=fixture();saved.content.names[saved.world.players[0].name.index()]="<reader> & friend".into();
    let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    let pushed_fight=kept_fight(&saved,vec![death]);saved.world.fights.push(pushed_fight);
    let ctx=context(&saved);
    let link=ctx.mention(Ref::Player(PlayerId(0)));
    // Written, every mention is a link to the one entry; it is the card that has them linked once.
    assert_eq!(rich(&ctx,"Before \0P0\0 & after \0P0\0"),format!("Before {link} &amp; after {link}"));
    assert!(link.contains("&lt;reader&gt; &amp; friend</a>"));
    let card=cards::apply(&format!("<p>{}</p><p>{}</p>",rich(&ctx,"Before \0P0\0 & after \0P0\0"),rich(&ctx,"Again \0P0\0")),&cards::Policy {subject:None,chips:cards::ChipReach::Section});
    let quiet=link.replacen("<a ","<span ",1).replacen("class=\"ref\"","class=\"ref quiet\"",1).replace(" data-ref=\"p0\""," data-of=\"p0\"").replacen("</a>","</span>",1);
    assert_eq!(card,format!("<p>Before {link} &amp; after {quiet}</p><p>Again {link}</p>"),"in one card the second mention opens nothing, and the next card links again");
    ctx.mention(Ref::Fight(FightId(0)));
    let library=ctx.library();
    assert_eq!(library.matches("data-sheet=\"p0\"").count(),1);
    // A fight that is mentioned has its sheet, and the fight links its place: both sheets exist.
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
    assert!(html.contains("stopped at its 10-day limit"),"a stalled run says it stopped, and why");
    assert!(html.contains("&lt;script&gt;alert(&#39;name&#39;)&lt;/script&gt;"));
    assert_eq!(html.matches("<script").count(),1,"only the embedded reading interface script executes");assert!(!html.contains("src=\"http"));assert!(!html.contains("href=\"http"));
    assert!(html.contains("<section id=\"report-search\"")&&html.contains("aria-controls=\"report-search\""),"the offline export includes its floating search dialog and launcher");
    assert!(html.contains("const MiniSearch = (() => {")&&html.contains("function createReportSearch(entries)"),"the search engine and index builder are embedded in the file");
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
fn entities_render_as_links_whose_sheets_and_tooltips_live_once_in_the_library() {
    let mut saved=fixture();
    event(&mut saved,"death",vec![PlayerId(0)],100);
    let html=render(&saved);
    assert!(html.contains("class=\"ref\" data-ref=\"p0\" data-kind=\"player\""),"players are links that open their life");
    assert!(html.contains("data-kind=\"location\""),"locations are links");
    // A mention names its entry and nothing more: the preview is the entry's, written once.
    let story=html.split("<template").next().unwrap();
    assert!(!story.contains("data-tip="),"no mention repeats its tooltip");
    assert_eq!(html.matches("data-sheet=\"p0\"").count(),1,"one entry however often the player is named");
    assert!(tip_of(&html,"p0").starts_with("#"),"a player's tooltip gives their rank and life in a line: {}",tip_of(&html,"p0"));
    let player=sheet_in(&html,"p0");
    assert!(section_of(player,"story").is_some()&&section_of(player,"character").is_some()&&section_of(player,"kit").is_some_and(|kit|kit.contains("data-kind=\"item\"")),"the sheet carries the biography, the character and the kit");
    let name=&saved.content.names[saved.world.players[0].name.index()];
    assert!(html.contains(&format!("data-title=\"{}\"",escape(name))),"sheet titles carry the escaped name");
    assert!(!html.contains("class=\"pill"),"hover cards are gone");
    // A card links each target once: no paragraph, list item, row or definition of the page names the same entry twice as links.
    // A row of a list, a line of what a person bears and a labelled group each stand alone, as a list item does.
    let cards=html.replace("<template","\u{1}").replace("<div class=\"row","\u{1}").replace("<div class=\"gent\"","\u{1}").replace("<article","\u{1}").replace("<p ","\u{1}").replace("<p>","\u{1}").replace("<li","\u{1}").replace("<tr","\u{1}").replace("<dd","\u{1}").replace("<div class=\"items\"","\u{1}").replace("<div class=\"kv\"","\u{1}").replace("<section","\u{1}");
    for card in cards.split('\u{1}') {
        let mut linked=BTreeSet::new();
        for anchor in card.split("<a ").skip(1) {
            let tag=anchor.split('>').next().unwrap();
            if tag.contains("class=\"chip")||tag.contains("class=\"why")||tag.contains("data-reveal")||tag.contains("data-note") {continue;}
            let Some(key)=tag.split("data-ref=\"").nth(1).or_else(||tag.split("data-term=\"").nth(1)).and_then(|rest|rest.split('"').next()) else {continue;};
            assert!(linked.insert(key),"{key} is linked twice in one card: {card}");
        }
    }
}
#[test]
fn wallet_loss_is_recorded_but_not_repeated_as_a_life_story_beat() {
    let mut saved=fixture();let loss=event(&mut saved,"wealth-loss",vec![PlayerId(0)],100);saved.world.chronicle[loss.index()].value=157;
    let html=render(&saved);
    let kind=&saved.content.chronicle_kinds[saved.world.chronicle[loss.index()].kind.index()];
    assert_eq!(kind.name,"wealth-loss");assert_eq!(kind.significance,0);
    assert!(!html.contains("Lost 157 col from recent savings."));
}
#[test]
fn no_inspector_pane_remains_and_sheets_open_as_stacked_dialogs_that_escape_dismisses_one_at_a_time() {
    let mut saved=fixture();event(&mut saved,"death",vec![PlayerId(0)],100);
    let html=render(&saved);
    for gone in ["id=\"inspector\"","id=\"scrim\"","class=\"panes\"","pane-back"] {assert!(!html.contains(gone),"the inspector's {gone} is gone");}
    assert_eq!(html.matches("<div id=\"modals\"></div>").count(),1,"dialogs are built into one container");
    assert_eq!(html.matches("<div id=\"tips\"></div>").count(),1,"tooltips are built into one container");
    assert!(html.contains("</noscript><div id=\"page\" data-anchor-kinds=")&&html.contains("\"><aside class=\"world-sidebar\""),"the reference sidebar and the story are one element a dialog can make inert");
    let script=include_str!("app.js");
    // Dialogs stack: opening pushes one over the last, which goes inert with the page behind.
    for stacking in ["const stack = [];","stack.push({ key, layer, opener: from ?? null });","if (below) below.layer.inert = true;","page.inert = true;","layer.style.setProperty('--depth'"] {assert!(script.contains(stacking),"missing {stacking}");}
    // Escape, the close button and the dimmed surround each dismiss the topmost dialog only.
    assert!(script.contains("if (event.key === 'Escape' || (unmodified && !typing && event.key.toLowerCase() === 'x')) {"));
    assert!(script.contains("if (event.target.closest('.modal-close') || event.target.classList.contains('modal-layer')) closeTop();"));
    let close=script.split("function closeTop() {").nth(1).unwrap().split("\n}\n").next().unwrap();
    assert!(close.contains("const top = stack.pop();")&&close.matches("stack.pop()").count()==1&&close.contains("top.opener.focus("),"one dialog closes and focus goes back to what opened it: {close}");
    for accessible in ["dialog.setAttribute('role', 'dialog');","dialog.setAttribute('aria-modal', 'true');","dialog.setAttribute('aria-labelledby', titleId);","target.setAttribute('aria-describedby', el.id);","el.setAttribute('role', 'tooltip');"] {assert!(script.contains(accessible),"missing {accessible}");}
    // An address that names an entry opens it, and the address follows the topmost dialog.
    assert!(script.contains("decodeURIComponent(name)")&&script.contains("window.addEventListener('hashchange', openFromAddress);")&&script.contains("history.replaceState("));
    let style=Assets::built_in().style.as_str();
    assert!(style.contains(".modal[data-size=\"wide\"] { height: 88vh;"),"a fight takes most of the window height");
    assert!(style.contains("html[data-modal] { overflow: hidden; }"),"the page behind a dialog holds still");
    let tip=style.split("\n.tip {").nth(1).unwrap().split('}').next().unwrap();
    assert!(!tip.contains("pointer-events: none;"),"a tooltip takes the pointer, so the reader can move into it");
    assert!(style.contains("#tips, .world-sidebar, .floor-pager, .modal-close, .search-dialog { display: none !important; }")&&style.contains("html[data-modal] #page { display: none; }"),"print sets out the chapters, or the sheet that is open and nothing else");
}
#[test]
fn the_page_has_no_narrow_layout_and_no_viewport_notice() {
    let html=render(&fixture());
    assert!(!html.contains("viewport-notice")&&!html.contains("Minimum viewport"),"no notice stands in for the page");
    let style=Assets::built_in().style.as_str();
    let script=include_str!("app.js");
    assert!(!script.contains("viewport-width")&&!style.contains("viewport-notice"),"nothing reports the viewport width");
    assert!(!style.contains("max-width:")||style.lines().filter(|line|line.trim_start().starts_with("@media")).all(|line|!line.contains("max-width")),"no narrow-screen media query remains");
    assert!(!html.contains("nav-toggle")&&!include_str!("app.js").contains("nav-toggle"),"there is no collapsible guide");
}
#[test]
fn server_ranks_use_cumulative_xp_and_include_fallen_players() {
    let mut saved=fixture();
    saved.content.tuning.xp_first_level=100;saved.content.tuning.xp_growth=1150;saved.content.tuning.encounter_xp=100;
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
    assert!(!html.contains("<h2>The ten strongest</h2>")&&!html.contains("id=\"standings\""));
    assert!(entry_in(&html,&tabs(&saved).last().unwrap().key,"directory-all").contains("data-ref=\"p2\" data-kind=\"player\" data-tier=\"4\" data-rank=\"1\" data-medal=\"gold\""));
    let sheet=sheet_in(&html,"p2");
    // The labels are terms now; what they say is unchanged.
    let sheet=unlinked(sheet);
    // The fallen player stands first and their sheet is a living person's: the same labels over the figures they had the day they fell.
    assert!(sheet.contains("<dt>Level</dt>")&&!sheet.contains("Level at death")&&!sheet.contains("<dt>Server rank</dt>"),"{sheet}");
    assert!(html.contains("data-sheet=\"p2\" data-eyebrow=\"Player · #1 of 6 in fighting\""),"a fallen person's place is the label over their name");
    let living=unlinked(sheet_in(&html,"p1"));
    assert!(html.contains("data-sheet=\"p1\" data-eyebrow=\"Player · #2 of 6 in fighting\"")&&living.contains("<dt>Level</dt>"),"a living person's place is the label over their name");
    // A fallen player keeps their place; the row says so by its mark and the tick that ends its line, not in a word.
    assert!(unlinked(&html).contains("<span class=\"detail\">level 2</span>")&&html.contains("data-gone=\"true\""));
}
#[test]
fn sidebar_leaderboard_lists_every_player_and_every_mention_shares_the_rank() {
    let mut saved=fixture();
    saved.content.population.count=12;saved.world=crate::test_support::told_world(&saved.content,&a2_battle::BattlePack::default(),1).into();saved.world.chronicle.clear();
    for (index,player) in saved.world.players.iter_mut().enumerate() {player.body.xp=u32::try_from(index).unwrap();}
    event(&mut saved,"death",vec![PlayerId(11)],100);
    let html=render(&saved);
    let tab=tabs(&saved).last().unwrap().key.clone();let directory=entry_in(&html,&tab,"directory-all");
    assert_eq!(directory.matches("directory-player\"").count(),12);
    assert!(directory.contains("data-ref=\"p11\"")&&directory.contains("data-medal=\"gold\""));
    assert!(directory.contains("data-ref=\"p1\""),"players below tenth place remain listed");
    assert!(!html.contains("<ol class=\"board\">"));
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
    // What no vendor sells says its wear on its sheet.
    saved.content.items[kind.index()].buy_price=0;saved.content.items[kind.index()].sell_price=0;
    saved.world.items[weapon.index()].plus=3;saved.world.items[weapon.index()].durability=17;
    let html=render(&saved);
    assert!(sheet_in(&html,"p0").contains("data-kind=\"item\" data-rarity=\"epic\""));
    assert!(html.contains("&lt;forged &amp; Blade&gt; +3"));
    let gear=unlinked(sheet_in(&html,&format!("g{}",weapon.0)));
    assert!(gear.contains("<dt>Durability</dt>")&&gear.contains("data-reveal=\"17 of "),"a piece's durability is a gauge that says its figure, 17 of the kind's: {gear}");
    assert!(tip_of(&html,&format!("g{}",weapon.0)).starts_with("Durability 17 / "),"a piece's tooltip gives its wear and not the kind line again");
    assert!(!gear.contains("<dt>Upgrade</dt>")&&!gear.contains("<dt>Class</dt>")&&!gear.contains("<dt>Rarity</dt>"),"the title and the kind line already say the plus, the class and the rarity: {gear}");
    assert!(!html.contains("<forged & blade>"));
}
#[test]
fn weapon_and_armor_tooltips_show_their_combat_and_vendor_stats() {
    let mut saved=fixture();
    let weapon=saved.world.players[0].weapon.unwrap();
    let weapon_kind=saved.world.items[weapon.index()].kind;
    let weapon_def=&mut saved.content.items[weapon_kind.index()];
    weapon_def.attack=42;weapon_def.per_plus=7;weapon_def.max_plus=9;weapon_def.durability=85;weapon_def.buy_price=120;weapon_def.sell_price=48;
    saved.world.items[weapon.index()].plus=3;saved.world.items[weapon.index()].durability=17;
    let armor_kind=saved.content.items.iter().find(|item|item.kind==a2_content::ItemKind::Armor).unwrap().id;
    let armor=&mut saved.content.items[armor_kind.index()];
    armor.defense=34;armor.durability=73;armor.buy_price=90;armor.sell_price=27;
    saved.world.players[0].inventory.insert(armor_kind,1);

    let ctx=context(&saved);
    ctx.mention(Ref::Gear(weapon));ctx.mention(Ref::Kind(armor_kind));
    let library=ctx.library();
    // A tooltip gives one figure a line, as a draught's effect list does, so each is matched whole.
    let weapon_tip=tip_of(&library,&Ref::Gear(weapon).key());
    let weapon_lines:Vec<&str>=weapon_tip.split('\n').collect();
    assert!(weapon_lines.contains(&"Durability 17 / 85")&&weapon_lines.contains(&"Attack 63"),"weapon preview gives its current attack and wear: {weapon_tip}");
    assert!(weapon_lines.contains(&"+7 per upgrade")&&weapon_lines.contains(&"maximum +9"),"weapon preview gives its upgrade limits: {weapon_tip}");
    assert!(weapon_lines.contains(&"Buy 120 · sell 48 col"),"weapon preview gives vendor values: {weapon_tip}");
    let armor_tip=tip_of(&library,&Ref::Kind(armor_kind).key());
    let armor_lines:Vec<&str>=armor_tip.split('\n').collect();
    assert!(armor_lines.contains(&"Durability 73")&&armor_lines.contains(&"Defense 34"),"armor preview gives durability and defense: {armor_tip}");
    assert!(armor_lines.contains(&"Buy 90 · sell 27 col"),"armor preview gives vendor values: {armor_tip}");
}
#[test]
fn podium_players_carry_rank_styling_in_mentions_and_sheets() {
    let mut saved=fixture();
    for (index,player) in saved.world.players.iter_mut().enumerate() {player.body.xp=u32::try_from(index).unwrap();}
    event(&mut saved,"death",vec![PlayerId(5)],100);event(&mut saved,"death",vec![PlayerId(0)],101);
    let html=render(&saved);
    assert!(html.contains("data-ref=\"p5\" data-kind=\"player\" data-tier=\"4\" data-rank=\"1\" data-medal=\"gold\""));
    assert!(html.contains("data-sheet=\"p5\" data-eyebrow=\"Player · #1 of 6 in fighting\" data-title=")&&html.contains(" data-rank=\"1\" data-medal=\"gold\">"));
    let fourth=html.split("data-sheet=\"p2\"").nth(1).unwrap().split('>').next().unwrap();
    assert!(fourth.contains("data-rank=\"4\"")&&!fourth.contains("data-medal"),"ranks four to ten are marked but have no medal: {fourth}");
}
#[test]
fn the_design_system_is_light_only_and_adapts_to_motion_and_print() {
    let html=render(&fixture());
    for needle in ["prefers-reduced-motion: reduce","@media print","--rarity-legendary:","--tier-4:","--medal-gold:"] {assert!(html.contains(needle),"{needle}");}
    assert!(!html.contains("prefers-color-scheme"),"the page has one scheme, light");
}
#[test]
fn recurring_group_narrative_has_real_joint_hunts_and_deduplicated_cast() {
    let mut saved=fixture();
    for time in 1..=8 {event(&mut saved,"party-hunt",vec![PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3)],time);}
    recognise_again(&mut saved);
    let html=render(&saved);
    // Four people are four trios, and the history tells the shape once.
    // The floor's tab tells it once; the world's front page names it as its lead and its chapter tells it.
    assert_eq!(html.matches("A recurring hunting group").count(),3);
    assert!(html.contains("they had hunted together eight times"));
    assert!(!html.contains("id=\"event-4\""));
}
#[test]
fn betrayal_requires_recorded_causal_evidence_not_adjacent_events() {
    let mut saved=fixture();
    let promised=|saved:&mut SavedRun,name:&str,actors:[u32;2],time:u32,promise:u32|{let id=event(saved,name,actors.map(PlayerId).to_vec(),time);saved.world.chronicle[id.index()].commitment=Some(a2_base::ids::CommitmentId(promise));id};
    promised(&mut saved,"commitment-proposed",[1,0],5,0);
    let broken=promised(&mut saved,"commitment-broken",[1,0],10,0);
    let refusal=promised(&mut saved,"commitment-refused",[0,1],20,1);
    recognise_again(&mut saved);
    assert!(!render(&saved).contains("had broken their word to them"));
    saved.world.chronicle[refusal.index()].reasons.push(a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(broken),weight:-500});
    recognise_again(&mut saved);
    assert!(render(&saved).contains("had broken their word to them"));
}

/// Fights the simulation itself chose to keep, told by the narrator, must read as well as the
/// calibration scenarios do: two seeded worlds run for their first eight days supply the corpus.
#[test]
fn kept_fights_from_real_runs_are_narrated_within_the_quality_bounds() {
    use a2_battle::{EventKind,Recorder};
    use a2_battle_text::{narrate,Reading,Source,Tier,Viewpoint};
    use a2_battle_text::bounds;
    let content=crate::test_support::content().clone();
    let (pack,text)=battle();
    // The four worlds are separate runs: each is let run on, read for the floors it completed and its fights narrated on a thread of its own, and the counts are summed after.
    let content=&content;
    let totals:Vec<_>=std::thread::scope(|scope| {
        let running:Vec<_>=[1,2,3,4].map(|seed| scope.spawn(move || {
            let (mut fights,mut told_deaths)=(0usize,0usize);
            let (mut recalled,mut recallable,mut lines)=(0u64,0u64,0usize);
            let mut quoted=0usize;
            let mut kinds=BTreeSet::new();
            // Few people die in the first eight days now, so each world is let run on for deaths to tell.
            let mut world=corpus(seed).clone();
            world.run_until(SimTime(16*1440));
            let floors=floors_completed(&world,seed);
            world.validate_invariants().unwrap();
            assert!(world.fights.len()>=10,"seed {seed} kept only {} fights",world.fights.len());
            let meta=RunMeta {run_mode:a2_sim::barrier::RunMode::Serial,format:RUN_FORMAT,seed,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),battle_fingerprint:a2_sim::world::hex(&world.battle_fp),code:crate::storage::code_identity().unwrap(),players:u32::try_from(world.players.len()).unwrap(),day_cap:8,end_reason:"running".into(),final_hash:a2_sim::world::hex(&world.hash()),elapsed_micros:0,profile:None,floors:Vec::new()};
            let (story,story_program,recognised)=story_runtime(&content,&world);
            let saved=SavedRun {release:crate::test_support::binding(),decisions:Vec::new(),root:"unused".into(),meta,content:content.clone(),battle:pack.clone(),text:text.clone(),codex:a2_content::codex::CodexPack {world_fingerprint:story.world_fingerprint,lore:Default::default()},story,story_program,recognised,world:world.into(),inputs:vec![],floors};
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
            let dossiers=a2_analysis::fights::DossierIndex::new(&saved.world,&saved.content);
            for fight in &saved.world.fights {
                let outcome=a2_analysis::fights::replay(pack,fight);
                assert_eq!(outcome.state_digest,fight.digest,"seed {seed} fight {}: the record resolves to the fight that was fought",fight.id.0);
                assert_eq!(outcome.log_digest,a2_battle::resolve(pack,&fight.setup,&mut a2_battle::Doctrine::new(pack),Recorder::Log).log_digest,"the trace changes nothing in the log");
                let dossier=dossiers.dossier(fight);
                let reading=Reading::new(Source {pack,text,setup:&fight.setup,dossier:&dossier,log:&outcome.log,trace:outcome.trace.as_ref()});
                let (headline,full)=(narrate(&reading,Tier::Headline,Viewpoint::Omniscient),narrate(&reading,Tier::Full,Viewpoint::Omniscient));
                let label=format!("seed {seed} fight {}",fight.id.0);
                assert!(!headline.sentences.is_empty()&&!full.sentences.is_empty(),"{label}: no telling");
                for narration in [&headline,&full] {
                    for sentence in &narration.sentences {assert!(!sentence.text.trim().is_empty()&&!sentence.text.contains('{')&&!sentence.text.contains('}'),"{label}: `{}`",sentence.text);}
                    if let Some(pair)=narration.sentences.windows(2).find(|pair|pair[0].text==pair[1].text) {panic!("{label}: `{}` is said twice in a row",pair[0].text);}
                }
                let distinct:BTreeSet<&str>=full.sentences.iter().map(|sentence|sentence.text.as_str()).collect();
                let repeats=(full.sentences.len()-distinct.len())*1000/full.sentences.len().max(1);
                assert!(repeats<bounds::REPEATED_SHARE,"{label}: {repeats}‰ of the full telling repeats itself:\n{}",full.sentences.iter().map(|sentence|sentence.text.as_str()).collect::<Vec<_>>().join("\n"));
                for event in &outcome.log.events {
                    if let EventKind::Died {actor,..}=event.kind&&fight.player(actor).is_some() {assert!(full.covers(event.id),"{label}: a death the telling does not tell");told_deaths+=1;}
                }
                kinds.extend(reading.beats.iter().map(|beat|beat.key.to_owned()));
                // The report shows the same fight as one sheet, its blow by blow.
                let sheet=ctx.fight_sheet(fight).body;
                assert_eq!(sheet.matches("data-battle-sheet").count(),1,"{label}");
                assert!(!sheet.contains("<button"),"{label}: the sheet has no tiers");
                // The blow by blow says what each strike delivered to vitality; what fell between blows (a venom's ticks, a bleed) is not a move, so the table counts at least what the log shows.
                let (told,_)=panels(&sheet);
                let shown:i64=told.split("data-damage=\"").skip(1).map(|rest|rest.split('"').next().unwrap().parse::<i64>().unwrap()).sum();
                let counted:i64=super::fight::tally(pack,fight,&outcome).iter().map(|row|row.taken).sum();
                assert!(shown<=counted,"{label}: the blow by blow shows {shown} damage and the summary counts only {counted}");
                // Nothing is hung after a sentence.
                assert!(!told.contains("class=\"tag")&&!told.contains("class=\"outcome"),"{label}: something trails a sentence");
                for line in told.split("<span class=\"said\">").skip(1) {
                    let line=&line[..["</span></summary>","</span></div>"].iter().filter_map(|end|line.find(end)).min().unwrap()];
                    // The tide is a note under the sentence, not part of it.
                    let said=without_tags(line.split("<span class=\"tide\">").next().unwrap());
                    assert!(said.ends_with(['.','!','?','"']),"{label}: `{said}` does not end as a sentence");
                    let here=line.matches("class=\"dmg\" data-damage=").count();
                    if here>0 {assert!(said.contains(" damage"),"{label}: a figure without its damage: {said}");}
                    quoted+=here;
                }
                fights+=1;
            }
            (fights,told_deaths,recalled,recallable,lines,quoted,kinds)
        })).into_iter().collect();
        running.into_iter().map(|run| run.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))).collect()
    });
    let (mut fights,mut told_deaths)=(0usize,0usize);
    let (mut recalled,mut recallable,mut lines)=(0u64,0u64,0usize);
    let mut quoted=0usize;
    let mut kinds=BTreeSet::new();
    for (seed_fights,seed_deaths,seed_recalled,seed_recallable,seed_lines,seed_quoted,seed_kinds) in totals {
        fights+=seed_fights;told_deaths+=seed_deaths;recalled+=seed_recalled;recallable+=seed_recallable;lines+=seed_lines;quoted+=seed_quoted;kinds.extend(seed_kinds);
    }
    // Few people die in eight days now; the four corpora together hold some to tell.
    assert!(told_deaths>=1,"the corpus holds deaths to tell: {told_deaths}");
    assert!(kinds.len()>=bounds::BEAT_KINDS,"only {} beat kinds across {fights} kept fights",kinds.len());
    assert!(recalled*1000>=recallable*bounds::CALLBACK_SHARE,"only {recalled} of {recallable} tellings recall anything from before the fight");
    assert!(lines>0,"no story shape in {fights} kept fights weighed enough to enter a life");
    // Each strike's line quotes the damage it did.
    assert!(quoted>=fights,"the prose quotes the damage of the blows it tells ({quoted} figures in {fights} kept fights)");
}
#[test]
fn a_kept_fights_named_entities_are_links_in_each_tier_and_in_the_calculation() {
    let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    saved.content.names[saved.world.players[0].name.index()]="<fighter & friend>".into();
    saved.content.names[saved.world.players[1].name.index()]="<second & mate>".into();
    let weapon=saved.world.players[1].weapon.unwrap();let kind=saved.world.items[weapon.index()].kind;
    saved.content.items[kind.index()].name="<old & blade>".into();
    // An episode whose telling names the blade, so that its links are there to be checked:
    // most do not, so this is the first seeded episode that does.
    let (saved,sheet)=(0..200).find_map(|episode|{
        let mut trial=saved.clone();let pushed_fight=kept_fight_of(&trial,vec![death],episode);trial.world.fights.push(pushed_fight);
        let monster=trial.world.fights[0].monster;trial.content.monsters[monster.index()].name="<enemy & teeth>".into();
        let sheet=hydrated_fight_sheet(&trial);let ctx=context(&trial);
        let named=trial.world.players.iter().take(2).filter_map(|player|player.weapon).filter(|item|trial.world.items[item.index()].kind==kind).any(|item|sheet.contains(&ctx.mention_as(Ref::Gear(item),"<old & blade>"))||sheet.contains(&pictured(&ctx.mention_as(Ref::Gear(item),"<old & blade>"))));
        named.then_some((trial,sheet))
    }).expect("some seeded episode's telling names the blade");
    let monster=saved.world.fights[0].monster;
    let deferred=fight_sheet(&saved);
    assert!(deferred.contains(&format!("data-deferred-ref=\"{}\"",Ref::Player(PlayerId(0)).key())),"the fighter's calculation references are deferred until opened");
    assert!(deferred.contains(&format!("data-deferred-ref=\"{}\"",Ref::Monster(monster).key())),"the creature's calculation references are deferred until opened");
    let ctx=context(&saved);
    // The expected markup is the report's own link, under the words the telling uses.
    let fighter=|player:u32,words:&str|ctx.mention_as(Ref::Player(PlayerId(player)),words);
    let creature=ctx.mention_as(Ref::Monster(monster),"hill wolf");
    let blades:Vec<_>=saved.world.players.iter().take(2).filter_map(|player|player.weapon)
        .filter(|item|saved.world.items[item.index()].kind==kind).map(|item|ctx.mention_as(Ref::Gear(item),"<old & blade>")).collect();
    // A card carries the piece as its picture, the name kept inside the link.
    let carried:Vec<String>=blades.iter().map(|blade|pictured(blade)).collect();
    assert!(creature.contains("data-kind=\"monster\"")&&creature.contains(">hill wolf</a>"));
    let (full,calculations)=panels(&sheet);
    for (panel,label) in [(&full,"blow by blow"),(&calculations,"calculation")] {
        assert!(panel.contains(&fighter(0,"<fighter & friend>")),"the first fighter is a player link in the {label}");
        assert!(panel.contains(&fighter(1,"<second & mate>")),"the second fighter is a player link in the {label}");
        assert!(panel.contains(&creature),"the creature is a link in the {label}");
        // A summary can omit the weapon; every occurrence that names it must be a link.
        let weapon_name=escape("<old & blade>");
        assert_eq!(panel.matches(&weapon_name).count(),blades.iter().map(|blade|panel.matches(blade.as_str()).count()).sum::<usize>(),"the named weapon opens the very piece in the {label}");
        assert!(!panel.contains("<fighter")&&!panel.contains("<second")&&!panel.contains("<old")&&!panel.contains("<enemy"),"hostile names are escaped in the {label}");
        assert!(!panel.contains("hill-wolf"),"the {label} uses names, not engine keys");
    }
    // The strike lines name the technique, not the weapon; the fighter's card names and links the piece they carried.
    assert!(blades.iter().chain(&carried).any(|blade|sheet.contains(blade.as_str())),"the sheet names and links a carried piece");
    // The headline links its names: it is the one line that says who fought whom.
    if let Some(headline)=sheet.split("data-tier-text=\"headline\">").nth(1).map(|rest|rest.split("</h3>").next().unwrap()) {
        assert!(headline.contains("data-ref="));
    }
    assert!(full.contains(&format!("{}&#39;s",fighter(0,"<fighter & friend>")))||full.contains(&format!("{}&#39;s",fighter(1,"<second & mate>"))),"a name with its possessive after it stays one link");
    assert!(!full.contains("&amp;amp;")&&!full.contains("&amp;lt;"),"names are escaped exactly once");
    // However often they are mentioned, each is one sheet in the library, and the library reaches the creature.
    ctx.mention(Ref::Fight(FightId(0)));
    let library=ctx.library();
    for target in [Ref::Player(PlayerId(0)),Ref::Player(PlayerId(1)),Ref::Monster(monster),Ref::Gear(weapon)] {
        assert_eq!(library.matches(&format!("data-sheet=\"{}\"",ctx.key(target))).count(),1,"{target:?} has one sheet");
    }
    let creature_sheet=sheet_in(&library,&Ref::Monster(monster).key());
    assert!(creature_sheet.contains("data-title=\"&lt;enemy &amp; Teeth&gt;\""),"the creature's sheet carries the world's name for it");
    assert!(unlinked(creature_sheet).contains("<dt>Level</dt>")&&unlinked(creature_sheet).contains("What it leaves"));
}
#[test]
fn links_inside_a_sheet_open_through_the_same_handler_as_links_in_the_story() {
    let script=include_str!("app.js");
    // One handler serves every mention, of an entity or of a term, inside a dialog's sheet
    // or outside it, and each opens the entry its key names from the one library.
    assert!(script.contains("const MENTION = '[data-ref], [data-term]';"));
    assert!(script.contains("const mention = event.target.closest(MENTION);"));
    assert!(script.contains("if (openModal(keyOf(mention), mention)) event.preventDefault();"));
    assert!(script.contains("entry.content.cloneNode(true)"));
    // The tooltip is served the same way, from the entry and not from the mention.
    assert!(script.contains("const mention = event.target.closest?.(TIPPED);")&&script.contains("entry.dataset.tip.split('\\n').map(line => tipLine('tip-text', line))"));
}
#[test]
fn a_life_story_links_the_people_and_places_it_names() {
    let mut saved=fixture();saved.content.names[saved.world.players[0].name.index()]="<reader> & friend".into();
    event(&mut saved,"death",vec![PlayerId(0),PlayerId(1)],100);
    let start=saved.content.population.start;let place=saved.content.locations[start.index()].name.clone();
    let ctx=context(&saved);
    ctx.mention(Ref::Player(PlayerId(1)));
    let library=ctx.library();
    let story=section_of(sheet_in(&library,"p1"),"story").unwrap();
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
    let (pack,_)=battle();
    let mut checked=0;
    for seed in [3,4] {
        let world=corpus(seed).clone();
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
/// The text of one entry: its tooltip and its sheet with the links taken away.
fn entry_text(library:&str,key:&str)->String {
    assert_eq!(library.matches(&format!("data-sheet=\"{key}\"")).count(),1,"{key} is explained exactly once");
    let tip=tooltip(library,key);
    assert!(!tip.is_empty()&&!tip.contains('<'),"{key} has a plain tooltip: {tip}");
    unlinked(sheet_in(library,key)).replace("&#39;","'")
}
#[test]
fn a_fight_opens_as_a_wide_dialog_headed_by_a_summary_that_agrees_with_the_fight_resolved_again() {
    use a2_battle::{EventKind,LifeState};
    let mut saved=fixture();
    saved.content.names[saved.world.players[0].name.index()]="<fighter & friend>".into();
    won_boss_fight(&mut saved);
    saved.world.fights[0].rewards=vec![a2_sim::bridge::FightReward {player:PlayerId(0),xp:125,col:41,loot:vec![a2_sim::bridge::FightLoot::Stack {kind:a2_base::ids::ItemKindId(0),quantity:2}]}];
    let fight=&saved.world.fights[0];
    let outcome=a2_analysis::fights::replay(&saved.battle,fight);
    assert_eq!(outcome.state_digest,fight.digest,"the summary is of the fight that was fought");
    let ctx=context(&saved);ctx.mention(Ref::Fight(FightId(0)));
    let library=ctx.library();
    let head=library.split("data-sheet=\"e0\"").nth(1).unwrap().split('>').next().unwrap();
    assert!(head.contains("data-size=\"wide\"")&&head.contains("data-kind=\"battle\""),"a fight is the large dialog: {head}");
    let sheet=sheet_in(&library,"e0");
    let body=sheet.split_once('>').unwrap().1;
    assert!(body.starts_with("<p class=\"lede\">"),"the sentence of what happened is the first thing in the sheet");
    let summary=body.split("</dl>").next().unwrap();
    // What the party earned is a fact of the fight, and the loot is on the fighter who carried it home, named as a link.
    assert!(sheet.contains("<span class=\"col-n\">41 col</span>")&&sheet.contains("data-ref=\"k0\""),"the facts name exact currency and the cards the loot");
    assert!(body.find("data-battle-sheet").unwrap()>summary.len(),"the telling comes after it");
    assert!(sheet.contains("&lt;fighter &amp; friend&gt;")&&!sheet.contains("<fighter")&&!sheet.contains("&amp;lt;")&&!sheet.contains("&amp;amp;"),"a hostile name is escaped once in the sheet");
    // One row for everyone who was ever in it, the guard who arrived included.
    let rows=super::fight::tally(&saved.battle,fight,&outcome);
    assert_eq!(rows.len(),outcome.carryover.len());
    assert!(rows.len()>fight.setup.combatants.len()&&rows.iter().any(|row|row.arrived.is_some()),"whoever the fight called in has a row");
    let healed:i64=outcome.log.events.iter().filter_map(|event|match event.kind {EventKind::GaugeChanged {gauge,from,to,..} if gauge==saved.battle.core.vitality=>Some((i64::from(to)-i64::from(from)).max(0)),_=>None}).sum();
    assert_eq!(rows.iter().map(|row|row.healed).sum::<i64>(),healed,"the green recovery totals follow announced vitality increases");
    // Each fighter's card sits in the party's or the enemies' column, before the telling.
    let roster=body.split("data-roster").nth(1).unwrap().split("data-battle-sheet").next().unwrap();
    assert_eq!(roster.matches("data-actor=\"").count(),rows.len());
    for (row,(carry,share)) in rows.iter().zip(outcome.carryover.iter().zip(&outcome.contribution)) {
        assert_eq!((row.actor,row.start,row.end,row.max,row.state,row.kills),(carry.actor,carry.vitality_start,carry.vitality,carry.vitality_max,carry.status,carry.kills));
        assert!(row.settled,"actor {}: the log accounts for the vitality they ended on",row.actor.0);
        // The engine reports each combatant's share of their side's damage; the totals here give the same shares.
        let side:i64=rows.iter().filter(|other|other.side==row.side).map(|other|other.dealt).sum();
        assert_eq!(if side>0 {row.dealt*1000/side} else {0},i64::from(share.damage_share),"actor {}",row.actor.0);
        let line=roster.split(&format!("data-actor=\"{}\"",row.actor.0)).nth(1).unwrap().split("data-actor=\"").next().unwrap();
        // A creature that fell is told by its name alone; everyone else shows what they have left.
        let fallen_foe=fight.player(row.actor).is_none()&&carry.status==LifeState::Dead;
        assert_eq!(line.contains(&format!("{} of {} vitality left",carry.vitality,carry.vitality_max)),!fallen_foe,"most vitality and what is left: {line}");
        // What a fighter dealt is on their card; what they took is the gauge's to show, and a figure that is nothing is left out.
        assert!(row.dealt==0||line.contains(&format!("</a></span>{}",super::works::figure(row.dealt))),"damage dealt is a figure on the card: {line}");
        let state=match carry.status {LifeState::Active=>"alive",LifeState::Downed=>"down",LifeState::Dead=>"dead",LifeState::Fled=>"fled",LifeState::Surrendered=>"yielded"};
        assert!(line.contains(&format!("data-outcome=\"{state}\"")));
        assert!(line.contains("data-ref=\""),"every combatant is a link: {line}");
        if let Some(player)=fight.player(row.actor) {assert!(line.contains(&format!("data-ref=\"p{}\"",player.0)));}
        assert_eq!(line.contains(">last blow</a>"),row.last_blow);
    }
    assert!(rows.iter().map(|row|row.taken).sum::<i64>()>0&&rows.iter().map(|row|row.dealt).sum::<i64>()>0);
    // Whose blow felled the last to fall.
    let last=outcome.log.events.iter().rev().find_map(|event|match event.kind {EventKind::Died {by:Some(by),..}|EventKind::Downed {by:Some(by),..}=>Some(by),_=>None}).expect("someone fell to a blow");
    assert_eq!(rows.iter().filter(|row|row.last_blow).map(|row|row.actor).collect::<Vec<_>>(),vec![last]);
    // The summary says how the fight ended; its length and last blow are said once, on the fighters' cards.
    let totals=unlinked(summary);
    assert!(!totals.contains("<dt>Length</dt>")&&!totals.contains("<dt>Last blow</dt>"),"{totals}");
    assert!(!totals.contains("Victory"),"the summary names no result as a pill");
    assert!(!totals.contains("World health")&&!totals.contains("Party won")&&!totals.contains("Kept as"),"nothing here restates the badge or counts what the table counts: {totals}");
}
#[test]
fn every_term_a_battle_log_names_carries_an_explainer_written_once_from_the_packs_numbers() {
    use a2_analysis::told::Rule;
    use a2_battle::EventKind;
    use a2_battle::pack::ModKind;
    let mut saved=fixture();
    won_boss_fight(&mut saved);
    let fight=&saved.world.fights[0];let pack=&saved.battle;
    let outcome=a2_analysis::fights::replay(pack,fight);
    let ctx=context(&saved);ctx.mention(Ref::Fight(FightId(0)));
    let library=ctx.library();
    let legacy=ctx.legacy_fight_sheet(fight).body;
    let sheet=hydrate_deferred_from_legacy(sheet_in(&library,"e0"),&legacy);
    assert!(sheet.contains("class=\"dmg\"")&&sheet.contains("data-emphasis=\""),"damage amounts carry color and relative emphasis");
    let style=Assets::built_in().style.as_str();
    assert!(style.contains(".dmg[data-emphasis=\"high\"] { color: var(--bad); }")&&style.contains(".dmg[data-emphasis=\"extreme\"] { color: var(--bad); background: var(--sunken);"),"high damage is red; extreme damage is red on a chip");
    let (full,calculations)=panels(&sheet);
    let mentioned=|term:Term|{let key=Ref::Term(term).key();full.contains(&format!("<a data-term=\"{key}\"")).then_some(key)};
    assert!(calculations.contains(">Margin</a></dt>")&&calculations.contains(">Damage</a></dt>"),"opened calculations are labelled rows of the working");
    // A status the fight put on someone and the telling names.
    let (status,key)=outcome.log.events.iter().find_map(|event|match event.kind {EventKind::StatusApplied {status,..}=>mentioned(Term::Rule(Rule::Status(status))).map(|key|(status,key)),_=>None}).expect("the log names a status");
    let (def,text)=(&pack.statuses[status.index()],entry_text(&library,&key));
    if def.duration>0 {assert!(text.contains(&format!("<dt>Duration</dt><dd>{} tick",def.duration)),"how long {} lasts: {text}",def.name);}
    for modifier in &def.modifiers {
        let amount=match modifier.kind {ModKind::Flat=>format!(" {:+}",modifier.amount),ModKind::Stage=>format!(" {:+} stage",modifier.amount),ModKind::Permille=>format!(" {}",scales::signed_percent(i64::from(modifier.amount)))};
        assert!(text.to_lowercase().contains(&format!("{}{amount}",pack.stats[modifier.stat.index()].name.replace('-'," "))),"what {} changes: {text}",def.name);
    }
    if !def.periodic.is_empty() {assert!(text.to_lowercase().contains(&format!("every {} tick",def.interval)),"{text}");}
    // Some of the statuses the telling names say what causes them (one raised by a gauge's threshold has no technique that does).
    assert!(outcome.log.events.iter().filter_map(|event|match event.kind {EventKind::StatusApplied {status,..}=>mentioned(Term::Rule(Rule::Status(status))),_=>None}).any(|key|entry_text(&library,&key).contains("<dt>Caused by</dt>")),"what causes a status is said somewhere");
    // Authored prose often tells a status in other words; those words are then its link, and nothing is hung beside the sentence.
    assert!(!full.contains("class=\"tag"),"no step carries a tag after its sentence");
    let reworded=outcome.log.events.iter().filter_map(|event|match event.kind {EventKind::StatusApplied {status,..}=>Some(status),_=>None}).any(|status|{
        let (key,name)=(Ref::Term(Term::Rule(Rule::Status(status))).key(),ctx.term_label(Term::Rule(Rule::Status(status))));
        full.split(&format!("<a data-term=\"{key}\"")).skip(1).any(|rest|rest.split_once('>').unwrap().1.split("</a>").next().unwrap()!=name)
    });
    assert!(reworded,"a status told in other words is linked from the words that tell it");
    // A wound a blow left.
    let (wound,key)=outcome.log.events.iter().find_map(|event|match event.kind {EventKind::WoundCreated {kind,..}=>mentioned(Term::Rule(Rule::Wound(kind))).map(|key|(kind,key)),_=>None}).expect("the log names a wound");
    let (def,text)=(&pack.wounds[wound.index()],entry_text(&library,&key));
    assert!(text.contains(&format!("Severity {} wound",def.severity))&&text.contains(&format!("{}–{} deep",scales::percent(i64::from(def.depth_min)).trim_end_matches('%'),scales::percent(i64::from(def.depth_max)))),"{text}");
    if !def.permanent {assert!(text.contains(&format!("<dt>Heals in</dt><dd>{} day",def.heal_days)),"{text}");}
    if def.bleed>0 {assert!(text.contains(&format!("<dt>Bleeds</dt><dd>{} blood",def.bleed)),"{text}");}
    // A technique someone struck with.
    let (ability,key)=outcome.log.events.iter().find_map(|event|match event.kind {EventKind::AttackResolved {ability,..} if !pack.abilities[ability.index()].telegraph.is_empty()=>mentioned(Term::Rule(Rule::Ability(ability))).map(|key|(ability,key)),_=>None}).expect("the log names a technique with a tell");
    let (def,text)=(&pack.abilities[ability.index()],entry_text(&library,&key));
    // Wherever it is named and on its own sheet, a technique says where it stands.
    let standing=format!(" data-standing=\"{}\"",saved.text.standing(pack,ability).name());
    // A basic action is the common case and says nothing in its sheet; the others say where they stand.
    let says_standing=saved.text.standing(pack,ability).name()=="basic"||text.contains("<dt>Standing</dt>");
    assert!(full.contains(&format!("<a data-term=\"{key}\"{standing}>"))&&sheet_in(&library,&key).contains(&standing)&&says_standing,"{key} carries its standing: {text}");
    assert!(text.contains(&format!("{} tick",def.startup))&&text.contains(&format!("{} recovery",def.recovery)),"its timings: {text}");
    for (gauge,cost) in &def.costs {assert!(text.contains(&format!("{cost} {}",pack.gauges[gauge.index()].name.replace('-'," "))),"what it costs: {text}");}
    for tell in &def.telegraph {assert!(text.contains(&format!("tick {}: {}",tell.at,pack.cues[tell.cue.index()].name.replace('-'," "))),"what it looks like: {text}");}
    // A gauge: every blow that lands is told in vitality.
    let key=mentioned(Term::Rule(Rule::Gauge(pack.core.vitality))).expect("the log names vitality");
    assert!(calculations.contains(&format!("data-term=\"{key}\"")),"the calculation's own words are terms");
    let (def,text)=(&pack.gauges[pack.core.vitality.index()],entry_text(&library,&key));
    assert!(text.contains(&format!("in {} coarse bands",pack.rules.health_bands)),"{text}");
    if let Some(stat)=def.max_stat {assert!(text.contains(&format!("<dt>Maximum</dt><dd>{}",pack.stats[stat.index()].name.replace('-'," "))),"{text}");}
    // A notion of the engine with this pack's numbers, from the calculation.
    let key=mentioned(Term::Rule(Rule::Concept(a2_battle_text::Concept::Margin))).expect("a blow has a margin");
    assert!(entry_text(&library,&key).contains(&format!("{} or more: precise",pack.rules.crit_margin)));
    // An item and a creature the fight names are previewed from their one entry as well.
    let guard=Ref::Monster(saved.content.bosses[0].sentinel).key();
    assert!(full.contains(&format!("data-ref=\"{guard}\"")),"the guard is named in the blow by blow");
    assert!(!sheet.split_once('>').unwrap().1.contains("data-tip="),"no mention repeats its tooltip");
    assert!(sheet.contains(&format!("data-ref=\"{guard}\"")),"{guard} is named in the fight's sheet");
    assert_eq!(library.matches(&format!("data-sheet=\"{guard}\"")).count(),1);
    assert!(tip_of(&library,&guard).contains("Level"),"{guard}: {}",tip_of(&library,&guard));
}
/// Every stat of a person this pack can spell: the plain ones, and one for each stress
/// cause, fight attribute, skill, habit, weapon type, pastime and food group. A new
/// variant of the stat set belongs here, or its entry is never asked for.
fn person_stats(content:&a2_content::Content)->Vec<a2_content::stats::Stat> {
    use a2_content::stats::{FightAttribute,Stat};
    let mut stats=vec![Stat::FatigueRate,Stat::RestRate,Stat::MendingRate,Stat::HpRecovery,Stat::StressGain,Stat::StressFade,Stat::ShakenAt,Stat::LeisureNeed,Stat::WarmthGain,Stat::Persuasion,Stat::ComfortNeed,
        Stat::XpGain,Stat::Carry,Stat::BeliefCapacity,Stat::Haggle,Stat::AlcoholTolerance,Stat::Steadiness,Stat::TrustGain,Stat::ProposalValue,Stat::DutyWeight,Stat::PlainFood];
    stats.extend(content.stress_causes.iter().map(|cause|Stat::StressGainFrom(cause.id)));
    stats.extend(FightAttribute::ALL.iter().map(|attribute|Stat::Fight(*attribute)));
    for skill in &content.skills {stats.extend([Stat::Speed(skill.id),Stat::ProficiencyGain(skill.id),Stat::Reach(skill.id),Stat::Yield(skill.id)]);}
    stats.extend(content.habits.iter().map(|habit|Stat::HabitGain(habit.id)));
    stats.extend(content.weapon_types.iter().map(|kind|Stat::FamilyGain(kind.id)));
    stats.extend(content.pastimes.iter().map(|pastime|Stat::Enjoys(pastime.id)));
    stats.extend(a2_content::FoodGroup::ALL.iter().map(|group|Stat::EnjoysFood(*group)));
    // One of every kind of stat, so that a kind added to the set and not listed above fails here.
    for stat in &stats {
        match stat {
            Stat::FatigueRate|Stat::RestRate|Stat::MendingRate|Stat::HpRecovery|Stat::StressGain|Stat::StressGainFrom(_)|Stat::StressFade|Stat::ShakenAt|Stat::LeisureNeed|Stat::WarmthGain|Stat::Persuasion|Stat::ComfortNeed
            |Stat::Speed(_)|Stat::HabitGain(_)|Stat::Fight(_)|Stat::XpGain|Stat::ProficiencyGain(_)|Stat::FamilyGain(_)|Stat::Carry|Stat::BeliefCapacity|Stat::Haggle|Stat::Reach(_)|Stat::Yield(_)|Stat::Enjoys(_)|Stat::EnjoysFood(_)|Stat::AlcoholTolerance|Stat::Steadiness|Stat::TrustGain|Stat::ProposalValue|Stat::DutyWeight|Stat::PlainFood|Stat::Notice=>{},
        }
    }
    stats
}
/// One row of an entry's table of facts, as the sheet holds it.
fn fact_row<'a>(sheet:&'a str,label:&str)->Option<&'a str> {
    sheet.split(&format!("<dt>{label}</dt><dd>")).nth(1).map(|rest|rest.split("</dd>").next().unwrap())
}
/// Every term the packs define and every word of the report's own, each once.
fn every_term(saved:&SavedRun)->Vec<Term> {
    use a2_analysis::told::Rule;
    use a2_battle::ids::*;
    let (pack,content)=(&saved.battle,&saved.content);
    let mut terms:Vec<Term>=Vec::new();
    let rules=|count:usize,make:&dyn Fn(u16)->Rule,terms:&mut Vec<Term>|terms.extend((0..count).map(|index|Term::Rule(make(index as u16))));
    rules(pack.statuses.len(),&|id|Rule::Status(StatusId(id)),&mut terms);rules(pack.wounds.len(),&|id|Rule::Wound(WoundId(id as u8)),&mut terms);
    rules(pack.abilities.len(),&|id|Rule::Ability(AbilityId(id)),&mut terms);rules(pack.gauges.len(),&|id|Rule::Gauge(GaugeId(id as u8)),&mut terms);
    rules(pack.stats.len(),&|id|Rule::Stat(StatId(id as u8)),&mut terms);rules(pack.channels.len(),&|id|Rule::Channel(ChannelId(id as u8)),&mut terms);
    rules(pack.families.len(),&|id|Rule::Family(FamilyId(id as u8)),&mut terms);rules(pack.cues.len(),&|id|Rule::Cue(CueId(id)),&mut terms);
    rules(pack.attributes.len(),&|id|Rule::Attribute(AttributeId(id as u8)),&mut terms);rules(pack.capacities.len(),&|id|Rule::Capacity(CapacityId(id as u8)),&mut terms);
    rules(pack.stances.len(),&|id|Rule::Stance(StanceId(id as u8)),&mut terms);rules(pack.prosthetics.len(),&|id|Rule::Prosthetic(ProstheticId(id as u8)),&mut terms);
    rules(pack.facts.len(),&|id|Rule::Fact(FactKey(id)),&mut terms);rules(pack.equipment.len(),&|id|Rule::Equipment(EquipmentId(id)),&mut terms);
    rules(pack.species.len(),&|id|Rule::Species(SpeciesId(id)),&mut terms);
    for (body,plan) in pack.bodies.iter().enumerate() {
        terms.push(Term::Body(BodyPlanId(body as u16)));
        terms.extend((0..plan.parts.len()).map(|part|Term::Rule(Rule::Part {body:BodyPlanId(body as u16),part:PartId(part as u8)})));
    }
    terms.extend(a2_battle_text::Concept::ALL.map(|concept|Term::Rule(Rule::Concept(concept))));
    terms.extend((0..pack.items.len()).map(|id|Term::Consumable(ItemRef(id as u16))));terms.extend((0..pack.doctrines.len()).map(|id|Term::Doctrine(DoctrineId(id as u16))));
    terms.extend(content.skills.iter().map(|skill|Term::Skill(skill.id)));terms.extend(content.facts.iter().map(|fact|Term::Fact(fact.id)));
    terms.extend(content.careers.iter().map(|career|Term::Career(career.id)));terms.extend(content.patterns.iter().map(|pattern|Term::Pattern(pattern.id)));
    terms.extend(content.traits.iter().map(|kind|Term::Trait(kind.id)));
    terms.extend(content.backgrounds.iter().map(|background|Term::Background(background.id)));terms.extend(content.weapon_types.iter().map(|kind|Term::WeaponType(kind.id)));
    terms.extend(content.conditions.iter().map(|condition|Term::Condition(condition.id)));terms.extend(content.habits.iter().map(|habit|Term::Habit(habit.id)));
    terms.extend(content.scales.iter().map(|scale|Term::Scale(scale.id)));
    terms.extend(person_stats(content).into_iter().map(Term::PersonStat));
    terms.extend(Word::ALL.map(Term::Word));
    terms
}
#[test]
fn a_fallen_fighters_vitality_bar_is_empty_whatever_vitality_they_kept() {
    // A creature can die of a destroyed part with most of its vitality left.
    assert_eq!(super::fight::vitality_share(a2_battle::LifeState::Dead,91,158),0);
    assert_eq!(super::fight::vitality_share(a2_battle::LifeState::Active,79,158),500);
    assert_eq!(super::fight::vitality_share(a2_battle::LifeState::Downed,-3,158),0);
}
#[test]
fn damage_dealt_is_explained_as_counting_what_blows_left_working() {
    // A fighter's figure includes venom and bleeding ticks, which the log does not tell as blows; the word has to say so.
    let saved=fixture();let ctx=context(&saved);ctx.mention(Term::Word(Word::DamageDealt));
    let text=entry_text(&ctx.library(),&Ref::Term(Term::Word(Word::DamageDealt)).key());
    assert!(text.contains("venom")&&text.contains("bleeding"),"{text}");
}
#[test]
fn the_codex_explains_everything_the_packs_define_and_every_word_of_its_own() {
    let saved=fixture();
    let terms=every_term(&saved);
    assert!(terms.len()>300,"the shipped packs define a great deal: {}",terms.len());
    let ctx=context(&saved);
    let keys:BTreeSet<String>=terms.iter().map(|term|Ref::Term(*term).key()).collect();
    assert_eq!(keys.len(),terms.len(),"no two terms share a key");
    for term in &terms {
        let link=ctx.mention(*term);let key=Ref::Term(*term).key();
        assert!(key.contains('-'),"{key}: a term's key cannot be an entity's");
        // Techniques carry their standing; statuses carry their authored name for visual treatment.
        let standing=match term {Term::Rule(a2_analysis::told::Rule::Ability(ability))=>format!(" data-standing=\"{}\"",saved.text.standing(&saved.battle,*ability).name()),_=>String::new()};
        let status=match term {Term::Rule(a2_analysis::told::Rule::Status(status))=>format!(" data-status=\"{}\"",saved.battle.statuses[status.index()].name),_=>String::new()};
        // A trait says whether it is to its holder's good or ill: by its weight, or for a way of life a nerve test left by whether the test was held.
        let valence=match term {
            Term::Trait(kind)=>{
                let good=match saved.content.traits[kind.index()].weight {0=>saved.content.nerve_entries.iter().find(|entry|entry.mark==*kind).map(|entry|entry.held),weight=>Some(weight>0)};
                good.map_or(String::new(),|good|format!(" data-valence=\"{}\"",if good {"good"} else {"bad"}))
            },
            _=>String::new(),
        };
        assert!(link.starts_with(&format!("<a data-term=\"{key}\"{standing}{status}{valence}>"))&&!link.contains("><"),"{key} is mentioned under a name: {link}");
    }
    let library=ctx.library();
    for key in &keys {
        let text=entry_text(&library,key);
        assert!(!text.contains('{')&&!text.contains("  ")&&!sheet_in(&library,key).contains("data-title=\"\""),"{key}: {text}");
        // A lede is a short line by design; only an empty or one-word one says nothing.
        assert!(tooltip(&library,key).len()>=6,"{key} says what it is: {}",tooltip(&library,key));
        // A rule's coefficient is a percentage or a multiple, and a line on a scale is the scale's word.
        assert!(!text.contains('‰')&&!text.to_lowercase().contains("permille"),"{key} counts in thousandths at the reader: {text}");
    }
    // What an entry's sheet links to is in the library too: nothing opens onto nothing.
    for target in library.split("data-term=\"").skip(1).chain(library.split("data-ref=\"").skip(1)).map(|rest|rest.split('"').next().unwrap()) {
        assert!(library.contains(&format!("data-sheet=\"{target}\"")),"{target} is linked and not in the library");
    }
    // The stylesheet tints a mention by the first word of its key: every family of key has its rule.
    let style=Assets::built_in().style.as_str();
    for key in &keys {
        let family=key.split('-').next().unwrap();
        assert!(style.contains(&format!("[data-term^=\"{family}-\"]")),"no style for terms keyed {family}-");
    }
}
#[test]
fn terms_are_explained_in_chapters_sidebar_lives_and_entity_sheets_alike() {
    let mut saved=fixture();
    // Someone is at a field, so that it is a sheet of its own and not only its description.
    let hunted=saved.content.locations.iter().find(|place|place.level_max>0).expect("a place with a level band").id;
    saved.world.players[1].body.location=hunted;
    let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    let pushed_fight=kept_fight(&saved,vec![death]);saved.world.fights.push(pushed_fight);
    let html=render(&saved);
    let story=html.split("<template").next().unwrap();
    let term=|word:Word|{let key=Ref::Term(Term::Word(word)).key();format!("<a data-term=\"{key}\">")};
    assert!(story.contains(&format!("{}floor boss</a>",term(Word::FloorBoss)))||story.contains("<a data-term=\""),"chapters name their terms");
    // A life: what the player is, what they hold and what they carry are all terms or links.
    let life=sheet_in(&html,"p0");
    for named in ["data-term=\"skill-","data-term=\"word-col\""] {assert!(life.contains(named),"a life names {named}");}
    let weapon=saved.world.players[0].weapon.unwrap();
    let blade=sheet_in(&html,&context(&saved).key(Ref::Gear(weapon)));
    for named in ["data-ref=\"arm-"] {assert!(blade.contains(named),"an item links {named}");}
    let creature=sheet_in(&html,&Ref::Monster(saved.world.fights[0].monster).key());
    for named in ["data-ref=\"kind-"] {assert!(creature.contains(named),"a creature links {named}");}
    let place=sheet_in(&html,&Ref::Location(saved.content.population.start).key());
    assert!(place.contains("data-term=\"word-safe-haven\""),"a town names its ground");
    let field=sheet_in(&html,&Ref::Location(saved.content.locations.iter().find(|place|place.level_max>0).expect("a place with a level band").id).key());
    assert!(field.contains("data-term=\"word-level-band\""),"a place with a level band names it");
    // And each of those is explained exactly once in the page.
    for key in ["word-col","word-safe-haven"] {assert_eq!(html.matches(&format!("data-sheet=\"{key}\"")).count(),1,"{key}");}
}
#[test]
fn a_life_story_explains_the_wound_and_the_part_of_an_injury_it_tells() {
    use a2_analysis::told::Rule;
    let mut saved=fixture();
    let pack=&saved.battle;let body=pack.species[pack.bridge.as_ref().unwrap().player_species.index()].body;
    let wound=pack.wounds.iter().position(|wound|wound.permanent).expect("the pack has a wound that never mends");
    let part=1u8;
    let hurt=event(&mut saved,"lasting-injury",vec![PlayerId(0)],100);
    // The chronicle stores an injury as its part with the wound above it, offset so zero means the part is gone.
    saved.world.chronicle[hurt.index()].value=i32::from(part)|((i32::try_from(wound).unwrap()+1)<<8);
    let ctx=context(&saved);ctx.mention(Ref::Player(PlayerId(0)));
    let library=ctx.library();
    let story=section_of(sheet_in(&library,"p0"),"story").unwrap();
    let (wound_key,part_key)=(Ref::Term(Term::Rule(Rule::Wound(a2_battle::WoundId(wound as u8)))).key(),Ref::Term(Term::Rule(Rule::Part {body,part:a2_battle::PartId(part)})).key());
    assert!(story.contains(&format!("data-term=\"{wound_key}\""))&&story.contains(&format!("data-term=\"{part_key}\"")),"the injury's wound and part are terms in the life: {story}");
    assert_eq!(unlinked(story).matches(&a2_analysis::fights::injury_text(&saved.world,saved.world.chronicle[hurt.index()].value)).count(),1,"and it reads as it always did: {story}");
    assert!(entry_text(&library,&wound_key).contains("<dt>Heals in</dt><dd>never"));
}

/// What a sheet's markup says outside its links and outside what a telling quotes: the words
/// the sheet itself chose.
fn outside_links(html:&str)->String {
    let body=html.split_once('>').expect("a template has a tag").1;
    let mut out=String::new();let mut rest=body;
    while let Some(start)=rest.find("<a ") {
        out.push_str(&rest[..start]);
        rest=&rest[start+rest[start..].find("</a>").expect("a link closes")+4..];
    }
    out.push_str(rest);
    while let Some(start)=out.find("<m data-deferred-ref=\"") {
        let close=start+out[start..].find("</m>").expect("a deferred link closes")+"</m>".len();
        out.replace_range(start..close,"");
    }
    // A folded block's key is an address, not words.
    while let Some(start)=out.find(" data-fold=\"") {
        let close=start+" data-fold=\"".len()+out[start+" data-fold=\"".len()..].find('"').expect("a key closes")+1;
        out=format!("{}{}",&out[..start],&out[close..]);
    }
    // The name a folded block is headed by introduces a term and does not use it.
    while let Some(start)=out.find("<div class=\"fold\"") {
        let head=start+out[start..].find("<h4>").expect("a folded block has a head");
        let close=head+out[head..].find("</h4>").expect("a head closes");
        out=format!("{}{}",&out[..start],&out[close+"</h4>".len()..]);
    }
    // An entry of a glossary is headed by its name in the same way.
    while let Some(start)=out.find("<div class=\"gh\"><strong>") {
        let name=start+"<div class=\"gh\">".len();
        let close=name+out[name..].find("</strong>").expect("a name closes")+"</strong>".len();
        out=format!("{}<div class=\"gh\">{}",&out[..start],&out[close..]);
    }
    // A later mention in a card is the term as well: its words are not left plain.
    while let Some(start)=out.find("<span class=\"quiet\">") {
        let close=start+out[start..].find("</span>").expect("a quiet mention closes");
        out=format!("{}{}",&out[..start],&out[close+"</span>".len()..]);
    }
    let mut bare=String::new();let mut quoted=false;
    for letter in unlinked(&out).replace("&#39;","'").chars() {match letter {'“'=>quoted=true,'”'=>quoted=false,_=>if !quoted {bare.push(letter);}}}
    bare
}
#[test]
fn no_explanation_names_a_status_wound_gauge_or_stat_without_linking_it() {
    use a2_analysis::told::Rule;
    use a2_battle::pack::Effect;
    let saved=fixture();let pack=&saved.battle;
    let ctx=context(&saved);
    for term in every_term(&saved) {ctx.mention(term);}
    let library=ctx.library();
    // A technique that puts a status on someone says so with a link to it, whatever else it says.
    let mut applying=0;
    for (index,ability) in pack.abilities.iter().enumerate() {
        let mut applied=Vec::new();
        super::codex::each_effect(&ability.effects,&mut |effect|if let Effect::ApplyStatus {status,..}=effect {applied.push(*status);});
        let sheet=sheet_in(&library,&Ref::Term(Term::Rule(Rule::Ability(a2_battle::AbilityId(index as u16)))).key());
        for status in applied {
            let key=Ref::Term(Term::Rule(Rule::Status(status))).key();
            assert!(sheet.contains(&format!("<a data-term=\"{key}\"")),"{} applies {} and its entry does not link it",ability.name,pack.statuses[status.index()].name);
            applying+=1;
        }
    }
    assert!(applying>20,"the shipped techniques apply many statuses: {applying}");
    // And nowhere in any entry does the name of one stand as plain text. A word that is as often an ordinary word as the name of
    // a stat (a weapon's power, a technique for control) is not a name.
    let plain_words=["power","control"];
    let mut names:Vec<(String,&str)>=Vec::new();
    names.extend(pack.statuses.iter().map(|status|(status.name.replace('-'," "),"status")));
    names.extend(pack.wounds.iter().map(|wound|(wound.name.replace('-'," "),"wound")));
    names.extend(pack.gauges.iter().map(|gauge|(gauge.name.replace('-'," "),"gauge")));
    names.extend(pack.stats.iter().map(|stat|(stat.name.replace('-'," "),"stat")));
    names.retain(|(name,_)|!plain_words.contains(&name.as_str()));
    // A name that two terms share is not any one of them.
    let shared:Vec<String>=names.iter().filter(|(name,_)|names.iter().filter(|(other,_)|other==name).count()>1).map(|(name,_)|name.clone()).collect();
    let mut checked=0;
    for key in library.split("data-sheet=\"").skip(1).map(|rest|rest.split('"').next().unwrap()).filter(|key|key.contains('-')&&!key.starts_with("index-")) {
        let whole=sheet_in(&library,key);
        let text=outside_links(whole).to_lowercase();
        for (name,kind) in names.iter().filter(|(name,_)|!shared.contains(name)) {
            let found=text.match_indices(name.as_str()).any(|(at,_)|!text[..at].ends_with(|letter:char|letter.is_alphabetic())&&!text[at+name.len()..].starts_with(|letter:char|letter.is_alphabetic()));
            // An entry is about its own name and may say it plainly, and so may a sheet about the terms folded into it.
            let own=whole.contains(&format!("data-title=\"{}\"",proper_name(name)))||whole.split("<div class=\"fold\" data-fold=\"").skip(1).any(|fold|fold.split("<h4>").nth(1).and_then(|rest|rest.split("</h4>").next())==Some(proper_name(name).as_str()))
                ||whole.split("<div class=\"gent\" data-fold=\"").skip(1).any(|entry|entry.split("<strong>").nth(1).and_then(|rest|rest.split("</strong>").next())==Some(proper_name(name).as_str()));
            assert!(!found||own,"{key} says the {kind} `{name}` without linking it: {text}");
        }
        checked+=1;
    }
    assert!(checked>300,"every entry was read: {checked}");
}
/// A repeat mention opens nothing: the card already linked it. What the scan reads is
/// first mentions, so repeats are taken out with their words.
fn without_quiet(html:&str)->String {
    let mut out=html.to_owned();
    for open in ["<span class=\"ref quiet\"","<span class=\"quiet\""] {
        while let Some(start)=out.find(open) {
            let tag_end=start+out[start..].find('>').expect("a quiet mention opens")+1;
            let close=tag_end+out[tag_end..].find("</span>").expect("a quiet mention closes");
            out=format!("{}{}",&out[..start],&out[close+"</span>".len()..]);
        }
    }
    out
}
/// Every item kind the run follows is linked wherever a sheet names it: a name that
/// stands as plain text is a missing `mention`, which degrades to plain text on its
/// own where the run follows no such kind. Titles, tooltips, repeat mentions and the
/// deferred links of a calculation, which open as links, are not prose and are taken out before reading.
#[test]
fn no_sheet_names_a_followed_item_kind_without_linking_it() {
    use a2_analysis::works;
    for seed in [1,2] {
        let content=crate::test_support::content();let (pack,text)=battle();
        let world=corpus(seed).clone();let (story,story_program,recognised)=story_runtime(&content,&world);
        let run=SavedRun {release:crate::test_support::binding(),decisions:Vec::new(),root:"unused".into(),meta:fixture().meta,content:content.clone(),battle:pack.clone(),text:text.clone(),codex:a2_content::codex::CodexPack {world_fingerprint:story.world_fingerprint,lore:Default::default()},story,story_program,recognised,world:world.into(),inputs:vec![],floors:vec![]};
        let ctx=context(&run);
        for term in every_term(&run) {ctx.mention(term);}
        for work in works::notable(&run.world,&run.content) {ctx.mention(Ref::Work(work.event));}
        let library=ctx.library();
        // Every kind the run follows, by the words its sheet is headed by. A name two
        // kinds share names neither of them. All kind names are read longest first,
        // so a followed kind named inside an unfollowed kind's words is not blamed
        // for the longer kind standing plainly: `mention` already degrades where the
        // run follows no such kind.
        let mut kinds:Vec<(String,String)>=run.content.items.iter().filter(|item|ctx.has_sheet(Ref::Kind(item.id))).map(|item|(proper_name(&item.name),ctx.key(Ref::Kind(item.id)))).collect();
        let shared:Vec<String>=kinds.iter().filter(|(name,_)|kinds.iter().filter(|(other,_)|other==name).count()>1).map(|(name,_)|name.clone()).collect();
        kinds.retain(|(name,_)|!shared.contains(name));
        let mut all:Vec<String>=run.content.items.iter().map(|item|proper_name(&item.name)).collect();
        all.retain(|name|!shared.contains(name));
        all.sort();all.dedup();
        all.sort_by(|left,right|right.len().cmp(&left.len()).then(left.cmp(right)));
        let mut checked=0;let mut teaches=0;
        for key in library.split("data-sheet=\"").skip(1).map(|rest|rest.split('"').next().unwrap()).filter(|key|!key.starts_with("index-")&&!key.starts_with("directory-")) {
            let whole=sheet_in(&library,key);
            // A sheet's own heading names its subject plainly by design.
            let whole=whole.split_once("<h1>").map_or(whole.to_owned(),|(before,rest)|format!("{before}{}",rest.split_once("</h1>").map_or(rest,|(_,after)|after)));
            let text=without_tags(&without_quiet(&outside_links(&whole)));
            let mut covered:Vec<(usize,usize)>=Vec::new();
            for name in &all {
                let own=kinds.iter().find(|(known,_)|known==name).map(|(_,key)|key.clone());
                // A name inside a longer kind's words belongs to the longer kind, which is read first.
                let mut at=0;let mut found_at=None;
                while let Some(rel)=text[at..].find(name.as_str()) {
                    let abs=at+rel;
                    let bounded=!text[..abs].ends_with(|letter:char|letter.is_alphanumeric())&&!text[abs+name.len()..].starts_with(|letter:char|letter.is_alphanumeric());
                    at=abs+name.len().max(1);
                    if bounded&&!covered.iter().any(|(start,end)|abs>=*start&&abs+name.len()<=*end)&&own.as_deref().is_some_and(|own|own!=key) {found_at=Some(abs);break;}
                }
                for (start,_) in text.match_indices(name.as_str()) {covered.push((start,start+name.len()));}
                assert!(found_at.is_none(),"seed {seed} sheet {key} says `{name}` without linking it: ...{}...",found_at.map(|at|text.get(at.saturating_sub(60)..(at+120).min(text.len())).unwrap_or("")).unwrap_or(""));
            }
            if whole.contains("What it teaches") {
                teaches+=1;
                let id=a2_base::ids::EventId(key[1..].parse().expect("a work sheet is keyed by its event"));
                let event=&run.world.chronicle[id.index()];
                if let Some(item)=event.item {
                    let kind=run.world.items[item.index()].kind;
                    if let Some(book)=run.content.books.iter().find(|book|book.item==kind) {
                        for recipe in &book.teaches {
                            if let a2_content::Made::Item(kind)=run.content.recipes[recipe.index()].makes {
                                if ctx.has_sheet(Ref::Kind(kind)) {
                                    assert!(whole.contains(&format!("data-ref=\"{}\"",ctx.key(Ref::Kind(kind)))),"seed {seed} sheet {key} teaches {} without linking it",run.content.items[kind.index()].name);
                                }
                            }
                        }
                    }
                }
            }
            checked+=1;
        }
        assert!(checked>50,"two eight-day runs write many sheets: {checked}");
        assert!(teaches>0,"two eight-day runs lend, read or buy books that teach: {teaches}");
    }
}
#[test]
fn a_player_sheet_lists_only_what_is_worn_and_a_fighter_does_not_list_what_was_carried() {
    let mut saved=fixture();
    let weapon=saved.world.players[0].weapon.unwrap();
    // A plain one: a thing of note is named in a block of its own, whether or not it is worn.
    let spare=saved.content.items.iter().find(|item|item.kind==a2_content::ItemKind::Weapon&&saved.world.items[weapon.index()].kind!=item.id&&item.rarity<=a2_content::ItemRarity::Common).expect("a second plain weapon exists").id;
    // A second weapon among the player's things is not equipment until it is wielded.
    let item=a2_base::ids::ItemId(u32::try_from(saved.world.items.len()).unwrap());
    let mut piece=saved.world.items[weapon.index()].clone();piece.id=item;piece.kind=spare;
    saved.world.items.push(piece);saved.world.players[0].unique_items.push(item);saved.world.ledger.items[spare.index()].sources[a2_sim::ledger::Source::Birth as usize]+=1;
    let html=render(&saved);
    let sheet=sheet_in(&html,"p0");
    let kit=section_of(sheet,"kit").expect("what they have is a part of the sheet");
    assert!(kit.contains("<span>Equipped</span>")&&kit.contains(&format!("data-ref=\"{}\"",Ref::Kind(saved.world.items[weapon.index()].kind).key()))&&!kit.contains(&format!("data-ref=\"g{}\"",item.0)),"{kit}");
    // Nor is a pack's emptiness a thing to say.
    saved.world.players[0].inventory.clear();
    // A pack is drawn for what is in it: with only the remedies of the shelf left it shows those, and never says it is empty.
    let emptied=render(&saved);let emptied=sheet_in(&emptied,"p0");
    assert!(section_of(emptied,"kit").is_some_and(|kit|kit.split("<span>Pack</span>").nth(1).is_none_or(|pack|pack.contains("data-kind=\"item\"")))&&!emptied.contains("Empty.")&&!emptied.contains(">empty<"),"{emptied}");
    // A made part that is worn is.
    saved.world.players[0].fighting.injuries.push(a2_sim::bridge::Wounding {prosthetic:Some(item),..a2_sim::bridge::Wounding::fresh(1,None,3,true,true,SimTime(0),None)});
    let worn=sheet_in(&render(&saved),"p0").to_owned();
    assert!(section_of(&worn,"kit").is_some_and(|kit|kit.contains(&format!("data-ref=\"g{}\"",item.0))),"{worn}");
}
#[test]
fn every_armor_slot_names_its_worn_piece_and_empty_slots_are_clear() {
    let mut saved=fame_fixture().clone();
    // Someone among the first in the standings, who alone have a kit on their sheet.
    let player=Standings::new(&saved).order.iter().copied().take(10).find(|id|saved.world.players[id.index()].is_alive()&&saved.world.players[id.index()].weapon.is_some()).unwrap();
    let page=format!("p{}",player.0);
    saved.world.players[player.index()].armor=Default::default();
    let mut pieces=Vec::new();
    for (index,&slot) in a2_base::ArmorSlot::ALL.iter().enumerate() {
        let kind=saved.content.items.iter().find(|kind|kind.armor_slot==Some(slot)).expect("each slot has authored armor").id;
        let item=a2_base::ids::ItemId(u32::try_from(saved.world.items.len()).unwrap());
        let mut piece=saved.world.items[saved.world.players[player.index()].weapon.unwrap().index()].clone();
        piece.id=item;piece.kind=kind;piece.plus=0;piece.durability=u16::try_from(31+index).unwrap();
        saved.world.items.push(piece);saved.world.players[player.index()].unique_items.push(item);
        // The piece is made out of nothing, and the world's books are told so, as the page checks them.
        saved.world.ledger.items[kind.index()].sources[a2_sim::ledger::Source::Made as usize]+=1;
        saved.world.players[player.index()].armor.set(slot,Some(item));
        pieces.push((slot,item,kind));
    }
    let html=render(&saved);let sheet=entry_in(&html,"world",&page);
    // What is worn is under Equipped, a piece each; its wear and defense are in its own tooltip.
    let kit=section_of(sheet,"kit").expect("what they have is a part of the sheet");
    for &(slot,item,_) in &pieces {
        assert!(kit.contains(&format!("data-ref=\"g{}\"",item.0)),"{} names its own worn piece: {kit}",slot.name());
    }
    saved.world.players[player.index()].armor=Default::default();
    let empty=render(&saved);let sheet=entry_in(&empty,"world",&page);
    // A slot with nothing in it is not drawn: what is empty is not mentioned.
    let kit=section_of(sheet,"kit").expect("what they have is a part of the sheet");
    for &(slot,item,_) in &pieces {
        assert!(!kit.contains(&format!("data-ref=\"g{}\"",item.0))&&!kit.contains(">none<"),"{} is clearly unworn: {kit}",slot.name());
    }
}
#[test]
fn the_world_sidebar_links_to_one_floor_guide_that_opens_a_complete_directory() {
    let mut saved=fixture();event(&mut saved,"death",vec![PlayerId(0)],100);
    for (index,player) in saved.world.players.iter_mut().enumerate() {player.body.xp=u32::try_from(index*11).unwrap();}
    let html=render(&saved);
    let sidebar=html.split("<aside class=\"world-sidebar\">").nth(1).unwrap().split("</aside>").next().unwrap();
    assert!(sidebar.contains("data-shortcut=\"search\"")&&sidebar.contains("data-shortcut=\"world\"")&&sidebar.contains("data-chapter=\"chapter-"),"search, the floor guide and the chapters are reachable from the guide: {sidebar}");
    assert!(!sidebar.contains("guide-link")&&sidebar.contains(">People</a>"),"the floor guide is opened by its shortcut and by the People link, not a card in the sidebar");
    assert!(!html.contains("class=\"toc\"")&&!html.contains("id=\"standings\"")&&!html.contains("The ten strongest"));
    let tab=tabs(&saved).last().unwrap().key.clone();
    let guide=entry_in(&html,&tab,"directory-floor");
    assert!(guide.contains("<h2><span>Players</span>")&&guide.contains("<h2><span>Bestiary</span>")&&guide.contains("<h2><span>Places</span>")&&guide.contains("class=\"bosses\""),"the guide's first screen has its columns and its band of bosses");
    let directory=entry_in(&html,&tab,"directory-all");
    let players:Vec<_>=directory.split("data-ref=\"p").skip(1).map(|rest|rest.split('"').next().unwrap().parse::<u32>().unwrap()).collect();
    let expected:Vec<_>=Standings::new(&saved).order.iter().map(|id|id.0).collect();
    assert_eq!(players[..expected.len().min(10)],expected[..expected.len().min(10)],"the complete directory begins in XP rank order");
    let mut everyone=players.clone();everyone.sort_unstable();
    let mut listed=expected.clone();listed.sort_unstable();
    assert_eq!(everyone,listed,"every person the tab lists is named once");
    assert!(directory.contains("<h2>People")&&directory.contains("<h2>Places")&&directory.contains("<h2>Creatures")&&directory.contains("<h2>Bosses"),"every kind of thing has its part of the directory");
    assert_eq!(directory.matches("data-kind=\"monster\"").count(),saved.content.monsters.len(),"every compiled creature is named");
    let unvisited=entry_in(&html,&tab,"index-places");
    assert_eq!(directory.matches("data-kind=\"location\"").count()+unvisited.matches("data-kind=\"location\"").count(),saved.content.locations.len(),"every place is named, in the directory or in the places no one has been to");
    assert_eq!(directory.matches("data-kind=\"boss\"").count(),saved.content.bosses.len(),"every boss is named");
    for monster in &saved.content.monsters {assert!(html.contains(&format!("data-sheet=\"m{}\"",monster.id.0)),"{} has an entry",monster.name);}
    assert!(html.contains("<title>A world history · seed 1</title>"),"the seed rides in the title");
    for gone in ["A single world","A recorded history","words ·","it needs no network","colophon","In this history","Everything in this history","<p class=\"label\">Chapter","The world at work","All four columns","class=\"tl-plot traffic\""] {assert!(!html.contains(gone),"{gone} tells the reader nothing");}
    let style=Assets::built_in().style.as_str();
    assert!(style.contains("grid-template-columns: 200px minmax(0, 1fr); gap: var(--s5); }")&&style.contains(".world-sidebar { position: sticky;"),"the world guide stays beside the story as it scrolls");
    assert!(include_str!("app.js").contains(".chapter-nav a[data-chapter]"),"the script marks the section being read");
}
#[test]
fn the_guide_and_inspectors_distinguish_field_bosses_from_floor_bosses() {
    let saved=fame_fixture();let mut ctx=context(saved);ctx.reached=Some(1);
    let bullbous=saved.content.bosses.iter().find(|boss|boss.name=="Bullbous Bow").unwrap();
    let asterius=saved.content.bosses.iter().find(|boss|boss.name=="Asterius The Taurus King").unwrap();
    assert!(bullbous.field&&!asterius.field,"the shipped bosses have different progression roles");
    assert!(!ctx.reached_boss(bullbous.id),"Floor 2's field boss is hidden until its floor is reached");
    let first=sheet(&ctx,Ref::Directory(sheets::Directory::Floor));
    assert!(!first.contains(&format!("data-ref=\"b{}\"",bullbous.id.0)),"the first-floor guide excludes later field bosses");
    let mut ctx=context(saved);ctx.reached=Some(2);
    assert!(ctx.reached_boss(bullbous.id),"Floor 2's field boss appears when its floor is reached");
    let field=sheet(&ctx,Ref::Boss(bullbous.id));
    let floor=sheet(&ctx,Ref::Boss(asterius.id));
    assert!(field.contains("data-eyebrow=\"Field boss\"")&&!field.contains("data-eyebrow=\"Floor 2 boss\""),"Bullbous is the field boss: {field}");
    assert!(floor.contains("data-eyebrow=\"Floor 2 boss\""),"Asterius clears the floor: {floor}");
    let lapis=saved.content.locations.iter().find(|place|place.name=="Lapis Labyrinth").unwrap();
    let fallen=|id:a2_base::ids::BossId|saved.world.bosses[id.index()].fallen.is_some();
    let (opens,clears_the_floor)=if fallen(bullbous.id) {("opened","cleared the floor")} else {("opens","clears the floor")};
    let floor_clears=if fallen(asterius.id) {"cleared the floor"} else {"clears the floor"};
    assert!(field.contains(opens)&&field.contains(&format!("data-ref=\"l{}\"",lapis.id.0))&&!field.contains(clears_the_floor),"the field boss opens its barred labyrinth level: {field}");
    assert!(floor.contains(floor_clears)&&!floor.contains(&format!("data-ref=\"l{}\"",lapis.id.0)),"the floor boss clears its floor: {floor}");
    let directory=sheet(&ctx,Ref::Directory(sheets::Directory::Complete));
    assert!(directory.contains("<h2>Bosses</h2>"),"the part lists both roles: {directory}");
    let guide=sheet(&ctx,Ref::Directory(sheets::Directory::Floor));
    for (boss,role,shown) in [(bullbous,"floor 2 · field boss","Floor 2 field boss"),(asterius,"floor 2 · floor boss","Floor 2")] {
        let status=saved.world.bosses[boss.id.index()].fallen.map_or_else(||"standing".to_owned(),|(time,_)|format!("fell day {}",time.day()));
        let row=directory.split(&format!("data-ref=\"b{}\"",boss.id.0)).nth(1).unwrap().split("</div>").next().unwrap();
        assert!(row.contains(&format!("<span class=\"detail\">{role}</span>"))&&row.contains(&format!("<span class=\"detail\">{status}</span>")),"{} has its role beside its status: {row}",boss.name);
        let band=guide.split(&format!("data-ref=\"b{}\"",boss.id.0)).nth(1).unwrap().split("</div>").next().unwrap();
        assert!(band.contains(&format!("<span class=\"detail\">{shown} · {status}</span>")),"{} is told on the guide's band: {band}",boss.name);
    }
    assert_eq!(directory.matches("data-kind=\"boss\"").count(),saved.content.bosses.iter().filter(|boss|ctx.reached_boss(boss.id)).count(),"both boss roles remain in the directory");
}
#[test]
fn a_floor_capped_guide_excludes_bosses_outside_the_runtime_order() {
    let mut content=crate::test_support::content().clone();
    content.floors.retain(|floor|floor.number<=2);
    content.population.count=6;content.population.cast=false;
    content.resolve_runtime().unwrap();
    let (pack,text)=battle();let world=crate::test_support::told_world(&content,pack,1);world.validate_invariants().unwrap();
    let (story,story_program,recognised)=story_runtime(&content,&world);
    let meta=RunMeta {run_mode:a2_sim::barrier::RunMode::Serial,format:RUN_FORMAT,seed:1,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),battle_fingerprint:a2_sim::world::hex(&world.battle_fp),code:crate::storage::code_identity().unwrap(),players:6,day_cap:0,end_reason:"running".into(),final_hash:a2_sim::world::hex(&world.hash()),elapsed_micros:0,profile:None,floors:Vec::new()};
    let saved=SavedRun {release:crate::test_support::binding(),decisions:Vec::new(),root:"unused".into(),meta,content,battle:pack.clone(),text:text.clone(),codex:a2_content::codex::CodexPack {world_fingerprint:story.world_fingerprint,lore:Default::default()},story,story_program,recognised,world:world.into(),inputs:vec![],floors:vec![]};
    let boss=|name:&str|saved.content.bosses.iter().find(|boss|boss.name==name).unwrap();
    let built=[boss("Bullbous Bow"),boss("Asterius The Taurus King")];
    let future=[boss("Nephila Regina"),boss("Nerius The Evil Treant")];
    for boss in future {
        assert!(!saved.content.runtime.boss_order().contains(&boss.id),"the native floor cap excludes {}",boss.name);
        assert!(a2_analysis::floors::of_location(&saved.content,boss.location).is_none(),"its authored location remains outside the built floor index");
    }
    for reached in [Some(2),None] {
        let mut ctx=context(&saved);ctx.reached=reached;
        let directory=sheet(&ctx,Ref::Directory(sheets::Directory::Floor));
        for boss in built {assert!(directory.contains(&format!("data-ref=\"b{}\"",boss.id.0)),"{} remains visible with reached={reached:?}",boss.name);}
        for boss in future {assert!(!directory.contains(&format!("data-ref=\"b{}\"",boss.id.0)),"{} must not leak into the capped guide with reached={reached:?}",boss.name);}
        assert_eq!(directory.matches("data-kind=\"boss\"").count(),saved.content.runtime.boss_order().len(),"the capped guide lists the native world's bosses");
    }
}
#[test]
fn tooltips_wait_for_hover_intent_are_one_level_deep_and_say_something() {
    let script=include_str!("app.js");
    assert!(script.contains("const HOVER_DELAY = 120;")&&!script.contains("GRACE")&&!script.contains("closingTimer"),"hover waits briefly before opening, with no delayed exit");
    assert!(script.contains("const shown = [];")&&!script.contains("let shown = null;"),"the open tooltips form a chain, outermost first");
    assert!(script.contains("pendingTarget = target;")&&script.contains("if (pendingTarget !== target) return;")&&script.contains("openTip(target, pointer);"),"a quick pass over a mention cancels before the tooltip appears");
    assert!(script.contains("const depth = tipDepth(target);")&&script.contains("closeTip(depth);"),"a tooltip is opened at its own depth");
    let pointerout=script.split("document.addEventListener('pointerout'").nth(1).unwrap_or("");
    assert!(pointerout.contains("holder.contains(into)")&&pointerout.contains("shown.slice(at + 1).some(tip => tip.el.contains(into))")&&pointerout.contains("closeTip(at);"),"leaving a tooltip closes it and those opened from it, unless the pointer goes into one of them");
    let pointerover=script.split("document.addEventListener('pointerover'").nth(1).unwrap().split("document.addEventListener('pointerout'").next().unwrap();
    assert!(pointerover.contains("const depth = tipDepth(event.target);")&&pointerover.contains("closeTip(depth + 1);"),"hovering a tooltip keeps it and the chain that led to it, and closes any opened from it");
    let close_previous=pointerover.find("closeTip(depth);").unwrap();
    let schedule_next=pointerover.find("scheduleTip(mention, event);").unwrap();
    assert!(close_previous<schedule_next,"moving to a different mention closes the tooltips beyond it before the new delay");
    // A tooltip is one level deep: a mention inside one is a link and opens no tooltip of its own.
    assert!(pointerover.contains("if (mention && depth === 0) scheduleTip(mention, event);"),"a mention inside a tooltip schedules none");
    assert!(script.contains("if (tipDepth(target) === 0 && !handingBack) openTip(target, null);")||script.contains("tipDepth(target) === 0 && !handingBack"),"nor does focus on one");
    // Nothing to say beyond the name the mention shows: no tooltip. The lede that stands for a tooltip carries no links.
    assert!(script.contains("if (texts.length === 0 && effects.length === 0 && !target.dataset.note) return;"));
    assert!(script.contains("for (const link of text.querySelectorAll(MENTION)) link.replaceWith(link.textContent);"));
    // An entry that is only its tooltip is pinned by a click; a why is a link like any other and opens its sheet.
    assert!(script.contains("dataset.only === 'tip'")&&script.contains("openTip(mention, null, true);")&&!script.contains("toggleWhy"));
    let style=Assets::built_in().style.as_str();
    assert!(!style.contains("tip-timer")&&!style.contains("tip-grace"),"immediate exit needs no grace timer");
    assert!(style.contains(".tip[data-side=\"above\"]::before { top: 100%; }")&&style.contains(".tip[data-side=\"below\"]::before { bottom: 100%; }"),"the transparent bridge lets the pointer enter the tooltip with immediate exit");
    // Focus still shows a tooltip, which describes its term; Escape closes the topmost thing, a tooltip before a dialog.
    assert!(script.contains("document.addEventListener('focusin'")&&script.contains("target.setAttribute('aria-describedby', el.id);"));
    let escape=script.split("if (event.key === 'Escape' ||").nth(1).unwrap();
    assert!(escape.find("closeTip()").unwrap()<escape.find("closeTop()").unwrap());
}
#[test]
fn common_gauges_do_not_expand_the_codex_to_unused_weapon_techniques() {
    use a2_analysis::told::Rule;
    let saved=fixture();
    let family=saved.battle.families.iter().find(|family|family.name=="katana").unwrap();
    let technique=family.abilities[0];
    let key=Ref::Term(Term::Rule(Rule::Ability(technique))).key();
    let ctx=context(&saved);
    ctx.mention(Rule::Gauge(saved.battle.core.vitality));
    let library=ctx.library();
    assert!(!library.contains(&format!("data-sheet=\"{key}\"")),"a shared gauge must not pull in an unused technique");
    ctx.mention(Rule::Ability(technique));
    let library=ctx.library();
    assert!(library.contains(&format!("data-sheet=\"{key}\"")),"a mentioned technique is still explained");
    for target in library.split("data-term=\"").skip(1).chain(library.split("data-ref=\"").skip(1)).map(|rest|rest.split('"').next().unwrap()) {
        assert!(library.contains(&format!("data-sheet=\"{target}\"")),"{target} has a linked explanation");
    }
}

/// The page with every calculation view taken out: what is left is what a reader is told
/// without asking for the arithmetic.
fn without_calculations(html:&str)->String {
    // A move's working is a labelled list; a blow's old calculation block is a div. Both are cut.
    let mut out=html.to_owned();
    for (open,close) in [("<dl class=\"calc\">","</dl>"),("<div class=\"calc\">","</div>")] {
        let mut parts=out.split(open);
        let mut kept=parts.next().unwrap().to_owned();
        for part in parts {kept.push_str(part.split_once(close).expect("a calculation view closes").1);}
        out=kept;
    }
    out
}
#[test]
fn a_real_runs_report_says_quantities_in_words_outside_its_calculation_views() {
    let content=crate::test_support::content();let (pack,text)=battle();
    let mut world=corpus(3).clone();
    // Someone the standings name, alive and practiced at a slotted skill, so their sheet is in the page.
    let (story,story_program,recognised)=story_runtime(&content,&world);
    let run=SavedRun {release:crate::test_support::binding(),decisions:Vec::new(),root:"unused".into(),meta:fixture().meta,content:content.clone(),battle:pack.clone(),text:text.clone(),codex:a2_content::codex::CodexPack {world_fingerprint:story.world_fingerprint,lore:Default::default()},story,story_program,recognised,world:world.clone().into(),inputs:vec![],floors:floors_completed(&world,3)};
    let practiced=|player:&a2_sim::state::Player|player.slots.iter().flatten().find_map(|skill|player.proficiency.get(skill).filter(|held|held.get()>0).map(|held|(*skill,i32::from(held.get()))));
    let (player,(skill,held))=Standings::new(&run).order.iter().take(10).find_map(|id|{let player=&world.players[id.index()];practiced(player).filter(|_|player.is_alive()).map(|found|(*id,found))}).expect("one of the ten strongest is alive and practiced");
    let condition=content.conditions.iter().find(|condition|condition.graded).expect("the pack has a graded condition");
    world.apply_condition(player,condition.id,3);
    let habit=&content.habits[0];
    world.use_habit(player,habit.id);
    let saved=SavedRun {world:world.into(),..run};
    let html=render(&saved);
    assert!(html.contains("<dl class=\"calc\">"),"the run kept a fight with arithmetic to fold away");
    let told=without_calculations(&html);
    for counted in ["‰","permille","Permille"] {
        let at=told.find(counted);
        assert!(at.is_none(),"the page says {counted} outside a calculation: …{}…",at.map_or("",|at|{let from=told[..at].char_indices().rev().nth(160).map_or(0,|(index,_)|index);&told[from..(at+160).min(told.len())]}));
    }
    let sheet=unlinked(entry_in(&html,"world",&Ref::Player(player).key()));
    assert!(sheet.contains(&format!("{} {}",condition.title,scales::numeral(3))),"the condition and its grade: {sheet}");
    let reading=scales::read(content,ScaleName::SkillProficiency,held);
    assert!(reading.rank().is_some(),"a practiced skill has a rank");
    // A skill is read as its rank, and a habit is no part of what a sheet tells: its figure is in the tallies that hold it.
    assert!(sheet.contains(&format!("{} {}",content.skills[skill.index()].name.replace('-'," "),reading.rank().unwrap_or(reading.word()))),"a skill reads as its rank, {}: {sheet}",reading.short());
    let _=habit;
    // The condition opens what it means.
    let linked=entry_in(&html,"world",&Ref::Player(player).key());
    assert!(linked.contains(&format!("data-term=\"{}\"",Ref::Term(Term::Condition(condition.id)).key())));
    entry_in(&html,"world",&Ref::Term(Term::Condition(condition.id)).key());
}
#[test]
fn a_condition_is_explained_from_its_definition_and_shown_on_whoever_enters_a_fight_in_it() {
    use a2_analysis::told::Rule;
    let mut saved=fixture();
    // A condition the fight rules know: whoever carries it enters a fight in its status.
    let (condition,status)=saved.world.links.conditions.iter().enumerate().find_map(|(index,status)|status.map(|status|(&saved.content.conditions[index],status))).map(|(condition,status)|(condition.clone(),status)).expect("the fight rules mirror a condition");
    saved.world.apply_condition(PlayerId(1),condition.id,2);
    let death=event(&mut saved,"death",vec![PlayerId(0)],100);
    let pushed_fight=kept_fight(&saved,vec![death]);saved.world.fights.push(pushed_fight);
    assert_eq!(saved.world.fights[0].setup.combatants[1].start_statuses.iter().map(|(status,_)|*status).collect::<Vec<_>>(),vec![status]);
    let ctx=context(&saved);ctx.mention(Ref::Fight(FightId(0)));ctx.mention(Term::Condition(condition.id));
    let library=ctx.library();
    let (status_key,condition_key)=(Ref::Term(Term::Rule(Rule::Status(status))).key(),Ref::Term(Term::Condition(condition.id)).key());
    let roster=sheet_in(&library,"e0").split("data-roster").nth(1).unwrap().split("data-battle-sheet").next().unwrap();
    let entries:Vec<&str>=roster.split("<div class=\"card").skip(1).collect();
    assert!(!entries[0].contains("Came in"),"the one who carried nothing enters as they are: {}",entries[0]);
    let grade=if condition.graded {format!(" {}",scales::numeral(2))} else {String::new()};
    assert!(entries[1].contains("<span class=\"k\">Came in</span>")&&entries[1].contains(&format!("<a data-term=\"{status_key}\"")),"the condition they carried in is the status it enters a fight as: {}",entries[1]);
    assert!(unlinked(entries[1]).contains(&format!("{grade}</p>")),"a graded condition says its grade: {}",entries[1]);
    assert!(!entries[1].contains("meta carried"),"what was carried is a fact row, not a status line under the name: {}",entries[1]);
    // The way of fighting each went in with is a term of the engine, not of the story: the cards leave it out.
    assert!(!roster.contains("Fights as"),"{roster}");
    // The entry says what the definition says: its line, how long, what it changes and what it becomes.
    let text=entry_text(&library,&condition_key);
    assert!(text.contains(&condition.describe)&&text.contains(&format!("<dt>Duration</dt><dd>{}",scales::duration(u32::from(condition.lasts_minutes)))),"{text}");
    if let Some(told)=&condition.in_a_fight {assert!(text.contains(told.as_str()),"{text}");}
    assert!(sheet_in(&library,&condition_key).contains(&format!("data-term=\"{status_key}\"")),"the status it enters a fight as is linked");
    if let Some(slot)=condition.slot {assert!(text.contains(&format!("<dt>Slot</dt><dd>{}",slot.name())),"{text}");}
    if let Some(next)=condition.then {assert!(text.contains(&format!("<dt>Becomes</dt><dd>{} when it runs out",saved.content.conditions[next.index()].title)),"{text}");}
}
#[test]
fn what_a_condition_changes_is_said_in_words() {
    use a2_base::ids::{ConditionId,HabitId};
    use a2_content::stats::{ConditionSlot,FightAttribute,ModifierDef,ModifierKind,Stat,StressCauseName};
    let mut saved=fixture();
    let skill=saved.content.skills[0].id;
    let modifier=|stat,kind,amount,per_level|ModifierDef {stat,kind,amount,per_level};
    let id=ConditionId(u16::try_from(saved.content.conditions.len()).unwrap());
    saved.content.conditions.push(a2_content::ConditionDef {id,name:"test-fare".into(),title:"Test fare".into(),slot:Some(ConditionSlot::Meal),describe:"A plate set down for the telling of it.".into(),lasts_minutes:90,graded:true,
        modifiers:vec![modifier(Stat::FatigueRate,ModifierKind::Scale,-15,true),modifier(Stat::MendingRate,ModifierKind::Scale,125,false),modifier(Stat::StressGainFrom(a2_base::ids::StressCauseId(StressCauseName::Unfed as u16)),ModifierKind::Scale,40,false),
            modifier(Stat::Speed(skill),ModifierKind::Flat,-100,false),modifier(Stat::HabitGain(HabitId(0)),ModifierKind::Scale,500,false),modifier(Stat::ShakenAt,ModifierKind::Flat,5,true),modifier(Stat::Fight(FightAttribute::Will),ModifierKind::Flat,1,true),modifier(Stat::ComfortNeed,ModifierKind::Flat,-1,false),modifier(Stat::Persuasion,ModifierKind::Scale,200,false)],
        in_a_fight:None,then:None});
    saved.world.links.conditions.push(None);
    let ctx=context(&saved);ctx.mention(Term::Condition(id));
    let library=ctx.library();
    let text=entry_text(&library,&Ref::Term(Term::Condition(id)).key());
    let changes=text.split("<dt>Effect</dt><dd>").nth(1).expect("its changes are a row").split("</dd>").next().unwrap();
    let habit=&saved.content.habits[0].title;let skill=saved.content.skills[skill.index()].name.replace('-'," ");
    assert_eq!(changes,format!("tires 1.5% slower per grade; wounds mend 12.5% faster; takes 4% more stress from going unfed; works 10% slower at {skill}; {habit} takes hold 50% faster; nerve is shaken 5 points of stress later per grade; +1 will in a fight per grade; needs 1 point less comfort; persuades 20% better"));
    assert!(text.contains("<dt>Duration</dt><dd>1 h 30 min</dd>")&&text.contains("<dt>Grades</dt><dd>I to V</dd>"),"{text}");
}
#[test]
fn a_person_sheet_says_who_they_are_and_every_family_of_trait_opens_an_entry_that_is_right_for_it() {
    use a2_base::Permille;
    let mut saved=fixture();
    let content=saved.content.clone();
    let named=|name:&str|content.traits.iter().find(|def|def.name==name).unwrap();
    let background=content.backgrounds.iter().find(|def|def.name=="kendo-club-member").unwrap();
    let (bold,hardy,frail,insects,sword,parry)=(named("boldness"),named("hardy"),named("tires-easily"),named("afraid-of-insects"),named("aptitude-sword"),named("knack-parry"));
    let player=&mut saved.world.players[0];
    for value in player.traits.values_mut() {*value=Permille::new(500);}
    player.traits.insert(bold.id,Permille::new(120));
    player.sheet.background=background.id;player.sheet.age=16;player.sheet.comfort_food=background.comfort_foods[0];
    player.sheet.traits=vec![(hardy.id,2),(insects.id,1),(sword.id,3),(parry.id,1)];player.sheet.traits.sort();
    event(&mut saved,"death",vec![PlayerId(0)],100);
    let ctx=context(&saved);ctx.mention(Ref::Player(PlayerId(0)));ctx.mention(Term::Trait(frail.id));
    let library=ctx.library();
    let sheet=sheet_in(&library,"p0");
    let outside=background.first_line.replace("{age}","16");
    let who=section_of(sheet,"character").unwrap();
    // The outside story is the sheet's opening line, so it is not a row as well.
    // The sheet opens on who they were, as a sentence, and the opening line says it once: the character has no row for it.
    let capital=format!("{}{}",outside[..1].to_uppercase(),&outside[1..]);
    assert!(unlinked(sheet).contains(&format!("<p class=\"lede\">{capital}. They were {} and hardy, afraid of insects.",bold.low[3].to_lowercase())),"the sheet tells the outside story once");
    assert_eq!(unlinked(who),format!("<div class=\"kv\"><span class=\"k\">Temperament</span><span>{}</span></div><div class=\"kv\"><span class=\"k\">Gifts</span><span>Hardy II · Sword Aptitude III</span></div><div class=\"kv\"><span class=\"k\">Knacks</span><span>Parry I</span></div><div class=\"kv\"><span class=\"k\">Fears</span><span>Afraid of insects I</span></div><div class=\"kv\"><span class=\"k\">Comfort food</span><span>{}</span></div>",
        bold.low[3],content.comfort_foods[background.comfort_foods[0].index()]),"an axis in its middle band is not listed");
    let key=|term:Term|Ref::Term(term).key();
    for term in [Term::Trait(bold.id),Term::Trait(hardy.id),Term::Trait(insects.id),Term::Trait(sword.id),Term::Trait(parry.id)] {assert!(who.contains(&format!("data-term=\"{}\"",key(term))),"{} opens from the sheet",key(term));}
    // Each entry says what its kind of trait is, in the pack's words and the stats' own.
    let row=|text:&str,label:&str|text.split(&format!("<dt>{label}</dt><dd>")).nth(1).map(|rest|rest.split("</dd>").next().unwrap().to_owned());
    let entry=|term:Term|{let key=key(term);(sheet_in(&library,&key).split("data-eyebrow=\"").nth(1).unwrap().split('"').next().unwrap().to_owned(),entry_text(&library,&key))};
    let (eyebrow,text)=entry(Term::Trait(bold.id));
    assert!(eyebrow=="Temperament"&&text.contains("data-title=\"Courage\"")&&text.contains(&bold.describe),"{text}");
    assert_eq!((row(&text,"Toward one end"),row(&text,"Toward the other")),(Some("I Wary · II Cautious · III Timid · IV Fearful · V Craven".into()),Some("I Bold · II Brave · III Daring · IV Fearless · V Audacious".into())));
    assert!(row(&text,"Moved by").is_some()&&row(&text,"Points cost").is_none()&&row(&text,"Held by").is_none(),"an axis drifts and has no price: {text}");
    let (eyebrow,text)=entry(Term::Trait(hardy.id));
    assert!(eyebrow=="Gift"&&text.contains(&hardy.describe),"{text}");
    // What is true of every gift, and of every axis, is said once under the family's own word and not in each entry.
    let (_,gift)=entry(Term::Word(Word::Gift));let (_,temperament)=entry(Term::Word(Word::Temperament));
    assert!(gift.contains("at level I to V")&&gift.contains("Fixed after arrival")&&!text.contains("at level I to V"),"{gift}");
    assert!(temperament.contains(&format!("at most {} from where it began",scales::percent(i64::from(content.tuning.trait_drift_limit))))&&!entry(Term::Trait(bold.id)).1.contains("from where it began"),"{temperament}");
    assert!(who.contains(&format!("data-term=\"{}\"",key(Term::Word(Word::Gift))))&&who.contains(&format!("data-term=\"{}\"",key(Term::Word(Word::Temperament)))),"the family labels open their words");
    assert_eq!(row(&text,"Levels").unwrap(),"Hardy at every level, I to V");
    assert_eq!(row(&text,"Points cost").unwrap(),"I 2 · II 6 · III 12 · IV 20 · V 30");
    assert_eq!((row(&text,"Opposite").unwrap(),row(&text,"Points back")),("Tires easily (nobody holds both)".to_owned(),None));
    assert!(text.contains(" per level")&&row(&text,"Comes with").unwrap().contains("Athlete"),"{text}");
    assert_eq!(row(&text,"Held by").unwrap(),format!("{} of 6 players",saved.world.players.iter().filter(|player|player.sheet.level(hardy.id)>0).count()));
    let (eyebrow,text)=entry(Term::Trait(frail.id));
    assert_eq!((eyebrow.as_str(),row(&text,"Points back").unwrap(),row(&text,"Points cost")),("Flaw","I 2 · II 6 · III 12 · IV 20 · V 30".to_owned(),None));
    let (eyebrow,text)=entry(Term::Trait(insects.id));
    assert_eq!((eyebrow.as_str(),text.contains("Fear of large insects, swarms and webbed nests."),row(&text,"Points back").unwrap()),("Fear",true,"I 1 · II 3 · III 6 · IV 10 · V 15".to_owned()));
    assert!(text.contains("Takes 2.5% more stress from fear per level."),"{text}");
    let a2_content::TraitAbout::Weapon(kind)=sword.about else {panic!("a weapon aptitude is about a kind of weapon")};
    let blade=&content.weapon_types[kind.index()].title;
    let (eyebrow,text)=entry(Term::Trait(sword.id));
    assert!(eyebrow=="Aptitude"&&text.contains(&format!("For the {}.",blade.to_lowercase()))&&text.contains(&format!("Learns the {} {} faster per level.",blade.to_lowercase(),scales::percent(i64::from(sword.modifiers[0].amount)))),"{text}");
    let (eyebrow,text)=entry(Term::Trait(parry.id));
    assert!(eyebrow=="Knack"&&text.contains("For parry techniques."),"{text}");
    assert!(row(&text,"Comes with").unwrap().contains(&background.title),"{text}");
    // A background and a kind of weapon are entries too.
    let (eyebrow,text)=entry(Term::Background(background.id));
    assert!(eyebrow=="Background"&&text.contains(&background.first_line.replace("{age}",&format!("{}-to-{}",background.age_min,background.age_max))[1..])&&text.contains(&format!("<dt>Players</dt><dd>{} of 6</dd>",saved.world.players.iter().filter(|player|player.sheet.background==background.id).count())),"{text}");
    // The ages are in the opening line ("a 16-to-17-year-old ..."), so no row says them again.
    assert!(row(&text,"Ages").is_none()&&text.contains(&format!("{}-to-{}",background.age_min,background.age_max)),"{text}");
    assert_eq!((row(&text,"Points cost").unwrap(),row(&text,"Comes with").unwrap()),("2 of 20 sheet points".to_owned(),"Sword Aptitude I · Parry I".to_owned()));
    assert_eq!(row(&text,"Comfort foods").unwrap(),background.comfort_foods.iter().map(|dish|content.comfort_foods[dish.index()].as_str()).collect::<Vec<_>>().join(" · "));
    let (eyebrow,text)=entry(Term::WeaponType(kind));
    assert!(eyebrow=="Weapon type"&&text.contains(&format!("data-title=\"{blade}\""))&&text.contains("The family: aptitude and proficiency")&&text.contains("data-section=\"opened\""),"{text}");
}
/// What an entry may not say of something no rule reads: a note to its authors, not to a reader.
const DEVELOPER_NOTE:&str="No effect";
#[test]
fn every_person_stat_names_the_rule_that_reads_it_and_those_nothing_reads_are_exactly_these() {
    use a2_content::stats::Stat;
    let saved=fixture();let content=&saved.content;
    let stats=person_stats(content);
    let ctx=context(&saved);
    for stat in &stats {ctx.mention(Term::PersonStat(*stat));}
    let library=ctx.library();
    let mut unread:Vec<Stat>=Vec::new();
    for stat in &stats {
        let key=Ref::Term(Term::PersonStat(*stat)).key();
        let sheet=sheet_in(&library,&key);
        assert!(sheet.contains("data-eyebrow=\"Person stat\""),"{key} is a person's stat: {sheet}");
        // An entry names its readers or has no such row; it never tells a reader that nothing reads it.
        let read=fact_row(sheet,"Used for").is_some();
        assert!(!sheet.contains(DEVELOPER_NOTE)&&!tooltip(&library,&key).contains(DEVELOPER_NOTE),"{key}: {sheet}");
        if !read {unread.push(*stat);}
    }
    // What no rule reads today. Whoever gives one of these a reader takes it off this
    // list and says in its entry which rule reads it, with that rule's numbers.
    let skill=|name:&str|content.skills.iter().find(|skill|skill.name==name).unwrap().id;
    let mut expected=vec![Stat::LeisureNeed,Stat::ComfortNeed,Stat::AlcoholTolerance];

    expected.extend(content.habits.iter().map(|habit|Stat::HabitGain(habit.id)));
    expected.extend(content.pastimes.iter().map(|pastime|Stat::Enjoys(pastime.id)));
    expected.extend(a2_content::FoodGroup::ALL.iter().map(|group|Stat::EnjoysFood(*group)));
    for known in &content.skills {
        expected.push(Stat::Yield(known.id));
        // Pace and reach are read of searching alone, and practice of the three skills something trains.
        if known.id!=skill("searching") {expected.extend([Stat::Speed(known.id),Stat::Reach(known.id)]);}
        if ![skill("combat"),skill("searching"),skill("smithing")].contains(&known.id) {expected.push(Stat::ProficiencyGain(known.id));}
    }
    // Practice with a kind of weapon is read where the fight rules have a family of that kind.
    expected.extend(content.weapon_types.iter().filter(|kind|!saved.world.links.family_types.contains(&Some(kind.id))).map(|kind|Stat::FamilyGain(kind.id)));
    unread.sort();expected.sort();
    assert_eq!(unread,expected);
    // A reader is told with the number the pack gives its rule, and the pack's changes to the stat are listed.
    let fatigue=sheet_in(&library,&Ref::Term(Term::PersonStat(Stat::FatigueRate)).key());
    let read=unlinked(fact_row(fatigue,"Used for").unwrap());
    assert!(read.contains(&format!("hunting {}, exploring {}, travelling {}",content.tuning.hunt_fatigue,content.tuning.explore_fatigue,content.tuning.travel_fatigue)),"{read}");
    let changed=fact_row(fatigue,"Changed by").unwrap();
    let hardy=content.traits.iter().find(|def|def.name=="hardy").unwrap();
    assert!(changed.contains(&format!("data-term=\"{}\"",Ref::Term(Term::Trait(hardy.id)).key()))&&unlinked(changed).contains(&format!("Hardy {} per level",scales::signed_percent(i64::from(hardy.modifiers[0].amount)))),"{changed}");
}
#[test]
fn a_gifts_what_it_does_row_opens_the_entry_of_every_stat_it_changes() {
    let saved=fixture();let content=&saved.content;
    let hardy=content.traits.iter().find(|def|def.name=="hardy").unwrap();
    assert!(hardy.modifiers.len()>=2,"the gift changes more than one stat");
    let ctx=context(&saved);ctx.mention(Term::Trait(hardy.id));
    let library=ctx.library();
    let sheet=sheet_in(&library,&Ref::Term(Term::Trait(hardy.id)).key());
    let does=sheet.split("<p class=\"lede\">").nth(1).unwrap().split("</p>").next().unwrap();
    for modifier in &hardy.modifiers {
        let key=Ref::Term(Term::PersonStat(modifier.stat)).key();
        assert!(does.contains(&format!("<a data-term=\"{key}\">")),"{key} opens from: {does}");
        // The stat's own entry is in the page, says which rule reads it and names the gift among what changes it.
        let entry=sheet_in(&library,&key);
        assert!(fact_row(entry,"Used for").is_some()&&unlinked(fact_row(entry,"Changed by").unwrap()).contains(&hardy.title),"{entry}");
    }
    // What hovering says is the same changes as figures, each beside the stat it is a change to.
    let tip=tooltip(&library,&Ref::Term(Term::Trait(hardy.id)).key());
    assert!(tip.starts_with("Tires ")&&!tip.contains(&hardy.describe),"{tip}");
    assert_eq!(unlinked(fact_row(sheet,"Described as").unwrap()),hardy.describe,"the pack's own words for it are a row, not the explanation");
}
#[test]
fn a_temperament_axis_says_what_reads_it_from_the_pack_and_the_one_nothing_reads_says_so() {
    use a2_content::runtime::{CurveName,Input};
    use a2_content::ConsiderationArgument;
    let saved=fixture();let content=&saved.content;
    let named=|name:&str|content.traits.iter().find(|def|def.name==name).unwrap();
    let (bold,longing)=(named("boldness"),named("longing"));
    let ctx=context(&saved);ctx.mention(Term::Trait(bold.id));ctx.mention(Term::Trait(longing.id));ctx.mention(Term::Word(Word::Temperament));
    let library=ctx.library();
    let sheet=sheet_in(&library,&Ref::Term(Term::Trait(bold.id)).key());
    // Every career that weighs a consideration read off this axis is named, on the side its curve leans to.
    let careers=fact_row(sheet,"Careers").expect("careers weigh courage");
    let mut weighing=0;
    for career in &content.careers {
        for weighed in &career.considerations {
            let consideration=&content.considerations[weighed.consideration.index()];
            if content.runtime.input(consideration.id)!=Input::Trait||consideration.argument!=Some(ConsiderationArgument::Trait(bold.id)) {continue;}
            let curve=&content.curves[consideration.curve.index()].curve;
            let side=if curve.eval(1000)>=curve.eval(0) {"toward "} else {"against "};
            // Careers weighed one way by different amounts are told in a clause for each amount.
            let key=Ref::Term(Term::Career(career.id)).key();
            assert!(careers.split("; ").filter(|clause|clause.starts_with(side)).any(|clause|clause.contains(&format!("<a data-term=\"{key}\">{}</a>",career.name.replace('-'," ")))),"{} is weighed {side}: {careers}",career.name);
            weighing+=1;
        }
    }
    assert!(weighing>=4&&careers.contains("toward ")&&careers.contains("against "),"the pack weighs courage both ways: {careers}");
    assert_eq!(careers.matches("data-term=\"career-").count(),weighing,"and names no career that does not weigh it");
    // A rule of the code is told with the authored curve's values at the two ends of the axis.
    let retreat=&content.curves[content.runtime.curve(CurveName::PolicyRetreatByBoldness).unwrap().index()].curve;
    let breaking=fact_row(sheet,"Breaking off").unwrap();
    assert!(breaking.contains(&format!("{} at the {} end, {} at the {} end",scales::percent(i64::from(retreat.eval(0))),bold.low[4],scales::percent(i64::from(retreat.eval(1000))),bold.levels[4])),"{breaking}");
    let tip=tooltip(&library,&Ref::Term(Term::Trait(bold.id)).key()).replace("&#39;","'");
    assert!(tip.starts_with(&format!("Runs from {} (0%) to {} (100%). Read by a person's own decisions: ",bold.low[4],bold.levels[4]))&&tip.contains("careers")&&!tip.contains(&bold.describe),"{tip}");
    // Every axis has a reader today: the crafts' careers weigh longing. Whoever leaves one unread adds it here.
    let said:Vec<&str>=content.traits.iter().filter(|def|def.family==a2_content::TraitFamily::Temperament&&!tooltip(&library,&Ref::Term(Term::Trait(def.id)).key()).contains("Read by a person")).map(|def|def.name.as_str()).collect();
    assert!(said.is_empty(),"the axes nothing reads today: {said:?}");
    assert!(fact_row(sheet_in(&library,&Ref::Term(Term::Trait(longing.id)).key()),"Careers").is_some());
    let all=sheet_in(&library,&Ref::Term(Term::Word(Word::Temperament)).key());
    assert!(fact_row(all,"Unread").is_none(),"{all}");
}
#[test]
fn a_family_of_trait_says_its_price_and_what_it_does_and_those_nothing_reads_are_exactly_these() {
    use a2_content::{TraitFamily,LEVEL_COST};
    let saved=fixture();let content=&saved.content;
    let ctx=context(&saved);
    for family in TraitFamily::ALL {ctx.mention(Term::Word(Word::of_family(*family)));}
    let named=|name:&str|content.traits.iter().find(|def|def.name==name).unwrap();
    let (parry,insects)=(named("knack-parry"),named("afraid-of-insects"));
    ctx.mention(Term::Trait(parry.id));ctx.mention(Term::Trait(insects.id));ctx.mention(Term::Trait(named("afraid-of-dark-places").id));
    let library=ctx.library();
    let key=|family:TraitFamily|Ref::Term(Term::Word(Word::of_family(family))).key();
    // A family that does nothing in play says nothing of it, and neither does a trait whose stat nothing reads.
    for family in TraitFamily::ALL.iter().filter(|family|**family!=TraitFamily::Temperament) {
        let sheet=sheet_in(&library,&key(*family));
        assert!(!sheet.contains(DEVELOPER_NOTE)&&!sheet.contains("Nothing yet reads")&&fact_row(sheet,"Unread").is_none(),"{sheet}");
    }
    let steps=LEVEL_COST.iter().map(i32::to_string).collect::<Vec<_>>().join(", ");
    let budget=content.population.sheet_budget;
    let gift=sheet_in(&library,&key(TraitFamily::Gift));
    assert!(fact_row(gift,"Price").unwrap().starts_with(&format!("weight × {steps} points for levels I to V, out of {budget} sheet points")),"{gift}");
    // A gift is its stat changes: the stats this pack's gifts change open from the family's word.
    let changes=fact_row(gift,"Changes").unwrap();
    assert!(changes.contains(&format!("data-term=\"{}\"",Ref::Term(Term::PersonStat(a2_content::stats::Stat::FatigueRate)).key())),"{changes}");
    let flaw=sheet_in(&library,&key(TraitFamily::Flaw));
    assert!(fact_row(flaw,"Gives back").unwrap().contains(&format!("At most {} points back per sheet",a2_content::sheet::refund_cap(content,budget)))&&fact_row(flaw,"Price").is_none(),"{flaw}");
    // An aptitude's own rules: what a person arrives with and how far they keep to it.
    let aptitude=sheet_in(&library,&key(TraitFamily::Aptitude));
    assert!(unlinked(fact_row(aptitude,"Arrives with").unwrap()).replace("&#39;","'").ends_with(&format!("With no weapon aptitude: {}",proper_name(&content.items[content.population.weapon.index()].name))),"{aptitude}");
    assert!(fact_row(aptitude,"Keeps to it").unwrap().ends_with(&format!("only when its attack is more than {} higher",scales::percent(i64::from(content.tuning.weapon_type_margin)))),"{aptitude}");
    // A knack and a fear say what holding them does, with the numbers the packs give.
    let knack=tooltip(&library,&Ref::Term(Term::Trait(parry.id)).key()).replace("&#39;","'");
    let node=saved.battle.spec_nodes.iter().find(|node|node.name==parry.name).expect("the fight rules define the knack");
    assert!(knack.starts_with("For parry techniques.")&&knack.contains(" Parry techniques: ")&&knack.contains(" per level")&&knack.matches(" techniques: ").count()<=node.tunes.len()&&knack.ends_with("Does nothing with a weapon that has no such technique."),"{knack}");
    let fear=tooltip(&library,&Ref::Term(Term::Trait(insects.id)).key()).replace("&#39;","'");
    let afraid=&content.conditions[content.fighting.afraid.expect("the pack names what fear puts on a person").index()];
    assert!(fear.contains(&format!("Starts a fight against any insect {}, one stack per level: ",afraid.title))&&fear.contains(" per stack.")&&!fear.contains("No effect in play"),"{fear}");
    // A fear of a place also weighs on where its holder chooses to go.
    let dark=named("afraid-of-dark-places");
    let dark=unlinked(&sheet_in(&library,&Ref::Term(Term::Trait(dark.id)).key()));
    assert!(dark.contains(&format!("Rates the labyrinth and a boss room {} level more dangerous per level",content.fighting.feared_danger_per_level)),"{dark}");
}

/// A run of two floors with the world of each one's fall, built by hand: the shipped pack
/// with a floor written above its one (a throne room and its lord), the first floor
/// falling on day 5 to the first two players with a fight already kept, then a death on
/// day 7 and the second floor falling on day 9 to the first player alone, who by then
/// leads the standings the sixth had led. `saved` stands at the second fall.
fn two_floors()->(SavedRun,crate::storage::FloorSnapshot,crate::storage::FloorSnapshot) {
    use crate::storage::FloorSnapshot;
    let mut saved=fixture();
    let lair=saved.content.bosses[0].location;
    let throne=LocationId(u16::try_from(saved.content.locations.len()).unwrap());
    let mut room=saved.content.locations[lair.index()].clone();room.id=throne;room.name="Taurus Throne".into();saved.content.locations.push(room);
    let lord=BossId(1);
    let mut boss=saved.content.bosses[0].clone();boss.id=lord;boss.name="Asterius the Taurus King".into();boss.location=throne;saved.content.bosses.push(boss);
    saved.content.floors.push(a2_content::FloorDef {number:2,locations:vec![throne],monsters:vec![],boss:Some(lord),items:vec![],vendors:vec![],quests:vec![]});
    saved.content.resolve_runtime().unwrap();
    saved.world=crate::test_support::told_world(&saved.content,&saved.battle,1).into();saved.world.chronicle.clear();
    for (index,player) in saved.world.players.iter_mut().enumerate() {player.body.xp=u32::try_from(100*index).unwrap();}
    let hurt=event(&mut saved,"near-death",vec![PlayerId(0)],100);
    let fight=kept_fight(&saved,vec![hurt]);saved.world.fights.push(fight);
    // Someone with a life of their own before the first fall, who will not outlive the second floor.
    event(&mut saved,"near-death",vec![PlayerId(3)],200);
    let cleared=|saved:&mut SavedRun,by:Vec<PlayerId>,day:u32,boss:BossId,room:LocationId|{
        saved.world.time=SimTime(day*1440);
        let winner=by[0];
        let fell=event(saved,"boss-cleared",by,day*1440);
        let recorded=&mut saved.world.chronicle[fell.index()];recorded.value=i32::from(boss.0);recorded.location=room;
        saved.world.bosses[boss.index()].fallen=Some((saved.world.time,winner));
        FloorSnapshot {floor:u8::try_from(boss.0+1).unwrap(),boss,time:saved.world.time,world:saved.world.clone()}
    };
    let first=cleared(&mut saved,vec![PlayerId(0),PlayerId(1)],5,BossId(0),lair);
    let death=event(&mut saved,"death",vec![PlayerId(3)],7*1440);
    saved.world.players[3].life=a2_sim::state::Life::Dead {at:SimTime(7*1440),event:death};
    saved.world.players[0].body.level=4;
    let second=cleared(&mut saved,vec![PlayerId(0)],9,lord,throne);
    (saved,first,second)
}
/// The pager's links in the order it lists them: the tab each opens, its name and the line under it, and whether it is the one shown.
fn pager(html:&str)->Vec<(String,String,String,bool)> {
    let bar=html.split("<nav class=\"floor-pager\" aria-label=\"Floors\">").nth(1).expect("a pager").split("</nav>").next().unwrap();
    bar.split("<li><a href=\"#").skip(1).map(|item|{
        let key=item.split('"').next().unwrap().to_owned();
        let name=item.split("<span>").nth(1).unwrap().split("</span>").next().unwrap().to_owned();
        let note=item.split("<small>").nth(1).unwrap().split("</small>").next().unwrap().to_owned();
        (key,name,note,item.split('>').next().unwrap().contains("aria-current=\"true\""))
    }).collect()
}
fn pager_entry(key:&str,name:&str,note:&str,shown:bool)->(String,String,String,bool) {(key.into(),name.into(),note.into(),shown)}
/// One tab's two panels: its part of the guide and its story.
fn tab_panels<'a>(html:&'a str,tab:&str)->(&'a str,&'a str) {
    let opening=format!("<div class=\"floor-panel\" data-floor-panel=\"{tab}\"");
    let mut panels=html.split(&opening).skip(1).map(|rest|rest.split("<div class=\"floor-panel\"").next().unwrap());
    let guide=panels.next().expect("the tab has a guide panel").split("</aside>").next().unwrap();
    let story=panels.next().expect("the tab has a story panel").split("<div id=\"modals\">").next().unwrap();
    assert!(panels.next().is_none(),"a tab has two panels");
    (guide,story)
}
/// Every template of the page with the tabs it serves: `None` is all of them.
fn templates(html:&str)->Vec<(&str,Option<Vec<&str>>,&str)> {
    html.split("<template data-sheet=\"").skip(1).map(|rest|{
        let template=rest.split("</template>").next().unwrap();
        let (head,body)=template.split_once('>').unwrap();
        let serves=head.split("data-floors=\"").nth(1).map(|list|list.split('"').next().unwrap().split(' ').collect());
        (head.split('"').next().unwrap(),serves,body)
    }).collect()
}
/// Whether a link opens one entry of its tab. A person, fight, fact, band or outing past the tab's budget
/// has no entry, and a mark drawn for it opens nothing.
fn opens_one_entry(serving:usize,key:&str)->bool {
    serving==1||serving==0&&key.starts_with(['p','e','f','u','x'])&&key[1..].starts_with(|digit:char|digit.is_ascii_digit())
}
/// Whether a tab has an entry for a key at all: past its budget, something is named without a sheet.
fn has_entry(html:&str,tab:&str,key:&str)->bool {templates(html).iter().any(|(known,serves,_)|*known==key&&serves.as_ref().is_none_or(|tabs|tabs.contains(&tab)))}
/// A person's sheet in a tab where they have the full one: nothing for someone with a brief sheet or none.
fn full_sheet<'a>(html:&'a str,tab:&str,person:PlayerId)->Option<&'a str> {
    let key=Ref::Player(person).key();
    has_entry(html,tab,&key).then(||entry_in(html,tab,&key)).filter(|sheet|!sheet.contains("A brief sheet."))
}
/// The entry a tab opens for a key: the one template that serves it there.
fn entry_in<'a>(html:&'a str,tab:&str,key:&str)->&'a str {
    let serving:Vec<&str>=templates(html).into_iter().filter(|(known,serves,_)|*known==key&&serves.as_ref().is_none_or(|tabs|tabs.contains(&tab))).map(|(_,_,body)|body).collect();
    assert_eq!(serving.len(),1,"{tab} has one entry for {key}");
    // A term folded into another sheet is read where it is kept.
    let own=html.split(&format!("data-sheet=\"{key}\"")).nth(1).unwrap().split("</template>").next().unwrap();
    match own.split(" data-parent=\"").nth(1).map(|rest|rest.split('"').next().unwrap()) {
        Some(parent)=>Box::leak(folded_sheet(entry_in(html,tab,parent),key,own).into_boxed_str()),
        None=>serving[0],
    }
}
/// The players of a guide panel's leaderboard, first to last.
fn leaderboard(html:&str,tab:&str)->Vec<u32> {
    entry_in(html,tab,"directory-all").split("data-ref=\"p").skip(1).map(|row|row.split('"').next().unwrap().parse().unwrap()).collect()
}

#[test]
fn a_floors_tab_lists_only_the_groups_of_its_own_floor_and_stretch() {
    use a2_analysis::ties::{Company,Ended,Household,Leaving,RaidCompany,RaidOutcome,Tenancy};
    use a2_base::ids::{EventId,RaidId};
    let (saved,..)=two_floors();
    let content=&saved.content;
    let (lower,upper)=(&content.floors[0],&content.floors[1]);
    let dwelling=content.dwellings.iter().find(|dwelling|lower.locations.contains(&dwelling.location)).expect("a dwelling on the lower floor");
    let (home,here,there)=(dwelling.id,lower.locations[0],upper.locations[0]);
    let lower_boss=lower.boss.expect("the lower floor has a boss");
    let company=|name:u32,last:u32,ground:a2_base::ids::LocationId|Company {members:vec![PlayerId(name)],hunts:vec![EventId(name)],wins:0,first:SimTime(0),last:SimTime(last),grounds:vec![(ground,1)],fights:Vec::new(),prey:Vec::new(),shared:Default::default(),ended:Ended::Together};
    let tenancy=|to:Option<u32>|Tenancy {who:PlayerId(0),from:SimTime(0),to:to.map(|minute|(SimTime(minute),Leaving::MovedOut))};
    let household=|to:Option<u32>|Household {dwelling:home,tenancies:vec![tenancy(to)],most:1,events:Vec::new()};
    let raid=|formed:u32|RaidCompany {raid:RaidId(0),boss:lower_boss,leader:PlayerId(0),mustered:vec![PlayerId(0)],formed:SimTime(formed),muster:EventId(0),place:here,calls_before:0,left:Vec::new(),fights:Vec::new(),outcome:RaidOutcome::BrokeUp};
    let ctx=context(&saved);
    assert!(ctx.groups.set(crate::report::ties::Groups {companies:vec![company(1,50,here),company(2,150,here),company(3,150,there)],households:vec![household(None),household(Some(50))],raids:vec![raid(50),raid(150)]}).is_ok());

    let whole=ctx.scoped_groups(Scope::WHOLE);
    assert_eq!((whole.companies.len(),whole.households.len(),whole.raids.len()),(3,2,2),"the world tab tells every group");
    // The upper floor's tab, after the lower floor fell at minute 100, tells none of the lower floor's places or groups.
    let upper_tab=ctx.scoped_groups(Scope {since:Some(SimTime(100)),places:Some(&upper.locations)});
    assert_eq!(upper_tab.companies.iter().map(|company|company.hunts[0]).collect::<Vec<_>>(),[EventId(3)],"a party that last hunted before the stretch, or on another floor, is not told");
    assert!(upper_tab.households.is_empty()&&upper_tab.raids.is_empty(),"a lower floor's home and boss are not the upper floor's");
    // Within the lower floor's own places the home stands, and a stretch that began after everyone left it empties the list.
    let lower_tab=ctx.scoped_groups(Scope {since:Some(SimTime(100)),places:Some(&lower.locations)});
    assert_eq!((lower_tab.households.len(),lower_tab.raids.len()),(1,1),"only the home still lived in and the raid formed in the stretch");
    assert!(ctx.scoped_groups(Scope {since:Some(SimTime(1000)),places:Some(&upper.locations)}).is_empty());
}

#[test]
fn every_floor_tab_opens_its_records_with_the_one_fact_of_its_stretch_and_tells_no_statistics() {
    let (mut saved,first,second)=two_floors();saved.floors=vec![first,second];
    let html=render(&saved);
    for (tab,premise) in [("floor-1","Nobody died in the whole run."),("floor-2","The first death after floor 1 fell was"),("world","Nobody died for 7 days. Then")] {
        let (guide,story)=tab_panels(&html,tab);let told=unlinked(story);
        let records=told.split("<h2>Records</h2>").last().filter(|_|told.contains("<h2>Records</h2>")).unwrap_or_else(||panic!("{tab} has records: {told}")).split("</section>").next().unwrap();
        assert!(story.contains("<h2>Records</h2>")&&!story.contains("<h2>Nerve</h2>"),"{tab} counts what the threads leave out under Records");
        assert!(guide.contains(">Records</a>")&&!guide.contains(">Nerve</a>"),"{tab}'s guide lists it");
        assert!(records.contains(premise),"{tab}: {records}");
        assert!(!records.contains("nerve")&&!records.contains("different places")&&!records.contains("purchases"),"a count that tells no story is not told: {records}");
    }
}

#[test]
fn every_tab_opens_on_its_one_claim_and_leaves_the_rest_to_destinations_of_the_guide() {
    let (mut saved,first,second)=two_floors();saved.floors=vec![first,second];
    let html=render(&saved);
    for tab in ["world","floor-1","floor-2"] {
        let (guide,story)=tab_panels(&html,tab);
        assert_eq!(story.matches("<main class=\"front\">").count(),1,"{tab} has one front page");
        assert_eq!(story.matches("<h1 class=\"display\">").count(),1,"{tab} says its one claim as its title");
        let front=story.split("<div class=\"destinations\" hidden>").next().unwrap();
        assert!(!front.contains("<section id=\"chapter-")&&!front.contains("class=\"destination\"")&&!story.contains("class=\"start"),"{tab}: what the front page leaves out is not on it: {front}");
        assert!(guide.contains("Look up")&&guide.contains(">Records</a>")&&guide.contains(">People</a>"),"{tab}: the guide leads to the ledgers and to the people");
        assert!(!html.contains("Key to the marks"),"{tab}: the marks are not keyed on the page");
    }
}

#[test]
fn each_completed_floor_is_a_tab_holding_the_history_as_it_stood_when_that_floor_fell() {
    let (mut saved,first,second)=two_floors();saved.floors=vec![first,second];
    let html=render(&saved);
    // The world and then each floor, the world shown: real links a reader can tab to, each naming its tab in the address.
    assert_eq!(pager(&html),[pager_entry("world","Front page","day 9",true),pager_entry("floor-1","Floor 1","cleared day 5",false),pager_entry("floor-2","Floor 2","cleared day 9",false)]);
    assert!(html.contains("<div class=\"floor-panel\" data-floor-panel=\"floor-1\" hidden>")&&html.contains("<div class=\"floor-panel\" data-floor-panel=\"floor-2\" hidden>")&&html.contains("<div class=\"floor-panel\" data-floor-panel=\"world\">"),"the floors wait unseen behind the world");
    assert!(html.contains("<noscript><style>#page { display: none; }</style><p>This report needs JavaScript to expand its shared content.</p></noscript>"),"the shared report requires its inline expander");
    assert!(html.contains("</noscript><div id=\"page\" data-anchor-kinds=")&&html.contains("\"><aside class=\"world-sidebar\">")&&html.matches("<aside class=\"world-sidebar\"").count()==1&&html.matches("<div class=\"reading\">").count()==1,"one guide and one reading column hold every tab");
    let (lower_guide,lower_story)=tab_panels(&html,"floor-1");let (upper_guide,upper_story)=tab_panels(&html,"floor-2");
    // The standings are each moment's own; a person's tier is the one the run ends with, on every tab, while the rank is the tab's.
    assert_eq!(leaderboard(&html,"floor-1"),[5,4,3,2,1,0],"when the first floor fell the sixth player led");
    assert_eq!(leaderboard(&html,"floor-2"),[0,5,4,3,2,1],"by the second the first player had passed them all");
    assert!(entry_in(&html,"floor-1","directory-all").contains("data-ref=\"p0\" data-kind=\"player\" data-tier=\"4\"")&&entry_in(&html,"floor-2","directory-all").contains("data-ref=\"p0\" data-kind=\"player\" data-tier=\"4\" data-rank=\"1\" data-medal=\"gold\""));
    // A person's sheet is one entry whichever tab opens it, told so far: the one who died on the second floor is dead in it.
    let (then,later)=(entry_in(&html,"floor-1","p3"),entry_in(&html,"floor-2","p3"));
    assert_eq!(then,later);
    assert!(unlinked(later).contains("<p class=\"lede\">")&&unlinked(later).contains("<dt>Level</dt>")&&!unlinked(later).contains("died on day")&&later.contains("<p class=\"asof\" data-tab=\"world\">Told so far: day 9, "),"{later}");
    // A life story is the life so far, to the end of the run.
    let winner=unlinked(entry_in(&html,"floor-2","p0"));
    let helped=|page:&str|page.matches("rought down ").count();
    assert_eq!(helped(&winner),2);
    assert_eq!((unlinked(then).matches("Survived until").count(),unlinked(later).matches("Survived until").count()),(0,0),"a floor's fall is no line of a life it did not touch");
    // What reads the same in both tabs is stored once and serves both: a rule, a creature, the fight kept before either fall.
    let all=templates(&html);
    let stored=|key:&str|all.iter().filter(|(known,_,_)|*known==key).map(|(_,serves,_)|serves.clone()).collect::<Vec<_>>();
    for shared in ["m0",&Ref::Term(Term::Rule(a2_analysis::told::Rule::Gauge(saved.battle.core.vitality))).key()] {assert_eq!(stored(shared),[None],"{shared} is stored once for every tab");}
    // The fight kept before either fall is stored once, for the tabs whose lists and sheets open it.
    assert_eq!(stored("e0").len(),1,"e0 is stored once, for the tabs that open it");
    // A sheet that the tabs would have told differently is stored once for every tab that opens it.
    for own in ["p0","p3"] {assert_eq!(stored(own),[None],"{own} is stored once, whichever tab opens it");}
    // The guide to the floor is each tab's own.
    for guide in ["directory-floor","directory-all"] {
        assert_eq!(stored(guide),[Some(vec!["floor-1"]),Some(vec!["floor-2","world"])],"a tab keeps its own {guide}, shared only with a tab that reads the same");
    }
    assert!(all.len()<3*all.iter().filter(|(_,serves,_)|serves.as_ref().is_none_or(|tabs|tabs.contains(&"world"))).count()*3/4,"three tabs store far fewer than three libraries");
    // An entry kept for several tabs does not say where a player stands: the page's script reads that from the tab's own leaderboard.
    let fight=entry_in(&html,"floor-1","e0");
    assert!(fight.contains("data-ref=\"p0\" data-kind=\"player\">")&&!fight.contains("data-kind=\"player\" data-tier=")&&!fight.contains("data-rank="),"a fight's fighters carry no tab's standing");
    // No tab can open another's entry: whatever a tab's panels and entries mention, that tab has an entry for.
    for tab in ["floor-1","floor-2","world"] {
        let (guide,story)=tab_panels(&html,tab);
        let served:Vec<(&str,&str)>=all.iter().filter(|(_,serves,_)|serves.as_ref().is_none_or(|tabs|tabs.contains(&tab))).map(|(key,_,body)|(*key,*body)).collect();
        let mentioned=|text:&str|text.split("data-term=\"").skip(1).chain(text.split("data-ref=\"").skip(1)).map(|rest|rest.split('"').next().unwrap().to_owned()).collect::<Vec<_>>();
        // The sheets of the guide's destinations are made by the script from the sections the page holds, and are stored nowhere.
        for key in [guide,story].into_iter().chain(served.iter().map(|(_,body)|*body)).flat_map(mentioned).filter(|key|!key.starts_with("section-")) {
            assert_eq!(served.iter().filter(|(known,_)|*known==key).count(),1,"{tab} opens exactly one entry for {key}");
        }
    }
    // The floors reached by then: the first tab knows nothing of the floor above.
    // Everything a tab has reached is in its directory, the places no one has been to by a count: the first tab knows nothing of
    // the floor above, and the places nobody has been to are one sheet, told as of the end, that every tab opens.
    let (lower_directory,upper_directory)=(entry_in(&html,"floor-1","directory-all"),entry_in(&html,"floor-2","directory-all"));
    assert!(!lower_directory.contains("Taurus Throne")&&!lower_directory.contains("Asterius"),"the first floor knows nothing of the floor above");
    let throne=templates(&html).into_iter().filter(|(known,..)|*known=="index-places").map(|(_,_,body)|body).next().unwrap_or("");
    assert!(upper_directory.contains("Taurus Throne")||throne.contains("Taurus Throne"),"the second floor names its throne");
    assert!(upper_directory.contains("Asterius"),"the second floor names its lord");
    // The places named, and the places no one has been to, as many as there are places on the floors reached.
    let reached=|directory:&str|{
        let unvisited=directory.split("and ").skip(1).find_map(|rest|{let (count,tail)=rest.split_once(' ')?;tail.starts_with("more that no one has been to").then(||count.replace(',',"").parse::<usize>().ok()).flatten()}).unwrap_or(0);
        directory.matches("data-kind=\"location\"").count()+unvisited
    };
    assert_eq!((reached(lower_directory),reached(upper_directory)),(saved.content.locations.len()-1,saved.content.locations.len()));
    let (lower_guide_sheet,upper_guide_sheet)=(entry_in(&html,"floor-1","directory-floor"),entry_in(&html,"floor-2","directory-floor"));
    assert!(lower_guide_sheet.contains("<span class=\"detail\">Floor 1 · fell day 5</span>")&&!lower_guide_sheet.contains("Floor 2"));
    assert!(upper_guide_sheet.contains("<span class=\"detail\">Floor 1 · fell day 5</span>")&&upper_guide_sheet.contains("<span class=\"detail\">Floor 2 · fell day 9</span>"));
    // The sheets are told to the end of the run, so a tab that opens one has what it opens; the guide to the floors still names only the floors reached.
    assert_eq!(stored("b1"),[None],"the upper lord has an entry wherever a sheet that opens him is served");
    assert!(html.contains("data-eyebrow=\"Floor 2 boss\"")&&html.contains("data-eyebrow=\"Floor 1 boss\""));
    // Each tab's chapters tell its own floor, between the fall below and its own.
    let (lower,upper)=(unlinked(lower_story),unlinked(upper_story));
    let (world_guide,world_story)=tab_panels(&html,"world");let whole=unlinked(world_story);
    assert!(lower.contains("Illfang the Kobold Lord fell on day 5"),"a cleared floor's title is the claim: {lower}");
    assert!(!lower.contains(" did, on day"),"{}",lower.find("died").map(|at|lower[at.saturating_sub(120)..(at+60).min(lower.len())].to_owned()).unwrap_or_default());
    assert!(upper.contains("Asterius the Taurus King fell on day 9"),"{upper}");
    assert!(upper.contains("The first death after floor 1 fell was")&&upper.contains("on day 7"),"{upper}");
    assert!(!upper.contains("began in"),"a floor's tab stands where its boss fell");
    // The world tells the whole run in its title and its records.
    assert!(whole.contains("floors fell in 9 days"),"{whole}");
    assert!(whole.contains("Nobody died for 7 days. Then")&&whole.contains(" did, on day 7, in ")&&!whole.contains("The first recorded death was"),"a first death after a long quiet is told against the quiet: {whole}");
    // A destination's address is bare in the world's tab and under the tab's name in a floor's, so no two share one.
    assert!(world_story.contains("<section id=\"chapter-")&&world_guide.contains("data-chapter=\"chapter-"));
    assert!(upper_story.contains("<section id=\"floor-2/chapter-")&&upper_guide.contains("data-chapter=\"floor-2/chapter-"));
    assert!(lower_story.contains("<section id=\"floor-1/chapter-")&&lower_guide.contains("data-chapter=\"floor-1/chapter-"));
    let page=html.split("<template").next().unwrap();
    let ids:Vec<&str>=page.split(" id=\"").skip(1).map(|rest|rest.split('"').next().unwrap()).collect();
    assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(),ids.len(),"every id in the page is one element's: {ids:?}");
    // What a codex term counts, it counts as of the end of the run, and says so; the tabs read the one sheet, in which the
    // skills, careers and kinds of fact are folded.
    let (then,later)=(entry_in(&html,"floor-1","glossary-lore-all"),entry_in(&html,"world","glossary-lore-all"));
    assert_eq!(then,later,"the glossary of traits and lore is one sheet");
    let folded:Vec<&str>=later.split(" data-fold=\"").skip(1).filter_map(|fold|fold.split('"').next()).collect();
    assert!(later.contains("class=\"asof\"")&&["skill-","career-","fact-"].iter().any(|family|folded.iter().any(|key|key.starts_with(family))),"it holds the skills, careers and kinds of fact and says when it is told: {folded:?}");
    let later=unlinked(later);
    assert!((later.contains("ended the run")||later.contains("at the end of the run"))&&!later.contains("when floor 1 fell"),"{later}");
    // The page keeps to words in every tab.
    let told=without_calculations(&html);
    assert!(!told.contains('‰')&&!told.contains("permille"),"no tab counts in thousandths outside a calculation");
    assert_eq!(html,render(&saved),"a page of tabs renders the same twice");
}
#[test]
fn a_link_names_its_floor_and_opens_its_entry_as_that_floor_knew_it() {
    let script=include_str!("app.js");
    // The address is `tab/name`; a bare name is the world's. Tabs are read from the pager, and each has its own library.
    assert!(script.contains("const lastTab = tabLinks.find(link => link.hasAttribute('data-last')).dataset.floor;")&&script.contains("const addressOf = (tab, name) => (tab === lastTab ? name || (homeTab === lastTab ? '' : tab) : name ? `${tab}/${name}` : tab === homeTab ? '' : tab);"),"a bare address is the world's, and the empty one is the tab a reader lands on");
    assert!(script.contains("for (const tab of template.dataset.floors?.split(' ') ?? tabs) libraries.get(tab).set(template.dataset.sheet, template);"),"an entry serves the tabs it names, or all of them");
    let follow=script.split("function openFromAddress() {").nth(1).unwrap().split("\n}\n").next().unwrap();
    for step in ["let tab = name === '' ? homeTab : libraries.has(head) ? head : lastTab;","if (tab !== currentTab) {","while (stack.length > 0) closeTop();","showTab(tab);","!openModal(rest, null)","document.getElementById(addressOf(tab, rest))?.scrollIntoView();"] {assert!(follow.contains(step),"following an address: {step}");}
    assert!(follow.find("showTab(tab);").unwrap()<follow.find("openModal(rest, null)").unwrap(),"the tab is shown before its entry is opened, so the entry is that tab's");
    // Showing a tab swaps the library every lookup goes through, so nothing of another tab can open.
    let show=script.split("function showTab(tab) {").nth(1).unwrap().split("\n}\n").next().unwrap();
    assert!(show.contains("library = libraries.get(tab);")&&show.contains("panel.hidden = panel.dataset.floorPanel !== tab;")&&show.contains("link.setAttribute('aria-current', 'true');"));
    assert!(script.contains("if (!library.has(key)) return false;")&&script.contains("library.get(keyOf(target))"));
    // Choosing a tab is a step Back returns from; opening a sheet rewrites the address in place, tab and all.
    assert!(script.contains("history.pushState(null, '', address ? `#${address}` : location.pathname + location.search);"));
    assert!(script.contains("const address = addressOf(currentTab, stack.findLast(open => open.key !== null)?.key ?? '');")&&script.contains("window.addEventListener('hashchange', openFromAddress);"));
    // Every mention's own address opens it in its tab, and a mention in a shared entry is given its tab's standing.
    assert!(script.contains("mention.setAttribute('href', `#${addressOf(tab, key)}`);")&&script.contains("dress(dialog, currentTab);")&&script.contains("for (const name of ['tier', 'rank', 'medal', 'gone']) if (standing[name]) mention.dataset[name] = standing[name];"));
    let style=Assets::built_in().style.as_str();
    assert!(style.contains(".floor-panel { display: contents; }")&&style.contains(".floor-panel[hidden] { display: none; }"),"a tab's panels lay out as the page always did, and the others are gone");
    // What the script resolves against is in the page: a person's sheet is one entry whichever tab opens it, told so far,
    // while the guide to the floor is each tab's own.
    let (mut saved,first,second)=two_floors();saved.floors=vec![first,second];
    let html=render(&saved);
    assert_eq!(entry_in(&html,"floor-2","p3"),entry_in(&html,"floor-1","p3"));
    assert!(entry_in(&html,"floor-2","p3").contains("<p class=\"asof\" data-tab=\"world\">Told so far: day 9, "),"a sheet the tabs would have told differently says as of when");
    assert_ne!(entry_in(&html,"floor-2","directory-floor"),entry_in(&html,"floor-1","directory-floor"));
    assert_eq!(html.matches("<a href=\"#floor-2\" data-floor=\"floor-2\"").count(),1);
}
#[test]
fn a_run_that_stopped_on_a_floor_it_had_not_completed_ends_on_that_floors_tab() {
    let (mut saved,first,_)=two_floors();
    // The second floor never fell: the run stalled on it on day 9.
    saved.world.chronicle.pop();saved.world.bosses[1].fallen=None;saved.world.ended=Some(EndReason::Stalled);saved.floors=vec![first];
    let html=render(&saved);
    assert_eq!(pager(&html),[pager_entry("world","Front page","day 9",true),pager_entry("floor-1","Floor 1","cleared day 5",false),pager_entry("floor-2","Floor 2","unfinished · day 9",false)].map(|(key,name,note,_)|{let shown=key=="floor-2";(key,name,note,shown)}));
    let (_,story)=tab_panels(&html,"floor-2");let told=unlinked(story);
    let (_,world)=tab_panels(&html,"world");let whole=unlinked(world);
    // How the run ended is said once, under the kind of the page, and not as a closing note that repeats the title.
    assert!(whole.contains("One floor fell in 9 days")&&whole.contains("The world · seed 1 · stopped at its 10-day limit"),"{whole}");
    assert!(told.contains("Nobody has fought Asterius the Taurus King")&&told.contains("Floor 2 · stopped at its 10-day limit"),"{told}");
    assert!(!whole.contains("was still to be cleared")&&!told.contains("remained uncleared"),"the closing note is the title again");
    let bosses=entry_in(&html,"floor-2","directory-floor");
    assert!(bosses.contains("<span class=\"detail\">Floor 1 · fell day 5</span>")&&bosses.contains("<span class=\"detail\">Floor 2 · standing</span>"));
    assert_eq!(leaderboard(&html,"floor-2"),[0,5,4,3,2,1]);
    // A run that never completed a floor has the tab of the floor it began on, and the world.
    let mut never=fixture();never.world.time=SimTime(3*1440);
    let html=render(&never);
    assert_eq!(pager(&html),[pager_entry("world","Front page","day 3",false),pager_entry("floor-1","Floor 1","unfinished · day 3",true)],"a reader lands on the floor still being climbed");
    assert!(html.contains("<noscript>"));
    assert!(html.contains("Floor 1 · stopped at its 10-day limit"));
    // A run that ended at its floor's fall has that floor completed, and the world.
    let (mut ended,first,_)=two_floors();ended.world=first.world.clone();ended.floors=vec![first];
    let html=render(&ended);
    assert_eq!(pager(&html),[pager_entry("world","Front page","day 5",true),pager_entry("floor-1","Floor 1","cleared day 5",false)]);
}

#[test]
fn the_history_does_not_echo_the_saved_profile() {
    let mut saved=fixture();
    assert!(!compact_render(&saved).contains("Profile:"));
    saved.meta.profile=Some("exercise<&\"".into());
    let html=compact_render(&saved);
    assert!(!html.contains("Profile:"));
}

#[test]
fn renown_report_separates_hidden_judgment_from_delayed_public_names() {
    let mut saved=fixture();let person=a2_base::ids::PlayerId(0);let location=saved.world.players[0].body.location;
    let deed=saved.content.deeds[0].id;
    saved.world.players[0].renown.karma=600;
    saved.world.registries.push(a2_sim::renown::RegistryBoard {location,day:7,names:vec![a2_sim::renown::RegistryName {person,weight:900,standing:600,deed,count:1}]});
    let html=render(&saved);
    assert!(html.contains("<dt>Fame</dt>"));assert!(html.contains("<th scope=\"col\">Registry · ")&&html.contains("<svg class=\"weeks\""),"a Registry's names are a column of the table beside the most famous");
    assert!(html.contains("Karma is the game&#39;s own judgment, which nobody in the world can read.")||html.contains("Karma is the game's own judgment, which nobody in the world can read."));
    assert!(!html.contains("Karma and chance"));
    assert!(html.contains("data-term=\"word-karma\"")&&html.contains("data-tip=\"Good karma leans a draw")&&html.contains("drop item: at most"));
    assert!(html.contains("<h2>Hidden <a data-term=\"word-karma\"")&&html.contains("class=\"karma-fig\""),"everyone's karma is one drawing");
}

#[test]
fn a_names_course_uses_recorded_daily_fame_and_marks_its_biggest_rises() {
    let saved=fame_fixture();
    let subject=saved.world.players.iter().max_by_key(|person| {
        let rise=saved.world.fame_series(person.id).windows(2).map(|days|days[1].fame.saturating_sub(days[0].fame)).max().unwrap_or(0);
        (rise,std::cmp::Reverse(person.id))
    }).unwrap().id;
    let ctx=context(saved);
    let course=ctx.fame_course(subject);
    assert!(course.iter().any(|day|day.fame>0),"the real run must have a name to draw");
    assert_eq!(course,saved.world.fame_series(subject));
    let mut rises:Vec<_>=course.windows(2).filter(|days|days[1].fame>days[0].fame)
        .map(|days|(days[1].day,days[1].fame-days[0].fame,days[1].fame)).collect();
    rises.sort_by_key(|(day,rise,_)|(std::cmp::Reverse(*rise),*day));
    assert!(!rises.is_empty(),"the real run must contain a daily rise");
    // The course is a lane of the life's drawing, said by its peak where that is more than where it ended; the biggest rises are no
    // dots of it, and what was heard of the day's deed is told by the life's own lines.
    let life=ctx.person_lifeline(subject,None);
    assert!(life.contains("<b>Fame</b>")&&life.contains("class=\"line s-tier"),"{life}");
    let figures=ctx.person_highlights(subject);
    assert!(figures.iter().any(|(label,_)|*label=="Fame"),"{figures:?}");
    let page=sheet(&ctx,Ref::Player(subject));
    assert!(!page.contains("Known for")&&!page.contains("Karma changes")&&!page.contains("Fortunes")&&!page.contains("Reputed luck"),"{page}");

    // Learned-account receipts cannot reconstruct forgotten beliefs or confidence decay.
    // Removing those receipts leaves the recorded course and its drawing intact.
    let mut without_accounts=saved.clone();without_accounts.world.propagation.clear();
    let other=context(&without_accounts);
    assert_eq!(other.fame_course(subject),course);
    assert_eq!(other.fame_now(subject),ctx.fame_now(subject));
    assert_eq!(other.person_highlights(subject),figures);
    assert_eq!(other.person_lifeline(subject,None),life,"the drawing is the recorded course and nothing a heard account adds");

    // Two equally weighted positive accounts change nothing that is drawn, whatever order the log holds them in.
    let deeds:Vec<_>=saved.content.deeds.iter().filter(|deed|deed.weight>0).take(2).collect();
    assert_eq!(deeds.len(),2);
    let day=rises[0].0;let kind=saved.content.runtime.fact(a2_content::runtime::FactName::Deed).unwrap();
    let account=|deed:a2_base::ids::DeedKindId,value:i32|a2_sim::state::PropagationRecord::new(super::timeline::day_start(day).plus_minutes(1),PlayerId(1),a2_sim::state::FactKey {kind,a:subject.0,b:u32::from(deed.0)},value,a2_base::Permille::ONE,a2_sim::state::Source::Observed,0);
    let mut known_claim=without_accounts.clone();
    known_claim.world.propagation=[account(deeds[1].id,i32::from(deeds[0].weight)),account(deeds[0].id,i32::from(deeds[1].weight)),account(deeds[1].id,-1)].into_iter().collect();
    let known=context(&known_claim);
    assert_eq!(known.person_lifeline(subject,None),life);
    assert_eq!(known.fame_course(subject),course);
    assert_eq!(known.person_highlights(subject),figures);
    known_claim.world.propagation=known_claim.world.propagation.iter_rev().collect();
    assert_eq!(context(&known_claim).person_lifeline(subject,None),life);
}

#[test]
fn recorded_fame_ends_at_the_world_tally_for_every_person() {
    let saved=fame_fixture();let world=&saved.world;let ctx=context(saved);
    for person in &world.players {
        let course=ctx.fame_course(person.id);
        assert_eq!(course.len(),usize::try_from(world.time.day()+1).unwrap(),"every day is retained for {}",person.id.0);
        assert!(course.iter().enumerate().all(|(day,mark)|usize::try_from(mark.day).unwrap()==day));
        assert_eq!(course.last().unwrap().fame,world.fame(person.id),"{} ends at the actual living holders' tally",person.id.0);
        assert_eq!(ctx.fame_now(person.id),world.fame(person.id));
        let shown=ctx.fame_figure(person.id).unwrap();
        assert!(shown.starts_with(&format!("{} · #",super::grouped(u64::from(world.fame(person.id))))),"fame is shown as its figure and its place, not as a word everyone shares: {shown}");
    }
}

#[test]
fn karma_replayed_from_the_chronicle_ends_where_the_world_left_it() {
    let (saved,_)=climb();let world=&saved.world;let mut judged=0;
    for player in &world.players {
        let ctx=context(saved);
        let course=ctx.karma_course(player.id,world.time);
        assert_eq!(course.last().unwrap().1,player.renown.karma,"{} ends where the world has them",player.id.0);
        judged+=ctx.karma_judgments(player.id,world.time).len();
    }
    assert!(judged>0,"some of two hundred people were judged in eight days");
}

/// The replayed karma of every person of a saved run against the world's: `A2_RUN=runs/ref/90d cargo test ... -- --ignored`.
#[test]
#[ignore]
fn replayed_karma_of_a_saved_run_matches_the_world_wherever_it_claims_to_be_exact() {
    let root=std::env::var("A2_RUN").expect("A2_RUN names a saved run");
    let saved=crate::storage::load(std::path::Path::new(&root)).unwrap();
    let ctx=context(&saved);
    let (mut exact,mut inexact,mut inexact_wrong,mut wrong)=(0,0,0,Vec::new());
    for player in &saved.world.players {
        let end=saved.world.time;
        let replayed=ctx.karma_course(player.id,end).last().unwrap().1;
        if ctx.karma_course_exact(player.id,end) {
            exact+=1;
            if replayed!=player.renown.karma {wrong.push((player.id.0,replayed,player.renown.karma));}
        } else {inexact+=1;if replayed!=player.renown.karma {inexact_wrong+=1;}}
    }
    eprintln!("RESULT killers={} players={} exact={exact} inexact={inexact} inexact_but_differs={inexact_wrong} exact_mismatches={wrong:?}",saved.world.players.iter().filter(|player|player.renown.ceiling<saved.content.renown.karma_limit).count(),saved.world.players.len());
    assert!(wrong.is_empty(),"{wrong:?}");
}

#[test]
fn nothing_told_of_a_person_calls_them_dead() {
    // A person who has fallen is told by the name and the day; the words alive and dead are not for people.
    let saved=fixture();let telling=&saved.world.telling;
    let last_reader=saved.content.chronicle_kinds.iter().find(|kind|kind.name=="last-reader-died").expect("the kind exists").id;
    let sentence=telling.sentence(last_reader).expect("the kind is told");
    assert!(!sentence.contains("dead"),"{sentence}");
    for name in ["things-rests-dead","things-lot-held-dead"] {
        let text=&telling.template(name).unwrap_or_else(||panic!("{name} is told")).text;
        assert!(!text.contains("dead"),"{name}: {text}");
    }
}

#[test]
fn a_course_that_ends_where_the_world_did_not_is_not_called_exact() {
    // The world's own final karma and ceiling are the check on a replay: where they differ, a killing was charged on
    // the wrong event or twice, and no figure is better than a wrong one.
    let saved=fixture();let end=saved.world.time;let id=PlayerId(0);
    assert!(context(&saved).karma_course_exact(id,end),"a replay that ends where the world did is exact");
    let mut karma=saved.clone();karma.world.players[id.index()].renown.karma-=7;
    assert!(!context(&karma).karma_course_exact(id,end),"another karma at the end");
    let mut ceiling=saved.clone();ceiling.world.players[id.index()].renown.ceiling=-300;
    assert!(!context(&ceiling).karma_course_exact(id,end),"another ceiling at the end");
    assert!(context(&karma).karma_course_exact(PlayerId(1),end),"someone whose replay did match is still exact");
}

#[test]
fn the_deaths_by_a_players_hand_are_counted_after_the_four_outside_a_fight() {
    // The replay reads a death's cause as the player who struck it; that offset is the pack's own list of ways to die.
    let saved=fixture();let content=&saved.content;
    let ways=a2_content::runtime::DEATHS_OUTSIDE_A_FIGHT.len();
    assert_eq!(content.domain_len(a2_content::ChronicleDomain::DeathCause),Some(content.monsters.len()+content.bosses.len()+ways+usize::from(content.population.count)));
}

#[test]
fn a_judgment_marks_the_karma_course_and_is_said_when_pointed_at() {
    use a2_content::ChronicleConsequence;
    let mut saved=fixture();let id=PlayerId(0);
    let (kind,amount)=saved.content.chronicle_kinds.iter().find_map(|kind|kind.consequences.iter().find_map(|line|match line {ChronicleConsequence::Karma {role:0,amount} if *amount!=0=>Some((kind.name.clone(),*amount)),_=>None})).expect("a kind judges its first actor");
    saved.world.chronicle.clear();saved.world.time=SimTime(6*1440);
    event(&mut saved,&kind,vec![id],2*1440);
    // The world this stands for was settled day by day to where the replay ends; the figure is only drawn when it agrees.
    let ended=context(&saved).karma_course(id,saved.world.time).last().unwrap().1;
    saved.world.players[id.index()].renown.karma=ended;
    let ctx=context(&saved);
    let limit=i32::from(saved.content.renown.karma_limit);let settle=i32::from(saved.content.renown.karma_settle);
    let course=ctx.karma_course(id,saved.world.time);
    let judged=(i32::from(amount)).clamp(-limit,limit);
    // The judgment lands, and each new day after it settles the karma toward zero.
    assert_eq!(course[1],(SimTime(2*1440),i16::try_from(judged).unwrap()));
    let settled=judged-judged.signum()*judged.abs().min(settle);
    assert_eq!(course[2],(super::timeline::day_start(3),i16::try_from(settled).unwrap()),"{course:?}");
    // The course is a lane of the life's drawing; a judgment is a step in it, and what it was is in the life's own lines.
    let _=(&kind,amount);
    let life=ctx.person_lifeline(id,None);
    assert!(life.contains("<b>Karma</b>")&&life.contains("class=\"line s-karma\""),"{life}");
}

#[test]
fn a_killers_karma_lane_is_drawn_where_the_course_is_exact_though_no_judgment_moved_it() {
    use a2_protocol::DuelTerms;
    use a2_sim::{state::Life,violence::{ViolenceKind,ViolenceRecord}};
    let mut saved=fixture();
    let (killer,victim,witness)=(PlayerId(0),PlayerId(1),PlayerId(2));
    let at=6*1440;
    saved.world.time=SimTime(8*1440);
    saved.world.chronicle.clear();
    saved.world.violence.fights.clear();
    saved.content.violence.kill_ceiling=0;
    saved.content.violence.duel_kill_karma=0;
    saved.world.players[killer.index()].renown.ceiling=0;
    saved.world.players[killer.index()].renown.karma=0;
    let duel=event(&mut saved,"duel",vec![killer,victim,killer],at);
    saved.world.violence.fights.push(ViolenceRecord {
        episode:a2_base::ids::EpisodeId(0),killers:[None,Some(killer)],fight:FightId(0),time:SimTime(at),pair:[killer,victim],
        kind:ViolenceKind::Duel {promise:a2_base::ids::CommitmentId(0),terms:DuelTerms::FirstBlood,public:true},winner:Some(killer),dead:[false,true],harmed:[false,true],witnesses:vec![witness],event:duel,
    });
    let death=event(&mut saved,"death",vec![victim],at);
    let cause=saved.content.monsters.len()+saved.content.bosses.len()+a2_content::runtime::DEATHS_OUTSIDE_A_FIGHT.len()+usize::try_from(killer.0).unwrap();
    saved.world.chronicle[death.index()].value=i32::try_from(cause).unwrap();
    saved.world.players[victim.index()].life=Life::Dead {at:SimTime(at),event:death};
    let ctx=context(&saved);
    let player=&saved.world.players[killer.index()];
    let end=SimTime(at);
    let course=ctx.karma_course(killer,end);
    assert!(ctx.karma_course_exact(killer,end));
    assert!(ctx.karma_judgments(killer,end).is_empty());
    assert!(course.iter().all(|(_,karma)|*karma==0));
    assert!(i32::from(player.renown.ceiling)<i32::from(saved.content.renown.karma_limit));
    assert!(ctx.person_lifeline(killer,None).contains("<b>Karma</b>"));
}

#[test]
fn a_band_has_a_roster_history_and_person_link_without_mutating_the_world() {
    let mut saved=fixture();saved.world.ended=None;saved.world.queue.clear();
    let (founder,other)=(a2_base::ids::PlayerId(0),a2_base::ids::PlayerId(1));
    let wait=a2_protocol::Action::Wait {minutes:1};
    assert!(saved.world.apply(founder,a2_protocol::Turn {acts:vec![a2_protocol::Act::FoundBand {to:other}],action:wait.clone()}).act_failures.is_empty());
    let message=*saved.world.players[other.index()].standing.inbox.last().unwrap();
    assert!(saved.world.apply(other,a2_protocol::Turn {acts:vec![a2_protocol::Act::Reply {message,accept:true}],action:wait}).act_failures.is_empty());
    let before=saved.world.hash();let ctx=context(&saved);
    let group=a2_base::ids::GroupId(0);let html=sheet(&ctx,Ref::Group(group));
    assert!(html.contains("As told, by person and day")&&html.contains("leader")&&html.contains("Founded by"),"{html}");
    // The founding and the joining are marks on the lanes of those who did them, one lane to a person.
    assert_eq!(html.matches("class=\"band-lane\"").count(),2,"{html}");
    assert!(html.contains("class=\"band-mark join\"")&&html.contains(" founded the band\"")&&html.contains(" joined\""),"{html}");
    assert!(format!("{:?}",ctx.band_listing(Scope::WHOLE).rows).replace("\\\"","\"").contains("data-ref=\"u0\""));
    // A person's bands are a sheet of their own, opened from beside the band at the head of theirs.
    let bands=ctx.bands_sheet(founder);
    assert!(bands.eyebrow=="Ledger"&&bands.body.contains("data-ref=\"u0\"")&&bands.body.contains("<span class=\"bar now\""),"{}",bands.body);
    assert!(sheet(&ctx,Ref::Player(founder)).contains(&format!("<p class=\"onward\"><a class=\"more\" data-ref=\"{}\" data-kind=\"record\">The bands they have been of</a>",Ref::Bands(founder).key())));
    assert_eq!(saved.world.hash(),before);
}

/// Events of one kind that read alike on one day are one row that says how often, not the same line again.
#[test]
fn a_ledger_tells_identical_events_of_a_day_once_with_how_many() {
    let mut saved=fixture();
    for minute in [1000,1010,1020] {let id=event(&mut saved,"buy",vec![PlayerId(0)],minute);saved.world.chronicle[id.index()].value=40;}
    let other=event(&mut saved,"buy",vec![PlayerId(0)],2*1440);saved.world.chronicle[other.index()].value=40;
    let ctx=context(&saved);
    let events:Vec<&ChronicleEvent>=saved.world.chronicle.iter().filter(|event|event.time.0>0).collect();
    let (lines,_)=ctx.band_log(events);
    let told:Vec<String>=lines.iter().map(|line|format!("{} {}",line.get_attr("day").unwrap(),unlinked(&line.get_attr("told").unwrap().to_string()))).collect();
    assert_eq!(told.len(),2,"{told:?}");
    assert!(told[0].ends_with(" ×3")&&!told[1].contains('×'),"{told:?}");
}
/// A route sold as several facts records each at the whole price; a sheet tells the sale once, not once per leg at that price.
#[test]
fn the_legs_of_one_sale_are_not_each_told_at_the_whole_price() {
    let mut saved=fixture();
    let sold=[event(&mut saved,"fact-sold",vec![PlayerId(0),PlayerId(1)],100),event(&mut saved,"fact-sold",vec![PlayerId(0),PlayerId(1)],100),event(&mut saved,"fact-sold",vec![PlayerId(0),PlayerId(1)],200),event(&mut saved,"buy",vec![PlayerId(0)],100)];
    for id in &sold[..2] {saved.world.chronicle[id.index()].commitment=Some(a2_base::ids::CommitmentId(0));}
    saved.world.chronicle[sold[3].index()].commitment=Some(a2_base::ids::CommitmentId(0));
    let ctx=context(&saved);
    let at=|at:usize|&saved.world.chronicle[sold[at].index()];
    assert!(ctx.is_leg_of_same_sale(at(0),at(1)),"two facts of one sale");
    assert!(!ctx.is_leg_of_same_sale(at(0),at(0)),"not itself");
    assert!(!ctx.is_leg_of_same_sale(at(0),at(2)),"a sale of another exchange");
    assert!(!ctx.is_leg_of_same_sale(at(0),at(3)),"an event of the same exchange that is not a sale");
}
/// A count of one takes the singular, and an "a" before a filled-in word takes that word's sound.
#[test]
fn a_count_and_an_article_filled_into_a_template_agree_with_the_word() {
    let saved=fixture();let ctx=context(&saved);
    assert_eq!(ctx.say_counted("tie-others",1,&[]),"and 1 other they knew by sight");
    assert_eq!(ctx.say_counted("tie-others",2,&[]),"and 2 others they knew by sight");
    assert_eq!(ctx.say_plain("codex-e-sever",&[("{part}","eye".to_owned())]),"severs an eye part");
    assert_eq!(ctx.say_plain("codex-e-sever",&[("{part}","head".to_owned())]),"severs a head part");
    assert_eq!(super::ties::company_tip(1,"day 4",1),"1 hunt together, day 4 · 1 fight won");
    assert_eq!(super::ties::company_tip(5,"days 4–9",12),"5 hunts together, days 4–9 · 12 fights won");
}
/// A fact the tab gives no sheet is still words about someone, and the someone is a mention (the dead drawn as the dead).
#[test]
fn a_fact_without_a_sheet_still_links_the_person_it_is_about() {
    let saved=fixture();let ctx=context(&saved);
    let luck=saved.content.facts.iter().find(|fact|fact.name=="luck").expect("the pack has a fact of luck").id;
    let key=a2_sim::state::FactKey {kind:luck,a:1,b:0};
    assert!(!ctx.has_sheet(Ref::Fact(key)),"no travelling fact is held for this one");
    let said=ctx.mention(Ref::Fact(key));
    assert!(said.contains(&format!("data-ref=\"{}\"",Ref::Player(PlayerId(1)).key()))&&unlinked(&said).starts_with("how lucky "),"{said}");
}
#[test]
fn item_kinds_without_run_representations_are_plain_mentions_without_sheets() {
    let mut saved=fixture();
    let held=saved.world.items.first().expect("the run has item instances").kind;
    saved.world.players[0].inventory.insert(held,1);
    let ctx=context(&saved);
    let unrepresented=saved.content.items.iter().map(|item|item.id).find(|kind|!ctx.has_sheet(Ref::Kind(*kind))).expect("the run does not represent every item kind");
    assert!(ctx.has_sheet(Ref::Kind(held)),"an item kind present in the world keeps its sheet");
    let mention=ctx.mention(Ref::Kind(unrepresented));
    assert!(!mention.contains("<a "),"{mention}");
    ctx.mention(Ref::Kind(held));
    assert!(ctx.library().contains(&format!("data-sheet=\"{}\"",Ref::Kind(held).key())));
}
#[test]
fn an_unchanged_item_instance_opens_its_kind_sheet() {
    let mut saved=fixture();
    let item={
        let ctx=context(&saved);
        saved.world.items.iter().find(|item|item.plus==0&&item.grade==0&&item.durability==saved.content.items[item.kind.index()].durability&&!ctx.noted().items.iter().any(|story|story.item==item.id)).expect("the run has an unchanged item without its own story").clone()
    };
    saved.world.players[0].inventory.insert(item.kind,1);
    let ctx=context(&saved);
    assert_eq!(ctx.key(Ref::Gear(item.id)),Ref::Kind(item.kind).key());
    let mention=ctx.mention(Ref::Gear(item.id));
    assert!(mention.contains(&format!("data-ref=\"{}\"",Ref::Kind(item.kind).key())),"{mention}");
    assert!(mention.contains(&escape(&gear_name(&saved,item.id))),"{mention}");
    assert!(ctx.library().contains(&format!("data-sheet=\"{}\"",Ref::Kind(item.kind).key())));
}
/// Rows that read alike on one day are one row that says how many, in the place of the first.
#[test]
fn rows_that_read_alike_on_one_day_are_one_row_with_how_many() {
    let row=|day:&str,told:&str|(day.to_owned(),told.to_owned(),());
    let folded=super::works::fold_alike(vec![row("Day 4","kept"),row("Day 4","sold"),row("Day 4","kept"),row("Day 5","kept"),row("Day 4","kept")]);
    let told:Vec<(&str,&str)>=folded.iter().map(|(day,told,())|(day.as_str(),told.as_str())).collect();
    assert_eq!(told,[("Day 4","kept ×3"),("Day 4","sold"),("Day 5","kept")]);
}
/// A wound's sheet says what part it is left on with the article of the part's name: an eye part, a head part.
#[test]
fn a_wound_sheet_gives_the_part_it_is_left_on_the_article_of_its_name() {
    let saved=fixture();let ctx=context(&saved);
    let wounds=u8::try_from(saved.battle.wounds.len()).expect("wounds fit");
    for wound in 0..wounds {ctx.mention(a2_analysis::told::Rule::Wound(a2_battle::WoundId(wound)));}
    let library=ctx.library();
    let mut deep=0;
    for wound in 0..wounds {
        let said=entry_text(&library,&Ref::Term(Term::Rule(a2_analysis::told::Rule::Wound(a2_battle::WoundId(wound)))).key());
        for after in said.split("deep into a").skip(1) {
            deep+=1;
            let word=after.trim_start_matches([' ']).split_whitespace().next().unwrap_or("");
            assert!(!a2_base::prose::takes_an(word),"\"a {word}\" in {said}");
        }
        assert!(!said.contains("deep into an ")||a2_base::prose::takes_an(said.split("deep into an ").nth(1).and_then(|rest|rest.split_whitespace().next()).unwrap_or("")),"{said}");
    }
    assert!(deep>0,"some wound is left on a named kind of part");
}
/// Each fact of one sale is recorded at the whole price, so the sale is counted once in what a person's sales fetched.
#[test]
fn a_sale_of_several_facts_counts_its_price_once() {
    let mut saved=fixture();
    let legs=[event(&mut saved,"fact-sold",vec![PlayerId(0),PlayerId(1)],100),event(&mut saved,"fact-sold",vec![PlayerId(0),PlayerId(1)],100),event(&mut saved,"fact-sold",vec![PlayerId(0),PlayerId(2)],900)];
    for id in &legs[..2] {saved.world.chronicle[id.index()].commitment=Some(a2_base::ids::CommitmentId(0));}
    let sold:Vec<_>=legs.iter().zip([PlayerId(1),PlayerId(1),PlayerId(2)]).zip([280u32,280,40]).map(|((id,buyer),price)|(*id,buyer,None,price)).collect();
    assert_eq!(super::knowledge::sold_total(&saved.world,&sold),320,"the two legs of one sale are 280 once, and the sale without a commitment is 40");
}
#[test]
fn a_persons_tooltip_never_says_alive_or_dead_and_gives_the_day_the_fallen_fell() {
    let mut saved=fixture();
    let (living,fallen)=(PlayerId(0),PlayerId(1));
    let minute=10*1440;
    let death=event(&mut saved,"death",vec![fallen],minute);
    saved.world.players[fallen.index()].life=a2_sim::state::Life::Dead {at:SimTime(minute),event:death};
    saved.world.time=SimTime(40*1440);
    let ctx=context(&saved);
    ctx.mention(Ref::Player(living));ctx.mention(Ref::Player(fallen));
    let library=ctx.library();
    let (alive_tip,fell_tip)=(tip_of(&library,&Ref::Player(living).key()),tip_of(&library,&Ref::Player(fallen).key()));
    let level=saved.world.players[living.index()].body.level;
    assert!(alive_tip.contains(&format!(" · level {level} · ")),"the living are told by how far they came: {alive_tip}");
    assert!(fell_tip.contains(" · fell day 10 · "),"the fallen by the day they fell: {fell_tip}");
    for tip in [alive_tip,fell_tip] {
        let lower=tip.to_lowercase();
        assert!(tip.starts_with('#')&&!lower.contains("alive")&&!lower.contains("dead")&&!lower.contains("died"),"the name says who has fallen, not the tooltip: {tip}");
    }
}

#[test]
fn a_link_to_a_person_who_fell_carries_the_mark_of_every_kind_of_link() {
    let mut saved=fixture();
    let (living,fallen)=(PlayerId(0),PlayerId(1));
    let death=event(&mut saved,"death",vec![fallen],10*1440);
    saved.world.players[fallen.index()].life=a2_sim::state::Life::Dead {at:SimTime(10*1440),event:death};
    saved.world.time=SimTime(40*1440);
    let ctx=context(&saved);
    let skill=a2_base::ids::SkillId(0);
    let links=|who:PlayerId|[ctx.mention(Ref::Player(who)),ctx.mention(Ref::Death(who)),ctx.mention(Ref::Craft(who,skill)),ctx.mention(Ref::Bands(who))];
    for link in links(fallen) {assert!(link.contains(" data-gone=\"true\""),"a link to someone who fell is marked whatever it opens: {link}");}
    for link in links(living) {assert!(!link.contains("data-gone"),"{link}");}
    // The mark is the only thing that says it: the tier and kind are what every name carries.
    let player=ctx.mention(Ref::Player(fallen));
    assert!(player.contains(" data-kind=\"player\"")&&player.contains(" data-tier=\""),"{player}");
}

#[test]
fn health_shifts_state_as_it_falls() {
    let saved=fixture();
    // Health falls from green through yellow to red, a share at a time; the rest of the gauges keep their own hue.
    let ctx=context(&saved);
    let state=|after:u32|{
        let gauge=ctx.assets.render("reading-bar.html",minijinja::context! {gauges=>vec![minijinja::context! {label=>"Health",figure=>"",kind=>"hp",share=>after*10,reveal=>""}],rows=>Vec::<minijinja::Value>::new()});
        gauge.split("data-state=\"").nth(1).expect("a health gauge has a state").split('"').next().unwrap().to_owned()
    };
    assert_eq!((state(100),state(45),state(10)),("high".to_owned(),"mid".to_owned(),"low".to_owned()));
}

#[test]
fn nerve_is_told_with_how_someone_stands_and_a_way_a_test_left_is_a_line_with_the_day_they_came_by_it() {
    let mut saved=fixture();let id=PlayerId(0);let entry=saved.content.nerve_entries.iter().find(|row|row.level==1&&!row.held).unwrap();let cause=saved.content.stress_causes.iter().find(|row|row.name=="dungeon").unwrap().id;
    saved.world.players[id.index()].nerve.stress=20;saved.world.players[id.index()].nerve.course.marks.push(a2_sim::life::nerve::MarkGrade {event:None,until:None,entry:entry.id,grade:1,day:2,cause});
    let way=entry.mark;
    saved.world.players[id.index()].nerve.leisure.lifestyle.push((way,1));saved.world.players[id.index()].nerve.leisure.lifestyle.sort_by_key(|(kind,_)|*kind);
    // Its course is on the lifeline, not the sheet's standing: stress rises 12 on day 1 and another 8 on day 2.
    for (day,value) in [(1,12),(2,20)] {
        let strained=event(&mut saved,"nerve-strained",vec![id],day*1440);
        let row=&mut saved.world.chronicle[strained.index()];row.value=value;row.second=Some(i32::from(cause.0));
    }
    saved.world.time=SimTime(4*1440);
    let ctx=context(&saved);
    let sheet=sheet(&ctx,Ref::Player(id));
    let standing=section_of(&sheet,"standing").expect("the sheet says how they stand");
    // Health, fatigue and stress are each a bar beside its word, and the figures behind each are said when the bar is pointed at.
    let gauge=|label:&str|standing.split(&format!("<span>{label}</span>")).nth(1).unwrap_or_else(||panic!("how they stand says their {label}")).split("</div>").nth(1).unwrap();
    let stress=gauge("Stress");
    assert!(standing.contains("<span>Stress</span><b>20 / 100</b>")&&stress.contains("class=\"meter stress\"")&&stress.contains("--share:20.0")&&stress.contains("data-reveal=\""),"{stress}");
    assert!(!stress.contains("<title>"),"the words are behind the bar: {stress}");
    let health=gauge("Health");
    assert!(health.contains("data-reveal=\"")&&health.contains("class=\"meter hp\" data-state=\""),"{health}");
    assert!(standing.contains("<span>Fatigue</span>")&&!standing.contains("Stress over time")&&!standing.contains("Biggest changes")&&!standing.contains("<h4>Nerve</h4>"),"{standing}");
    // Stress is a course of its own among the lanes of the life, peaking where it went.
    let life=ctx.person_lifeline(id,None);
    assert!(life.contains("<b>Stress</b>")&&life.contains("class=\"line s-stress\""),"{life}");
    // A way of life they came by since the first day is named among their character, and has no sheet of its own.
    let character=section_of(&sheet,"character").unwrap();
    let key=Ref::Term(Term::Trait(way)).key();
    assert!(character.contains(&format!("data-term=\"{key}\"")),"the way is named in the character section: {character}");
    assert!(!super::sheets::Ctx::library(&ctx).contains("Way of life"),"a way of life is no sheet");
}

#[test]
fn a_world_too_large_for_full_sheets_gives_them_to_the_people_the_page_names() {
    let saved=fixture();let mut ctx=context(&saved);ctx.all_full=false;
    // A person named by the report gets a full sheet.
    let named=sheet(&ctx,Ref::Player(PlayerId(0)));
    let other=PlayerId(3);ctx.mention(Ref::Player(other));ctx.featured.borrow_mut()[other.index()]=false;
    let library=ctx.library();let folded=library.split(&format!("data-sheet=\"p{}\"",other.0)).nth(1).unwrap().split("</template>").next().unwrap();
    assert!(section_of(&named,"character").is_some()&&!named.contains("A brief sheet."),"{named}");
    // A brief sheet keeps who they are in a line, and their figures; the lifeline and the story are for full sheets.
    assert!(folded.contains("A brief sheet.")&&section_of(folded,"character").is_none()&&folded.contains("<dl class=\"facts\">")&&section_of(folded,"lifeline").is_none()&&section_of(folded,"story").is_none()&&folded.contains("<p class=\"lede\">"),"{folded}");
    // In a world of ordinary size everyone has the full sheet, named or not.
    let ctx=context(&saved);
    assert!(section_of(&sheet(&ctx,Ref::Player(PlayerId(3))),"character").is_some());
}
#[test]
fn by_default_every_listed_person_has_the_full_sheet_however_large_the_world() {
    let (saved,html)=climb();
    assert!(saved.world.players.len()>20,"the run is larger than the cap sheets once had");
    for tab in ["floor-1","floor-2"] {
        for player in &saved.world.players {
            let key=Ref::Player(player.id).key();
            if !has_entry(html,tab,&key) {continue;}
            assert!(full_sheet(html,tab,player.id).is_some(),"{tab}: {key} has only a brief sheet");
        }
    }
}
#[test]
fn a_thing_and_a_creature_with_a_picture_carry_it_and_the_page_holds_it_once() {
    use a2_content::codex::IconImage;
    let mut saved=fixture();
    let item=saved.content.items.iter().find(|item|item.kind==a2_content::ItemKind::Armor).unwrap().id;
    let bare=saved.content.items.iter().find(|other|other.kind==a2_content::ItemKind::Armor&&other.id!=item).unwrap().id;
    let monster=saved.content.monsters[0].id;
    let icons=&mut saved.codex.lore.icons;
    icons.images=vec![IconImage {webp:b"RIFF\0\0\0\0WEBPVP8X".to_vec()}];
    icons.items.push((item,0));icons.creatures.push((monster,0));
    saved.world.players[0].inventory.insert(item,1);
    let ctx=context(&saved);
    ctx.mention(Ref::Kind(item));ctx.mention(Ref::Kind(item));ctx.mention(Ref::Monster(monster));ctx.mention(Ref::Kind(bare));
    let library=ctx.library();
    let named:Vec<&str>=library.split("<template data-sheet=\"").skip(1).filter(|entry|entry.split('>').next().unwrap().contains("data-icon=\"0\"")).map(|entry|entry.split('"').next().unwrap()).collect();
    // The item, the piece it is in a fight, and the creature each name their picture; a thing with no file names none.
    assert!(named.contains(&Ref::Kind(item).key().as_str())&&named.contains(&Ref::Monster(monster).key().as_str())&&!named.contains(&Ref::Kind(bare).key().as_str())&&named.len()==4,"an item's entry, its fight counterpart's, a creature's and its kind's each name their picture: {named:?}");
    let used=ctx.icons.take();
    assert_eq!(used.len(),1,"two entries of one image are one table row");
    let table=super::icons::table(&saved.codex.lore.icons,&used);
    assert_eq!(table.matches("data:image/webp;base64,").count(),1,"{table}");
    assert!(table.contains("\"0\":\"data:image/webp;base64,UklGRgAAAABXRUJQVlA4WA==\""),"{table}");
    assert_eq!(super::icons::table(&saved.codex.lore.icons,&Default::default()),"","a page that uses no pictures carries no table");
}
#[test]
fn a_battle_piece_that_is_a_world_item_names_the_items_picture_wherever_it_is_linked() {
    use a2_content::codex::IconImage;
    use a2_analysis::told::Rule;
    let mut saved=fixture();
    // The fight's "in hand" and "worn" links name the battle piece, which is the world item mirrored by it.
    let (kind,equipment)=saved.world.links.equipment.iter().enumerate().find_map(|(index,mirrored)|mirrored.map(|equipment|(a2_base::ids::ItemKindId(index as u16),equipment))).expect("the fight rules mirror a world item");
    let icons=&mut saved.codex.lore.icons;
    icons.images=vec![IconImage {webp:b"RIFF\0\0\0\0WEBPVP8X".to_vec()}];
    icons.items.push((kind,0));
    let ctx=context(&saved);ctx.mention(Term::Rule(Rule::Equipment(equipment)));
    let library=ctx.library();
    let key=Ref::Term(Term::Rule(Rule::Equipment(equipment))).key();
    let head=library.split(&format!("data-sheet=\"{key}\"")).nth(1).expect("the term's entry is in the library").split('>').next().unwrap();
    assert!(head.contains("data-icon=\"0\""),"a term for a world item names its picture: {head}");
}

#[test]
fn repeated_mentions_keep_each_label_and_the_shared_sheet_standing_boundary() {
    let saved=fixture();
    let ctx=context(&saved).standing(Moment::End,None,None,true);
    let target=Ref::Player(PlayerId(0));
    let page=ctx.mention_as(target,"<first & name>");
    assert!(page.contains("data-tier="));
    assert!(page.ends_with("&lt;first &amp; name&gt;</a>"));
    ctx.writing.set(Some(Ref::Location(saved.content.population.start)));
    let sheet=ctx.mention_as(target,"second's name");
    assert_eq!(sheet,"<a class=\"ref\" data-ref=\"p0\" data-kind=\"player\">second&#39;s name</a>");
    ctx.writing.set(None);
    let again=ctx.mention_as(target,"<first & name>");
    assert_eq!(again,page);
    assert!(ctx.featured.borrow()[0]);
    assert_eq!(ctx.entries().keys().filter(|key|key.as_str()=="p0").count(),1);
}

#[test]
fn an_outing_a_line_of_the_life_already_tells_is_not_told_again_beside_it() {
    use super::person::story::StoryItem;
    let saved=fame_fixture();let ctx=context(saved);
    let mut told_by_a_line=0;
    for person in &saved.world.players {
        let cited:std::collections::BTreeSet<_>=ctx.biographies.lines(person.id).iter().flat_map(|line|&line.evidence)
            .filter_map(|event|saved.world.chronicle[event.index()].expedition).collect();
        told_by_a_line+=ctx.expeditions_of(person.id).iter().filter(|expedition|cited.contains(&expedition.id)).count();
        for item in ctx.story_items(person.id) {
            if let StoryItem::Outing(expedition)=item {assert!(!cited.contains(&expedition.id),"outing {} is told by a line of {}'s life and again as its own",expedition.id.0,person.id.0);}
        }
    }
    assert!(told_by_a_line>0,"the run must hold an outing that a life tells, or this checks nothing");
}

#[test]
fn a_boss_sheet_links_every_attempt_on_it_floor_boss_and_field_boss_alike() {
    let mut saved=fame_fixture().clone();
    let bosses:Vec<BossId>=saved.content.bosses.iter().filter(|boss|boss.field).map(|boss|boss.id).chain([BossId(0)]).collect();
    assert!(bosses.len()>=2,"the shipped world has a field boss as well as a floor boss");
    // After every fight the run kept, so that they stay in order.
    let mut next=saved.world.fights.last().map_or(0,|fight|fight.id.0+1).max(saved.world.fight_count);
    for &boss in &bosses {
        for (day,result) in [FightResult::Fled,FightResult::Defeated,FightResult::Won].into_iter().enumerate() {
            let mut fight=boss_attempt(&saved,boss,Vec::new());fight.id=FightId(next);fight.time=SimTime(1440*u32::try_from(day).unwrap()+100);fight.result=result;
            next+=1;saved.world.fights.push(fight);
        }
    }
    saved.world.fight_count=next;
    let ctx=context(&saved);
    for &boss in &bosses {
        let body=sheet(&ctx,Ref::Boss(boss));
        let attempts:Vec<FightId>=saved.world.fights.iter().filter(|fight|fight.boss==Some(boss)).map(|fight|fight.id).collect();
        assert!(attempts.len()>=3);
        // A list is five rows: where there are more, the first are kept, then a line that counts the rest, and the last row is the last attempt.
        let came=section_of(&body,"came").expect("a boss tells who came for it");
        assert!(lead_of(&body,"came")==Some("Who came for it")&&came.matches("class=\"row\"").count()<=5,"{boss:?}: {body}");
        // Everyone who came is on the days of the run: a lane for each where there are few, one strip where there are many.
        let marches:Vec<_>=ctx.groups().raids.iter().filter(|company|company.boss==boss).map(|company|company.raid).collect();
        let unled=saved.world.fights.iter().filter(|fight|fight.boss==Some(boss)&&!fight.raid.is_some_and(|raid|marches.contains(&raid))).count();
        if marches.len()+unled<=5 {
            assert!(came.contains("<div class=\"strip")&&came.contains("<div class=\"axis\">"),"{boss:?} sets each on the days: {came}");
        } else {
            assert!(came.contains("<div class=\"dstrip\"")&&came.contains("<div class=\"dtick\""),"{boss:?} sets them on one strip of days: {came}");
        }
        let last=attempts.last().unwrap();
        assert!(came.contains(&format!("data-ref=\"{}\"",Ref::Fight(*last).key())),"{boss:?} links its last attempt {last:?}: {came}");
        for words in ["victory"] {assert!(came.contains(words),"{boss:?} says how its last attempt ended: {words}");}
    }
}

#[test]
fn omitted_boss_marches_open_a_complete_list_of_the_marches() {
    use a2_analysis::ties::{RaidCompany,RaidOutcome};
    use a2_base::ids::{EventId,RaidId};
    let saved=fixture();
    let boss=saved.content.floors[0].boss.expect("the first floor has a boss");
    let place=saved.content.bosses[boss.index()].location;
    let raids=(0..7).map(|id|RaidCompany {
        raid:RaidId(id),boss,leader:PlayerId(0),mustered:vec![PlayerId(0)],formed:SimTime(100+id),muster:EventId(id),place,
        calls_before:0,left:Vec::new(),fights:Vec::new(),outcome:RaidOutcome::BrokeUp,
    }).collect();
    let ctx=context(&saved);
    assert!(ctx.groups.set(crate::report::ties::Groups {companies:Vec::new(),households:Vec::new(),raids}).is_ok());
    let all_key=Ref::BossMarches(boss).key();
    ctx.mention(Ref::Boss(boss));
    let library=ctx.library();
    let boss_sheet=sheet_in(&library,&Ref::Boss(boss).key());
    let came=section_of(&boss_sheet,"came").expect("the boss lists its marches");
    assert!(came.contains(&format!("<a class=\"more\" data-ref=\"{all_key}\" data-kind=\"group\">and 2 more marches before it</a>")),"{came}");
    let all=sheet_in(&library,&all_key);
    assert_eq!(section_of(&all,"marches").unwrap().matches("class=\"row\"").count(),7,"{all}");
    for id in 0..7 {
        assert!(all.contains(&format!("data-ref=\"r{id}\"")),"march {id} is reachable from the complete list: {all}");
        let _=sheet_in(&library,&Ref::Raid(RaidId(id)).key());
    }
}

#[test]
fn the_world_is_told_as_a_front_page_threads_and_records_and_no_longer_by_topic() {
    let saved=fame_fixture();
    let tab=tabs(saved).pop().unwrap();
    let scores=a2_analysis::notability::scores(&saved.world,&saved.content);
    let told=chapters(&tab,&scores);
    let titles:Vec<&str>=told.iter().map(|chapter|chapter.title.as_str()).collect();
    assert_eq!(titles[0],"Overview");assert_eq!(titles[1],"The front page","{titles:?}");
    for gone in ["Parties","Work and trade","Consequences","Nerve","Exploration","Beginnings"] {assert!(!titles.contains(&gone),"{gone} is no longer a chapter: {titles:?}");}
    assert_eq!(*titles.last().unwrap(),"Ending");assert!(titles.contains(&"Records"));
    // The cards stand between the front page and what is told in the meantime: each opens with where, when and who.
    let first=2;let last=titles.iter().position(|title|*title=="Meanwhile"||*title=="Also this stretch"||*title=="Records").expect("the cards are followed by the records");
    let threads:Vec<&Chapter>=told[first..last].iter().collect();
    assert!(!threads.is_empty()&&threads.len()<=threads::THREADS,"a run of eight days has a story or more: {titles:?}");
    let mut seen=std::collections::BTreeSet::new();
    for thread in &threads {
        assert!(seen.insert(thread.title.clone()),"no two cards share a title: {titles:?}");
        assert!(thread.paragraphs.len()>=2,"a card is more than its header");
        assert!(thread.paragraphs.iter().all(|paragraph|paragraph.text.matches('"').count()%2==0),"a card tells each thing whole, so no quotation is left open");
        assert!(!thread.paragraphs.iter().any(|paragraph|paragraph.text.starts_with("The last of it came on day")),"a card closes on no line that says nothing");
    }
    let front=&told[1];
    assert!(front.paragraphs.len()<=2+10+12,"ten headlines and the people at most");
}

