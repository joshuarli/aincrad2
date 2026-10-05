//! Entity mentions and detail sheets for the world history.
//!
//! Prose never embeds detail markup. A mention is a short link; the sheet it
//! opens is rendered once into the page's library and shown by the inspector,
//! however many times the entity is mentioned and however deeply sheets link
//! to one another.
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::fmt::{Display,Write};
use a2_analysis::{biography::BiographyIndex,history};
use a2_analysis::fights;
use a2_base::ids::{BattleId,BossId,EventId,FightId,ItemId,ItemKindId,LocationId,PatternId,PlayerId};
use a2_battle_text::{Reading,Source,Viewpoint};
use a2_sim::bridge::{FightRecord,FightResult};
use a2_sim::state::{BattleCombatant,BattleEquipment,BattleHit,BattleRecord,BattleResult,BattleStep,Life};
use super::{escape,gear_name,grouped,kind,proper_name,rarity_name,readable,Standings};
use crate::storage::SavedRun;

/// Everything the report can open in the inspector.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub(super) enum Ref {Player(PlayerId),Location(LocationId),Boss(BossId),Kind(ItemKindId),Gear(ItemId),Battle(BattleId),Fight(FightId)}
impl Ref {
    pub(super) fn key(self)->String {
        match self {
            Self::Player(id)=>format!("p{}",id.0),Self::Location(id)=>format!("l{}",id.0),Self::Boss(id)=>format!("b{}",id.0),
            Self::Kind(id)=>format!("k{}",id.0),Self::Gear(id)=>format!("g{}",id.0),Self::Battle(id)=>format!("f{}",id.0),Self::Fight(id)=>format!("e{}",id.0),
        }
    }
}

/// Recorded fights reachable from chronicle events: boss attempts first, then kept
/// encounters, each by its place in the run. Event IDs are durable references; their
/// values need not be chronicle slots.
pub(super) struct BattleIndex {by_event:BTreeMap<EventId,Vec<usize>>,targets:Vec<Ref>}
impl BattleIndex {
    pub(super) fn new(saved:&SavedRun)->Self {
        let mut by_event=BTreeMap::<EventId,Vec<usize>>::new();
        let recorded=saved.world.battles.iter().map(|battle|(Ref::Battle(battle.id),&battle.events)).chain(saved.world.fights.iter().map(|fight|(Ref::Fight(fight.id),&fight.events)));
        let mut targets=Vec::new();
        for (index,(target,events)) in recorded.enumerate() {
            targets.push(target);
            for event in events {by_event.entry(*event).or_default().push(index);}
        }
        Self {by_event,targets}
    }
    fn fights(&self,evidence:&[EventId])->BTreeSet<usize> {
        evidence.iter().filter_map(|event|self.by_event.get(event)).flatten().copied().collect()
    }
}

#[derive(Default)]
struct Library {mentions:BTreeMap<Ref,String>,queued:VecDeque<Ref>,sheets:BTreeMap<Ref,String>}
/// `attrs` is trusted markup for the template element, e.g. podium rank styling.
struct Sheet {eyebrow:String,title:String,body:String,attrs:String}

/// A labelled grid of short values. Values are trusted markup: callers escape
/// any text they interpolate.
#[derive(Default)]
struct Facts {rows:String}
impl Facts {
    fn add(mut self,label:&str,value:impl Display)->Self {
        write!(self.rows,"<div><dt>{label}</dt><dd>{value}</dd></div>").expect("string write");self
    }
    fn html(self,class:&str)->String {format!("<dl class=\"facts {class}\">{}</dl>",self.rows)}
}

/// Everything needed to render mentions and sheets from one completed run.
pub(super) struct Ctx<'a> {
    pub(super) saved:&'a SavedRun,pub(super) standings:Standings,
    biographies:BiographyIndex,battles:BattleIndex,library:RefCell<Library>,
}
impl<'a> Ctx<'a> {
    pub(super) fn new(saved:&'a SavedRun,standings:Standings,biographies:BiographyIndex)->Self {
        Self {saved,standings,biographies,battles:BattleIndex::new(saved),library:RefCell::default()}
    }

    /// The inline link for an entity; its sheet joins the library the first time it is requested.
    pub(super) fn mention(&self,target:Ref)->String {
        if let Some(html)=self.library.borrow().mentions.get(&target) {return html.clone();}
        let html=self.render_mention(target);
        let mut library=self.library.borrow_mut();
        library.mentions.insert(target,html.clone());library.queued.push_back(target);
        html
    }
    /// Chips for the recorded fights behind some evidence. `shown` lets a
    /// caller list each fight once across several passages.
    pub(super) fn fights(&self,evidence:&[EventId],shown:&mut BTreeSet<usize>)->String {
        let chips:String=self.battles.fights(evidence).into_iter().filter(|index|shown.insert(*index))
            .map(|index|self.mention(self.battles.targets[index])).collect();
        if chips.is_empty() {String::new()} else {format!("<span class=\"fights\">{chips}</span>")}
    }
    /// Every sheet reachable from what was mentioned so far, as inert templates.
    pub(super) fn library(&self)->String {
        loop {
            let next=self.library.borrow_mut().queued.pop_front();
            let Some(target)=next else {break;};
            let sheet=self.sheet(target);
            let html=format!("<template data-sheet=\"{}\" data-eyebrow=\"{}\" data-title=\"{}\"{}>{}</template>",target.key(),escape(&sheet.eyebrow),escape(&sheet.title),sheet.attrs,sheet.body);
            self.library.borrow_mut().sheets.insert(target,html);
        }
        self.library.borrow().sheets.values().map(String::as_str).collect()
    }

    fn render_mention(&self,target:Ref)->String {
        let saved=self.saved;let key=target.key();
        let link=|kind:&str,extra:&str,label:&str,tip:&str|format!("<a class=\"ref\" href=\"#{key}\" data-ref=\"{key}\" data-kind=\"{kind}\"{extra} data-tip=\"{}\">{}</a>",escape(tip),escape(label));
        match target {
            Ref::Player(id)=>{
                let player=&saved.world.players[id.index()];let standing=self.standings.players[id.index()];
                link("player",&format!(" data-tier=\"{}\"{}",standing.strength,rank_attrs(standing.rank)),history::player_name(&saved.world,&saved.content,id),&format!("#{} · {}",standing.rank,self.life_line(player)))
            },
            Ref::Location(id)=>{
                let place=&saved.content.locations[id.index()];
                link("location","",&proper_name(&place.name),&format!("{} · {} · {}",location_kind(place.kind),if place.safe {"safe haven"} else {"dangerous ground"},level_band(place)))
            },
            Ref::Boss(id)=>{
                let boss=&saved.content.bosses[id.index()];
                link("boss","",&proper_name(&boss.name),&format!("Floor boss · {} phases",boss.phases.len()))
            },
            Ref::Kind(id)=>{
                let item=&saved.content.items[id.index()];
                link("item",&format!(" data-rarity=\"{}\"",rarity_name(item.rarity)),&proper_name(&item.name),&format!("{} {}",proper_name(rarity_name(item.rarity)),item_kind_name(item.kind)))
            },
            Ref::Gear(id)=>{
                let instance=&saved.world.items[id.index()];let item=&saved.content.items[instance.kind.index()];
                link("item",&format!(" data-rarity=\"{}\"",rarity_name(item.rarity)),&gear_name(saved,id),&format!("{} {} · durability {} / {}",proper_name(rarity_name(item.rarity)),item_kind_name(item.kind),instance.durability,item.durability))
            },
            Ref::Battle(id)=>{
                let battle=self.battle(id);let (result,result_key)=result_name(battle.result);
                format!("<a class=\"chip\" href=\"#{key}\" data-ref=\"{key}\" data-kind=\"battle\" data-result=\"{result_key}\" data-tip=\"{}\">{} · {}</a>",
                    escape(&format!("Day {} · {} · {} vs {}",battle.time.day(),proper_name(&saved.content.locations[battle.location.index()].name),fighters(battle.participants.len()),self.enemy_name(battle))),battle_label(battle),result)
            },
            Ref::Fight(id)=>{
                let fight=self.fight(id);let (result,result_key)=fight_result_name(fight.result);
                format!("<a class=\"chip\" href=\"#{key}\" data-ref=\"{key}\" data-kind=\"battle\" data-result=\"{result_key}\" data-tip=\"{}\">{} · {}</a>",
                    escape(&format!("Day {} · {} · {} vs {}",fight.time.day(),proper_name(&saved.content.locations[fight.location.index()].name),fighters(fight.players.len()),self.fight_enemy(fight))),fight_label(saved,fight),result)
            },
        }
    }

    fn sheet(&self,target:Ref)->Sheet {
        let saved=self.saved;
        match target {
            Ref::Player(id)=>self.player_sheet(id),
            Ref::Location(id)=>{
                let place=&saved.content.locations[id.index()];
                let visitors=saved.world.players.iter().filter(|p|p.visited.contains(&id)).count();
                Sheet {eyebrow:location_kind(place.kind).into(),title:proper_name(&place.name),body:Facts::default()
                    .add("Ground",if place.safe {"Safe haven"} else {"Dangerous ground"}).add("Levels",level_band(place))
                    .add("Visited by",format!("{} of {} players",visitors,saved.world.players.len())).html(""),attrs:String::new()}
            },
            Ref::Boss(id)=>{
                let boss=&saved.content.bosses[id.index()];
                Sheet {eyebrow:"Floor boss".into(),title:proper_name(&boss.name),body:Facts::default()
                    .add("Lair",self.mention(Ref::Location(boss.location))).add("Phases",boss.phases.len()).add("Advised power",boss.recommended_power).html(""),attrs:String::new()}
            },
            Ref::Kind(id)=>self.item_sheet(id,None),
            Ref::Gear(id)=>{let instance=&saved.world.items[id.index()];self.item_sheet(instance.kind,Some(id))},
            Ref::Battle(id)=>self.battle_sheet(self.battle(id)),
            Ref::Fight(id)=>self.fight_sheet(self.fight(id)),
        }
    }

    fn fight(&self,id:FightId)->&'a FightRecord {
        self.saved.world.fights.iter().find(|fight|fight.id==id).expect("a mentioned fight is kept")
    }
    fn fight_enemy(&self,fight:&FightRecord)->String {
        format!("{} ×{}",proper_name(&self.saved.content.monsters[fight.monster.index()].name),fight.count)
    }
    /// An encounter the run kept: who went in and as what, then the fight itself, told
    /// from the record by resolving it again.
    fn fight_sheet(&self,fight:&FightRecord)->Sheet {
        let saved=self.saved;let (result,result_key)=fight_result_name(fight.result);let pack=&saved.battle;
        let mut body=format!("<p class=\"lede\"><span class=\"badge\" data-result=\"{result_key}\">{result}</span>Day {} at {}. {} faced {}.</p>",
            fight.time.day(),self.mention(Ref::Location(fight.location)),fighters_sentence(fight.players.len()),escape(&self.fight_enemy(fight)));
        if fight.result==FightResult::Won&&saved.world.chronicle.iter().any(|event|fight.events.contains(&event.id)&&kind(saved,event)=="retreated") {
            body.push_str("<p class=\"empty\">Hunting ended with a retreat after this victory.</p>");
        }
        body.push_str("<h3>Fighters</h3><ul class=\"roster\">");
        for (player,combatant) in fight.players.iter().zip(&fight.setup.combatants) {
            let share=|gauge|combatant.start_shares.iter().find(|(known,_)|*known==gauge).map_or(1000,|(_,share)|*share);
            let carried=combatant.equipment.iter().map(|equipped|{
                let name=equipped.provenance.checked_sub(1).and_then(|item|saved.world.items.get(item as usize)).map_or_else(||pack.equipment[equipped.equipment.index()].name.replace('-'," "),|item|proper_name(&saved.content.items[item.kind.index()].name));
                format!("{} ({} of {})",escape(&name),equipped.integrity,pack.equipment[equipped.equipment.index()].integrity)
            }).collect::<Vec<_>>();
            let facts=Facts::default().add("Carried",if carried.is_empty() {"nothing".to_owned()} else {carried.join(" · ")})
                .add("Draughts",combatant.consumables.iter().map(|(_,count)|u32::from(*count)).sum::<u32>())
                .add("Drinks",format!("below {}‰",combatant.potion_below)).add("Leaves",format!("below {}‰",combatant.retreat_below))
                .add("Old wounds",combatant.injuries.len()).html("compact");
            let strength=u32::try_from(share(pack.core.vitality)).expect("a share is not negative");
            write!(body,"<li><details class=\"fighter\"><summary><span class=\"who\">{}</span>{}<span class=\"hpn\">{strength}‰ strength</span></summary>{facts}</details></li>",
                self.mention(Ref::Player(*player)),hp_bar(strength,strength,1000,"Strength on entering")).expect("string write");
        }
        body.push_str("</ul>");
        let outcome=fights::replay(pack,fight);let dossier=fights::dossier(&saved.world,&saved.content,fight);
        let reading=Reading::new(Source {pack,text:&saved.text,setup:&fight.setup,dossier:&dossier,log:&outcome.log,trace:outcome.trace.as_ref()});
        body.push_str(&a2_battle_text::sheet::sheet(&reading,Viewpoint::Omniscient));
        Sheet {eyebrow:format!("{} · day {}",fight_label(saved,fight),fight.time.day()),title:format!("{} against {}",fight_label(saved,fight),self.fight_enemy(fight)),body,attrs:String::new()}
    }

    fn battle(&self,id:BattleId)->&'a BattleRecord {
        self.saved.world.battles.iter().find(|battle|battle.id==id).expect("a mentioned battle is recorded")
    }
    fn life_line(&self,player:&a2_sim::state::Player)->String {
        let career=player.mind.career.as_ref().map(|c|readable(&c.name)).unwrap_or_else(||"no settled profession".into());
        match player.life {
            Life::Alive=>format!("Alive · level {} · {}{}",player.body.level,career,if player.is_beta {" · beta tester"} else {""}),
            Life::Dead {at,..}=>format!("Died day {} · {}{}",at.day(),career,if player.is_beta {" · beta tester"} else {""}),
        }
    }

    fn player_sheet(&self,id:PlayerId)->Sheet {
        let saved=self.saved;let player=&saved.world.players[id.index()];
        let standing=self.standings.players[id.index()];
        let known=player.relations.iter().filter(|edge|edge.familiarity.get()>0).count();
        let mut facts=Facts::default().add("Server rank",format!("#{}",standing.rank)).add("Total XP",grouped(standing.xp)).add("Level",player.body.level);
        facts=match player.life {
            Life::Alive=>facts.add("Wallet",format!("{} col",player.wallet)).add("Location",self.mention(Ref::Location(player.body.location))).add("Knows",format!("{known} players")),
            Life::Dead {at,..}=>facts.add("Held",format!("{} col",player.wallet)).add("Died",format!("Day {}",at.day())).add("Knew",format!("{known} players")),
        };
        let mut body=format!("<p class=\"lede\">{}</p>{}<h3>Life story</h3>",escape(&self.life_line(player)),facts.html(""));
        let life=self.biographies.lines(id);
        if life.is_empty() {
            body.push_str("<p class=\"empty\">No major turning points recorded.</p>");
        } else {
            body.push_str("<ol class=\"story\">");
            for line in life {
                let days=if line.from.day()==line.to.day() {format!("Day {}",line.from.day())} else {format!("Days {}–{}",line.from.day(),line.to.day())};
                write!(body,"<li><span class=\"day\">{days}</span>{}{}</li>",escape(&line.text),self.fights(&line.evidence,&mut BTreeSet::new())).expect("string write");
            }
            body.push_str("</ol>");
        }
        let slot=|name:&str,item:Option<ItemId>|format!("<li><span class=\"slot\">{name}</span><span>{}</span></li>",item.map(|item|self.mention(Ref::Gear(item))).unwrap_or_else(||"none".into()));
        write!(body,"<h3>Equipment</h3><ul class=\"gearlist\">{}{}",slot("Weapon",player.weapon),slot("Armor",player.armor)).expect("string write");
        for item in player.unique_items.iter().filter(|item|Some(**item)!=player.weapon&&Some(**item)!=player.armor) {
            write!(body,"<li><span class=\"slot\">Carried</span><span>{}</span></li>",self.mention(Ref::Gear(*item))).expect("string write");
        }
        body.push_str("</ul><h3>Pack</h3>");
        if player.inventory.is_empty() {
            body.push_str("<p class=\"empty\">Empty.</p>");
        } else {
            body.push_str("<ul class=\"gearlist\">");
            for (item,quantity) in &player.inventory {write!(body,"<li><span>{}</span><span class=\"slot\">×{quantity}</span></li>",self.mention(Ref::Kind(*item))).expect("string write");}
            body.push_str("</ul>");
        }
        Sheet {eyebrow:format!("Player · rank #{}",standing.rank),title:history::player_name(&saved.world,&saved.content,id).to_owned(),body,attrs:rank_attrs(standing.rank)}
    }

    fn item_sheet(&self,id:ItemKindId,instance:Option<ItemId>)->Sheet {
        let saved=self.saved;let item=&saved.content.items[id.index()];
        let mut facts=Facts::default();
        facts=match item.kind {
            a2_content::ItemKind::Weapon=>facts.add("Attack",item.attack).add("Per plus",format!("+{}",item.per_plus)).add("Max plus",format!("+{}",item.max_plus)),
            a2_content::ItemKind::Armor=>facts.add("Defense",item.defense),
            a2_content::ItemKind::Consumable=>facts.add("Restores",format!("{} HP",saved.content.tuning.potion_heal)),
            _=>facts,
        };
        if let Some(instance) = instance {
            let held=&saved.world.items[instance.index()];
            facts=facts.add("Upgrade",format!("+{}",held.plus)).add("Durability",format!("{} / {}",held.durability,item.durability));
        }
        facts=facts.add("Vendor",if item.buy_price>0 {format!("Buys at {} · sells at {} col",item.buy_price,item.sell_price)} else {"Not sold by vendors".into()});
        Sheet {eyebrow:format!("{} {}",proper_name(rarity_name(item.rarity)),item_kind_name(item.kind)),
            title:instance.map(|instance|gear_name(saved,instance)).unwrap_or_else(||proper_name(&item.name)),body:facts.html("wide"),attrs:String::new()}
    }

    fn enemy_name(&self,battle:&BattleRecord)->String {proper_name(&self.saved.content.bosses[battle.boss.index()].name)}
    fn combatant_name(&self,battle:&BattleRecord,combatant:&BattleCombatant)->String {
        match combatant {
            BattleCombatant::Player(id)=>history::player_name(&self.saved.world,&self.saved.content,*id).to_owned(),
            BattleCombatant::Boss=>self.enemy_name(battle),
        }
    }
    fn combatant(&self,battle:&BattleRecord,combatant:&BattleCombatant)->String {
        match combatant {
            BattleCombatant::Player(id)=>self.mention(Ref::Player(*id)),
            other=>escape(&self.combatant_name(battle,other)),
        }
    }

    /// Legacy: a boss attempt as the exchange resolver recorded it.
    fn battle_sheet(&self,battle:&BattleRecord)->Sheet {
        let saved=self.saved;let (result,result_key)=result_name(battle.result);
        let enemy=self.mention(Ref::Boss(battle.boss));
        let mut body=format!("<p class=\"lede\"><span class=\"badge\" data-result=\"{result_key}\">{result}</span>Day {} at {}. {} faced {}.</p>",
            battle.time.day(),self.mention(Ref::Location(battle.location)),fighters_sentence(battle.participants.len()),enemy);
        if battle.result==BattleResult::Won&&saved.world.chronicle.iter().any(|event|battle.events.contains(&event.id)&&kind(saved,event)=="retreated") {
            body.push_str("<p class=\"empty\">Hunting ended with a retreat after this victory.</p>");
        }

        body.push_str("<h3>Fighters</h3><ul class=\"roster\">");
        for participant in &battle.participants {
            let facts=Facts::default().add("Attack",participant.attack).add("Defense",participant.defense)
                .add("Combat",format!("{}‰",participant.combat_proficiency)).add("Searching",format!("{}‰",participant.searching_proficiency))
                .add("Fatigue",participant.fatigue)
                .add("Potions",format!("{} · drinks below {}‰ HP",participant.potion_count,participant.potion_below.get()))
                .add("Retreats",format!("below {}‰ HP",participant.retreat_below.get())).html("compact");
            let gear=Facts::default().add("Weapon",self.equipment(participant.weapon.as_ref())).add("Armor",self.equipment(participant.armor.as_ref())).html("wide");
            write!(body,"<li><details class=\"fighter\"><summary><span class=\"who\">{}</span><span class=\"meta\">Level {}</span>{}<span class=\"hpn\">HP {} / {}</span></summary>{}</details></li>",
                self.mention(Ref::Player(participant.player)),participant.level,hp_bar(participant.hp,participant.hp,participant.hp_max,"Starting HP"),participant.hp,participant.hp_max,facts+&gear).expect("string write");
        }
        body.push_str("</ul><h3>Enemy</h3><div class=\"enemy\">");
        write!(body,"<div class=\"who-row\">{enemy}</div>{}",Facts::default().add("Initial HP",battle.boss_hp).html("compact")).expect("string write");
        body.push_str("</div><h3>Combat log</h3><div class=\"log\">");

        enum Block {Phase(String),Round {title:String,steps:Vec<String>}}
        fn push_step(blocks:&mut Vec<Block>,step:String) {
            match blocks.last_mut() {
                Some(Block::Round {steps,..})=>steps.push(step),
                _=>blocks.push(Block::Round {title:"Between rounds".into(),steps:vec![step]}),
            }
        }
        let mut blocks=Vec::new();let mut round=None;
        // The boss pattern and health pool in force name its blows and size its health bar.
        let mut phase_in_force=None;let mut armed=BTreeSet::new();
        for step in &battle.steps {
            match step {
                BattleStep::Phase {phase,pattern,hp,attack,targets,surprise,prepared_pattern,prepared_confidence}=>{
                    round=None;phase_in_force=Some((*pattern,*hp));
                    let pattern_name=proper_name(&saved.content.patterns[pattern.index()].name);
                    let caught=if *surprise {if battle.raid.is_some() {" The raid was caught off guard."} else {" The fighters were caught off guard."}} else {""};
                    let briefing=format!("briefing: {}{}",prepared_pattern.map(|value|self.pattern_name(value)).unwrap_or_else(||"no known pattern".into()),prepared_confidence.map(|confidence|format!(" at {}‰ confidence",confidence.get())).unwrap_or_default());
                    blocks.push(Block::Phase(format!("<div class=\"phase\"><h4>Phase {phase} · {}</h4><p>{}</p><p class=\"meta\">{}</p></div>",escape(&pattern_name),escape(caught.trim_start()),
                        escape(&format!("HP {hp} · attack {attack} · {targets} target{} · {} · {briefing}",if *targets==1 {""} else {"s"},if *surprise {"surprised"} else {"prepared"})))));
                },
                BattleStep::Hit(hit)=>{
                    let current=(hit.phase,hit.exchange);
                    if round!=Some(current) {
                        blocks.push(Block::Round {title:if hit.exchange==0 {"Opening attack".into()} else {format!("Round {}",hit.exchange)},steps:vec![]});round=Some(current);
                    }
                    // A fighter's weapon is named once, with their first blow.
                    let reveal_weapon=matches!(hit.attacker,BattleCombatant::Player(id) if armed.insert(id));
                    push_step(&mut blocks,self.hit_step(battle,hit,Blow {phase:phase_in_force,reveal_weapon}));
                },
                BattleStep::Potion {player,item,healed,hp_before,hp_after}=>{
                    let max=battle.participants.iter().find(|p|p.player==*player).expect("a healed player is a participant").hp_max;
                    push_step(&mut blocks,format!("<div class=\"beat\" data-kind=\"heal\"><span class=\"line\">{} drank {}.</span><span class=\"dmg\"><span class=\"sr\">restored </span>+{healed}</span>{}<span class=\"hpn\">HP {hp_before} → {hp_after}</span></div>",
                        self.mention(Ref::Player(*player)),escape(&proper_name(&saved.content.items[item.index()].name)),hp_bar(*hp_after,*hp_after,max,&format!("HP {hp_before} to {hp_after} of {max}"))));
                },
                BattleStep::Death {player,..}=>push_step(&mut blocks,format!("<div class=\"beat\" data-kind=\"fall\"><span class=\"line\">{} fell.</span></div>",self.mention(Ref::Player(*player)))),
            }
        }
        for block in blocks {
            match block {
                Block::Phase(html)=>body.push_str(&html),
                Block::Round {title,steps}=>{
                    write!(body,"<section class=\"round\"><h4>{title}</h4><ol class=\"steps\">").expect("string write");
                    for step in steps {write!(body,"<li>{step}</li>").expect("string write");}
                    body.push_str("</ol></section>");
                },
            }
        }
        body.push_str("</div>");
        Sheet {eyebrow:format!("{} · day {}",battle_label(battle),battle.time.day()),title:format!("{} against {}",battle_label(battle),self.enemy_name(battle)),body,attrs:String::new()}
    }

    fn hit_step(&self,battle:&BattleRecord,hit:&BattleHit,blow:Blow)->String {
        let boss_hit=matches!((hit.attacker,hit.target),(BattleCombatant::Player(_),BattleCombatant::Boss));
        let taken=matches!(hit.target,BattleCombatant::Player(_));
        let max=match hit.target {
            BattleCombatant::Player(id)=>battle.participants.iter().find(|p|p.player==id).expect("a struck player is a participant").hp_max,
            // A boss is fought one health pool at a time; each phase starts full.
            BattleCombatant::Boss=>blow.phase.map_or(battle.boss_hp,|(_,pool)|pool).max(hit.hp_before),
        };
        let verb=if hit.hp_after==0 {"struck down"} else {"struck"};
        let weapon=match (blow.reveal_weapon,hit.attacker) {
            (true,BattleCombatant::Player(id))=>battle.participants.iter().find(|p|p.player==id).and_then(|p|p.weapon.as_ref()).map(|weapon|format!(" with {}",self.gear_label(weapon))).unwrap_or_default(),
            _=>String::new(),
        };
        let applied=hit.hp_before.saturating_sub(hit.hp_after);
        let formula=if boss_hit {
            vec![format!("min(attack {}, remaining HP {}) = {} damage. No defense or variance applies.",hit.attack,hit.hp_before,hit.damage)]
        } else {
            vec![format!("Base: max(attack {} − defense {}, 1).",hit.attack,hit.defense),
                format!("Variance: max(floor(base × {} / 1000), 1).",hit.variance),
                format!("Bonus: floor(variance result × {} / 1000).",hit.multiplier)]
        };
        let facts=Facts::default().add(if boss_hit {"Resolved damage"} else {"Rolled damage"},hit.damage)
            .add("Applied",format!("min({}, HP {}) = {applied}",hit.damage,hit.hp_before)).add("Overkill",hit.damage.saturating_sub(applied))
            .add("Target HP",format!("{} → {}",hit.hp_before,hit.hp_after)).html("");
        let target=self.combatant_name(battle,&hit.target);
        format!("<details class=\"hit\" data-direction=\"{}\"><summary><span class=\"line\">{} {} {}{}{}</span><span class=\"dmg\"><span class=\"sr\">damage </span>−{}</span>{}<span class=\"hpn\">HP {} → {}</span></summary><div class=\"calc\"><ol>{}</ol>{facts}{}</div></details>",
            if taken {"taken"} else {"dealt"},self.combatant(battle,&hit.attacker),verb,self.combatant(battle,&hit.target),weapon,if hit.surprise {"<span class=\"tag\">surprise</span>"} else {""},hit.damage,
            hp_bar(hit.hp_before,hit.hp_after,max,&format!("{target}: HP {} to {} of {max}",hit.hp_before,hit.hp_after)),hit.hp_before,hit.hp_after,
            formula.iter().map(|line|format!("<li>{}</li>",escape(line))).collect::<String>(),
            if hit.surprise {"<p class=\"surprise\">The attack caught its target off guard.</p>"} else {""})
    }
    fn pattern_name(&self,value:i32)->String {
        usize::try_from(value).ok().and_then(|index|self.saved.content.patterns.get(index)).map(|pattern|proper_name(&pattern.name)).unwrap_or_else(||format!("unrecognized pattern {value}"))
    }
    /// A piece of equipment as it stood when the fight began, so upgrades since then do not rewrite it.
    fn gear_label(&self,item:&BattleEquipment)->String {
        let definition=&self.saved.content.items[item.kind.index()];
        format!("<span class=\"gear\" data-rarity=\"{}\">{} +{}</span>",rarity_name(definition.rarity),escape(&proper_name(&definition.name)),item.plus)
    }
    fn equipment(&self,equipment:Option<&BattleEquipment>)->String {
        equipment.map(|item|format!("{} · durability {} · attack {} · defense {}",self.gear_label(item),item.durability,item.attack,item.defense)).unwrap_or_else(||"none".into())
    }
}

/// Podium styling hooks: the top ten carry their rank and the top three a medal.
pub(super) fn rank_attrs(rank:usize)->String {
    let medal=match rank {1=>" data-medal=\"gold\"",2=>" data-medal=\"silver\"",3=>" data-medal=\"bronze\"",_=>""};
    if rank<=10 {format!(" data-rank=\"{rank}\"{medal}")} else {String::new()}
}

/// Context for one blow within its fight.
struct Blow {phase:Option<(PatternId,u32)>,reveal_weapon:bool}

/// Remaining HP over a lighter trace of what the last blow removed.
fn hp_bar(before:u32,after:u32,max:u32,label:&str)->String {
    let pct=|value:u32|(u64::from(value)*100/u64::from(max.max(1))).min(100);
    format!("<span class=\"hp\" style=\"--before:{};--after:{}\" role=\"img\" aria-label=\"{}\"></span>",pct(before),pct(after),escape(label))
}
fn fighters(count:usize)->String {format!("{count} fighter{}",if count==1 {""} else {"s"})}
fn fighters_sentence(count:usize)->String {if count==1 {"One fighter".into()} else {format!("{count} fighters")}}
fn battle_label(battle:&BattleRecord)->&'static str {if battle.raid.is_some() {"Raid battle"} else {"Boss battle"}}
/// What made the run keep an encounter: a raid's, one somebody died in, or one that left its mark some other way.
fn fight_label(saved:&SavedRun,fight:&FightRecord)->&'static str {
    if fight.raid.is_some() {"Raid battle"}
    else if saved.world.chronicle.iter().any(|event|fight.events.binary_search(&event.id).is_ok()&&kind(saved,event)=="death") {"Fatal battle"}
    else {"Hard battle"}
}
fn fight_result_name(result:FightResult)->(&'static str,&'static str) {
    match result {FightResult::Won=>("Victory","won"),FightResult::Stalemate=>("Unresolved","unresolved"),FightResult::Fled=>("Retreated","retreated"),FightResult::Defeated=>("Defeated","defeated")}
}
fn result_name(result:BattleResult)->(&'static str,&'static str) {
    match result {BattleResult::Won=>("Victory","won"),BattleResult::Unresolved=>("Unresolved","unresolved"),BattleResult::Retreated=>("Retreated","retreated"),BattleResult::Defeated=>("Defeated","defeated")}
}
fn location_kind(kind:a2_content::LocationKind)->&'static str {
    match kind {
        a2_content::LocationKind::Town=>"Town",a2_content::LocationKind::Village=>"Village",
        a2_content::LocationKind::Field=>"Field",a2_content::LocationKind::Labyrinth=>"Labyrinth",a2_content::LocationKind::Boss=>"Boss arena",
    }
}
fn level_band(place:&a2_content::LocationDef)->String {
    if place.level_max>0 {format!("Levels {}–{}",place.level_min,place.level_max)} else {"No level band".into()}
}
fn item_kind_name(kind:a2_content::ItemKind)->&'static str {
    match kind {
        a2_content::ItemKind::Weapon=>"Weapon",a2_content::ItemKind::Armor=>"Armor",a2_content::ItemKind::Material=>"Material",
        a2_content::ItemKind::Consumable=>"Consumable",a2_content::ItemKind::Page=>"Blank page",a2_content::ItemKind::Guide=>"Guide",a2_content::ItemKind::Prosthetic=>"Made part",
    }
}
