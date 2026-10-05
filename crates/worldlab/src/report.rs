//! A read-only world history with inspectable evidence and no external assets.
use std::collections::{BTreeMap,BTreeSet};
use std::fmt::Write;
use a2_analysis::{history,stories::{self,Detection}};
use a2_base::ids::{BossId,EventId,ItemKindId,LocationId,PlayerId};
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
fn names(_saved:&SavedRun,actors:&[PlayerId])->String {
    let pills:Vec<_>=actors.iter().map(|id|ptok(*id)).collect();
    match pills.as_slice() {[]=>"the players".into(),[one]=>one.clone(),[first,second]=>format!("{first} and {second}"),_=>format!("{} and {}",pills[..pills.len()-1].join(", "),pills.last().expect("nonempty cast"))}
}
// Inline entity tokens (`\0P3\0`) become hoverable pills in `rich` below.
// Text segments are escaped there; tokens never pass through `escape`.
fn ptok(id:PlayerId)->String {format!("\0P{}\0",id.0)}
fn ltok(id:LocationId)->String {format!("\0L{}\0",id.0)}
fn itok(id:ItemKindId)->String {format!("\0I{}\0",id.0)}
fn btok(id:BossId)->String {format!("\0B{}\0",id.0)}
fn pill(saved:&SavedRun,token:&str,scores:&[i64])->String {
    let (kind,raw)=token.split_at(token.find(|c:char|!c.is_ascii_alphabetic()).unwrap_or(token.len()));
    match kind {
        "P"=>raw.parse().map(PlayerId).map(|id|player_pill(saved,id,scores)).unwrap_or_else(|_|escape(token)),
        "L"=>raw.parse().map(LocationId).map(|id|location_pill(saved,id)).unwrap_or_else(|_|escape(token)),
        "I"=>raw.parse().map(ItemKindId).map(|id|item_pill(saved,id)).unwrap_or_else(|_|escape(token)),
        "B"=>raw.parse().map(BossId).map(|id|boss_pill(saved,id)).unwrap_or_else(|_|escape(token)),
        _=>escape(token),
    }
}
fn rich(saved:&SavedRun,text:&str,scores:&[i64],pills:&mut BTreeMap<String,String>)->String {
    let mut out=String::new();let mut token=false;
    for part in text.split('\0') {
        if token {out.push_str(pills.entry(part.to_owned()).or_insert_with(||pill(saved,part,scores)));} else {out.push_str(&escape(part));}
        token=!token;
    }
    out
}
fn gear_name(saved:&SavedRun,item:a2_base::ids::ItemId)->String {
    let instance=&saved.world.items[item.index()];
    let kind=&saved.content.items[instance.kind.index()].name;
    if instance.plus>0 {format!("{} +{}",proper_name(kind),instance.plus)} else {proper_name(kind)}
}
fn player_pill(saved:&SavedRun,id:PlayerId,scores:&[i64])->String {
    let Some(player)=saved.world.players.get(id.index()) else{return escape("a player");};
    let name=history::player_name(&saved.world,&saved.content,id);
    let career=player.mind.career.as_ref().map(|c|readable(&c.name)).unwrap_or_else(||"no settled profession".into());
    let beta=if player.is_beta {" · beta tester"} else {""};
    let known=player.relations.iter().filter(|edge|edge.familiarity.get()>0).count();
    let (sub,line,place)=match player.life {
        a2_sim::state::Life::Alive=>(
            format!("Alive · level {} · {}{}",player.body.level,career,beta),
            format!("At {}",proper_name(&saved.content.locations[player.body.location.index()].name)),
            format!("Wallet {} col · knows {} players",player.wallet,known),
        ),
        a2_sim::state::Life::Dead{at,..}=>(
            format!("Died day {} · {}",at.day(),career),
            format!("Level {} · held {} col",player.body.level,player.wallet),
            format!("Knew {} players",known),
        ),
    };
    let weapon=player.weapon.map(|item|gear_name(saved,item)).unwrap_or_else(||"none".into());
    let armor=player.armor.map(|item|gear_name(saved,item)).unwrap_or_else(||"none".into());
    let spare:Vec<_>=player.unique_items.iter().filter(|item|Some(**item)!=player.weapon&&Some(**item)!=player.armor).map(|item|gear_name(saved,*item)).collect();
    let mut pack:Vec<_>=player.inventory.iter().map(|(kind,qty)|format!("{} ×{}",proper_name(&saved.content.items[kind.index()].name),qty)).collect();
    pack.sort();
    let mut card=format!("<span class=\"pill p-player\" tabindex=\"0\">{}<span class=\"card\"><span class=\"t\">{}</span><span class=\"s\">{}</span><span class=\"r\">{}</span><span class=\"r\">{}</span><span class=\"h\">Equipment</span><span class=\"r\">Weapon: {}</span><span class=\"r\">Armor: {}</span>",
        escape(name),escape(name),escape(&sub),escape(&line),escape(&place),escape(&weapon),escape(&armor));
    if !spare.is_empty() {write!(card,"<span class=\"r\">Also carries: {}</span>",escape(&spare.join(", "))).expect("string write");}
    let pack_text=if pack.is_empty() {"empty".to_string()} else {pack.join(", ")};
    write!(card,"<span class=\"r\">Pack: {}</span>",escape(&pack_text)).expect("string write");
    // The full biography answers the MVP thesis directly: do persistent
    // intentions, beliefs, commitments and knowledge transfer produce a life
    // that reads as distinct and causally coherent, or Brownian motion?
    let life=history::biography_with_scores(&saved.world,&saved.content,id,true,scores);
    if life.is_empty() {
        card.push_str("<span class=\"h\">Life story</span><span class=\"r\">No recorded history yet.</span>");
    } else {
        card.push_str("<span class=\"h\">Life story</span><span class=\"bio\">");
        for line in &life {write!(card,"<span class=\"b\">{}</span>",escape(line)).expect("string write");}
        card.push_str("</span>");
    }
    card.push_str("</span></span>");card
}
fn location_pill(saved:&SavedRun,id:LocationId)->String {
    let Some(place)=saved.content.locations.get(id.index()) else{return escape("a place");};
    let kind=match place.kind {
        a2_content::LocationKind::Town=>"Town",a2_content::LocationKind::Village=>"Village",
        a2_content::LocationKind::Field=>"Field",a2_content::LocationKind::Labyrinth=>"Labyrinth",a2_content::LocationKind::Boss=>"Boss arena",
    };
    let safety=if place.safe {"safe haven"} else {"dangerous ground"};
    let band=if place.level_max>0 {format!("Levels {}–{}",place.level_min,place.level_max)} else {"No level band".into()};
    let visitors=saved.world.players.iter().filter(|p|p.visited.contains(&id)).count();
    format!("<span class=\"pill p-location\" tabindex=\"0\">{}<span class=\"card\"><span class=\"t\">{}</span><span class=\"s\">{} · {}</span><span class=\"r\">{}</span><span class=\"r\">Visited by {} of {} players</span></span></span>",
        escape(&proper_name(&place.name)),escape(&proper_name(&place.name)),kind,safety,escape(&band),visitors,saved.world.players.len())
}
fn item_pill(saved:&SavedRun,id:ItemKindId)->String {
    let Some(item)=saved.content.items.get(id.index()) else{return escape("an item");};
    let kind=match item.kind {
        a2_content::ItemKind::Weapon=>"Weapon",a2_content::ItemKind::Armor=>"Armor",a2_content::ItemKind::Material=>"Material",
        a2_content::ItemKind::Consumable=>"Consumable",a2_content::ItemKind::Page=>"Blank page",a2_content::ItemKind::Guide=>"Guide",
    };
    let detail=match item.kind {
        a2_content::ItemKind::Weapon=>format!("Attack {} · +{} per plus · up to +{}",item.attack,item.per_plus,item.max_plus),
        a2_content::ItemKind::Armor=>format!("Defense {}",item.defense),
        a2_content::ItemKind::Consumable=>format!("Restores {} HP",saved.content.tuning.potion_heal),
        _=>"".into(),
    };
    let price=if item.buy_price>0 {format!("Buys at {} · sells at {} col",item.buy_price,item.sell_price)} else {"Not sold by vendors".into()};
    format!("<span class=\"pill p-item\" tabindex=\"0\">{}<span class=\"card\"><span class=\"t\">{}</span><span class=\"s\">{}</span>{}<span class=\"r\">{}</span></span></span>",
        escape(&proper_name(&item.name)),escape(&proper_name(&item.name)),kind,
        if detail.is_empty() {String::new()} else {format!("<span class=\"r\">{}</span>",escape(&detail))},escape(&price))
}
fn boss_pill(saved:&SavedRun,id:BossId)->String {
    let Some(boss)=saved.content.bosses.get(id.index()) else{return escape("the boss");};
    let arena=proper_name(&saved.content.locations[boss.location.index()].name);
    format!("<span class=\"pill p-boss\" tabindex=\"0\">{}<span class=\"card\"><span class=\"t\">{}</span><span class=\"s\">Floor boss</span><span class=\"r\">Lairs at {}</span><span class=\"r\">{} phases · advised power {}</span></span></span>",
        escape(&proper_name(&boss.name)),escape(&proper_name(&boss.name)),escape(&arena),boss.phases.len(),boss.recommended_power)
}
/// Evidence lines mirror `history::render` but keep entity mentions as pill
/// tokens so the list matches the narrative above it.
fn event_html(saved:&SavedRun,event:&ChronicleEvent)->String {
    let definition=&saved.content.chronicle_kinds[event.kind.index()];
    let actors:Vec<String>=event.actors.iter().map(|id|ptok(*id)).collect();
    let system="system".to_string();
    let mut text=definition.template.clone();
    let location=ltok(event.location);
    for (token,value) in [("{actor}",actors.first().unwrap_or(&system)),("{other}",actors.get(1).unwrap_or(&system)),("{location}",&location),("{loc}",&location)] {
        text=text.replace(token,value);
    }
    for index in 0..3 {
        text=text.replace(&format!("{{p{index}}}"),actors.get(index).unwrap_or(&system));
    }
    text=text.replace("{reasons}",&event.reasons.iter().map(history::reason_text).collect::<Vec<_>>().join(", "));
    text=text.replace("{value}",&event.value.to_string());
    if text.contains("{goal}") {
        let goal=saved.content.goals.get(usize::try_from(event.value).expect("goal chronicle value is nonnegative")).expect("goal chronicle references an authored goal");
        text=text.replace("{goal}",&goal.name);
    }
    format!("d{} #{:<6} {} [{}]",event.time.day(),event.id.0,text,definition.name)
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
    opening.add(format!("{} players began in {}. {} were beta testers, arriving with knowledge from an earlier version of the world. This history follows that single population from its first evening to day {}. By the final record, {} remained alive and {} had died. The shared objective was to defeat the floor boss; the paths toward it passed through hunting grounds, workshops, markets and meetings between players. Some lives stayed close to the opening town; others reached the farthest paths. Their histories crossed through shared encounters, equipment work and the news they passed to one another.",world.players.len(),ltok(content.population.start),world.players.iter().filter(|p|p.is_beta).count(),world.time.day(),survivors,world.players.len()-survivors),[]);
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
        beginnings.add(format!("The first recorded death was {} on day {}, in {}. That loss occurred {}. There was no return for that player. The other lives continued from the same evening, and the possessions left behind could pass into someone else's hands.",names(saved,&first.actors),first.time.day(),ltok(first.location),if first.time.day()<=3 {"within the opening days"}else{"after the opening days"}),[first.id]);
    }
    if let Some(leader)=world.players.iter().filter(|p|p.is_alive()).min_by_key(|p|(std::cmp::Reverse(p.body.level),p.id)) {
        let milestones:Vec<_>=world.chronicle.iter().filter(|e|kind(saved,e)=="level-up"&&e.actors.first()==Some(&leader.id)).collect();
        if let Some(last)=milestones.last() {
            let first=milestones.first().expect("milestones exist");
            let weapon=leader.weapon.map(|id|format!("a +{} {}",world.items[id.index()].plus,itok(world.items[id.index()].kind))).unwrap_or_else(||"no equipped weapon".into());
            beginnings.add(format!("Among the survivors, {} reached level {}. The first level gain came on day {}, and the latest on day {}. The journey took in {} different places. At the ending, {} was in {}, carrying {}. The level gains and the equipment belong to the same continuing life, extending from the opening days into the closing part of the run.",names(saved,&[leader.id]),leader.body.level,first.time.day(),last.time.day(),leader.visited.len(),names(saved,&[leader.id]),ltok(leader.body.location),weapon),[first.id,last.id]);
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
            match p.life {a2_sim::state::Life::Alive=>format!("{} was alive at level {} in {}",names(saved,&[*id]),p.body.level,ltok(p.body.location)),a2_sim::state::Life::Dead{at,..}=>format!("{} had died on day {}",names(saved,&[*id]),at.day())}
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
    html(saved,&chapters,ending,&scores)
}

fn html(saved:&SavedRun,chapters:&[Chapter],ending:&str,scores:&[i64])->String {
    let words=chapters.iter().flat_map(|c|&c.paragraphs).map(|p|p.split_whitespace().count()).sum::<usize>();
    let mut out=String::from("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>A world history</title><style>");
    out.push_str(STYLE);out.push_str(PILLS);out.push_str("</style></head><body><main><header><p class=\"eyebrow\">A single world · A recorded history</p><h1>The lives between<br>the first and last day</h1>");
    write!(out,"<p class=\"dek\">A history of {} players, through day {}.</p><div class=\"facts\"><span>{}</span><span>{} words</span><span>Seed {}</span></div></header><nav aria-label=\"Chapters\">",saved.world.players.len(),saved.world.time.day(),escape(ending),words,saved.meta.seed).expect("string write");
    for (index,chapter) in chapters.iter().enumerate(){write!(out,"<a href=\"#chapter-{index}\">{}</a>",escape(chapter.title)).expect("string write");}out.push_str("</nav><article>");
    // A completed snapshot gives every repeated mention the same card. Build
    // each card once, including its biography, and reuse the escaped markup.
    let mut pills=BTreeMap::new();
    let mut seen=BTreeSet::new();
    for (index,chapter) in chapters.iter().enumerate() {
        write!(out,"<section id=\"chapter-{index}\"><p class=\"number\">{:02}</p><h2>{}</h2>",index+1,escape(chapter.title)).expect("string write");
        for paragraph in &chapter.paragraphs {write!(out,"<p>{}</p>",rich(saved,paragraph,scores,&mut pills)).expect("string write");}
        let ids:BTreeSet<_>=chapter.evidence.iter().copied().collect();
        if !ids.is_empty(){write!(out,"<details><summary>Recorded evidence · {} entries</summary><ol>",ids.len()).expect("string write");
            for id in ids {let event=&saved.world.chronicle[id.index()];
                if seen.insert(id){write!(out,"<li id=\"event-{}\">{}</li>",id.0,rich(saved,&event_html(saved,event),scores,&mut pills)).expect("string write");}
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

const PILLS:&str=r#"
.pill{display:inline-block;position:relative;padding:0 10px;border-radius:999px;border:1px solid #bcc3b6;background:#fffdf7;font-family:system-ui,sans-serif;font-size:.8em;line-height:1.9;white-space:nowrap;cursor:default}
.p-player{border-color:#9b4a33;background:#fbeede}
.p-location{border-color:#3f6b5e;background:#e9f0e4}
.p-item{border-color:#8a6d1f;background:#faf3d9}
.p-boss{border-color:#7a1f1f;background:#f7e0e0;color:#5c1515}
.pill .card{display:none;position:absolute;left:50%;transform:translateX(-50%);bottom:calc(100% + 8px);min-width:220px;max-width:min(300px,80vw);background:#fffdf7;color:#263b39;border:1px solid #bcc3b6;border-radius:10px;box-shadow:0 8px 30px rgba(38,59,57,.25);padding:10px 12px;font-size:12px;line-height:1.6;white-space:normal;z-index:5;text-align:left}
.pill:hover .card,.pill:focus .card,.pill:focus-within .card{display:block}
.pill .card .t{display:block;font-size:13px;font-weight:bold}
.pill .card .s{display:block;color:#61716a}
.pill .card .r{display:block;margin-top:2px}
.pill .card .h{display:block;margin-top:8px;font-size:11px;font-weight:bold;text-transform:uppercase;letter-spacing:.12em;color:#9b4a33}
.pill .card .bio{display:block;max-height:32vh;overflow:auto;margin-top:4px;border-top:1px solid #bcc3b6;padding-top:6px}
.pill .card .bio .b{display:block;margin-bottom:4px}
@media(max-width:600px){.pill .card{max-width:70vw}}
@media print{.pill .card{display:none!important}}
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
    fn cached_mentions_preserve_escaped_names_and_identical_detail_cards() {
        let mut saved=fixture();saved.content.names[saved.world.players[0].name.index()]="<reader> & friend".into();
        event(&mut saved,"death",vec![PlayerId(0)],100);
        let scores=history::significance_scores(&saved.world,&saved.content);
        let card=pill(&saved,"P0",&scores);let mut cache=BTreeMap::new();
        assert_eq!(rich(&saved,"Before \0P0\0 & after \0P0\0",&scores,&mut cache),format!("Before {card} &amp; after {card}"));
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
    fn entities_render_as_hoverable_pills_with_detail_cards() {
        let mut saved=fixture();
        event(&mut saved,"death",vec![PlayerId(0)],100);
        let html=render(&saved);
        assert!(html.contains("class=\"pill p-player\""),"players render as pills");
        assert!(html.contains("class=\"pill p-location\""),"locations render as pills");
        assert!(html.contains("Equipment"),"player cards list full equipment");
        assert!(html.contains("Life story"),"player cards carry the biography that the MVP thesis is judged by");
        assert!(html.contains(".pill:hover .card"),"hover reveals detail cards without scripts");
        assert!(html.contains("tabindex=\"0\""),"pills are keyboard-focusable for touch and keyboard users");
        let card=&saved.content.names[saved.world.players[0].name.index()].replace('&',"&amp;").replace('<',"&lt;");
        assert!(html.contains(&format!("<span class=\"t\">{card}</span>")),"player cards carry the escaped name");
        assert!(!html.contains("<script>"),"no scripts are introduced");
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
