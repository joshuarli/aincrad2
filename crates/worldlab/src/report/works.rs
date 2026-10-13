//! Notable works: what a history tells beside its kept fights. A catch, a piece of work,
//! a book, a home or a broken nerve that few in the world had is listed on the page and
//! opens a sheet saying who, where, when, how rare it was, the rule and the figures it
//! came by, and the rest of its story. Which works are notable is `a2_analysis::works`'s
//! to say; this only words them.
use super::assets::html;
use std::collections::{BTreeMap,BTreeSet};
use a2_analysis::scales::{numeral,percent};
use a2_analysis::works::{self,Field,Work};
use a2_base::SimTime;
use a2_base::fixed::mul_div;
use a2_base::ids::{EventId,ItemKindId,LocationId,PlayerId,SkillId,TraitId};
use a2_content::runtime::{ChronicleName,FactName,ScaleName,SkillName};
use a2_content::{IngredientNeed,ItemRarity,Made,Origin,RecipeDef};
use a2_sim::state::ChronicleEvent;
use super::codex::Term;
use minijinja::{context,Value};
use super::sheets::{Ctx,Entry,Facts,Ref};
use super::skeleton::Skeleton;
use super::{escape,grouped,rarity_name,readable};
use crate::storage::SavedRun;

/// The most works a page lists of one field, and of one kind of event among them.
pub(super) const PER_FIELD:usize=3;
pub(super) const PER_KIND:usize=2;
/// The most events of a work's story its sheet lists.
const STORY_LINES:usize=5;
/// The most figures of the rule and the numbers a work came by that its sheet lists before it says how many more there are.
const FIGURE_ROWS:usize=5;
/// Where on a sale's line of how rare it was a marker's words stop being centered on it and begin at it, in tenths of a percent: nearer
/// the start than this they would run off the sheet's edge.
const NEAR_START_TENTHS:i64=100;
/// The most names a figure of a work lists on its line.
const NAMES_LISTED:usize=5;

/// Which of a history's notable things a list holds: what happened, or what was made.
#[derive(Clone,Copy,PartialEq,Eq)]
pub(super) enum Shelf {Events,Works}
impl Shelf {
    pub(super) const fn title(self)->&'static str {match self {Shelf::Events=>"Notable events",Shelf::Works=>"Notable works"}}
    pub(super) const fn anchor(self)->&'static str {match self {Shelf::Events=>"events",Shelf::Works=>"works"}}
    fn holds(self,work:&Work)->bool {work.is_tangible()==(self==Shelf::Works)}
}

/// The notable works of one history, by the event each is told at.
pub(super) struct WorkIndex {works:Vec<Work>,by_event:Vec<(EventId,usize)>}
impl WorkIndex {
    pub(super) fn new(saved:&SavedRun)->Self {
        let works=works::notable(&saved.world,&saved.content);
        let mut by_event:Vec<_>=works.iter().enumerate().map(|(index,work)|(work.event,index)).collect();
        // More than one notable work can refer to an event; the last one owns its sheet.
        by_event.sort_unstable();by_event.reverse();by_event.dedup_by_key(|(event,_)|*event);by_event.reverse();
        Self {works,by_event}
    }
    fn of(&self,event:EventId)->Option<&Work> {self.by_event.binary_search_by_key(&event,|(id,_)|*id).ok().map(|at|&self.works[self.by_event[at].1])}
}

fn day_and_hour(time:SimTime)->String {format!("Day {}, {:02}:{:02}",time.day(),time.minute_of_day()/60,time.minute_of_day()%60)}
pub(super) fn capital(text:&str)->String {let mut letters=text.chars();letters.next().map_or_else(String::new,|first|first.to_uppercase().chain(letters).collect())}
pub(super) fn col(amount:impl Into<i64>)->String {format!("{} col",grouped(u64::try_from(amount.into().max(0)).expect("nonnegative")))}
/// An amount of col as a figure that carries the color money has wherever a sheet says it.
pub(super) fn money(amount:impl Into<i64>)->String {format!("<span class=\"money\">{}</span>",col(amount))}
/// One row of a section whose short muted detail (a day, a span of days) stands at its right edge. `told` and `detail` are markup.
pub(super) fn detail_row(told:&str,detail:&str)->String {format!("<div class=\"row\"><span>{told}</span><span class=\"detail\">{detail}</span></div>")}
/// What closes a short list that has more behind it: a line that says how many, where there is nothing to open.
pub(super) fn more_line(said:&str)->String {format!("<span class=\"left-out\">{}</span>",escape(said))}
/// Rows of (day, told) with the ones that read alike on one day made one, which then says how many: a row gives the day and
/// not the minute, so two events of the same words are otherwise the same line over again. Each row keeps its first place.
pub(super) fn fold_alike<T>(rows:Vec<(String,String,T)>)->Vec<(String,String,T)> {
    let mut folded:Vec<(String,String,T,usize)>=Vec::new();
    for (day,told,rest) in rows {
        match folded.iter_mut().find(|(seen_day,seen_told,..)|*seen_day==day&&*seen_told==told) {Some(row)=>row.3+=1,None=>folded.push((day,told,rest,1))}
    }
    folded.into_iter().map(|(day,told,rest,times)|(day,if times>1 {format!("{told} ×{times}")} else {told},rest)).collect()
}
/// The words a fragment of markup is read as, with its tags taken away.
pub(super) fn spoken(markup:&str)->String {
    let mut out=String::new();let mut in_tag=false;
    for letter in markup.chars() {match letter {'<'=>in_tag=true,'>'=>in_tag=false,_ if !in_tag=>out.push(letter),_=>{}}}
    out
}
/// A count with its noun, the digits grouped: "1 way", "2 ways", "1,718 ways".
/// A recorded whole number as a figure of the page: thousands set apart, a minus sign where negative.
pub(super) fn figure(raw:impl Into<i64>)->String {let raw=raw.into();format!("{}{}",if raw<0 {"−"} else {""},grouped(raw.unsigned_abs()))}
pub(super) fn plural(count:impl Into<i64>,one:&str,many:&str)->String {
    let count=count.into();
    format!("{}{} {}",if count<0 {"−"} else {""},grouped(count.unsigned_abs()),if count==1 {one} else {many})
}

impl<'a> Ctx<'a> {
    pub(super) fn chronicled(&self,id:EventId)->&'a ChronicleEvent {&self.saved.world.chronicle[id.index()]}
    /// The works a tab would list were its stretch the whole of this history, each with its minute.
    pub(super) fn listed_works(&self,shelf:Shelf)->Vec<(EventId,SimTime)> {
        works::shown(&self.works.works,|work|shelf.holds(work),PER_FIELD,PER_KIND).into_iter().map(|work|(work.event,self.chronicled(work.event).time)).collect()
    }
    fn work(&self,id:EventId)->&Work {self.works.of(id).expect("a mentioned work is one of the history's")}
    /// How a work ranks among the history's, by its rarity, weight and what came of it: higher is the more notable.
    pub(super) fn work_score(&self,id:EventId)->i64 {self.work(id).score}
    /// What sets a work above the rest in a word: it is the largest of its kind, or the first of it.
    pub(super) fn work_standing(&self,id:EventId)->Option<&'static str> {
        let work=self.work(id);
        if work.largest.is_some() {Some("largest")} else if work.first {Some("first")} else {None}
    }
    /// The field a work's chip is tinted by.
    pub(super) fn work_field(&self,id:EventId)->&'static str {self.work(id).field.name()}

    /// What the chronicle says of an event, with the people, places and things it names as
    /// links. A kind whose template says something this does not know how to link is told
    /// in the chronicle's own plain words.
    pub(super) fn told_event(&self,event:&ChronicleEvent)->String {
        let saved=self.saved;let content=&saved.content;
        // A death's own line is the monument's; in another story it is the plain fact.
        if content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Death)&&let Some(dead)=event.actors.first() {
            return format!("{} died in {}.",self.mention(Ref::Player(*dead)),self.mention(Ref::Location(event.location)));
        }
        // A boss's fall and its changes of form are told from the fight, as every other surface tells them.
        if let Some(fall)=a2_analysis::episodes::fall_at(&saved.world,content,event.id.index()) {return super::rich(self,&super::told::fall_said(saved,&fall));}
        if content.runtime.chronicle_name(event.kind)==Some(ChronicleName::BossSurprise) {return super::rich(self,&super::told::surprise_said(saved,&[event]));}
        // A promise sworn to oneself is the leader's own dues, not a promise between people.
        if self.is_promise_to_self(event) {return self.say_html("promise-to-self",&[("{who}",self.mention(Ref::Player(event.actors[0])))]);}
        // A trade's event does not hold what it came to; the terms it closed do.
        if content.runtime.chronicle_name(event.kind)==Some(ChronicleName::FairTrade)&&let [first,second]=event.actors[..] {
            return self.say_plain("work-row-and-traded-as-they-had",&[("{first}",(self.mention(Ref::Player(first))).to_string()),("{second}",(self.mention(Ref::Player(second))).to_string()),("{event}",(col(works::traded_col(&saved.world,event))).to_string())]);
        }
        // Why someone did it is the decision trace's to say; a work is told without it.
        let plain=||escape(&a2_analysis::history::sentence(&saved.world,event,&[]));
        // An event the record tells by another template is told by it, as the plain history does.
        if let Some(retelling)=a2_analysis::retelling::retelling(&saved.world,event) {return self.retold_html(&retelling);}
        let Some(sentence)=saved.world.telling.sentence(event.kind) else {return plain();};
        // The clauses a sentence keeps or drops for what the event recorded are settled before its tokens are read.
        let template=a2_sim::World::counted_nouns(&content.chronicle_kinds[event.kind.index()],event,a2_sim::World::optional_clauses(&a2_analysis::history::without_reasons(sentence),&content.chronicle_kinds[event.kind.index()],event));
        let (mut out,mut rest)=(String::new(),template.as_str());
        while let Some(open)=rest.find('{') {
            out.push_str(&escape(&rest[..open]));
            let Some(close)=rest[open..].find('}') else {return plain();};
            let Some(said)=self.token(event,&rest[open+1..open+close]) else {return plain();};
            // A sentence cannot know the sound of the noun it is given, whether the noun is linked or not.
            out=a2_base::prose::agree_trailing(&out,&spoken(&said));
            out.push_str(&said);rest=&rest[open+close+1..];
        }
        out.push_str(&escape(rest));out
    }
    /// A retold template with each person, place and band it names as a link.
    fn retold_html(&self,retelling:&a2_analysis::retelling::Retelling)->String {
        use a2_analysis::retelling::Named;
        // A work is told without why; the reasons a retold sentence would give are left off.
        let mut out=escape(&a2_analysis::history::without_reasons(&retelling.template));
        for (token,named) in &retelling.tokens {
            let said=match named {
                Named::People(people)=>{
                    let names:Vec<String>=people.iter().map(|id|self.mention(Ref::Player(*id))).collect();
                    if names.is_empty() {String::new()} else {a2_sim::World::people_listed(&names)}
                },
                Named::Place(place)=>self.mention(Ref::Location(*place)),
                Named::Band(group)=>self.mention(Ref::Group(*group)),
                Named::Words(words)=>escape(words),
            };
            out=out.replace(&format!("{{{token}}}"),&said);
        }
        out
    }
    /// One token of a chronicle template, as markup. This follows the world's own reading
    /// of a template (`World::event_words`) token for token, naming what it can link.
    fn token(&self,event:&ChronicleEvent,token:&str)->Option<String> {
        use a2_content::{ChronicleDomain,ChronicleFieldSlot,ChronicleValueType};
        let (saved,content)=(self.saved,&self.saved.content);
        let schema=&content.chronicle_kinds[event.kind.index()].schema;
        let person=|id:&PlayerId|self.mention(Ref::Player(*id));
        // Single roles come first and fill one actor slot each; a group is every slot from its own on.
        if let Some(at)=schema.roles.iter().position(|role|role.name==token) {
            return Some(match schema.roles[at].value_type {
                ChronicleValueType::Group {..}=>{
                    let names:Vec<String>=event.actors.get(at..).unwrap_or_default().iter().map(person).collect();
                    a2_sim::World::people_listed(&names)
                }
                _=>event.actors.get(at).map_or_else(||"nobody".to_owned(),person),
            });
        }
        let held=|item:a2_base::ids::ItemId|self.mention_as(Ref::Gear(item),&content.items[saved.world.items[item.index()].kind.index()].name);
        let typed=|value_type:ChronicleValueType,raw:i32|match value_type {
            ChronicleValueType::Id(ChronicleDomain::Group)=>{
                let group=a2_base::ids::GroupId(u32::try_from(raw).expect("group id is nonnegative"));
                // A founding names its founder already; the band is told by the name it was founded under.
                if content.runtime.chronicle_name(event.kind)==Some(ChronicleName::BandFounded) {self.mention_as(Ref::Group(group),&saved.world.groups[group.index()].title(&content.bands))} else {self.mention(Ref::Group(group))}
            },
            ChronicleValueType::Id(ChronicleDomain::Person)=>person(&PlayerId(u32::try_from(raw).expect("a person's id is nonnegative"))),
            ChronicleValueType::Id(ChronicleDomain::Location)=>self.mention(Ref::Location(a2_base::ids::LocationId(u16::try_from(raw).expect("a place's id fits")))),
            // What the world names by its pack name (a goal, a career) is said in words, without the hyphens.
            ChronicleValueType::Id(domain)=>escape(&super::readable(&saved.world.domain_words(domain,raw).unwrap_or_else(||raw.to_string()))),
            ChronicleValueType::Number=>figure(raw),
            _=>raw.to_string(),
        };
        if content.runtime.chronicle_name(event.kind)==Some(ChronicleName::GroupLootChanged)&&token=="policy" {return Some(a2_base::GroupLoot::ALL[usize::try_from(event.second.expect("loot policy is recorded")).expect("loot code is nonnegative")].name().replace('-'," "));}
        if content.runtime.chronicle_name(event.kind)==Some(ChronicleName::GroupLeft)&&token=="reason" {
            return Some(escape(a2_protocol::GroupLeaveReason::ALL[usize::try_from(event.second.expect("a departure names its reason")).expect("departure code is nonnegative")].words()));
        }
        let field=schema.fields.iter().find(|field|field.name==token);
        // A number the pack gives words for, one value at a time, is told in them.
        if let Some(field)=field.filter(|field|field.value_type==ChronicleValueType::Number) {
            let raw=match field.slot {ChronicleFieldSlot::Value=>Some(event.value),ChronicleFieldSlot::Second=>event.second,_=>None};
            if let Some(said)=raw.and_then(|raw|saved.world.number_words(&content.chronicle_kinds[event.kind.index()].name,&field.name,raw)) {return Some(escape(&said));}
        }
        // A kind's own words are words for its first number; every other field is said as what it names.
        if let Some(field)=field.filter(|field|field.slot!=ChronicleFieldSlot::Value) {
            return Some(match field.slot {
                ChronicleFieldSlot::Item|ChronicleFieldSlot::ItemKind=>event.item.map_or_else(||"nothing".to_owned(),held),
                ChronicleFieldSlot::Commitment=>event.commitment.map_or_else(||"nothing".to_owned(),|id|escape(&saved.world.promise_words(id))),
                ChronicleFieldSlot::Fact=>event.fact.map_or_else(||"nothing".to_owned(),|fact|self.fact_told(fact)),
                _=>event.second.map_or_else(||"nothing".to_owned(),|raw|typed(field.value_type,raw)),
            });
        }
        let named=usize::try_from(event.value).ok();
        let kind=|at:usize|content.items.get(at).map(|item|self.mention_as(Ref::Kind(item.id),&item.name));
        Some(match token {
            "loc"=>self.mention(Ref::Location(event.location)),
            "fish"|"thing"=>kind(named?)?,
            "held"|"item"=>held(event.item?),
            "made"=>match (event.item,self.things.lot_of(event.id)) {
                (Some(item),_)=>held(item),
                (None,Some(lot))=>{let made=&saved.world.lots[lot.index()];format!("{} of {}",made.count,self.mention_as(Ref::Lot(lot),&content.items[made.kind.index()].name))},
                (None,None)=>escape(&content.made_name(content.recipes.get(a2_sim::life::lots::made_of_value(event.value).0.index())?)),
            },
            "lot"=>{let (lot,qty)=a2_sim::life::lots::lot_of_value(event.value);format!("{qty} of {}",self.mention(Ref::Lot(lot)))},
            "trait"=>{let held=content.traits.get(named?)?;self.mention_as(Term::Trait(held.id),&held.title)},
            "trap"=>{let trap=content.traps.get(named?)?;self.mention_as(Term::Trap(trap.kind),&a2_analysis::expeditions::trap_words(content,event.value))},
            "room"=>escape(&a2_analysis::expeditions::room_words(content,event.value)),
            "chest"=>escape(&a2_sim::life::making::chest_words(content,content.chests.get(named?)?.id)),
            "recipe"=>escape(&content.recipe_word(event.value)),
            "pastime"=>escape(&content.pastimes.get(named?)?.title),
            "feast"=>escape(&content.feast_days.get(named?)?.title),
            "gear-grade"=>escape(content.grade_word(ScaleName::GearGrade,event.value)),
            "fare-grade"=>escape(content.grade_word(ScaleName::FareGrade,event.value)),
            // An injury is recorded as one number for the part and the wound; it is said as both.
            "injury"=>escape(&a2_sim::bridge::injury_words(&saved.battle,event.value)),
            "reasons"=>String::new(),
            // A number without its sign, for a clause that has already said which way it went.
            unsigned if unsigned.starts_with('+')=>match schema.fields.iter().find(|field|field.name==unsigned[1..])?.slot {
                ChronicleFieldSlot::Value=>grouped(u64::from(event.value.unsigned_abs())),
                ChronicleFieldSlot::Second=>grouped(u64::from(event.second?.unsigned_abs())),
                _=>return None,
            },
            "value"=>figure(event.value),
            _=>typed(field?.value_type,event.value),
        })
    }

    /// What a work is called on its chip and at the head of its sheet.
    pub(super) fn work_label(&self,id:EventId)->String {
        use ChronicleName as N;
        let saved=self.saved;let content=&saved.content;let work=self.work(id);let event=self.chronicled(id);
        let named=usize::try_from(event.value).ok();
        let noun=|name:&str|self.say_plain(&self.say_plain("work-row-work-noun",&[("{name}",(name).to_string())]),&[]);
        let thing=||named.and_then(|at|content.items.get(at)).map_or_else(||noun("something"),|item|item.name.clone());
        let held=||event.item.map_or_else(||noun("something"),|item|content.items[saved.world.items[item.index()].kind.index()].name.clone());
        let home=||named.and_then(|at|content.dwellings.get(at)).map_or_else(||noun("home"),|dwelling|dwelling.name.clone());
        let person=|index:usize|event.actors.get(index).map_or_else(||noun("someone"),|id|a2_analysis::history::player_name(&saved.world,content,*id).to_owned());
        let recipe=||works::recipe_of(&saved.world,content,work).map_or_else(||noun("something"),|recipe|content.made_name(recipe));
        let lifestyle=||named.and_then(|at|content.traits.get(at)).map_or_else(||noun("name"),|held|held.title.clone());
        let habit=||named.and_then(|at|content.habits.get(at)).map_or_else(||noun("habit"),|habit|habit.title.to_lowercase());
        let chest=||capital(&named.and_then(|at|content.chests.get(at)).map_or_else(||noun("chest"),|chest|a2_sim::life::making::chest_words(content,chest.id)));
        // The words of each kind are a template of the pack named for it, given only the things the kind names.
        let (name,tokens):(String,Vec<(&str,String)>)=match work.kind {
            N::HiddenWaterFound=>("hidden-water-found".into(),vec![("{water}",named.and_then(|at|content.waters.get(at)).map_or_else(||noun("hidden-water"),|water|water.name.clone()))]),
            N::RareCatch|N::TrophyCatch|N::NamedFishLost|N::NamedFishLanded|N::FineMeal|N::TasteOfHome|N::HarvestSpoiled|N::LastReaderDied=>(work.kind.name().into(),vec![("{thing}",thing())]),
            N::KeyTaken=>((if event.commitment.is_some() {"key-taken-to-order"} else {"key-taken"}).into(),vec![("{thing}",thing())]),
            N::WaterSecretSold|N::FirstDrunk|N::SecretSlipped|N::DrunkPromise|N::EstateBought|N::OutingBroken|N::Spar|N::VistaFound=>(work.kind.name().into(),Vec::new()),
            N::BecameDependent|N::GotOut=>(work.kind.name().into(),vec![("{habit}",habit())]),
            N::FinestYet=>(work.kind.name().into(),vec![("{recipe}",recipe()),("{craft}",works::recipe_of(&saved.world,content,work).map_or_else(||noun("work"),|recipe|readable(&content.skills[recipe.craft.index()].name)))]),
            N::Made=>(work.kind.name().into(),vec![("{recipe}",capital(&recipe()))]),
            N::RecipeFirst|N::MadeToOrder|N::RecipeWorkedOut|N::LessonGiven=>(work.kind.name().into(),vec![("{recipe}",recipe())]),
            N::MadeRare=>(work.kind.name().into(),vec![("{held}",held()),("{grade}",content.grade_word(ScaleName::GearGrade,event.value).to_owned())]),
            N::Masterwork|N::TakenApart|N::ProstheticMade|N::BookRead|N::BookBought|N::BookSold|N::BookLent|N::BookCopied|N::BookFound|N::BookLost=>(work.kind.name().into(),vec![("{held}",held())]),
            N::BatchOpened=>(work.kind.name().into(),vec![("{grade}",content.grade_word(ScaleName::FareGrade,event.value).to_owned())]),
            N::ChestOpened|N::ChestEmpty=>(work.kind.name().into(),vec![("{chest}",chest())]),
            N::HomeTaken|N::HouseholdFormed|N::HouseholdSplit|N::RentMissed|N::Evicted|N::HomeFurnished|N::HomeInherited|N::EstateSale|N::StoreEmptied=>(work.kind.name().into(),vec![("{home}",home())]),
            N::HeirNamed|N::NerveBroken=>(work.kind.name().into(),vec![("{person}",person(0))]),
            N::Grief=>(work.kind.name().into(),vec![("{person}",person(1))]),
            N::FairTrade=>(work.kind.name().into(),vec![("{col}",col(work.largest.map_or(0,|(came,_)|came)))]),
            N::Sell|N::Buy|N::FactSold=>(work.kind.name().into(),vec![("{col}",col(event.value))]),
            N::LifestyleEarned|N::LifestyleLost=>(work.kind.name().into(),vec![("{lifestyle}",lifestyle())]),
            N::FeastAlone=>(work.kind.name().into(),vec![("{feast}",named.and_then(|at|content.feast_days.get(at)).map_or_else(||noun("feast"),|feast|feast.title.clone()))]),
            _=>return capital(&readable(work.kind.name())),
        };
        self.say_plain(&self.say_plain("work-row-work-label",&[("{name}",(name).to_string())]),&tokens)
    }

    /// How rare a work was, in the figures it was chosen by.
    fn rarity(&self,work:&Work)->String {
        let people=self.saved.world.players.len();
        match (work.largest,work.times) {
            (Some((_,middle)),times)=>self.say_plain("works-rarity-largest",&[("{times}",grouped(u64::from(times))),("{middle}",col(middle))]),
            (None,1)=>self.say_plain("works-rarity-only",&[]),
            (None,times) if work.first=>self.say_plain("works-rarity-first",&[("{times}",grouped(u64::from(times)))]),
            (None,times)=>self.say_counted("works-rarity-among",people,&[("{times}",grouped(u64::from(times))),("{with}",grouped(u64::from(work.people)))]),
        }
    }

    /// Chips for the notable works among some evidence, after the fights' own.
    /// A run of names as one line: the first few, then how many more there were, so a household of thirty is a line and not a wall.
    fn names_listed(&self,names:Vec<String>)->String {
        let rest=names.len().saturating_sub(NAMES_LISTED);
        let shown=names.into_iter().take(NAMES_LISTED).collect::<Vec<_>>().join(" · ");
        if rest>0 {format!("{shown} · {}",escape(&self.say_counted("sheet-more-unlisted",rest,&[])))} else {shown}
    }
    /// Chips for the notable works among some evidence that `shown` does not hold yet; they are held after.
    pub(super) fn work_chips_new(&self,evidence:&[EventId],shown:&mut BTreeSet<EventId>)->String {
        let chips:Vec<_>=evidence.iter().filter(|event|self.works.of(**event).is_some()&&shown.insert(**event)).map(|event|self.mention(Ref::Work(*event))).collect();
        if chips.is_empty() {String::new()} else {self.fight_chips(chips.join(" "))}
    }

    /// A notable work's tint follows its authored consequence, with dependence and
    /// recovery called out directly because those chronicles carry no karma rule.
    pub(super) fn work_valence_attr(&self,id:EventId)->String {
        use ChronicleName as N;
        let event=self.chronicled(id);
        let amount=match self.work(id).kind {
            N::BecameDependent=>-1,
            N::GotOut=>1,
            _=>{
                let kind=&self.saved.content.chronicle_kinds[event.kind.index()];
                kind.consequences.iter().filter_map(|consequence|match consequence {
                    a2_content::ChronicleConsequence::Karma {role,amount}=>{
                        let role=usize::from(*role);
                        event.actors.get(role).map(|_|i64::from(*amount).signum())
                    },
                    _=>None,
                }).sum::<i64>()
            },
        };
        match amount.signum() {1=>self.data("valence","good"),-1=>self.data("valence","bad"),_=>String::new()}
    }

    /// Whether `part` is another fact or guide of the sale `event` is one of. Each is recorded at the whole sale's
    /// price, so a sheet that told them all would show one price once per leg; the sheet's figures list the goods.
    pub(super) fn is_leg_of_same_sale(&self,event:&ChronicleEvent,part:&ChronicleEvent)->bool {
        let sold=|event:&ChronicleEvent|matches!(self.saved.content.runtime.chronicle_name(event.kind),Some(ChronicleName::FactSold|ChronicleName::GuideSold));
        part.id!=event.id&&event.commitment.is_some()&&part.commitment==event.commitment&&sold(event)&&sold(part)
    }

    pub(super) fn work_sheet(&self,id:EventId)->Entry {
        use ChronicleName as N;
        let saved=self.saved;let work=self.work(id).clone();let event=self.chronicled(id);
        let title=self.work_label(id);let rarity=self.rarity(&work);
        let told=a2_analysis::history::sentence(&saved.world,event,&[]).replace(" ()","");
        let lede=self.told_event(event);
        // The opening line says who and where with their links; the strip says them only where it did not.
        let in_lede=|target:Ref|lede.contains(&format!("data-ref=\"{}\"",target.key()));
        let mut sheet=Skeleton::new(&lede);
        let unsaid:Vec<String>=event.actors.iter().filter(|actor|!in_lede(Ref::Player(**actor))).map(|actor|self.mention(Ref::Player(*actor))).collect();
        if !unsaid.is_empty() {sheet=sheet.highlight("Who",unsaid.join(" · "));}
        if !in_lede(Ref::Location(event.location)) {sheet=sheet.highlight("Where",self.mention(Ref::Location(event.location)));}
        sheet=sheet.highlight("When",day_and_hour(event.time));
        let commitment=event.commitment.and_then(|id|saved.world.standing.commitments.get(id.index()));
        // A sale tells how rare it was as a place on a line from nothing to its own price, under a claim that names what was sold and
        // how many there were; every other work says it in a sentence.
        let sold_noun=match work.kind {N::FactSold|N::Sell|N::WaterSecretSold|N::BookSold=>Some("sales"),N::Buy|N::EstateBought=>Some("purchases"),_=>None};
        let track=sold_noun.zip(work.largest).filter(|(_,(came,_))|*came>0);
        // The road a sale was of is drawn as the route itself, which says what was agreed and what the rest of its story told.
        let road=if work.kind==N::FactSold {commitment.map(|commitment|self.sold_road(commitment)).filter(|places|places.len()>1)} else {None};
        if track.is_none() {sheet=sheet.highlight("How rare",capital(&rarity));}
        // A sale's purse is what the seller held when the floor fell, not at the end of the run, and how it stands is a tag.
        let sale=matches!(work.kind,N::FactSold)&&road.is_some();
        if sale {
            if let Some(who)=event.actors.first() {
                sheet=sheet.highlight(format!("{}'s purse {}",escape(a2_analysis::history::player_name(&saved.world,&saved.content,*who)),self.moment.when(&saved.world.telling)),col(saved.world.players[who.index()].wallet));
            }
            if let Some((stands,tone))=commitment.map(|commitment|self.commitment_stands(commitment)) {
                sheet=sheet.highlight("How it stands",format!("<span class=\"tag{}\">{}</span>",if tone.is_empty() {String::new()} else {format!(" {tone}")},escape(&stands)));
            }
        }
        if let Some(places)=&road {
            let stops:Vec<Value>=places.iter().map(|place|context! {ground=>super::timeline::ground(saved.content.locations[place.index()].kind),place=>html(self.mention(Ref::Location(*place)))}).collect();
            sheet=sheet.section("route","What was sold: the road, one leg at a time",None,self.assets.render("work-parts.html",context! {view=>"route",stops}));
        }
        if let Some((noun,(came,middle)))=track {
            let at=|price:i64|{let tenths=mul_div(price.clamp(0,came),1000,came);format!("{}.{}",tenths/10,tenths%10)};
            let heading=format!("The largest of {} {noun} in this world",grouped(u64::from(work.times)));
            sheet=sheet.section("rarity",heading,None,self.assets.render("work-parts.html",context! {view=>"track",middle_at=>at(middle),near_start=>mul_div(middle.clamp(0,came),1000,came)<NEAR_START_TENTHS,middle=>col(middle),price=>col(came)}));
        }
        if !sale {
            // What it was by, as rows: the figure at the left and what it is of at the right, the first few and then how many more.
            let mut figures=self.figures(&work,event);
            if let Some(commitment)=commitment {figures=self.terms(figures,commitment);}
            let figures=figures.rows();
            let said=|value:&Value,name:&str|value.get_attr(name).map_or_else(|_|String::new(),|held|held.to_string());
            let mut rows:String=figures.iter().take(FIGURE_ROWS).map(|row|detail_row(&said(row,"value"),&said(row,"label"))).collect();
            if figures.len()>FIGURE_ROWS {rows.push_str(&more_line(&self.say_counted("sheet-more-unlisted",figures.len()-FIGURE_ROWS,&[])));}
            sheet=sheet.section("figures","Figures",None,rows);
            if !work.story.is_empty() {
                // What happened to a thing is told as the thing's own story tells it.
                let story:Vec<EventId>=work.story.iter().copied().filter(|part|!self.is_leg_of_same_sale(event,self.chronicled(*part))).collect();
                let lines=fold_alike(story.iter().map(|part|{let part=self.chronicled(*part);(format!("Day\u{a0}{}",part.time.day()),part.item.and_then(|item|self.thing_step(item,part.id)).unwrap_or_else(||self.told_event(part)),())}).collect());
                let mut rest:String=lines.iter().take(STORY_LINES).map(|(day,told,())|detail_row(told,day)).collect();
                if lines.len()>STORY_LINES {rest.push_str(&more_line(&self.say_plain("work-row-and-more-of-the-same",&[("{STORY_LINES}",(lines.len()-STORY_LINES).to_string())])));}
                if !story.is_empty() {sheet=sheet.section("story","The rest of it",None,rest);}
            }
        }
        let body=sheet.html(self.assets);
        Entry {kind:"work",eyebrow:format!("{} · {}",if work.is_tangible() {"Notable work"} else {"Notable event"},work.field.title().to_lowercase()),title,tip:format!("Day {} · {told} · {}",event.time.day(),capital(&rarity)),body,attrs:format!("{}{}",self.data("field",work.field.name()),self.work_valence_attr(id))}
    }

    /// The rule a work came by and the figures in it, from the packs and from what the
    /// world kept. Whatever is read of a person is as it stands at this history's moment.
    fn figures(&self,work:&Work,event:&ChronicleEvent)->Facts {
        use ChronicleName as N;
        let saved=self.saved;let content=&saved.content;let world=&saved.world;
        let named=usize::try_from(event.value).ok();
        let who=event.actors.first().copied();
        let name=|id:PlayerId|escape(a2_analysis::history::player_name(world,content,id));
        let skill=|id:PlayerId,skill:SkillId|world.players[id.index()].proficiency.get(&skill).map_or(0,|held|i64::from(held.get()));
        let stands=|id:PlayerId,craft:SkillId|self.say_plain("works-stands",&[("{skill}",skill(id,craft).to_string()),("{craft}",self.mention(Term::Skill(craft))),("{when}",self.moment.when(&self.saved.world.telling).to_string())]);
        let thing=|kind:ItemKindId|self.mention(Ref::Kind(kind));
        let mut facts=Facts::default();
        match work.kind {
            N::RareCatch|N::TrophyCatch|N::NamedFishLost|N::NamedFishLanded=>{
                let Some(fish)=named.and_then(|at|content.items.get(at)) else {return facts;};
                let rules=&content.angling;
                facts=facts.add("The fish",self.say_plain("works-fish-row",&[("{fish}",thing(fish.id)),("{rarity}",rarity_name(fish.rarity).to_owned()),("{price}",col(fish.sell_price))]));
                for water in content.waters.iter().filter(|water|water.location==event.location) {
                    let Some(line)=water.catches.iter().find(|line|line.fish==fish.id) else {continue;};
                    let total:i64=water.catches.iter().map(|line|i64::from(line.weight)).sum();
                    let mut asks=vec![self.say_plain("works-bites-share",&[("{share}",percent(mul_div(i64::from(line.weight),1000,total.max(1)))),("{water}",escape(&water.name))]),self.say_plain("works-bites-fishing",&[("{level}",line.min_proficiency.to_string())])];
                    if let Some((from,to))=line.hours {asks.push(self.say_plain("works-bites-hours",&[("{from}",from.to_string()),("{to}",to.to_string())]));}
                    if let Some(weather)=line.weather {asks.push(self.say_plain("works-bites-weather",&[("{weather}",weather.name().to_owned())]));}
                    if let Some(bait)=line.bait {asks.push(self.say_plain("works-bites-bait",&[("{bait}",thing(bait))]));}
                    if content.tools.iter().any(|tool|tool.opens.contains(&fish.id)) {asks.push(self.say_plain("works-bites-rod",&[]));}
                    facts=facts.add("Where it bites",asks.join(" · "));
                    let tally=&world.waters[water.id.index()].tally;
                    let landed:u32=tally.caught[fish.rarity as usize].iter().sum();
                    let mut kept=self.say_plain("works-water-kept",&[("{hours}",self.say_counted("works-hours",tally.hours,&[])),("{water}",escape(&water.name)),("{when}",self.moment.when(&self.saved.world.telling).to_string()),("{empty}",grouped(u64::from(tally.empty))),("{landed}",self.say_counted("works-fish",landed,&[]))]);
                    if water.named_fish==Some(fish.id) {kept.push_str(&self.say_plain("works-water-named",&[("{fish}",escape(&fish.name)),("{times}",self.say_counted("places-times",tally.hooked,&[])),("{lost}",tally.lost.to_string()),("{landed}",tally.landed.to_string())]));}
                    facts=facts.add("The water",kept);
                    if matches!(work.kind,N::RareCatch|N::TrophyCatch) {
                        facts=facts.add("How good a catch is",self.say_plain("works-catch-grade",&[("{step}",rules.grade_step.to_string()),("{level}",line.min_proficiency.to_string()),("{luck}",percent(i64::from(rules.grade_luck)))]));
                    }
                }
                if matches!(work.kind,N::NamedFishLost|N::NamedFishLanded) {
                    let strength=content.fish.iter().find(|def|def.item==fish.id).and_then(|def|def.strength).unwrap_or(0);
                    facts=facts.add("The fight",self.say_counted("works-fight",rules.contest_rounds,&[("{even}",percent(i64::from(rules.contest_even))),("{rod}",percent(i64::from(rules.rod_pull))),("{strength}",strength.to_string()),("{floor}",percent(i64::from(rules.contest_floor))),("{cap}",percent(i64::from(rules.contest_cap)))]));
                    if let (Some(id),Some(fishing))=(who,content.runtime.skill(SkillName::Fishing)) {
                        let round=(i64::from(rules.contest_even)+skill(id,fishing)-i64::from(strength)).clamp(i64::from(rules.contest_floor),i64::from(rules.contest_cap));
                        let all=(0..rules.contest_rounds).fold(1000,|held,_|mul_div(held,round,1000));
                        facts=facts.add(format!("{}'s odds",name(id)),self.chance_tip(a2_content::DrawKind::FishContest,self.say_plain("works-odds",&[("{stands}",stands(id,fishing)),("{round}",percent(round)),("{all}",percent(all))])));
                    }
                } else if let (Some(id),Some(fishing))=(who,content.runtime.skill(SkillName::Fishing)) {
                    let best=world.players[id.index()].larder.angling.records.iter().find(|record|record.fish==fish.id).map(|record|record.grade);
                    let worth=|grade:u8|col(mul_div(i64::from(fish.sell_price),i64::from(rules.worth_by_grade[usize::from(grade.clamp(1,5))-1]),1000));
                    facts=facts.add(format!("{}'s hand",name(id)),format!("{}{}",stands(id,fishing),best.map_or(String::new(),|grade|self.say_plain("works-hand-best",&[("{fish}",escape(&fish.name)),("{grade}",numeral(grade).to_string()),("{worth}",worth(grade))]))));
                }
            },
            N::HiddenWaterFound=>{
                let Some(water)=named.and_then(|at|content.waters.get(at)) else {return facts;};
                let knowing=content.runtime.fact(FactName::HiddenWater).map_or(0,|kind|world.players.iter().filter(|player|player.beliefs.iter().any(|belief|belief.key.kind==kind&&belief.key.a==u32::from(water.id.0)&&belief.value!=0)).count());
                let tally=&world.waters[water.id.index()].tally;
                let landed:u32=tally.caught.iter().flatten().sum();
                facts=facts.add("The water",escape(&water.describe))
                    .add("Finding it",self.say_plain("works-finding-water",&[("{share}",percent(i64::from(content.angling.find_base)))]))
                    .add("Who knows of it",self.say_counted("works-who-knows",world.players.len(),&[("{knowing}",knowing.to_string()),("{when}",self.moment.when(&self.saved.world.telling).to_string())]))
                    .add("What it has given",self.say_plain("works-water-given",&[("{hours}",self.say_counted("works-hours",tally.hours,&[])),("{fish}",self.say_counted("works-fish",landed,&[])),("{when}",self.moment.when(&self.saved.world.telling).to_string())]));
                if let Some(fish)=water.named_fish {facts=facts.add("Its great fish",thing(fish));}
            },
            N::FairTrade=>if let Some(id)=who {facts=facts.add(format!("{}'s purse",name(id)),self.say_plain("works-purse",&[("{col}",col(world.players[id.index()].wallet)),("{when}",self.moment.when(&self.saved.world.telling).to_string())]));},
            N::WaterSecretSold|N::BookSold|N::EstateBought|N::Sell|N::Buy|N::FactSold=>{
                facts=facts.add("The price",col(event.value));
                if matches!(work.kind,N::Sell|N::Buy) {
                    // Only a thing that is one of a kind is named by the sale; loot and stock go over the counter uncounted.
                    facts=facts.add("What changed hands",match event.item {
                        Some(item)=>{let piece=&world.items[item.index()];format!("{}{}",self.mention(Ref::Gear(item)),if piece.grade>0 {self.say_plain("works-grade-suffix",&[("{grade}",numeral(piece.grade).to_string())])} else {String::new()})},
                        None=>self.say_plain("works-sale-uncounted",&[]),
                    });
                }
                if let Some(id)=who {facts=facts.add(format!("{}'s purse",name(id)),self.say_plain("works-purse",&[("{col}",col(world.players[id.index()].wallet)),("{when}",self.moment.when(&self.saved.world.telling).to_string())]));}
                if work.kind==N::BookSold {facts=self.book_figures(facts,event);}
            },
            N::FineMeal|N::TasteOfHome=>{
                let Some(dish)=named.and_then(|at|content.items.get(at)) else {return facts;};
                let served=content.dishes.iter().find(|def|def.item==dish.id);
                facts=facts.add("The dish",format!("{}{}",thing(dish.id),served.and_then(|def|def.price).map_or(String::new(),|price|self.say_plain("works-dish-price",&[("{price}",col(price))]))));
                if let (N::TasteOfHome,Some(id))=(work.kind,who) {
                    facts=facts.add(self.say_plain("work-row-what-missed",&[("{id}",(name(id)).to_string())]),escape(&content.comfort_foods[world.players[id.index()].sheet.comfort_food.index()]));
                }
            },
            N::BecameDependent|N::GotOut=>if let Some(habit)=named.and_then(|at|content.habits.get(at)) {
                facts=facts.add("The habit",self.say_counted("works-habit",habit.dry_days_to_clear,&[("{habit}",self.mention(Term::Habit(habit.id))),("{from}",habit.dependence_at.to_string())]));
            },
            N::SecretSlipped=>if let Some(fact)=named.and_then(|at|content.facts.get(at)) {facts=facts.add("What was said",self.mention(Term::Fact(fact.id)));},
            N::FinestYet|N::RecipeFirst|N::MadeRare|N::Masterwork|N::MadeToOrder|N::RecipeWorkedOut|N::TakenApart|N::ProstheticMade|N::LessonGiven|N::Made=>{
                if work.kind==N::FinestYet {
                    let (_,grade)=a2_sim::life::making::finest_of_value(event.value);
                    facts=facts.add("How good it was",self.say_plain("works-finest",&[("{grade}",numeral(grade).to_string()),("{below}",numeral(grade-1).to_string()),("{plain}",numeral(a2_content::making::PLAIN).to_string())]));
                }
                if let Some(recipe)=works::recipe_of(world,content,work) {facts=self.recipe_figures(facts,recipe);}
                if let Some(item)=event.item {
                    let made=&world.items[item.index()];
                    if made.grade>0 {facts=facts.add("The piece",self.say_counted("works-piece",made.owners.len(),&[("{piece}",self.mention(Ref::Gear(item))),("{grade}",numeral(made.grade).to_string()),("{word}",escape(content.grade_word(ScaleName::GearGrade,i32::from(made.grade)))),
                        // Only a weapon is for killing.
                        ("{kills}",if content.items[made.kind.index()].kind==a2_content::ItemKind::Weapon {self.say_plain("works-piece-kills",&[("{kills}",made.kills.to_string())])} else {String::new()})]));}
                }
                if let Some(lot)=self.things.lot_of(event.id) {facts=facts.add("What was made",self.say_plain("works-made-lot",&[("{lot}",self.mention(Ref::Lot(lot)))]));}
                if let (Some(id),Some(recipe))=(who,works::recipe_of(world,content,work)) {facts=facts.add(format!("{}'s hand",name(id)),stands(id,recipe.craft));}
                if work.kind==N::TakenApart {
                    let rules=&content.crafting;
                    facts=facts.add("Taking it apart",self.say_plain("works-take-apart",&[("{base}",percent(i64::from(rules.take_apart_base))),("{floor}",percent(i64::from(rules.take_apart_floor))),("{outcome}",self.say_plain(if event.value>0 {"works-take-apart-learned"} else {"works-take-apart-nothing"},&[]))]));
                }
                if work.kind==N::ProstheticMade {facts=facts.add("The fee",self.say_plain("works-prosthetic-fee",&[("{fee}",col(content.tuning.prosthetic_fee))]));}
            },
            N::BatchOpened=>{
                let rules=&content.crafting;
                facts=facts.add("The batch",self.say_plain("works-batch",&[("{grade}",numeral(u8::try_from(event.value).unwrap_or(0)).to_string()),("{word}",escape(content.grade_word(ScaleName::FareGrade,event.value)))]))
                    .add("Standing",self.say_counted("works-ages",rules.age_days,&[("{cap}",numeral(rules.age_cap).to_string())]));
            },
            N::KeyTaken|N::HarvestSpoiled=>{
                let Some(key)=named.and_then(|at|content.items.get(at)).and_then(|item|content.keys.iter().find(|key|key.item==item.id)) else {return facts;};
                let mut how=self.say_plain("works-key-got",&[("{origin}",self.origin(key.from)),("{share}",percent(i64::from(key.chance.get())))]);
                if let Some(harvest)=&key.harvest {how.push_str(&self.say_plain("works-key-harvest",&[("{part}",escape(&readable(&harvest.part))),("{state}",harvest.state.name().to_owned())]));}
                facts=facts.add("The key",self.saved.codex.item(key.item).map_or_else(||thing(key.item),|said|self.say_plain("works-key-said",&[("{key}",thing(key.item)),("{said}",escape(said))]))).add("Where it comes from",self.chance_tip(a2_content::DrawKind::FindKey,how));
                let asking:Vec<String>=content.recipes.iter().filter(|recipe|recipe.keys.iter().any(|(kind,_)|*kind==key.item)).map(|recipe|escape(&content.made_name(recipe))).collect();
                if !asking.is_empty() {facts=facts.add("What asks for it",asking.join(" · "));}
            },
            N::ChestOpened|N::ChestEmpty=>{
                let Some(chest)=named.and_then(|at|content.chests.get(at)) else {return facts;};
                let mut held:Vec<String>=[chest.book,chest.key,chest.gear].into_iter().flatten().map(thing).collect();
                if chest.col>0 {held.push(col(chest.col));}
                let opened=world.chests.iter().filter(|state|state.opened_by.is_some()).count();
                facts=facts.add("The chest",escape(&chest.describe)).add("Finding it",if chest.searching_min>0 {self.say_plain("works-chest-search",&[("{level}",chest.searching_min.to_string())])} else {self.say_plain("works-chest-any",&[])})
                    .add("What it held",if held.is_empty() {self.say_plain("works-goods-nothing",&[])} else {held.join(" · ")})
                    .add("Chests opened",self.say_plain("works-chests-opened",&[("{opened}",opened.to_string()),("{all}",content.chests.len().to_string()),("{when}",self.moment.when(&self.saved.world.telling).to_string())]));
            },
            N::BookRead|N::BookBought|N::BookLent|N::BookCopied|N::BookFound|N::BookLost=>{
                facts=self.book_figures(facts,event);
                if work.kind==N::BookRead {facts=facts.add("Learned from it",self.say_counted("works-recipes",u64::try_from(event.value).unwrap_or(0),&[]));}
            },
            N::LastReaderDied=>if let Some(book)=named.and_then(|at|content.items.get(at)) {facts=facts.add("The book",thing(book.id));},
            N::HomeTaken|N::HouseholdFormed|N::HouseholdSplit|N::RentMissed|N::Evicted|N::HomeFurnished|N::HomeInherited|N::EstateSale|N::StoreEmptied=>{
                let Some(dwelling)=named.and_then(|at|content.dwellings.get(at)) else {return facts;};
                let rules=&content.household;
                let terms=match (dwelling.rent_weekly,dwelling.price) {(Some(rent),_)=>self.say_plain("works-terms-rent",&[("{col}",col(rent))]),(None,Some(price))=>self.say_plain("works-terms-price",&[("{col}",col(price))]),(None,None)=>self.say_plain("works-goods-nothing",&[])};
                facts=facts.add("The place",self.say_counted("works-place",dwelling.beds,&[("{name}",escape(&dwelling.name)),("{rung}",readable(dwelling.rung.name())),("{terms}",terms),("{comfort}",dwelling.comfort.to_string())]));
                let state=&world.dwellings[dwelling.id.index()];
                facts=facts.add(self.say_plain("work-row-living-there",&[("{when}",(self.moment.when(&self.saved.world.telling)).to_string())]),if state.tenants.is_empty() {self.say_plain("expedition-nobody",&[])} else {self.names_listed(state.tenants.iter().map(|tenant|self.mention(Ref::Player(*tenant))).collect())});
                if matches!(work.kind,N::RentMissed|N::Evicted) {
                    facts=facts.add("Rent",self.say_plain("works-rent",&[("{ordinal}",ordinal(&self.saved.world.telling,rules.evict_after))]));
                }
                if work.kind==N::EstateSale {facts=facts.add("The sale",self.say_counted("works-estate-sale",rules.estate_days,&[("{share}",percent(i64::from(rules.estate_markdown)))]));}
                if work.kind==N::StoreEmptied&&event.actors.len()>1 {facts=facts.add("Whose it was",self.names_listed(event.actors[1..].iter().map(|robbed|self.mention(Ref::Player(*robbed))).collect()));}
            },
            N::NerveBroken=>{
                let Some(broken)=&content.leisure.broken else {return facts;};
                facts=facts.add("At breaking",self.say_plain("works-at-breaking",&[("{stress}",self.mention_as(Term::Scale(self.scale(ScaleName::Stress).def.id),"stress")),("{value}",event.value.to_string()),("{at}",broken.at.to_string())]))
                    .add("What it does",self.say_counted("works-nerve-broken",broken.days,&[("{condition}",self.mention(Term::Condition(broken.condition))),("{at}",broken.at.to_string())]));
                let mended=work.story.iter().map(|part|self.chronicled(*part)).find(|part|content.runtime.chronicle_name(part.kind)==Some(N::NerveMended));
                let until=mended.map_or(world.time,|mended|mended.time);
                if let Some(id)=who {
                    // What the chronicle kept of the days between: company, a feast, a bout, a view and care.
                    let mut between=BTreeMap::<&str,u32>::new();
                    for other in world.chronicle[event.id.index()+1..].iter().take_while(|other|other.time<=until).filter(|other|other.actors.contains(&id)) {
                        let what=match content.runtime.chronicle_name(other.kind) {Some(N::OutingKept)=>"works-between-outing",Some(N::FeastKept)=>"works-between-feast",Some(N::Spar)=>"works-between-spar",Some(N::Treated)=>"works-between-treated",Some(N::VistaFound)=>"works-between-view",_=>continue};
                        *between.entry(what).or_default()+=1;
                    }
                    let mut pastimes:Vec<String>=world.players[id.index()].nerve.leisure.recent.iter().filter(|had|had.day>=event.time.day()&&had.day<=until.day()).map(|had|self.say_plain("works-pastime-day",&[("{pastime}",escape(&content.pastimes[had.pastime.index()].title.to_lowercase())),("{day}",had.day.to_string())])).collect();
                    // An evening had in two sittings is one evening.
                    pastimes.dedup();
                    let mut done:Vec<String>=between.into_iter().map(|(what,count)|{let what=self.say_plain(what,&[]);if count==1 {what} else {self.say_plain("works-between-times",&[("{what}",what),("{count}",count.to_string())])}}).collect();
                    if !pastimes.is_empty() {done.push(self.say_plain("works-last-pastimes",&[("{pastimes}",pastimes.join(", "))]));}
                    facts=facts.add("What was done about it",if done.is_empty() {self.say_plain("works-done-nothing",&[])} else {done.join(" · ")});
                    facts=facts.add("How it ended",match mended {
                        Some(mended)=>self.say_counted("works-nerve-mended",mended.time.day()-event.time.day(),&[("{day}",mended.time.day().to_string()),("{stress}",mended.value.to_string())]),
                        None if !world.players[id.index()].is_alive()=>self.say_plain("works-not-mended-dead",&[]),
                        None=>self.say_plain("works-not-mended",&[("{when}",self.moment.when(&self.saved.world.telling).to_string()),("{stress}",world.players[id.index()].nerve.stress.to_string())]),
                    });
                }
            },
            N::LifestyleEarned|N::LifestyleLost=>if let Some(held)=named.and_then(|at|content.traits.get(at)) {
                let holders=world.players.iter().filter(|player|player.nerve.leisure.lifestyle.iter().any(|(kind,_)|*kind==held.id)).count();
                facts=facts.add("The name",self.say_plain("works-name",&[("{name}",self.mention(Term::Trait(TraitId(held.id.0)))),("{describe}",escape(&held.describe))])).add(format!("Who is it {}",self.moment.when(&self.saved.world.telling)),self.say_counted("works-holders",world.players.len(),&[("{holders}",holders.to_string())]));
            },
            N::Grief=>{
                facts=facts.add("What it cost",self.say_plain("works-grief-cost",&[("{value}",event.value.to_string())]));
                if let Some(grief)=&content.leisure.grief {facts=facts.add("Mourning",self.say_counted("works-grief",grief.days,&[("{condition}",self.mention(Term::Condition(grief.condition)))]));}
            },
            N::OutingBroken=>if let Some(pastime)=named.and_then(|at|content.pastimes.get(at)) {facts=facts.add("What was planned",escape(&pastime.title));},
            N::Spar=>facts=facts.add("The bout",self.say_plain(if event.value>0 {"works-bout-decided"} else {"works-bout-called"},&[])),
            N::VistaFound=>if let Some(vista)=content.vistas.iter().find(|vista|vista.location==event.location) {facts=facts.add("The view",self.say_plain("works-view",&[("{name}",escape(&vista.name)),("{describe}",escape(&vista.describe)),("{best}",escape(&vista.best_at))]));},
            _=>{},
        }
        facts
    }

    /// What a bundle holds, each thing a link.
    pub(super) fn goods(&self,bundle:&a2_protocol::Bundle)->String {
        use a2_protocol::Good;
        if bundle.goods.is_empty() {return self.say_plain("works-goods-nothing",&[]);}
        bundle.goods.iter().map(|good|match good {
            Good::Col {amount}=>col(*amount),
            Good::Items {kind,qty}=>format!("{qty} {}",self.mention(Ref::Kind(*kind))),
            Good::Item {item}=>self.mention(Ref::Gear(*item)),
            Good::Fact {fact}=>self.say_plain("works-goods-fact",&[("{fact}",self.fact_said(a2_sim::state::FactKey::from(fact)))]),
            Good::Stock {stock,amount}=>format!("{amount} {}",stock.name()),
            Good::Parts {part,qty}=>format!("{qty} {}",part.name()),
            Good::Graded {kind,grade,qty}=>self.say_plain("works-goods-graded",&[("{qty}",qty.to_string()),("{kind}",self.mention(Ref::Kind(*kind))),("{grade}",numeral(*grade).to_string())]),
        }).collect::<Vec<_>>().join(", ")
    }
    /// How a commitment stands, in words, and to whose good or ill that is: kept on both sides is good, a closed one that was
    /// broken is bad, and one still open leans neither way.
    fn commitment_stands(&self,commitment:&a2_sim::state::Commitment)->(String,&'static str) {
        use a2_sim::state::{CPhase,OStatus};
        let (met,broken)=(commitment.obligations.iter().filter(|duty|duty.status==OStatus::Met).count(),commitment.obligations.iter().filter(|duty|matches!(duty.status,OStatus::Broken(_))).count());
        match commitment.phase {
            CPhase::Closed if broken==0=>(self.say_plain("works-stands-kept",&[]),"good"),
            CPhase::Closed=>(self.say_counted("works-stands-closed",broken,&[]),"bad"),
            _=>(self.say_counted("works-stands-open",commitment.obligations.len(),&[("{when}",self.moment.when(&self.saved.world.telling).to_string()),("{met}",met.to_string())]),""),
        }
    }
    /// The places a sale of the knowledge of roads went through, in the order the roads were given: each road is a fact of the places
    /// it joins, and a way to a place adds nothing the roads have not named. Nothing where the sale was of anything else.
    fn sold_road(&self,commitment:&a2_sim::state::Commitment)->Vec<LocationId> {
        use a2_protocol::{Good,Proposal};
        let Proposal::Exchange {give,want,..}=&commitment.proposal else {return Vec::new();};
        let content=&self.saved.content;
        let mut places:Vec<LocationId>=Vec::new();
        for good in give.goods.iter().chain(&want.goods) {
            let Good::Fact {fact}=good else {continue;};
            let key=a2_sim::state::FactKey::from(fact);
            if content.facts[key.kind.index()].name!="route" {continue;}
            for raw in [key.a,key.b] {
                let Ok(place)=u16::try_from(raw).map(LocationId) else {continue;};
                if place.index()<content.locations.len()&&places.last()!=Some(&place) {places.push(place);}
            }
        }
        places
    }
    /// What two people agreed, as their commitment keeps it: who asked whom, what each was
    /// to give, and how it stands.
    fn terms(&self,mut facts:Facts,commitment:&a2_sim::state::Commitment)->Facts {
        use a2_protocol::Proposal;
        let content=&self.saved.content;
        let goods=|bundle:&a2_protocol::Bundle|self.goods(bundle);
        let (asker,asked)=(self.mention(Ref::Player(commitment.created_by)),self.mention(Ref::Player(commitment.recipient)));
        let agreed=|name:&str,values:&[(&str,String)]|{
            let mut values=values.to_vec();values.push(("{asker}",asker.clone()));values.push(("{asked}",asked.clone()));
            self.say_plain(&self.say_plain("work-row-works-proposal",&[("{name}",(name).to_string())]),&values)
        };
        let agreed=match &commitment.proposal {
            Proposal::Exchange {give,want,..}=>agreed("exchange",&[("{gave}",goods(give)),("{wanted}",goods(want))]),
            Proposal::Commission {recipe,materials,payment,..}=>agreed("commission",&[("{made}",escape(&content.made_name(&content.recipes[recipe.index()]))),("{materials}",goods(materials)),("{payment}",goods(payment))]),
            Proposal::Lesson {recipe,fee,..}=>agreed("lesson",&[("{made}",escape(&content.made_name(&content.recipes[recipe.index()]))),("{fee}",col(*fee))]),
            Proposal::Pay {amount,..}=>agreed("pay",&[("{amount}",col(*amount))]),
            Proposal::Loan {item,..}=>agreed("loan",&[("{item}",self.mention(Ref::Gear(*item)))]),
            Proposal::Outing {pastime,..}=>agreed("outing",&[("{pastime}",escape(&content.pastimes[pastime.index()].title.to_lowercase()))]),
            Proposal::Spar {..}=>agreed("spar",&[]),
            Proposal::Date {..}=>agreed("date",&[]),
            Proposal::Marriage {..}=>agreed("marriage",&[]),
            Proposal::Intimacy {..}=>agreed("intimacy",&[]),
            Proposal::Reconcile {..}=>agreed("reconcile",&[]),
            Proposal::Meet {at,..}=>agreed("meet",&[("{place}",self.mention(Ref::Location(*at)))]),
            Proposal::Escort {to,payment,..}=>agreed("escort",&[("{place}",self.mention(Ref::Location(*to))),("{payment}",goods(payment))]),
            Proposal::Membership=>agreed("membership",&[]),
            Proposal::Tenancy {dwelling}=>agreed("tenancy",&[("{dwelling}",escape(&content.dwellings[dwelling.index()].name))]),
            _=>return facts,
        };
        let (stands,_)=self.commitment_stands(commitment);
        facts=facts.add("What was agreed",agreed).add("How it stands",stands);
        facts
    }
    /// Where something comes from, as the pack says it.
    pub(super) fn origin(&self,from:Origin)->String {
        let content=&self.saved.content;
        match from {
            Origin::Drop(monster)=>self.say_plain("works-origin-taken",&[("{from}",self.mention(Ref::Monster(monster)))]),
            Origin::BossPart(boss)=>self.say_plain("works-origin-taken",&[("{from}",self.mention(Ref::Boss(boss)))]),
            Origin::Forage(place)=>self.say_plain("works-origin-foraged",&[("{place}",self.mention(Ref::Location(place)))]),
            Origin::Find(place)=>self.say_plain("works-origin-found",&[("{place}",self.mention(Ref::Location(place)))]),
            Origin::Fish(water)=>self.say_plain("works-origin-fish",&[("{water}",escape(&content.waters[water.index()].name))]),
            Origin::Game(game)=>self.say_plain("works-origin-game",&[("{game}",escape(&content.game[game.index()].name)),("{place}",self.mention(Ref::Location(content.game[game.index()].location)))]),
            Origin::Chest(chest)=>self.say_plain("works-origin-chest",&[("{chest}",escape(&a2_sim::life::making::chest_words(content,chest)))]),
            Origin::Quest(errand)=>self.say_plain("works-origin-quest",&[("{errand}",escape(&content.errands[errand.index()].title))]),
            Origin::Shop(_)=>self.say_plain("works-origin-shop",&[]),
            Origin::Garden=>self.say_plain("works-origin-garden",&[]),
        }
    }
    fn recipe_figures(&self,mut facts:Facts,recipe:&RecipeDef)->Facts {
        let content=&self.saved.content;let rules=&content.crafting;
        let mut goes:Vec<String>=recipe.fuel.iter().map(|(stock,amount)|format!("{amount} {}",stock.name())).chain(recipe.parts.iter().map(|(part,count)|format!("{count} {}",part.name()))).collect();
        goes.extend(recipe.keys.iter().map(|(kind,count)|format!("{count} {}",self.mention(Ref::Kind(*kind)))));
        goes.extend(recipe.ingredients.iter().map(|(need,count)|match need {IngredientNeed::Item(kind)=>format!("{count} {}",self.mention(Ref::Kind(*kind))),IngredientNeed::AnyOf(group)=>format!("{count} of any {}",group.name())}));
        let made=match recipe.makes {Made::Item(kind)=>self.mention(Ref::Kind(kind)),_=>escape(&content.made_name(recipe))};
        facts=facts.add("The recipe",self.say_counted("works-recipe",recipe.minutes,&[("{made}",made),("{craft}",self.mention(Term::Skill(recipe.craft))),("{station}",recipe.station.name().to_owned()),("{rarity}",rarity_name(recipe.tier).to_owned()),("{difficulty}",recipe.difficulty.to_string())]));
        if !goes.is_empty() {facts=facts.add("What goes in",goes.join(" · "));}
        if !matches!(recipe.makes,Made::Tempering {..}) {
            facts=facts.add("How good it comes out",self.say_counted("works-recipe-grade",rules.input_bonus,&[("{step}",rules.grade_step.to_string()),("{difficulty}",recipe.difficulty.to_string())]));
        }
        if recipe.tier>=ItemRarity::Rare {facts=facts.add("Shops",self.say_plain(if rules.npc_tier.is_some_and(|tier|recipe.tier>=tier) {"works-shop-none"} else {"works-shop-does"},&[]));}
        facts
    }
    fn book_figures(&self,mut facts:Facts,event:&ChronicleEvent)->Facts {
        let content=&self.saved.content;
        let Some(book)=event.item.map(|item|self.saved.world.items[item.index()].kind).and_then(|kind|content.books.iter().find(|book|book.item==kind)) else {return facts;};
        let mut said=vec![self.mention(Ref::Kind(book.item))];
        if let Some(craft)=book.craft {said.push(self.say_plain("works-book-of",&[("{craft}",self.mention(Term::Skill(craft))),("{hand}",if book.min_proficiency>0 {self.say_plain("works-book-hand",&[("{level}",book.min_proficiency.to_string())])} else {String::new()})]));}
        said.push(match book.copies {Some(copies)=>self.say_counted("works-book-copies",copies,&[]),None=>self.say_plain("works-book-any-copies",&[])});
        if let Some(price)=book.price {said.push(self.say_plain("works-book-price",&[("{price}",col(price))]));}
        facts=facts.add("The book",said.join(" · ")).add("Where it comes from",self.origin(book.from));
        if !book.teaches.is_empty() {facts=facts.add("What it teaches",book.teaches.iter().map(|recipe|escape(&content.made_name(&content.recipes[recipe.index()]))).collect::<Vec<_>>().join(" · "));}
        facts
    }
}

/// "first" to "fourth" in words, and every later place as a numeral ("21st").
pub(super) fn ordinal(telling:&a2_content::telling::TellingPack,n:u8)->String {
    match n {1..=4=>super::told::say(telling,&format!("ordinal-word-{n}"),&[]),n=>super::livelihood::ordinal(telling,usize::from(n))}
}

/// The page's list of a shelf's notable things: the best of each field that `tells` admits, each a
/// dated line of the chronicle with a chip that opens its sheet. Empty when nothing of
/// the stretch is notable.
pub(super) fn section(ctx:&Ctx,shelf:Shelf,tells:impl Fn(SimTime)->bool,untold:impl Fn(EventId)->bool,anchor:&str)->String {
    let shown=works::shown(&ctx.works.works,|work|shelf.holds(work)&&tells(ctx.chronicled(work.event).time)&&untold(work.event),PER_FIELD,PER_KIND);
    if shown.is_empty() {return String::new();}
    let people=ctx.saved.world.players.len();
    // A heading for each field, in the order the fields come.
    let mut lists:Vec<(Field,Vec<minijinja::Value>)>=Vec::new();
    for work in shown {
        if lists.last().is_none_or(|(last,_)|*last!=work.field) {lists.push((work.field,Vec::new()));}
        let event=ctx.chronicled(work.event);
        lists.last_mut().expect("a list was begun").1.push(minijinja::context! {kind=>work.field.name(),when=>format!("Day {}",event.time.day()),lean=>html(ctx.work_valence_attr(work.event)),told=>html(ctx.told_event(event)+&ctx.why_of(event)),opens=>html(ctx.mention(Ref::Work(work.event)))});
    }
    ctx.assets.render("records.html",minijinja::context! {
        anchor,class=>"works",title=>shelf.title(),key=>"field",
        note=>html(ctx.say_counted(match shelf {Shelf::Events=>"works-note-events",Shelf::Works=>"works-note-works"},works::rare_limit(people),&[("{people}",people.to_string())])),
        lists=>lists.into_iter().map(|(field,rows)|minijinja::context! {title=>field.title(),rows}).collect::<Vec<_>>(),
    })
}

/// Whether a history has anything for a shelf's section to list.
pub(super) fn any(ctx:&Ctx,shelf:Shelf,tells:impl Fn(SimTime)->bool,untold:impl Fn(EventId)->bool)->bool {ctx.works.works.iter().any(|work|shelf.holds(work)&&tells(ctx.chronicled(work.event).time)&&untold(work.event))}
