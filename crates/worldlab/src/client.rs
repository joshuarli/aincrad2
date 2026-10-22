use a2_base::ids::*;
use a2_content::Content;
use a2_protocol::*;
use crate::Result;
use crate::reader::Inspect;

pub enum Command { Inspect(Inspect), Act(Act), Action(Action), Turn(Turn), Journal(Option<u32>), Help, Quit }

fn required<'a>(words:&[&'a str],index:usize,meaning:&str)->Result<&'a str> {
    words.get(index).copied().ok_or_else(||format!("missing {meaning}").into())
}
fn number<T:std::str::FromStr>(value:&str,meaning:&str)->Result<T> {
    value.parse().map_err(|_|format!("invalid {meaning}: {value}").into())
}
fn location(content:&Content,value:&str)->Result<LocationId> {
    content.locations.iter().find(|entry|entry.name==value).map(|entry|entry.id)
        .or_else(||value.parse::<u16>().ok().map(LocationId)).ok_or_else(||format!("unknown location {value}").into())
}
fn item_kind(content:&Content,value:&str)->Result<ItemKindId> {
    content.items.iter().find(|entry|entry.name==value).map(|entry|entry.id)
        .or_else(||value.parse::<u16>().ok().map(ItemKindId)).ok_or_else(||format!("unknown item kind {value}").into())
}
fn recipe(content:&Content,value:&str)->Result<RecipeId> {
    content.recipes.iter().find(|entry|entry.name==value).map(|entry|entry.id)
        .or_else(||value.parse::<u16>().ok().map(RecipeId)).ok_or_else(||format!("unknown recipe {value}").into())
}
// A view says who is here and who is known, not what they are called: the world is
// asked for the names of exactly those people, so a name resolves only to someone in view.
fn player(view:&Observation,world:&a2_sim::World,value:&str)->Result<PlayerId> {
    if let Ok(raw)=value.parse::<u32>(){return Ok(PlayerId(raw));}
    let mut ids=std::collections::BTreeSet::new();
    if view.me.name==value{ids.insert(view.me.id);}
    for id in view.here.players.iter().map(|entry|entry.player).chain(view.relationships.iter().map(|entry|entry.player))
        .chain(view.me.romance.marriage.iter().chain(&view.me.romance.previous).filter_map(|bond|bond.other(view.me.id))) {if world.player_name(id)==value{ids.insert(id);}}
    match ids.into_iter().collect::<Vec<_>>().as_slice(){[id]=>Ok(*id),_=>Err("player name is unknown or ambiguous; use an ID".into())}
}

/// Draft acts wait for the next action; inspections never advance simulation time.
pub fn parse(line:&str,view:&Observation,world:&a2_sim::World)->Result<Command> {
    let content=&world.content;
    let line=line.trim();
    if line.starts_with('{'){return Ok(Command::Turn(serde_json::from_str(line)?));}
    let words:Vec<_>=line.split_whitespace().collect();
    let command=required(&words,0,"command")?;
    let arg=|index,meaning|required(&words,index,meaning);
    let json_tail=|skip:usize| -> Result<&str> {
        let mut tail=line;
        for _ in 0..skip{tail=tail.trim_start().split_once(char::is_whitespace).map(|(_,tail)|tail).ok_or("missing JSON argument")?;}
        Ok(tail.trim_start())
    };
    Ok(match command {
        "quit"=>Command::Quit,
        "help"=>Command::Help,
        "look"=>Command::Inspect(Inspect::Look),
        "status"=>Command::Inspect(Inspect::Status),
        "journal"=>Command::Journal(words.get(1).map(|days|number(days,"journal days")).transpose()?),
        "mind"=>Command::Inspect(Inspect::Mind),
        "map"=>Command::Inspect(Inspect::Map),
        "beliefs"=>{
            let kind=words.get(1).map(|name|content.facts.iter().find(|kind|kind.name==*name).map(|kind|kind.id).ok_or_else(||format!("unknown fact kind {name}"))).transpose()?;
            Command::Inspect(Inspect::Beliefs(kind))
        }
        "relationships"=>Command::Inspect(Inspect::Relationships),
        "messages"=>Command::Inspect(Inspect::Messages),
        "commitments"=>Command::Inspect(Inspect::Commitments),
        "incidents"=>Command::Inspect(Inspect::Incidents),
        "travel"=>Command::Action(Action::Travel{to:location(content,arg(1,"destination")?)?}),
        "hunt"=>Command::Action(Action::Hunt{hours:number(arg(1,"hours")?.trim_end_matches('h'),"hours")?}),
        "rest"=>Command::Action(Action::Rest{hours:number(arg(1,"hours")?.trim_end_matches('h'),"hours")?}),
        "wait"=>Command::Action(Action::Wait{minutes:number(arg(1,"minutes")?.trim_end_matches('m'),"minutes")?}),
        "explore"=>Command::Action(Action::Explore),
        "hang-out"=>Command::Action(Action::HangOut{slot:number(arg(1,"tavern slot")?,"slot")?}),
        "fight-boss"=>Command::Action(Action::FightBoss),
        "repair"=>Command::Action(Action::Repair{item:ItemId(number(arg(1,"item ID")?,"item ID")?)}),
        // Whose hands: nothing or `own` for the company's, `town` for the town's healer, `medic <player>` for a practice here.
        "treat"=>Command::Action(Action::Treat{patient:words.get(1).map_or(Ok(view.me.id),|value|number(value,"player ID").map(PlayerId))?,care:match words.get(2).copied() {
            None|Some("own")=>a2_protocol::Care::Own,Some("town")=>a2_protocol::Care::Town,
            Some("medic")=>a2_protocol::Care::Medic{medic:player(view,world,arg(3,"medic")?)?},
            Some(other)=>return Err(format!("unknown care {other}; own, town, or medic and who").into())}}),
        "forage"=>Command::Action(Action::Forage{hours:number(arg(1,"hours")?.trim_end_matches('h'),"hours")?}),
        "practise"=>Command::Act(Act::Practise{open:match arg(1,"open or close")? {"open"=>true,"close"=>false,other=>return Err(format!("practise takes open or close, not {other}").into())}}),
        // A counter: its kind and its menu as JSON lines of kind and price, a new menu, closing it, keeping it, and a serving ordered at someone's.
        "open-counter"=>Command::Act(Act::OpenCounter{kind:match arg(1,"house, stall or bar")? {"house"=>a2_protocol::CounterKind::House,"stall"=>a2_protocol::CounterKind::Stall,"bar"=>a2_protocol::CounterKind::Bar,other=>return Err(format!("a counter is a house, a stall or a bar, not {other}").into())},menu:serde_json::from_str(json_tail(2)?)?}),
        "post-menu"=>Command::Act(Act::PostMenu{menu:serde_json::from_str(json_tail(1)?)?}),
        "close-counter"=>Command::Act(Act::CloseCounter),
        "keep-counter"=>Command::Action(Action::KeepCounter{hours:number(arg(1,"hours")?.trim_end_matches('h'),"hours")?}),
        "order"=>Command::Act(Act::Order{keeper:player(view,world,arg(1,"keeper")?)?,kind:item_kind(content,arg(2,"kind")?)?,grade:number(arg(3,"grade")?,"grade")?}),
        // A bar's rumours as JSON lines of a fact and a price, one bought from a keeper here by its fact as JSON, and a song of someone's deed by the deed's name.
        "post-rumours"=>Command::Act(Act::PostRumours{rumours:serde_json::from_str(json_tail(1)?)?}),
        "buy-rumour"=>Command::Act(Act::BuyRumour{keeper:player(view,world,arg(1,"keeper")?)?,fact:serde_json::from_str(json_tail(2)?)?}),
        "make-song"=>{
            let subject=player(view,world,arg(1,"subject")?)?;let name=arg(2,"deed")?;
            let deed=content.deeds.iter().find(|deed|deed.name==name).ok_or_else(||format!("unknown deed {name}"))?.id;
            Command::Act(Act::MakeSong{subject,deed})
        }
        "review"=>Command::Act(Act::Review{keeper:player(view,world,arg(1,"keeper")?)?}),
        "rest-to-heal"=>Command::Action(Action::RestToHeal{hours:number(arg(1,"hours")?.trim_end_matches('h'),"hours")?}),
        // In a fight: the number of one of the options shown, and where to aim if it can be aimed.
        "battle-move"|"move"=>Command::Action(Action::BattleMove{option:number(arg(1,"option")?,"option")?,instance:number(arg(2,"source")?,"source")?,target:match arg(3,"target or self")? {"self"=>None,target=>Some(number(target,"target")?)},aim:words.get(4).map(|aim|(*aim).to_owned())}),
        "write-guide"=>Command::Action(Action::WriteGuide{facts:serde_json::from_str(json_tail(1)?)?}),
        "copy-guide"=>Command::Action(Action::CopyGuide{item:ItemId(number(arg(1,"item ID")?,"item ID")?)}),
        "buy"|"sell"=>{
            let vendor=VendorId(number(arg(1,"vendor ID")?,"vendor ID")?);let item=item_kind(content,arg(2,"item kind")?)?;let qty=number(arg(3,"quantity")?,"quantity")?;
            Command::Act(if command=="buy"{Act::Buy{vendor,item,qty}}else{Act::Sell{vendor,item,qty}})
        }
        "buy-stock"|"sell-stock"=>{
            let vendor=VendorId(number(arg(1,"vendor ID")?,"vendor ID")?);let name=arg(2,"stock")?;let amount=number(arg(3,"units")?,"units")?;
            let stock=a2_base::Stock::parse(name).ok_or_else(||format!("unknown stock {name}; the stocks are hide, metal, wood, fibre and bone"))?;
            Command::Act(if command=="buy-stock"{Act::BuyStock{vendor,stock,amount}}else{Act::SellStock{vendor,stock,amount}})
        }
        // A remedy carried, by its kind and grade as the pack lists it; on someone here, if they are named.
        "use"=>Command::Act(Act::Use{kind:item_kind(content,arg(1,"remedy kind")?)?,grade:number(arg(2,"grade")?,"grade")?,on:words.get(3).map(|who|player(view,world,who)).transpose()?}),
        // What hangs on the belt, in place of what hung there: kind and grade for each place.
        "belt"=>{
            if words.len()%2==0 {return Err("belt takes a kind and a grade for each place, or nothing to take everything down".into());}
            let mut places=Vec::new();
            for pair in words[1..].chunks(2) {places.push(a2_protocol::BeltPlace{kind:item_kind(content,pair[0])?,grade:number(pair[1],"grade")?});}
            Command::Act(Act::Belt{places})
        }
        "equip"|"read"=>{
            let item=ItemId(number(arg(1,"item ID")?,"item ID")?);
            Command::Act(if command=="equip"{Act::Equip{item}}else{Act::Read{item}})
        }
        "take-quest"|"turn-in"=>{
            let value=arg(1,"quest")?;let quest=content.quests.iter().find(|quest|quest.name==value).map(|quest|quest.id).or_else(||content.errands.iter().find(|errand|errand.name==value).map(|errand|content.errand_quest(errand.id))).or_else(||value.parse::<u16>().ok().map(QuestId)).ok_or_else(||format!("unknown quest {value}"))?;
            Command::Act(if command=="take-quest"{Act::TakeQuest{quest}}else{Act::TurnIn{quest}})
        }
        "set-skill-slot"=>{
            let slot=number(arg(1,"slot")?,"slot")?;let value=arg(2,"skill")?;
            let skill=content.skills.iter().find(|skill|skill.name==value).map(|skill|skill.id).or_else(||value.parse::<u16>().ok().map(SkillId)).ok_or_else(||format!("unknown skill {value}"))?;
            Command::Act(Act::SetSkillSlot{slot,skill})
        }
        "set-policy"=>Command::Act(Act::SetPolicy{policy:serde_json::from_str(json_tail(1)?)?}),
        "reply"=>{
            let accept=match arg(2,"accept or refuse")?{"accept"=>true,"refuse"=>false,_=>return Err("reply must accept or refuse".into())};
            Command::Act(Act::Reply{message:MessageId(number(arg(1,"message ID")?,"message ID")?),accept})
        }
        "withdraw"=>Command::Act(Act::Withdraw{commitment:CommitmentId(number(arg(1,"commitment ID")?,"commitment ID")?)}),
        "relationship"=>Command::Action(Action::Relationship {commitment:CommitmentId(number(arg(1,"commitment ID")?,"commitment ID")?)}),
        "care-for-spouse"=>Command::Action(Action::CareForSpouse),
        "separate"=>Command::Act(Act::Separate),
        "tell-affair"=>Command::Act(Act::TellAffair {to:player(view,world,arg(1,"listener")?)?,accused:player(view,world,arg(2,"accused")?)?,lover:player(view,world,arg(3,"lover")?)?,claim:match arg(4,"affirm or deny")? {
            "affirm"=>true,"deny"=>false,_=>return Err("tell-affair must affirm or deny the claim".into())}}),
        "accuse-affair"=>Command::Act(Act::AccuseAffair {accused:player(view,world,arg(1,"accused")?)?,lover:player(view,world,arg(2,"lover")?)?}),
        "admit-fabrication"=>Command::Act(Act::AdmitFabrication {to:player(view,world,arg(1,"listener")?)?,fact:serde_json::from_str(json_tail(2)?)?}),
        "forgive-incident"=>Command::Act(Act::ForgiveIncident {incident:a2_base::ids::EventId(number(arg(1,"incident event")?,"incident")?)}),
        "support-availability"=>Command::Act(Act::SetSupportAvailability {available:match arg(1,"available or unavailable")? {"available"=>true,"unavailable"=>false,_=>return Err("choose available or unavailable".into())}}),
        "romantic-preference"=>Command::Act(Act::SetRomanticPreference {preference:match arg(1,"any, men, women or none")? {"any"=>a2_protocol::RomanticPreference::Any,"men"=>a2_protocol::RomanticPreference::Men,"women"=>a2_protocol::RomanticPreference::Women,"none"=>a2_protocol::RomanticPreference::None,_=>return Err("unknown preference".into())}}),
        "answer-accusation"=>Command::Act(Act::AnswerAccusation {to:player(view,world,arg(1,"listener")?)?,lover:player(view,world,arg(2,"lover")?)?,confess:match arg(3,"confess or deny")? {
            "confess"=>true,"deny"=>false,_=>return Err("answer-accusation must confess or deny".into())}}),
        "found-band"=>Command::Act(Act::FoundBand {to:player(view,world,arg(1,"recipient")?)?}),
        "leave-group"=>Command::Act(Act::LeaveGroup {reason:match arg(1,"cost, leader, company or fear")? {"cost"=>a2_protocol::GroupLeaveReason::Cost,"leader"=>a2_protocol::GroupLeaveReason::Leader,"company"=>a2_protocol::GroupLeaveReason::Company,"fear"=>a2_protocol::GroupLeaveReason::Fear,_=>return Err("unknown departure reason".into())}}),
        "give-purse"=>Command::Act(Act::GivePurse {amount:number(arg(1,"amount")?,"amount")?}),
        "pay-from-purse"=>Command::Act(Act::PayFromPurse {to:player(view,world,arg(1,"recipient")?)?,amount:number(arg(2,"amount")?,"amount")?}),
        "group-stow"=>Command::Act(Act::GroupStow {goods:serde_json::from_str(json_tail(1)?)?}),
        "group-take"=>Command::Act(Act::GroupTake {goods:serde_json::from_str(json_tail(1)?)?}),
        "group-policy"=>Command::Act(Act::GroupPolicy {dues:number(arg(1,"dues in tenths")?,"dues")?,loot:match arg(2,"by-turn, by-claim or to-the-store")? {"by-turn"=>a2_protocol::GroupLoot::ByTurn,"by-claim"=>a2_protocol::GroupLoot::ByClaim,"to-the-store"=>a2_protocol::GroupLoot::ToTheStore,_=>return Err("unknown loot policy".into())}}),
        "leave-party"=>Command::Act(Act::LeaveParty),
        "propose"=>Command::Act(Act::Propose{to:player(view,world,arg(1,"recipient")?)?,proposal:serde_json::from_str(json_tail(2)?)?,via:None}),
        "tell"=>{
            let to=player(view,world,arg(1,"recipient")?)?;
            // With nothing to assert it is an introduction: who the speaker is and what they do.
            if words.len()==2 {return Ok(Command::Act(Act::Tell{to,facts:Vec::new(),incidents:Vec::new(),via:None}));}
            let kind_name=arg(2,"fact kind")?;
            let kind=content.facts.iter().find(|kind|kind.name==kind_name).ok_or_else(||format!("unknown fact kind {kind_name}"))?;
            let a=arg(3,"fact argument")?;let a=if kind.args.first()==Some(&a2_content::FactType::Location){u32::from(location(content,a)?.0)}else{number(a,"fact argument")?};
            let b=words.get(4).map(|value|number(value,"second fact argument")).transpose()?.unwrap_or(0);
            let value=words.get(5).map(|value|number(value,"asserted value")).transpose()?;
            Command::Act(Act::Tell{to,facts:vec![Assertion {cite_source:true,fact:FactRef{kind:kind.id,a,b},value}],incidents:Vec::new(),via:None})
        }
        "tell-incident"=>{
            if words.len()!=6 {return Err("tell-incident takes a recipient, incident kind, doer, target or none, and day".into());}
            let to=player(view,world,arg(1,"recipient")?)?;
            let kind_name=arg(2,"incident kind")?;
            let kind=content.incidents.iter().find(|kind|kind.name==kind_name).ok_or_else(||format!("unknown incident kind {kind_name}"))?;
            let doer=player(view,world,arg(3,"doer")?)?;
            let target=match arg(4,"target or none")? {"none"=>None,value=>Some(player(view,world,value)?)};
            let day=number(arg(5,"incident day")?,"incident day")?;
            Command::Act(Act::Tell{to,facts:Vec::new(),incidents:vec![IncidentAssertion {incident:IncidentRef {kind:kind.id,doer,target,day},doer:None}],via:None})
        }
        "npc-service"=>{
            let vendor=VendorId(number(arg(1,"vendor ID")?,"vendor ID")?);let item=ItemId(number(arg(3,"item ID")?,"item ID")?);
            let service=match arg(2,"service")?{"repair"=>NpcService::Repair,"upgrade"=>NpcService::Upgrade{plus:number(arg(4,"plus")?,"plus")?},_=>return Err("service must repair or upgrade".into())};
            Command::Act(Act::NpcService{vendor,service,item})
        }
        // make <recipe> [item=<item ID>] [for=<player>] [order=<commitment ID>]: the piece worked on or taken apart, who a limb is for, the order the work fills.
        "make"=>{
            let (mut item,mut patient,mut commission)=(None,None,None);
            for word in words.iter().skip(2) {
                match word.split_once('=') {
                    Some(("item",value))=>item=Some(ItemId(number(value,"item ID")?)),
                    Some(("for",value))=>patient=Some(player(view,world,value)?),
                    Some(("order",value))=>commission=Some(CommitmentId(number(value,"commitment ID")?)),
                    _=>return Err(format!("make takes item=, for= and order=, not {word}").into()),
                }
            }
            Command::Action(Action::Make{recipe:recipe(content,arg(1,"recipe")?)?,item,patient,commission})
        }
        "fish"=>Command::Action(Action::Fish{water:WaterId(number(arg(1,"water ID")?,"water ID")?),hours:number(arg(2,"hours")?.trim_end_matches('h'),"hours")?}),
        "relax"=>Command::Action(Action::Relax{pastime:PastimeId(number(arg(1,"pastime ID")?,"pastime ID")?),hours:number(arg(2,"hours")?.trim_end_matches('h'),"hours")?}),
        // garden <plot ID> sow <seed> | tend | harvest
        "garden"=>{
            let plot=a2_base::ids::PlotId(number(arg(1,"plot ID")?,"plot ID")?);
            let work=match arg(2,"sow, tend or harvest")? {
                "sow"=>{arg(3,"seed")?;a2_protocol::GardenWork::Sow{seed:item_kind(content,&words[3..].join(" "))?}},
                "tend"=>a2_protocol::GardenWork::Tend,
                "harvest"=>a2_protocol::GardenWork::Harvest,
                other=>return Err(format!("garden work is sow, tend or harvest, not {other}").into()),
            };
            Command::Action(Action::Garden{plot,work})
        }
        "consume"=>Command::Act(Act::Consume{kind:item_kind(content,arg(1,"kind")?)?,grade:number(arg(2,"grade")?,"grade")?}),
        // A place is rented by its name, however many words that is, or by its ID.
        "rent"=>{
            let value=arg(1,"dwelling")?;let name=words[1..].join(" ");
            let dwelling=content.dwellings.iter().find(|dwelling|dwelling.name==name).map(|dwelling|dwelling.id).or_else(||value.parse::<u16>().ok().map(DwellingId)).ok_or_else(||format!("unknown dwelling {name}"))?;
            Command::Act(Act::Rent{dwelling})
        }
        // Where to lie down away from home: the rest of the policy stays as it is.
        "lodging"=>{
            let value=arg(1,"rough, bunk or room")?;
            let lodging=a2_base::Lodging::parse(value).ok_or_else(||format!("unknown lodging {value}: rough, bunk or room"))?;
            Command::Act(Act::SetPolicy{policy:Policy{lodging,..view.me.policy.clone()}})
        }
        "move-out"=>Command::Act(Act::MoveOut),
        "keep-tavern"=>Command::Act(Act::KeepTavern),
        "leave-tavern"=>Command::Act(Act::LeaveTavern),
        "run-tab"=>Command::Act(Act::RunTab{amount:number(arg(1,"amount")?,"amount")?}),
        "tavern-guild"=>Command::Act(Act::TavernGuild{guild:arg(1,"guild or neutral")?=="guild"}),
        "tavern-credit"=>Command::Act(Act::TavernCredit{patrons:words[1..].iter().map(|word|number(word,"player ID").map(PlayerId)).collect::<Result<_>>()?}),
        "furnish"=>Command::Act(Act::Furnish{item:ItemId(number(arg(1,"item ID")?,"item ID")?)}),
        "stow"|"take"=>{
            let goods=serde_json::from_str(json_tail(1)?)?;
            Command::Act(if command=="stow"{Act::Stow{goods}}else{Act::Take{goods}})
        }
        "name-heir"=>Command::Act(Act::NameHeir{heir:words.get(1).map(|value|player(view,world,value)).transpose()?}),
        "end-apprenticeship"=>Command::Act(Act::EndApprenticeship{with:player(view,world,arg(1,"master or apprentice")?)?}),
        "collect"=>Command::Act(Act::Collect{batch:number(arg(1,"batch")?,"batch")?}),
        "announce-raid"=>Command::Act(Act::AnnounceRaid{boss:BossId(number(arg(1,"boss ID")?,"boss ID")?),at:location(content,arg(2,"meeting location")?)?,window:Window{start:crate::parse_time(arg(3,"window start")?)?,end:crate::parse_time(arg(4,"window end")?)?}}),
        _=>return Err(format!("unknown command {command}; use help or a complete Turn JSON object").into()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_commands_map_to_protocol_without_advancing_the_world() {
        let content=crate::test_support::content().clone();
        let world=a2_sim::World::new(&content,&a2_battle::BattlePack::default(),1);let before=world.hash();let view=world.observe(PlayerId(0));
        assert!(matches!(parse("hunt 3h",&view,&world).unwrap(),Command::Action(Action::Hunt{hours:3})));
        assert!(matches!(parse("reply 912 accept",&view,&world).unwrap(),Command::Act(Act::Reply{message:MessageId(912),accept:true})));
        assert!(matches!(parse("relationship 7",&view,&world).unwrap(),Command::Action(Action::Relationship {commitment:CommitmentId(7)})));
        assert!(matches!(parse("care-for-spouse",&view,&world).unwrap(),Command::Action(Action::CareForSpouse)));
        assert!(matches!(parse("separate",&view,&world).unwrap(),Command::Act(Act::Separate)));
        assert!(matches!(parse("tell-affair 1 2 3 affirm",&view,&world).unwrap(),Command::Act(Act::TellAffair {to:PlayerId(1),accused:PlayerId(2),lover:PlayerId(3),claim:true})));
        assert!(matches!(parse("accuse-affair 2 3",&view,&world).unwrap(),Command::Act(Act::AccuseAffair {accused:PlayerId(2),lover:PlayerId(3)})));
        assert!(matches!(parse("answer-accusation 1 3 deny",&view,&world).unwrap(),Command::Act(Act::AnswerAccusation {to:PlayerId(1),lover:PlayerId(3),confess:false})));
        assert!(parse("tell-affair 1 2 3 perhaps",&view,&world).is_err());
        assert!(parse("answer-accusation 1 3 perhaps",&view,&world).is_err());
        assert!(matches!(parse("look",&view,&world).unwrap(),Command::Inspect(Inspect::Look)));
        assert!(matches!(parse("map",&view,&world).unwrap(),Command::Inspect(Inspect::Map)));
        assert!(matches!(parse("tell 1",&view,&world).unwrap(),Command::Act(Act::Tell{to:PlayerId(1),facts,incidents,via:None}) if facts.is_empty()&&incidents.is_empty()),"a tell that asserts nothing is an introduction");
        let kind=&content.facts[0];
        assert!(matches!(parse(&format!("beliefs {}",kind.name),&view,&world).unwrap(),Command::Inspect(Inspect::Beliefs(Some(id))) if id==kind.id));
        assert!(parse("beliefs no-such-kind",&view,&world).is_err());
        let start=&content.locations[content.population.start.index()];
        let tell=format!("tell 1 location-exists {}",start.id.0);
        let Command::Act(Act::Tell{to,facts,..})=parse(&tell,&view,&world).unwrap() else{panic!("tell must produce an act");};
        assert_eq!(to,PlayerId(1));assert_eq!(facts[0].fact.a,u32::from(start.id.0));assert_eq!(facts[0].value,None);
        // Bulk is traded by the stock, a book is lent by its item, and an errand is taken by its name.
        assert!(matches!(parse("sell-stock 0 hide 9",&view,&world).unwrap(),Command::Act(Act::SellStock{vendor:VendorId(0),stock:a2_base::Stock::Hide,amount:9})));
        assert!(matches!(parse("buy-stock 2 metal 4",&view,&world).unwrap(),Command::Act(Act::BuyStock{vendor:VendorId(2),stock:a2_base::Stock::Metal,amount:4})));
        assert!(parse("buy-stock 2 stone 4",&view,&world).is_err());
        let loan=r#"propose 1 {"loan":{"item":7,"at":0,"window":{"start":60,"end":180}}}"#;
        assert!(matches!(parse(loan,&view,&world).unwrap(),Command::Act(Act::Propose{to:PlayerId(1),proposal:Proposal::Loan{item:ItemId(7),..},via:None})));
        if let Some(errand)=content.errands.first() {
            assert!(matches!(parse(&format!("take-quest {}",errand.name),&view,&world).unwrap(),Command::Act(Act::TakeQuest{quest}) if quest==content.errand_quest(errand.id)));
        }
        assert_eq!(world.hash(),before);
    }

    #[test]
    fn text_incident_tells_a_selected_claim_without_changing_its_doer() {
        let content=crate::test_support::content().clone();
        let world=a2_sim::World::new(&content,&a2_battle::BattlePack::default(),1);let view=world.observe(PlayerId(0));
        let kind=content.incidents.first().expect("the pack has an incident kind");
        let target=parse(&format!("tell-incident 1 {} 2 3 12",kind.name),&view,&world).unwrap();
        assert!(matches!(target,Command::Act(Act::Tell {to:PlayerId(1),facts,incidents,via:None}) if facts.is_empty()&&incidents==vec![IncidentAssertion {incident:IncidentRef {kind:kind.id,doer:PlayerId(2),target:Some(PlayerId(3)),day:12},doer:None}]));
        let no_target=parse(&format!("tell-incident 1 {} 2 none 12",kind.name),&view,&world).unwrap();
        assert!(matches!(no_target,Command::Act(Act::Tell {to:PlayerId(1),facts,incidents,via:None}) if facts.is_empty()&&incidents==vec![IncidentAssertion {incident:IncidentRef {kind:kind.id,doer:PlayerId(2),target:None,day:12},doer:None}]));
        assert!(parse(&format!("tell-incident 1 {} 2 none",kind.name),&view,&world).is_err());
        assert!(parse(&format!("tell-incident 1 {} 2 none nope",kind.name),&view,&world).is_err());
        assert!(parse("tell-incident 1 no-such-incident 2 none 12",&view,&world).is_err());
    }

    #[test]
    fn make_names_its_recipe_and_what_the_work_is_on_for_or_to_fill() {
        let mut content=crate::test_support::content().clone();
        content.recipes.push(a2_content::RecipeDef {id:RecipeId(u16::try_from(content.recipes.len()).unwrap()),name:"test-haft".into(),craft:SkillId(0),station:a2_content::Station::Bench,tier:a2_content::ItemRarity::Common,makes:a2_content::Made::Part(a2_base::Part::Haft),quantity:1,difficulty:0,minutes:30,fuel:Vec::new(),parts:Vec::new(),keys:Vec::new(),ingredients:Vec::new(),servings:None,batch_days:0,ages:false,needs_cask:false});
        let haft=content.recipes.last().unwrap().id;
        let world=a2_sim::World::new(&content,&a2_battle::BattlePack::default(),1);let view=world.observe(PlayerId(0));
        let made=|line:&str|match parse(line,&view,&world) {Ok(Command::Action(action))=>Ok(action),Ok(_)=>panic!("make is an action"),Err(error)=>Err(error.to_string())};
        assert_eq!(made("make test-haft"),Ok(Action::Make{recipe:haft,item:None,patient:None,commission:None}));
        assert_eq!(made(&format!("make {} item=4 order=7",haft.0)),Ok(Action::Make{recipe:haft,item:Some(ItemId(4)),patient:None,commission:Some(CommitmentId(7))}));
        assert_eq!(made("make test-haft for=1"),Ok(Action::Make{recipe:haft,item:None,patient:Some(PlayerId(1)),commission:None}));
        assert!(made("make no-such-recipe").is_err()&&made("make test-haft 4").is_err());
        assert!(matches!(parse("collect 2",&view,&world).unwrap(),Command::Act(Act::Collect{batch:2})));
        assert!(parse("upgrade 0 1",&view,&world).is_err(),"tempering is a recipe now");
    }
}
