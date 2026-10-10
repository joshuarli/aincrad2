//! The story of a thing. A thing that is one of a kind and worth following (made,
//! tempered, rare, a boss's prize, a book, or something that changed hands) tells on its
//! sheet where it has been: its making and why it came out as good as it did, every
//! change of hands and how, each tempering and mending, the kept fights it was carried
//! into, and where it is now. Food, drink, remedies and fish are counted, not singled out,
//! so theirs is the story of one making or one catch: who made it and from what, who it
//! passed to, who had some and what it did for them, and what is left. What happened is
//! `a2_analysis::things`'s to say; this only words it.
use super::assets::html;
use minijinja::context;
use std::collections::BTreeSet;
use std::fmt::Write;
use a2_analysis::scales::numeral;
use a2_analysis::things::{Came,Gone,How,ItemStory,LotCame,LotStory,LotWhat,Making,Rests,Step,What};
use a2_base::SimTime;
use a2_base::ids::{ItemId,ItemKindId,LocationId,LotId,PlayerId};
use a2_content::runtime::{ChronicleName,ScaleName};
use a2_content::{IngredientNeed,ItemKind};
use a2_sim::bridge::FightResult;
use a2_sim::state::ItemInstance;
use super::codex::Term;
use super::sheets::{Ctx,Entry,Facts,Ref};
use super::skeleton::Skeleton;
use super::works::{capital,col,plural};
use super::{escape,proper_name,rarity_name};

/// The most things a person's sheet names in one row, and the most the page's strip lists.
const PER_ROW:usize=6;
const IN_STRIP:usize=5;
/// How much story a thing needs before the page's strip lists it: two changes of hands and a
/// boss's fall, or four changes of hands. Nearly every made or bought thing is handed on
/// or tempered once, so below this the strip is the ordinary traffic of the run, not the few
/// things that stand out; those stay on the sheets of whoever made or carried them.
pub(super) const WORTH_LISTING:i64=800;

fn days(from:SimTime,until:SimTime)->String {if from.day()==until.day() {format!("Day {}",from.day())} else {format!("Days {}–{}",from.day(),until.day())}}

/// Every thing of note and every followed count of a history, each with its story as far
/// as ranking needs it, gathered the first time a page asks.
pub(super) struct Noted {pub(super) items:Vec<ItemStory>,pub(super) lots:Vec<LotStory>}

impl<'a> Ctx<'a> {
    fn who(&self,id:PlayerId)->String {self.mention(Ref::Player(id))}
    fn at(&self,at:Option<LocationId>)->String {at.map_or(String::new(),|at|format!(" at {}",self.mention(Ref::Location(at))))}
    pub(super) fn noted(&self)->&Noted {
        self.noted.get_or_init(||{
            let (world,content)=(&self.saved.world,&self.saved.content);
            let items=self.things.items_of_note(world,content).into_iter().map(|(item,_)|self.things.item_sketch(world,content,item)).collect();
            let mut lots:Vec<LotStory>=(0..world.lots.len()).map(|lot|self.things.lot(world,content,LotId(u32::try_from(lot).expect("lots fit")))).collect();
            lots.sort_by_key(|story|(std::cmp::Reverse(story.weight),story.lot));
            Noted {items,lots}
        })
    }
    /// What a followed count is called where a passage has no words of its own for it.
    pub(super) fn lot_label(&self,id:LotId)->String {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let lot=&world.lots[id.index()];
        let whose=world.chronicle[lot.origin.index()].actors.first().map_or("Nobody",|maker|a2_analysis::history::player_name(world,content,*maker));
        format!("{whose}'s {}",proper_name(&content.items[lot.kind.index()].name))
    }
    /// What having one of a kind of thing is called.
    fn had(&self,kind:ItemKindId)->&'static str {match self.saved.content.items[kind.index()].kind {ItemKind::Drink=>"drank",ItemKind::Food|ItemKind::Ingredient=>"ate",_=>"used"}}

    /// A making in sentences: who, where and at what, how good and why, what went in and
    /// where it came from, whose order it was, and what else the chronicle said of it.
    /// `count` is how many were made of a counted thing, and `of` the followed count its
    /// main ingredient was taken from.
    #[allow(clippy::too_many_arguments)]
    fn making_told(&self,making:&Making,time:SimTime,at:Option<LocationId>,kind:ItemKindId,grade:u8,count:Option<u16>,of:Option<LotId>)->String {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let maker=self.who(making.maker);
        let recipe=making.recipe.map(|id|&content.recipes[id.index()]);
        let what=count.map_or_else(||"it".to_owned(),|count|format!("{count} of it"));
        let stood=recipe.is_some_and(|recipe|recipe.batch_days>0);
        let mut out=if stood {format!("{maker} took {what} from a batch that had stood{}",self.at(at))}
            else {format!("{maker} made {what}{}{}",self.at(at),recipe.map_or(String::new(),|recipe|format!(", at the {}",recipe.station.name())))};
        write!(out,": {} work, grade {}.",self.grade(kind,grade),numeral(grade)).expect("string write");
        let rules=&content.crafting;
        if let (Some(recipe),Some(reach))=(recipe,making.reach) {
            let base=content.reach_grade(reach,recipe.difficulty,0);
            write!(out," Their {} reached {} ({reach} of 1000) in this work against the {} the recipe asks, and a grade is won for each {} over: grade {}.",self.mention(Term::Skill(recipe.craft)),
                escape(self.scale(ScaleName::SkillProficiency).read(i32::from(reach)).word()),recipe.difficulty,rules.grade_step,numeral(base)).expect("string write");
            let cap=making.main.map(|main|main.saturating_add(rules.input_bonus).min(5));
            let capped=cap.is_some_and(|cap|grade==cap&&base>cap);
            match making.main {
                Some(main) if capped=>out.push_str(&self.say_counted("things-capped",rules.input_bonus,&[("{main}",numeral(main).to_string()),("{grade}",numeral(grade).to_string())])),
                main=>{
                    if grade!=base {write!(out," Where it was made moved that to grade {}.",numeral(grade)).expect("string write");}
                    if let Some(main)=main {write!(out," Its main ingredient was grade {}.",numeral(main)).expect("string write");}
                },
            }
        } else if recipe.is_some_and(|recipe|stood&&recipe.ages) {
            out.push_str(&self.say_counted("things-ages",rules.age_days,&[("{cap}",numeral(rules.age_cap).to_string())]));
        }
        if let Some(recipe)=recipe {
            let mut goes:Vec<String>=recipe.fuel.iter().map(|(stock,amount)|format!("{amount} {}",stock.name())).chain(recipe.parts.iter().map(|(part,count)|format!("{count} {}",part.name().replace('-'," ")))).collect();
            goes.extend(recipe.keys.iter().map(|(kind,count)|format!("{count} {}",self.mention(Ref::Kind(*kind)))));
            goes.extend(recipe.ingredients.iter().map(|(need,count)|match need {IngredientNeed::Item(kind)=>format!("{count} {}",self.mention(Ref::Kind(*kind))),IngredientNeed::AnyOf(group)=>format!("{count} of any {}",group.name())}));
            if !goes.is_empty() {write!(out," It took {}.",goes.join(", ")).expect("string write");}
            if let Some(of)=of {write!(out," Its main ingredient was {}.",self.mention(Ref::Lot(of))).expect("string write");}
            // Where a key it asks for comes from, and the last time its maker, or whoever ordered it, took one.
            let taken=content.runtime.chronicle(ChronicleName::KeyTaken);
            for (key,_) in &recipe.keys {
                let Some(def)=content.key(*key) else {continue;};
                write!(out," {} is {}",self.mention(Ref::Kind(*key)),self.origin(def.from)).expect("string write");
                let took=world.chronicle.iter().take_while(|event|event.time<=time).filter(|event|Some(event.kind)==taken&&event.value==i32::from(key.0)&&event.actors.first().is_some_and(|taker|*taker==making.maker||Some(*taker)==making.customer)).last();
                match took {
                    Some(took)=>write!(out,"; {} had come away from {} with one on day {}.",self.who(took.actors[0]),self.mention(Ref::Location(took.location)),took.time.day()).expect("string write"),
                    None=>out.push('.'),
                }
            }
        }
        if let Some(customer)=making.customer {
            write!(out," It was made to {}'s order",self.who(customer)).expect("string write");
            match making.commission.and_then(|id|world.standing.commitments.get(id.index())).map(|order|&order.proposal) {
                Some(a2_protocol::Proposal::Commission {materials,payment,..})=>write!(out,": they handed over {} and were to pay {}.",self.goods(materials),self.goods(payment)).expect("string write"),
                _=>out.push('.'),
            }
        }
        for also in &making.also {
            let event=&world.chronicle[also.index()];
            match content.runtime.chronicle_name(event.kind) {
                Some(ChronicleName::RecipeFirst)=>write!(out," It was the first {} anyone in this world had made.",escape(&content.items[kind.index()].name)).expect("string write"),
                Some(ChronicleName::FinestYet)=>out.push_str(" Nothing of its craft in this world had yet been as good."),
                Some(ChronicleName::MadeRare)=>out.push_str(" It is work of a kind no shop sells."),
                Some(ChronicleName::Masterwork)=>out.push_str(" It is a masterwork."),
                Some(ChronicleName::ProstheticMade)=>if let Some(patient)=event.actors.get(1) {write!(out," It was fitted to {} where a part had been lost.",self.who(*patient)).expect("string write");},
                _=>{},
            }
        }
        out
    }

    /// One line of a thing's story as a sentence, with the chip of the fight it tells of.
    fn item_told(&self,piece:&ItemInstance,step:&Step)->String {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let at=self.at(step.at);
        let weapon=content.items[piece.kind.index()].kind==ItemKind::Weapon;
        match &step.what {
            What::Came(came)=>match came {
                Came::Made(making)=>self.making_told(making,step.time,step.at,piece.kind,piece.grade,None,None),
                Came::Bought {by,col:paid}=>format!("{} bought it from a shop{at} for {}.",self.who(*by),col(*paid)),
                Came::Kit {of}=>format!("{} had it from the first day.",self.who(*of)),
                Came::Won {by,from,claimant,fight}=>format!("It fell from {} in a fight{at}. {}{}",self.mention(Ref::Monster(*from)),
                    if claimant==by {format!("{} did most to win it, and took it.",self.who(*by))} else {format!("{} did most to win it, and it went to {}.",self.who(*claimant),self.who(*by))},
                    fight.map_or(String::new(),|fight|self.fight_chips(self.mention(Ref::Fight(fight))))),
                Came::Prize {by,boss}=>format!("It was the prize for the last blow against {}: {} struck it{at}.",self.mention(Ref::Boss(*boss)),self.who(*by)),
                Came::Reward {by,quest}=>match content.quests.get(quest.index()) {
                    Some(quest)=>format!("{} was given it{at} for the quest {}.",self.who(*by),escape(&proper_name(&quest.name))),
                    // An errand is told under the same kind of event, and its number names no quest.
                    None=>format!("{} was given it{at} for an errand run.",self.who(*by)),
                },
                Came::Chest {by,chest}=>format!("{} found it in {}{at}.",self.who(*by),escape(&a2_sim::life::making::chest_words(content,*chest))),
                Came::Found {by}=>{
                    if let Some(event)=step.event.map(|id|&world.chronicle[id.index()]).filter(|event|content.runtime.chronicle_name(event.kind)==Some(ChronicleName::MomentFound)) {
                        let moment=&content.moments[usize::try_from(event.value).expect("moment id is nonnegative")];
                        format!("{} kept it from {}{at}. {}",self.who(*by),escape(&moment.title),escape(&moment.describe))
                    }else {format!("{} came on it{at}.",self.who(*by))}
                },
                Came::Written {by}=>format!("{} wrote it{at}.",self.who(*by)),
                Came::Unknown {by:Some(by)}=>format!("{} came by it; how was not kept.",self.who(*by)),
                Came::Unknown {by:None}=>"Nothing was kept of how it came into the world.".to_owned(),
            },
            What::Passed {from,to,how,commitment}=>{
                let (giver,taker)=(from.map(|from|self.who(from)),self.who(*to));
                let giver=giver.unwrap_or_else(||"Someone".to_owned());
                match how {
                    How::Sold {col:paid}=>format!("{giver} sold it to {taker} for {}{at}.",col(*paid)),
                    How::Traded=>{
                        // What it was traded for is in the terms the two agreed.
                        let got=commitment.and_then(|id|world.standing.commitments.get(id.index())).and_then(|agreed|match &agreed.proposal {
                            a2_protocol::Proposal::Exchange {give,want,..}=>Some(if Some(agreed.created_by)==*from {want} else {give}),_=>None});
                        format!("{giver} traded it to {taker}{at}{}.",got.map_or(String::new(),|got|format!(" for {}",self.goods(got))))
                    },
                    How::Given=>format!("{giver} gave it to {taker}{at}."),
                    How::Lent=>format!("{giver} lent it to {taker}{at}, to be given back."),
                    How::Returned=>format!("{giver} gave it back to {taker}{at}."),
                    How::Delivered=>format!("{giver} handed it over to {taker}{at}, the work that was asked for done."),
                    How::ForWork=>format!("{giver} handed it to {taker}{at} to be worked on."),
                    How::FromTheDead {dead}=>self.say_plain("things-from-the-dead",&[("{taker}",taker),("{at}",at),("{dead}",self.who(*dead))]),
                    How::PickedUp {since}=>format!("{taker} picked it up{at}{}.",since.map_or(String::new(),|since|format!(", where it had lain since day {}",since.day()))),
                    How::Estate {of,col:paid}=>format!("{taker} bought it for {}{at} from the sale of what {} left.",col(*paid),self.who(*of)),
                    How::FromGroup {group}=>format!("{taker} took it from {} store{at}.",self.mention(Ref::Group(*group))),
                    How::FromHome=>format!("{taker} took it out of a home{at}."),
                    How::Unknown=>match from {Some(_)=>format!("It passed from {giver} to {taker}{at}; how was not kept."),None=>format!("{taker} came to have it{at}.")},
                }
            },
            What::Left {by,fell:true}=>format!("It lay where {} fell{at}, with nobody to carry it out.",self.who(*by)),
            What::Left {by,fell:false}=>format!("{} left it lying{at}.",self.who(*by)),
            What::Stored {by,group}=>format!("{} put it in {} store{at}.",self.who(*by),self.mention(Ref::Group(*group))),
            What::Stood {by,dwelling,furnishing}=>{
                let home=dwelling.map_or_else(||"a home".to_owned(),|dwelling|escape(&content.dwellings[dwelling.index()].name));
                if *furnishing {format!("{} stood it in {home}{at}.",self.who(*by))} else {format!("{} put it by in {home}{at}.",self.who(*by))}
            },
            What::Destroyed {by,how}=>match how {
                Gone::TakenApart {learned}=>format!("{} took it apart{at} to learn how it was made, and {}. It is gone.",self.who(*by),if *learned {"learned it"} else {"learned nothing"}),
                Gone::SoldToShop {col:paid}=>format!("{} sold it to a shop{at} for {}.",self.who(*by),col(*paid)),
                Gone::KnockedOff=>format!("It was knocked from {} in a fight{at}, and is gone.",self.who(*by)),
                Gone::Unknown=>format!("It went out of the world in {}'s hands; how was not kept.",self.who(*by)),
            },
            What::Tempered {by,customer,plus,won,shop}=>{
                let whose=customer.filter(|customer|customer!=by).map_or(String::new(),|customer|format!(" for {}",self.who(customer)));
                match (shop,won) {
                    (true,true)=>format!("{} had a shop's smith temper it to +{plus}{at}.",self.who(*by)),
                    (true,false)=>format!("{} paid a shop's smith to temper it to +{plus}{at}, and the attempt failed: what went in was spent.",self.who(*by)),
                    (false,true)=>format!("{} tempered it to +{plus}{at}{whose}.",self.who(*by)),
                    (false,false)=>format!("{} tried to temper it to +{plus}{at}{whose}, and the attempt failed: what went in was spent.",self.who(*by)),
                }
            },
            What::Mended {by,shop,times}=>{
                let often=if *times==1 {String::new()} else {format!(" {times} times")};
                if *shop {format!("{} had a shop mend it{often}{at}.",self.who(*by))} else {format!("{} mended it{often}{at}.",self.who(*by))}
            },
            What::Fought {fight,holder,kills}=>{
                let record=self.fight(*fight);
                let carried=if weapon {"carried it"} else if content.items[piece.kind.index()].kind==ItemKind::Armor {"wore it"} else {"had it"};
                let mut told=match (record.boss,record.result) {
                    (Some(boss),FightResult::Won)=>format!("{} {carried} against {}{at}, and the boss fell.",self.who(*holder),self.mention(Ref::Boss(boss))),
                    (_,result)=>format!("{} {carried} into a fight against {}{at}: {}.",self.who(*holder),self.fight_enemy_html(record),match result {
                        FightResult::Won=>"it was won",FightResult::Fled=>"it was run from",FightResult::Defeated=>"it was lost",FightResult::Stalemate=>"nothing was settled"}),
                };
                if weapon&&*kills>0 {write!(told," {} fell to {} in it.",kills,self.who(*holder)).expect("string write");}
                told.push_str(&self.fight_chips(self.mention(Ref::Fight(*fight))));told
            },
            What::Told=>step.event.map_or(String::new(),|event|self.told_event(&world.chronicle[event.index()])),
        }
    }

    /// The line of a thing's story that tells one event, for a passage about that thing
    /// which is not its sheet. Nothing where the story tells the event with another, or
    /// in the chronicle's own words.
    pub(super) fn thing_step(&self,item:ItemId,event:a2_base::ids::EventId)->Option<String> {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let story=self.things.item_sketch(world,content,item);
        let step=story.steps.iter().find(|step|step.event==Some(event)&&!matches!(step.what,What::Told|What::Came(_)))?;
        Some(self.item_told(&world.items[item.index()],step))
    }
    /// Where a thing is at this history's moment, as the closing line of its story.
    fn rests_told(&self,piece:&ItemInstance,story:&ItemStory)->String {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let when=capital(&self.moment.when());
        let mut told=match story.rests {
            Rests::With {holder}=>{
                let player=&world.players[holder.index()];
                let how=if player.weapon==Some(piece.id) {", in hand"} else if player.armor.contains(piece.id) {", worn"} else if player.fighting.injuries.iter().any(|injury|injury.prosthetic==Some(piece.id)) {", worn where a part was lost"} else {""};
                if player.is_alive() {format!("{when} it is {}'s{how}.",self.who(holder))} else {format!("{when} it is with {}, who is dead.",self.who(holder))}
            },
            Rests::Lying {at,fell:Some(fell)}=>format!("{when} it lies at {}, where {} fell.",self.mention(Ref::Location(at)),self.who(fell)),
            Rests::Lying {at,fell:None}=>format!("{when} it lies at {}.",self.mention(Ref::Location(at))),
            Rests::Group {group}=>format!("In {} store.",self.mention(Ref::Group(group))),
            Rests::Standing {dwelling}=>{let home=&content.dwellings[dwelling.index()];format!("{when} it stands in {} at {}.",escape(&home.name),self.mention(Ref::Location(home.location)))},
            Rests::Gone=>format!("{when} it is gone."),
        };
        if piece.kills>0 {write!(told," {} fell to it in all, in fights kept and not.",piece.kills).expect("string write");}
        told
    }

    /// A thing's story in a line: how it came, what happened to it, and where it is.
    fn item_summary(&self,piece:&ItemInstance,story:&ItemStory,links:bool)->String {
        let (world,content)=(&self.saved.world,&self.saved.content);
        // A summary is markup with links on a sheet and plain words in a tooltip.
        let plain=|text:&str|if links {escape(text)} else {text.to_owned()};
        let who=|id:PlayerId|if links {self.who(id)} else {a2_analysis::history::player_name(world,content,id).to_owned()};
        let mut parts=Vec::new();
        if let Some(first)=story.steps.first() && let What::Came(came)=&first.what {
            let day=first.time.day();
            parts.extend(match came {
                Came::Made(making)=>Some(format!("made by {} on day {day}",who(making.maker))),
                Came::Bought {by,..}=>Some(format!("bought by {} on day {day}",who(*by))),
                Came::Kit {of}=>Some(format!("{}'s from the first day",who(*of))),
                Came::Won {from,..}=>Some(format!("won from {} on day {day}",if links {self.mention(Ref::Monster(*from))} else {proper_name(&content.monsters[from.index()].name)})),
                Came::Prize {boss,..}=>Some(format!("the prize for the last blow against {}",if links {self.mention(Ref::Boss(*boss))} else {proper_name(&content.bosses[boss.index()].name)})),
                Came::Reward {by,..}=>Some(format!("given to {} for a quest on day {day}",who(*by))),
                Came::Chest {by,..}=>Some(format!("found in a chest by {} on day {day}",who(*by))),
                Came::Found {by}=>Some(format!("found by {} on day {day}",who(*by))),
                Came::Written {by}=>Some(format!("written by {} on day {day}",who(*by))),
                Came::Unknown {..}=>None,
            });
        }
        let hands=story.hands.iter().collect::<BTreeSet<_>>().len();
        if hands>1 {parts.push(format!("passed through {hands} hands"));}
        if piece.plus>0 {parts.push(format!("tempered to +{}",piece.plus));}
        let fights=story.kept_fights();
        if fights>0 {parts.push(format!("carried into {}",plural(i64::try_from(fights).expect("fights fit"),"kept fight","kept fights")));}
        for boss in &story.boss_falls {parts.push(format!("at the fall of {}",if links {self.mention(Ref::Boss(*boss))} else {proper_name(&content.bosses[boss.index()].name)}));}
        parts.push(match story.rests {
            Rests::With {holder}=>format!("{} {}'s",if world.players[holder.index()].is_alive() {"now"} else {"last"},who(holder)),
            Rests::Lying {at,fell}=>format!("lying at {}{}",if links {self.mention(Ref::Location(at))} else {proper_name(&content.locations[at.index()].name)},fell.map_or(String::new(),|fell|format!(" where {} fell",who(fell)))),
            Rests::Group {group}=>format!("In {} store.",self.mention(Ref::Group(group))),
            Rests::Standing {dwelling}=>format!("standing in {}",plain(&content.dwellings[dwelling.index()].name)),
            Rests::Gone=>"gone".to_owned(),
        });
        parts.join(", ")
    }

    /// What the sheet of a thing of note adds to what every thing's sheet says: a line of
    /// summary for the top and for the tooltip, and its story as dated lines. Nothing for
    /// a plain thing nobody did anything with.
    pub(super) fn thing_story(&self,item:ItemId)->Option<(String,Vec<(String,String)>,String)> {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let story=self.things.item(world,content,item);
        if !story.of_note {return None;}
        let piece=&world.items[item.index()];
        let mut told:Vec<(String,String)>=story.steps.iter().map(|step|(days(step.time,step.until),self.item_told(piece,step))).collect();
        told.push((format!("Day {}",world.time.day()),self.rests_told(piece,&story)));
        Some((format!("{}.",capital(&self.item_summary(piece,&story,true))),told,capital(&self.item_summary(piece,&story,false))))
    }

    /// One line of a followed count's story.
    fn lot_told(&self,story:&LotStory,step:&a2_analysis::things::LotStep)->String {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let lot=&world.lots[story.lot.index()];
        let at=self.at(step.at);
        let some=|qty:u16|if qty==lot.count&&qty>1 {"all of it".to_owned()} else if lot.count==1 {"it".to_owned()} else {format!("{qty} of it")};
        match &step.what {
            LotWhat::Came=>match &story.came {
                LotCame::Made(making)=>self.making_told(making,step.time,step.at,lot.kind,lot.grade,Some(lot.count),lot.of),
                LotCame::Caught {event,..}=>format!("{} It came out of the water at grade {}, {}.",self.told_event(&world.chronicle[event.index()]),numeral(lot.grade),self.grade(lot.kind,lot.grade)),
            },
            LotWhat::Passed {from,to,how,commitment}=>{
                let (giver,taker)=(self.who(*from),self.who(*to));
                match how {
                    How::Sold {col:paid}=>format!("{giver} sold {} to {taker} for {}{at}.",some(step.qty),col(*paid)),
                    How::Traded=>{
                        let got=commitment.and_then(|id|world.standing.commitments.get(id.index())).and_then(|agreed|match &agreed.proposal {
                            a2_protocol::Proposal::Exchange {give,want,..}=>Some(if agreed.created_by==*from {want} else {give}),_=>None});
                        format!("{giver} traded {} to {taker}{at}{}.",some(step.qty),got.map_or(String::new(),|got|format!(", in a deal that brought {}",self.goods(got))))
                    },
                    How::Delivered=>format!("{giver} handed {} over to {taker}{at}, whose order it was made to.",some(step.qty)),
                    How::Given=>format!("{giver} gave {} to {taker}{at}.",some(step.qty)),
                    _=>format!("{giver} passed {} to {taker}{at}.",some(step.qty)),
                }
            },
            LotWhat::Used {by,effects}=>{
                let mut told=format!("{} {} {}{at}.",self.who(*by),self.had(lot.kind),if lot.count==1 {"it".to_owned()} else if step.qty==1 {"one of it".to_owned()} else {format!("{} of it",step.qty)});
                for effect in effects {
                    told.push_str(match content.runtime.chronicle_name(world.chronicle[effect.index()].kind) {
                        Some(ChronicleName::TasteOfHome)=>" It tasted to them nearly like home.",
                        Some(ChronicleName::FineMeal)=>" It was a meal they would still be describing a week later.",
                        Some(ChronicleName::RemedySaved)=>" They were nearly gone, and it was what kept them alive.",
                        Some(ChronicleName::ToolTurnedFight)=>" The fight went the other way.",
                        Some(ChronicleName::RemedyRanOut)=>" It was the last they had, and they reached for more.",
                        _=>"",
                    });
                }
                told
            },
            LotWhat::SoldToShop {by}=>format!("{} sold {} to a shop{at}.",self.who(*by),some(step.qty)),
            LotWhat::Into {by,lot:into}=>format!("{} made {} with it{at}.",self.who(*by),self.mention(Ref::Lot(*into))),
        }
    }

    /// What is left of a followed count at this history's moment, and what became of the rest.
    fn lot_rests(&self,story:&LotStory)->String {
        let world=&self.saved.world;
        let lot=&world.lots[story.lot.index()];
        let when=capital(&self.moment.when());
        let mut told=if story.held.is_empty() {self.say_plain("things-lot-none-left",&[("{when}",when.clone())])} else {
            self.say_counted("things-lot-left",story.held.iter().map(|(_,qty)|*qty).sum::<u16>(),&[("{when}",when.clone()),("{held}",story.held.iter().map(|(holder,qty)|{
                self.say_plain(if world.players[holder.index()].is_alive() {"things-lot-held"} else {"things-lot-held-dead"},&[("{qty}",qty.to_string()),("{who}",self.who(*holder))])
            }).collect::<Vec<_>>().join("; "))])
        };
        let again:Vec<String>=story.had.iter().filter(|(_,qty)|*qty>1).map(|(who,qty)|format!("{} ({qty})",self.who(*who))).collect();
        if lot.count>1&&!story.had.is_empty() {
            told.push(' ');
            told.push_str(&self.say_counted("things-lot-had",story.had.len(),&[("{again}",if again.is_empty() {String::new()} else {self.say_counted("things-lot-again",again.len(),&[("{names}",again.join(", "))])})]));
        }
        if story.unaccounted>0 {
            let into=!self.things.made_of(story.lot).is_empty();
            told.push(' ');
            told.push_str(&self.say_plain("things-lot-unaccounted",&[("{amount}",if lot.count==1 {self.say_plain("things-lot-it",&[])} else {self.say_plain("things-lot-some-of-it",&[("{qty}",story.unaccounted.to_string())])}),("{into}",if into {self.say_plain("things-lot-into-work",&[])} else {String::new()})]));
        }
        told
    }
    fn lot_summary(&self,story:&LotStory,links:bool)->String {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let lot=&world.lots[story.lot.index()];
        let who=|id:PlayerId|if links {self.who(id)} else {a2_analysis::history::player_name(world,content,id).to_owned()};
        let day=story.steps.first().map_or(0,|step|step.time.day());
        let mut parts=vec![match &story.came {
            LotCame::Made(making)=>self.say_counted("things-lot-made-by",lot.count,&[("{maker}",who(making.maker)),("{day}",day.to_string())]),
            LotCame::Caught {by,..}=>self.say_plain("things-lot-landed-by",&[("{who}",who(*by)),("{day}",day.to_string())]),
        }];
        let passed:BTreeSet<PlayerId>=story.steps.iter().filter_map(|step|match step.what {LotWhat::Passed {to,..}=>Some(to),_=>None}).collect();
        if !passed.is_empty() {parts.push(self.say_counted("things-lot-passed-to",passed.len(),&[]));}
        if !story.had.is_empty() {parts.push(self.say_counted("things-lot-had-by",story.had.len(),&[]));}
        if story.sold>0 {parts.push(if lot.count==1 {self.say_plain("things-lot-sold-one",&[])} else {self.say_plain("things-lot-sold",&[("{qty}",story.sold.to_string())])});}
        let into=self.things.made_of(story.lot);
        if !into.is_empty() {parts.push(self.say_plain("things-lot-cooked",&[]));}
        let left:u16=story.held.iter().map(|(_,qty)|*qty).sum();
        parts.push(if left==0 {self.say_plain("things-lot-none",&[])} else {self.say_plain("things-lot-some-left",&[("{qty}",left.to_string())])});
        parts.join(", ")
    }

    /// The sheet of a followed count: what it is, how it stands, and its story.
    pub(super) fn lot_sheet(&self,id:LotId)->Entry {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let story=self.things.lot(world,content,id);
        let lot=&world.lots[id.index()];let kind=&content.items[lot.kind.index()];
        let mut sheet=Skeleton::new(format!("{}.",capital(&self.lot_summary(&story,true))))
            .highlight("What",self.mention(Ref::Kind(lot.kind))).highlight("Grade",format!("{} · {}",numeral(lot.grade),self.grade(lot.kind,lot.grade)))
            .highlight(if matches!(story.came,LotCame::Made(_)) {"Made"} else {"Landed"},if lot.count==1 {"one".to_owned()} else {lot.count.to_string()});
        let mut told:Vec<(String,String)>=story.steps.iter().map(|step|(format!("Day {}",step.time.day()),self.lot_told(&story,step))).collect();
        told.push((format!("Day {}",world.time.day()),self.lot_rests(&story)));
        let steps=told.len();
        sheet=sheet.section("story",escape(&capital(&self.lot_summary(&story,false))),Some(steps),self.assets.render("item-story.html",context! {lines=>told.into_iter().map(|(day,told)|context! {day,told=>html(told)}).collect::<Vec<_>>()}));
        // What having one of it does, by the rule its kind is eaten or drunk under.
        if let (ItemKind::Food,Some(fare))=(kind.kind,content.fare.as_ref()) {
            let fed=&content.conditions[fare.fed.index()];
            sheet=sheet.section("serving",escape(&self.say_plain("sheet-serving-claim",&[("{minutes}",fed.lasts_minutes.to_string())])),None,format!("<p>{}</p>",self.say_html("sheet-serving",&[("{condition}",self.mention(Term::Condition(fare.fed))),("{grade}",escape(&numeral(lot.grade).to_string())),("{minutes}",fed.lasts_minutes.to_string())])));
        }
        if !story.had.is_empty() {sheet=sheet.section("had",escape(&self.say_counted("sheet-had",story.had.len(),&[])),Some(story.had.len()),format!("<p>{}</p>",story.had.iter().map(|(who,qty)|format!("{} ×{qty}",self.who(*who))).collect::<Vec<_>>().join(" · ")));}
        let body=sheet.html(self.assets);
        let made=matches!(story.came,LotCame::Made(_));
        Entry {kind:"item",eyebrow:format!("{} {} · {}",proper_name(rarity_name(kind.rarity)),if made {"batch"} else {"catch"},content.grade_word(ScaleName::FareGrade,i32::from(lot.grade))),title:self.lot_label(id),
            tip:capital(&self.lot_summary(&story,false)),body,attrs:format!("{}{}",self.data("rarity",rarity_name(kind.rarity)),self.icon_attr(self.saved.codex.item_icon(lot.kind)))}
    }

    /// The followed counts of one kind of thing, for that kind's sheet: the weightiest first.
    pub(super) fn lots_of_kind(&self,kind:ItemKindId)->String {
        let world=&self.saved.world;
        let of:Vec<&LotStory>=self.noted().lots.iter().filter(|story|world.lots[story.lot.index()].kind==kind).collect();
        let more=of.len().saturating_sub(PER_ROW);
        let mut shown:Vec<String>=of.iter().take(PER_ROW).map(|story|self.mention(Ref::Lot(story.lot))).collect();
        if more>0 {shown.push(format!("and {more} more"));}
        shown.join(" · ")
    }

    /// The things of note someone made and the ones they carried, and the followed
    /// counts they made, landed and hold: a block of a person's sheet, heading and all.
    pub(super) fn things_section(&self,id:PlayerId)->Option<(usize,String)> {
        let world=&self.saved.world;
        let noted=self.noted();
        let row=|shown:Vec<String>,all:usize|{let mut shown=shown;if all>PER_ROW {shown.push(format!("and {} more",all-PER_ROW));}shown.join(" · ")};
        let made:Vec<&ItemStory>=noted.items.iter().filter(|story|story.making().is_some_and(|making|making.maker==id)).collect();
        let carried:Vec<&ItemStory>=noted.items.iter().filter(|story|story.hands.contains(&id)&&story.making().is_none_or(|making|making.maker!=id)).collect();
        let (batches,catches):(Vec<&LotStory>,Vec<&LotStory>)=noted.lots.iter().filter(|story|story.maker()==id).partition(|story|matches!(story.came,LotCame::Made(_)));
        let holds=&world.players[id.index()].larder.lots;
        let mut facts=Facts::default();let mut rows=0;
        let total=made.len()+batches.len()+catches.len()+carried.len()+holds.len();
        let things=|stories:&[&ItemStory]|row(stories.iter().take(PER_ROW).map(|story|self.mention(Ref::Gear(story.item))).collect(),stories.len());
        let counts=|stories:&[&LotStory]|row(stories.iter().take(PER_ROW).map(|story|self.mention_as(Ref::Lot(story.lot),&proper_name(&self.saved.content.items[world.lots[story.lot.index()].kind.index()].name))).collect(),stories.len());
        if !made.is_empty() {facts=facts.add("Made",things(&made));rows+=1;}
        if !batches.is_empty() {facts=facts.add("Cooked, brewed and mixed",counts(&batches));rows+=1;}
        if !catches.is_empty() {facts=facts.add("Landed",counts(&catches));rows+=1;}
        if !carried.is_empty() {facts=facts.add("Carried",things(&carried));rows+=1;}
        if !holds.is_empty() {facts=facts.add("Holds",row(holds.iter().take(PER_ROW).map(|held|format!("{} ×{}",self.mention(Ref::Lot(held.lot)),held.qty)).collect(),holds.len()));rows+=1;}
        (rows>0).then(||(total,facts.html(self.assets,"wide")))
    }
}

/// What the guide's chapter list calls the strip.
pub(super) const TITLE:&str="Notable things";
/// The things and followed counts of a stretch whose story weighs at least `WORTH_LISTING`,
/// the weightiest first.
fn with_a_history<'c>(ctx:&'c Ctx,tells:&impl Fn(SimTime)->bool)->Vec<(i64,Ref,SimTime,String)> {
    let world=&ctx.saved.world;
    let noted=ctx.noted();
    let mut found:Vec<(i64,Ref,SimTime,String)>=noted.items.iter().filter(|story|story.history>0&&story.weight>=WORTH_LISTING&&story.steps.iter().any(|step|tells(step.until)))
        .map(|story|(story.weight,Ref::Gear(story.item),story.steps[0].time,ctx.item_summary(&world.items[story.item.index()],story,true))).collect();
    found.extend(noted.lots.iter().filter(|story|story.history>0&&story.weight>=WORTH_LISTING&&story.steps.iter().any(|step|tells(step.time))).map(|story|(story.weight,Ref::Lot(story.lot),story.steps[0].time,ctx.lot_summary(story,true))));
    found.sort_by_key(|(weight,target,..)|(std::cmp::Reverse(*weight),target.key()));
    found
}
pub(super) fn any(ctx:&Ctx,tells:impl Fn(SimTime)->bool)->bool {!with_a_history(ctx,&tells).is_empty()}
/// The page's strip of the things with the most history, beside the notable works: each a line of
/// summary under the thing's own name, which opens its story.
pub(super) fn section(ctx:&Ctx,tells:impl Fn(SimTime)->bool,anchor:&str)->String {
    let found=with_a_history(ctx,&tells);
    if found.is_empty() {return String::new();}
    let mut rows:Vec<_>=found.iter().take(IN_STRIP).map(|(_,target,since,summary)|minijinja::context! {when=>format!("Day {}",since.day()),told=>html(format!("{}: {summary}.",ctx.mention(*target))),lean=>"",opens=>""}).collect();
    if found.len()>IN_STRIP {rows.push(minijinja::context! {when=>"",told=>format!("And {} more, each on the sheet of whoever made or carried it.",found.len()-IN_STRIP),lean=>"",opens=>""});}
    ctx.assets.render("records.html",minijinja::context! {
        anchor,class=>"works things",title=>TITLE,key=>"",
        note=>html("The few made, won and found things of this stretch with the most happening to them: changes of hands, temperings, kept fights, a boss's fall, someone's supper. Each opens its own story, in order."),
        lists=>[minijinja::context! {title=>"",rows}],
    })
}
