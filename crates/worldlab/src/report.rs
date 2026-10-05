//! A read-only world history with inspectable entities and no external assets.
use std::collections::{BTreeMap,BTreeSet};
use std::fmt::Write;
use a2_analysis::{biography::BiographyIndex,history,stories::{self,Detection}};
use a2_base::ids::{BossId,EventId,LocationId,PlayerId};
use a2_sim::state::{ChronicleEvent,EndReason};
use crate::storage::SavedRun;
mod codex;
mod fight;
mod sheets;
use codex::{Term,Word};
use sheets::{Ctx,Ref};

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
fn representative<'a>(detections:&'a [Detection],pattern:&str,scores:&[i64])->Option<&'a Detection> {
    detections.iter().filter(|d|d.pattern==pattern&&!d.evidence.is_empty()).min_by_key(|d| {
        let score=d.evidence.iter().take(8).map(|id|scores[id.index()]).sum::<i64>();
        (std::cmp::Reverse(score),d.evidence.last().copied(),d.actors.clone())
    })
}
// A rotating memory slot is useful for inspection but cannot anchor a historical
// causal claim. These arcs require the later event to retain an explicit link.
fn explicit_link(saved:&SavedRun,detection:&Detection)->bool {
    let Some(last)=detection.evidence.last().and_then(|id|saved.world.chronicle.get(id.index())) else{return false;};
    detection.evidence.iter().filter(|id|**id!=last.id).any(|id|last.reasons.iter().any(|reason|matches!(reason.reference,a2_protocol::ReasonRef::Event(cause) if cause==*id)))
}

/// Rendering consumes the completed run only; it neither advances nor replays it.
pub fn render(saved:&SavedRun)->String {
    let world=&saved.world;let content=&saved.content;
    let scores=history::significance_scores(world,content);let detections=stories::detect(world,content);
    let deaths=events(saved,"death");let survivors=world.players.iter().filter(|player|player.is_alive()).count();
    let ending=match world.ended {Some(EndReason::FloorCleared{..})=>"Cleared",Some(EndReason::AllDead)=>"All players died",Some(EndReason::Stalled)=>"Stalled",None=>"Still in progress"};
    let mut chapters=Vec::new();
    let mut opening=Chapter::new("One floor, many lives");
    opening.add(format!("{} players began in {}. {} were {beta}, arriving with knowledge from an earlier version of the world. This history follows that single population from its first evening to day {}. By the final record, {} remained alive and {} had died. The shared objective was to defeat the {boss}; the paths toward it passed through hunting grounds, workshops, markets and meetings between players. Some lives stayed close to the opening town; others reached the farthest paths. Their histories crossed through shared encounters, equipment work and the news they passed to one another.",world.players.len(),ltok(content.population.start),world.players.iter().filter(|p|p.is_beta).count(),world.time.day(),survivors,world.players.len()-survivors,beta=wtok(Word::BetaTester,"beta testers"),boss=wtok(Word::FloorBoss,"floor boss")),[]);
    chapters.push(opening);

    let mut beginnings=Chapter::new("The first departures");
    let visited:BTreeSet<_>=world.players.iter().flat_map(|p|&p.visited).copied().collect();
    let highest=world.players.iter().map(|p|p.body.level).max().unwrap_or(0);
    let mut careers=BTreeMap::new();
    for player in &world.players {if let Some(career)=&player.mind.career {*careers.entry((readable(&world.content.careers[career.id.index()].name),career.id)).or_insert(0usize)+=1;}}
    let mut roles:Vec<_>=careers.into_iter().collect();roles.sort_by_key(|(role,count)|(std::cmp::Reverse(*count),role.clone()));
    let roles=roles.iter().take(3).map(|((role,id),count)|format!("{count} {}",ctok(*id,&format!("{role}{}",if *count==1 {""}else{"s"})))).collect::<Vec<_>>().join(", ");
    beginnings.add(format!("Across the run, players visited {} different places, and the highest {level} reached was {}. Their careers at the ending included {}. The opening town remained part of those journeys as players returned between encounters, and experience accumulated at different speeds. Careers could change during a life; the names attached to the final roles are only the last part of that longer history.",visited.len(),highest,if roles.is_empty(){"no settled careers"}else{&roles},level=wtok(Word::Level,"level")),[]);
    if let Some(first)=deaths.first() {
        beginnings.add(format!("The first recorded death was {} on day {}, in {}. That loss occurred {}. There was no return for that player. The other lives continued from the same evening, and the possessions left behind could pass into someone else's hands.",names(saved,&first.actors),first.time.day(),ltok(first.location),if first.time.day()<=3 {"within the opening days"}else{"after the opening days"}),[first.id]);
    }
    chapters.push(beginnings);

    let mut society=Chapter::new("Company on the road");
    if let Some(group)=representative(&detections,"recurring-party",&scores) {
        let first=&world.chronicle[group.evidence[0].index()];let last=&world.chronicle[group.evidence.last().expect("evidence exists").index()];
        society.add(format!("A recurring hunting group brought together {}. They shared {} joint hunts, beginning on day {} and continuing through day {}. These companions kept returning together. Their names recur across the hunting record, linking separate expeditions through the people who took part.",names(saved,&group.actors),if group.evidence.len()==5 {"five".into()}else{group.evidence.len().to_string()},first.time.day(),last.time.day()),group.evidence.iter().take(8).copied());
    }else {
        let formed=events(saved,"party-formed");
        if let Some(first)=formed.first() {society.add(format!("There were {} recorded {party} formations. One early meeting joined {} on day {}. Forming a party and sustaining it are different achievements: in this run, the recorded hunts do not establish a returning three-person core with five shared hunts. The meetings still belong to the history, but they do not justify calling any one of these groups a lasting institution.",formed.len(),names(saved,&first.actors),first.time.day(),party=wtok(Word::Party,"party")),[first.id]);}
    }
    if let Some(stayers)=representative(&detections,"low-risk-town-stayers",&scores) {
        society.add(format!("A quieter cohort of {} players stayed within town and the lowest-level field after the third day. Their average boldness was below the population's, a difference supported by both their routes and their recorded traits. {} belonged to this cohort. Their lives stayed close to the opening area while other players travelled farther. The quieter routes form a parallel part of this history, extending across careers and parties.",stayers.actors.len(),names(saved,&stayers.actors.iter().take(3).copied().collect::<Vec<_>>())),stayers.evidence.iter().copied());
    }
    if let Some(group)=representative(&detections,"recurring-party",&scores) {
        let outcomes=group.actors.iter().map(|id| {
            let p=&world.players[id.index()];
            match p.life {a2_sim::state::Life::Alive=>format!("{} was alive at {} {} in {}",names(saved,&[*id]),wtok(Word::Level,"level"),p.body.level,ltok(p.body.location)),a2_sim::state::Life::Dead{at,..}=>format!("{} had died on day {}",names(saved,&[*id]),at.day())}
        }).collect::<Vec<_>>().join("; ");
        society.add(format!("By the ending, {}. Their later circumstances spread beyond the shared hunts: each name also appears in its own travels, equipment and choices. The recurring group is one thread through those separate lives, held together by the expeditions they actually shared.",outcomes),group.actors.iter().filter_map(|id|match world.players[id.index()].life {a2_sim::state::Life::Dead{event,..}=>Some(event),_=>None}));
    }
    if !society.paragraphs.is_empty(){chapters.push(society);}

    let mut work=Chapter::new("Work that passed between people");
    let commissions:Vec<_>=world.commitments.iter().filter(|c|matches!(c.proposal,a2_protocol::Proposal::Commission{..})).collect();
    let kept=commissions.iter().filter(|c|c.phase==a2_sim::state::CPhase::Closed&&c.obligations.iter().all(|o|o.status==a2_sim::state::OStatus::Met)).count();
    let upgrades:Vec<_>=world.chronicle.iter().filter(|e|matches!(kind(saved,e),"upgrade"|"upgrade-success")&&e.value>0&&e.actors.len()>=2&&e.actors[0]!=e.actors[1]).collect();
    if !commissions.is_empty(){work.add(format!("Players proposed {} {commissions} for equipment work; {} were completed through the return and payment. An {upgrade} could fail even when the promised work was done. The job continued through the return of the equipment and the agreed payment. There were {} recorded successful upgrades for another player. The customer handed over equipment and materials; the worker attempted the upgrade, returned the item and received payment when those duties were met.",commissions.len(),kept,upgrades.len(),commissions=wtok(Word::Commission,"commissions"),upgrade=wtok(Word::Upgrade,"upgrade")),upgrades.iter().take(3).map(|e|e.id));}
    if let Some(smith)=representative(&detections,"specialist-smith",&scores) {
        work.add(format!("{} stood out as a specialist smith, successfully upgrading equipment for {} different customers. The selected jobs run from day {} to day {}, across separate exchanges. Work on other players' equipment gave this worker a place in lives beyond their own hunting companions.",names(saved,&smith.actors),smith.evidence.iter().filter_map(|id|world.chronicle[id.index()].actors.get(1)).collect::<BTreeSet<_>>().len(),world.chronicle[smith.evidence[0].index()].time.day(),world.chronicle[smith.evidence.last().expect("evidence exists").index()].time.day()),smith.evidence.iter().take(8).copied());
    }else if let Some(upgrade)=upgrades.iter().max_by_key(|e|(scores[e.id.index()],std::cmp::Reverse(e.id))) {
        work.add(format!("One completed piece of work joined {}: on day {}, {} successfully brought the customer's weapon to +{}. The work connected the customer and the smith through the same weapon, adding this exchange to both of their histories.",names(saved,&upgrade.actors[..2]),upgrade.time.day(),names(saved,&upgrade.actors[..1]),upgrade.value),[upgrade.id]);
    }
    if let Some(broker)=representative(&detections,"information-broker",&scores) {
        let customers:BTreeSet<_>=broker.evidence.iter().filter_map(|id|world.chronicle[id.index()].actors.get(1)).collect();
        work.add(format!("Information also became something people paid one another to obtain. {} sold facts or guides to {} different customers. Facts and guides carried the seller's knowledge into those customers' hands. The buyers belonged to separate exchanges, forming a network around this one source of information.",names(saved,&broker.actors),customers.len()),broker.evidence.iter().take(8).copied());
    }else {
        let sales:Vec<_>=world.chronicle.iter().filter(|e|matches!(kind(saved,e),"fact-sold"|"guide-sold")).collect();
        let customers:BTreeSet<_>=sales.iter().filter_map(|e|e.actors.get(1)).collect();
        if let Some(first)=sales.first(){work.add(format!("The recorded information sales reached {} different buyers. One exchange involved {} on day {}. Knowledge changed hands in these exchanges alongside the equipment work.",customers.len(),names(saved,&first.actors),first.time.day()),[first.id]);}
    }
    if let Some(wealthiest)=world.players.iter().filter(|p|p.is_alive()).min_by_key(|p|(std::cmp::Reverse(p.wallet),p.id)) {
        let trades:Vec<_>=world.chronicle.iter().filter(|e|matches!(kind(saved,e),"buy"|"sell"|"fair-trade")&&e.actors.first()==Some(&wealthiest.id)).collect();
        if !trades.is_empty(){
            let career=wealthiest.mind.career.as_ref().map(|c|ctok(c.id,&readable(&world.content.careers[c.id.index()].name))).unwrap_or_else(||"no settled profession".into());
            let partners:BTreeSet<_>=world.commitments.iter().filter(|c|c.created_by==wealthiest.id||c.recipient==wealthiest.id).filter(|c|matches!(c.proposal,a2_protocol::Proposal::Exchange{..})).map(|c|if c.created_by==wealthiest.id {c.recipient}else{c.created_by}).collect();
            work.add(format!("The largest surviving purse belonged to {}, with {} {col} at the ending. This player's final profession was {}, and the history includes {} purchases, sales and completed trades, alongside exchange proposals involving {} other players. The closing balance sits at the end of that activity; it is a snapshot of what remained after the run's spending and receipts. Money, like equipment, moved through the same world as the hunts and the meetings.",names(saved,&[wealthiest.id]),wealthiest.wallet,career,trades.len(),partners.len(),col=wtok(Word::Col,"col")),trades.iter().rev().take(2).map(|e|e.id));
        }
    }
    if !work.paragraphs.is_empty(){chapters.push(work);}

    let mut consequences=Chapter::new("What carried into the next decision");
    for pattern in ["broken-commitment-refusal","death-caused-career-change"] {
        let eligible:Vec<_>=detections.iter().filter(|d|explicit_link(saved,d)).cloned().collect();
        let Some(d)=representative(&eligible,pattern,&scores) else{continue;};
        let first=&world.chronicle[d.evidence[0].index()];let last=&world.chronicle[d.evidence.last().expect("evidence exists").index()];
        if pattern=="broken-commitment-refusal" {
            consequences.add(format!("On day {}, {} refused a proposal from {}. The later refusal explicitly points to an earlier broken promise on day {} between the same two players. The earlier failure remained part of the later decision. Their shared history included a failed commitment, and this later invitation met a refusal.",last.time.day(),names(saved,&last.actors[..1]),names(saved,&last.actors[1..2]),first.time.day()),d.evidence.iter().copied());
        }else {
            let career=usize::try_from(last.value).ok().and_then(|id|content.careers.get(id)).map(|c|readable(&c.name)).unwrap_or_else(||"a different role".into());
            consequences.add(format!("Another explicit connection runs from the death of {} on day {} to {} choosing the {} career on day {}. The later choice cites that death. An encounter had ended for one player; the loss appeared among the reasons for someone else's change of direction.",names(saved,&first.actors),first.time.day(),names(saved,&last.actors),career,last.time.day()),d.evidence.iter().copied());
        }
    }
    if let Some(d)=representative(&detections,"stale-beta-belief-death",&scores) {
        let death=&world.chronicle[d.evidence.last().expect("evidence exists").index()];
        consequences.add(format!("The death of {} on day {} also has a tracked information history. A wrong belief referenced in the death's evidence traces back to stale beta knowledge, including any recorded tellers along the way. The old knowledge remained part of a fatal encounter even though it no longer matched the live world.",names(saved,&death.actors),death.time.day()),d.evidence.iter().copied());
    }
    if consequences.paragraphs.is_empty()&&let Some(last)=deaths.last() {
        consequences.add(format!("By day {}, the chronicle had recorded {} deaths. Its last recorded loss was {} in {}. The loss closes that player's part in the history. Other lives continued beyond it, without a recorded decision linking their next choices to this particular death.",last.time.day(),deaths.len(),names(saved,&last.actors),ltok(last.location)),[last.id]);
    }
    if let Some(inherited)=events(saved,"loot-after-death").first()&&inherited.actors.len()>=2 {
        consequences.add(format!("Possessions outlasted their owners too. On day {}, {} received an item after {} died. An item from the ended life passed into a survivor's hands.",inherited.time.day(),names(saved,&inherited.actors[..1]),names(saved,&inherited.actors[1..2])),[inherited.id]);
    }
    if !consequences.paragraphs.is_empty(){chapters.push(consequences);}

    let mut frontier=Chapter::new("The reach of the expedition");
    let discoveries=events(saved,"discovery");
    if let Some(discovery)=discoveries.first() {
        frontier.add(format!("On day {}, {} discovered {}. {} new place{} {} discovered during the run. The discovery extended the explored edge of the world. News of a route could then travel separately from the explorer, through conversations and guides.",discovery.time.day(),names(saved,&discovery.actors),ltok(discovery.location),discoveries.len(),if discoveries.len()==1 {""}else{"s"},if discoveries.len()==1 {"was"}else{"were"}),[discovery.id]);
    }
    if let Some(d)=representative(&detections,"hidden-location-three-hops",&scores) {
        frontier.add(format!("Knowledge of a hidden location reached {} after at least three recorded handoffs. This is the point where one discovery becomes a longer social trail: the receiver need not have accompanied the original explorer. The tracked receipts preserve that distance between seeing a place and hearing about it from someone else.",names(saved,&d.actors)),d.evidence.iter().copied());
    }
    let deep:Vec<_>=content.locations.iter().filter(|place|matches!(place.kind,a2_content::LocationKind::Labyrinth|a2_content::LocationKind::Boss)).collect();
    if let Some(place)=deep.iter().filter(|place|world.players.iter().any(|p|p.visited.contains(&place.id))).max_by_key(|place|(place.level_max,std::cmp::Reverse(place.id))) {
        let visitors:Vec<_>=world.players.iter().filter(|p|p.visited.contains(&place.id)).collect();
        let casualties=deaths.iter().filter(|e|e.location==place.id).count();
        let arrivals:Vec<_>=world.chronicle.iter().filter(|e|kind(saved,e)=="travel-arrived"&&e.location==place.id).collect();
        let losses=match casualties {0=>String::new(),1=>" One player died there.".into(),count=>format!(" {count} players died there.")};
        frontier.add(format!("{} players reached {}, one of the deepest places visited in this run.{} The routes into this part of the floor brought a smaller cast beyond the opening fields: {} were among its visitors. These journeys carried the expedition into the deeper reaches of the map, while other players continued their lives nearer town.",visitors.len(),ltok(place.id),losses,names(saved,&visitors.iter().take(3).map(|p|p.id).collect::<Vec<_>>())),arrivals.iter().take(2).map(|e|e.id));
    }
    let attempts=events(saved,"boss-attempt");
    if let Some(first)=attempts.first() {
        let challenges=if attempts.len()==1 {"once".into()}else{format!("{} times",attempts.len())};
        let retreats=match events(saved,"boss-retreat").len() {0=>String::new(),1=>" The expedition retreated from one attempt.".into(),count=>format!(" The expedition retreated from {count} attempts.")};
        frontier.add(format!("The floor boss was challenged {challenges}. The first recorded attempt came on day {}, with {} among the participants.{retreats}",first.time.day(),names(saved,&first.actors.iter().take(3).copied().collect::<Vec<_>>())),attempts.iter().take(3).map(|e|e.id));
    }else{frontier.add("No boss attempt appears in this run's chronicle. The journeys, commissions and meetings above stopped short of a challenge to the floor's final enemy.".into(),[]);}
    chapters.push(frontier);

    let mut ending_chapter=Chapter::new("Where the record ends");
    let end_text=match world.ended {
        Some(EndReason::FloorCleared{boss})=>format!("On day {}, the players defeated {} and cleared the floor. {} remained alive when the run ended. This closes their first-floor history; the survivors reached the shared objective after the journeys and losses along the way.",world.time.day(),btok(boss),survivors),
        Some(EndReason::AllDead)=>format!("By day {}, every player had died. The floor remained uncleared. The history ends with those losses rather than a surviving expedition or a victory added afterward.",world.time.day()),
        Some(EndReason::Stalled)=>format!("The floor remained uncleared when this run stopped at its {}-day limit. {} players were still alive. The survivors' future beyond that limit is open. This history closes with the work they completed, the people they returned to and the losses that could not be undone.",saved.meta.day_cap,survivors),
        None=>format!("This saved history stops on day {} while the run is still in progress. {} players remain alive. It records neither a floor clear nor the death of the whole population; the story beyond this saved boundary remains unwritten.",world.time.day(),survivors),
    };
    ending_chapter.add(end_text,events(saved,"run-ended").iter().chain(events(saved,"boss-cleared").iter()).map(|e|e.id));chapters.push(ending_chapter);
    html(saved,&chapters,ending,&scores,&detections)
}

fn html(saved:&SavedRun,chapters:&[Chapter],ending:&str,scores:&[i64],detections:&[Detection])->String {
    let words=chapters.iter().flat_map(|c|&c.paragraphs).map(|p|p.text.split_whitespace().count()).sum::<usize>();
    let world=&saved.world;
    // A completed snapshot gives every repeated mention the same link and the
    // same sheet; each is rendered once and the sheets live in the library.
    let ctx=Ctx::new(saved,Standings::new(saved),BiographyIndex::with_fights(&saved.world,&saved.content,scores,detections,&a2_analysis::fights::promoted(&saved.world,&saved.content,&saved.text)));
    let survivors=world.players.iter().filter(|player|player.is_alive()).count();
    let mut out=String::from("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><meta name=\"color-scheme\" content=\"light dark\"><title>A world history</title><style>");
    out.push_str(STYLE);
    write!(out,"</style></head><body><div id=\"page\"><header class=\"masthead column\"><p class=\"label\">A single world · A recorded history</p><h1>The lives between the first and last day</h1><p class=\"dek\">A history of {} players, through day {}.</p><dl class=\"vitals\">",world.players.len(),world.time.day()).expect("string write");
    for (label,value) in [("Outcome",escape(ending)),("Days",world.time.day().to_string()),("Survivors",format!("{survivors} of {}",world.players.len())),("Deaths",(world.players.len()-survivors).to_string())] {
        write!(out,"<div class=\"vital\"><dt class=\"label\">{label}</dt><dd>{value}</dd></div>").expect("string write");
    }
    out.push_str("</dl></header><nav class=\"toc\" aria-label=\"Chapters\"><div class=\"column\"><a href=\"#standings\">Standings</a>");
    for (index,chapter) in chapters.iter().enumerate() {write!(out,"<a href=\"#chapter-{index}\">{}</a>",escape(chapter.title)).expect("string write");}
    out.push_str("</div></nav><main class=\"column\"><section id=\"standings\"><p class=\"label\">Standings</p><h2>The ten strongest</h2><p class=\"note\">Total ");
    out.push_str(&ctx.mention_as(Word::Xp,"experience"));
    out.push_str(" at the final snapshot, including fallen players. Ties follow player ID. A name's dot shades with its experience relative to the strongest player. Every underlined word opens what it means.</p><ol class=\"board\">");
    let top=ctx.standings.players[ctx.standings.order[0].index()].xp.max(1);
    for id in ctx.standings.order.iter().take(10) {
        let player=&world.players[id.index()];let standing=ctx.standings.players[id.index()];
        write!(out,"<li{}><span class=\"place\">{}</span><span class=\"name\">{}<span class=\"detail\">{} {} · {}</span></span><span class=\"xp\">{} {}</span><span class=\"bar\" style=\"--share:{};--tier:var(--tier-{})\"><i></i></span></li>",
            sheets::rank_attrs(standing.rank),standing.rank,ctx.mention(Ref::Player(*id)),ctx.mention_as(Word::Level,"Level"),player.body.level,if player.is_alive() {"Alive"} else {"Fallen"},grouped(standing.xp),ctx.mention(Word::Xp),standing.xp*100/top,standing.strength).expect("string write");
    }
    out.push_str("</ol></section>");
    for (index,chapter) in chapters.iter().enumerate() {
        write!(out,"<section id=\"chapter-{index}\"><p class=\"label\">Chapter {}</p><h2>{}</h2>",index+1,escape(chapter.title)).expect("string write");
        let mut shown=BTreeSet::new();
        for paragraph in &chapter.paragraphs {
            write!(out,"<p>{}{}</p>",rich(&ctx,&paragraph.text),ctx.fights(&paragraph.evidence,&mut shown)).expect("string write");
        }
        out.push_str("</section>");
    }
    write!(out,"</main><footer class=\"colophon column\">Seed {} · {words} words · Written from one saved run; it needs no network.</footer></div>",saved.meta.seed).expect("string write");
    // Sheets open as stacked dialogs in `modals`; one shared tooltip previews whatever is
    // hovered or focused. Both are filled by the script from the library that follows.
    out.push_str("<div id=\"modals\"></div><div id=\"tip\" role=\"tooltip\" hidden></div>");
    out.push_str(&ctx.library());
    out.push_str("<script type=\"module\">");out.push_str(APP);out.push_str("</script></body></html>");out
}
const STYLE:&str=include_str!("report/style.css");
const APP:&str=include_str!("report/app.js");


#[cfg(test)]
mod tests;
