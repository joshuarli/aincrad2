//! The tables of a floor's life: what is gathered, made, eaten, drunk and lived in.
//! Each category's fields are declared once, as a shape, and every declaration is held
//! to its shape before it is read.

use super::*;
use a2_base::fixed::Permille;
use a2_base::ids::*;

/// The categories whose declarations get dense ids of their own.
pub(super) const NAMED:&[&str]=&["water","game","recipe","chest","dwelling","vista","feast-day","errand","pastime","trap","hidden-room","stress-cause","nerve-entry","moment","soil","crop","plot"];
/// The categories that say more about something that already has an id: an item, a
/// location, or a floor by its number. Each is declared once for the thing it names.
pub(super) const KEYED:&[&str]=&["material","key","ingredient","fish","dish","drink","tool","furnishing","book","town","floor-life","angling","stock-market","materials-rules","household","crafting","counter","leisure","pastime-taste","lifestyle","remedy","apothecary","dressing","medicine","trap-kind","chance","chance-at","dungeon","nerve","relationships","whimsy","way-of-life","find","fare-rule","creature-taste","gift-rule","stalking","garden","brewing","cellar","bar","patronage"];
mod leisure;
mod nerve;
mod relationships;
mod apothecary;
mod medicine;
mod dungeon;
mod whimsy;
mod garden;
mod patronage;
use crate::origins;

pub(super) fn owns(category:&str)->bool {NAMED.contains(&category) || KEYED.contains(&category)}
/// Whether a field of one of these categories may be written more than once, in which
/// case an overlay patches the line with the same first value and adds any other.
pub(super) fn repeated(category:&str,field:&str)->bool {shape(category).is_some_and(|fields|fields.iter().any(|known|known.name==field && known.count==Count::Many))}

#[derive(Clone,Copy,PartialEq,Eq)]
enum Is {Text,Whole,Flag}
impl Is {
    fn fits(self,value:&kdl::Value)->bool {match self {Is::Text=>value.as_string().is_some(),Is::Whole=>value.as_integer().is_some(),Is::Flag=>value.as_bool().is_some()}}
    fn word(self)->&'static str {match self {Is::Text=>"string",Is::Whole=>"integer",Is::Flag=>"boolean"}}
}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Count {Once,Maybe,Many}
/// One field of a declaration: its values in order, its properties with whether each
/// must be written, and how often the field itself may be.
struct Field {name:&'static str,args:&'static [Is],props:&'static [(&'static str,Is,bool)],count:Count}
const fn req(name:&'static str,args:&'static [Is])->Field {Field {name,args,props:&[],count:Count::Once}}
const fn opt(name:&'static str,args:&'static [Is])->Field {Field {name,args,props:&[],count:Count::Maybe}}
const fn many(name:&'static str,args:&'static [Is])->Field {Field {name,args,props:&[],count:Count::Many}}
impl Field {
    const fn with(self,props:&'static [(&'static str,Is,bool)])->Field {Field {name:self.name,args:self.args,props,count:self.count}}
}
const T:&[Is]=&[Is::Text];
const W:&[Is]=&[Is::Whole];
const F:&[Is]=&[Is::Flag];
const TW:&[Is]=&[Is::Text,Is::Whole];
const FROM:Field=req("from",&[]).with(&[("how",Is::Text,true),("id",Is::Text,false)]);
const QTY:&[(&str,Is,bool)]=&[("qty",Is::Whole,true)];

const MATERIAL:&[Field]=&[req("stock",T),req("worth",W)];
const KEY:&[Field]=&[FROM,opt("harvest",&[]).with(&[("part",Is::Text,true),("state",Is::Text,true)]),req("chance",W)];
const RAW_RISK:Field=opt("raw-risk",T).with(&[("chance",Is::Whole,false)]);
const INGREDIENT:&[Field]=&[opt("group",T),FROM,RAW_RISK,opt("prepare",T),many("season",T)];
const FISH:&[Field]=&[opt("named",F),opt("strength",W),opt("lore",T),RAW_RISK,opt("prepare",T)];
const WATER:&[Field]=&[req("location",T),opt("hidden",F),req("describe",T),req("stock-per-day",W),opt("named-fish",T),
    many("catch",T).with(&[("weight",Is::Whole,true),("min-proficiency",Is::Whole,true),("from-hour",Is::Whole,false),("to-hour",Is::Whole,false),("weather",Is::Text,false),("bait",Is::Text,false)])];
const GAME:&[Field]=&[req("location",T),req("meat",T),req("stock",W),req("regrow",W),req("wariness",W),opt("hide",W),opt("bone",W),opt("from-hour",W),opt("to-hour",W),opt("weather",T),many("season",T)];
const STALKING:&[Field]=&[req("find-at-novice",W),req("find-at-master",W),req("notice-step",W),req("spoiled-below",W),req("tool-pull",W),req("notice-pull",W),req("contest-even",W),req("skill-gain",W),req("encounters",W),req("hunted-out",W),req("bag",W)];
const RECIPE:&[Field]=&[req("craft",T),req("station",T),req("tier",T),opt("makes",T).with(QTY),opt("makes-part",T).with(QTY),opt("tempers",W).with(&[("success",Is::Whole,true)]),req("difficulty",W),req("minutes",W),
    many("fuel",TW),many("part",TW),many("key",TW),many("ingredient",TW),many("ingredient-of",TW),many("step",T),opt("servings",W),opt("batch-days",W),opt("ages",F),opt("needs-cask",F),opt("in-book",T)];
const DISH:&[Field]=&[req("savour",T),opt("price",W),opt("home-food",T),opt("genuine",F),opt("keeps",F),many("soothes",T).with(&[("eases",Is::Whole,true)])];
const DRINK:&[Field]=&[req("kind",T),req("strength",W),opt("heals",W)];
const TOOL:&[Field]=&[opt("fuel",T),opt("burn-minutes",W),req("kind",T),req("grade-shift",W),many("opens",T)];
const FURNISHING:&[Field]=&[req("kind",T),req("comfort",W)];
const BOOK:&[Field]=&[opt("craft",T),many("teaches",T),many("fact",T),req("min-proficiency",W),FROM,opt("copies",W),opt("price",W)];
const CHEST:&[Field]=&[req("location",T),req("describe",T),req("searching-min",W),opt("book",T),opt("key",T),opt("gear",T),many("item",TW),req("col",W)];
const DWELLING:&[Field]=&[req("location",T),req("rung",T),opt("rent-weekly",W),opt("price",W),req("beds",W),req("comfort",W),many("feature",T),req("furnish-slots",W),req("describe",T),req("drawback",T)];
const VISTA:&[Field]=&[req("location",T),req("describe",T),req("best-at",T)];
const TOWN:&[Field]=&[req("tavern",T),req("describe",T),req("house-dish",T),req("house-drink",T),opt("bathhouse-fee",W),opt("brewhouse",F),req("kitchen-fee",W),opt("market-day",W),many("grocer-lacks",T),opt("rooms",W)];
const FLOOR_LIFE:&[Field]=&[many("weather",TW),req("weather-note",T),opt("scarce",T),many("tempering-key",T)];
const FEAST_DAY:&[Field]=&[req("title",T),req("day-of-year",W),req("describe",T),req("served",T),opt("cook-off",&[]).with(&[("judged",Is::Whole,true)]),opt("hunt",&[]).with(&[("days",Is::Whole,true),("spawns",Is::Whole,true),("experience",Is::Whole,true)])];
const ERRAND:&[Field]=&[req("title",T),req("giver",T),req("summary",T),many("needs",TW),opt("reward-book",T),opt("reward-ingredient",T),opt("reward-key",T),opt("reward-col",W)];
// A town's price for a unit of each stock, and the numbers bulk, keys, books and chests run on.
const STOCK_MARKET:&[Field]=&[many("price",TW)];
const MATERIALS_RULES:&[Field]=&[req("stock-spread",W),req("stock-swing",W),many("game-grade",W),req("third-slot-level",W),req("chest-notice",W),
    req("lesson-minutes",W),req("lesson-fee",W),req("loan-minutes",W),req("order-days",W),req("order-markup",W),req("order-offer",W),req("book-resale",W),req("purchase-share",W),req("hunt-hours",W),req("leaning",W),req("errand-grade",W),
    req("apprentice-fee",W),req("apprentice-days",W),req("apprentice-max-days",W),req("apprentice-labour",W),req("apprentice-lesson-gain",W),req("graduation-lessons",W),req("pupils-for-name",W),many("apprentice-craft",T)];
const CRAFTING:&[Field]=&[req("grade-step",W),req("input-bonus",W),req("quality-per-grade",W),req("practice-gain",W),req("age-days",W),req("age-cap",W),req("work-out-margin",W),req("work-out-minutes",W),
    req("take-apart-base",W),req("take-apart-floor",W),opt("npc-tier",T),req("maker-discount",W),req("stock-pieces",W),req("collect-urgency",W),req("cook-urgency",W),req("campfire-cap",W),req("public-kitchen-cap",W),req("home-kitchen-cap",W),many("station",T).with(&[("at",Is::Text,true),("fee",Is::Whole,false)])];
const COUNTER:&[Field]=&[req("diners-per-hour",W),req("menu-lines",W),req("stall-grade",W),req("stall-price",W),req("stall-fee",W),req("restaurant-kitchen-cap",W),req("markup",W),req("signature-grade",W),req("signature-praise",W),req("regular-visits",W)];
// What a bar runs on beyond what every counter does.
const BAR:&[Field]=&[req("rumour-lines",W),req("rumour-resale",W),req("songs-per-town",W),req("song-weight",W),req("song-confidence",W),req("song-days",W),req("regular-familiarity",W),req("confide-drunk",W),req("confide-sober",W),req("bar-talk",W)];
// What brewing runs by, and what a town's cellars do to a drink of a kind laid down there.
const BREWING:&[Field]=&[req("cask-cups",W),req("cask-hire",W),req("bad-cask",W),req("spoil",W),req("stuck",W),req("keeps-days",W)];
const CELLAR:&[Field]=&[many("favours",T).with(&[("grade",Is::Whole,true),("says",Is::Text,true)])];
const PASTIME:&[Field]=&[req("title",T),req("describe",T),opt("needs",T),req("fee",W),req("eases-per-hour",W),opt("leaves",T),req("company",T),many("liked-by",T).with(&[("amount",Is::Whole,true)]),opt("also-gives-skill",T),opt("also-gives-habit",T)];

const W5:&[Is]=&[Is::Whole,Is::Whole,Is::Whole,Is::Whole,Is::Whole];
const ANGLING:&[Field]=&[req("skill-gain",W),req("empty-at-novice",W),req("empty-at-master",W),req("rare-shift",W),req("grade-step",W),req("grade-luck",W),req("contest-rounds",W),req("contest-even",W),req("contest-floor",W),req("contest-cap",W),
    req("rod-pull",W),req("find-base",W),req("worth-by-grade",W5),req("cook-premium",W),req("ask-premium",W),req("bait-stock",W),req("creel",W)];

const HOUSEHOLD:&[Field]=&[many("bed",T).with(&[("comfort",Is::Whole,true),("price",Is::Whole,true),("rest",Is::Whole,true),("leaves",Is::Text,false)]),
    many("tenure",T).with(&[("comfort-cap",Is::Whole,true),("dues",Is::Text,true),("entry",Is::Text,true),("places",Is::Whole,true)]),
    req("places",&[]).with(&[("stack",Is::Whole,true),("stock",Is::Whole,true),("parts",Is::Whole,true),("remedy",Is::Whole,false)]),many("storing",T).with(&[("places",Is::Whole,true),("per-grade",Is::Whole,true)]),many("keeps",T).with(&[("places",Is::Whole,true)]),
    req("comfort-need",W),req("badly-short",W),req("night-minutes",W),req("slept-well",T),req("slept-badly",T),req("evict-after",W),req("estate-markdown",W),req("estate-days",W),req("station-shift",W),req("warm",T),
    many("grate",T).with(&[("by-trait",Is::Text,false),("by-habit",Is::Text,false),("at",Is::Whole,false),("on-trait",Is::Text,false),("on-without-habit",Is::Text,false)]),
    req("census-day",W),req("reserve-weeks",W),req("room-nights",W),req("bedtime-fatigue",W),req("leave-after-nights",W),req("heir-affinity",W)];

fn shape(category:&str)->Option<&'static [Field]> {
    Some(match category {
        "material"=>MATERIAL,"key"=>KEY,"ingredient"=>INGREDIENT,"fish"=>FISH,"water"=>WATER,"game"=>GAME,"stalking"=>STALKING,"recipe"=>RECIPE,"dish"=>DISH,"drink"=>DRINK,"tool"=>TOOL,"furnishing"=>FURNISHING,
        "book"=>BOOK,"chest"=>CHEST,"dwelling"=>DWELLING,"vista"=>VISTA,"town"=>TOWN,"floor-life"=>FLOOR_LIFE,"feast-day"=>FEAST_DAY,"errand"=>ERRAND,"pastime"=>PASTIME,"angling"=>ANGLING,
        "stock-market"=>STOCK_MARKET,"materials-rules"=>MATERIALS_RULES,"household"=>HOUSEHOLD,"crafting"=>CRAFTING,"counter"=>COUNTER,"bar"=>BAR,"brewing"=>BREWING,"cellar"=>CELLAR,
        other=>return relationships::shape(other).or_else(||nerve::shape(other)).or_else(||leisure::shape(other)).or_else(||apothecary::shape(other)).or_else(||medicine::shape(other)).or_else(||dungeon::shape(other)).or_else(||whimsy::shape(other)).or_else(||garden::shape(other)).or_else(||patronage::shape(other)),
    })
}

/// Holds a declaration to its category's shape, so that reading it afterwards can take
/// every value it finds to be of the right kind.
fn check(source:&SourceNode,fields:&[Field])->Result<()> {
    if source.node.entries().len()!=1 || source.node.entries()[0].name().is_some() {return Err(source.error(format!("{} takes one name and no properties",source.category())));}
    source.name()?;
    let mut seen=BTreeSet::new();
    for child in children(&source.node) {
        let Some(field)=fields.iter().find(|field|field.name==child.name()) else {return Err(source.error(format!("unknown field {}",child.name())));};
        if !seen.insert(field.name) && field.count!=Count::Many {return Err(source.error(format!("duplicate field {}",field.name)));}
        if child.entries().iter().any(|entry|matches!(entry.value(),kdl::Value::UnsignedInteger(_))) {return Err(source.error(format!("{} has an integer outside the signed integer range",field.name)));}
        let values:Vec<_>=child.entries().iter().filter(|entry|entry.name().is_none()).collect();
        if values.len()!=field.args.len() || !values.iter().zip(field.args).all(|(entry,is)|is.fits(entry.value())) {
            let wanted=if field.args.is_empty() {"no values, only properties".to_owned()} else {field.args.iter().map(|is|format!("one {}",is.word())).collect::<Vec<_>>().join(" and ")};
            return Err(source.error(format!("{} takes {wanted}",field.name)));
        }
        let mut written=BTreeSet::new();
        for entry in child.entries() {
            let Some(property)=entry.name() else {continue;};
            let Some((_,is,_))=field.props.iter().find(|(name,..)|*name==property) else {return Err(source.error(format!("unknown property {property} on {}",field.name)));};
            if !is.fits(entry.value()) {return Err(source.error(format!("invalid property type {property}")));}
            if !written.insert(property) {return Err(source.error(format!("duplicate property {property} on {}",field.name)));}
        }
        if let Some((property,..))=field.props.iter().find(|(name,_,required)|*required && !written.contains(name)) {return Err(source.error(format!("{} requires {property}=",field.name)));}
        if child.children().is_some() {return Err(source.error(format!("unexpected nested block in {}",field.name)));}
    }
    if let Some(field)=fields.iter().find(|field|field.count==Count::Once && !seen.contains(field.name)) {
        return Err(source.error(match field.args {[Is::Text]=>format!("missing string {}",field.name),[Is::Whole]=>format!("missing integer {}",field.name),_=>format!("missing field {}",field.name)}));
    }
    Ok(())
}

const CHECKED:&str="a declaration is held to its shape before it is read";
fn value(node:&Node,index:usize)->&str {string(node,index).expect(CHECKED)}

/// A declaration that has passed `check`.
struct Decl<'a> {source:&'a SourceNode,ids:&'a Ids}
impl Decl<'_> {
    fn one(&self,name:&str)->Option<&Node> {field(&self.source.node,name)}
    fn all<'n>(&'n self,name:&'n str)->impl Iterator<Item=&'n Node> {children(&self.source.node).iter().filter(move |child|child.name()==name)}
    fn text(&self,name:&str)->String {text(&self.source.node,name).expect(CHECKED)}
    fn opt_text(&self,name:&str)->Option<String> {text(&self.source.node,name)}
    fn flag(&self,name:&str)->bool {self.one(name).is_some_and(|node|node.arg(0).and_then(|value|value.as_bool()).expect(CHECKED))}
    fn fit<T:TryFrom<i64>>(&self,name:&str,found:i64)->Result<T> {T::try_from(found).map_err(|_|self.source.error(format!("{name} is outside its valid range")))}
    fn whole<T:TryFrom<i64>>(&self,name:&str)->Result<T> {self.at(self.one(name).expect(CHECKED),0)}
    fn opt_whole<T:TryFrom<i64>>(&self,name:&str)->Result<Option<T>> {self.one(name).map(|node|self.at(node,0)).transpose()}
    fn at<T:TryFrom<i64>>(&self,node:&Node,index:usize)->Result<T> {self.fit(node.name(),integer(node,index).ok_or_else(||self.source.error(format!("{} requires an integer within the signed integer range",node.name())))?)}
    fn prop<T:TryFrom<i64>>(&self,node:&Node,name:&str)->Result<Option<T>> {node.prop(name).map(|found|self.fit(name,found.as_integer().ok_or_else(||self.source.error(format!("{name} requires an integer within the signed integer range")))?)).transpose()}
    fn need<T:TryFrom<i64>>(&self,node:&Node,name:&str)->Result<T> {Ok(self.prop(node,name)?.expect(CHECKED))}
    fn id(&self,category:&str,name:&str)->Result<u16> {self.ids.values.get(&(category.to_owned(),name.to_owned())).copied().ok_or_else(||self.source.error(format!("unknown {category} {name}")))}
    fn own(&self)->Result<u16> {self.id(self.source.category(),self.source.name()?)}
    fn item(&self,name:&str)->Result<ItemKindId> {self.id("item",name).map(ItemKindId)}
    fn opt_item(&self,field:&str)->Result<Option<ItemKindId>> {self.opt_text(field).map(|name|self.item(&name)).transpose()}
    fn items(&self,field:&str)->Result<Vec<ItemKindId>> {self.all(field).map(|node|self.item(value(node,0))).collect()}
    fn location(&self,field:&str)->Result<LocationId> {self.id("location",&self.text(field)).map(LocationId)}
    fn condition(&self,name:&str)->Result<ConditionId> {self.id("condition",name).map(ConditionId).map_err(|_|self.source.error(format!("unknown person condition {name}")))}
    /// A value of one of the closed lists, by its authored spelling.
    fn listed<T>(&self,what:&str,name:&str,parse:impl Fn(&str)->Option<T>)->Result<T> {parse(name).ok_or_else(||self.source.error(format!("unknown {what} {name}")))}
    /// The lines of a repeated field that name a thing and say how many of it.
    fn counted<T>(&self,field:&str,resolve:impl Fn(&str)->Result<T>)->Result<Vec<(T,u16)>> {self.all(field).map(|node|Ok((resolve(value(node,0))?,self.at(node,1)?))).collect()}
    fn permille(&self,name:&str)->Result<Permille> {let found:u16=self.whole(name)?;if found>1000 {return Err(self.source.error(format!("{name} must be 0..1000")));}Ok(Permille::new(i32::from(found)))}
    /// What eating the thing raw may bring on, with the chance of it where the declaration
    /// gives one, and the step that takes it out of food that is cooked, where there is one.
    fn hazard(&self)->Result<Option<HazardDef>> {
        let prepare=self.opt_text("prepare").map(|step|self.listed("preparation step",&step,Preparation::parse)).transpose()?;
        let Some(risk)=self.one("raw-risk") else {
            if prepare.is_some() {return Err(self.source.error("prepare asks for a raw-risk: a step takes out the hazard of something that has one"));}
            return Ok(None);
        };
        let chance:Option<u16>=self.prop(risk,"chance")?;
        if chance.is_some_and(|chance|chance>1000) {return Err(self.source.error("raw-risk chance must be 0..1000"));}
        Ok(Some(HazardDef {item:self.item(&self.source.name()?.to_owned())?,condition:self.condition(value(risk,0))?,chance,prepare}))
    }
    /// Where a thing comes from. What `how` says decides what kind of thing `id` names.
    fn from(&self)->Result<Origin> {
        let node=self.one("from").expect(CHECKED);
        let how=self.listed("source",node.prop("how").and_then(|value|value.as_string()).expect(CHECKED),OriginHow::parse)?;
        let id=node.prop("id").map(|value|value.as_string().expect(CHECKED));
        let named=|category:&str|self.id(category,id.ok_or_else(||self.source.error(format!("from how={:?} names its {category} in id=",how.name())))?);
        Ok(match how {
            OriginHow::Drop=>Origin::Drop(MonsterId(named("monster")?)),
            OriginHow::Forage=>Origin::Forage(LocationId(named("location")?)),
            OriginHow::Shop=>Origin::Shop(id.map(|name|self.id("vendor",name).map(VendorId)).transpose()?),
            OriginHow::Fish=>Origin::Fish(WaterId(named("water")?)),
            OriginHow::Find=>Origin::Find(LocationId(named("location")?)),
            OriginHow::BossPart=>Origin::BossPart(BossId(named("boss")?)),
            OriginHow::Quest=>Origin::Quest(ErrandId(named("errand")?)),
            OriginHow::Chest=>Origin::Chest(ChestId(named("chest")?)),
            OriginHow::Game=>Origin::Game(GameId(named("game")?)),
            OriginHow::Garden=>{if id.is_some() {return Err(self.source.error("from how=\"garden\" names nothing: what a garden grows is said by its crop"));}Origin::Garden},
            OriginHow::BossReward=>Origin::BossReward(BossId(named("boss")?)),
        })
    }
}

/// Reads one declaration into its table. Names resolve whatever the order of the
/// files, because every id is assigned before anything is read; what a name must be the
/// name of is checked afterwards, by `validate`, when every table is full.
pub(super) fn compile(source:&SourceNode,ids:&Ids,pack:&mut Content)->Result<()> {
    check(source,shape(source.category()).ok_or_else(||source.error("unsupported category"))?)?;
    let d=Decl {source,ids};let name=source.name()?.to_owned();
    match source.category() {
        "material"=>pack.materials.push(MaterialDef {item:d.item(&name)?,stock:d.listed("stock",&d.text("stock"),Stock::parse)?,worth:d.whole("worth")?}),
        "key"=>{
            let harvest=d.one("harvest").map(|node|{
                let read=|property:&str|node.prop(property).and_then(|value|value.as_string()).expect(CHECKED);
                Ok::<_,Error>(HarvestDef {part:read("part").to_owned(),state:d.listed("harvest state",read("state"),HarvestState::parse)?})
            }).transpose()?;
            pack.keys.push(KeyDef {item:d.item(&name)?,from:d.from()?,harvest,chance:d.permille("chance")?});
        }
        "ingredient"=>{
            pack.ingredients.push(IngredientDef {item:d.item(&name)?,group:d.opt_text("group").map(|name|d.listed("food group",&name,FoodGroup::parse)).transpose()?,from:d.from()?});
            pack.hazards.extend(d.hazard()?);
            // The seasons it is in, by the garden calendar; written once each, and never all four.
            let mut seasons=d.all("season").map(|node|d.listed("season",value(node,0),Season::parse)).collect::<Result<Vec<_>>>()?;
            seasons.sort_unstable();
            if seasons.windows(2).any(|pair|pair[0]==pair[1])||seasons.len()==Season::ALL.len() {return Err(source.error("an ingredient names each of its seasons once, and not every season: one in season all year names none"));}
            if !seasons.is_empty() {let item=d.item(&name)?;let at=pack.in_season.partition_point(|row|row.item<item);pack.in_season.insert(at,SeasonalDef {item,seasons});}
        }
        "fish"=>{
            pack.fish.push(FishDef {item:d.item(&name)?,named:d.flag("named"),strength:d.opt_whole("strength")?,lore:d.opt_text("lore")});
            pack.hazards.extend(d.hazard()?);
        }
        "water"=>{
            let catches=d.all("catch").map(|node|{
                let hours=match (d.prop::<u8>(node,"from-hour")?,d.prop::<u8>(node,"to-hour")?) {
                    (Some(from),Some(to)) if from<24 && to<24=>Some((from,to)),(None,None)=>None,
                    _=>return Err(source.error("a catch gives from-hour and to-hour together, each 0..23")),
                };
                let named=|property:&str|node.prop(property).map(|value|value.as_string().expect(CHECKED));
                Ok(CatchDef {fish:d.item(value(node,0))?,weight:d.need(node,"weight")?,min_proficiency:d.need(node,"min-proficiency")?,hours,
                    weather:named("weather").map(|kind|d.listed("weather",kind,Weather::parse)).transpose()?,bait:named("bait").map(|bait|d.item(bait)).transpose()?})
            }).collect::<Result<_>>()?;
            pack.waters.push(WaterDef {id:WaterId(d.own()?),name,location:d.location("location")?,hidden:d.flag("hidden"),describe:d.text("describe"),stock_per_day:d.whole("stock-per-day")?,named_fish:d.opt_item("named-fish")?,catches});
        }
        "game"=>{
            let hours=match (d.opt_whole::<u8>("from-hour")?,d.opt_whole::<u8>("to-hour")?) {
                (Some(from),Some(to)) if from<24 && to<24=>Some((from,to)),(None,None)=>None,
                _=>return Err(source.error("a game gives from-hour and to-hour together, each 0..23")),
            };
            let mut seasons=d.all("season").map(|node|d.listed("season",value(node,0),Season::parse)).collect::<Result<Vec<_>>>()?;
            seasons.sort_unstable();
            if seasons.windows(2).any(|pair|pair[0]==pair[1]) {return Err(source.error("a game names each of its seasons once"));}
            pack.game.push(GameDef {id:GameId(d.own()?),name,location:d.location("location")?,meat:d.item(&d.text("meat"))?,stock:d.whole("stock")?,regrow:d.whole("regrow")?,wariness:d.whole("wariness")?,
                hide:d.opt_whole("hide")?.unwrap_or(0),bone:d.opt_whole("bone")?.unwrap_or(0),hours,weather:d.opt_text("weather").map(|kind|d.listed("weather",&kind,Weather::parse)).transpose()?,seasons});
        }
        "stalking"=>{
            // What stalking is belongs to the skill it is the practice of, and a pack says it once.
            d.id("skill",&name)?;
            if pack.stalking!=StalkingDef::default() {return Err(source.error("a pack has one stalking block"));}
            pack.stalking=StalkingDef {find_at_novice:d.whole("find-at-novice")?,find_at_master:d.whole("find-at-master")?,notice_step:d.whole("notice-step")?,spoiled_below:d.whole("spoiled-below")?,tool_pull:d.whole("tool-pull")?,notice_pull:d.whole("notice-pull")?,
                contest_even:d.whole("contest-even")?,skill_gain:d.whole("skill-gain")?,encounters:d.whole("encounters")?,hunted_out:d.whole("hunted-out")?,bag:d.whole("bag")?};
        }
        "recipe"=>{
            let made=|field:&str|d.one(field).map(|node|Ok::<_,Error>((value(node,0),d.need::<u16>(node,"qty")?))).transpose();
            let tempers=d.one("tempers").map(|node|{
                let (plus,success):(u8,u16)=(d.at(node,0)?,d.need(node,"success")?);
                if plus==0 || success>1000 {return Err(source.error("tempers takes the plus it gives, 1 or more, and success= 0..1000"));}
                Ok(Made::Tempering {plus,success:Permille::new(i32::from(success))})
            }).transpose()?;
            let (makes,quantity)=match (made("makes")?,made("makes-part")?,tempers) {
                (Some((item,quantity)),None,None)=>(Made::Item(d.item(item)?),quantity),
                (None,Some((part,quantity)),None)=>(Made::Part(d.listed("part",part,Part::parse)?),quantity),
                (None,None,Some(tempering))=>(tempering,1),
                _=>return Err(source.error("a recipe makes one thing: exactly one of makes, makes-part and tempers")),
            };
            // Things asked for by name and by food group are kept in the order they are written.
            let ingredients=children(&source.node).iter().filter(|node|matches!(node.name(),"ingredient"|"ingredient-of")).map(|node|{
                let need=if node.name()=="ingredient" {IngredientNeed::Item(d.item(value(node,0))?)} else {IngredientNeed::AnyOf(d.listed("food group",value(node,0),FoodGroup::parse)?)};
                Ok((need,d.at(node,1)?))
            }).collect::<Result<_>>()?;
            if let Some(book)=d.opt_text("in-book") {d.item(&book)?;}
            let recipe=RecipeId(d.own()?);
            for step in d.all("step") {
                let step=d.listed("preparation step",value(step,0),Preparation::parse)?;
                if pack.recipe_steps.iter().any(|row|row.recipe==recipe&&row.step==step) {return Err(source.error(format!("duplicate step {}",step.name())));}
                pack.recipe_steps.push(RecipeStepDef {recipe,step});
            }
            pack.recipes.push(RecipeDef {id:RecipeId(d.own()?),name,craft:SkillId(d.id("skill",&d.text("craft"))?),station:d.listed("station",&d.text("station"),Station::parse)?,tier:d.listed("item rarity",&d.text("tier"),ItemRarity::parse)?,
                makes,quantity,difficulty:d.whole("difficulty")?,minutes:d.whole("minutes")?,fuel:d.counted("fuel",|stock|d.listed("stock",stock,Stock::parse))?,parts:d.counted("part",|part|d.listed("part",part,Part::parse))?,
                keys:d.counted("key",|key|d.item(key))?,ingredients,servings:d.opt_whole("servings")?,batch_days:d.opt_whole("batch-days")?.unwrap_or(0),ages:d.flag("ages"),needs_cask:d.flag("needs-cask")});
        }
        "dish"=>{
            let home_food=d.opt_text("home-food").map(|dish|{
                if dish.is_empty() {return Err(source.error("home-food names a dish"));}
                let at=match pack.comfort_foods.iter().position(|known|*known==dish) {Some(at)=>at,None=>{pack.comfort_foods.push(dish);pack.comfort_foods.len()-1}};
                u16::try_from(at).map(ComfortFoodId).map_err(|_|source.error("comfort food capacity exhausted"))
            }).transpose()?;
            let dish=DishDef {item:d.item(&name)?,savour:d.listed("savour",&d.text("savour"),|savour|FoodGroup::parse(savour).filter(|group|group.is_savour()))?,price:d.opt_whole("price")?,home_food,genuine:d.flag("genuine"),keeps:d.flag("keeps")};
            for node in d.all("soothes") {
                // A comfort is a meal eaten at its table: a dish that keeps or is only ever found is none.
                if dish.keeps||dish.genuine {return Err(source.error("only a dish cooked to be eaten at its table soothes"));}
                let (mark,eases)=(TraitId(d.id("trait",value(node,0))?),d.need::<u16>(node,"eases")?);
                if eases==0 {return Err(source.error("soothes eases= at least 1"));}
                if pack.soothing.iter().any(|row|row.dish==dish.item&&row.mark==mark) {return Err(source.error(format!("duplicate soothes {}",value(node,0))));}
                pack.soothing.push(SoothingDef {dish:dish.item,mark,eases});
            }
            pack.dishes.push(dish);
        }
        "drink"=>pack.drinks.push(DrinkDef {item:d.item(&name)?,kind:d.listed("drink kind",&d.text("kind"),DrinkKind::parse)?,strength:d.whole("strength")?,heals:d.opt_whole("heals")?}),
        "tool"=>pack.tools.push(ToolDef {item:d.item(&name)?,fuel:d.opt_item("fuel")?,burn_minutes:d.opt_whole("burn-minutes")?.unwrap_or(0),kind:d.listed("tool kind",&d.text("kind"),ToolKind::parse)?,grade_shift:d.whole("grade-shift")?,opens:d.items("opens")?}),
        "furnishing"=>pack.furnishings.push(FurnishingDef {item:d.item(&name)?,kind:d.listed("furnishing kind",&d.text("kind"),FurnishingKind::parse)?,comfort:d.whole("comfort")?}),
        "book"=>pack.books.push(BookDef {item:d.item(&name)?,craft:d.opt_text("craft").map(|craft|d.id("skill",&craft).map(SkillId)).transpose()?,
            teaches:d.all("teaches").map(|node|d.id("recipe",value(node,0)).map(RecipeId)).collect::<Result<_>>()?,facts:d.all("fact").map(|node|value(node,0).to_owned()).collect(),
            min_proficiency:d.whole("min-proficiency")?,from:d.from()?,copies:d.opt_whole("copies")?,price:d.opt_whole("price")?}),
        "chest"=>pack.chests.push(ChestDef {id:ChestId(d.own()?),name,location:d.location("location")?,describe:d.text("describe"),searching_min:d.whole("searching-min")?,book:d.opt_item("book")?,key:d.opt_item("key")?,gear:d.opt_item("gear")?,items:d.counted("item",|item|d.item(item))?.into_iter().map(|(item,quantity)|ChestItem {item,quantity}).collect(),col:d.whole("col")?}),
        "dwelling"=>{
            let dwelling=DwellingDef {id:DwellingId(d.own()?),name,location:d.location("location")?,rung:d.listed("dwelling rung",&d.text("rung"),DwellingRung::parse)?,rent_weekly:d.opt_whole("rent-weekly")?,price:d.opt_whole("price")?,
                beds:d.whole("beds")?,comfort:d.whole("comfort")?,features:d.all("feature").map(|node|d.listed("dwelling feature",value(node,0),DwellingFeature::parse)).collect::<Result<_>>()?,furnish_slots:d.whole("furnish-slots")?,describe:d.text("describe"),drawback:d.text("drawback")};
            dwelling.validate_beds().map_err(|error|source.error(error))?;
            pack.dwellings.push(dwelling);
        }
        "vista"=>pack.vistas.push(VistaDef {id:VistaId(d.own()?),name,location:d.location("location")?,describe:d.text("describe"),best_at:d.text("best-at")}),
        "town"=>{
            let market_day:Option<u8>=d.opt_whole("market-day")?;
            if market_day.is_some_and(|day|day>6) {return Err(source.error("market-day is a day of the week, 0..6"));}
            pack.towns.push(TownDef {location:LocationId(d.id("location",&name)?),tavern:d.text("tavern"),describe:d.text("describe"),house_dish:d.item(&d.text("house-dish"))?,house_drink:d.item(&d.text("house-drink"))?,
                bathhouse_fee:d.opt_whole("bathhouse-fee")?,brewhouse:d.flag("brewhouse"),kitchen_fee:d.whole("kitchen-fee")?,market_day,grocer_lacks:d.items("grocer-lacks")?,rooms:d.opt_whole("rooms")?.unwrap_or(0)});
        }
        "floor-life"=>{
            let floor=name.parse::<u8>().ok().filter(|floor|floor.to_string()==name).ok_or_else(||source.error("a floor-life is named by its floor's number"))?;
            pack.floor_lives.push(FloorLifeDef {floor,weather:d.counted("weather",|kind|d.listed("weather",kind,Weather::parse))?,weather_note:d.text("weather-note"),
                scarce:d.opt_text("scarce").map(|stock|d.listed("stock",&stock,Stock::parse)).transpose()?,tempering_keys:d.items("tempering-key")?});
        }
        "feast-day"=>{
            // A cook-off is judged within its own day, after it has begun.
            let cook_off=d.one("cook-off").map(|node|d.need::<u16>(node,"judged")).transpose()?;
            if cook_off.is_some_and(|judged|judged==0||u32::from(judged)>=a2_base::time::MINUTES_PER_DAY) {return Err(source.error("cook-off judged= is a minute of the day, 1..1439"));}
            let hunt=d.one("hunt").map(|node|Ok::<_,Error>(a2_content::FeastHuntDef {days:d.need(node,"days")?,spawns:d.need(node,"spawns")?,experience:d.need(node,"experience")?})).transpose()?;
            if hunt.as_ref().is_some_and(|hunt|hunt.days==0||!(1000..=5000).contains(&hunt.spawns)||!(1000..=5000).contains(&hunt.experience)) {return Err(source.error("a hunt lasts 1 to 255 days, with spawns= and experience= 1000 to 5000 permille of the usual"));}
            pack.feast_days.push(FeastDayDef {id:FeastDayId(d.own()?),name,title:d.text("title"),day_of_year:d.whole("day-of-year")?,describe:d.text("describe"),served:d.item(&d.text("served"))?,cook_off,hunt});
        }
        "errand"=>pack.errands.push(ErrandDef {id:ErrandId(d.own()?),name,title:d.text("title"),giver:d.location("giver")?,summary:d.text("summary"),needs:d.counted("needs",|item|d.item(item))?,
            reward_book:d.opt_item("reward-book")?,reward_ingredient:d.opt_item("reward-ingredient")?,reward_key:d.opt_item("reward-key")?,reward_col:d.opt_whole("reward-col")?.unwrap_or(0)}),
        "pastime"=>{
            let also_gives=match (d.opt_text("also-gives-skill"),d.opt_text("also-gives-habit")) {
                (Some(skill),None)=>Some(PastimeGift::Skill(SkillId(d.id("skill",&skill)?))),
                (None,Some(habit))=>Some(PastimeGift::Habit(HabitId(d.id("habit",&habit)?))),
                (None,None)=>None,
                (Some(_),Some(_))=>return Err(source.error("a pastime gives one thing more: also-gives-skill or also-gives-habit, not both")),
            };
            pack.pastimes.push(PastimeDef {id:PastimeId(d.own()?),name,title:d.text("title"),describe:d.text("describe"),needs:d.opt_text("needs").map(|need|d.listed("pastime need",&need,PastimeNeed::parse)).transpose()?,
                fee:d.whole("fee")?,eases_per_hour:d.whole("eases-per-hour")?,leaves:d.opt_text("leaves").map(|left|d.condition(&left)).transpose()?,company:d.listed("company",&d.text("company"),Company::parse)?,
                liked_by:d.all("liked-by").map(|node|Ok((TraitId(d.id("trait",value(node,0))?),d.need(node,"amount")?))).collect::<Result<_>>()?,also_gives});
        }
        "angling"=>{
            // What fishing is belongs to the skill it is the practice of, and a pack says it once.
            d.id("skill",&name)?;
            if pack.angling!=AnglingDef::default() {return Err(source.error("a pack has one angling block"));}
            let worth=d.one("worth-by-grade").expect(CHECKED);
            pack.angling=AnglingDef {skill_gain:d.whole("skill-gain")?,empty_at_novice:d.whole("empty-at-novice")?,empty_at_master:d.whole("empty-at-master")?,rare_shift:d.whole("rare-shift")?,grade_step:d.whole("grade-step")?,grade_luck:d.whole("grade-luck")?,
                contest_rounds:d.whole("contest-rounds")?,contest_even:d.whole("contest-even")?,contest_floor:d.whole("contest-floor")?,contest_cap:d.whole("contest-cap")?,rod_pull:d.whole("rod-pull")?,find_base:d.whole("find-base")?,
                worth_by_grade:[d.at(worth,0)?,d.at(worth,1)?,d.at(worth,2)?,d.at(worth,3)?,d.at(worth,4)?],cook_premium:d.whole("cook-premium")?,ask_premium:d.whole("ask-premium")?,bait_stock:d.whole("bait-stock")?,creel:d.whole("creel")?};
            let angling=&pack.angling;
            if angling.grade_step==0||angling.contest_rounds==0||angling.empty_at_master>angling.empty_at_novice||angling.empty_at_novice>1000||angling.contest_floor>angling.contest_cap||angling.contest_cap>1000||angling.grade_luck>1000||angling.worth_by_grade.contains(&0) {
                return Err(source.error("angling needs a positive grade-step, contest-rounds and worth for each grade, empty-at-master no more than empty-at-novice, and chances of 0..1000 with contest-floor no more than contest-cap"));
            }
        }
        "stock-market"=>{
            let mut prices=[None;5];
            for (stock,price) in d.counted("price",|stock|d.listed("stock",stock,Stock::parse))? {if prices[stock.index()].replace(price).is_some() {return Err(source.error(format!("it prices {} twice",stock.name())));}}
            let Some(missing)=Stock::ALL.iter().find(|stock|prices[stock.index()].is_none()) else {pack.stock_markets.push(StockMarketDef {location:LocationId(d.id("location",&name)?),prices:prices.map(|price|price.expect("every stock is priced"))});return Ok(());};
            return Err(source.error(format!("it has no price for {}",missing.name())));
        }
        "materials-rules"=>{
            if name!="world" {return Err(source.error("the one materials-rules block is named \"world\""));}
            let grades:Vec<u16>=d.all("game-grade").map(|node|d.at(node,0)).collect::<Result<_>>()?;
            let game_grades:[u16;5]=grades.try_into().map_err(|_|source.error("game-grade is written five times, once for each grade"))?;
            if game_grades.iter().map(|share|u32::from(*share)).sum::<u32>()!=1000 {return Err(source.error("its game-grade shares add to 1000"));}
            let permille=|field:&str|->Result<u16> {let found:u16=d.whole(field)?;if found>1000 {return Err(source.error(format!("{field} must be 0..1000")));}Ok(found)};
            pack.materials_rules=MaterialsDef {stock_spread:permille("stock-spread")?,stock_swing:permille("stock-swing")?,game_grades,
                third_slot_level:d.whole("third-slot-level")?,chest_notice:permille("chest-notice")?,lesson_minutes:d.whole("lesson-minutes")?,lesson_fee:d.whole("lesson-fee")?,loan_minutes:d.whole("loan-minutes")?,
                order_days:d.whole("order-days")?,order_markup:d.whole("order-markup")?,order_offer:d.whole("order-offer")?,book_resale:permille("book-resale")?,purchase_share:permille("purchase-share")?,hunt_hours:d.whole("hunt-hours")?,leaning:permille("leaning")?,
                errand_grade:{let grade:u8=d.whole("errand-grade")?;if !(1..=5).contains(&grade) {return Err(source.error("errand-grade must be 1..5"));}grade},
                apprenticeship:{
                    let (days,max_days):(u16,u16)=(d.whole("apprentice-days")?,d.whole("apprentice-max-days")?);
                    if days==0||days>max_days {return Err(source.error("apprentice-days is at least one day and no more than apprentice-max-days"));}
                    let mut crafts:Vec<SkillId>=d.all("apprentice-craft").map(|node|d.id("skill",value(node,0)).map(SkillId)).collect::<Result<_>>()?;
                    crafts.sort_unstable();
                    if crafts.windows(2).any(|pair|pair[0]==pair[1]) {return Err(source.error("an apprentice-craft is named once"));}
                    ApprenticeshipDef {fee:d.whole("apprentice-fee")?,days,max_days,labour:permille("apprentice-labour")?,lesson_gain:d.whole("apprentice-lesson-gain")?,graduation_lessons:d.whole("graduation-lessons")?,pupils_for_name:d.whole("pupils-for-name")?,crafts}
                }};
        }
        "household"=>{
            // A pack keeps house one way, so the one block has the one name.
            if name!="rules" || pack.household!=HouseholdDef::default() {return Err(source.error("a pack has one household block, named rules"));}
            fn word<'n>(node:&'n Node,property:&str)->Option<&'n str> {node.prop(property).map(|value|value.as_string().expect(CHECKED))}
            let beds=d.all("bed").map(|node|{
                let (price,rest):(u16,u16)=(d.need(node,"price")?,d.need(node,"rest")?);
                if rest>1000 {return Err(source.error("a bed's rest is 0..1000"));}
                Ok(BedDef {bed:d.listed("bed",value(node,0),Lodging::parse)?,comfort:d.need(node,"comfort")?,price,rest,leaves:word(node,"leaves").map(|left|d.condition(left)).transpose()?})
            }).collect::<Result<Vec<_>>>()?;
            let tenures=d.all("tenure").map(|node|Ok(TenureDef {rung:d.listed("dwelling rung",value(node,0),DwellingRung::parse)?,comfort_cap:d.need(node,"comfort-cap")?,
                dues:d.listed("dues",word(node,"dues").expect(CHECKED),Dues::parse)?,entry:d.listed("entry",word(node,"entry").expect(CHECKED),Entry::parse)?,places:d.need(node,"places")?})).collect::<Result<Vec<_>>>()?;
            let measure=d.one("places").expect(CHECKED);
            let places=PlacesDef {stack:d.need(measure,"stack")?,stock:d.need(measure,"stock")?,parts:d.need(measure,"parts")?,remedy:d.prop(measure,"remedy")?.unwrap_or(0)};
            if places.stack==0 || places.stock==0 || places.parts==0 {return Err(source.error("a place holds at least one of anything"));}
            let storing=d.all("storing").map(|node|Ok(StoringDef {kind:d.listed("furnishing kind",value(node,0),FurnishingKind::parse)?,places:d.need(node,"places")?,per_grade:d.need(node,"per-grade")?})).collect::<Result<Vec<_>>>()?;
            let keeps=d.all("keeps").map(|node|{
                let feature=d.listed("dwelling feature",value(node,0),DwellingFeature::parse)?;
                if !matches!(feature,DwellingFeature::Larder|DwellingFeature::Cellar) {return Err(source.error("only a larder and a cellar keep a sort of thing"));}
                Ok(KeepsDef {feature,places:d.need(node,"places")?})
            }).collect::<Result<Vec<_>>>()?;
            if storing.iter().enumerate().any(|(at,def)|storing[..at].iter().any(|earlier|earlier.kind==def.kind)) || keeps.iter().enumerate().any(|(at,def)|keeps[..at].iter().any(|earlier|earlier.feature==def.feature)) {return Err(source.error("a household block says each storing furnishing and each keeping feature once"));}
            if Lodging::ALL.iter().any(|bed|beds.iter().filter(|def|def.bed==*bed).count()!=1) || DwellingRung::ALL.iter().any(|rung|tenures.iter().filter(|def|def.rung==*rung).count()!=1) {return Err(source.error("a household block says each bed and each tenure once"));}
            let rule=|rule:&str|d.id("rel-rule",rule).map(RelRuleId);
            let (trait_of,habit_of)=(|held:&str|d.id("trait",held).map(TraitId),|held:&str|d.id("habit",held).map(HabitId));
            let grates=d.all("grate").map(|node|{
                let by=match (word(node,"by-trait"),word(node,"by-habit")) {
                    (Some(held),None)=>Bearing::Trait(trait_of(held)?),
                    (None,Some(held))=>Bearing::Habit(habit_of(held)?,d.prop(node,"at")?.ok_or_else(||source.error("a grate by a habit says at= what level"))?),
                    _=>return Err(source.error("a grate is by one thing: by-trait or by-habit")),
                };
                let on=match (word(node,"on-trait"),word(node,"on-without-habit")) {
                    (None,None)=>Bearing::Anyone,(Some(held),None)=>Bearing::Trait(trait_of(held)?),(None,Some(held))=>Bearing::NoHabit(habit_of(held)?),
                    _=>return Err(source.error("a grate is on one thing: on-trait or on-without-habit")),
                };
                Ok(GrateDef {rule:rule(value(node,0))?,by,on})
            }).collect::<Result<Vec<_>>>()?;
            let (evict_after,estate_markdown):(u8,u16)=(d.whole("evict-after")?,d.whole("estate-markdown")?);
            if evict_after==0 || estate_markdown>1000 {return Err(source.error("evict-after is at least 1 and estate-markdown is 0..1000"));}
            pack.household=HouseholdDef {beds,tenures,comfort_need:d.whole("comfort-need")?,badly_short:d.whole("badly-short")?,night_minutes:d.whole("night-minutes")?,
                slept_well:Some(d.condition(&d.text("slept-well"))?),slept_badly:Some(d.condition(&d.text("slept-badly"))?),evict_after,estate_markdown,estate_days:d.whole("estate-days")?,
                station_shift:d.whole("station-shift")?,warm:Some(rule(&d.text("warm"))?),grates,census_day:d.whole("census-day")?,places,storing,keeps,reserve_weeks:d.whole("reserve-weeks")?,room_nights:d.whole("room-nights")?,bedtime_fatigue:d.whole("bedtime-fatigue")?,leave_after_nights:d.whole("leave-after-nights")?,heir_affinity:d.whole("heir-affinity")?};
        }
        "crafting"=>{
            if pack.crafting!=CraftingDef::default() {return Err(source.error("a pack has one crafting block"));}
            let stations=d.all("station").map(|node|{
                let place=d.listed("station place",node.prop("at").and_then(|value|value.as_string()).expect(CHECKED),StationPlace::parse)?;
                Ok(StationRule {station:d.listed("station",value(node,0),Station::parse)?,place,fee:d.prop(node,"fee")?})
            }).collect::<Result<Vec<_>>>()?;
            if let Some(rule)=stations.iter().find(|rule|rule.fee.is_none() && rule.place!=StationPlace::Wild && rule.station!=Station::Kitchen) {return Err(source.error(format!("the station {} needs fee=: only a town's kitchen has its fee from the town",rule.station.name())));}
            let (grade_step,age_days):(u16,u8)=(d.whole("grade-step")?,d.whole("age-days")?);
            if grade_step==0 || age_days==0 {return Err(source.error("grade-step and age-days are at least 1"));}
            pack.crafting=CraftingDef {grade_step,input_bonus:d.whole("input-bonus")?,quality_per_grade:d.whole("quality-per-grade")?,practice_gain:d.whole("practice-gain")?,age_days,age_cap:d.whole("age-cap")?,
                work_out_margin:d.whole("work-out-margin")?,work_out_minutes:d.whole("work-out-minutes")?,take_apart_base:d.whole("take-apart-base")?,take_apart_floor:d.whole("take-apart-floor")?,
                npc_tier:d.opt_text("npc-tier").map(|tier|d.listed("item rarity",&tier,ItemRarity::parse)).transpose()?,maker_discount:d.whole("maker-discount")?,stock_pieces:d.whole("stock-pieces")?,collect_urgency:d.whole("collect-urgency")?,cook_urgency:d.whole("cook-urgency")?,campfire_cap:d.whole("campfire-cap")?,public_kitchen_cap:d.whole("public-kitchen-cap")?,home_kitchen_cap:d.whole("home-kitchen-cap")?,stations};
        }
        "counter"=>{
            if pack.counters!=CounterDef::default() {return Err(source.error("a pack has one counter block"));}
            let (diners_per_hour,menu_lines,stall_grade,restaurant_kitchen_cap):(u16,u8,u8,u8)=(d.whole("diners-per-hour")?,d.whole("menu-lines")?,d.whole("stall-grade")?,d.whole("restaurant-kitchen-cap")?);
            if diners_per_hour==0||menu_lines==0 {return Err(source.error("diners-per-hour and menu-lines are at least 1"));}
            if !(1..=5).contains(&stall_grade)||!(1..=5).contains(&restaurant_kitchen_cap) {return Err(source.error("stall-grade and restaurant-kitchen-cap are grades, 1 to 5"));}
            let (signature_grade,signature_praise,regular_visits):(u8,u16,u16)=(d.whole("signature-grade")?,d.whole("signature-praise")?,d.whole("regular-visits")?);
            if !(1..=5).contains(&signature_grade)||signature_praise==0||regular_visits==0 {return Err(source.error("signature-grade is a grade, 1 to 5, and signature-praise and regular-visits at least 1"));}
            pack.counters=CounterDef {diners_per_hour,menu_lines,stall_grade,stall_price:d.whole("stall-price")?,stall_fee:d.whole("stall-fee")?,restaurant_kitchen_cap,markup:d.whole("markup")?,signature_grade,signature_praise,regular_visits};
        }
        "bar"=>{
            if pack.bar!=BarDef::default() {return Err(source.error("a pack has one bar block"));}
            let bar=BarDef {rumour_lines:d.whole("rumour-lines")?,rumour_resale:d.whole("rumour-resale")?,songs_per_town:d.whole("songs-per-town")?,song_weight:d.whole("song-weight")?,song_confidence:d.whole("song-confidence")?,song_days:d.whole("song-days")?,
                regular_familiarity:d.whole("regular-familiarity")?,confide_drunk:d.whole("confide-drunk")?,confide_sober:d.whole("confide-sober")?,bar_talk:d.whole("bar-talk")?};
            if bar.rumour_lines==0 {return Err(source.error("rumour-lines is at least 1"));}
            if bar.song_confidence>1000 {return Err(source.error("song-confidence is a confidence, 0..1000"));}
            if bar.regular_familiarity>1000||bar.confide_drunk>1000||bar.confide_sober>1000 {return Err(source.error("regular-familiarity is a familiarity and confide-drunk and confide-sober are chances, 0..1000"));}
            pack.bar=bar;
        }
        "brewing"=>{
            if pack.brewing!=BrewingDef::default() {return Err(source.error("a pack has one brewing block"));}
            let brewing=BrewingDef {cask_cups:d.whole("cask-cups")?,cask_hire:d.whole("cask-hire")?,bad_cask:d.whole("bad-cask")?,spoil:d.whole("spoil")?,stuck:d.whole("stuck")?,keeps_days:d.whole("keeps-days")?};
            if brewing.cask_cups==0 {return Err(source.error("cask-cups is at least 1: a cask holds something"));}
            if brewing.bad_cask>1000||brewing.spoil>1000||brewing.stuck>1000 {return Err(source.error("bad-cask, spoil and stuck are chances, 0..1000"));}
            pack.brewing=brewing;
        }
        "cellar"=>{
            let town=LocationId(d.id("location",&name)?);
            if d.all("favours").next().is_none() {return Err(source.error("a cellar says what it favours"));}
            for node in d.all("favours") {
                let favours=d.listed("drink kind",value(node,0),DrinkKind::parse)?;
                if pack.cellars.iter().any(|known|known.town==town&&known.favours==favours) {return Err(source.error(format!("the cellars of {name} say twice what they do to {}",favours.name())));}
                let grade:i8=d.need(node,"grade")?;
                if grade==0||!(-4..=4).contains(&grade) {return Err(source.error("a cellar's grade is a change of one to four grades, up or down"));}
                let says=node.prop("says").and_then(|said|said.as_string()).filter(|said|!said.is_empty()).ok_or_else(||source.error("a cellar says how its character is told"))?.to_owned();
                pack.cellars.push(CellarDef {town,favours,grade,says});
            }
        }
        "relationships"=>relationships::compile(&d,pack)?,
        category if nerve::OWNS.contains(&category)=>nerve::compile(&d,&name,pack)?,
        category if leisure::KEYED.contains(&category)=>leisure::compile(&d,&name,pack)?,
        category if apothecary::KEYED.contains(&category)=>apothecary::compile(&d,&name,pack)?,
        category if medicine::KEYED.contains(&category)=>medicine::compile(&d,&name,pack)?,
        category if whimsy::owns(category)=>whimsy::compile(&d,&name,pack)?,
        category if garden::owns(category)=>garden::compile(&d,&name,pack)?,
        category if dungeon::owns(category)=>dungeon::compile(&d,&name,pack)?,
        category if patronage::owns(category)=>patronage::compile(&d,&name,pack)?,
        _=>return Err(source.error("unsupported category")),
    }
    Ok(())
}

/// Puts each table that has ids of its own in id order, which is how it is indexed.
pub(super) fn finish(pack:&mut Content) {
    macro_rules! sort {($($field:ident),*)=>{$(pack.$field.sort_by_key(|def|def.id);)*};}
    sort!(waters,game,recipes,chests,dwellings,vistas,feast_days,errands,pastimes);
    leisure::finish(pack);
}

/// What the tables say of each other, once all of them are full: every item is of the
/// kind its table is for, every name is the name of the right kind of thing, and the
/// shares of a catch table and of a floor's weather come to the whole.
/// What can be settled only once every declaration has been read.
pub(super) fn settle(pack:&mut Content) {garden::settle(pack);}

pub(super) fn validate(nodes:&[SourceNode],pack:&Content)->Result<()> {
    macro_rules! dense {($($field:ident),*)=>{$(if pack.$field.iter().enumerate().any(|(index,def)|def.id.index()!=index) {return Err(Error::new(concat!("content: ",stringify!($field)," IDs must form a dense table")));})*};}
    dense!(waters,game,recipes,chests,dwellings,vistas,feast_days,errands,pastimes);
    if !pack.waters.is_empty() && pack.angling==AnglingDef::default() {return Err(Error::new("content: a pack with waters says what fishing is in an angling block"));}
    if !pack.game.is_empty() && pack.stalking==StalkingDef::default() {return Err(Error::new("content: a pack with game says what stalking is in a stalking block"));}
    if !pack.dwellings.is_empty() && pack.household.tenures.is_empty() {return Err(Error::new("content: a pack with dwellings needs a household block to say how they are held"));}
    // A week under one roof is no one event, so there is none for a memory of it to point at.
    if pack.household.warm.iter().chain(pack.household.grates.iter().map(|grate|&grate.rule)).any(|rule|pack.rel_rules[rule.index()].memory) {return Err(Error::new("content: the relationship rules a household block names say memory #false"));}
    if !pack.recipes.is_empty() && pack.crafting.grade_step==0 {return Err(Error::new("content: a pack with recipes needs a crafting block"));}
    macro_rules! held {($($field:ident),*)=>{($({let mut items:Vec<ItemKindId>=pack.$field.iter().map(|def|def.item).collect();items.sort_unstable();items.dedup();items},)*)};}
    let (keys,ingredients,fish,dishes,drinks,books)=held!(keys,ingredients,fish,dishes,drinks,books);
    let item=|id:ItemKindId|&pack.items[id.index()];
    let called=|id:ItemKindId|item(id).name.as_str();
    let mut named=hashbrown::HashMap::<&str,&ItemKindDef>::with_capacity(pack.items.len());
    for def in &pack.items {named.entry(def.name.as_str()).or_insert(def);}
    for source in nodes.iter().filter(|source|owns(source.category())) {
        let name=source.name()?;
        let refuse=|message:String|Err(source.error(format!("{} {name}: {message}",source.category())));
        // The item a declaration is keyed by, where it is keyed by one, and the kinds of item its table is for.
        let own=named.get(name).copied();
        let fits=|kinds:&[ItemKind]|own.is_some_and(|def|kinds.contains(&def.kind));
        let kinds:&[ItemKind]=match source.category() {
            "material"=>&[ItemKind::Material],"remedy"|"dressing"=>&[ItemKind::Consumable],"key"=>&[ItemKind::Key],"ingredient"=>&[ItemKind::Ingredient],"fish"=>&[ItemKind::Ingredient,ItemKind::Key],"dish"=>&[ItemKind::Food],"tool"=>&[ItemKind::Tool],"furnishing"=>&[ItemKind::Furnishing],"book"=>&[ItemKind::Book],
            // A draught heals as a consumable does, so the consumable that is one may say so.
            "drink" if own.is_some_and(|def|pack.drinks.iter().any(|drink|drink.item==def.id && drink.kind==DrinkKind::Draught))=>&[ItemKind::Drink,ItemKind::Consumable],
            "drink"=>&[ItemKind::Drink],
            _=>&[],
        };
        if !kinds.is_empty() && !fits(kinds) {return refuse(format!("its item is of kind {}, and this table is for {}",own.map_or("nothing",|def|def.kind.name()),kinds.iter().map(|kind|kind.name()).collect::<Vec<_>>().join(" or ")));}
        match source.category() {
            "water"=>{
                let water=pack.waters.iter().find(|def|def.name==name).expect("compiled water");
                if let Some(named)=water.named_fish && !pack.fish.iter().any(|def|def.item==named && def.named) {return refuse(format!("its named-fish {} is not a fish that is named",called(named)));}
                for line in &water.catches {
                    if fish.binary_search(&line.fish).is_err() {return refuse(format!("it catches {}, which is not a fish",called(line.fish)));}
                    if let Some(bait)=line.bait && !pack.ingredients.iter().any(|def|def.item==bait && def.group==Some(FoodGroup::Bait))&&!pack.materials.iter().any(|def|def.item==bait) {return refuse(format!("{} is not a bait ingredient or a material",called(bait)));}
                }
                if water.catches.iter().map(|line|u32::from(line.weight)).sum::<u32>()!=1000 {return refuse("its catch weights add to 1000".into());}
            }
            "game"=>{
                let game=pack.game.iter().find(|def|def.name==name).expect("compiled game");
                let place=&pack.locations[game.location.index()];
                // Game lives in the open country, and a town is no place to go after it.
                if place.safe || place.kind!=LocationKind::Field {return refuse(format!("it lives at {}, which is no field",place.name));}
                if game.regrow==0 || game.regrow>game.stock {return refuse("it regrows at least one head a day and no more than it holds".into());}
                let Some(meat)=pack.ingredients.iter().find(|def|def.item==game.meat) else {return refuse(format!("its meat {} is no ingredient",called(game.meat)));};
                if meat.group!=Some(FoodGroup::Game) || !matches!(meat.from,Origin::Game(_)) {return refuse(format!("its meat {} is game: of the game group, and from how=\"game\"",called(game.meat)));}
            }
            "recipe"=>{
                let recipe=pack.recipes.iter().find(|def|def.name==name).expect("compiled recipe");
                if let Some((key,_))=recipe.keys.iter().find(|(key,_)|keys.binary_search(key).is_err()) {return refuse(format!("it asks for the key {}, which is not a key",called(*key)));}
                if let Made::Tempering {plus,..}=recipe.makes && pack.recipes.iter().any(|other|other.id!=recipe.id && matches!(other.makes,Made::Tempering {plus:same,..} if same==plus)) {return refuse(format!("another recipe tempers to +{plus} as well"));}
                // A drink goes into another drink only where that one is mixed at once and needs no cask: a drink mixed to order.
                let a_drink=|asked:&ItemKindId|drinks.binary_search(asked).is_ok();
                let mixes=matches!(recipe.makes,Made::Item(kind) if a_drink(&kind)) && recipe.batch_days==0 && !recipe.needs_cask;
                if let Some(asked)=recipe.ingredients.iter().find_map(|(need,_)|match need {IngredientNeed::Item(asked) if a_drink(asked) && !mixes=>Some(*asked),_=>None}) {return refuse(format!("its ingredient {} is a drink, which goes only into a drink mixed at once without a cask",called(asked)));}
                if let Some(asked)=recipe.ingredients.iter().find_map(|(need,_)|match need {IngredientNeed::Item(asked) if ingredients.binary_search(asked).is_err() && fish.binary_search(asked).is_err() && keys.binary_search(asked).is_err() && !a_drink(asked)=>Some(*asked),_=>None}) {return refuse(format!("its ingredient {} is not an ingredient, a fish, a key or a drink",called(asked)));}
                for (need,_) in &recipe.ingredients {
                    if let IngredientNeed::Item(asked)=need && let Some(step)=pack.hazard(*asked).and_then(|hazard|hazard.prepare) && pack.made_to_swallow(recipe.id) && !pack.performs(recipe.id,step) {return refuse(format!("its ingredient {} has to be prepared by a {} step, which the recipe lacks",called(*asked),step.name()));}
                }
                for row in pack.recipe_steps.iter().filter(|row|row.recipe==recipe.id) {
                    let asked=recipe.ingredients.iter().any(|(need,_)|match need {
                        IngredientNeed::Item(item)=>pack.hazard(*item).and_then(|hazard|hazard.prepare)==Some(row.step),
                        IngredientNeed::AnyOf(group)=>pack.ingredients.iter().any(|def|def.group==Some(*group)&&pack.hazard(def.item).and_then(|hazard|hazard.prepare)==Some(row.step)),
                    });
                    if !asked||!pack.made_to_swallow(recipe.id) {return refuse(format!("its step {} prepares nothing it asks for that is to be eaten or drunk",row.step.name()));}
                }
                // A book is what says a recipe is in it; a recipe that names its book has to agree.
                if let Some(book)=text(&source.node,"in-book") && !pack.books.iter().any(|def|called(def.item)==book && def.teaches.contains(&recipe.id)) {return refuse(format!("it is in-book {book}, which is not a book that teaches it"));}
            }
            "tool"=>{
                let tool=pack.tools.iter().find(|def|called(def.item)==name).expect("compiled tool");
                if (tool.kind==ToolKind::Light)!=(tool.burn_minutes>0)||tool.kind!=ToolKind::Light&&tool.fuel.is_some() {return refuse("only lights have positive burn minutes or fuel".into());}
                if tool.fuel.is_some_and(|fuel|fuel==tool.item) {return refuse("a reusable lamp cannot burn itself as fuel".into());}
                // A rod opens fish; a tool of game opens the meat of the game it takes.
                if tool.kind==ToolKind::Game {
                    if let Some(opened)=tool.opens.iter().find(|opened|!pack.game.iter().any(|game|game.meat==**opened)) {return refuse(format!("it opens {}, which is the meat of no game",called(*opened)));}
                } else if let Some(opened)=tool.opens.iter().find(|opened|fish.binary_search(opened).is_err()) {return refuse(format!("it opens {}, which is not a fish",called(*opened)));}
            }
            "chest"=>{
                let chest=pack.chests.iter().find(|def|def.name==name).expect("compiled chest");
                if let Some(book)=chest.book && books.binary_search(&book).is_err() {return refuse(format!("its book {} is not a book",called(book)));}
                if let Some(key)=chest.key && keys.binary_search(&key).is_err() {return refuse(format!("its key {} is not a key",called(key)));}
                if let Some(gear)=chest.gear && !matches!(item(gear).kind,ItemKind::Weapon|ItemKind::Armor) {return refuse(format!("its gear {} is not a weapon or armor",called(gear)));}
            }
            "town"=>{
                let town=pack.towns.iter().find(|def|pack.locations[def.location.index()].name==name).expect("compiled town");
                if dishes.binary_search(&town.house_dish).is_err() {return refuse(format!("its house-dish {} is not a dish",called(town.house_dish)));}
                if drinks.binary_search(&town.house_drink).is_err() {return refuse(format!("its house-drink {} is not a drink",called(town.house_drink)));}
                if let Some(staple)=town.grocer_lacks.iter().find(|staple|ingredients.binary_search(staple).is_err()) {return refuse(format!("its grocer lacks {}, which is not an ingredient",called(*staple)));}
            }
            "floor-life"=>{
                let life=pack.floor_lives.iter().find(|def|def.floor.to_string()==name).expect("compiled floor-life");
                if life.weather.iter().map(|(_,weight)|u32::from(*weight)).sum::<u32>()!=1000 {return refuse("its weather weights add to 1000".into());}
                if let Some(key)=life.tempering_keys.iter().find(|key|keys.binary_search(key).is_err()) {return refuse(format!("its tempering-key {} is not a key",called(*key)));}
            }
            "feast-day"=>{
                let served=pack.feast_days.iter().find(|def|def.name==name).expect("compiled feast-day").served;
                if dishes.binary_search(&served).is_err() && drinks.binary_search(&served).is_err() {return refuse(format!("it serves {}, which is not a dish or a drink",called(served)));}
            }
            "errand"=>{
                let errand=pack.errands.iter().find(|def|def.name==name).expect("compiled errand");
                if let Some((asked,_))=errand.needs.iter().find(|(asked,_)|item(*asked).kind!=ItemKind::Material && ingredients.binary_search(asked).is_err() && fish.binary_search(asked).is_err() && keys.binary_search(asked).is_err()) {return refuse(format!("it needs {}, which is not a material, an ingredient, a fish or a key",called(*asked)));}
                if let Some(book)=errand.reward_book && books.binary_search(&book).is_err() {return refuse(format!("its reward-book {} is not a book",called(book)));}
                if let Some(given)=errand.reward_ingredient && ingredients.binary_search(&given).is_err() && fish.binary_search(&given).is_err() {return refuse(format!("its reward-ingredient {} is not an ingredient",called(given)));}
                if let Some(key)=errand.reward_key && keys.binary_search(&key).is_err() {return refuse(format!("its reward-key {} is not a key",called(key)));}
            }
            "dish"=>{
                // A dish soothes a response that passes: a lasting mark is not eased by a meal.
                let item=own.expect("a dish is keyed by its item").id;
                if let Some(row)=pack.soothes(item).find(|row|!pack.nerve_entries.iter().any(|entry|entry.mark==row.mark&&!entry.held&&!entry.persistent)) {return refuse(format!("it soothes {}, which is the mark of no passing nerve response",pack.traits[row.mark.index()].name));}
            }
            _=>{}
        }
    }
    apothecary::validate(pack)?;
    medicine::validate(pack)?;
    dungeon::validate(pack)?;
    whimsy::validate(pack)?;
    relationships::validate(nodes,pack)?;
    nerve::validate(nodes,pack)?;
    origins::validate(pack)?;
    leisure::validate(nodes,pack)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod integer_tests {
    use super::*;

    #[test]
    fn optional_life_numbers_fail_when_the_integer_exceeds_the_signed_domain() {
        for text in ["book \"test\" { copies 9223372036854775808; }","book \"test\" { copies 1 amount=18446744073709551615; }"] {
            let node=crate::kdl::parse(text).unwrap().remove(0);
            let source=SourceNode {node,path:"life.kdl".into(),line:1};
            let fields=&[opt("copies",W).with(&[("amount",Is::Whole,false)])];
            let error=check(&source,fields).unwrap_err().to_string();
            assert!(error.contains("life.kdl:1")&&error.contains("outside the signed integer range"),"{error}");
        }
    }
}
