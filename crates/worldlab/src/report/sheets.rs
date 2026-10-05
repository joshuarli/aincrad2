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
use a2_analysis::{fights,told::{Entity,Mentioned}};
use a2_base::ids::{BossId,EventId,FightId,ItemId,ItemKindId,LocationId,MonsterId,PlayerId};
use a2_battle_text::{Links,Mention,Reading,Source,Viewpoint};
use a2_sim::bridge::{FightRecord,FightResult};
use a2_sim::state::Life;
use super::{escape,gear_name,grouped,kind,proper_name,rarity_name,readable,Standings};
use crate::storage::SavedRun;

/// Everything the report can open in the inspector.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub(super) enum Ref {Player(PlayerId),Location(LocationId),Boss(BossId),Monster(MonsterId),Kind(ItemKindId),Gear(ItemId),Fight(FightId)}
impl From<Entity> for Ref {
    fn from(entity:Entity)->Self {
        match entity {
            Entity::Player(id)=>Self::Player(id),Entity::Location(id)=>Self::Location(id),Entity::Monster(id)=>Self::Monster(id),
            Entity::Boss(id)=>Self::Boss(id),Entity::Kind(id)=>Self::Kind(id),Entity::Gear(id)=>Self::Gear(id),
        }
    }
}
impl Ref {
    pub(super) fn key(self)->String {
        match self {
            Self::Player(id)=>format!("p{}",id.0),Self::Location(id)=>format!("l{}",id.0),Self::Boss(id)=>format!("b{}",id.0),Self::Monster(id)=>format!("m{}",id.0),
            Self::Kind(id)=>format!("k{}",id.0),Self::Gear(id)=>format!("g{}",id.0),Self::Fight(id)=>format!("e{}",id.0),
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
        let recorded=saved.world.fights.iter().map(|fight|(Ref::Fight(fight.id),&fight.events));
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
        let html=self.render_mention(target,None);
        let mut library=self.library.borrow_mut();
        library.mentions.insert(target,html.clone());library.queued.push_back(target);
        html
    }
    /// The link for an entity under the words a passage uses for it ("the hill wolf", "Ren"),
    /// which need not be its canonical label. It opens the same sheet as every other mention.
    pub(super) fn mention_as(&self,target:Ref,label:&str)->String {
        self.mention(target);
        self.render_mention(target,Some(label))
    }
    /// Prose that knows which of its words name entities: those words are links, and the
    /// rest is escaped text.
    pub(super) fn told(&self,text:&str,mentions:&[Mentioned])->String {
        let mut out=String::new();let mut at=0;
        for mention in mentions {
            out.push_str(&escape(&text[at..mention.range.start]));
            out.push_str(&self.mention_as(Ref::from(mention.entity),&text[mention.range.clone()]));
            at=mention.range.end;
        }
        out.push_str(&escape(&text[at..]));out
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

    /// `label` replaces the entity's canonical label in a link; chips have none to replace.
    fn render_mention(&self,target:Ref,label:Option<&str>)->String {
        let saved=self.saved;let key=target.key();
        let link=|kind:&str,extra:&str,canonical:&str,tip:&str|format!("<a class=\"ref\" href=\"#{key}\" data-ref=\"{key}\" data-kind=\"{kind}\"{extra} data-tip=\"{}\">{}</a>",escape(tip),escape(label.unwrap_or(canonical)));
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
            Ref::Monster(id)=>{
                let monster=&saved.content.monsters[id.index()];
                link("monster","",&proper_name(&monster.name),&format!("Creature · level {} · {} HP",monster.level,monster.hp))
            },
            Ref::Kind(id)=>{
                let item=&saved.content.items[id.index()];
                link("item",&format!(" data-rarity=\"{}\"",rarity_name(item.rarity)),&proper_name(&item.name),&format!("{} {}",proper_name(rarity_name(item.rarity)),item_kind_name(item.kind)))
            },
            Ref::Gear(id)=>{
                let instance=&saved.world.items[id.index()];let item=&saved.content.items[instance.kind.index()];
                link("item",&format!(" data-rarity=\"{}\"",rarity_name(item.rarity)),&gear_name(saved,id),&format!("{} {} · durability {} / {}",proper_name(rarity_name(item.rarity)),item_kind_name(item.kind),instance.durability,item.durability))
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
                let mut facts=Facts::default().add("Ground",if place.safe {"Safe haven"} else {"Dangerous ground"}).add("Levels",level_band(place))
                    .add("Visited by",format!("{} of {} players",visitors,saved.world.players.len()));
                let creatures=self.creatures_at(place);
                if !creatures.is_empty() {facts=facts.add("Creatures",creatures.into_iter().map(|monster|self.mention(Ref::Monster(monster))).collect::<Vec<_>>().join(" · "));}
                Sheet {eyebrow:location_kind(place.kind).into(),title:proper_name(&place.name),body:facts.html(""),attrs:String::new()}
            },
            Ref::Boss(id)=>{
                let boss=&saved.content.bosses[id.index()];
                Sheet {eyebrow:"Floor boss".into(),title:proper_name(&boss.name),body:Facts::default()
                    .add("Lair",self.mention(Ref::Location(boss.location))).add("Phases",boss.phases.len()).add("Advised power",boss.recommended_power)
                    .add("Guard",self.mention(Ref::Monster(boss.sentinel))).add("Reward",self.mention(Ref::Kind(boss.reward))).html(""),attrs:String::new()}
            },
            Ref::Monster(id)=>self.monster_sheet(id),
            Ref::Kind(id)=>self.item_sheet(id,None),
            Ref::Gear(id)=>{let instance=&saved.world.items[id.index()];self.item_sheet(instance.kind,Some(id))},
            Ref::Fight(id)=>self.fight_sheet(self.fight(id)),
        }
    }

    /// The creatures that can be met at a place, in the order its encounter table lists them.
    fn creatures_at(&self,place:&a2_content::LocationDef)->Vec<MonsterId> {
        let mut found=Vec::new();
        if let Some(table)=place.encounter_table {
            for group in &self.saved.content.encounter_tables[table.index()].groups {if !found.contains(&group.monster) {found.push(group.monster);}}
        }
        found
    }
    /// A kind of creature: what it is, where it is met and what it may leave behind.
    fn monster_sheet(&self,id:MonsterId)->Sheet {
        let saved=self.saved;let monster=&saved.content.monsters[id.index()];
        let haunts:Vec<String>=saved.content.locations.iter().filter(|place|self.creatures_at(place).contains(&id)).map(|place|self.mention(Ref::Location(place.id))).collect();
        let guarded:Vec<String>=saved.content.bosses.iter().filter(|boss|boss.sentinel==id).map(|boss|self.mention(Ref::Boss(boss.id))).collect();
        let drops:Vec<String>=monster.drops.iter().map(|drop|format!("{}{} · {}‰",self.mention(Ref::Kind(drop.item)),if drop.quantity>1 {format!(" ×{}",drop.quantity)} else {String::new()},drop.chance.get())).collect();
        let facts=Facts::default().add("Level",monster.level).add("Health",monster.hp).add("Attack",monster.attack).add("Defense",monster.defense)
            .add("Col",format!("{}–{}",monster.col_min,monster.col_max))
            .add("Met in",if haunts.is_empty() {"Nowhere on the encounter tables".to_owned()} else {haunts.join(" · ")})
            .add("Summoned by",if guarded.is_empty() {"No one".to_owned()} else {guarded.join(" · ")})
            .add("Drops",if drops.is_empty() {"Nothing".to_owned()} else {drops.join("<br>")});
        Sheet {eyebrow:format!("Creature · level {}",monster.level),title:proper_name(&monster.name),body:facts.html("wide"),attrs:String::new()}
    }
    fn fight(&self,id:FightId)->&'a FightRecord {
        self.saved.world.fights.iter().find(|fight|fight.id==id).expect("a mentioned fight is kept")
    }
    fn fight_enemy(&self,fight:&FightRecord)->String {
        match fight.boss {
            Some(boss)=>proper_name(&self.saved.content.bosses[boss.index()].name),
            None=>format!("{} ×{}",proper_name(&self.saved.content.monsters[fight.monster.index()].name),fight.count),
        }
    }
    /// What a fight was against, as links.
    fn fight_enemy_html(&self,fight:&FightRecord)->String {
        match fight.boss {
            Some(boss)=>self.mention(Ref::Boss(boss)),
            None=>format!("{} ×{}",self.mention(Ref::Monster(fight.monster)),fight.count),
        }
    }
    /// An encounter the run kept: who went in and as what, then the fight itself, told
    /// from the record by resolving it again.
    fn fight_sheet(&self,fight:&FightRecord)->Sheet {
        let saved=self.saved;let (result,result_key)=fight_result_name(fight.result);let pack=&saved.battle;
        let links=FightLinks {ctx:self,fight};
        let mut body=format!("<p class=\"lede\"><span class=\"badge\" data-result=\"{result_key}\">{result}</span>Day {} at {}. {} faced {}.</p>",
            fight.time.day(),self.mention(Ref::Location(fight.location)),fighters_sentence(fight.players.len()),self.fight_enemy_html(fight));
        if fight.result==FightResult::Won&&saved.world.chronicle.iter().any(|event|fight.events.contains(&event.id)&&kind(saved,event)=="retreated") {
            body.push_str("<p class=\"empty\">Hunting ended with a retreat after this victory.</p>");
        }
        body.push_str("<h3>Fighters</h3><ul class=\"roster\">");
        for (player,combatant) in fight.players.iter().zip(&fight.setup.combatants) {
            let share=|gauge|combatant.start_shares.iter().find(|(known,_)|*known==gauge).map_or(1000,|(_,share)|*share);
            let carried=combatant.equipment.iter().map(|equipped|{
                let name=equipped.provenance.checked_sub(1).and_then(|item|saved.world.items.get(item as usize)).map_or_else(||pack.equipment[equipped.equipment.index()].name.replace('-'," "),|item|proper_name(&saved.content.items[item.kind.index()].name));
                format!("{} ({} of {})",links.link(Mention::Equipment {equipment:equipped.equipment,provenance:equipped.provenance},&name),equipped.integrity,pack.equipment[equipped.equipment.index()].integrity)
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
        body.push_str(&a2_battle_text::sheet::sheet(&reading,Viewpoint::Omniscient,&links));
        Sheet {eyebrow:format!("{} · day {}",fight_label(saved,fight),fight.time.day()),title:format!("{} against {}",fight_label(saved,fight),self.fight_enemy(fight)),body,attrs:String::new()}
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
                write!(body,"<li><span class=\"day\">{days}</span>{}{}</li>",self.told(&line.text,&line.mentions),self.fights(&line.evidence,&mut BTreeSet::new())).expect("string write");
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
}

/// Turns what a fight's narration names into the report's links, through what the kept
/// fight knows of who and what it was about. Whatever has no counterpart in the world
/// stays plain text.
struct FightLinks<'c,'a> {ctx:&'c Ctx<'a>,fight:&'a FightRecord}
impl Links for FightLinks<'_,'_> {
    fn link(&self,mention:Mention,label:&str)->String {
        match fights::entity(&self.ctx.saved.world,self.fight,mention) {Some(entity)=>self.ctx.mention_as(Ref::from(entity),label),None=>escape(label)}
    }
}

/// Podium styling hooks: the top ten carry their rank and the top three a medal.
pub(super) fn rank_attrs(rank:usize)->String {
    let medal=match rank {1=>" data-medal=\"gold\"",2=>" data-medal=\"silver\"",3=>" data-medal=\"bronze\"",_=>""};
    if rank<=10 {format!(" data-rank=\"{rank}\"{medal}")} else {String::new()}
}

/// Remaining HP over a lighter trace of what the last blow removed.
fn hp_bar(before:u32,after:u32,max:u32,label:&str)->String {
    let pct=|value:u32|(u64::from(value)*100/u64::from(max.max(1))).min(100);
    format!("<span class=\"hp\" style=\"--before:{};--after:{}\" role=\"img\" aria-label=\"{}\"></span>",pct(before),pct(after),escape(label))
}
fn fighters(count:usize)->String {format!("{count} fighter{}",if count==1 {""} else {"s"})}
fn fighters_sentence(count:usize)->String {if count==1 {"One fighter".into()} else {format!("{count} fighters")}}
/// What made the run keep an encounter: a raid's, one somebody died in, or one that left its mark some other way.
fn fight_label(saved:&SavedRun,fight:&FightRecord)->&'static str {
    if fight.raid.is_some() {"Raid battle"}
    else if fight.boss.is_some() {"Boss battle"}
    else if saved.world.chronicle.iter().any(|event|fight.events.binary_search(&event.id).is_ok()&&kind(saved,event)=="death") {"Fatal battle"}
    else {"Hard battle"}
}
fn fight_result_name(result:FightResult)->(&'static str,&'static str) {
    match result {FightResult::Won=>("Victory","won"),FightResult::Stalemate=>("Unresolved","unresolved"),FightResult::Fled=>("Retreated","retreated"),FightResult::Defeated=>("Defeated","defeated")}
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
