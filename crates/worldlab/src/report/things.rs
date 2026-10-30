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
use super::works::{capital,col};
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
    fn at(&self,at:Option<LocationId>)->String {at.map_or(String::new(),|at|self.say_plain("things-at",&[("{place}",self.mention(Ref::Location(at)))]))}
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
    fn had(&self,kind:ItemKindId)->String {self.say_plain(match self.saved.content.items[kind.index()].kind {ItemKind::Drink=>"things-had-drank",ItemKind::Food|ItemKind::Ingredient=>"things-had-ate",_=>"things-had-used"},&[])}

    /// A making in sentences: who, where and at what, how good and why, what went in and
    /// where it came from, whose order it was, and what else the chronicle said of it.
    /// `count` is how many were made of a counted thing, and `of` the followed count its
    /// main ingredient was taken from.
    #[allow(clippy::too_many_arguments)]
    fn making_told(&self,making:&Making,time:SimTime,at:Option<LocationId>,kind:ItemKindId,grade:u8,count:Option<u16>,of:Option<LotId>)->String {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let maker=self.who(making.maker);
        let recipe=making.recipe.map(|id|&content.recipes[id.index()]);
        let what=count.map_or_else(||self.say_plain("things-it",&[]),|count|self.say_plain("things-some-of-it",&[("{qty}",count.to_string())]));
        let stood=recipe.is_some_and(|recipe|recipe.batch_days>0);
        let mut out=if stood {self.say_plain("things-made-batch",&[("{maker}",maker),("{what}",what),("{at}",self.at(at))])}
            else {self.say_plain("things-made",&[("{maker}",maker),("{what}",what),("{at}",self.at(at)),("{station}",recipe.map_or(String::new(),|recipe|self.say_plain("things-made-station",&[("{station}",recipe.station.name().to_owned())])))])};
        out.push_str(&self.say_plain("things-made-grade",&[("{word}",self.grade(kind,grade)),("{grade}",numeral(grade).to_string())]));
        let rules=&content.crafting;
        if let (Some(recipe),Some(reach))=(recipe,making.reach) {
            let base=content.reach_grade(reach,recipe.difficulty,0);
            out.push_str(&self.say_plain("things-reach",&[("{craft}",self.mention(Term::Skill(recipe.craft))),("{word}",escape(self.scale(ScaleName::SkillProficiency).read(i32::from(reach)).word())),("{reach}",reach.to_string()),("{difficulty}",recipe.difficulty.to_string()),("{step}",rules.grade_step.to_string()),("{grade}",numeral(base).to_string())]));
            let cap=making.main.map(|main|main.saturating_add(rules.input_bonus).min(5));
            let capped=cap.is_some_and(|cap|grade==cap&&base>cap);
            match making.main {
                Some(main) if capped=>out.push_str(&self.say_counted("things-capped",rules.input_bonus,&[("{main}",numeral(main).to_string()),("{grade}",numeral(grade).to_string())])),
                main=>{
                    if grade!=base {out.push_str(&self.say_plain("things-moved",&[("{grade}",numeral(grade).to_string())]));}
                    if let Some(main)=main {out.push_str(&self.say_plain("things-main-grade",&[("{grade}",numeral(main).to_string())]));}
                },
            }
        } else if recipe.is_some_and(|recipe|stood&&recipe.ages) {
            out.push_str(&self.say_counted("things-ages",rules.age_days,&[("{cap}",numeral(rules.age_cap).to_string())]));
        }
        if let Some(recipe)=recipe {
            let mut goes:Vec<String>=recipe.fuel.iter().map(|(stock,amount)|format!("{amount} {}",stock.name())).chain(recipe.parts.iter().map(|(part,count)|format!("{count} {}",part.name().replace('-'," ")))).collect();
            goes.extend(recipe.keys.iter().map(|(kind,count)|format!("{count} {}",self.mention(Ref::Kind(*kind)))));
            goes.extend(recipe.ingredients.iter().map(|(need,count)|match need {IngredientNeed::Item(kind)=>format!("{count} {}",self.mention(Ref::Kind(*kind))),IngredientNeed::AnyOf(group)=>self.say_plain("things-of-any",&[("{count}",count.to_string()),("{group}",group.name().to_owned())])}));
            if !goes.is_empty() {out.push_str(&self.say_plain("things-took",&[("{list}",goes.join(", "))]));}
            if let Some(of)=of {out.push_str(&self.say_plain("things-main-lot",&[("{lot}",self.mention(Ref::Lot(of)))]));}
            // Where a key it asks for comes from, and the last time its maker, or whoever ordered it, took one.
            let taken=content.runtime.chronicle(ChronicleName::KeyTaken);
            for (key,_) in &recipe.keys {
                let Some(def)=content.key(*key) else {continue;};
                out.push_str(&self.say_plain("things-key-origin",&[("{key}",self.mention(Ref::Kind(*key))),("{origin}",self.origin(def.from))]));
                let took=world.chronicle[..world.chronicle.partition_point(|event|event.time<=time)].iter().rev().find(|event|Some(event.kind)==taken&&event.value==i32::from(key.0)&&event.actors.first().is_some_and(|taker|*taker==making.maker||Some(*taker)==making.customer));
                match took {
                    Some(took)=>out.push_str(&self.say_plain("things-key-taken",&[("{who}",self.who(took.actors[0])),("{place}",self.mention(Ref::Location(took.location))),("{day}",took.time.day().to_string())])),
                    None=>out.push('.'),
                }
            }
        }
        if let Some(customer)=making.customer {
            match making.commission.and_then(|id|world.standing.commitments.get(id.index())).map(|order|order.proposal) {
                Some(a2_protocol::Proposal::Commission {materials,payment,..})=>out.push_str(&self.say_plain("things-order-terms",&[("{customer}",self.who(customer)),("{materials}",self.goods(&materials)),("{payment}",self.goods(&payment))])),
                _=>out.push_str(&self.say_plain("things-order",&[("{customer}",self.who(customer))])),
            }
        }
        for also in &making.also {
            let event=&world.chronicle[also.index()];
            match content.runtime.chronicle_name(event.kind) {
                Some(ChronicleName::RecipeFirst)=>out.push_str(&self.say_plain("things-also-first",&[("{name}",self.mention(Ref::Kind(kind)))])),
                Some(ChronicleName::FinestYet)=>out.push_str(&self.say_plain("things-also-finest",&[])),
                Some(ChronicleName::MadeRare)=>out.push_str(&self.say_plain("things-also-rare",&[])),
                Some(ChronicleName::Masterwork)=>out.push_str(&self.say_plain("things-also-masterwork",&[])),
                Some(ChronicleName::ProstheticMade)=>if let Some(patient)=event.actors.get(1) {out.push_str(&self.say_plain("things-also-fitted",&[("{patient}",self.who(*patient))]));},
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
                Came::Bought {by,col:paid}=>self.say_plain("things-bought",&[("{who}",self.who(*by)),("{at}",at.clone()),("{col}",col(*paid))]),
                Came::Kit {of}=>self.say_plain("things-kit",&[("{who}",self.who(*of))]),
                Came::Won {by,from,claimant,fight}=>self.say_plain("things-won",&[("{monster}",self.mention(Ref::Monster(*from))),("{at}",at.clone()),
                    ("{credit}",if claimant==by {self.say_plain("things-won-took",&[("{who}",self.who(*by))])} else {self.say_plain("things-won-went",&[("{claimant}",self.who(*claimant)),("{who}",self.who(*by))])}),
                    ("{chips}",fight.map_or(String::new(),|fight|self.fight_chips(self.mention(Ref::Fight(fight)))))]),
                Came::Prize {by,boss}=>self.say_plain("things-prize",&[("{boss}",self.mention(Ref::Boss(*boss))),("{who}",self.who(*by)),("{at}",at.clone())]),
                Came::Reward {by,quest}=>match content.quests.get(quest.index()) {
                    Some(quest)=>self.say_plain("things-reward-quest",&[("{who}",self.who(*by)),("{at}",at.clone()),("{quest}",escape(&proper_name(&quest.name)))]),
                    // An errand is told under the same kind of event, and its number names no quest.
                    None=>self.say_plain("things-reward-errand",&[("{who}",self.who(*by)),("{at}",at.clone())]),
                },
                Came::Chest {by,chest}=>self.say_plain("things-chest",&[("{who}",self.who(*by)),("{chest}",escape(&a2_sim::life::making::chest_words(content,*chest))),("{at}",at.clone())]),
                Came::Found {by}=>{
                    if let Some(event)=step.event.map(|id|&world.chronicle[id.index()]).filter(|event|content.runtime.chronicle_name(event.kind)==Some(ChronicleName::MomentFound)) {
                        let moment=&content.moments[usize::try_from(event.value).expect("moment id is nonnegative")];
                        self.say_plain("things-moment",&[("{who}",self.who(*by)),("{title}",self.mention_as(Ref::Wonder(moment.id),&moment.title)),("{at}",at.clone()),("{describe}",escape(&moment.describe))])
                    }else {self.say_plain("things-came-on",&[("{who}",self.who(*by)),("{at}",at.clone())])}
                },
                Came::Written {by}=>self.say_plain("things-written",&[("{who}",self.who(*by)),("{at}",at.clone())]),
                Came::Unknown {by:Some(by)}=>self.say_plain("things-unknown-by",&[("{who}",self.who(*by))]),
                Came::Unknown {by:None}=>self.say_plain("things-unknown",&[]),
            },
            What::Passed {from,to,how,commitment}=>{
                let (giver,taker)=(from.map(|from|self.who(from)),self.who(*to));
                let giver=giver.unwrap_or_else(||self.say_plain("things-someone",&[]));
                let passed=|name:&str|self.say_plain(name,&[("{giver}",giver.clone()),("{taker}",taker.clone()),("{at}",at.clone())]);
                match how {
                    How::Sold {col:paid}=>self.say_plain("things-sold",&[("{giver}",giver.clone()),("{taker}",taker.clone()),("{col}",col(*paid)),("{at}",at.clone())]),
                    How::Traded=>{
                        // What it was traded for is in the terms the two agreed.
                        let got=commitment.and_then(|id|world.standing.commitments.get(id.index())).and_then(|agreed|match agreed.proposal {
                            a2_protocol::Proposal::Exchange {give,want,..}=>Some(if Some(agreed.created_by)==*from {want} else {give}),_=>None});
                        self.say_plain("things-traded",&[("{giver}",giver.clone()),("{taker}",taker.clone()),("{at}",at.clone()),("{for}",got.map_or(String::new(),|got|self.say_plain("things-traded-for",&[("{goods}",self.goods(&got))])))])
                    },
                    How::Given=>passed("things-given"),
                    How::Lent=>passed("things-lent"),
                    How::Returned=>passed("things-returned"),
                    How::Delivered=>passed("things-delivered"),
                    How::ForWork=>passed("things-for-work"),
                    How::FromTheDead {dead}=>self.say_plain("things-from-the-dead",&[("{taker}",taker),("{at}",at),("{dead}",self.who(*dead))]),
                    How::PickedUp {since}=>self.say_plain("things-picked-up",&[("{taker}",taker.clone()),("{at}",at.clone()),("{lain}",since.map_or(String::new(),|since|self.say_plain("things-lain",&[("{day}",since.day().to_string())])))]),
                    How::Estate {of,col:paid}=>self.say_plain("things-estate",&[("{taker}",taker.clone()),("{col}",col(*paid)),("{at}",at.clone()),("{of}",self.who(*of))]),
                    How::FromGroup {group}=>self.say_plain("things-from-group",&[("{taker}",taker.clone()),("{group}",self.mention(Ref::Group(*group))),("{at}",at.clone())]),
                    How::FromHome=>passed("things-from-home"),
                    How::Unknown=>match from {Some(_)=>passed("things-passed-unknown"),None=>passed("things-came-to-have")},
                }
            },
            What::Left {by,fell:true}=>self.say_plain("things-left-fell",&[("{who}",self.who(*by)),("{at}",at.clone())]),
            What::Left {by,fell:false}=>self.say_plain("things-left",&[("{who}",self.who(*by)),("{at}",at.clone())]),
            What::Stored {by,group}=>self.say_plain("things-stored",&[("{who}",self.who(*by)),("{group}",self.mention(Ref::Group(*group))),("{at}",at.clone())]),
            What::Stood {by,dwelling,furnishing}=>{
                let home=dwelling.map_or_else(||self.say_plain("things-a-home",&[]),|dwelling|escape(&content.dwellings[dwelling.index()].name));
                self.say_plain(if *furnishing {"things-stood"} else {"things-put-by"},&[("{who}",self.who(*by)),("{home}",home),("{at}",at.clone())])
            },
            What::Destroyed {by,how}=>match how {
                Gone::TakenApart {learned}=>self.say_plain("things-taken-apart",&[("{who}",self.who(*by)),("{at}",at.clone()),("{learned}",self.say_plain(if *learned {"things-learned"} else {"things-learned-nothing"},&[]))]),
                Gone::SoldToShop {col:paid}=>self.say_plain("things-sold-shop",&[("{who}",self.who(*by)),("{at}",at.clone()),("{col}",col(*paid))]),
                Gone::KnockedOff=>self.say_plain("things-knocked-off",&[("{who}",self.who(*by)),("{at}",at.clone())]),
                Gone::Unknown=>self.say_plain("things-gone-unknown",&[("{who}",self.who(*by))]),
            },
            What::Tempered {by,customer,plus,won,shop}=>{
                let whose=customer.filter(|customer|customer!=by).map_or(String::new(),|customer|self.say_plain("things-temper-for",&[("{customer}",self.who(customer))]));
                self.say_plain(match (shop,won) {(true,true)=>"things-temper-shop-won",(true,false)=>"things-temper-shop-failed",(false,true)=>"things-temper-won",(false,false)=>"things-temper-failed"},&[("{who}",self.who(*by)),("{plus}",plus.to_string()),("{at}",at.clone()),("{whose}",whose)])
            },
            What::Mended {by,shop,times}=>{
                let often=if *times==1 {String::new()} else {self.say_plain("things-mend-times",&[("{times}",times.to_string())])};
                self.say_plain(if *shop {"things-mend-shop"} else {"things-mend"},&[("{who}",self.who(*by)),("{often}",often),("{at}",at.clone())])
            },
            What::Fought {fight,holder,kills}=>{
                let record=self.fight(*fight);
                let carried=self.say_plain(if weapon {"things-carried"} else if content.items[piece.kind.index()].kind==ItemKind::Armor {"things-wore"} else {"things-had"},&[]);
                // The fight it was carried into opens from how it came out, in the line's own words, so a line stays a line.
                let (mut told,boss_won)=match (record.boss,record.result) {
                    (Some(boss),FightResult::Won)=>(self.say_plain("things-fought-boss",&[("{who}",self.who(*holder)),("{carried}",carried),("{boss}",self.mention(Ref::Boss(boss))),("{at}",at.clone())]),true),
                    (_,result)=>{
                        let how=self.say_plain(match result {
                            FightResult::Won=>"things-result-won",FightResult::Fled=>"things-result-fled",FightResult::Defeated=>"things-result-lost",FightResult::Stalemate=>"things-result-stalemate"},&[]);
                        (self.say_plain("things-fought",&[("{who}",self.who(*holder)),("{carried}",carried),("{enemy}",self.fight_enemy_html(record)),("{at}",at.clone()),("{result}",self.mention_as(Ref::Fight(*fight),&how))]),false)
                    },
                };
                if weapon&&*kills>0 {told.push_str(&self.say_plain("things-kills-in-it",&[("{kills}",kills.to_string()),("{who}",self.who(*holder))]));}
                if boss_won {told.push_str(&self.fight_chips(self.mention(Ref::Fight(*fight))));}
                told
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
        let when=capital(&self.moment.when(&self.saved.world.telling));
        let mut told=match story.rests {
            Rests::With {holder}=>{
                let player=&world.players[holder.index()];
                let how=if player.weapon==Some(piece.id) {self.say_plain("things-in-hand",&[])} else if player.armor.contains(piece.id) {self.say_plain("things-worn",&[])} else if player.fighting.injuries.iter().any(|injury|injury.prosthetic==Some(piece.id)) {self.say_plain("things-worn-lost",&[])} else {String::new()};
                if player.is_alive() {self.say_plain("things-rests-with",&[("{when}",when.clone()),("{who}",self.who(holder)),("{how}",how)])} else {self.say_plain("things-rests-dead",&[("{when}",when.clone()),("{who}",self.who(holder))])}
            },
            Rests::Lying {at,fell:Some(fell)}=>self.say_plain("things-rests-lying-fell",&[("{when}",when.clone()),("{place}",self.mention(Ref::Location(at))),("{who}",self.who(fell))]),
            Rests::Lying {at,fell:None}=>self.say_plain("things-rests-lying",&[("{when}",when.clone()),("{place}",self.mention(Ref::Location(at)))]),
            Rests::Group {group}=>self.say_plain("things-rests-group",&[("{group}",self.mention(Ref::Group(group)))]),
            Rests::Standing {dwelling}=>{let home=&content.dwellings[dwelling.index()];self.say_plain("things-rests-standing",&[("{when}",when.clone()),("{home}",escape(&home.name)),("{place}",self.mention(Ref::Location(home.location)))])},
            Rests::Gone=>self.say_plain("things-rests-gone",&[("{when}",when.clone())]),
        };
        if piece.kills>0 {told.push(' ');told.push_str(&self.say_plain("things-kills-all",&[("{kills}",piece.kills.to_string())]));}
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
                Came::Made(making)=>Some(self.say_plain("things-sum-made",&[("{who}",who(making.maker)),("{day}",day.to_string())])),
                Came::Bought {by,..}=>Some(self.say_plain("things-sum-bought",&[("{who}",who(*by)),("{day}",day.to_string())])),
                Came::Kit {of}=>Some(self.say_plain("things-sum-kit",&[("{who}",who(*of))])),
                Came::Won {from,..}=>Some(self.say_plain("things-sum-won",&[("{from}",if links {self.mention(Ref::Monster(*from))} else {proper_name(&content.monsters[from.index()].name)}),("{day}",day.to_string())])),
                Came::Prize {boss,..}=>Some(self.say_plain("things-sum-prize",&[("{boss}",if links {self.mention(Ref::Boss(*boss))} else {proper_name(&content.bosses[boss.index()].name)})])),
                Came::Reward {by,..}=>Some(self.say_plain("things-sum-reward",&[("{who}",who(*by)),("{day}",day.to_string())])),
                Came::Chest {by,..}=>Some(self.say_plain("things-sum-chest",&[("{who}",who(*by)),("{day}",day.to_string())])),
                Came::Found {by}=>Some(self.say_plain("things-sum-found",&[("{who}",who(*by)),("{day}",day.to_string())])),
                Came::Written {by}=>Some(self.say_plain("things-sum-written",&[("{who}",who(*by)),("{day}",day.to_string())])),
                Came::Unknown {..}=>None,
            });
        }
        let hands=story.hands.iter().collect::<BTreeSet<_>>().len();
        if hands>1 {parts.push(self.say_plain("things-sum-hands",&[("{hands}",hands.to_string())]));}
        if piece.plus>0 {parts.push(self.say_plain("things-sum-tempered",&[("{plus}",piece.plus.to_string())]));}
        let fights=story.kept_fights();
        if fights>0 {parts.push(self.say_counted("things-sum-fights",fights,&[]));}
        for boss in &story.boss_falls {parts.push(self.say_plain("things-sum-fall",&[("{boss}",if links {self.mention(Ref::Boss(*boss))} else {proper_name(&content.bosses[boss.index()].name)})]));}
        parts.push(match story.rests {
            Rests::With {holder}=>self.say_plain(if world.players[holder.index()].is_alive() {"things-sum-now"} else {"things-sum-last"},&[("{who}",who(holder))]),
            Rests::Lying {at,fell}=>self.say_plain("things-sum-lying",&[("{place}",if links {self.mention(Ref::Location(at))} else {proper_name(&content.locations[at.index()].name)}),("{fell}",fell.map_or(String::new(),|fell|self.say_plain("things-sum-where-fell",&[("{who}",who(fell))])))]),
            Rests::Group {group}=>self.say_plain("things-rests-group",&[("{group}",self.mention(Ref::Group(group)))]),
            Rests::Standing {dwelling}=>self.say_plain("things-sum-standing",&[("{home}",plain(&content.dwellings[dwelling.index()].name))]),
            Rests::Gone=>self.say_plain("things-sum-gone",&[]),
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
        // Where it was left is told again by where it rests; a story longer than a list says it once, as the last line does.
        let lying=matches!(story.rests,Rests::Lying {fell:Some(_),..});
        let repeats=|at:usize|lying&&at+1==story.steps.len()&&matches!(story.steps[at].what,What::Left {fell:true,..})&&story.steps.len()+1>super::skeleton::MAX_ROWS;
        let mut told:Vec<(String,String)>=story.steps.iter().enumerate().filter(|(at,_)|!repeats(*at)).map(|(_,step)|(days(step.time,step.until),self.item_told(piece,step))).collect();
        told.push((format!("Day {}",world.time.day()),self.rests_told(piece,&story)));
        Some((format!("{}.",capital(&self.item_summary(piece,&story,true))),told,capital(&self.item_summary(piece,&story,false))))
    }

    /// A short life told on the run's days: one lane to each event, its mark at the day it fell on and its
    /// words beside the mark. Only a life whose every event the lane can say in a line is drawn so (a prize,
    /// a fight carried into, where it is now); any other, and a long one, is the list of dated sentences.
    pub(super) fn thing_strip(&self,item:ItemId)->Option<String> {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let story=self.things.item(world,content,item);
        if !story.of_note||!(3..=4).contains(&(story.steps.len()+1)) {return None;}
        let Rests::With {holder}=story.rests else {return None;};
        if !world.players[holder.index()].is_alive() {return None;}
        let piece=&world.items[item.index()];
        let last=i64::from(world.time.day());
        let left=|day:i64|day*2>last;
        let mut lanes=Vec::new();
        for step in &story.steps {
            let day=i64::from(step.time.day());
            match &step.what {
                What::Came(Came::Prize {by,boss})=>lanes.push(context! {
                    dot=>"prize",day,left=>left(day),
                    text=>html(capital(&self.say_plain("things-sum-prize",&[("{boss}",self.mention(Ref::Boss(*boss)))]))),
                    detail=>html(format!("{} struck it{}",self.who(*by),self.at(step.at))),
                }),
                What::Fought {fight,holder,..}=>{
                    let record=self.fight(*fight);
                    let weapon=content.items[piece.kind.index()].kind==ItemKind::Weapon;
                    let carried=self.say_plain(if weapon {"things-carried"} else if content.items[piece.kind.index()].kind==ItemKind::Armor {"things-wore"} else {"things-had"},&[]);
                    let (said,dot)=match record.result {FightResult::Won=>("won","won"),FightResult::Defeated=>("lost","tell"),FightResult::Fled=>("run from","tell"),FightResult::Stalemate=>("unsettled","tell")};
                    lanes.push(context! {
                        dot,day,left=>left(day),
                        text=>html(format!("{} {} against {}<span class=\"detail\">{said}</span>",self.who(*holder),escape(&carried),self.fight_enemy_html(record))),
                    });
                },
                _=>return None,
            }
        }
        let day=last;
        let how=if world.players[holder.index()].weapon==Some(item) {self.say_plain("things-in-hand",&[])} else if world.players[holder.index()].armor.contains(item) {self.say_plain("things-worn",&[])} else {String::new()};
        lanes.push(context! {dot=>"now",day,left=>left(day),text=>html(format!("{}'s{}",self.who(holder),escape(&how)))});
        let every=match last {..=40=>5,41..=100=>10,_=>20};
        let mut days:Vec<i64>=(0..=last).step_by(every).collect();
        if last-days.last().copied().unwrap_or(0)>=every as i64/2 {days.push(last);}
        Some(self.assets.render("gear.html",context! {view=>"strip",max=>last,lanes,days}))
    }

    /// One line of a followed count's story.
    fn lot_told(&self,story:&LotStory,step:&a2_analysis::things::LotStep)->String {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let lot=&world.lots[story.lot.index()];
        let at=self.at(step.at);
        let some=|qty:u16|if qty==lot.count&&qty>1 {self.say_plain("things-all-of-it",&[])} else if lot.count==1 {self.say_plain("things-it",&[])} else {self.say_plain("things-some-of-it",&[("{qty}",qty.to_string())])};
        match &step.what {
            LotWhat::Came=>match &story.came {
                LotCame::Made(making)=>self.making_told(making,step.time,step.at,lot.kind,lot.grade,Some(lot.count),lot.of),
                LotCame::Caught {event,..}=>self.say_plain("things-lot-caught",&[("{event}",self.told_event(&world.chronicle[event.index()])),("{grade}",numeral(lot.grade).to_string()),("{word}",self.grade(lot.kind,lot.grade))]),
            },
            LotWhat::Passed {from,to,how,commitment}=>{
                let (giver,taker)=(self.who(*from),self.who(*to));
                match how {
                    How::Sold {col:paid}=>self.say_plain("things-lot-sold-to",&[("{giver}",giver.clone()),("{some}",some(step.qty)),("{taker}",taker.clone()),("{col}",col(*paid)),("{at}",at.clone())]),
                    How::Traded=>{
                        let got=commitment.and_then(|id|world.standing.commitments.get(id.index())).and_then(|agreed|match agreed.proposal {
                            a2_protocol::Proposal::Exchange {give,want,..}=>Some(if agreed.created_by==*from {want} else {give}),_=>None});
                        self.say_plain("things-lot-traded",&[("{giver}",giver.clone()),("{some}",some(step.qty)),("{taker}",taker.clone()),("{at}",at.clone()),("{deal}",got.map_or(String::new(),|got|self.say_plain("things-lot-deal",&[("{goods}",self.goods(&got))])))])
                    },
                    How::Delivered=>self.say_plain("things-lot-delivered",&[("{giver}",giver.clone()),("{some}",some(step.qty)),("{taker}",taker.clone()),("{at}",at.clone())]),
                    How::Given=>self.say_plain("things-lot-given",&[("{giver}",giver.clone()),("{some}",some(step.qty)),("{taker}",taker.clone()),("{at}",at.clone())]),
                    _=>self.say_plain("things-lot-passed",&[("{giver}",giver.clone()),("{some}",some(step.qty)),("{taker}",taker.clone()),("{at}",at.clone())]),
                }
            },
            LotWhat::Used {by,effects}=>{
                let amount=if lot.count==1 {self.say_plain("things-it",&[])} else if step.qty==1 {self.say_plain("things-one-of-it",&[])} else {self.say_plain("things-some-of-it",&[("{qty}",step.qty.to_string())])};
                let mut told=self.say_plain("things-lot-used",&[("{who}",self.who(*by)),("{had}",self.had(lot.kind)),("{amount}",amount),("{at}",at.clone())]);
                for effect in effects {
                    told.push_str(&match content.runtime.chronicle_name(world.chronicle[effect.index()].kind) {
                        Some(ChronicleName::TasteOfHome)=>self.say_plain("things-effect-taste",&[]),
                        Some(ChronicleName::FineMeal)=>self.say_plain("things-effect-fine-meal",&[]),
                        Some(ChronicleName::RemedySaved)=>self.say_plain("things-effect-saved",&[]),
                        Some(ChronicleName::ToolTurnedFight)=>self.say_plain("things-effect-turned",&[]),
                        Some(ChronicleName::RemedyRanOut)=>self.say_plain("things-effect-ran-out",&[]),
                        _=>String::new(),
                    });
                }
                told
            },
            LotWhat::SoldToShop {by}=>self.say_plain("things-lot-sold-shop",&[("{who}",self.who(*by)),("{some}",some(step.qty)),("{at}",at.clone())]),
            LotWhat::Into {by,lot:into}=>self.say_plain("things-lot-into",&[("{who}",self.who(*by)),("{lot}",self.mention(Ref::Lot(*into))),("{at}",at.clone())]),
        }
    }

    /// What is left of a followed count at this history's moment, and what became of the rest.
    fn lot_rests(&self,story:&LotStory)->String {
        let world=&self.saved.world;
        let lot=&world.lots[story.lot.index()];
        let when=capital(&self.moment.when(&self.saved.world.telling));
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
        // The opening line says how it stands; what the list is of is what its heading says.
        sheet=sheet.section("story","Where it has been",Some(steps),self.assets.render("item-story.html",context! {lines=>told.into_iter().map(|(day,told)|context! {day,told=>html(told)}).collect::<Vec<_>>()}));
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
        if more>0 {shown.push(self.say_counted("sheet-more",more,&[]));}
        shown.join(" · ")
    }

    /// The things of note someone made and the ones they carried, and the followed
    /// counts they made, landed and hold: a block of a person's sheet, heading and all.
    pub(super) fn things_section(&self,id:PlayerId)->Option<(usize,String)> {
        let world=&self.saved.world;
        let noted=self.noted();
        let row=|shown:Vec<String>,all:usize|{let mut shown=shown;if all>PER_ROW {shown.push(self.say_counted("sheet-more",all-PER_ROW,&[]));}shown.join(" · ")};
        let made:Vec<&ItemStory>=noted.items.iter().filter(|story|story.making().is_some_and(|making|making.maker==id)).collect();
        let carried:Vec<&ItemStory>=noted.items.iter().filter(|story|story.hands.contains(&id)&&story.making().is_none_or(|making|making.maker!=id)).collect();
        let (batches,catches):(Vec<&LotStory>,Vec<&LotStory>)=noted.lots.iter().filter(|story|story.maker()==id).partition(|story|matches!(story.came,LotCame::Made(_)));
        let holds=&world.players[id.index()].larder.lots;
        let mut facts=Facts::default();let mut rows=0;
        let total=made.len()+batches.len()+catches.len()+carried.len()+holds.len();
        // Two copies of one piece read as one name under two links: they are told once, with how many.
        let things=|stories:&[&ItemStory]|row(copies_once(stories.iter().take(PER_ROW).map(|story|(self.label(Ref::Gear(story.item)),self.mention(Ref::Gear(story.item)))).collect()),stories.len());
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
/// The rows of the records' strip of the things with the most history: each a line of summary under the thing's own name, which
/// opens its story, with the day it began; and a last line counting the rest.
pub(super) fn listed(ctx:&Ctx,tells:impl Fn(SimTime)->bool)->Vec<minijinja::Value> {
    let found=with_a_history(ctx,&tells);
    let mut rows:Vec<_>=found.iter().take(IN_STRIP).map(|(_,target,since,summary)|minijinja::context! {when=>ctx.say_plain("expedition-day",&[("{day}",since.day().to_string())]),told=>html(ctx.say_plain("things-strip-row",&[("{thing}",ctx.mention(*target)),("{summary}",summary.clone())]))}).collect();
    if found.len()>IN_STRIP {rows.push(minijinja::context! {when=>"",told=>ctx.say_counted("things-strip-more",found.len()-IN_STRIP,&[])});}
    rows
}

/// The pieces the sheets of creatures, bosses, gear and things are built from.
impl Ctx<'_> {
    /// The link at the head of a world sheet that opens the rules the fight runs on for it. A rule's sheet
    /// is its own, not folded into the sheet of the thing, so the thing's sheet stays a few lines.
    pub(super) fn rules_link(&self,rules:impl Into<Ref>,said:&str)->String {
        let key=self.key(rules.into());
        format!("<a class=\"more\" data-ref=\"{key}\" data-kind=\"rules\">{}</a>",escape(said))
    }
    /// A list's rows, at most [`super::skeleton::MAX_ROWS`], and a plain note of how many it leaves out where the
    /// reader has no sheet to be sent to for the rest.
    pub(super) fn listed(&self,mut rows:Vec<super::skeleton::Row>,rest:impl FnOnce(usize)->String)->String {
        let left=rows.len().saturating_sub(super::skeleton::MAX_ROWS);
        rows.truncate(super::skeleton::MAX_ROWS);
        let list=super::skeleton::rows(self.assets,rows,|_|unreachable!("a list cut to its length has no link"));
        if left==0 {list} else {format!("{list}<span class=\"left-out\">{}</span>",escape(&rest(left)))}
    }
    /// A row: a name at the left, a figure in the ink of the sheet at the right.
    pub(super) fn named_row(name:String,value:String)->super::skeleton::Row {super::skeleton::Row::Plain {name,detail:String::new(),value}}
    /// A muted aside at the right of a row, where the row's value is a day or a count and not a figure.
    pub(super) fn muted(said:&str)->String {format!("<span class=\"detail\">{}</span>",escape(&said.replace(' ',"\u{a0}")))}
    /// The sentences of a description a sheet keeps as its lede: how it opens, and the last two that remain once what the
    /// sheet's own lists say (`named`: places, drops, prey) is taken out. A sentence that names one of them is said once, in the list.
    pub(super) fn lede_of(text:&str,named:&[String])->String {
        // A name is told by itself or by its last words ("venom sac" for "Hornet Venom Sac"), where those are more than one word.
        let mut said:Vec<String>=Vec::new();
        for name in named.iter().filter(|name|!name.is_empty()) {
            let lower=name.to_lowercase();
            if let Some((_,rest))=lower.split_once(' ').filter(|(_,rest)|rest.contains(' ')) {said.push(rest.to_owned());}
            said.push(lower);
        }
        let mut sentences:Vec<&str>=Vec::new();
        let mut from=0;
        for (at,_) in text.match_indices(". ") {sentences.push(text[from..=at].trim());from=at+2;}
        if from<text.len() {sentences.push(text[from..].trim());}
        let own=|sentence:&&str|{let lower=sentence.to_lowercase();!said.iter().any(|name|lower.contains(name.as_str()))};
        let first=sentences.first().copied();
        let mut kept:Vec<&str>=sentences.iter().enumerate().filter(|(at,sentence)|*at==0||own(sentence)).map(|(_,sentence)|*sentence).collect();
        if kept.len()>3 {
            let tail=kept.split_off(kept.len()-2);
            kept=first.into_iter().chain(tail).collect();
        }
        kept.join(" ")
    }
}

impl Ctx<'_> {
    /// What the death of someone was of, from the one reading made for everyone the first time it is asked.
    pub(super) fn death_cause_of(&self,player:PlayerId)->Option<a2_analysis::why::DeathCause> {
        let world=&self.saved.world;
        self.death_causes.get_or_init(||(0..world.players.len()).map(|at|a2_analysis::why::death_cause(world,&self.saved.content,PlayerId(u32::try_from(at).expect("a player fits")))).collect())[player.index()]
    }
}

/// Things as (name, link): the ones that share a name are told once, as the first's link and how many there were.
fn copies_once(named:Vec<(String,String)>)->Vec<String> {
    let mut shown:Vec<(String,String,usize)>=Vec::new();
    for (name,link) in named {
        match shown.iter_mut().find(|(known,..)|*known==name) {Some(held)=>held.2+=1,None=>shown.push((name,link,1))}
    }
    shown.into_iter().map(|(_,link,copies)|if copies>1 {format!("{link} ×{copies}")} else {link}).collect()
}

#[cfg(test)]
mod tests {
    use super::copies_once;

    #[test]
    fn two_copies_of_one_piece_are_one_name_with_how_many() {
        let said=copies_once(vec![("Horn At the Socket".into(),"<a g1>".into()),("Cap".into(),"<a g2>".into()),("Horn At the Socket".into(),"<a g3>".into())]);
        assert_eq!(said,["<a g1> ×2","<a g2>"]);
    }
}
