//! The text client's reading of an observation for a person: the same subjective
//! fields a controller receives, said in words. A quantity the pack has a scale for is
//! given as the scale's word; col, counts, levels, days, hours and the ids a command takes
//! stay numbers. Who the person is reads as their character sheet does everywhere: a
//! temperament axis as the word for how far it leans, anything else held as its word and
//! level. The world is asked only for what things are called and for the pack.
use a2_analysis::character;
use a2_analysis::scales::{self,percent};
use a2_base::SimTime;
use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_base::time::{MINUTES_PER_DAY,T0_MINUTE_OF_DAY};
use a2_content::runtime::ScaleName;
use a2_content::{Content,FactType};
use a2_protocol::*;
use a2_sim::World;

/// A part of an observation, as the inspection commands name them.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Inspect {Look,Status,Mind,Map,Beliefs(Option<FactKindId>),Relationships,Messages,Commitments,Incidents}

impl Inspect {
    /// The part as the protocol carries it: what a controller that parses the client is given.
    pub fn json(self,view:&Observation)->serde_json::Result<serde_json::Value> {
        match self {
            Inspect::Look=>serde_json::to_value(view),Inspect::Status=>serde_json::to_value(&view.me),Inspect::Mind=>serde_json::to_value(&view.mind),Inspect::Map=>serde_json::to_value(&view.map),
            Inspect::Beliefs(kind)=>serde_json::to_value(view.beliefs.iter().filter(|belief|kind.is_none_or(|kind|belief.fact.kind==kind)).collect::<Vec<_>>()),
            Inspect::Relationships=>serde_json::to_value(&view.relationships),Inspect::Messages=>serde_json::to_value(&view.inbox),Inspect::Commitments=>serde_json::to_value(&view.commitments),Inspect::Incidents=>serde_json::to_value(&view.me.incidents),
        }
    }
    /// The part as a person reads it, one line for each thing said.
    pub fn read(self,view:&Observation,world:&World)->String {
        let reader=Reader {view,world};
        match self {
            Inspect::Look=>reader.look(),Inspect::Status=>reader.status(),Inspect::Mind=>reader.mind(),Inspect::Map=>reader.map(),Inspect::Beliefs(kind)=>reader.beliefs(kind),
            Inspect::Relationships=>reader.relationships(),Inspect::Messages=>reader.messages(),Inspect::Commitments=>reader.commitments(),Inspect::Incidents=>reader.incidents(),
        }.join("\n")
    }
}

/// What came of a turn: nothing to say when all of it happened, else each thing that did not.
pub fn report(report:&TurnReport)->String {
    let mut failed:Vec<String>=report.act_failures.iter().map(|(index,failure)|format!("Act {index} did not happen: {}",wire(failure))).collect();
    failed.extend(report.action_failure.iter().map(|failure|format!("The action did not happen: {}",wire(failure))));
    if failed.is_empty() {"Done.".into()} else {failed.join("\n")}
}

/// The player's own journal: each event on its day, with the reasons the player knows for it.
pub fn journal(entries:&[JournalEntry],world:&World)->String {
    if entries.is_empty() {return "Nothing recorded.".into();}
    entries.iter().map(|entry|{
        let event=world.chronicle.iter().find(|event|event.id==entry.event).expect("a journal entry is of a recorded event");
        format!("Day {} · #{} {}",entry.time.day(),entry.event.0,a2_analysis::history::sentence(world,event,&entry.reasons))
    }).collect::<Vec<_>>().join("\n")
}

/// A value of the protocol as it is typed back to the client: its compact wire form, and
/// the bare word when that is all it is.
fn wire(value:&impl serde::Serialize)->String {
    let said=serde_json::to_string(value).expect("a protocol value serializes");
    match said.strip_prefix('"').and_then(|rest|rest.strip_suffix('"')) {Some(word)=>word.to_owned(),None=>said}
}
fn each<T>(items:&[T],said:impl Fn(&T)->String)->String {items.iter().map(said).collect::<Vec<_>>().join(" · ")}

struct Reader<'a> {view:&'a Observation,world:&'a World}
impl Reader<'_> {
    fn content(&self)->&Content {&self.world.content}
    /// The moment of the observation in the simulation's own minutes.
    fn now(&self)->SimTime {SimTime((self.view.time.day*MINUTES_PER_DAY+self.view.time.minute_of_day).saturating_sub(T0_MINUTE_OF_DAY))}
    fn clock(time:SimTime)->String {format!("day {}, {:02}:{:02}",time.day(),mul_div(i64::from(time.minute_of_day()),1,60),time.minute_of_day().rem_euclid(60))}
    /// Someone by name when the view shows or knows them, and always by the id commands take.
    fn who(&self,id:PlayerId)->String {
        let view=self.view;
        if id==view.me.id {return format!("{} ({})",view.me.name,id.0);}
        let spouse=view.me.romance.marriage.iter().chain(&view.me.romance.previous).any(|bond|bond.other(view.me.id)==Some(id));
        if spouse||view.here.players.iter().any(|seen|seen.player==id)||view.relationships.iter().any(|known|known.player==id) {format!("{} ({})",self.world.player_name(id),id.0)} else {format!("player {}",id.0)}
    }
    fn place(&self,id:LocationId)->String {self.content().locations.get(id.index()).map_or_else(||format!("place {}",id.0),|place|format!("{} ({})",place.name,id.0))}
    fn kind(&self,id:ItemKindId)->&str {&self.content().items[id.index()].name}
    /// The word for a made piece's grade, to stand before its name; nothing for a thing that was not made.
    fn made(&self,grade:u8)->String {if grade==0 {String::new()} else {format!("{} ",self.read(ScaleName::GearGrade,i32::from(grade)))}}
    /// What a recipe asks for besides time and a station.
    fn asks(&self,recipe:&a2_content::RecipeDef)->String {
        let mut asked:Vec<String>=recipe.fuel.iter().map(|(stock,amount)|format!("{} {amount}",stock.name())).collect();
        asked.extend(recipe.parts.iter().map(|(part,qty)|format!("{} ×{qty}",part.name())));
        if recipe.brings_cask() {asked.push("a cask".into());} else if recipe.needs_cask {asked.push("a cask, its own or one let where it stands".into());}
        asked.extend(recipe.keys.iter().map(|(kind,qty)|format!("{} ×{qty}",self.kind(*kind))));
        if self.content().asks_tempering_key(recipe) {asked.push("a tempering key".into());}
        asked.extend(recipe.ingredients.iter().map(|(need,qty)|match need {a2_content::IngredientNeed::Item(kind)=>format!("{} ×{qty}",self.kind(*kind)),a2_content::IngredientNeed::AnyOf(group)=>format!("any {} ×{qty}",group.name())}));
        asked.join(", ")
    }
    /// A figure as the word the pack's scale of that name has for it.
    fn read(&self,name:ScaleName,value:i32)->String {scales::read(self.content(),name,value).short()}
    fn gear(&self,slot:&str,held:Option<&EquipmentStatus>)->String {
        match held {Some(held)=>format!("{slot}: {}{}{} (item {}), durability {}",self.made(held.grade),self.kind(held.kind),if held.plus>0 {format!(" +{}",held.plus)} else {String::new()},held.item.0,held.durability)+&if self.content().items[held.kind.index()].kind==a2_content::ItemKind::Armor {format!(", Defense {}",self.content().items[held.kind.index()].defense)} else {String::new()},None=>format!("{slot}: none")}
    }
    /// One side of a fact by what kind of thing it is.
    fn typed(&self,kind:FactType,raw:i64)->String {
        let content=self.content();
        let index=usize::try_from(raw).ok();
        let named=|name:Option<&String>|name.map_or_else(||raw.to_string(),|name|name.clone());
        match kind {
            FactType::Location=>u16::try_from(raw).map_or_else(|_|raw.to_string(),|id|self.place(LocationId(id))),
            FactType::Player=>u32::try_from(raw).map_or_else(|_|raw.to_string(),|id|self.who(PlayerId(id))),
            FactType::Item=>named(index.and_then(|index|content.items.get(index)).map(|item|&item.name)),
            FactType::Boss=>named(index.and_then(|index|content.bosses.get(index)).map(|boss|&boss.name)),
            FactType::Skill=>named(index.and_then(|index|content.skills.get(index)).map(|skill|&skill.name)),
            FactType::Quest=>named(index.and_then(|index|content.quests.get(index)).map(|quest|&quest.name)),
            FactType::Monster=>named(index.and_then(|index|content.monsters.get(index)).map(|monster|&monster.name)),
            FactType::Water=>named(index.and_then(|index|content.waters.get(index)).map(|water|&water.name)),
            FactType::Moment=>named(index.and_then(|index|content.moments.get(index)).map(|moment|&moment.title)),
            FactType::Dwelling=>named(index.and_then(|index|content.dwellings.get(index)).map(|dwelling|&dwelling.name)),
            FactType::Pattern=>named(index.and_then(|index|content.patterns.get(index)).map(|pattern|&pattern.name)),
            FactType::Occupation=>named(index.and_then(|index|content.careers.get(index)).map(|career|&career.name)),
            FactType::Stock=>index.and_then(|index|a2_base::Stock::ALL.get(index)).map_or_else(||raw.to_string(),|stock|stock.name().into()),
            FactType::Chest=>named(index.and_then(|index|content.chests.get(index)).map(|chest|&chest.name)),
            FactType::Trap=>named(index.and_then(|index|content.traps.get(index)).map(|trap|&trap.name)),
            FactType::Deed=>named(index.and_then(|index|content.deeds.get(index)).map(|deed|&deed.name)),
            FactType::Group=>u32::try_from(raw).map_or_else(|_|raw.to_string(),|id|self.world.groups.get(id as usize).map_or_else(||format!("group {id}"),|group|format!("{} ({id})",group.title(&self.content().bands)))),
            FactType::Room=>named(index.and_then(|index|content.hidden_rooms.get(index)).map(|room|&room.name)),
            FactType::Bool=>if raw!=0 {"yes".into()} else {"no".into()},
            FactType::Minutes=>u32::try_from(raw).map_or_else(|_|raw.to_string(),scales::duration),
            FactType::Level=>format!("level {raw}"),
            FactType::Col=>format!("{raw} col"),
            FactType::Time=>u32::try_from(raw).map_or_else(|_|raw.to_string(),|minute|Self::clock(SimTime(minute))),
            FactType::Proficiency=>i32::try_from(raw).map_or_else(|_|raw.to_string(),|value|self.read(ScaleName::SkillProficiency,value)),
            // An opinion is kept in thousandths and has no scale of its own.
            FactType::Opinion=>percent(raw),
            FactType::Phase|FactType::Aspect|FactType::Yield|FactType::Power=>raw.to_string(),
        }
    }
    fn fact(&self,fact:&FactRef)->String {
        let Some(def)=self.content().facts.get(fact.kind.index()) else {return format!("fact {}({},{})",fact.kind.0,fact.a,fact.b);};
        let sides:Vec<String>=def.args.iter().zip([fact.a,fact.b]).map(|(kind,raw)|self.typed(*kind,i64::from(raw))).collect();
        format!("{}({})",def.name,sides.join(", "))
    }
    fn belief(&self,belief:&BeliefStatus)->String {
        let value=self.content().facts.get(belief.fact.kind.index()).map_or_else(||belief.value.to_string(),|def|self.typed(def.value,i64::from(belief.value)));
        let age=i32::try_from(mul_div(i64::from(self.now().0.saturating_sub(belief.learned.0)),1,i64::from(MINUTES_PER_DAY))).expect("days fit");
        let source=match &belief.source {BeliefSource::Observed=>"seen".to_owned(),BeliefSource::Registry {location}=>format!("read at the Registry in {}",self.content().locations[location.index()].name),BeliefSource::Told {source}=>format!("told by {}",self.who(*source)),BeliefSource::Guide {author,item}=>format!("read in item {} by {}",item.0,self.who(*author))};
        format!("{} is {value}: {}, {}; {source}{}",self.fact(&belief.fact),self.read(ScaleName::BeliefConfidence,i32::from(belief.confidence.get())),self.read(ScaleName::BeliefAge,age),
            if belief.hops>0 {format!(", {} hand{} from whoever saw it",belief.hops,if belief.hops==1 {""} else {"s"})} else {String::new()})
    }

    /// A good as it is counted, by the name of what it is.
    fn good(&self,good:&a2_protocol::Good)->String {
        use a2_protocol::Good;
        match good {
            Good::Col {amount}=>format!("{amount} col"),
            Good::Items {kind,qty}=>format!("{} ×{qty}",self.kind(*kind)),
            Good::Item {item}=>format!("item {}",item.0),
            Good::Fact {..}=>"something known".to_owned(),
            Good::Stock {stock,amount}=>format!("{} {amount}",stock.name()),
            Good::Graded {kind,grade,qty}=>format!("{} {} ×{qty}",self.kind(*kind),scales::numeral(*grade)),
            Good::Parts {part,qty}=>format!("{} ×{qty}",part.name()),
        }
    }
    fn status(&self)->Vec<String> {
        let (me,content)=(&self.view.me,self.content());
        let mut lines=vec![format!("{} ({}){} · level {} · {} of {} XP toward the next · {} col",me.name,me.id.0,if me.alive {""} else {" · dead"},me.level,me.xp,me.xp_next,me.col)];
        lines.extend(self.sheet());
        if let Some(group)=&me.group {let held=&group.guild.standing;lines.push(format!("Guild judgment: legitimacy {}, regard {}, dependency {}, coercion {}, grievance {}; known alternative {}",held.legitimacy,held.leader,held.dependency,held.coercion,held.grievances,held.outside_option.map_or_else(||"none".into(),|at|self.place(at))));}
        lines.push(format!("Support availability: {}",if me.nerve.support_available {"available"}else{"declined"}));
        lines.push(format!("Gender: {}",me.gender.name()));
        if let Some(bond)=&me.romance.marriage {
            lines.push(format!("Married to {} since {}",self.who(bond.other(me.id).expect("own bond names the observer")),Self::clock(bond.began)));
        }
        for bond in &me.romance.previous {
            let (ended,reason)=bond.ended.expect("previous marriage is ended");
            lines.push(format!("Previous marriage with {}: {} to {}, ended by {}",self.who(bond.other(me.id).expect("own bond names the observer")),Self::clock(bond.began),Self::clock(ended),match reason {MarriageEnd::Death=>"death",MarriageEnd::Separation=>"separation"}));
        }
        if let Some(commitment)=me.romance.episode {lines.push(format!("Shared relationship episode: commitment {} (withdraw to end your consent)",commitment.0));}
        let health=i32::try_from(mul_div(i64::from(me.hp),1000,i64::from(me.hp_max.max(1)))).expect("a share fits");
        lines.push(format!("Health {} · fatigue {} · stress {}{}",self.read(ScaleName::HealthBetweenFights,health),self.read(ScaleName::Fatigue,i32::from(me.fatigue)),self.read(ScaleName::Stress,i32::from(me.stress)),
            if me.stress>=me.stress_shaken {" (nerve shaken: fights are left sooner)"} else {""}));
        if !me.conditions.is_empty() {
            lines.push(format!("Conditions: {}",each(&me.conditions,|held|{
                let def=&content.conditions[held.kind.index()];
                format!("{}{} ({})",def.title,if def.graded {format!(" {}",scales::numeral(held.grade))} else {String::new()},scales::time_left(held.until.0.saturating_sub(self.now().0)))
            })));
            lines.extend(me.conditions.iter().map(|held|{let def=&content.conditions[held.kind.index()];format!("  {}: {}",def.title,def.describe)}));
        }
        if !me.whimsy.journal.is_empty() {
            lines.push(format!("Journal: {} different firsts · {}",me.whimsy.journal.len(),each(&me.whimsy.ways,|way|format!("{} level {}",content.traits[way.kind.index()].title,way.level))));
            lines.extend(me.whimsy.moments.iter().map(|moment|format!("  Moment {}: {}. {}{}",moment.moment.0,moment.name.as_deref().unwrap_or(&moment.title),moment.describe,if moment.can_name {" (you found it first and may name it)"}else{""})));
            lines.extend(me.whimsy.keepsakes.iter().map(|held|format!("  Keepsake item {}: {} (moment {})",held.item.0,held.title,held.moment.0)));
        }
        if !me.habits.is_empty() {lines.push(format!("Habits: {}",each(&me.habits,|known|format!("{} {}",content.habits[known.kind.index()].title,self.read(ScaleName::Habit,i32::from(known.level))))));}
        if !me.skills.is_empty() {lines.push(format!("Skills: {}",each(&me.skills,|held|format!("slot {} {} {}",held.slot,content.skills[held.skill.index()].name,self.read(ScaleName::SkillProficiency,i32::from(held.proficiency.get()))))));}
        lines.push(self.gear("Weapon",me.weapon.as_ref()));
        lines.extend(a2_base::ArmorSlot::ALL.iter().map(|&slot|self.gear(match slot {a2_base::ArmorSlot::Head=>"Head",a2_base::ArmorSlot::Torso=>"Torso",a2_base::ArmorSlot::Arms=>"Arms",a2_base::ArmorSlot::Legs=>"Legs",a2_base::ArmorSlot::Shield=>"Shield"},me.armor.get(slot))));
        if let Some(home)=&me.home {
            let def=&content.dwellings[home.dwelling.index()];
            lines.push(format!("Home: {} ({}) in {}, {}{} · rent paid through day {}, your share {} col a week{}",def.name,home.dwelling.0,self.place(def.location),self.read(ScaleName::HomeComfort,i32::from(home.comfort)*100),
                if home.housemates.is_empty() {String::new()} else {format!(", shared with {}",each(&home.housemates,|other|self.who(*other)))},home.paid_through_day,home.share,
                if home.missed>0 {format!(" · {} col owed for {} missed",home.owed,home.missed)} else {String::new()}));
            if !home.furnishings.is_empty() {lines.push(format!("  furnished with: {}",each(&home.furnishings,|item|format!("item {}",item.0))));}
            lines.push(format!("  store: {} of {} places taken{}",home.places_used,home.places,if home.store.is_empty() {String::new()} else {format!(": {}",each(&home.store,|lot|format!("{} ({})",self.good(&lot.good),self.who(lot.by))))}));
        }
        if let Some(heir)=me.heir {lines.push(format!("Heir: {}",self.who(heir)));}
        if !me.injuries.is_empty() {
            lines.push(format!("Injuries: {}",each(&me.injuries,|injury|{
                let what=match &injury.wound {Some(wound)=>format!("{wound} on the {} (part {})",injury.part_name,injury.part),None=>format!("the {} gone (part {})",injury.part_name,injury.part)};
                let mends=if injury.permanent {"permanent".to_owned()} else {injury.mends.map_or_else(||"mending".to_owned(),|at|format!("mends day {}",at.day()))};
                let dressed=if injury.open {format!(", {}",a2_sim::life::medicine::dressing_word(injury.dressing))} else {String::new()};
                format!("{what}, {mends}{}{dressed}{}{}",if injury.needs_treatment&&!injury.treated {", untreated"} else {""},if injury.infected {", gone bad"} else {""},injury.prosthetic.map_or(String::new(),|item|format!(", made part item {}",item.0)))
            })));
        }
        let medicine=&me.medicine;
        if medicine.hand>0||medicine.kit.is_some()||medicine.practice.is_some() {
            let mut parts=Vec::new();
            if medicine.hand>0 {parts.push(format!("first aid at {} of 5",medicine.hand));}
            if let Some(kit)=&medicine.kit {parts.push(format!("{} dressings left in the open {}",kit.qty,self.kind(kit.kind)));}
            if let Some(at)=medicine.practice {parts.push(format!("a practice kept in {}",self.place(at)));}
            lines.push(format!("Medicine: {}",parts.join(" · ")));
        }
        if !me.inventory.is_empty() {
            lines.push(format!("Pack: {}",each(&me.inventory,|entry|match entry.item {
                Some(item)=>format!("{}{}{} (item {}), durability {}",self.made(entry.grade),self.kind(entry.kind),if entry.plus>0 {format!(" +{}",entry.plus)} else {String::new()},item.0,entry.durability),
                None=>format!("{} ×{}",self.kind(entry.kind),entry.qty),
            })));
        }
        // The pack is one limit on all of it, and the belt the part of it a fight can reach.
        if me.pack.places<u16::MAX {lines.push(format!("Pack places: {} of {} taken{}",me.pack.used,me.pack.places,if me.pack.used>=me.pack.places {" (full: nothing more can be taken up)"} else {""}));}
        if me.pack.belt_places>0 {
            lines.push(format!("Belt ({} of {} places{}): {}",me.pack.belt.len(),me.pack.belt_places,if me.pack.packed {", packed for the next trip"} else {""},
                if me.pack.belt.is_empty() {"nothing".to_owned()} else {each(&me.pack.belt,|held|format!("{} {} ×{} in reach (kind {}, grade {})",self.kind(held.kind),scales::numeral(held.grade),held.qty,held.kind.0,held.grade))}));
        }
        // The kind's number and the grade are what eating or drinking one of them is asked by.
        if !me.larder.pantry.is_empty() {lines.push(format!("Pantry: {}",each(&me.larder.pantry,|held|format!("{} {} ×{} (kind {}, grade {})",self.kind(held.kind),scales::numeral(held.grade),held.qty,held.kind.0,held.grade))));}
        if !me.making.batches.is_empty() {
            lines.push(format!("Batches: {}",each(&me.making.batches,|batch|format!("{} at {} (collect {}), {} {}",content.recipes[batch.recipe.index()].name,self.place(batch.at),batch.batch,self.read(ScaleName::FareGrade,i32::from(batch.grade)),
                if batch.ready<=self.now() {"and ready".to_owned()} else {format!("and ready {}",Self::clock(batch.ready))}))));
        }
        if !me.quests.is_empty() {lines.push(format!("Quests: {}",each(&me.quests,|quest|self.quest(quest))));}
        if let Some(party)=&me.party {lines.push(format!("Party {}{} led by {}: {}{}",party.id.0,if party.suspended {" (suspended)"} else {""},self.who(party.leader),each(&party.members,|id|self.who(*id)),party.next_action.as_ref().map_or(String::new(),|action|format!("; next {}",wire(action)))));}
        if let Some(raid)=&me.raid {lines.push(format!("Raid {} on {} led by {}: {}{}",raid.id.0,content.bosses[raid.boss.index()].name,self.who(raid.leader),each(&raid.members,|id|self.who(*id)),raid.next_action.as_ref().map_or(String::new(),|action|format!("; next {}",wire(action)))));}
        lines.push(format!("Policy: drinks below {} of health · leaves a fight below {} · tavern talk {} · shares: {} · fights: {}",percent(i64::from(me.policy.potion_below.get())),percent(i64::from(me.policy.retreat_below.get())),me.policy.tavern_talk,
            wire(&me.policy.share),wire(&me.policy.fights)));
        if me.knowledge_sales_this_week>0 {lines.push(format!("Knowledge sold this week: {}",me.knowledge_sales_this_week));}
        lines.extend(self.leisure());
        lines
    }
    /// What the person's leisure has made of them and what it holds them to.
    fn leisure(&self)->Vec<String> {
        let (leisure,content)=(&self.view.me.leisure,self.content());
        let pastime=|id:PastimeId|format!("{} ({})",content.pastimes[id.index()].title,id.0);
        let mut lines=Vec::new();
        if !leisure.lifestyle.is_empty() {lines.push(format!("Ways of life: {}",each(&leisure.lifestyle,|held|character::held(content,held.kind,held.level))));}
        if let Some(until)=leisure.withdrawn_until {lines.push(format!("Nerve broken: will not leave town before day {until}"));}
        if let Some(until)=leisure.mourning_until {lines.push(format!("Acute mourning through day {until}; activity and remembrance can coexist"));}
        for loss in &self.view.me.nerve.losses {lines.push(format!("Loss: {}, learned day {}{}",self.who(loss.deceased),loss.learned.day(),if loss.supported.is_some() {" · shared remembrance"}else{""}));}
        if let Some(outing)=&leisure.outing {lines.push(format!("Outing kept with {}: {}, to be had before {}",self.who(outing.with),pastime(outing.pastime),Self::clock(outing.until)));}
        if !leisure.recent.is_empty() {lines.push(format!("Lately: {}{}",each(&leisure.recent,|had|format!("{} on day {}",pastime(had.pastime),had.day)),if leisure.minutes_today>0 {format!("; {} today",scales::duration(u32::from(leisure.minutes_today)))} else {String::new()}));}
        lines
    }
    /// The character sheet: the life the person had outside, then what they hold, family by family.
    fn sheet(&self)->Vec<String> {
        let (sheet,content)=(&self.view.me.sheet,self.content());
        let held:Vec<(TraitId,u8)>=sheet.traits.iter().map(|held|(held.kind,held.level)).collect();
        let mut lines=vec![format!("Outside: {}",character::first_line(content,sheet.background,sheet.age)),
            format!("Background: {} · age {} · comfort food: {}",content.backgrounds[sheet.background.index()].title,sheet.age,content.comfort_foods[sheet.comfort_food.index()])];
        lines.extend(character::by_family(content,&held).into_iter().map(|(family,held)|format!("{}: {}",character::family_words(family).1,each(&held,|(kind,level)|character::held(content,*kind,*level)))));
        lines
    }
    fn quest(&self,quest:&QuestStatus)->String {
        format!("{} ({}) at {}: bring {} ×{} for {}{}",quest.description,quest.quest.0,self.place(quest.location),self.kind(quest.needs.kind),quest.needs.qty,self.kind(quest.reward),
            if quest.completed {", done"} else if quest.accepted {", taken"} else {""})
    }
    fn mind(&self)->Vec<String> {
        let (mind,content)=(&self.view.mind,self.content());
        let mut lines=Vec::new();
        // An axis is said as the word for how far it leans, and one near its middle is not said.
        let leanings:Vec<&str>=mind.traits.iter().filter_map(|held|character::temperament_word(content,held.kind,held.value).map(|(word,_)|word)).collect();
        if !leanings.is_empty() {lines.push(format!("{}: {}",character::family_words(a2_content::TraitFamily::Temperament).1,leanings.join(" · ")));}
        lines.push(match mind.career {Some(career)=>format!("Career: {} since day {}",content.careers[career.index()].name,mind.career_since.day()),None=>"Career: none settled".into()});
        if let Some(candidate)=mind.candidate_career {lines.push(format!("Weighing a change to {}: better on {} review{} running",content.careers[candidate.index()].name,mind.candidate_reviews,if mind.candidate_reviews==1 {""} else {"s"}));}
        if let Some(shock)=&mind.recent_shock {lines.push(format!("Shaken by event #{} on day {}",shock.event.0,shock.time.day()));}
        for goal in mind.goals.iter() {
            lines.push(format!("Goal: {} (target {}), {} done{}",content.goals[goal.kind.index()].name,goal.target,percent(i64::from(goal.progress.get())),if goal.failures>0 {format!(", failed {} time{}",goal.failures,if goal.failures==1 {""} else {"s"})} else {String::new()}));
        }
        if let Some(intention)=&mind.intention {
            let reasons=intention.reasons.iter().map(|reason|a2_analysis::history::reason_text(self.world,reason)).collect::<Vec<_>>().join(", ");
            lines.push(format!("Intention: {}, step {} of {}, since {}{}",content.methods[intention.method.index()].name,u32::from(intention.step)+1,intention.steps.len(),Self::clock(intention.started),if reasons.is_empty() {String::new()} else {format!("; because {reasons}")}));
        }
        lines
    }
    fn beliefs(&self,kind:Option<FactKindId>)->Vec<String> {
        let held:Vec<String>=self.view.beliefs.iter().filter(|belief|kind.is_none_or(|kind|belief.fact.kind==kind)).map(|belief|self.belief(belief)).collect();
        if held.is_empty() {vec!["No such beliefs.".into()]} else {held}
    }
    /// The person's own map: where they have stood, and the ways they have seen, with any that was barred when they last saw it.
    fn map(&self)->Vec<String> {
        let map=&self.view.map;
        let mut lines=vec![if map.places.is_empty() {"Stood in: nowhere yet".to_owned()} else {format!("Stood in: {}",each(&map.places,|place|self.place(*place)))}];
        lines.extend(map.ways.iter().map(|way|format!("Way: {} to {}, {}{}",self.place(way.from),self.place(way.to),scales::duration(u32::from(way.minutes)),if way.open {""} else {" · barred when last seen"})));
        lines
    }
    /// What is known of someone as a person in the world, after their name: what they do, where they were last seen, that they are dead.
    fn known_of(&self,known:&RelationshipStatus)->String {
        let mut said=String::new();
        if let Some(career)=known.occupation {said.push_str(&format!(" · {}",self.content().careers[career.index()].name));}
        if let Some(seen)=known.seen {said.push_str(&format!(" · last seen in {} on day {}",self.place(seen.at),seen.time.day()));}
        if known.dead {said.push_str(" · dead");}
        if known.routine_kept>0||known.routine_broken>0 {said.push_str(&format!(" · {} kept and {} broken promises (aggregate)",known.routine_kept,known.routine_broken));}
        said.push_str(&format!(" · reliability: information {}, craft {}, care {}, promises {}",known.reliability[0],known.reliability[1],known.reliability[2],known.reliability[3]));
        said
    }
    fn relationships(&self)->Vec<String> {
        let mut lines:Vec<_>=self.view.relationships.iter().flat_map(|known|{
            // Familiarity has no scale of its own; it is said as how much of a stranger's distance is gone.
            let line=format!("{}: warmth {} · trust {} · respect {} · familiarity {}{}{}",self.who(known.player),self.read(ScaleName::Warmth,i32::from(known.affinity)),self.read(ScaleName::Trust,i32::from(known.trust)),
                self.read(ScaleName::Respect,i32::from(known.respect)),percent(i64::from(known.familiarity.get())),if known.friend {" · friend"} else {""},self.known_of(known));
            std::iter::once(line).chain(known.memories.iter().map(|memory|format!("  day {}: {} (#{})",memory.time.day(),memory.text,memory.event.0)))
        }).collect();
        for evidence in &self.view.me.romance.evidence {
            let source=match &evidence.source {AffairSource::Participant=>"your own participation".to_owned(),AffairSource::Observation {..}=>"what you observed publicly".to_owned(),AffairSource::Disclosure {speaker,..}=>format!("disclosed by {}",self.who(*speaker)),AffairSource::Rumor {speaker,..}=>format!("a rumor from {}",self.who(*speaker))};
            lines.push(format!("Claim about {} and {}: {}, confidence {}; {source}{}{}{}",self.who(evidence.accused),self.who(evidence.lover),if evidence.claim {"an affair"} else {"no affair"},percent(i64::from(evidence.confidence.get())),
                if evidence.confronted {" · confronted"} else {""},if evidence.answered {" · answered"} else {""},if evidence.forgiven {" · forgiven"} else {""}));
        }
        if lines.is_empty() {lines.push("No one known.".into());}
        lines
    }
    fn messages(&self)->Vec<String> {
        if self.view.inbox.is_empty() {return vec!["No messages.".into()];}
        self.view.inbox.iter().flat_map(|message|{
            let head=format!("Message {} from {}, {}",message.id.0,self.who(message.from),Self::clock(message.time));
            match &message.content {
                MessageContent::Proposal(proposal)=>vec![format!("{head}: proposes {}",wire(proposal))],
                MessageContent::Reply {message:answered,accept}=>vec![format!("{head}: {} message {}",if *accept {"accepts"} else {"refuses"},answered.0)],
                MessageContent::Information(told)=>std::iter::once(format!("{head}: tells")).chain(told.iter().map(|belief|format!("  {}",self.belief(belief)))).collect(),
            }
        }).collect()
    }
    fn commitments(&self)->Vec<String> {
        if self.view.commitments.is_empty() {return vec!["No commitments.".into()];}
        self.view.commitments.iter().flat_map(|held|{
            let head=format!("Commitment {} ({}), {} to {}: {}{}{}",held.id.0,wire(&held.state),self.who(held.proposer),self.who(held.recipient),wire(&held.proposal),
                held.location.map_or(String::new(),|at|format!(" at {}",self.place(at))),held.window.as_ref().map_or(String::new(),|window|format!(", {} to {}",Self::clock(window.start),Self::clock(window.end))));
            std::iter::once(head).chain(held.obligations.iter().map(|duty|format!("  {} owes {} ({})",self.who(duty.player),wire(&duty.duty),wire(&duty.state))))
        }).collect()
    }
    fn incidents(&self)->Vec<String> {
        if self.view.me.incidents.is_empty() {return vec!["No incidents held.".into()];}
        self.view.me.incidents.iter().map(|held|{
            let kind=self.content().incidents.get(held.kind.index()).map_or_else(||format!("incident kind {}",held.kind.0),|kind|kind.name.clone());
            let target=held.target.map_or_else(||"none".into(),|target|target.0.to_string());
            let source=match held.source {
                IncidentSource::TookPart=>"took part".into(),
                IncidentSource::Saw=>"saw".into(),
                IncidentSource::Told {by}=>format!("told by {}",by.0),
                IncidentSource::Read {item}=>format!("read item {}",item.0),
                IncidentSource::Board {location}=>format!("board at {}",location.0),
            };
            let status=match held.status {IncidentStatus::Held=>"held",IncidentStatus::Contested=>"contested",IncidentStatus::Withdrawn=>"withdrawn"};
            format!("{kind} · doer {} · target {target} · day {} · source {source} · status {status}",held.doer.0,held.day)
        }).collect()
    }
    fn here(&self)->Vec<String> {
        let here=&self.view.here;
        let (content,leisure)=(self.content(),&here.life.leisure);
        let pastime=|id:PastimeId|format!("{} ({})",content.pastimes[id.index()].title,id.0);
        let mut lines=vec![format!("Weather: {}{}{}",here.life.weather.name(),if leisure.market_day {" · market day"} else {""},leisure.feast.map_or(String::new(),|feast|format!(" · {}",content.feast_days[feast.index()].title)))];
        if !leisure.pastimes.is_empty() {lines.push(format!("Pastimes: {}",each(&leisure.pastimes,|offer|format!("{}{}",pastime(offer.pastime),if offer.fee>0 {format!(" {} col",offer.fee)} else {String::new()}))));}
        if !leisure.at_leisure.is_empty() {lines.push(format!("At leisure: {}",each(&leisure.at_leisure,|other|format!("{}, {}",self.who(other.player),pastime(other.pastime)))));}
        if !leisure.withdrawn.is_empty() {lines.push(format!("Keeping to themselves, their nerve broken: {}",each(&leisure.withdrawn,|id|self.who(*id))));}
        if let Some(inn)=&here.inn {lines.push(format!("Inn: {} col for {}",inn.fee,scales::duration(u32::from(inn.minutes))));}
        let housing=&here.life.housing;
        let comfort=|points:u8|self.read(ScaleName::HomeComfort,i32::from(points)*100);
        if !housing.beds.is_empty() {lines.push(format!("Beds: {}",each(&housing.beds,|bed|format!("{} {} col ({})",wire(&bed.bed),bed.fee,comfort(bed.comfort)))));}
        for place in &housing.dwellings {
            let def=&self.content().dwellings[place.dwelling.index()];
            let held=if place.tenants.is_empty() {"nobody lives here".to_owned()} else {format!("home of {}",each(&place.tenants,|tenant|self.who(*tenant)))};
            let terms=if place.open {format!("{} free, yours for {} col now and {} col a week",place.vacant,place.due,place.weekly)} else {format!("{} free, not open to you",place.vacant)};
            lines.push(format!("{} ({}), a {} ({}): {held}; {terms}",def.name,place.dwelling.0,wire(&def.rung),comfort(def.comfort)));
            if !place.left.is_empty() {lines.push(format!("  left to you there: {}",each(&place.left,|good|self.good(good))));}
        }
        if !housing.estate.is_empty() {lines.push(format!("From cleared homes: {}",each(&housing.estate,|lot|format!("{}{} ×{} at {} col each from vendor {}",self.kind(lot.kind),lot.item.map_or(String::new(),|item|format!(" (item {})",item.0)),lot.qty,lot.price,lot.vendor.0))));}
        if !here.players.is_empty() {lines.push(format!("People: {}",each(&here.players,|seen|format!("{} level {}, {} age {}{}{}{}",self.who(seen.player),seen.level,seen.gender.name(),seen.age,seen.spouse.map_or(String::new(),|spouse|format!(", publicly married to {}",self.who(spouse))),seen.weapon.as_ref().map_or(String::new(),|weapon|format!(" with {}{}",self.kind(weapon.kind),if weapon.plus>0 {format!(" +{}",weapon.plus)} else {String::new()})),
            if seen.missing_parts.is_empty() {String::new()} else {format!(", in want of {}",seen.missing_parts.iter().map(|kind|self.kind(*kind)).collect::<Vec<_>>().join(" and "))}+&hurt_words(seen.hurt)))));}
        let care=&here.life.care;
        if care.healer.is_some()||!care.practices.is_empty() {
            let fees=|quote:&a2_protocol::CareQuote|format!("{} col a visit, {} more to stop a bleed, {} more to end an infection by its stage",quote.visit,quote.staunch,quote.cures.iter().map(|fee|fee.to_string()).collect::<Vec<_>>().join("/"));
            let mut offered:Vec<String>=care.healer.iter().map(|quote|format!("the town's healer ({}, {})",a2_sim::life::medicine::dressing_word(quote.quality).replace(" dressed",""),fees(quote))).collect();
            offered.extend(care.practices.iter().map(|practice|format!("{}'s practice ({})",self.who(practice.medic),fees(&practice.quote))));
            lines.push(format!("Care: {}",offered.join("; ")));
        }
        for vendor in &here.vendors {
            lines.push(format!("Vendor {} ({})",self.content().vendors[vendor.vendor.index()].name,vendor.vendor.0));
            if !vendor.stock.is_empty() {lines.push(format!("  sells: {}",each(&vendor.stock,|stock|format!("{} {} col",self.kind(stock.kind),stock.buy_price))));}
            if !vendor.buyback.is_empty() {lines.push(format!("  buys: {}",each(&vendor.buyback,|quote|format!("{} {} col",self.kind(quote.kind),quote.unit_price))));}
            for service in &vendor.services {
                lines.push(match service {
                    NpcServiceQuote::Repair {item,fee}=>format!("  repairs item {} for {fee} col",item.0),
                    NpcServiceQuote::Upgrade {item,plus,fee,recipe,success}=>{let asks=self.asks(&self.content().recipes[recipe.index()]);format!("  upgrades item {} to +{plus} for {fee} col{}: {}",item.0,if asks.is_empty() {String::new()} else {format!(" and {asks}")},self.read(ScaleName::SuccessChance,i32::from(success.get())))},
                });
            }
        }
        if !here.life.stations.is_empty() {lines.push(format!("Stations: {}",each(&here.life.stations,|quote|format!("{}, {} col an hour",quote.station.name(),quote.fee))));}
        if !here.quest_givers.is_empty() {lines.push(format!("Quests offered: {}",each(&here.quest_givers,|quest|self.quest(quest))));}
        if !here.landmarks.is_empty() {lines.push(format!("Landmarks: {}",here.landmarks.join(" · ")));}
        if !here.life.waters.is_empty() {lines.push(format!("Waters: {}",each(&here.life.waters,|seen|format!("{} ({}), {} fish left today",self.content().waters[seen.water.index()].name,seen.water.0,seen.stock))));}
        if !here.routes.is_empty() {lines.push(format!("Routes: {}",each(&here.routes,|route|{
            let duration=if route.minutes==0 {"instant".to_owned()}else{scales::duration(u32::from(route.minutes))};
            let fare=if route.fee>0 {format!(", {} col",route.fee)}else{String::new()};
            format!("{}, {duration}{fare}",self.place(route.to))
        })));}
        lines
    }
    fn outcome(&self,outcome:&ActionOutcome)->Vec<String> {
        let mut said=vec![format!("took {}",scales::duration(outcome.minutes))];
        if outcome.encounters_won>0 {said.push(format!("{} encounter{} won",outcome.encounters_won,if outcome.encounters_won==1 {""} else {"s"}));}
        if outcome.damage_taken>0 {said.push(format!("{} damage taken",outcome.damage_taken));}
        if outcome.remedies_used>0 {said.push(format!("{} thing{} off the belt used",outcome.remedies_used,if outcome.remedies_used==1 {""} else {"s"}));}
        if outcome.col!=0 {said.push(format!("{:+} col",outcome.col));}
        if outcome.xp>0 {said.push(format!("+{} XP",outcome.xp));}
        if !outcome.loot.is_empty() {said.push(format!("loot {}",outcome.loot.iter().map(|entry|format!("{} ×{}",self.kind(entry.kind),entry.qty)).collect::<Vec<_>>().join(", ")));}
        let mut lines=vec![format!("Last action {}: {}",wire(&outcome.action),said.join(", "))];
        lines.extend(outcome.learned.iter().map(|belief|format!("  learned {}",self.belief(belief))));
        lines.extend(outcome.events.iter().map(|event|format!("  {event}")));
        lines
    }
    /// A fight waiting on a choice. Vitality and the other gauges are a fight's own
    /// figures, and an option is taken by its number.
    fn battle(&self,battle:&BattleRequest)->Vec<String> {
        let parts=|parts:&[BattlePart]|if parts.is_empty() {String::new()} else {format!(", {}",parts.iter().map(|part|format!("{} {}",part.name,wire(&part.condition))).collect::<Vec<_>>().join(", "))};
        let other=|other:&BattleOther|format!("  {} {}{}: health {} of {} bands, {} band{} away{}{}{}{}{}",other.actor,other.kind,if other.name.is_empty() {String::new()} else {format!(" {}",other.name)},other.health,other.health_bands,other.distance,if other.distance==1 {""} else {"s"},
            if other.out {", out of the fight"} else {""},if other.engaged_with_me {", on you"} else {""},if other.guarding {", guarding"} else {""},if other.open {", open"} else {""},parts(&other.hurt_parts));
        let mut lines=vec![format!("A fight waits on you (encounter {}, tick {}): {}{}{}; nerve {}; band {}",battle.encounter,battle.tick,each(&battle.me.gauges,|gauge|format!("{} {} of {}",gauge.name,gauge.current,gauge.maximum)),
            if battle.me.statuses.is_empty() {String::new()} else {format!("; {}",battle.me.statuses.join(", "))},parts(&battle.me.hurt_parts),battle.me.morale,battle.me.band)];
        if !battle.allies.is_empty() {lines.push("Allies:".into());lines.extend(battle.allies.iter().map(other));}
        lines.push("Enemies:".into());lines.extend(battle.enemies.iter().map(other));
        lines.extend(battle.intents.iter().map(|intent|format!("  {} shows {}{}{}{}",intent.source,intent.cue,intent.ability.as_ref().map_or(String::new(),|ability|format!(" ({ability})")),intent.lands_in.map_or(String::new(),|ticks|format!(", landing in {ticks} ticks")),if intent.at_me {", at you"} else {""})));
        for (index,targets) in battle.target_groups.iter().enumerate() {
            lines.push(format!("Target list {index}:"));
            lines.extend(targets.iter().map(|target|format!("    at {}{}",target.actor.map_or_else(||"self".into(),|actor|actor.to_string()),if target.aims.is_empty() {String::new()} else {format!(" (aims: {})",target.aims.join(", "))})));
        }
        lines.push("Options (battle-move <option> <source> <target or self> [aim]):".into());
        for (index,option) in battle.options.iter().enumerate() {
            lines.push(format!("  {index}: {} (sources: {}; target list {})",option.ability,option.sources.iter().map(|source|format!("{} [clock {}{}, {} hand{}]",source.instance,source.clock,source.part_name.as_ref().map_or_else(String::new,|part|format!(", {part}")),source.hands,if source.hands==1 {""}else{"s"})).collect::<Vec<_>>().join(", "),option.target_group));
        }
        lines
    }
    fn look(&self)->Vec<String> {
        let view=self.view;
        let mut lines=vec![format!("Day {}, {:02}:{:02} · {}",view.time.day,mul_div(i64::from(view.time.minute_of_day),1,60),view.time.minute_of_day.rem_euclid(60),self.place(view.here.location))];
        if let Some(end)=&view.run_end {lines.push(format!("The run has ended: {}",wire(end)));}
        lines.extend(self.status());
        lines.extend(self.mind());
        lines.extend(self.here());
        if let Some(outcome)=&view.last_outcome {lines.extend(self.outcome(outcome));}
        if !view.failures.is_empty() {lines.push(format!("Did not happen: {}",each(&view.failures,wire)));}
        // The map and the beliefs run to dozens, so the whole reading counts them and `map` and `beliefs` list them.
        lines.push(format!("Map: {} place{} stood in, {} way{} known (`map` lists them)",view.map.places.len(),if view.map.places.len()==1 {""} else {"s"},view.map.ways.len(),if view.map.ways.len()==1 {""} else {"s"}));
        if !view.beliefs.is_empty() {lines.push(format!("Beliefs: {} held (`beliefs [kind]` lists them)",view.beliefs.len()));}
        for (heading,section) in [("Known people",Some(self.relationships())),
            ("Messages",(!view.inbox.is_empty()).then(||self.messages())),("Commitments",(!view.commitments.is_empty()).then(||self.commitments()))] {
            if let Some(section)=section {lines.push(format!("{heading}:"));lines.extend(section.into_iter().map(|line|format!("  {line}")));}
        }
        if !view.opportunities.is_empty() {lines.push("Openings:".into());lines.extend(view.opportunities.iter().map(|opening|format!("  {}: {}",opening.description,wire(&opening.act))));}
        if let Some(battle)=&view.battle {lines.extend(self.battle(battle));}
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::Permille;

    /// A day-old world with someone fed, drinking and practiced, as the client would show them.
    fn world()->World {
        static PACK:std::sync::OnceLock<a2_battle::BattlePack>=std::sync::OnceLock::new();
        let pack=PACK.get_or_init(||a2_cardinal::battle::compile_battle_unlocked(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap().0);
        let content=crate::test_support::content().clone();
        // Journals are told in the shipped words, as a world a run saves is.
        let mut world=crate::test_support::told_world(&content,pack,1);
        // Long enough that the people this one knows have been in the same place as them.
        let mut until=1500;world.run_until(SimTime(until));
        while !world.observe(PlayerId(0)).relationships.iter().any(|known|known.seen.is_some()) {until+=60;assert!(until<=3*1440,"the first person has seen someone they know within three days");world.run_until(SimTime(until));}
        let graded=content.conditions.iter().find(|condition|condition.graded).expect("the pack has a graded condition").id;
        world.apply_condition(PlayerId(0),graded,3);
        world.use_habit(PlayerId(0),content.habits[0].id);
        world.add_graded(PlayerId(0),content.items[0].id,3,2,Some(a2_sim::ledger::Source::Birth)).unwrap();
        let skill=world.players[0].slots.iter().flatten().next().copied().expect("everyone starts with a skill slotted");
        world.players[0].proficiency.insert(skill,Permille::new(312));
        world.players[0].body.hp=world.players[0].body.hp_max/3;
        world
    }

    #[test]
    fn battle_reader_names_exact_sources_and_shows_shared_targets_once() {
        let world=world();let view=world.observe(PlayerId(0));
        let source=BattleAbilitySource {instance:76799,generation:0,clock:1,part:Some(3),part_name:Some("left hand".into()),hands:1};
        let thrust=BattleAbilitySource {instance:76800,..source.clone()};
        let request=BattleRequest {encounter:0,actor:0,tick:10,me:BattleSelf {clock:1,order_scope:BattleOrderScope::Side,orders:Vec::new(),incoming_switch:None,switch_enemy:None,gauges:Vec::new(),statuses:Vec::new(),part_statuses:Vec::new(),hurt_parts:Vec::new(),morale:"steady".into(),band:0},allies:Vec::new(),enemies:vec![BattleOther {visible:true,postures:Vec::new(),actor:u16::MAX,name:String::new(),kind:"opponent".into(),health:4,health_bands:4,out:false,distance:0,engaged_with_me:false,guarding:false,open:false,hurt_parts:Vec::new()}],intents:Vec::new(),target_groups:vec![vec![BattleOptionTarget {actor:Some(u16::MAX),parts:Vec::new(),aims:vec!["head".into()]}]],options:vec![BattleOption {ability:"cut".into(),sources:vec![source.clone()],target_group:0},BattleOption {ability:"thrust".into(),sources:vec![thrust],target_group:0}]};
        let lines=Reader {view:&view,world:&world}.battle(&request);assert_eq!(lines.iter().filter(|line|line.contains("at 65535")).count(),1);
        assert!(lines.iter().any(|line|line.contains("76799 [clock 1, left hand, 1 hand]")));assert_eq!(lines.iter().filter(|line|line.contains("target list 0)")).count(),2);
    }

    #[test]
    fn status_names_each_armor_slot_and_preserves_the_empty_loadout_in_json() {
        let world=world();let mut view=world.observe(PlayerId(0));
        view.me.armor=Default::default();
        let empty=Inspect::Status.read(&view,&world);
        for label in ["Head","Torso","Arms","Legs","Shield"] {assert!(empty.contains(&format!("{label}: none")),"{empty}");}
        assert_eq!(Inspect::Status.json(&view).unwrap()["armor"],serde_json::json!({"head":null,"torso":null,"arms":null,"legs":null,"shield":null}));
        let equipment=|slot,item|EquipmentStatus {item:ItemId(item),kind:world.content.items.iter().find(|kind|kind.armor_slot==Some(slot)).unwrap().id,plus:0,durability:40,grade:0};
        view.me.armor=ArmorStatus {
            head:Some(equipment(a2_base::ArmorSlot::Head,11)),torso:Some(equipment(a2_base::ArmorSlot::Torso,12)),
            arms:Some(equipment(a2_base::ArmorSlot::Arms,13)),legs:Some(equipment(a2_base::ArmorSlot::Legs,14)),shield:Some(equipment(a2_base::ArmorSlot::Shield,15)),
        };
        let status=Inspect::Status.read(&view,&world);
        for (label,item) in [("Head",11),("Torso",12),("Arms",13),("Legs",14),("Shield",15)] {
            let line=status.lines().find(|line|line.starts_with(&format!("{label}:"))).unwrap();
            assert!(line.contains(&format!("(item {item}), durability 40, Defense ")),"{line}");
        }
    }

    #[test]
    fn instant_route_quotes_show_the_fare_before_a_person_travels() {
        let world=world();let mut view=world.observe(PlayerId(0));
        view.here.routes=vec![RouteStatus {to:LocationId(0),minutes:0,fee:5},RouteStatus {to:LocationId(1),minutes:20,fee:0}];
        let text=Reader {view:&view,world:&world}.here().into_iter().find(|line|line.starts_with("Routes:")).unwrap();
        assert!(text.contains("instant, 5 col"),"{text}");
        assert!(!text.contains("0 col"),"ordinary free routes keep their duration quote");
    }

    #[test]
    fn relationship_reading_uses_the_observers_bonds_and_sourced_claims() {
        let world=world();let mut view=world.observe(PlayerId(0));
        view.me.romance.marriage=Some(MarriageStatus {exclusive:true,id:MarriageId(0),first_spouse:PlayerId(0),second_spouse:PlayerId(1),began:SimTime::ZERO,ended:None});
        view.me.romance.previous.push(MarriageStatus {exclusive:true,id:MarriageId(1),first_spouse:PlayerId(0),second_spouse:PlayerId(2),began:SimTime::ZERO,ended:Some((SimTime(60),MarriageEnd::Death))});
        let status=Inspect::Status.read(&view,&world);
        assert!(status.contains(&format!("Married to {} (1)",world.player_name(PlayerId(1)))));
        assert!(status.contains("Previous marriage")&&status.contains("ended by death"));
        assert!(!Inspect::Relationships.read(&view,&world).contains("Claim about"));
        view.me.romance.evidence.push(AffairBelief {incident:None,accused:PlayerId(1),lover:PlayerId(3),claim:true,confidence:a2_base::Permille::new(650),source:AffairSource::Rumor {speaker:PlayerId(2),event:EventId(7)},
            learned:SimTime::ZERO,confronted:false,answered:false,forgiven:false,disclosed:false});
        let claims=Inspect::Relationships.read(&view,&world);
        assert!(claims.contains("Claim about")&&claims.contains("confidence 65%")&&claims.contains("a rumor from"));
    }

    #[test]
    fn a_person_is_shown_words_for_what_the_protocol_carries_as_figures() {
        let mut world=world();
        // One axis at its middle and one far along, whatever this seed dealt.
        let axes:Vec<TraitId>=world.players[0].traits.keys().copied().collect();
        world.players[0].traits.insert(axes[0],Permille::new(500));world.players[0].traits.insert(axes[1],Permille::new(900));
        // What a person is shown of their own temperament is the copy their mind keeps.
        world.players[0].mind.traits=world.players[0].traits.iter().map(|(&kind,&value)|TraitStatus {kind,value}).collect();
        let content=&world.content;let view=world.observe(PlayerId(0));
        let status=Inspect::Status.read(&view,&world);
        let word=|scale,value|scales::read(content,scale,value).short();
        let graded=content.conditions.iter().find(|condition|condition.graded).unwrap();
        let held=view.me.conditions.iter().find(|held|held.kind==graded.id).expect("the condition is in the view");
        assert!(status.contains(&format!("{} III ({})",graded.title,scales::time_left(held.until.0-world.time.0)))&&status.contains(&format!("  {}: {}",graded.title,graded.describe)),"a condition with its grade, its time and its line: {status}");
        assert!(status.contains(&format!("Habits: {} {}",content.habits[0].title,word(ScaleName::Habit,i32::from(view.me.habits[0].level)))),"{status}");
        assert!(status.contains(&format!("Pantry: {} III ×2 (kind 0, grade 3)",content.items[0].name)),"what there is to eat, as the consume command asks for it: {status}");
        let skill=&view.me.skills.iter().find(|held|held.proficiency.get()==312).expect("the practiced skill is slotted");
        let rung=scales::read(content,ScaleName::SkillProficiency,312);
        assert!(rung.rank().is_some()&&status.contains(&format!("slot {} {} {}",skill.slot,content.skills[skill.skill.index()].name,rung.short())),"a skill by rank and word: {status}");
        assert!(status.contains(&format!("Health {} · fatigue {} · stress {}",word(ScaleName::HealthBetweenFights,i32::try_from(view.me.hp*1000/view.me.hp_max).unwrap()),word(ScaleName::Fatigue,i32::from(view.me.fatigue)),word(ScaleName::Stress,i32::from(view.me.stress)))),"{status}");
        // Who they are reads as their sheet does: the life outside, an age, and each trait held by its word and level.
        let sheet=&world.players[0].sheet;
        assert!(status.contains(&format!("Outside: {}\nBackground: {} · age {} · comfort food: {}\n",character::first_line(content,sheet.background,sheet.age),content.backgrounds[sheet.background.index()].title,sheet.age,content.comfort_foods[sheet.comfort_food.index()])),"{status}");
        for (kind,level) in &sheet.traits {assert!(status.contains(&format!("{} {}",content.traits[kind.index()].levels[0],scales::numeral(*level))),"{status}");}
        let mind=Inspect::Mind.read(&view,&world);
        let leanings:Vec<&str>=world.players[0].traits.iter().filter_map(|(axis,value)|character::temperament_word(content,*axis,*value).map(|(word,_)|word)).collect();
        assert!(leanings.contains(&content.traits[axes[1].index()].levels[3].as_str())&&leanings.len()<axes.len()&&mind.starts_with(&format!("Temperament: {}\n",leanings.join(" · "))),"an axis that leans is its word and one in the middle is left out: {mind}");
        // What a person acts on stays a number.
        assert!(status.contains(&format!("level {} · {} of {} XP toward the next · {} col",view.me.level,view.me.xp,view.me.xp_next,view.me.col)),"{status}");
        assert!(status.contains(&format!("drinks below {} of health",percent(i64::from(view.me.policy.potion_below.get())))),"{status}");
        // The whole reading holds every part but the list of beliefs, which it counts, and none of it counts in thousandths.
        let look=Inspect::Look.read(&view,&world);
        for part in [status.as_str(),&Inspect::Mind.read(&view,&world),&Inspect::Relationships.read(&view,&world)] {
            for line in part.lines() {assert!(look.contains(line.trim_start()),"the whole reading leaves out: {line}");}
        }
        let beliefs=Inspect::Beliefs(None).read(&view,&world);
        assert!(look.contains(&format!("Beliefs: {} held",view.beliefs.len()))&&beliefs.lines().count()==view.beliefs.len(),"{look}");
        assert!(look.starts_with(&format!("Day {}, ",view.time.day))&&look.contains(&content.locations[view.me.location.index()].name),"{look}");
        for told in [&look,&beliefs] {assert!(!told.contains('‰')&&!told.to_lowercase().contains("permille"),"{told}");}
        assert!(!view.beliefs.is_empty()&&!view.relationships.is_empty(),"the reading was of someone who believes things and knows people");
        let belief=&view.beliefs[0];
        let age=i32::try_from((world.time.0-belief.learned.0)/1440).unwrap();
        assert!(beliefs.contains(&format!(": {}, {}; ",word(ScaleName::BeliefConfidence,i32::from(belief.confidence.get())),word(ScaleName::BeliefAge,age))),"a belief by how sure and how old: {beliefs}");
        // The map is counted in the whole reading and listed on its own: where they have stood, then a line to a way.
        let map=Inspect::Map.read(&view,&world);
        assert!(!view.map.places.is_empty()&&!view.map.ways.is_empty(),"the reading was of someone who has stood somewhere and seen a way out of it");
        assert!(look.contains(&format!("Map: {} place",view.map.places.len()))&&map.lines().count()==1+view.map.ways.len(),"{look}\n{map}");
        assert!(map.starts_with(&format!("Stood in: {} ({})",content.locations[view.map.places[0].index()].name,view.map.places[0].0)),"{map}");
        // What is known of someone as a person is said on their line.
        let (seen,at)=view.relationships.iter().find_map(|known|known.seen.map(|seen|(known.player,seen))).expect("someone they know has been seen somewhere");
        assert!(look.lines().any(|line|line.trim_start().starts_with(&format!("{} ({}): ",world.player_name(seen),seen.0))&&line.contains(&format!(" · last seen in {} ({}) on day {}",content.locations[at.at.index()].name,at.at.0,at.time.day()))),"{look}");
        let known=&view.relationships[0];
        assert!(look.contains(&format!("{} ({}): warmth {} · trust {} · respect {}",world.player_name(known.player),known.player.0,word(ScaleName::Warmth,i32::from(known.affinity)),word(ScaleName::Trust,i32::from(known.trust)),word(ScaleName::Respect,i32::from(known.respect)))),"{look}");
    }

    #[test]
    fn a_water_is_shown_by_the_number_a_line_is_cast_with() {
        let mut world=world();
        let (plain,hidden)=(world.content.waters.iter().find(|water|!water.hidden).expect("the floor has a water in plain sight").clone(),world.content.waters.iter().find(|water|water.hidden).expect("and one that is hidden").clone());
        world.players[0].body.location=plain.location;
        let view=world.observe(PlayerId(0));
        let left=view.here.life.waters.iter().find(|seen|seen.water==plain.id).expect("a plain water is seen by whoever stands at it").stock;
        let look=Inspect::Look.read(&view,&world);
        assert!(look.contains(&format!("Waters: {} ({}), {left} fish left today",plain.name,plain.id.0)),"{look}");
        assert!(matches!(crate::client::parse(&format!("fish {} 2h",plain.id.0),&view,&world).unwrap(),crate::client::Command::Action(a2_protocol::Action::Fish {water,hours:2}) if water==plain.id));
        // A hidden water is not on the page of someone who was never shown it.
        world.players[0].body.location=hidden.location;
        let view=world.observe(PlayerId(0));
        assert!(!Inspect::Look.read(&view,&world).contains(&hidden.name));
    }

    #[test]
    fn the_wire_form_of_every_inspection_is_the_protocol_values_own() {
        let world=world();let view=world.observe(PlayerId(0));
        assert_eq!(Inspect::Look.json(&view).unwrap(),serde_json::to_value(&view).unwrap());
        assert_eq!(serde_json::from_value::<Observation>(Inspect::Look.json(&view).unwrap()).unwrap(),view,"a controller reads back exactly what the simulation gave");
        assert_eq!(Inspect::Status.json(&view).unwrap(),serde_json::to_value(&view.me).unwrap());
        assert_eq!(Inspect::Mind.json(&view).unwrap(),serde_json::to_value(&view.mind).unwrap());
        assert_eq!(Inspect::Map.json(&view).unwrap(),serde_json::to_value(&view.map).unwrap());
        assert_eq!(Inspect::Relationships.json(&view).unwrap(),serde_json::to_value(&view.relationships).unwrap());
        let kind=view.beliefs[0].fact.kind;
        let of_kind=Inspect::Beliefs(Some(kind)).json(&view).unwrap();
        assert_eq!(of_kind.as_array().unwrap().len(),view.beliefs.iter().filter(|belief|belief.fact.kind==kind).count());
        assert!(Inspect::Status.json(&view).unwrap()["skills"][0]["proficiency"].is_u64(),"the protocol still carries integers");
    }

    #[test]
    fn text_incident_inspection_shows_observed_claims_in_order_and_keeps_withdrawn_status() {
        let world=world();let mut view=world.observe(PlayerId(0));
        let kind=world.content.incidents.first().expect("the pack has an incident kind").id;
        let incident=|doer,target,day,source,status|Incident {kind,doer,target,day,place:None,source,evidence:EvidenceStatus::default().into(),confidence:Permille::ONE,hops:0,learned:SimTime(50),status};
        view.me.incidents=vec![
            incident(PlayerId(3),Some(PlayerId(4)),12,IncidentSource::Saw,IncidentStatus::Held),
            incident(PlayerId(5),None,8,IncidentSource::Told {by:PlayerId(6)},IncidentStatus::Withdrawn),
        ];
        let lines=Inspect::Incidents.read(&view,&world);
        assert_eq!(lines.lines().count(),2,"{lines}");
        assert!(lines.lines().next().unwrap().contains(&format!("{} · doer 3 · target 4 · day 12 · source saw · status held",world.content.incidents[kind.index()].name)),"{lines}");
        assert!(lines.lines().nth(1).unwrap().contains(&format!("{} · doer 5 · target none · day 8 · source told by 6 · status withdrawn",world.content.incidents[kind.index()].name)),"{lines}");
        assert_eq!(Inspect::Incidents.json(&view).unwrap(),serde_json::to_value(&view.me.incidents).unwrap());
        view.me.incidents.clear();
        assert_eq!(Inspect::Incidents.read(&view,&world),"No incidents held.");
        assert_eq!(Inspect::Incidents.json(&view).unwrap(),serde_json::json!([]));
    }

    #[test]
    fn a_turns_result_and_a_journal_are_said_plainly() {
        assert_eq!(report(&TurnReport {act_failures:vec![],action_failure:None}),"Done.");
        assert_eq!(report(&TurnReport {act_failures:vec![(1,Failure::InsufficientCol)],action_failure:Some(Failure::UnknownRoute)}),"Act 1 did not happen: insufficient-col\nThe action did not happen: unknown-route");
        let mut world=world();
        assert_eq!(journal(&[],&world),"Nothing recorded.");
        world.run_until(SimTime(3*1440));
        let (player,entries)=world.players.iter().map(|player|(player.id,world.journal(player.id))).find(|(_,entries)|entries.iter().any(|entry|!entry.reasons.is_empty())).expect("someone did something for a reason in three days");
        let told=journal(&entries,&world);
        assert_eq!(told.lines().count(),entries.len());
        let reasoned=entries.iter().position(|entry|!entry.reasons.is_empty()).unwrap();
        let line=told.lines().nth(reasoned).unwrap();
        assert!(line.starts_with(&format!("Day {} · #{} ",entries[reasoned].time.day(),entries[reasoned].event.0))&&line.contains(world.player_name(player)),"{line}");
        for reason in &entries[reasoned].reasons {
            let named=a2_analysis::history::reason_text(&world,reason);
            assert!(line.contains(&named)&&!line.contains(&format!("{named} {:+}",reason.weight)),"a reason is named, and its weight is the trace's to show: {line}");
        }
    }
}

/// What is plain to see of how someone is hurt, as it follows their name in a list.
fn hurt_words(hurt:a2_protocol::Hurt)->String {
    let mut out=String::new();
    if hurt.bleeding {out.push_str(", bleeding out");}
    if hurt.infection>0 {out.push_str(&format!(", infected (stage {})",hurt.infection));}
    if hurt.open>0 {out.push_str(&format!(", {} open wound{} ({})",hurt.open,if hurt.open==1 {""} else {"s"},a2_sim::life::medicine::dressing_word(hurt.dressing)));}
    if hurt.unset {out.push_str(", a wound unset");}
    out
}
