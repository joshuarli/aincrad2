//! A read-only world history with inspectable entities and no external assets.
use std::collections::{BTreeMap,BTreeSet};
use std::fmt::Write;
use a2_analysis::{biography::BiographyIndex,floors::{self,Clear},history,stories::{Recognised,Teller},told::{Entity,Told}};
use a2_base::{SimTime,ids::{BossId,EventId,LocationId,PlayerId}};
use a2_content::FloorDef;
use a2_sim::{World,state::{ChronicleEvent,EndReason}};
use crate::storage::SavedRun;
mod bands;
mod craft;
mod lives;
mod board;
mod whimsy;
mod nerve;
mod panels;
mod person;
mod codex;
mod economy;
mod expedition;
mod fight;
mod sheets;
mod livelihood;
mod works;
mod things;
mod ties;
mod timeline;
mod facts;
mod why;
mod knowledge;
mod renown;
mod places;
use codex::{Term,Word};
use sheets::{Ctx,Moment,Ref,Template};

struct ChapterParagraph {text:String,evidence:Vec<EventId>}
struct Chapter {title:&'static str,paragraphs:Vec<ChapterParagraph>}
impl Chapter {
    fn new(title:&'static str)->Self {Self {title,paragraphs:vec![]}}
    fn add(&mut self,text:String,events:impl IntoIterator<Item=EventId>) {
        self.paragraphs.push(ChapterParagraph {text,evidence:events.into_iter().collect()});
    }
}
fn escape(text:&str)->String {
    text.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&#39;")
}
/// Digits in groups of three, so experience totals scan at a glance.
fn grouped(value:u64)->String {
    let digits=value.to_string();
    digits.as_bytes().rchunks(3).rev().map(|group|std::str::from_utf8(group).expect("ASCII digits")).collect::<Vec<_>>().join(",")
}
fn readable(text:&str)->String {text.replace('-'," ")}
fn proper_name(text:&str)->String {
    readable(text).split_whitespace().enumerate().map(|(index,word)| {
        if index>0&&matches!(word,"of"|"the"|"and") {return word.to_owned();}
        let mut letters=word.chars();let first=letters.next().expect("nonempty word");
        first.to_uppercase().chain(letters).collect::<String>()
    }).collect::<Vec<_>>().join(" ")
}
fn names(_saved:&SavedRun,actors:&[PlayerId])->String {
    let pills:Vec<_>=actors.iter().map(|id|ptok(*id)).collect();
    match pills.as_slice() {[]=>"the players".into(),[one]=>one.clone(),[first,second]=>format!("{first} and {second}"),_=>format!("{} and {}",pills[..pills.len()-1].join(", "),pills.last().expect("nonempty cast"))}
}
fn ptok(id:PlayerId)->String {format!("\0P{}\0",id.0)}
fn ltok(id:LocationId)->String {format!("\0L{}\0",id.0)}
fn btok(id:BossId)->String {format!("\0B{}\0",id.0)}
/// A word of the chapter's own that is a term of the game: `label` is what the sentence
/// says, and the term is what it opens.
fn wtok(word:Word,label:&str)->String {format!("\0W{}:{label}\0",Word::ALL.iter().position(|known|*known==word).expect("every word is listed"))}
fn ctok(career:a2_base::ids::CareerId,label:&str)->String {format!("\0C{}:{label}\0",career.0)}
// Inline tokens (`\0P3\0`, `\0W0:level\0`) become links in `rich`; text segments are
// escaped there and tokens never pass through `escape`. A token may carry the words the
// sentence uses after a colon; without them the link reads as the thing's own name.
fn token_ref(token:&str)->(Ref,Option<&str>) {
    let (kind,rest)=token.split_at(1);
    let (raw,label)=match rest.split_once(':') {Some((raw,label))=>(raw,Some(label)),None=>(rest,None)};
    let target=match kind {
        "P"=>Ref::Player(PlayerId(raw.parse().expect("player token carries an ID"))),
        "L"=>Ref::Location(LocationId(raw.parse().expect("location token carries an ID"))),
        "B"=>Ref::Boss(BossId(raw.parse().expect("boss token carries an ID"))),
        "W"=>Ref::Term(Term::Word(Word::ALL[raw.parse::<usize>().expect("word token carries an index")])),
        "C"=>Ref::Term(Term::Career(a2_base::ids::CareerId(raw.parse().expect("career token carries an ID")))),
        _=>panic!("unknown entity token {token}"),
    };
    (target,label)
}
fn rich(ctx:&Ctx,text:&str)->String {
    let mut out=String::new();let mut token=false;
    for part in text.split('\0') {
        if token {
            let (target,label)=token_ref(part);
            out.push_str(&match label {Some(label)=>ctx.mention_as(target,label),None=>ctx.mention(target)});
        } else {out.push_str(&escape(part));}
        token= !token;
    }
    out
}
fn gear_name(saved:&SavedRun,item:a2_base::ids::ItemId)->String {
    let instance=&saved.world.items[item.index()];
    let kind=&saved.content.items[instance.kind.index()].name;
    if instance.plus>0 {format!("{} +{}",proper_name(kind),instance.plus)} else {proper_name(kind)}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Standing {rank:usize,xp:u64,strength:u8}
struct Standings {order:Vec<PlayerId>,players:Vec<Standing>}
impl Standings {
    fn new(saved:&SavedRun)->Self {
        let xp:Vec<_>=saved.world.players.iter().map(|player| {
            u64::from(player.body.level.checked_sub(1).expect("players start at level one"))*u64::from(saved.content.tuning.xp_per_level)+u64::from(player.body.xp)
        }).collect();
        let mut order:Vec<_>=saved.world.players.iter().map(|player|player.id).collect();
        order.sort_by_key(|id|(std::cmp::Reverse(xp[id.index()]),*id));
        let highest=xp.iter().copied().max().unwrap_or(0);
        let mut players=vec![Standing {rank:0,xp:0,strength:0};xp.len()];
        for (index,id) in order.iter().enumerate() {
            // Presentation tiers express experience relative to this population.
            let strength=(xp[id.index()]*4).checked_div(highest).map_or(0,|share|u8::try_from(share).expect("strength is at most four"));
            players[id.index()]=Standing {rank:index+1,xp:xp[id.index()],strength};
        }
        Self {order,players}
    }
}
fn rarity_name(rarity:a2_content::ItemRarity)->&'static str {
    match rarity {
        a2_content::ItemRarity::Poor=>"poor",a2_content::ItemRarity::Common=>"common",
        a2_content::ItemRarity::Uncommon=>"uncommon",a2_content::ItemRarity::Rare=>"rare",
        a2_content::ItemRarity::Epic=>"epic",a2_content::ItemRarity::Legendary=>"legendary",
    }
}
fn kind<'a>(saved:&'a SavedRun,event:&ChronicleEvent)->&'a str {&saved.content.chronicle_kinds[event.kind.index()].name}
fn events<'a>(saved:&'a SavedRun,name:&str)->Vec<&'a ChronicleEvent> {
    saved.world.chronicle.iter().filter(|event|kind(saved,event)==name).collect()
}
/// Told words as a chapter writes them: what they name as the tokens `rich` makes links of.
fn tokens(told:&Told)->String {
    let mut text=String::new();let mut at=0;
    for mention in &told.mentions {
        text.push_str(&told.text[at..mention.range.start]);at=mention.range.end;
        let label=&told.text[mention.range.clone()];
        text.push_str(&match mention.entity {Entity::Player(id)=>ptok(id),Entity::Location(id)=>ltok(id),Entity::Boss(id)=>btok(id),Entity::Career(id)=>ctok(id,label),_=>label.to_owned()});
    }
    text.push_str(&told.text[at..]);text
}
/// What the story pack's storylets say in one chapter of a tab. Each line is said of the
/// one match of its storylet that rests on the most significant events, among those some
/// of whose evidence happened in the stretch the tab tells. Says how many lines it added.
fn recognised(tab:&Tab,scores:&[i64],chapter:a2_story::Chapter,into:&mut Chapter)->usize {
    let saved=&tab.saved;let teller=Teller {program:&saved.story_program,world:&saved.world,content:&saved.content};
    let weight=|matched:&a2_story::StoryMatch|matched.evidence.iter().take(8).map(|id|scores[id.index()]).sum::<i64>();
    let mut added=0;
    for pattern in 0..saved.story.definition.patterns.len() {
        let pattern=u16::try_from(pattern).expect("a story pack's storylets fit their index");
        let Some(matched)=saved.recognised.matches.iter().filter(|matched|matched.pattern==pattern&&!matched.repeat&&matched.evidence.iter().any(|id|tab.tells(saved.world.chronicle[id.index()].time)))
            .min_by_key(|matched|(std::cmp::Reverse(weight(matched)),matched.completed,matched.cast.clone())) else{continue;};
        for line in saved.story_program.history(pattern).iter().filter(|line|line.chapter==chapter) {
            into.add(tokens(&teller.say(matched,&line.pieces,&[])),matched.evidence.iter().take(8).copied());added+=1;
        }
    }
    added
}

/// How a tab's floor stood at the tab's moment.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum FloorState {Cleared {boss:BossId},Unfinished}

/// One tab of the history: the run as it stood at one moment, and the stretch of it the
/// tab tells. A completed floor's tab stands at the minute its boss fell and tells what
/// happened since the floor below fell. A run that stopped on a floor it had not
/// completed ends on that floor's tab, which stands at the end of the run.
struct Tab {
    /// The tab's name in the page's address and on the panels it shows.
    key:String,
    /// The floor told. A pack that names no floors has one tab and it tells no floor; so
    /// does whatever a run recorded after its last floor fell.
    floor:Option<u8>,
    state:FloorState,
    /// The fall of the floor the tab before this one tells; nothing before the first tab.
    since:Option<Clear>,
    /// The last tab stands at the end of the run.
    last:bool,
    /// The run's packs with the world of this tab's moment.
    saved:SavedRun,
}
impl Tab {
    /// Whether something recorded at `time` is in the stretch this tab tells.
    fn tells(&self,time:SimTime)->bool {self.since.is_none_or(|since|time>since.time)}
    fn events(&self,name:&str)->Vec<&ChronicleEvent> {events(&self.saved,name).into_iter().filter(|event|self.tells(event.time)).collect()}
    fn definition(&self)->Option<&FloorDef> {self.floor.and_then(|number|self.saved.content.floors.iter().find(|floor|floor.number==number))}
    /// What the tab is called on the tab bar, and the line under it.
    fn label(&self)->(String,String) {
        let day=self.saved.world.time.day();
        let name=match self.floor {Some(floor)=>format!("Floor {floor}"),None if self.since.is_some()=>"Afterwards".into(),None=>"The run".into()};
        (name,match self.state {FloorState::Cleared {..}=>format!("cleared day {day}"),FloorState::Unfinished if self.floor.is_some()=>format!("unfinished · day {day}"),FloorState::Unfinished=>format!("day {day}")})
    }
    fn moment(&self)->Moment {match (self.last,self.floor) {(false,Some(floor))=>Moment::FloorFell(floor),_=>Moment::End}}
    /// The page address of a chapter of this tab. The last tab's names stand bare; an
    /// earlier tab's are under the tab's own.
    fn anchor(&self,chapter:usize)->String {self.anchor_of(&format!("chapter-{chapter}"))}
    /// The page address of a named part of this tab, on the same terms.
    fn anchor_of(&self,part:&str)->String {if self.last {part.to_owned()} else {format!("{}/{part}",self.key)}}
}

/// The run's packs with another moment's world: the run as it stood then.
fn standing(saved:&SavedRun,world:&World)->SavedRun {
    // A match rests only on events up to the one that completed it, so the matches of an earlier moment are those completed by then.
    let matches=saved.recognised.matches.iter().filter(|matched|matched.completed.index()<world.chronicle.len()).cloned().collect();
    let recognised=Recognised::from_matches(&saved.story_program,world,&saved.content,matches);
    SavedRun {decisions:saved.decisions.clone(),root:saved.root.clone(),meta:saved.meta.clone(),content:saved.content.clone(),battle:saved.battle.clone(),text:saved.text.clone(),story:saved.story.clone(),codex:saved.codex.clone(),story_program:saved.story_program.clone(),recognised,world:world.clone(),inputs:Vec::new(),floors:Vec::new()}
}

/// The tabs of a run, in order: one for each floor completed, then the floor the run was
/// on when it stopped if anything was recorded after the last completion.
fn tabs(saved:&SavedRun)->Vec<Tab> {
    let content=&saved.content;let completed=floors::clears(&saved.world,content);
    let mut tabs=Vec::new();let mut since=None;
    for (index,clear) in completed.iter().enumerate() {
        // A run saved inside the minute of a clear has no settled world for it but its last.
        let world=match saved.floors.get(index) {
            Some(stored)=>{assert_eq!((stored.floor,stored.time),(clear.floor,clear.time),"the stored floors are the completed floors in order");&stored.world},
            None=>{assert_eq!(saved.world.time,clear.time,"floor {}'s world at its completion is stored with the run",clear.floor);&saved.world},
        };
        tabs.push(Tab {key:format!("floor-{}",clear.floor),floor:Some(clear.floor),state:FloorState::Cleared {boss:clear.boss},since,last:false,saved:standing(saved,world)});
        since=Some(*clear);
    }
    if since.is_none_or(|last|saved.world.time>last.time) {
        let floor=floors::frontier(content,&completed).map(|floor|floor.number);
        tabs.push(Tab {key:floor.map_or_else(||"run".into(),|floor|format!("floor-{floor}")),floor,state:FloorState::Unfinished,since,last:false,saved:standing(saved,&saved.world)});
    }
    tabs.last_mut().expect("a run has at least the tab of the floor it began on").last=true;
    tabs
}

/// The life stories of one moment of a run, as its page tells them.
fn biographies(saved:&SavedRun,scores:&[i64])->BiographyIndex {
    BiographyIndex::with(&saved.world,&saved.content,scores,&saved.recognised.lines,&a2_analysis::fights::promoted(&saved.world,&saved.content,&saved.text))
}

/// The events a page of this run opens a why on: in every tab, the event behind each line
/// of each life story, each notable work the tab lists, and what each of the dead was set
/// on when they died.
pub fn explained(saved:&SavedRun)->Vec<EventId> {
    let mut events=BTreeSet::new();
    for tab in tabs(saved) {
        let (world,content)=(&tab.saved.world,&tab.saved.content);
        let scores=history::significance_scores(world,content);
        let told=biographies(&tab.saved,&scores);
        let none=a2_analysis::why::Decisions::new(world.players.len(),&[]);
        let notable=a2_analysis::works::notable(world,content);
        events.extend(a2_analysis::works::shown(&notable,|work|tab.tells(world.chronicle[work.event.index()].time),works::PER_FIELD,works::PER_KIND).into_iter().map(|work|work.event).filter(|event|why::explains(&world.chronicle[event.index()])));
        for player in &world.players {
            events.extend(told.lines(player.id).iter().filter_map(|line|why::line_event(world,player.id,line)));
            events.extend(a2_analysis::why::death_story(world,content,&none,player.id).and_then(|story|story.pursuing).map(|(_,taken)|taken));
        }
    }
    events.into_iter().collect()
}

/// Rendering consumes the completed run only; it neither advances nor replays it.
pub fn render(saved:&SavedRun)->String {
    let tabs=tabs(saved);
    let pages:Vec<Page>=tabs.iter().enumerate().map(|(index,tab)|{
        let scores=history::significance_scores(&tab.saved.world,&tab.saved.content);
        let (chapters,ending)=chapters(tab,&scores);
        page(tab,index.checked_sub(1).map(|before|&tabs[before]),tabs.len()>1,&chapters,ending,&scores)
    }).collect();
    document(saved,&pages)
}

/// The chapters of one tab and how its floor ended. Standing facts (who lives, who holds
/// what) are the tab's moment's; what happened is what happened in the stretch it tells.
fn chapters(tab:&Tab,scores:&[i64])->(Vec<Chapter>,&'static str) {
    let saved=&tab.saved;let world=&saved.world;let content=&saved.content;
    let deaths=tab.events("death");
    let floor=tab.definition();
    // With one floor "the floor" says which; with more, each is named by its number.
    let several=content.floors.len()>1;
    let the_floor=|capital:bool|match tab.floor {Some(number) if several=>format!("{} {number}",if capital {"Floor"} else {"floor"}),_=>if capital {"The floor".into()} else {"the floor".into()}};
    // An earlier tab stands at its floor's fall, where the last stands at the ending.
    let fell=match tab.moment() {Moment::End=>None,Moment::FloorFell(number)=>Some(number)};
    let ending=match (tab.state,&world.ended) {(FloorState::Cleared {..},_)|(_,Some(EndReason::FloorCleared{..}))=>"Cleared",(_,Some(EndReason::AllDead))=>"All players died",(_,Some(EndReason::Stalled))=>"Stalled",(_,None)=>"Still in progress"};
    let mut chapters=Vec::new();
    let mut opening=Chapter::new("Overview");
    match tab.since {
        None=>opening.add(format!("{} players began in {}. The shared objective was to defeat the {boss}; the paths toward it passed through hunting grounds, workshops, markets and meetings between players. Some lives stayed close to the opening town; others reached the farthest paths.",world.players.len(),ltok(content.population.start),boss=wtok(Word::FloorBoss,"floor boss")),[]),
        Some(before)=>{
            let alive=world.players.iter().filter(|player|match player.life {a2_sim::state::Life::Alive=>true,a2_sim::state::Life::Dead {at,..}=>at>before.time}).count();
            let objective=match floor.and_then(|floor|floor.boss) {Some(boss)=>format!("The objective that followed was {}, the {} of {}",btok(boss),wtok(Word::FloorBoss,"floor boss"),the_floor(false)),None=>"No floor stood above it to clear".into()};
            opening.add(format!("{alive} of {} players were alive when floor {} fell on day {}. {objective}; the paths from there passed through hunting grounds, workshops, markets and meetings between players.",world.players.len(),before.floor,before.time.day()),[before.event]);
        },
    }
    chapters.push(opening);

    let mut beginnings=Chapter::new("Beginnings");
    let visited:BTreeSet<_>=world.players.iter().flat_map(|p|p.map.places()).collect();
    let highest=world.players.iter().map(|p|p.body.level).max().unwrap_or(0);
    let mut careers=BTreeMap::new();
    for player in &world.players {if let Some(career)=&player.mind.career {*careers.entry((readable(&world.content.careers[career.index()].name),career)).or_insert(0usize)+=1;}}
    let mut roles:Vec<_>=careers.into_iter().collect();roles.sort_by_key(|(role,count)|(std::cmp::Reverse(*count),role.clone()));
    let roles=roles.iter().take(3).map(|((role,id),count)|format!("{count} {}",ctok(**id,&format!("{role}{}",if *count==1 {""}else{"s"})))).collect::<Vec<_>>().join(", ");
    let roles=if roles.is_empty(){"no settled careers"}else{&roles};
    beginnings.add(match fell {
        None=>format!("Across the run, players visited {} different places, and the highest {level} reached was {}. Their careers at the ending included {}.",visited.len(),highest,roles,level=wtok(Word::Level,"level")),
        Some(number)=>format!("By the time floor {number} fell, players had visited {} different places, and the highest {level} reached was {}. Their careers then included {}.",visited.len(),highest,roles,level=wtok(Word::Level,"level")),
    },[]);
    if let Some(first)=deaths.first() {
        beginnings.add(match tab.since {
            None=>format!("The first recorded death was {} on day {}, in {}, {} the opening days.",names(saved,&first.actors),first.time.day(),ltok(first.location),if first.time.day()<=3 {"within"}else{"after"}),
            Some(before)=>format!("The first death after floor {} fell was {} on day {}, in {}.",before.floor,names(saved,&first.actors),first.time.day(),ltok(first.location)),
        },[first.id]);
    }
    chapters.push(beginnings);

    let mut society=Chapter::new("Parties");
    if recognised(tab,scores,a2_story::Chapter::Company,&mut society)==0 {
        let formed=tab.events("party-formed");
        if let Some(first)=formed.first() {society.add(format!("There were {} recorded {party} formations. One early meeting joined {} on day {}. Forming a party and sustaining it are different achievements: in this stretch, no group is recorded returning to the hunt together often enough to be told as one.",formed.len(),names(saved,&first.actors),first.time.day(),party=wtok(Word::Party,"party")),[first.id]);}
    }
    if !society.paragraphs.is_empty(){chapters.push(society);}

    let mut work=Chapter::new("Work and trade");
    let commissions:Vec<_>=world.standing.commitments.iter().filter(|c|tab.tells(c.created)&&matches!(c.proposal,a2_protocol::Proposal::Commission{..})).collect();
    let kept=commissions.iter().filter(|c|c.phase==a2_sim::state::CPhase::Closed&&c.obligations.iter().all(|o|o.status==a2_sim::state::OStatus::Met)).count();
    let upgrades:Vec<_>=world.chronicle.iter().filter(|e|tab.tells(e.time)&&kind(saved,e)=="upgrade"&&e.value>0&&e.actors.len()>=2&&e.actors[0]!=e.actors[1]).collect();
    if !commissions.is_empty(){work.add(format!("Players proposed {} {commissions} for equipment work; {} were completed through the return and payment. An {upgrade} could fail even when the promised work was done. There were {} recorded successful upgrades for another player.",commissions.len(),kept,upgrades.len(),commissions=wtok(Word::Commission,"commissions"),upgrade=wtok(Word::Upgrade,"upgrade")),upgrades.iter().take(3).map(|e|e.id));}
    if recognised(tab,scores,a2_story::Chapter::Work,&mut work)==0 {
        if let Some(upgrade)=upgrades.iter().max_by_key(|e|(scores[e.id.index()],std::cmp::Reverse(e.id))) {
            work.add(format!("One completed piece of work joined {}: on day {}, {} successfully brought the customer's weapon to +{}.",names(saved,&upgrade.actors[..2]),upgrade.time.day(),names(saved,&upgrade.actors[..1]),upgrade.value),[upgrade.id]);
        }
        let sales:Vec<_>=world.chronicle.iter().filter(|e|tab.tells(e.time)&&matches!(kind(saved,e),"fact-sold"|"guide-sold")).collect();
        let customers:BTreeSet<_>=sales.iter().filter_map(|e|e.actors.get(1)).collect();
        if let Some(first)=sales.first(){work.add(format!("The recorded information sales reached {} different buyers. One exchange involved {} on day {}.",customers.len(),names(saved,&first.actors),first.time.day()),[first.id]);}
    }
    if let Some(wealthiest)=world.players.iter().filter(|p|p.is_alive()).min_by_key(|p|(std::cmp::Reverse(p.wallet),p.id)) {
        // The purse is the moment's; the dealings behind it are the whole of the life so far.
        let trades:Vec<_>=world.chronicle.iter().filter(|e|matches!(kind(saved,e),"buy"|"sell"|"fair-trade")&&e.actors.first()==Some(&wealthiest.id)).collect();
        if !trades.is_empty(){
            let career=wealthiest.mind.career.as_ref().map(|c|ctok(*c,&readable(&world.content.careers[c.index()].name))).unwrap_or_else(||"no settled profession".into());
            let partners:BTreeSet<_>=world.standing.commitments.iter().filter(|c|c.created_by==wealthiest.id||c.recipient==wealthiest.id).filter(|c|matches!(c.proposal,a2_protocol::Proposal::Exchange{..})).map(|c|if c.created_by==wealthiest.id {c.recipient}else{c.created_by}).collect();
            let (at,held)=match fell {None=>("at the ending".to_owned(),"final profession was"),Some(number)=>(format!("when floor {number} fell"),"profession then was")};
            work.add(format!("The largest surviving purse belonged to {}, with {} {col} {at}. This player's {held} {}, and the history includes {} purchases, sales and completed trades, alongside exchange proposals involving {} other players.",names(saved,&[wealthiest.id]),wealthiest.wallet,career,trades.len(),partners.len(),col=wtok(Word::Col,"col")),trades.iter().rev().take(2).map(|e|e.id));
        }
    }
    if !work.paragraphs.is_empty(){chapters.push(work);}

    let mut consequences=Chapter::new("Consequences");
    recognised(tab,scores,a2_story::Chapter::Consequences,&mut consequences);
    if consequences.paragraphs.is_empty()&&let Some(last)=deaths.last() {
        consequences.add(match tab.since {
            None=>format!("By day {}, the chronicle had recorded {} deaths. Its last recorded loss was {} in {}.",last.time.day(),deaths.len(),names(saved,&last.actors),ltok(last.location)),
            Some(before)=>format!("Between the fall of floor {} and day {}, the chronicle recorded {} death{}. The last was {} in {}.",before.floor,last.time.day(),deaths.len(),if deaths.len()==1 {""} else {"s"},names(saved,&last.actors),ltok(last.location)),
        },[last.id]);
    }
    if let Some(inherited)=tab.events("loot-after-death").first()&&inherited.actors.len()>=2 {
        consequences.add(format!("Possessions outlasted their owners too. On day {}, {} received an item after {} died.",inherited.time.day(),names(saved,&inherited.actors[..1]),names(saved,&inherited.actors[1..2])),[inherited.id]);
    }
    if !consequences.paragraphs.is_empty(){chapters.push(consequences);}

    let mut frontier=Chapter::new("Exploration");
    let discoveries=tab.events("discovery");
    if let Some(discovery)=discoveries.first() {
        frontier.add(format!("On day {}, {} discovered {}. {} new place{} {} discovered during {}.",discovery.time.day(),names(saved,&discovery.actors),ltok(discovery.location),discoveries.len(),if discoveries.len()==1 {""}else{"s"},if discoveries.len()==1 {"was"}else{"were"},if tab.since.is_some() {"this stretch"} else {"the run"}),[discovery.id]);
    }
    recognised(tab,scores,a2_story::Chapter::Reach,&mut frontier);
    // The deep places are this floor's own: its labyrinth and its boss room.
    let deep:Vec<_>=content.locations.iter().filter(|place|floor.is_none_or(|floor|floor.locations.contains(&place.id))&&matches!(place.kind,a2_content::LocationKind::Labyrinth|a2_content::LocationKind::Boss)).collect();
    if let Some(place)=deep.iter().filter(|place|world.players.iter().any(|p|p.map.been(place.id))).max_by_key(|place|(place.level_max,std::cmp::Reverse(place.id))) {
        let visitors:Vec<_>=world.players.iter().filter(|p|p.map.been(place.id)).collect();
        let casualties=deaths.iter().filter(|e|e.location==place.id).count();
        let arrivals:Vec<_>=world.chronicle.iter().filter(|e|kind(saved,e)=="travel-arrived"&&e.location==place.id).collect();
        let losses=match casualties {0=>String::new(),1=>" One player died there.".into(),count=>format!(" {count} players died there.")};
        frontier.add(format!("{} players reached {}, one of the deepest places visited in this run.{} The routes into this part of the floor brought a smaller cast beyond the opening fields: {} were among its visitors.",visitors.len(),ltok(place.id),losses,names(saved,&visitors.iter().take(3).map(|p|p.id).collect::<Vec<_>>())),arrivals.iter().take(2).map(|e|e.id));
    }
    // An attempt records which boss it was on as its value; this floor's are the ones told here.
    let own_boss=floor.and_then(|floor|floor.boss);
    let on_this_boss=|event:&&ChronicleEvent|own_boss.is_none_or(|boss|event.value==i32::from(boss.0));
    let attempts:Vec<_>=tab.events("boss-attempt").into_iter().filter(on_this_boss).collect();
    if let Some(first)=attempts.first() {
        let challenges=if attempts.len()==1 {"once".into()}else{format!("{} times",attempts.len())};
        let retreats=match tab.events("boss-retreat").into_iter().filter(on_this_boss).count() {0=>String::new(),1=>" The expedition retreated from one attempt.".into(),count=>format!(" The expedition retreated from {count} attempts.")};
        frontier.add(format!("The floor boss was challenged {challenges}. The first recorded attempt came on day {}, with {} among the participants.{retreats}",first.time.day(),names(saved,&first.actors.iter().take(3).copied().collect::<Vec<_>>())),attempts.iter().take(3).map(|e|e.id));
    }else{frontier.add(match tab.since {
        None=>"No boss attempt appears in this run's chronicle. The journeys, commissions and meetings above stopped short of a challenge to the floor's final enemy.".into(),
        Some(_)=>format!("No attempt on the boss of {} appears in the chronicle. The journeys, commissions and meetings above stopped short of a challenge to the floor's final enemy.",the_floor(false)),
    },[]);}
    chapters.push(frontier);

    let mut ending_chapter=Chapter::new("Ending");
    let end_text=match (tab.state,&world.ended) {
        (FloorState::Cleared {boss},_)=>{
            let mut text=format!("On day {}, the players defeated {} and cleared {}.",world.time.day(),btok(boss),the_floor(false));
            let alive=world.players.iter().filter(|player|player.is_alive()).count();
            if !tab.last {write!(text," {alive} of {} players were alive to go on.",world.players.len()).expect("string write");}
            else if several&&floors::frontier(content,&floors::clears(world,content)).is_none() {text.push_str(" No floor of this world was left standing.");}
            text
        },
        // A pack that names no floors still records that its run ended in a clear.
        (FloorState::Unfinished,Some(EndReason::FloorCleared{boss}))=>format!("On day {}, the players defeated {} and cleared the floor.",world.time.day(),btok(*boss)),
        (FloorState::Unfinished,Some(EndReason::AllDead))=>format!("By day {}, every player had died. {} remained uncleared.",world.time.day(),the_floor(true)),
        (FloorState::Unfinished,Some(EndReason::Stalled))=>format!("{} remained uncleared when this run stopped at its {}-day limit.",the_floor(true),saved.meta.day_cap),
        (FloorState::Unfinished,None)=>format!("This saved history stops on day {} while the run is still in progress.",world.time.day()),
    };
    let clear_events:Vec<EventId>=tab.events("boss-cleared").into_iter().filter(on_this_boss).map(|event|event.id).collect();
    ending_chapter.add(end_text,tab.events("run-ended").iter().map(|event|event.id).chain(clear_events));chapters.push(ending_chapter);
    (chapters,ending)
}

/// How many of the players the guide lists before it folds the rest under a count.
const LISTED:usize=30;
/// How far down the standings a row still carries the drawing of its life: the page of a
/// very large world is kept from holding one for everybody.
const DRAWN:usize=200;

/// The rows of one of the guide's lists, each with the floor it belongs to. What belongs to
/// the floor a tab tells, or to no floor, is listed; what belongs to a floor already told is
/// folded under that floor's name, so that the guide of a tenth floor is not nine floors long.
fn by_floor(tab:&Tab,rows:Vec<(Option<u8>,String)>)->String {
    let mut out=String::new();let mut earlier:BTreeMap<u8,(usize,String)>=BTreeMap::new();
    for (floor,row) in rows {
        match floor.zip(tab.floor).filter(|(floor,told)|floor<told) {
            Some((floor,_))=>{let held=earlier.entry(floor).or_default();held.0+=1;held.1.push_str(&row);},
            None=>out.push_str(&row),
        }
    }
    for (floor,(count,rows)) in earlier.into_iter().rev() {
        write!(out,"<li class=\"sidebar-floor\"><details><summary>Floor {floor} <span class=\"sidebar-count\">{count}</span></summary><ul class=\"sidebar-entities\">{rows}</ul></details></li>").expect("string write");
    }
    out
}

/// One tab's part of the world guide: its chapters, the standings at its moment, and the
/// creatures, places and bosses of the floors reached by then.
fn guide(ctx:&Ctx,tab:&Tab,chapters:&[Chapter])->String {
    let saved=ctx.saved;let content=&saved.content;
    // Three short lists and not one long one: the run at a glance, its story, and its records.
    let mut out=String::from("<nav class=\"chapter-nav\" aria-label=\"History chapters\"><h3>At a glance</h3><ul>");
    out.push_str(&panels::nav(ctx,tab,panels::Place::Header));
    out.push_str(&panels::nav(ctx,tab,panels::Place::BeforeChapters));
    out.push_str("</ul><h3>Story</h3><ul>");
    for (index,chapter) in chapters.iter().enumerate() {
        let anchor=tab.anchor(index);
        write!(out,"<li><a href=\"#{anchor}\" data-chapter=\"{anchor}\">{}</a></li>",escape(chapter.title)).expect("string write");
    }
    out.push_str("</ul><h3>Records</h3><ul>");
    out.push_str(&panels::nav(ctx,tab,panels::Place::AfterChapters));
    out.push_str("</ul></nav><details class=\"sidebar-section\" open><summary>Players <span class=\"sidebar-count\">");
    // Beside each name is the life in small: their level over the run, on scales the whole column shares.
    let since=tab.since.map(|fall|fall.time);
    write!(out,"{}</span></summary><p class=\"sidebar-note\">By standing. Each line is their level from day {} to day {}; a red tick is a death.</p>",saved.world.players.len(),since.map_or(0,|since|since.day()),saved.world.time.day()).expect("string write");
    if saved.world.players.len()>LISTED {out.push_str("<input class=\"sidebar-search\" type=\"search\" placeholder=\"Find a player\" aria-label=\"Find a player by name\">");}
    // The list names the first few by standing. Everyone after them is folded under a count,
    // and so, in a later tab, is everyone who died before the stretch it tells began: a
    // world of ten thousand has a guide as long as a world of forty.
    let row=|id:&PlayerId|{
        let player=&saved.world.players[id.index()];let standing=ctx.standings.players[id.index()];
        format!("<li class=\"leaderboard-row\" data-rank=\"{}\"><span class=\"sidebar-rank\">{}</span><div class=\"sidebar-person\">{}<small>{} {} · {} {}</small></div>{}</li>",standing.rank,standing.rank,ctx.mention(Ref::Player(*id)),grouped(standing.xp),ctx.mention_as(Word::Xp,"XP"),ctx.mention_as(Word::Level,"Level"),player.body.level,if standing.rank<=DRAWN {ctx.life_spark(*id)} else {String::new()})
    };
    let gone_before=|id:&PlayerId|since.is_some_and(|since|matches!(saved.world.players[id.index()].life,a2_sim::state::Life::Dead {at,..} if at<=since));
    let (earlier,present):(Vec<&PlayerId>,Vec<&PlayerId>)=ctx.standings.order.iter().partition(|id|gone_before(id));
    out.push_str("<ol class=\"sidebar-players\">");
    for id in present.iter().take(LISTED) {out.push_str(&row(id));}
    out.push_str("</ol>");
    let fold=|label:String,rows:&[&PlayerId]|if rows.is_empty() {String::new()} else {format!("<details class=\"sidebar-more\"><summary>{label}</summary><ol class=\"sidebar-players\">{}</ol></details>",rows.iter().map(|id|row(id)).collect::<String>())};
    // Whoever is named only under a fold is not thereby one of the people the page features.
    ctx.folded.set(true);
    out.push_str(&fold(format!("{} more, by standing",grouped(present.len().saturating_sub(LISTED) as u64)),present.get(LISTED..).unwrap_or_default()));
    out.push_str(&fold(format!("{} who died on earlier floors",grouped(earlier.len() as u64)),&earlier));
    ctx.folded.set(false);

    let monsters:Vec<_>=content.monsters.iter().filter(|monster|ctx.reached_monster(monster.id)).collect();
    out.push_str("</details><details class=\"sidebar-section\" open><summary>Bestiary <span class=\"sidebar-count\">");
    write!(out,"{}</span></summary><ul class=\"sidebar-entities\">",monsters.len()).expect("string write");
    let rows:Vec<(Option<u8>,String)>=monsters.iter().map(|monster|(content.floors.iter().find(|floor|floor.monsters.contains(&monster.id)).map(|floor|floor.number),format!("<li class=\"bestiary-entry\">{}<small>Level {}</small></li>",ctx.mention(Ref::Monster(monster.id)),monster.level))).collect();
    out.push_str(&by_floor(tab,rows));
    let places:Vec<_>=content.locations.iter().filter(|place|ctx.reached_location(place.id)).collect();
    out.push_str("</ul></details><details class=\"sidebar-section\"><summary>Places <span class=\"sidebar-count\">");
    write!(out,"{}</span></summary><ul class=\"sidebar-entities\">",places.len()).expect("string write");
    let rows:Vec<(Option<u8>,String)>=places.iter().map(|place|(floors::of_location(content,place.id).map(|floor|floor.number),format!("<li class=\"place-entry\">{}</li>",ctx.mention(Ref::Location(place.id))))).collect();
    out.push_str(&by_floor(tab,rows));
    let bosses:Vec<_>=content.bosses.iter().filter(|boss|ctx.reached_boss(boss.id)).collect();
    out.push_str("</ul></details><details class=\"sidebar-section\"><summary>Floor bosses <span class=\"sidebar-count\">");
    write!(out,"{}</span></summary><ul class=\"sidebar-entities\">",bosses.len()).expect("string write");
    // With more than one floor a boss is listed with its floor and whether it had fallen by this tab's moment.
    let fallen=floors::clears(&saved.world,content);
    for boss in bosses {
        let note=match floors::of_boss(content,boss.id) {
            Some(floor) if content.floors.len()>1=>format!("<small>Floor {} · {}</small>",floor.number,fallen.iter().find(|clear|clear.boss==boss.id).map_or_else(||"standing".to_owned(),|clear|format!("fell day {}",clear.time.day()))),
            _=>String::new(),
        };
        write!(out,"<li class=\"boss-entry\">{}{note}</li>",ctx.mention(Ref::Boss(boss.id))).expect("string write");
    }
    out.push_str("</ul></details>");
    out
}

/// One tab, rendered: its name on the tab bar, its part of the guide, its story, and the
/// entries its mentions open.
struct Page {key:String,label:(String,String),last:bool,guide:String,story:String,entries:BTreeMap<String,Template>}

/// `shared` says the page has other tabs.
/// What changed between the moment of the tab before and this one's, as a row of figures:
/// the tab's own answer to "what happened on this floor" before any panel is read.
fn changes(tab:&Tab,before:&Tab)->String {
    let (world,then)=(&tab.saved.world,&before.saved.world);
    let Some(since)=tab.since else {return String::new();};
    let died=world.players.iter().filter(|player|matches!(player.life,a2_sim::state::Life::Dead {at,..} if at>since.time)).count();
    let levels:u32=world.players.iter().zip(&then.players).map(|(now,then)|u32::from(now.body.level.saturating_sub(then.body.level))).sum();
    let top=|world:&World|world.players.iter().map(|player|player.body.level).max().unwrap_or(0);
    let purses=|world:&World|world.players.iter().filter(|player|player.is_alive()).map(|player|i64::from(player.wallet)).sum::<i64>();
    let places=tab.events("discovery").len();
    let bands=world.groups.iter().filter(|group|group.founded>since.time).count();
    let purse=purses(world)-purses(then);
    let mut out=format!("<section class=\"since\"><p class=\"label\">Since floor {} fell · days {}–{}</p><dl class=\"vitals\">",since.floor,since.time.day(),world.time.day());
    let mut say=|label:&str,value:String,lean:&str|write!(out,"<div class=\"vital\"><dt class=\"label\">{label}</dt><dd{lean}>{value}</dd></div>").expect("string write");
    say("Died",died.to_string(),if died>0 {" data-valence=\"bad\""} else {""});
    say("Levels gained",format!("+{levels}"),"");
    say("Highest level",format!("{} → {}",top(then),top(world)),"");
    say("Places found",places.to_string(),"");
    say("Bands founded",bands.to_string(),"");
    say("Col held by the living",format!("{}{}",if purse<0 {"−"} else {"+"},grouped(purse.unsigned_abs())),if purse<0 {" data-valence=\"bad\""} else {""});
    out.push_str("</dl></section>");out
}

/// `before` is the tab told before this one, where there is one.
fn page(tab:&Tab,before:Option<&Tab>,shared:bool,chapters:&[Chapter],ending:&str,scores:&[i64])->Page {
    let saved=&tab.saved;let world=&saved.world;
    // One moment's snapshot gives every repeated mention the same link and the
    // same sheet; each is rendered once and the sheets live in the library.
    let ctx=Ctx::new(saved,Standings::new(saved),biographies(saved,scores))
        .standing(tab.moment(),tab.floor,shared).telling_since(tab.since.map(|fall|fall.time))
        .after(before.zip(tab.since).map(|(before,fall)|{
            let then=&before.saved;
            let mut famous:Vec<_>=then.world.players.iter().map(|person|(then.world.fame(person.id),person.id)).filter(|(fame,_)|*fame>0).collect();
            famous.sort_by_key(|(fame,id)|(std::cmp::Reverse(*fame),*id));
            sheets::Before {floor:fall.floor,fields:board::all_fields(then,&Standings::new(then)),economy:a2_analysis::economy::economy(&then.world,&then.content),famous:famous.into_iter().map(|(_,id)|id).collect()}
        }));
    let guide=guide(&ctx,tab,chapters);
    let survivors=world.players.iter().filter(|player|player.is_alive()).count();
    // With one floor the day says it all; with more, the dek says which floor this is the history of.
    let dek=match (saved.content.floors.len()>1,tab.floor,tab.state) {
        (true,Some(floor),FloorState::Cleared {..})=>format!("A history of {} players as it stood when floor {floor} fell, on day {}.",world.players.len(),world.time.day()),
        (true,Some(floor),FloorState::Unfinished)=>format!("A history of {} players through day {}, with floor {floor} still standing.",world.players.len(),world.time.day()),
        _=>format!("A history of {} players, through day {}.",world.players.len(),world.time.day()),
    };
    let mut story=format!("<header class=\"masthead column\"><h1>The lives between the first and last day</h1><p class=\"dek\">{dek}</p><dl class=\"vitals\">");
    let cleared=floors::clears(world,&saved.content).len();
    let top=world.players.iter().map(|player|player.body.level).max().unwrap_or(0);
    let mut vitals=vec![("Outcome",escape(ending)),("Survivors",format!("{survivors} of {}",world.players.len())),("Day",world.time.day().to_string()),("Highest level",top.to_string())];
    if saved.content.floors.len()>1 {vitals.push(("Floors cleared",format!("{cleared} of {}",saved.content.floors.len())));}
    for (label,value) in vitals {
        write!(story,"<div class=\"vital\"><dt class=\"label\">{label}</dt><dd>{value}</dd></div>").expect("string write");
    }
    story.push_str("</dl>");
    if let Some(before)=before {story.push_str(&changes(tab,before));}
    story.push_str(&panels::render(&ctx,tab,panels::Place::Header));
    story.push_str("</header><main class=\"column\">");
    story.push_str(&panels::render(&ctx,tab,panels::Place::BeforeChapters));
    for (index,chapter) in chapters.iter().enumerate() {
        write!(story,"<section id=\"{}\"><p class=\"label\">Chapter {}</p><h2>{}</h2>",tab.anchor(index),index+1,escape(chapter.title)).expect("string write");
        let mut shown=BTreeSet::new();
        for paragraph in &chapter.paragraphs {
            write!(story,"<p>{}{}{}</p>",rich(&ctx,&paragraph.text),ctx.fights(&paragraph.evidence,&mut shown),ctx.work_chips(&paragraph.evidence)+&ctx.expedition_chips(&paragraph.evidence)).expect("string write");
        }
        story.push_str("</section>");
    }
    story.push_str(&panels::render(&ctx,tab,panels::Place::AfterChapters));
    story.push_str("</main>");
    Page {key:tab.key.clone(),label:tab.label(),last:tab.last,guide,story,entries:ctx.entries()}
}

/// A one-tab page of the run as it ended, telling the chapters given.
#[cfg(test)]
fn html(saved:&SavedRun,chapters:&[Chapter],ending:&str,scores:&[i64])->String {
    let tab=tabs(saved).pop().expect("a run has at least one tab");
    document(saved,&[page(&tab,None,false,chapters,ending,scores)])
}

/// The page: one guide and one reading column, each holding a panel for every tab, then
/// the library every tab's mentions open into. The script expands shared fragments before
/// the reader can open a tab or an entry.
fn document(saved:&SavedRun,pages:&[Page])->String {
    // The seed is the one fact about the run's making a reader may want, and it rides in the title.
    let mut out=format!("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><meta name=\"color-scheme\" content=\"light dark\"><title>A world history · seed {}</title><style>",saved.meta.seed);
    out.push_str(STYLE);
    out.push_str("</style>");
    // The guide and story share one inert root so a dialog makes both unreachable.
    out.push_str("</head><body><noscript><style>#page { display: none; }</style><p>This report needs JavaScript to expand its shared content.</p></noscript><div id=\"page\"><aside class=\"world-sidebar\"><header class=\"sidebar-head\"><p class=\"label\">World guide</p><h2>Everything in this history</h2></header>");
    // With more than one tab the floors are a menu that shows the one in view: a row of ten would not fit the guide.
    if let Some(last)=pages.iter().find(|page|page.last).filter(|_|pages.len()>1) {
        write!(out,"<details class=\"floor-pick\"><summary><span class=\"floor-now\"><span>{}</span><small>{}</small></span></summary>",escape(&last.label.0),escape(&last.label.1)).expect("string write");
    }
    out.push_str("<nav class=\"floor-tabs\" aria-label=\"Floors\">");
    for page in pages {
        write!(out,"<a href=\"#{}\" data-floor=\"{}\"{}><span>{}</span><small>{}</small></a>",page.key,page.key,if page.last {" aria-current=\"true\""} else {""},escape(&page.label.0),escape(&page.label.1)).expect("string write");
    }
    out.push_str("</nav>");
    if pages.len()>1 {out.push_str("</details>");}
    let panel=|page:&Page,body:&str|format!("<div class=\"floor-panel\" data-floor-panel=\"{}\"{}>{body}</div>",page.key,if page.last {""} else {" hidden"});
    for page in pages {out.push_str(&panel(page,&page.guide));}
    out.push_str("</aside><div class=\"reading\">");
    for page in pages {out.push_str(&panel(page,&page.story));}
    out.push_str("</div></div>");
    // Sheets open as stacked dialogs in `modals`; tooltips preview whatever is hovered or
    // focused, in `tips`. Both are filled by the script from the library that follows.
    out.push_str("<div id=\"modals\"></div><div id=\"tips\"></div>");
    out.push_str("<button class=\"search-launch\" type=\"button\" aria-haspopup=\"dialog\" aria-controls=\"report-search\" title=\"Search history (/)\">Search history <kbd>/</kbd></button><div id=\"search-layer\" class=\"modal-layer\" hidden><section id=\"report-search\" class=\"modal search-dialog\" role=\"dialog\" aria-modal=\"true\" aria-labelledby=\"search-title\" tabindex=\"-1\"><header class=\"modal-head\"><div class=\"modal-title\"><p class=\"label\" id=\"search-floor\"></p><h2 id=\"search-title\">Search this history</h2></div><button class=\"icon-button modal-close\" type=\"button\" aria-label=\"Close search\">×</button></header><div class=\"search-body\"><label for=\"search-query\">Players, places, items and their stories</label><input id=\"search-query\" type=\"search\" placeholder=\"Search names or words…\" autocomplete=\"off\" autofocus><p id=\"search-status\" class=\"note\" role=\"status\"></p><ol id=\"search-results\" class=\"search-results\"></ol></div></section></div>");
    out.push_str(&library(pages));
    out.push_str("<script type=\"module\">");out.push_str(MINISEARCH);out.push_str(SEARCH);out.push_str(DEFERRED_REF);out.push_str(APP);out.push_str("</script></body></html>");
    fragments::compact(&out)
}

/// Every tab's entries as inert templates. A key whose entry is the same in every tab is
/// stored once and serves them all; where tabs differ, each distinct entry is stored once
/// and names the tabs it serves.
fn library(pages:&[Page])->String {
    let keys:BTreeSet<&String>=pages.iter().flat_map(|page|page.entries.keys()).collect();
    let mut out=String::new();
    for key in keys {
        let mut distinct:Vec<(&Template,Vec<&str>)>=Vec::new();
        for page in pages {
            let Some(entry)=page.entries.get(key) else{continue;};
            match distinct.iter_mut().find(|(known,_)|*known==entry) {Some((_,serves))=>serves.push(&page.key),None=>distinct.push((entry,vec![&page.key]))}
        }
        for (entry,serves) in distinct {
            out.push_str(&entry.html(if serves.len()==pages.len() {None} else {Some(serves.join(" "))}.as_deref()));
        }
    }
    out
}
const STYLE:&str=include_str!("report/style.css");
const MINISEARCH:&str=include_str!("report/minisearch.js");
const SEARCH:&str=include_str!("report/search.js");
const DEFERRED_REF:&str=include_str!("report/deferred-ref.js");
const APP:&str=include_str!("report/app.js");
mod fragments;


#[cfg(test)]
mod tests;
