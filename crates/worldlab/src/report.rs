//! A read-only world history with inspectable evidence and no external assets.
use std::collections::{BTreeMap,BTreeSet};
use std::fmt::Write;
use a2_analysis::{biography::BiographyIndex,history,stories::{self,Detection}};
use a2_base::ids::{BossId,EventId,ItemKindId,LocationId,PlayerId};
use a2_sim::state::{BattleCombatant,BattleEnemy,BattleEquipment,BattleHit,BattleRecord,BattleResult,BattleStep,ChronicleEvent,EndReason};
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
fn btok(id:BossId)->String {format!("\0B{}\0",id.0)}
fn pill(saved:&SavedRun,token:&str,standings:&Standings,biographies:&BiographyIndex,battles:&BattleIndex)->String {
    let (kind,raw)=token.split_at(token.find(|c:char|!c.is_ascii_alphabetic()).unwrap_or(token.len()));
    match kind {
        "P"=>raw.parse().map(PlayerId).map(|id|player_pill(saved,id,standings,biographies,battles)).unwrap_or_else(|_|escape(token)),
        "L"=>raw.parse().map(LocationId).map(|id|location_pill(saved,id)).unwrap_or_else(|_|escape(token)),
        "I"=>raw.parse().map(ItemKindId).map(|id|item_pill(saved,id)).unwrap_or_else(|_|escape(token)),
        "B"=>raw.parse().map(BossId).map(|id|boss_pill(saved,id)).unwrap_or_else(|_|escape(token)),
        _=>escape(token),
    }
}
fn rich(saved:&SavedRun,text:&str,standings:&Standings,biographies:&BiographyIndex,battles:&BattleIndex,pills:&mut BTreeMap<String,String>)->String {
    let mut out=String::new();let mut token=false;
    for part in text.split('\0') {
        if token {out.push_str(pills.entry(part.to_owned()).or_insert_with(||pill(saved,part,standings,biographies,battles)));} else {out.push_str(&escape(part));}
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
// Battle event IDs are durable references; their values need not be chronicle slots.
// Build the lookup once and share the recorded detail markup across player cards.
struct BattleIndex {by_event:BTreeMap<EventId,Vec<usize>>,cards:Vec<String>}
impl BattleIndex {
    fn new(saved:&SavedRun)->Self {
        let mut by_event=BTreeMap::<EventId,Vec<usize>>::new();
        let cards=saved.world.battles.iter().enumerate().map(|(index,battle)| {
            for event in &battle.events {by_event.entry(*event).or_default().push(index);}
            battle_pill(saved,battle)
        }).collect();
        Self {by_event,cards}
    }
    fn links(&self,evidence:&[EventId])->String {
        let indices:BTreeSet<_>=evidence.iter().filter_map(|event|self.by_event.get(event)).flatten().copied().collect();
        indices.into_iter().map(|index|format!(" {}",self.cards[index])).collect()
    }
}
fn battle_equipment(saved:&SavedRun,equipment:Option<&BattleEquipment>)->String {
    equipment.map(|item| {
        let definition=&saved.content.items[item.kind.index()];
        format!("<span class=\"battle-gear\" data-rarity=\"{}\">{} +{}</span> · durability {} · attack {} · defense {}",rarity_name(definition.rarity),escape(&proper_name(&definition.name)),item.plus,item.durability,item.attack,item.defense)
    }).unwrap_or_else(||"none".into())
}
fn battle_combatant(saved:&SavedRun,battle:&BattleRecord,combatant:&BattleCombatant)->String {
    match combatant {
        BattleCombatant::Player(id)=>history::player_name(&saved.world,&saved.content,*id).to_owned(),
        BattleCombatant::Monster(index)=>match &battle.enemy {
            BattleEnemy::Monster {kind,..}=>format!("{} #{}",proper_name(&saved.content.monsters[kind.index()].name),u32::from(*index)+1),
            BattleEnemy::Boss {..}=>panic!("a boss fight cannot contain an ordinary monster target"),
        },
        BattleCombatant::Boss=>match &battle.enemy {
            BattleEnemy::Boss {kind,..}=>proper_name(&saved.content.bosses[kind.index()].name),
            BattleEnemy::Monster {..}=>panic!("an ordinary encounter cannot contain a boss target"),
        },
    }
}
fn battle_pattern(saved:&SavedRun,value:i32)->String {
    usize::try_from(value).ok().and_then(|index|saved.content.patterns.get(index)).map(|pattern|proper_name(&pattern.name)).unwrap_or_else(||format!("unrecognized pattern {value}"))
}
fn battle_damage_pill(hit:&BattleHit)->String {
    let applied=hit.hp_before.saturating_sub(hit.hp_after);
    let boss_hit=matches!((hit.attacker,hit.target),(BattleCombatant::Player(_),BattleCombatant::Boss));
    let calculation=if boss_hit {
        format!("Boss hit: min(attack {}, remaining HP {}) = {} damage. No defense or variance applies.",hit.attack,hit.hp_before,hit.damage)
    }else{
        format!("Base: max(attack {} − defense {}, 1). Variance: max(floor(base × {} / 1000), 1). Bonus: floor(variance result × {} / 1000).",hit.attack,hit.defense,hit.variance,hit.multiplier)
    };
    let overkill=hit.damage.saturating_sub(applied);
    format!("<span class=\"pill p-damage\" tabindex=\"0\" aria-label=\"{} damage, inspect calculation\">{} damage<span class=\"card damage-card\"><span class=\"t\">Damage calculation</span><span class=\"r\">{}</span><span class=\"r\">{} damage {} · applied {} · overkill {}</span><span class=\"r\">Applied: min(recorded damage {}, HP {}) = {}</span><span class=\"r\">HP {} → {}</span>{}</span></span>",hit.damage,hit.damage,escape(&calculation),if boss_hit{"Resolved"}else{"Rolled"},hit.damage,applied,overkill,hit.damage,hit.hp_before,applied,hit.hp_before,hit.hp_after,if hit.surprise{"<span class=\"r\">The attack caught its target off guard.</span>"}else{""})
}
fn battle_pill(saved:&SavedRun,battle:&BattleRecord)->String {
    let label=if battle.raid.is_some(){"Raid battle"}else{match battle.enemy {BattleEnemy::Boss {..}=>"Boss battle",BattleEnemy::Monster {..}=>"Fatal battle"}};
    let result=match battle.result {BattleResult::Won=>"Victory",BattleResult::Unresolved=>"Unresolved",BattleResult::Retreated=>"Retreated",BattleResult::Defeated=>"Defeated"};
    let (enemy_name,enemy,enemy_details)=match &battle.enemy {
        BattleEnemy::Monster {kind,count,level,hp,attack,defense}=>{
            let name=proper_name(&saved.content.monsters[kind.index()].name);
            (name.clone(),format!("{name} ×{count}"),format!("{name} ×{count} · level {level} · {hp} HP each · attack {attack} · defense {defense}"))
        },
        BattleEnemy::Boss {kind,hp}=>{
            let name=proper_name(&saved.content.bosses[kind.index()].name);
            (name.clone(),name.clone(),format!("{name} · {hp} initial HP"))
        },
    };
    let location=proper_name(&saved.content.locations[battle.location.index()].name);
    let mut card=format!("<span class=\"pill p-battle\" tabindex=\"0\" data-battle=\"{}\" aria-label=\"{} details\">{}<span class=\"card battle-card\"><span class=\"t\">{} · {}</span><span class=\"s\">Day {} · {}</span><span class=\"r\">{} fighter{} faced {}.</span><button class=\"fight-toggle\" type=\"button\" aria-expanded=\"false\">Fight details</button><span class=\"fight-details\" hidden><span class=\"r\">{}</span><span class=\"h\">Starting fighters</span><span class=\"battle-participants\">",battle.id.0,label,label,label,result,battle.time.day(),escape(&location),battle.participants.len(),if battle.participants.len()==1{""}else{"s"},escape(&enemy),escape(&enemy_details));
    for participant in &battle.participants {
        write!(card,"<span class=\"battle-participant\"><strong>{}</strong><span class=\"r\">Level {} · HP {} / {} · fatigue {}</span><span class=\"r\">Attack {} · defense {} · combat {}‰ · searching {}‰</span><span class=\"r\">Weapon: {}</span><span class=\"r\">Armor: {}</span><span class=\"r\">Potions {} · use below {}‰ HP · retreat threshold {}‰</span></span>",escape(history::player_name(&saved.world,&saved.content,participant.player)),participant.level,participant.hp,participant.hp_max,participant.fatigue,participant.attack,participant.defense,participant.combat_proficiency,participant.searching_proficiency,battle_equipment(saved,participant.weapon.as_ref()),battle_equipment(saved,participant.armor.as_ref()),participant.potion_count,participant.potion_below.get(),participant.retreat_below.get()).expect("string write");
    }
    card.push_str("</span>");
    for step in &battle.steps {
        match step {
            BattleStep::Phase {phase,pattern,hp,attack,targets,surprise,prepared_pattern,prepared_confidence}=>write!(card,"<span class=\"r\">{}</span>",escape(&format!("Phase {} · {} · HP {} · attack {} · {} targets · {} · briefing: {}{}",phase,proper_name(&saved.content.patterns[pattern.index()].name),hp,attack,targets,if *surprise{"surprised"}else{"prepared"},prepared_pattern.map(|value|battle_pattern(saved,value)).unwrap_or_else(||"no known pattern".into()),prepared_confidence.map(|confidence|format!(" at {}‰ confidence",confidence.get())).unwrap_or_default()))).expect("string write"),
            BattleStep::Potion {player,healed,hp_before,hp_after,..}=>write!(card,"<span class=\"r\">{} restored {} HP · HP {} → {}</span>",escape(history::player_name(&saved.world,&saved.content,*player)),healed,hp_before,hp_after).expect("string write"),
            _=>{},
        }
    }
    card.push_str("</span><span class=\"battle-steps\" role=\"list\">");
    let mut round=None;
    for step in &battle.steps {
        let text=match step {
            BattleStep::Phase {phase,pattern,surprise,..}=>{
                round=None;
                write!(card,"<span class=\"battle-round\">Phase {phase}</span>").expect("string write");
                escape(&format!("{} {} {}.{}",enemy_name,if *phase==1{"readies"}else{"switches to"},proper_name(&saved.content.patterns[pattern.index()].name),if *surprise {if battle.raid.is_some(){" The raid was caught off guard."}else{" The fighters were caught off guard."}}else{""}))
            },
            BattleStep::Hit(hit)=>{
                let current=(hit.phase,hit.exchange);
                if round!=Some(current) {
                    let heading=if hit.exchange==0{"Opening attack".into()}else{format!("Round {}",hit.exchange)};
                    write!(card,"<span class=\"battle-round\">{heading}</span>").expect("string write");round=Some(current);
                }
                format!("{} hit {} for {}.",escape(&battle_combatant(saved,battle,&hit.attacker)),escape(&battle_combatant(saved,battle,&hit.target)),battle_damage_pill(hit))
            },
            BattleStep::Potion {player,item,healed,..}=>escape(&format!("{} drank {}, restoring {} HP.",history::player_name(&saved.world,&saved.content,*player),proper_name(&saved.content.items[item.index()].name),healed)),
            BattleStep::Death {player,..}=>escape(&format!("{} fell.",history::player_name(&saved.world,&saved.content,*player))),
        };
        write!(card,"<span class=\"battle-step\" role=\"listitem\">{}</span>",text).expect("string write");
    }
    write!(card,"</span><span class=\"h\">Result</span><span class=\"r\">{}</span>",result).expect("string write");
    if battle.result==BattleResult::Won&&saved.world.chronicle.iter().any(|event|battle.events.contains(&event.id)&&kind(saved,event)=="retreated") {
        card.push_str("<span class=\"r\">Hunting ended with a retreat after this victory.</span>");
    }
    card.push_str("</span></span>");card
}
fn player_pill(saved:&SavedRun,id:PlayerId,standings:&Standings,biographies:&BiographyIndex,battles:&BattleIndex)->String {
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
    let standing=standings.players[id.index()];
    let weapon=player.weapon.map(|item|equipment_pill(saved,item)).unwrap_or_else(||"none".into());
    let armor=player.armor.map(|item|equipment_pill(saved,item)).unwrap_or_else(||"none".into());
    let spare:Vec<_>=player.unique_items.iter().filter(|item|Some(**item)!=player.weapon&&Some(**item)!=player.armor).map(|item|equipment_pill(saved,*item)).collect();
    let pack:Vec<_>=player.inventory.iter().map(|(kind,qty)|format!("{} ×{}",item_pill(saved,*kind),qty)).collect();
    let mut card=format!("<span class=\"pill p-player\" tabindex=\"0\" data-player=\"{}\" data-rank=\"{}\" data-xp=\"{}\" data-strength=\"{}\" data-top-ten=\"{}\" role=\"button\" aria-haspopup=\"dialog\" aria-controls=\"player-dialog\"><span class=\"rank\">#{}</span> {}<span class=\"card\"><span class=\"profile-summary\"><span class=\"t\">{}</span><span class=\"s\">{}</span><span class=\"r\">Server rank #{} · {} total XP</span><span class=\"r\">{}</span><span class=\"r\">{}</span><span class=\"h\">Equipment</span><span class=\"r\">Weapon: {}</span><span class=\"r\">Armor: {}</span>",
        id.0,standing.rank,standing.xp,standing.strength,standing.rank<=10,standing.rank,escape(name),escape(name),escape(&sub),standing.rank,standing.xp,escape(&line),escape(&place),weapon,armor);
    if !spare.is_empty() {write!(card,"<span class=\"r\">Also carries: {}</span>",spare.join(", ")).expect("string write");}
    let pack_text=if pack.is_empty() {"empty".to_string()} else {pack.join(", ")};
    write!(card,"<span class=\"r\">Pack: {}</span></span><span class=\"profile-life\">",pack_text).expect("string write");
    let life=biographies.lines(id);
    if life.is_empty() {
        card.push_str("<span class=\"h\">Life story</span><span class=\"r\">No major turning points recorded.</span>");
    } else {
        card.push_str("<span class=\"h\">Life story</span><span class=\"bio\">");
        for line in life {write!(card,"<span class=\"b\">{}{}</span>",escape(&line.render(false)),battles.links(&line.evidence)).expect("string write");}
        card.push_str("</span>");
    }
    card.push_str("</span></span></span>");card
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
fn item_pill(saved:&SavedRun,id:ItemKindId)->String {item_detail_pill(saved,id,None)}
fn equipment_pill(saved:&SavedRun,id:a2_base::ids::ItemId)->String {
    let instance=&saved.world.items[id.index()];
    item_detail_pill(saved,instance.kind,Some(instance))
}
fn rarity_name(rarity:a2_content::ItemRarity)->&'static str {
    match rarity {
        a2_content::ItemRarity::Poor=>"poor",a2_content::ItemRarity::Common=>"common",
        a2_content::ItemRarity::Uncommon=>"uncommon",a2_content::ItemRarity::Rare=>"rare",
        a2_content::ItemRarity::Epic=>"epic",a2_content::ItemRarity::Legendary=>"legendary",
    }
}
fn item_detail_pill(saved:&SavedRun,id:ItemKindId,instance:Option<&a2_sim::state::ItemInstance>)->String {
    let Some(item)=saved.content.items.get(id.index()) else{return escape("an item");};
    let kind=match item.kind {
        a2_content::ItemKind::Weapon=>"Weapon",a2_content::ItemKind::Armor=>"Armor",a2_content::ItemKind::Material=>"Material",
        a2_content::ItemKind::Consumable=>"Consumable",a2_content::ItemKind::Page=>"Blank page",a2_content::ItemKind::Guide=>"Guide",
    };
    let detail=match item.kind {
        a2_content::ItemKind::Weapon=>format!("Attack {} · +{} per plus · up to +{}",item.attack,item.per_plus,item.max_plus),
        a2_content::ItemKind::Armor=>format!("Defense {}",item.defense),
        a2_content::ItemKind::Consumable=>format!("Restores {} HP",saved.content.tuning.potion_heal),
        _=>String::new(),
    };
    let rarity=rarity_name(item.rarity);
    let name=instance.map(|item|gear_name(saved,item.id)).unwrap_or_else(||proper_name(&item.name));
    let price=if item.buy_price>0 {format!("Buys at {} · sells at {} col",item.buy_price,item.sell_price)} else {"Not sold by vendors".into()};
    let mut card=format!("<span class=\"pill p-item\" tabindex=\"0\" data-rarity=\"{rarity}\">{}<span class=\"card\"><span class=\"t\">{}</span><span class=\"s\">{} · {kind}</span>",escape(&name),escape(&name),proper_name(rarity));
    if !detail.is_empty() {write!(card,"<span class=\"r\">{}</span>",escape(&detail)).expect("string write");}
    if let Some(instance)=instance {
        write!(card,"<span class=\"r\">Durability {} / {}</span>",instance.durability,item.durability).expect("string write");
    }
    write!(card,"<span class=\"r\">{}</span></span></span>",escape(&price)).expect("string write");card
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
    beginnings.add(format!("Across the run, players visited {} different places, and the highest level reached was {}. Their careers at the ending included {}. The opening town remained part of those journeys as players returned between encounters, and experience accumulated at different speeds. Careers could change during a life; the names attached to the final roles are only the last part of that longer history.",visited.len(),highest,if roles.is_empty(){"no settled careers"}else{&roles}),[]);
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
    html(saved,&chapters,ending,&scores,&detections)
}

fn html(saved:&SavedRun,chapters:&[Chapter],ending:&str,scores:&[i64],detections:&[Detection])->String {
    let words=chapters.iter().flat_map(|c|&c.paragraphs).map(|p|p.split_whitespace().count()).sum::<usize>();
    let mut out=String::from("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>A world history</title><style>");
    out.push_str(STYLE);out.push_str(PILLS);out.push_str("</style></head><body><main><header><p class=\"eyebrow\">A single world · A recorded history</p><h1>The lives between<br>the first and last day</h1>");
    write!(out,"<p class=\"dek\">A history of {} players, through day {}.</p><div class=\"facts\"><span>{}</span><span>{} words</span><span>Seed {}</span></div></header><nav aria-label=\"Chapters\">",saved.world.players.len(),saved.world.time.day(),escape(ending),words,saved.meta.seed).expect("string write");
    for (index,chapter) in chapters.iter().enumerate(){write!(out,"<a href=\"#chapter-{index}\">{}</a>",escape(chapter.title)).expect("string write");}out.push_str("<a href=\"#rankings\">XP rankings</a></nav><article>");
    // A completed snapshot gives every repeated mention the same card. Build
    // each card once, including its biography, and reuse the escaped markup.
    let mut pills=BTreeMap::new();
    let standings=Standings::new(saved);
    let biographies=BiographyIndex::with_detections(&saved.world,&saved.content,scores,detections);
    let battles=BattleIndex::new(saved);
    out.push_str("<section id=\"rankings\"><h2>Server XP rankings</h2><p class=\"ranking-note\">Top 10 at the final snapshot, including fallen players. Total XP includes completed levels; ties follow player ID.</p><ol class=\"rankings\">");
    for id in standings.order.iter().take(10) {
        let player=&saved.world.players[id.index()];
        let token=ptok(*id);
        write!(out,"<li>{}<span class=\"standing\">Level {} · {} XP · {}</span></li>",rich(saved,&token,&standings,&biographies,&battles,&mut pills),player.body.level,standings.players[id.index()].xp,if player.is_alive(){"Alive"}else{"Fallen"}).expect("string write");
    }
    out.push_str("</ol></section>");
    let mut seen=BTreeSet::new();
    for (index,chapter) in chapters.iter().enumerate() {
        write!(out,"<section id=\"chapter-{index}\"><p class=\"number\">{:02}</p><h2>{}</h2>",index+1,escape(chapter.title)).expect("string write");
        for paragraph in &chapter.paragraphs {write!(out,"<p>{}</p>",rich(saved,paragraph,&standings,&biographies,&battles,&mut pills)).expect("string write");}
        let ids:BTreeSet<_>=chapter.evidence.iter().copied().collect();
        if !ids.is_empty(){write!(out,"<details><summary>Recorded evidence · {} entries</summary><ol>",ids.len()).expect("string write");
            for id in ids {let event=saved.world.chronicle.iter().find(|event|event.id==id).expect("chapter evidence references a recorded event");
                if seen.insert(id){write!(out,"<li id=\"event-{}\">{}{}</li>",id.0,rich(saved,&event_html(saved,event),&standings,&biographies,&battles,&mut pills),battles.links(&[id])).expect("string write");}
                else{write!(out,"<li><a href=\"#event-{}\">Event {} · day {}</a>{}</li>",id.0,id.0,event.time.day(),battles.links(&[id])).expect("string write");}
            }out.push_str("</ol></details>");
        }out.push_str("</section>");
    }
    out.push_str("</article><footer><p>Written from the recorded world. No invented dialogue or unrecorded motives. Routine activity is omitted; linked evidence remains available above.</p><details><summary>Run provenance</summary><dl>");
    for (label,value) in [("Code",saved.meta.code.as_str()),("Content",saved.meta.content_fingerprint.as_str()),("Final world",saved.meta.final_hash.as_str())] {
        write!(out,"<dt>{label}</dt><dd>{}</dd>",escape(value)).expect("string write");
    }
    out.push_str("</dl><p>This history is a presentation of one saved run, not an MVP acceptance report. Event significance uses the final snapshot's relationships. Historical causal claims above require explicit event links; absent evidence remains unknown.</p></details></footer></main><dialog id=\"player-dialog\" class=\"player-dialog\" aria-labelledby=\"player-heading\"><header class=\"player-dialog-header\"><h2 id=\"player-heading\">Player history</h2><form method=\"dialog\"><button aria-label=\"Close player history\">Close</button></form></header><div class=\"player-profile\"></div></dialog><script type=\"module\">");out.push_str(POPUPS);out.push_str("</script></body></html>");out
}
const STYLE:&str=r#"
:root{color-scheme:light;--ink:#263b39;--muted:#61716a;--paper:#f4f0e5;--accent:#9b4a33}*{box-sizing:border-box}html{scroll-behavior:smooth}body{margin:0;background:var(--paper);color:var(--ink);font:18px/1.8 Georgia,'Times New Roman',serif}main{max-width:1060px;margin:auto;padding:72px 48px 32px}header{border-top:3px solid var(--ink);padding:30px 0 48px}h1{font-size:clamp(38px,6vw,76px);font-weight:normal;line-height:1.08;letter-spacing:-.045em;margin:24px 0}.eyebrow,.facts,.number,nav,summary,footer{font-family:system-ui,sans-serif}.eyebrow{font-size:12px;text-transform:uppercase;letter-spacing:.24em;color:var(--accent)}.dek{font-size:22px;color:var(--muted);margin:24px 0}.facts{display:flex;flex-wrap:wrap;gap:10px;font-size:12px}.facts span{border:1px solid #bcc3b6;padding:3px 12px;border-radius:24px}nav{border-top:1px solid #bcc3b6;border-bottom:1px solid #bcc3b6;padding:18px 0;display:flex;flex-wrap:wrap;gap:7px 20px;font-size:12px}a{color:var(--accent);text-decoration-thickness:1px;text-underline-offset:3px}nav a{text-decoration:none}article{max-width:710px;margin:60px auto}section{margin:0 0 64px;scroll-margin-top:24px}.number{font-size:11px;letter-spacing:.2em;color:var(--accent);margin-bottom:8px}h2{font-size:31px;line-height:1.25;font-weight:normal;margin:8px 0 28px}p{margin:0 0 22px}details{font-size:12px;color:var(--muted);border-top:1px solid #cbd0c2;padding-top:10px;margin-top:24px}summary{cursor:pointer;letter-spacing:.02em}details ol{padding-left:20px;line-height:1.7}details li{padding:5px 0}footer{border-top:1px solid #bcc3b6;padding:30px 0;font-size:12px;line-height:1.7;color:var(--muted)}footer details{margin-top:16px}dl{display:grid;grid-template-columns:90px 1fr;gap:8px}dt{font-weight:bold}dd{margin:0;overflow-wrap:anywhere;font-family:monospace}@media(max-width:600px){main{padding:32px 22px}body{font-size:17px}article{margin-top:40px}h2{font-size:28px}section{margin-bottom:48px}}@media print{main{padding:0}nav,details{display:none}section{break-inside:avoid}body{background:white;font-size:12pt}header{padding-bottom:20px}h1{font-size:34pt}article{max-width:none;margin:24px 0}}
"#;

// The palette and XP tiers are presentation choices, exposed for local styling.
const PILLS:&str=r#"
:root{--xp-0:#87928e;--xp-1:#617b72;--xp-2:#397a67;--xp-3:#376cb0;--xp-4:#8054ba;--rank-1:#be831e;--rank-2:#70869c;--rank-3:#ad6c43;--rarity-poor:#9d9d9d;--rarity-common:#ffffff;--rarity-uncommon:#1eff00;--rarity-rare:#0070dd;--rarity-epic:#a335ee;--rarity-legendary:#ff8000}
.pill{display:inline-block;position:relative;padding:0 10px;border-radius:999px;border:1px solid #bcc3b6;background:#fffdf7;font-family:system-ui,sans-serif;font-size:.8em;line-height:1.9;white-space:nowrap;cursor:default}
.p-player{--player-color:var(--xp-0);color:var(--player-color);border-color:var(--player-color);background:color-mix(in srgb,var(--player-color) 8%,#fffdf7)}
.p-player[data-strength="1"]{--player-color:var(--xp-1)}
.p-player[data-strength="2"]{--player-color:var(--xp-2)}
.p-player[data-strength="3"]{--player-color:var(--xp-3)}
.p-player[data-strength="4"]{--player-color:var(--xp-4);font-weight:600}
.p-player[data-top-ten="true"]{animation:rank-glow 4s ease-in-out infinite}
.p-player[data-rank="1"]{--player-color:var(--rank-1);font-weight:700;animation-duration:2s}
.p-player[data-rank="2"]{--player-color:var(--rank-2);font-weight:600;animation-duration:2.7s}
.p-player[data-rank="3"]{--player-color:var(--rank-3);font-weight:600;animation-duration:3.3s}
.rank{font-size:.8em;letter-spacing:.02em;font-weight:700}
.p-location{border-color:#3f6b5e;background:#e9f0e4}
.p-item,.battle-gear{--item-color:var(--rarity-common);color:var(--item-color);border-color:var(--item-color);background:#202829}
.p-item[data-rarity="poor"],.battle-gear[data-rarity="poor"]{--item-color:var(--rarity-poor)}
.p-item[data-rarity="uncommon"],.battle-gear[data-rarity="uncommon"]{--item-color:var(--rarity-uncommon)}
.p-item[data-rarity="rare"],.battle-gear[data-rarity="rare"]{--item-color:var(--rarity-rare)}
.p-item[data-rarity="epic"],.battle-gear[data-rarity="epic"]{--item-color:var(--rarity-epic)}
.p-item[data-rarity="legendary"],.battle-gear[data-rarity="legendary"]{--item-color:var(--rarity-legendary)}
.p-boss{border-color:#7a1f1f;background:#f7e0e0;color:#5c1515}
.pill > .card{display:none;position:absolute;left:50%;transform:translateX(-50%);bottom:100%;width:300px;max-width:80vw;background:#fffdf7;color:#263b39;border:1px solid #bcc3b6;border-radius:10px;box-shadow:0 8px 30px rgba(38,59,57,.25);padding:10px 12px;font-size:12px;font-weight:400;line-height:1.6;white-space:normal;z-index:5;text-align:left;max-height:calc(100dvh - 24px);overflow:auto;overscroll-behavior:contain}
.pill:not(.p-player):hover > .card,.pill:not(.p-player):focus > .card,.pill:not(.p-player):focus-within > .card{display:block}
.p-player{cursor:pointer}
.pill:focus{outline:2px solid var(--accent);outline-offset:3px}
.pill:focus-within,.pill:hover{z-index:6}
.pill > .card > .t{display:block;font-size:13px;font-weight:bold}
.pill > .card > .s{display:block;color:#61716a}
.pill > .card > .r{display:block;margin-top:2px}
.pill > .card > .h{display:block;margin-top:8px;font-size:11px;font-weight:bold;text-transform:uppercase;letter-spacing:.12em;color:#9b4a33}
.pill > .card > .bio{display:block;max-height:32vh;overflow:auto;margin-top:4px;border-top:1px solid #bcc3b6;padding-top:6px}
.pill > .card > .bio > .b{display:block;margin-bottom:4px}
.card .p-item{margin:2px 0;font-size:11px}
.p-battle{border-color:#9b4a33;background:#f8e8d9;color:#783b29;margin:2px 0;font-size:11px;vertical-align:baseline}
.pill > .battle-card{width:520px;max-height:65vh;overflow:auto;overscroll-behavior:contain}
.battle-gear{padding:1px 5px;border:1px solid var(--item-color);border-radius:4px}
.battle-participants,.battle-steps,.battle-participant,.battle-step{display:block}
.battle-participant{padding:6px 0;border-bottom:1px solid #d7dacf}
.battle-participant > .r{display:block}
.battle-step{padding:5px 0;border-bottom:1px solid #e3e4dc}

.fight-toggle{display:block;margin:8px 0;padding:3px 8px;border:1px solid #bcc3b6;border-radius:5px;background:#f4f0e5;color:var(--ink);font:inherit;cursor:pointer}
.fight-toggle:focus-visible{outline:2px solid var(--accent);outline-offset:2px}
.fight-details{display:block;padding:8px 0;border-bottom:1px solid #d7dacf}
.fight-details[hidden]{display:none}
.fight-details > .r{display:block;margin-top:4px}
.fight-details > .h{display:block;margin-top:8px;font-weight:600}
.battle-round{display:block;margin-top:10px;color:#9b4a33;font-size:11px;font-weight:600;text-transform:uppercase;letter-spacing:.08em}
.p-damage{padding:0 4px;border-color:#b8aaa0;border-style:dashed;background:#fffdf7;color:#783b29;font-size:inherit}
.battle-step .p-damage:is(:hover,:focus-within){display:block;width:100%;white-space:normal}
.battle-step .p-damage > .card{position:static;transform:none;width:100%;max-width:none;max-height:32vh;margin:4px 0;box-shadow:none}

.bio .p-battle{display:block;border-radius:6px;white-space:normal;width:100%;margin-top:4px}
.bio .p-battle > .battle-card{position:static;transform:none;max-width:none;width:100%;max-height:40vh;margin:4px 0;box-shadow:none;font-size:11px}


.player-dialog{width:900px;max-width:94vw;max-height:88dvh;padding:0;border:1px solid #bcc3b6;border-radius:14px;background:#fffdf7;color:var(--ink);box-shadow:0 18px 70px rgba(38,59,57,.35);font:14px/1.7 system-ui,sans-serif;overflow:auto;overscroll-behavior:contain}
.player-dialog::backdrop{background:rgba(25,36,34,.5)}
.player-dialog-header{display:flex;align-items:center;justify-content:space-between;gap:20px;position:sticky;top:0;padding:20px 24px;border-top:0;border-bottom:1px solid #cbd0c2;background:#fffdf7;z-index:8}
.player-dialog-header h2{font:600 24px/1.3 system-ui,sans-serif;letter-spacing:0;margin:0}
.player-dialog-header form{margin:0}
.player-dialog-header button{padding:7px 14px;border:1px solid #bcc3b6;border-radius:6px;background:#f4f0e5;color:var(--ink);font:inherit;cursor:pointer}
.player-dialog-header button:focus-visible{outline:2px solid var(--accent);outline-offset:3px}
.player-profile{display:grid;grid-template-columns:minmax(200px,1fr) minmax(0,2fr);gap:28px;padding:24px}
.profile-summary > .s,.profile-summary > .r,.profile-life > .r{display:block;margin-bottom:6px}
.profile-summary > .s{color:var(--muted)}
.profile-summary > .h,.profile-life > .h{display:block;margin:16px 0 8px;color:var(--accent);font-size:11px;font-weight:700;text-transform:uppercase;letter-spacing:.12em}
.profile-life > .h{margin-top:0}
.profile-life > .bio{display:block;font-size:15px;line-height:1.8}
.profile-life > .bio > .b{display:block;margin-bottom:14px}
.player-profile .p-item{margin:2px 0;font-size:12px}
@media(max-width:700px){.player-profile{grid-template-columns:1fr;padding:18px;gap:20px}.player-dialog-header{padding:16px 18px}.player-dialog-header h2{font-size:21px}}
.rankings{list-style:none;padding:0;font-family:system-ui,sans-serif;display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px 24px}
.rankings li{padding:8px 0;border-bottom:1px solid #cbd0c2}
.standing{display:block;font-size:11px;color:var(--muted);margin-top:4px}
.ranking-note{font-size:14px;color:var(--muted)}
@keyframes rank-glow{0%,100%{box-shadow:0 0 0 1px color-mix(in srgb,var(--player-color) 15%,transparent)}50%{box-shadow:0 0 12px 2px color-mix(in srgb,var(--player-color) 40%,transparent)}}
@media(prefers-reduced-motion:reduce){html{scroll-behavior:auto}.p-player[data-top-ten="true"]{animation:none}}
@media(max-width:600px){.pill > .card{max-width:70vw}.rankings{grid-template-columns:1fr}}
@media print{.player-dialog{display:none}.pill > .card{display:none!important}.p-player[data-top-ten="true"]{animation:none}.p-item{color:#263b39;background:white}.rankings{grid-template-columns:repeat(2,minmax(0,1fr))}}
"#;

// Player histories use one reading dialog; nested battle cards keep their scroll context.
// Floating item and battle cards stay inside the viewport around their trigger.
const POPUPS:&str=r#"
const margin = 12;
const observed = new Set();
let queued = false;
const resize = new ResizeObserver(schedule);
const dialog = document.getElementById('player-dialog');
const profile = dialog.querySelector('.player-profile');
const heading = document.getElementById('player-heading');
let playerTrigger = null;
function openPlayer(pill) {
    const card = pill.querySelector(':scope > .card');
    playerTrigger = pill;
    profile.replaceChildren(...Array.from(card.children, node => node.cloneNode(true)));
    const name = profile.querySelector('.profile-summary > .t');
    heading.textContent = name.textContent;
    name.remove();
    dialog.showModal();
    dialog.scrollTop = 0;
}
document.addEventListener('click', event => {
    const pill = event.target.closest('.p-player');
    if (pill) { openPlayer(pill); return; }
    const toggle = event.target.closest('.fight-toggle');
    if (toggle) {
        const details = toggle.nextElementSibling;
        details.hidden = !details.hidden;
        toggle.setAttribute('aria-expanded', String(!details.hidden));
        toggle.textContent = details.hidden ? 'Fight details' : 'Hide fight details';
        schedule();
    }
});
document.addEventListener('keydown', event => {
    if ((event.key === 'Enter' || event.key === ' ') && event.target.matches('.p-player')) {
        event.preventDefault();
        openPlayer(event.target);
    }
});
dialog.addEventListener('click', event => {
    if (event.target !== dialog) return;
    const box = dialog.getBoundingClientRect();
    if (event.clientX < box.left || event.clientX > box.right || event.clientY < box.top || event.clientY > box.bottom) dialog.close();
});
dialog.addEventListener('close', () => {
    const trigger = playerTrigger;
    playerTrigger = null;
    profile.replaceChildren();
    if (trigger?.isConnected) trigger.focus({ preventScroll: true });
});
function schedule() {
    if (queued) return;
    queued = true;
    requestAnimationFrame(placeCards);
}
function placeCards() {
    queued = false;
    const width = document.documentElement.clientWidth;
    const height = window.innerHeight;
    const visible = new Set();
    for (const pill of document.querySelectorAll('.pill:not(.p-player):hover, .pill:not(.p-player):focus-within')) {
        const card = pill.querySelector(':scope > .card');
        if (!card) continue;
        const style = getComputedStyle(card);
        if (style.display === 'none') continue;
        visible.add(card);
        if (style.position === 'static') continue;
        card.style.position = 'fixed';
        card.style.transform = 'none';
        card.style.bottom = 'auto';
        card.style.maxWidth = `${Math.max(0, width - margin * 2)}px`;
        const anchor = pill.getBoundingClientRect();
        const box = card.getBoundingClientRect();
        const naturalHeight = Math.min(card.scrollHeight + box.height - card.clientHeight, height - margin * 2);
        const above = Math.max(0, anchor.top - margin);
        const below = Math.max(0, height - anchor.bottom - margin);
        const useAbove = naturalHeight <= above || (naturalHeight > below && above > below);
        const room = Math.min(Math.max(0, height - margin * 2), useAbove ? above : below);
        card.style.maxHeight = `${Math.max(0, room)}px`;
        const placed = card.getBoundingClientRect();
        const left = Math.max(margin, Math.min(anchor.left + (anchor.width - placed.width) / 2, width - margin - placed.width));
        const top = Math.max(margin, Math.min(useAbove ? anchor.top - placed.height : anchor.bottom, height - margin - placed.height));
        card.style.left = `${left}px`;
        card.style.top = `${top}px`;
    }
    for (const card of observed) {
        if (!visible.has(card)) { resize.unobserve(card); observed.delete(card); }
    }
    for (const card of visible) {
        if (!observed.has(card)) { resize.observe(card); observed.add(card); }
    }
}
document.addEventListener('pointerover', schedule);
document.addEventListener('focusin', schedule);
document.addEventListener('focusout', schedule);
window.addEventListener('resize', schedule);
window.addEventListener('scroll', schedule, { capture: true, passive: true });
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
    fn recorded_battle(saved:&SavedRun,events:Vec<EventId>)->BattleRecord {
        use a2_base::{Permille,ids::{BattleId,EpisodeId,MonsterId}};
        use a2_sim::state::{BattleHit,BattleParticipant};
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
    #[test]
    fn fatal_battle_cards_use_recorded_state_and_preserve_order_and_escaping() {
        let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
        saved.content.names[saved.world.players[0].name.index()]="<fighter & friend>".into();
        saved.content.monsters[0].name="<enemy & teeth>".into();
        let weapon=saved.world.players[0].weapon.unwrap();let kind=saved.world.items[weapon.index()].kind;
        saved.content.items[kind.index()].name="<old & blade>".into();saved.content.items[kind.index()].rarity=a2_content::ItemRarity::Rare;
        saved.world.battles.push(recorded_battle(&saved,vec![death]));
        saved.world.items[weapon.index()].plus=0;saved.world.items[weapon.index()].durability=2;
        let html=render(&saved);
        assert!(html.contains("Fatal battle"));assert!(html.contains("Level 7 · HP 31 / 80 · fatigue 613"));
        assert!(html.contains("Attack 37 · defense 19 · combat 450‰ · searching 120‰"));
        assert!(html.contains("&lt;old &amp; Blade&gt; +3</span> · durability 17 · attack 22"));
        assert!(html.contains("&lt;enemy &amp; Teeth&gt; ×2 · level 5 · 91 HP each"));
        assert!(html.contains("&lt;fighter &amp; friend&gt;"));assert!(!html.contains("<fighter & friend>"));
        let index=BattleIndex::new(&saved);let card=index.links(&[death]);
        let log=card.split("<span class=\"battle-steps\" role=\"list\">").nth(1).unwrap();
        let hit=log.find("11 damage<span").unwrap();let heal=log.find("restoring 13 HP.").unwrap();
        let fatal=log.find("40 damage<span").unwrap();let died=log.find("fell.").unwrap();
        assert!(hit<heal&&heal<fatal&&fatal<died);assert!(card.contains("Result</span><span class=\"r\">Defeated"));
        assert!(html.contains("data-battle=\"0\" aria-label=\"Fatal battle details\""));
        assert!(html.contains(".bio .p-battle > .battle-card{position:static"));
        assert!(html.contains(".pill:not(.p-player):focus-within > .card"));
        assert!(!card.contains("surprise bonus"));
    }
    #[test]
    fn combat_prose_hides_starting_stats_and_damage_math_until_inspected() {
        let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
        saved.content.names[saved.world.players[0].name.index()]="<fighter>".into();
        let battle=recorded_battle(&saved,vec![death]);let card=battle_pill(&saved,&battle);
        let details=card.split("<span class=\"fight-details\" hidden>").nth(1).unwrap().split("<span class=\"battle-steps\"").next().unwrap();
        assert!(details.contains("Level 7 · HP 31 / 80 · fatigue 613"));
        assert!(details.contains("Attack 37 · defense 19"));
        assert!(card.contains("aria-expanded=\"false\">Fight details</button>"));
        let log=card.split("<span class=\"battle-steps\" role=\"list\">").nth(1).unwrap();
        assert!(log.contains("hit &lt;fighter&gt; for <span class=\"pill p-damage\""));
        assert!(log.contains("&lt;fighter&gt; drank"));assert!(log.contains("restoring 13 HP."));assert!(log.contains("&lt;fighter&gt; fell."));
        assert!(!log.contains("Exchange"));assert!(!log.contains("recorded event #"));
        let BattleStep::Hit(hit)=&battle.steps[2]else{panic!("fixture has a fatal hit")};
        let damage=battle_damage_pill(hit);
        assert!(damage.contains("40 damage<span class=\"card damage-card\">"));
        assert!(damage.contains("Rolled damage 40 · applied 33 · overkill 7"));
        assert!(damage.contains("HP 33 → 0"));
        assert!(damage.contains("max(floor(base × 1000 / 1000), 1)"));
        assert!(damage.contains("floor(variance result × 1000 / 1000)"));
        assert!(card.contains("tabindex=\"0\" aria-label=\"40 damage, inspect calculation\""));
    }
    #[test]
    fn boss_damage_details_use_the_recorded_attack_cap() {
        let hit=BattleHit {exchange:1,phase:Some(1),attacker:BattleCombatant::Player(PlayerId(0)),target:BattleCombatant::Boss,attack:118,defense:0,variance:1000,multiplier:1000,surprise:false,damage:10,hp_before:10,hp_after:0};
        let card=battle_damage_pill(&hit);
        assert!(card.contains("min(attack 118, remaining HP 10) = 10 damage"));
        assert!(card.contains("Resolved damage 10 · applied 10 · overkill 0"));
        assert!(!card.contains("Base: max"));
    }
    #[test]
    fn a_linked_hunting_retreat_preserves_the_battle_victory() {
        let mut saved=fixture();let death=event(&mut saved,"death",vec![PlayerId(0)],100);
        let retreat=event(&mut saved,"retreated",vec![PlayerId(0),PlayerId(1)],100);
        saved.world.players[0].life=a2_sim::state::Life::Dead {at:SimTime(100),event:death};
        let mut battle=recorded_battle(&saved,vec![death]);battle.result=BattleResult::Won;
        let mut survivor=battle.participants[0].clone();survivor.player=PlayerId(1);battle.participants.push(survivor);
        let note="Hunting ended with a retreat after this victory.";
        assert!(!battle_pill(&saved,&battle).contains(note),"an unrelated retreat cannot explain this battle");
        battle.events.push(retreat);let card=battle_pill(&saved,&battle);
        assert!(card.contains("Result</span><span class=\"r\">Victory</span>"));
        assert!(card.contains(note));
        assert!(!card.contains(&format!("{} retreated",history::player_name(&saved.world,&saved.content,PlayerId(0)))));
        battle.result=BattleResult::Defeated;assert!(!battle_pill(&saved,&battle).contains(note));
    }
    #[test]
    fn battle_links_use_explicit_event_ids_and_deduplicate_each_fight() {
        let mut saved=fixture();saved.world.battles.push(recorded_battle(&saved,vec![EventId(901),EventId(902)]));
        let index=BattleIndex::new(&saved);
        assert_eq!(index.links(&[EventId(901),EventId(902),EventId(901)]).matches("class=\"pill p-battle\"").count(),1);
        assert!(index.links(&[EventId(0)]).is_empty());
        assert!(index.links(&[EventId(902)]).contains("HP 31 → 20"));
    }
    #[test]
    fn boss_and_raid_beats_link_their_phase_records_in_player_lives_and_evidence() {
        use a2_base::{Permille,ids::{PatternId,RaidId}};
        for raid in [None,Some(RaidId(0))] {
            let mut saved=fixture();let attempt=event(&mut saved,"boss-attempt",vec![PlayerId(0)],100);
            let mut battle=recorded_battle(&saved,vec![attempt]);battle.raid=raid;
            battle.enemy=BattleEnemy::Boss {kind:BossId(0),hp:500};battle.result=BattleResult::Retreated;
            battle.steps=vec![BattleStep::Phase {phase:1,pattern:PatternId(0),hp:500,attack:49,targets:2,surprise:true,prepared_pattern:Some(0),prepared_confidence:Some(Permille::new(750))}];
            saved.world.battles.push(battle);let html=render(&saved);
            let label=if raid.is_some(){"Raid battle"}else{"Boss battle"};
            assert!(html.contains(&format!("aria-label=\"{label} details\"")));
            assert!(html.contains("HP 500 · attack 49 · 2 targets · surprised"),"optional fight details retain the phase facts");
            assert!(html.contains("readies"));
            assert!(html.contains(if raid.is_some(){"The raid was caught off guard."}else{"The fighters were caught off guard."}));
            assert!(html.contains("at 750‰ confidence"));
            let player_card=html.split("<span class=\"bio\">").nth(1).unwrap().split("</span></span></span>").next().unwrap();
            assert!(player_card.contains("class=\"pill p-battle\""));
            let evidence=html.split("<li id=\"event-0\">").nth(1).unwrap().split("</li>").next().unwrap();
            assert!(evidence.contains("class=\"pill p-battle\""));
        }
    }
    #[test]
    fn routine_hunts_have_no_battle_details_and_levels_need_no_chronicle_events() {
        let mut saved=fixture();event(&mut saved,"hunt",vec![PlayerId(0)],100);saved.world.players[0].body.level=8;
        let html=render(&saved);
        assert!(!html.contains("class=\"pill p-battle\""));assert!(html.contains("highest level reached was 8"));
        assert!(!html.contains("first level gain"));assert!(!html.contains("latest on day"));
    }
    #[test]
    fn cached_mentions_preserve_escaped_names_and_identical_detail_cards() {
        let mut saved=fixture();saved.content.names[saved.world.players[0].name.index()]="<reader> & friend".into();
        event(&mut saved,"death",vec![PlayerId(0)],100);
        let scores=history::significance_scores(&saved.world,&saved.content);
        let standings=Standings::new(&saved);let biographies=BiographyIndex::new(&saved.world,&saved.content,&scores);
        let battles=BattleIndex::new(&saved);
        let card=pill(&saved,"P0",&standings,&biographies,&battles);let mut cache=BTreeMap::new();
        assert_eq!(rich(&saved,"Before \0P0\0 & after \0P0\0",&standings,&biographies,&battles,&mut cache),format!("Before {card} &amp; after {card}"));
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
        assert!(!html.contains("[intention-change]"));assert!(html.contains("<details>"));
    }
    #[test]
    fn entities_render_with_player_dialog_and_hoverable_detail_cards() {
        let mut saved=fixture();
        event(&mut saved,"death",vec![PlayerId(0)],100);
        let html=render(&saved);
        assert!(html.contains("class=\"pill p-player\""),"players render as pills");
        assert!(html.contains("class=\"pill p-location\""),"locations render as pills");
        assert!(html.contains("Equipment"),"player cards list full equipment");
        assert!(html.contains("Life story"),"player cards carry the biography that the MVP thesis is judged by");
        assert!(html.contains(".pill:not(.p-player):hover > .card"),"item and battle hover reveals their direct detail cards");
        assert!(html.contains("<dialog id=\"player-dialog\""),"player lives have a centered reading dialog");
        assert!(html.contains("role=\"button\" aria-haspopup=\"dialog\""),"player pills expose their click action to keyboard users");
        assert!(html.contains("tabindex=\"0\""),"pills are keyboard-focusable for touch and keyboard users");
        let card=&saved.content.names[saved.world.players[0].name.index()].replace('&',"&amp;").replace('<',"&lt;");
        assert!(html.contains(&format!("<span class=\"t\">{card}</span>")),"player cards carry the escaped name");
        assert_eq!(html.matches("<script").count(),1,"the reading interface stays embedded in the offline report");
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
        assert!(html.contains("<h2>Server XP rankings</h2>"));
        assert!(html.contains("data-player=\"2\" data-rank=\"1\" data-xp=\"101\""));
        assert!(html.contains("Server rank #1 · 101 total XP"));
        assert!(html.contains("Level 2 · 101 XP · Fallen"));
    }
    #[test]
    fn leaderboard_limits_to_ten_and_all_player_mentions_share_the_rank() {
        let mut saved=fixture();
        saved.content.population.count=12;saved.world=World::new(&saved.content,1);saved.world.chronicle.clear();
        for (index,player) in saved.world.players.iter_mut().enumerate() {player.body.xp=u32::try_from(index).unwrap();}
        event(&mut saved,"death",vec![PlayerId(11)],100);
        let html=render(&saved);
        let leaderboard=html.split("<ol class=\"rankings\">").nth(1).unwrap().split("</ol>").next().unwrap();
        assert_eq!(leaderboard.matches("<li>").count(),10);
        assert!(leaderboard.contains("data-player=\"11\" data-rank=\"1\""));
        assert!(!leaderboard.contains("data-player=\"1\""));
        assert!(html.matches("data-player=\"11\" data-rank=\"1\" data-xp=\"11\"").count()>=2);
    }
    #[test]
    fn equipment_pills_keep_authored_rarity_instance_details_and_escaping() {
        let mut saved=fixture();
        let weapon=saved.world.players[0].weapon.unwrap();
        let kind=saved.world.items[weapon.index()].kind;
        saved.content.items[kind.index()].rarity=a2_content::ItemRarity::Epic;
        saved.content.items[kind.index()].name="<forged & blade>".into();
        saved.world.items[weapon.index()].plus=3;saved.world.items[weapon.index()].durability=17;
        let html=render(&saved);
        assert!(html.contains("Weapon: <span class=\"pill p-item\" tabindex=\"0\" data-rarity=\"epic\">"));
        assert!(html.contains("&lt;forged &amp; Blade&gt; +3"));
        assert!(html.contains("Durability 17 /"));
        assert!(!html.contains("<forged & blade>"));
        assert!(html.contains(".pill:not(.p-player):hover > .card,.pill:not(.p-player):focus > .card,.pill:not(.p-player):focus-within > .card"));
        assert!(!html.contains(".pill:hover .card"));
        assert!(html.contains("prefers-reduced-motion:reduce"));
        assert!(html.contains("--rarity-legendary:#ff8000"));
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
