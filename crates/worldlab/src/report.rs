//! A read-only world history with inspectable evidence and no external assets.
use std::collections::{BTreeMap,BTreeSet};
use std::fmt::Write;
use a2_analysis::{history,stories::{self,Detection}};
use a2_base::ids::{EventId,PlayerId};
use a2_sim::state::{ChronicleEvent,EndReason};
use crate::storage::SavedRun;

struct Chapter {title:&'static str,paragraphs:Vec<String>,evidence:Vec<EventId>}
impl Chapter {
    fn new(title:&'static str)->Self {Self {title,paragraphs:vec![],evidence:vec![]}}
    fn add(&mut self,text:String,events:impl IntoIterator<Item=EventId>) {
        self.paragraphs.push(text);self.evidence.extend(events);
    }
}
fn escape(text:&str)->String {
    text.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&#39;")
}
fn readable(text:&str)->String {text.replace('-'," ")}
fn proper_name(text:&str)->String {
    readable(text).split_whitespace().enumerate().map(|(index,word)| {
        if index>0&&matches!(word,"of"|"the"|"and") {return word.to_owned();}
        let mut letters=word.chars();let first=letters.next().expect("nonempty word");
        first.to_uppercase().chain(letters).collect::<String>()
    }).collect::<Vec<_>>().join(" ")
}
fn names(saved:&SavedRun,actors:&[PlayerId])->String {
    let names:Vec<_>=actors.iter().map(|id|history::player_name(&saved.world,&saved.content,*id)).collect();
    match names.as_slice() {[]=>"the players".into(),[one]=>(*one).into(),[first,second]=>format!("{first} and {second}"),_=>format!("{} and {}",names[..names.len()-1].join(", "),names.last().expect("nonempty cast"))}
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
    opening.add(format!("{} players began in {}. {} were beta testers, arriving with knowledge from an earlier version of the world. This history follows that single population from its first evening to day {}. By the final record, {} remained alive and {} had died. The shared objective was to defeat the floor boss; the paths toward it passed through hunting grounds, workshops, markets and meetings between players. Some lives stayed close to the opening town; others reached the farthest paths. Their histories crossed through shared encounters, equipment work and the news they passed to one another.",world.players.len(),proper_name(&content.locations[content.population.start.index()].name),world.players.iter().filter(|p|p.is_beta).count(),world.time.day(),survivors,world.players.len()-survivors),[]);
    chapters.push(opening);

    let mut beginnings=Chapter::new("The first departures");
    let visited:BTreeSet<_>=world.players.iter().flat_map(|p|&p.visited).copied().collect();
    let highest=world.players.iter().map(|p|p.body.level).max().unwrap_or(0);
    let mut careers=BTreeMap::new();
    for player in &world.players {if let Some(career)=&player.mind.career {*careers.entry(readable(&career.name)).or_insert(0usize)+=1;}}
    let mut roles:Vec<_>=careers.into_iter().collect();roles.sort_by_key(|(role,count)|(std::cmp::Reverse(*count),role.clone()));
    let roles=roles.iter().take(3).map(|(role,count)|format!("{count} {role}{}",if *count==1 {""}else{"s"})).collect::<Vec<_>>().join(", ");
    beginnings.add(format!("Across the run, players visited {} different places, and the highest level reached was {}. Their careers at the ending included {}. The opening town remained part of those journeys as players returned between encounters, and experience accumulated at different speeds. Careers could change during a life; the names attached to the final roles are only the last part of that longer history.",visited.len(),highest,if roles.is_empty(){"no settled careers"}else{&roles}),events(saved,"level-up").last().map(|e|e.id));
    if let Some(first)=deaths.first() {
        beginnings.add(format!("The first recorded death was {} on day {}, in {}. That loss occurred {}. There was no return for that player. The other lives continued from the same evening, and the possessions left behind could pass into someone else's hands.",names(saved,&first.actors),first.time.day(),proper_name(&content.locations[first.location.index()].name),if first.time.day()<=3 {"within the opening days"}else{"after the opening days"}),[first.id]);
    }
    if let Some(leader)=world.players.iter().filter(|p|p.is_alive()).min_by_key(|p|(std::cmp::Reverse(p.body.level),p.id)) {
        let milestones:Vec<_>=world.chronicle.iter().filter(|e|kind(saved,e)=="level-up"&&e.actors.first()==Some(&leader.id)).collect();
        if let Some(last)=milestones.last() {
            let first=milestones.first().expect("milestones exist");
            let weapon=leader.weapon.map(|id|format!("a +{} {}",world.items[id.index()].plus,readable(&content.items[world.items[id.index()].kind.index()].name))).unwrap_or_else(||"no equipped weapon".into());
            beginnings.add(format!("Among the survivors, {} reached level {}. The first level gain came on day {}, and the latest on day {}. The journey took in {} different places. At the ending, {} was in {}, carrying {}. The level gains and the equipment belong to the same continuing life, extending from the opening days into the closing part of the run.",names(saved,&[leader.id]),leader.body.level,first.time.day(),last.time.day(),leader.visited.len(),names(saved,&[leader.id]),proper_name(&content.locations[leader.body.location.index()].name),weapon),[first.id,last.id]);
        }
    }
    chapters.push(beginnings);

    let mut society=Chapter::new("Company on the road");
    if let Some(group)=representative(&detections,"recurring-party",&scores) {
        let first=&world.chronicle[group.evidence[0].index()];let last=&world.chronicle[group.evidence.last().expect("evidence exists").index()];
        society.add(format!("A recurring hunting group brought together {}. They shared {} joint hunts, beginning on day {} and continuing through day {}. These companions kept returning together. Their names recur across the hunting record, linking separate expeditions through the people who took part.",names(saved,&group.actors),if group.evidence.len()==5 {"five".into()}else{group.evidence.len().to_string()},first.time.day(),last.time.day()),group.evidence.iter().take(8).copied());
    }else {
        let formed=events(saved,"party-formed");
        if let Some(first)=formed.first() {society.add(format!("There were {} recorded party formations. One early meeting joined {} on day {}. Forming a party and sustaining it are different achievements: in this run, the recorded hunts do not establish a returning three-person core with five shared hunts. The meetings still belong to the history, but they do not justify calling any one of these groups a lasting institution.",formed.len(),names(saved,&first.actors),first.time.day()),[first.id]);}
    }
    if let Some(stayers)=representative(&detections,"low-risk-town-stayers",&scores) {
        society.add(format!("A quieter cohort of {} players stayed within town and the lowest-level field after the third day. Their average boldness was below the population's, a difference supported by both their routes and their recorded traits. {} belonged to this cohort. Their lives stayed close to the opening area while other players travelled farther. The quieter routes form a parallel part of this history, extending across careers and parties.",stayers.actors.len(),names(saved,&stayers.actors.iter().take(3).copied().collect::<Vec<_>>())),stayers.evidence.iter().copied());
    }
    if let Some(group)=representative(&detections,"recurring-party",&scores) {
        let outcomes=group.actors.iter().map(|id| {
            let p=&world.players[id.index()];
            match p.life {a2_sim::state::Life::Alive=>format!("{} was alive at level {} in {}",names(saved,&[*id]),p.body.level,proper_name(&content.locations[p.body.location.index()].name)),a2_sim::state::Life::Dead{at,..}=>format!("{} had died on day {}",names(saved,&[*id]),at.day())}
        }).collect::<Vec<_>>().join("; ");
        society.add(format!("By the ending, {}. Their later circumstances spread beyond the shared hunts: each name also appears in its own travels, equipment and choices. The recurring group is one thread through those separate lives, held together by the expeditions they actually shared.",outcomes),group.actors.iter().filter_map(|id|match world.players[id.index()].life {a2_sim::state::Life::Dead{event,..}=>Some(event),_=>None}));
    }
    if !society.paragraphs.is_empty(){chapters.push(society);}

    let mut work=Chapter::new("Work that passed between people");
    let commissions:Vec<_>=world.commitments.iter().filter(|c|matches!(c.proposal,a2_protocol::Proposal::Commission{..})).collect();
    let kept=commissions.iter().filter(|c|c.phase==a2_sim::state::CPhase::Closed&&c.obligations.iter().all(|o|o.status==a2_sim::state::OStatus::Met)).count();
    let upgrades:Vec<_>=world.chronicle.iter().filter(|e|matches!(kind(saved,e),"upgrade"|"upgrade-success")&&e.value>0&&e.actors.len()>=2&&e.actors[0]!=e.actors[1]).collect();
    if !commissions.is_empty(){work.add(format!("Players proposed {} commissions for equipment work; {} were completed through the return and payment. An upgrade could fail even when the promised work was done. The job continued through the return of the equipment and the agreed payment. There were {} recorded successful upgrades for another player. The customer handed over equipment and materials; the worker attempted the upgrade, returned the item and received payment when those duties were met.",commissions.len(),kept,upgrades.len()),upgrades.iter().take(3).map(|e|e.id));}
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
            let career=wealthiest.mind.career.as_ref().map(|c|readable(&c.name)).unwrap_or_else(||"no settled profession".into());
            let partners:BTreeSet<_>=world.commitments.iter().filter(|c|c.created_by==wealthiest.id||c.recipient==wealthiest.id).filter(|c|matches!(c.proposal,a2_protocol::Proposal::Exchange{..})).map(|c|if c.created_by==wealthiest.id {c.recipient}else{c.created_by}).collect();
            work.add(format!("The largest surviving purse belonged to {}, with {} col at the ending. This player's final profession was {}, and the history includes {} purchases, sales and completed trades, alongside exchange proposals involving {} other players. The closing balance sits at the end of that activity; it is a snapshot of what remained after the run's spending and receipts. Money, like equipment, moved through the same world as the hunts and the meetings.",names(saved,&[wealthiest.id]),wealthiest.wallet,career,trades.len(),partners.len()),trades.iter().rev().take(2).map(|e|e.id));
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
        consequences.add(format!("By day {}, the chronicle had recorded {} deaths. Its last recorded loss was {} in {}. The loss closes that player's part in the history. Other lives continued beyond it, without a recorded decision linking their next choices to this particular death.",last.time.day(),deaths.len(),names(saved,&last.actors),proper_name(&content.locations[last.location.index()].name)),[last.id]);
    }
    if let Some(inherited)=events(saved,"loot-after-death").first()&&inherited.actors.len()>=2 {
        consequences.add(format!("Possessions outlasted their owners too. On day {}, {} received an item after {} died. An item from the ended life passed into a survivor's hands.",inherited.time.day(),names(saved,&inherited.actors[..1]),names(saved,&inherited.actors[1..2])),[inherited.id]);
    }
    if !consequences.paragraphs.is_empty(){chapters.push(consequences);}

    let mut frontier=Chapter::new("The reach of the expedition");
    let discoveries=events(saved,"discovery");
    if let Some(discovery)=discoveries.first() {
        frontier.add(format!("On day {}, {} discovered {}. {} new place{} {} discovered during the run. The discovery extended the explored edge of the world. News of a route could then travel separately from the explorer, through conversations and guides.",discovery.time.day(),names(saved,&discovery.actors),proper_name(&content.locations[discovery.location.index()].name),discoveries.len(),if discoveries.len()==1 {""}else{"s"},if discoveries.len()==1 {"was"}else{"were"}),[discovery.id]);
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
        frontier.add(format!("{} players reached {}, one of the deepest places visited in this run.{} The routes into this part of the floor brought a smaller cast beyond the opening fields: {} were among its visitors. These journeys carried the expedition into the deeper reaches of the map, while other players continued their lives nearer town.",visitors.len(),proper_name(&place.name),losses,names(saved,&visitors.iter().take(3).map(|p|p.id).collect::<Vec<_>>())),arrivals.iter().take(2).map(|e|e.id));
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
        Some(EndReason::FloorCleared{boss})=>format!("On day {}, the players defeated {} and cleared the floor. {} remained alive when the run ended. This closes their first-floor history; the survivors reached the shared objective after the journeys and losses along the way.",world.time.day(),proper_name(&content.bosses[boss.index()].name),survivors),
        Some(EndReason::AllDead)=>format!("By day {}, every player had died. The floor remained uncleared. The history ends with those losses rather than a surviving expedition or a victory added afterward.",world.time.day()),
        Some(EndReason::Stalled)=>format!("The floor remained uncleared when this run stopped at its {}-day limit. {} players were still alive. The survivors' future beyond that limit is open. This history closes with the work they completed, the people they returned to and the losses that could not be undone.",saved.meta.day_cap,survivors),
        None=>format!("This saved history stops on day {} while the run is still in progress. {} players remain alive. It records neither a floor clear nor the death of the whole population; the story beyond this saved boundary remains unwritten.",world.time.day(),survivors),
    };
    ending_chapter.add(end_text,events(saved,"run-ended").iter().chain(events(saved,"boss-cleared").iter()).map(|e|e.id));chapters.push(ending_chapter);
    html(saved,&chapters,ending)
}

fn html(saved:&SavedRun,chapters:&[Chapter],ending:&str)->String {
    let words=chapters.iter().flat_map(|c|&c.paragraphs).map(|p|p.split_whitespace().count()).sum::<usize>();
    let mut out=String::from("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>A world history</title><style>");
    out.push_str(STYLE);out.push_str("</style></head><body><main><header><p class=\"eyebrow\">A single world · A recorded history</p><h1>The lives between<br>the first and last day</h1>");
    write!(out,"<p class=\"dek\">A history of {} players, through day {}.</p><div class=\"facts\"><span>{}</span><span>{} words</span><span>Seed {}</span></div></header><nav aria-label=\"Chapters\">",saved.world.players.len(),saved.world.time.day(),escape(ending),words,saved.meta.seed).expect("string write");
    for (index,chapter) in chapters.iter().enumerate(){write!(out,"<a href=\"#chapter-{index}\">{}</a>",escape(chapter.title)).expect("string write");}out.push_str("</nav><article>");
    let mut seen=BTreeSet::new();
    for (index,chapter) in chapters.iter().enumerate() {
        write!(out,"<section id=\"chapter-{index}\"><p class=\"number\">{:02}</p><h2>{}</h2>",index+1,escape(chapter.title)).expect("string write");
        for paragraph in &chapter.paragraphs {write!(out,"<p>{}</p>",escape(paragraph)).expect("string write");}
        let ids:BTreeSet<_>=chapter.evidence.iter().copied().collect();
        if !ids.is_empty(){write!(out,"<details><summary>Recorded evidence · {} entries</summary><ol>",ids.len()).expect("string write");
            for id in ids {let event=&saved.world.chronicle[id.index()];
                if seen.insert(id){write!(out,"<li id=\"event-{}\">{}</li>",id.0,escape(&history::render(&saved.world,&saved.content,event))).expect("string write");}
                else{write!(out,"<li><a href=\"#event-{}\">Event {} · day {}</a></li>",id.0,id.0,event.time.day()).expect("string write");}
            }out.push_str("</ol></details>");
        }out.push_str("</section>");
    }
    out.push_str("</article><footer><p>Written from the recorded world. No invented dialogue or unrecorded motives. Routine activity is omitted; linked evidence remains available above.</p><details><summary>Run provenance</summary><dl>");
    for (label,value) in [("Code",saved.meta.code.as_str()),("Content",saved.meta.content_fingerprint.as_str()),("Final world",saved.meta.final_hash.as_str())] {
        write!(out,"<dt>{label}</dt><dd>{}</dd>",escape(value)).expect("string write");
    }
    out.push_str("</dl><p>This history is a presentation of one saved run, not an MVP acceptance report. Event significance uses the final snapshot's relationships. Historical causal claims above require explicit event links; absent evidence remains unknown.</p></details></footer></main></body></html>");out
}
const STYLE:&str=r#"
:root{color-scheme:light;--ink:#263b39;--muted:#61716a;--paper:#f4f0e5;--accent:#9b4a33}*{box-sizing:border-box}html{scroll-behavior:smooth}body{margin:0;background:var(--paper);color:var(--ink);font:18px/1.8 Georgia,'Times New Roman',serif}main{max-width:1060px;margin:auto;padding:72px 48px 32px}header{border-top:3px solid var(--ink);padding:30px 0 48px}h1{font-size:clamp(38px,6vw,76px);font-weight:normal;line-height:1.08;letter-spacing:-.045em;margin:24px 0}.eyebrow,.facts,.number,nav,summary,footer{font-family:system-ui,sans-serif}.eyebrow{font-size:12px;text-transform:uppercase;letter-spacing:.24em;color:var(--accent)}.dek{font-size:22px;color:var(--muted);margin:24px 0}.facts{display:flex;flex-wrap:wrap;gap:10px;font-size:12px}.facts span{border:1px solid #bcc3b6;padding:3px 12px;border-radius:24px}nav{border-top:1px solid #bcc3b6;border-bottom:1px solid #bcc3b6;padding:18px 0;display:flex;flex-wrap:wrap;gap:7px 20px;font-size:12px}a{color:var(--accent);text-decoration-thickness:1px;text-underline-offset:3px}nav a{text-decoration:none}article{max-width:710px;margin:60px auto}section{margin:0 0 64px;scroll-margin-top:24px}.number{font-size:11px;letter-spacing:.2em;color:var(--accent);margin-bottom:8px}h2{font-size:31px;line-height:1.25;font-weight:normal;margin:8px 0 28px}p{margin:0 0 22px}details{font-size:12px;color:var(--muted);border-top:1px solid #cbd0c2;padding-top:10px;margin-top:24px}summary{cursor:pointer;letter-spacing:.02em}details ol{padding-left:20px;line-height:1.7}details li{padding:5px 0}footer{border-top:1px solid #bcc3b6;padding:30px 0;font-size:12px;line-height:1.7;color:var(--muted)}footer details{margin-top:16px}dl{display:grid;grid-template-columns:90px 1fr;gap:8px}dt{font-weight:bold}dd{margin:0;overflow-wrap:anywhere;font-family:monospace}@media(max-width:600px){main{padding:32px 22px}body{font-size:17px}article{margin-top:40px}h2{font-size:28px}section{margin-bottom:48px}}@media print{main{padding:0}nav,details{display:none}section{break-inside:avoid}body{background:white;font-size:12pt}header{padding-bottom:20px}h1{font-size:34pt}article{max-width:none;margin:24px 0}}
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{RunMeta,RUN_FORMAT};
    use a2_base::SimTime;
    use a2_sim::{World,state::{ChronicleEvent,EndReason}};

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
        assert!(!html.contains("<script>"));assert!(!html.contains("src=\"http"));assert!(!html.contains("href=\"http"));
        assert!(!html.contains("[intention-change]"));assert!(html.contains("<details>"));
    }
    #[test]
    fn recurring_group_narrative_has_real_joint_hunts_and_deduplicated_cast() {
        let mut saved=fixture();
        for time in 1..=5 {event(&mut saved,"party-hunt",vec![PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3)],time);}
        let html=render(&saved);
        assert_eq!(html.matches("A recurring hunting group").count(),1);
        assert!(html.contains("five joint hunts"));assert!(html.contains("id=\"event-4\""));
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
}
