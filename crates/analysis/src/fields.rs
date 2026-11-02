//! Who did most at each kind of work a world records, and what earns each their place.
//! Every figure is a tally the simulation kept on the person, a count of chronicle
//! events, or a sum over exchanges that were kept: nothing is resolved again. A field is
//! listed only when someone worked in it, and the crafts are whichever skills the pack's
//! recipes name, so a pack with another craft has another field.
use std::collections::{BTreeMap,BTreeSet};
use a2_base::ids::{ItemKindId,PlayerId,SkillId};
use a2_content::{Content,DrinkKind,ItemKind,ItemRarity,Made,making::Output,runtime::{ScaleName,SkillName}};
use a2_protocol::{Good,Proposal};
use a2_sim::{World,life::crafting::CRAFTS,state::{CPhase,ChronicleEvent,OStatus,Player}};
use crate::{outings::grouped,told::{Entity,Told}};

/// One person in a field: the phrases that say what they did in it, the weightiest first.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Placing {pub player:PlayerId,pub figures:Vec<Told>,
    /// The best grade of anything they made, in a field that grades what is made and for someone who made something.
    pub best:Option<u8>}

/// One kind of work with everyone who did any of it, best first.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Field {
    pub title:String,
    /// The pack's skill this work practises, where it is the practice of one.
    pub skill:Option<SkillId>,
    /// What the order is by, as the words that finish "Ranked by".
    pub ranked_by:String,
    pub placings:Vec<Placing>,
}
impl Field {
    /// A field of those who did something in it, ordered by their scores, greatest first
    /// and compared figure by figure; equal scores go to the lower id. Nothing when
    /// nobody did anything.
    pub fn ranked(title:impl Into<String>,skill:Option<SkillId>,ranked_by:impl Into<String>,mut entries:Vec<(PlayerId,Vec<u64>,Vec<Told>)>)->Option<Field> {
        if entries.is_empty() {return None;}
        entries.sort_by(|a,b|b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        Some(Field {title:title.into(),skill,ranked_by:ranked_by.into(),placings:entries.into_iter().map(|(player,_,figures)|Placing {player,figures,best:None}).collect()})
    }
    /// Where someone stands in the field, counting from one, and what they did in it.
    pub fn place(&self,player:PlayerId)->Option<(usize,&Placing)> {
        self.placings.iter().position(|placing|placing.player==player).map(|at|(at+1,&self.placings[at]))
    }
}

/// "1 chest opened", "3 chests opened".
fn counted(count:u64,one:&str,many:&str)->Told {format!("{} {}",grouped(count),if count==1 {one} else {many}).into()}
/// A pack's name for a kind of work as a heading: "smithing" is "Smithing".
fn heading(name:&str)->String {let name=name.replace('-'," ");let mut letters=name.chars();letters.next().map_or(String::new(),|first|first.to_uppercase().chain(letters).collect())}
fn with_kind(lead:&str,content:&Content,kind:ItemKindId)->Told {let mut told=Told::from(lead);told.push(Told::naming(&content.items[kind.index()].name,Entity::Kind(kind)));told}

/// A sale between two people that was kept: one side gave goods and the other nothing but col.
pub struct Sale {pub seller:PlayerId,pub buyer:PlayerId,pub goods:Vec<Good>,pub col:u32}

/// Every kept exchange in which one side paid col and nothing else for the other's goods.
pub fn sales(world:&World)->Vec<Sale> {
    let col=|goods:&[Good]|goods.iter().map(|good|match good {Good::Col {amount}=>Some(*amount),_=>None}).sum::<Option<u32>>().filter(|_|!goods.is_empty());
    let wares=|goods:&[Good]|!goods.is_empty()&&goods.iter().all(|good|!matches!(good,Good::Col {..}));
    world.standing.commitments.iter().filter(|commitment|commitment.phase==CPhase::Closed&&commitment.obligations.iter().all(|duty|duty.status==OStatus::Met)).filter_map(|commitment|{
        let Proposal::Exchange {give,want,..}=&commitment.proposal else {return None;};
        match (col(&give.goods),col(&want.goods)) {
            (None,Some(paid)) if wares(&give.goods)=>Some(Sale {seller:commitment.created_by,buyer:commitment.recipient,goods:give.goods.clone(),col:paid}),
            (Some(paid),None) if wares(&want.goods)=>Some(Sale {seller:commitment.recipient,buyer:commitment.created_by,goods:want.goods.clone(),col:paid}),
            _=>None,
        }
    }).collect()
}

/// A world's records, indexed for counting.
struct Read<'a> {world:&'a World,content:&'a Content,events:Vec<Vec<&'a ChronicleEvent>>,sales:Vec<Sale>}
impl<'a> Read<'a> {
    fn new(world:&'a World,content:&'a Content)->Self {
        let mut events=vec![Vec::new();content.chronicle_kinds.len()];
        for event in &world.chronicle {events[event.kind.index()].push(event);}
        Self {world,content,events,sales:sales(world)}
    }
    /// The events of a kind, in the order they were recorded; none where the pack has no such kind.
    fn of(&self,kind:&str)->&[&'a ChronicleEvent] {
        self.content.chronicle_kinds.iter().find(|def|def.name==kind).map_or(&[],|def|&self.events[def.id.index()])
    }
    /// For each person, the events of a kind that name them in one place of its cast.
    fn by(&self,kind:&str,role:usize)->Vec<Vec<&'a ChronicleEvent>> {
        let mut found=vec![Vec::new();self.world.players.len()];
        for event in self.of(kind) {if let Some(actor)=event.actors.get(role) {found[actor.index()].push(*event);}}
        found
    }
    fn people(&self)->impl Iterator<Item=&'a Player> {self.world.players.iter()}
    /// How many different people an event's cast names besides `player`, over some events.
    fn others(events:&[&ChronicleEvent],player:PlayerId)->u64 {events.iter().flat_map(|event|&event.actors).filter(|actor|**actor!=player).collect::<BTreeSet<_>>().len() as u64}
    fn sum(events:&[&ChronicleEvent])->u64 {events.iter().map(|event|u64::try_from(event.value).unwrap_or(0)).sum()}

    /// One field for each craft: a skill some recipe is worked by.
    fn crafts(&self)->Vec<Field> {
        let (world,content)=(self.world,self.content);
        // The craft each made kind of thing is the work of.
        let mut craft_of=vec![None;content.items.len()];
        for recipe in &content.recipes {if let Made::Item(kind)=recipe.makes {craft_of[kind.index()].get_or_insert(recipe.craft);}}
        let recipe_craft=|value:i32|usize::try_from(value).ok().and_then(|id|content.recipes.get(id)).map(|recipe|recipe.craft);
        let (ordered,laid,tempered)=(self.by("made-to-order",0),self.by("batch-laid",0),self.by("upgrade",0));
        content.skills.iter().filter_map(|skill|{
            let recipes:Vec<_>=content.recipes.iter().filter(|recipe|recipe.craft==skill.id).collect();
            if recipes.is_empty() {return None;}
            // Where the simulation keeps a tally of the craft's work, by grade.
            let kept=CRAFTS.iter().position(|name|content.runtime.skill(*name)==Some(skill.id));
            // A craft is worded by what most of its recipes make: a smith who can also make a net is still judged as gear is.
            let scale=if recipes.iter().filter(|recipe|matches!(content.output(recipe),Some(Output::Graded(_)))).count()*2>recipes.len() {ScaleName::FareGrade} else {ScaleName::GearGrade};
            let draughts=content.drinks.iter().any(|drink|drink.kind==DrinkKind::Draught&&craft_of[drink.item.index()]==Some(skill.id));
            // Pieces that carry their maker's name: by grade, and those of a kind no shop sells.
            let (mut pieces,mut rare)=(vec![[0u64;5];world.players.len()],vec![0u64;world.players.len()]);
            for item in world.items.iter().filter(|item|item.grade>0&&craft_of[item.kind.index()]==Some(skill.id)) {
                let Some(maker)=item.maker else {continue;};
                pieces[maker.index()][usize::from(item.grade.clamp(1,5))-1]+=1;
                if content.items[item.kind.index()].rarity>=ItemRarity::Rare {rare[maker.index()]+=1;}
            }
            let entries:Vec<(PlayerId,Vec<u64>,Vec<Told>)>=self.people().filter_map(|player|{
                let at=player.id.index();
                let made:[u64;5]=match kept {Some(craft)=>player.making.works.made[craft].map(u64::from),None=>pieces[at]};
                let total:u64=made.iter().sum();
                let orders=ordered[at].iter().filter(|event|recipe_craft(event.value)==Some(skill.id)).count() as u64;
                let batches=laid[at].iter().filter(|event|recipe_craft(event.value)==Some(skill.id)).count() as u64;
                // A tempering that took, by the plus it reached; with a second name it was someone else's weapon.
                let tempers:Vec<_>=tempered[at].iter().filter(|event|event.value>0&&u8::try_from(event.value).ok().and_then(|plus|content.tempering(plus)).is_some_and(|recipe|recipe.craft==skill.id)).collect();
                let for_others=tempers.iter().filter(|event|event.actors.len()>=2).count() as u64;
                if total+orders+batches+tempers.len() as u64==0 {return None;}
                let best=made.iter().rposition(|count|*count>0);
                let mut figures=Vec::new();
                if total>0 {figures.push(counted(total,"piece made","pieces made"));}
                if let Some(best)=best {
                    let word=content.grade_word(scale,i32::try_from(best+1).expect("a grade fits"));
                    figures.push(format!("best {}{}",if word.is_empty() {format!("grade {}",best+1)} else {word.to_owned()},if made[best]>1 {format!(" ×{}",made[best])} else {String::new()}).into());
                }
                if rare[at]>0 {figures.push(counted(rare[at],"rare piece","rare pieces"));}
                if draughts&&player.apothecary.shelf.made>0 {figures.push(counted(u64::from(player.apothecary.shelf.made),"remedy","remedies"));}
                if batches>0 {figures.push(counted(batches,"batch laid down","batches laid down"));}
                if !tempers.is_empty() {figures.push(format!("{} tempered{}",counted(tempers.len() as u64,"weapon","weapons").text,if for_others>0 {format!(", {for_others} for others")} else {String::new()}).into());}
                if orders>0 {figures.push(counted(orders,"order filled","orders filled"));}
                Some((player.id,vec![best.map_or(0,|best|best as u64+1),best.map_or(0,|best|made[best]),total,rare[at],orders+for_others,tempers.len() as u64+batches],figures))
            }).collect();
            // A craft's first score is the best grade made, or nothing.
            let bests:BTreeMap<PlayerId,u64>=entries.iter().map(|(player,scores,_):&(PlayerId,Vec<u64>,Vec<Told>)|(*player,scores[0])).collect();
            Field::ranked(heading(&skill.name),Some(skill.id),"the best grade made, how many at that grade, then pieces made",entries).map(|mut field|{
                for placing in &mut field.placings {placing.best=bests.get(&placing.player).and_then(|best|u8::try_from(*best).ok()).filter(|best|*best>0);}
                field
            })
        }).collect()
    }

    fn fishing(&self)->Option<Field> {
        let content=self.content;
        let named=self.by("named-fish-landed",0);
        let entries=self.people().filter_map(|player|{
            let angling=&player.larder.angling;
            if angling.caught==0 {return None;}
            let legends:BTreeSet<ItemKindId>=named[player.id.index()].iter().filter_map(|event|u16::try_from(event.value).ok().map(ItemKindId)).collect();
            let best=angling.records.iter().max_by_key(|record|(content.items[record.fish.index()].rarity,record.grade,std::cmp::Reverse(record.fish)));
            let mut figures=vec![Told::from(format!("{} landed in {}",angling.caught,counted(u64::from(angling.hours),"hour","hours").text))];
            for fish in &legends {figures.push(with_kind("landed ",content,*fish));}
            if let Some(best)=best.filter(|best|!legends.contains(&best.fish)) {figures.push(with_kind(if best.grade>=5 {"best: a trophy "} else {"best: "},content,best.fish));}
            if angling.earned>0 {figures.push(format!("{} col from the catch",grouped(u64::from(angling.earned))).into());}
            Some((player.id,vec![legends.len() as u64,u64::from(angling.caught),best.map_or(0,|best|content.items[best.fish.index()].rarity as u64),best.map_or(0,|best|u64::from(best.grade))],figures))
        }).collect();
        Field::ranked("Fishing",content.runtime.skill(SkillName::Fishing),"named fish landed, then fish landed",entries)
    }

    /// The rare things recipes ask for by name, taken from what was hunted.
    fn keys(&self)->Option<Field> {
        let content=self.content;
        let taken=self.by("key-taken",0);
        let entries=self.people().filter_map(|player|{
            let own=&taken[player.id.index()];
            if own.is_empty() {return None;}
            let to_order=own.iter().filter(|event|event.commitment.is_some()).count() as u64;
            let rarest=own.iter().filter_map(|event|u16::try_from(event.value).ok().map(ItemKindId)).filter(|kind|kind.index()<content.items.len()).max_by_key(|kind|(content.items[kind.index()].rarity,std::cmp::Reverse(*kind)));
            let mut figures=vec![counted(own.len() as u64,"key taken","keys taken")];
            if to_order>0 {figures.push(format!("{to_order} to order").into());}
            // The rarest of one key is that key: it is named, and not ranked against itself.
            if let Some(rarest)=rarest {figures.push(with_kind(if own.len()==1 {""} else {"rarest: "},content,rarest));}
            Some((player.id,vec![own.len() as u64,to_order,rarest.map_or(0,|kind|content.items[kind.index()].rarity as u64)],figures))
        }).collect();
        Field::ranked("Hunting for keys",None,"keys taken: the rare parts a recipe asks for by name",entries)
    }

    /// Selling: what shops paid for loot and stock, what they paid for the catch, and what
    /// other people paid for goods. A fact or a guide sold is knowledge, which has its own field.
    fn trading(&self)->Option<Field> {
        let (world,content)=(self.world,self.content);
        let sold=self.by("sell",0);
        let knowledge=|good:&Good|match good {Good::Fact {..}=>true,Good::Item {item}=>content.items[world.items[item.index()].kind.index()].kind==ItemKind::Guide,_=>false};
        let entries=self.people().filter_map(|player|{
            let shop:Vec<u64>=sold[player.id.index()].iter().map(|event|u64::try_from(event.value).unwrap_or(0)).collect();
            let dealt:Vec<&Sale>=self.sales.iter().filter(|sale|sale.seller==player.id&&!sale.goods.iter().all(knowledge)).collect();
            let earned=shop.iter().sum::<u64>()+u64::from(player.larder.angling.earned)+dealt.iter().map(|sale|u64::from(sale.col)).sum::<u64>();
            if earned==0 {return None;}
            let biggest=shop.iter().copied().chain(dealt.iter().map(|sale|u64::from(sale.col))).max().unwrap_or(0);
            let buyers=dealt.iter().map(|sale|sale.buyer).collect::<BTreeSet<_>>().len() as u64;
            let stock:u64=dealt.iter().flat_map(|sale|sale.goods.iter()).map(|good|match good {Good::Stock {amount,..}=>u64::from(*amount),_=>0}).sum();
            let mut figures=vec![Told::from(format!("{} col from selling",grouped(earned)))];
            if biggest>0 {figures.push(format!("biggest sale {} col",grouped(biggest)).into());}
            if !dealt.is_empty() {figures.push(format!("{} to {}",counted(dealt.len() as u64,"sale","sales").text,counted(buyers,"person","people").text).into());}
            if stock>0 {figures.push(counted(stock,"unit of stock moved","units of stock moved"));}
            Some((player.id,vec![earned,biggest,dealt.len() as u64],figures))
        }).collect();
        Field::ranked("Trading",None,"col earned from selling goods, to shops and to people",entries)
    }

    fn searching(&self)->Option<Field> {
        let content=self.content;
        let (chests,places,waters,books,views)=(self.by("chest-opened",0),self.by("discovery",0),self.by("hidden-water-found",0),self.by("book-found",0),self.by("vista-found",0));
        let entries=self.people().filter_map(|player|{
            let at=player.id.index();
            let hidden=places[at].iter().filter(|event|content.locations[event.location.index()].hidden).count() as u64+waters[at].len() as u64;
            let (chests,books,views)=(chests[at].len() as u64,books[at].len() as u64,views[at].len() as u64);
            if chests+hidden+books+views==0 {return None;}
            let mut figures=Vec::new();
            if chests>0 {figures.push(counted(chests,"chest opened","chests opened"));}
            if hidden>0 {figures.push(counted(hidden,"hidden place found","hidden places found"));}
            if books>0 {figures.push(counted(books,"book found","books found"));}
            if views>0 {figures.push(counted(views,"view found","views found"));}
            Some((player.id,vec![chests,hidden,books,views,player.explored_locations.len() as u64],figures))
        }).collect();
        Field::ranked("Searching",content.runtime.skill(SkillName::Searching),"chests opened, then hidden places, books and views found",entries)
    }

    fn teaching(&self)->Option<Field> {
        let (lessons,copies,lent,sold,guides)=(self.by("lesson-given",0),self.by("book-copied",0),self.by("book-lent",0),self.by("book-sold",0),self.by("guide-written",0));
        let entries=self.people().filter_map(|player|{
            let at=player.id.index();
            let (taught,copied,passed,written)=(lessons[at].len() as u64,copies[at].len() as u64,(lent[at].len()+sold[at].len()) as u64,guides[at].len() as u64);
            if taught+copied+passed+written==0 {return None;}
            let mut figures=Vec::new();
            if taught>0 {figures.push(format!("{} to {}",counted(taught,"lesson given","lessons given").text,counted(Self::others(&lessons[at],player.id),"person","people").text).into());}
            if copied>0 {figures.push(counted(copied,"book copied","books copied"));}
            if passed>0 {figures.push(counted(passed,"book lent or sold","books lent or sold"));}
            if written>0 {figures.push(counted(written,"guide written","guides written"));}
            Some((player.id,vec![taught,copied,passed,written],figures))
        }).collect();
        Field::ranked("Teaching and books",None,"lessons given, then books copied, books passed on and guides written",entries)
    }

    fn information(&self)->Option<Field> {
        let (facts,guides)=(self.by("fact-sold",0),self.by("guide-sold",0));
        let entries=self.people().filter_map(|player|{
            // Each fact or guide of one sale is recorded at the whole sale's price: a sale is one sale and is paid once.
            let mut paid=BTreeSet::new();
            let own:Vec<&ChronicleEvent>=facts[player.id.index()].iter().chain(&guides[player.id.index()]).copied().filter(|event|event.commitment.is_none_or(|sale|paid.insert(sale))).collect();
            if own.is_empty() {return None;}
            let earned=Self::sum(&own);
            let figures=vec![Told::from(format!("{} to {}",counted(own.len() as u64,"sale","sales").text,counted(Self::others(&own,player.id),"person","people").text)),format!("{} col",grouped(earned)).into()];
            Some((player.id,vec![earned,own.len() as u64],figures))
        }).collect();
        Field::ranked("Selling knowledge",None,"col earned from facts and guides sold",entries)
    }

    fn homes(&self)->Option<Field> {
        let (world,content)=(self.world,self.content);
        let entries=self.people().filter_map(|player|{
            let home=&player.home;
            let nights=u64::from(home.nights[3]);
            if home.dwelling.is_none()&&nights==0&&home.rent_paid==0 {return None;}
            let mut figures=Vec::new();
            if let Some(dwelling)=home.dwelling {
                let others=world.dwellings[dwelling.index()].tenants.iter().filter(|tenant|**tenant!=player.id).count() as u64;
                figures.push(format!("{}{}",content.dwellings[dwelling.index()].name,if others>0 {format!(", shared with {others}")} else {String::new()}).into());
            }
            figures.push(counted(nights,"night at home","nights at home"));
            if home.rent_paid>0 {figures.push(format!("{} col in rent",grouped(u64::from(home.rent_paid))).into());}
            Some((player.id,vec![nights,u64::from(home.rent_paid)],figures))
        }).collect();
        Field::ranked("Keeping a home",None,"nights slept at home, then rent paid",entries)
    }

    fn care(&self)->Option<Field> {
        let (rescued,treated,limbs)=(self.by("saved",1),self.by("treated",0),self.by("prosthetic-made",0));
        let (staunched,cured,amputated,patients)=(self.by("bleeding-stopped-by",0),self.by("infection-cured-by",0),self.by("limb-taken-by",0),self.by("patient-seen",0));
        let entries=self.people().filter_map(|player|{
            let at=player.id.index();
            let fitted=limbs[at].iter().filter(|event|event.actors.len()>=2).count() as u64;
            // A life kept: someone saved in a fight, a bleed stopped, an infection ended or a limb taken off in time.
            let rescues=rescued[at].len() as u64;
            let (bleeds,infections,taken)=(staunched[at].len() as u64,cured[at].len() as u64,amputated[at].len() as u64);
            // Tending someone else is the medic's work; seeing to oneself is anyone's.
            let tended=treated[at].iter().filter(|event|event.actors.len()>=2).count() as u64;
            let (seen,fees)=(patients[at].len() as u64,Self::sum(&patients[at]));
            if rescues+bleeds+infections+taken+tended+fitted==0 {return None;}
            let mut figures=Vec::new();
            if rescues>0 {figures.push(counted(rescues,"rescue in a fight","rescues in a fight"));}
            if bleeds>0 {figures.push(counted(bleeds,"bleed stopped in time","bleeds stopped in time"));}
            if infections>0 {figures.push(counted(infections,"infection ended","infections ended"));}
            if taken>0 {figures.push(counted(taken,"limb taken off to save a life","limbs taken off to save a life"));}
            if tended>0 {figures.push(counted(tended,"time tending someone else","times tending someone else"));}
            if seen>0 {figures.push(format!("{} at a practice, for {} col",counted(seen,"patient seen","patients seen").text,grouped(u64::from(fees))).into());}
            if fitted>0 {figures.push(counted(fitted,"limb made for another","limbs made for others"));}
            Some((player.id,vec![rescues+bleeds+infections+taken,tended,fitted],figures))
        }).collect();
        Field::ranked("Rescue and care",None,"lives kept (people saved in a fight, bleeds stopped, infections ended, limbs taken off in time), then times tending someone else and limbs made for others",entries)
    }

    fn company(&self)->Option<Field> {
        let content=self.content;
        let mut outings=vec![Vec::new();self.world.players.len()];
        for kind in ["outing-kept","feast-kept"] {for event in self.of(kind) {for actor in event.actors.iter().take(2) {outings[actor.index()].push(*event);}}}
        let mut spars=vec![0u64;self.world.players.len()];
        for event in self.of("spar") {for actor in event.actors.iter().take(2) {spars[actor.index()]+=1;}}
        let entries=self.people().filter_map(|player|{
            let at=player.id.index();
            if outings[at].is_empty()&&spars[at]==0 {return None;}
            let with=Self::others(&outings[at],player.id);
            let mut figures=Vec::new();
            if !outings[at].is_empty() {figures.push(format!("{} with {}",counted(outings[at].len() as u64,"outing kept","outings kept").text,counted(with,"person","people").text).into());}
            if spars[at]>0 {figures.push(counted(spars[at],"bout sparred","bouts sparred"));}
            if let Some((pastime,..))=player.nerve.leisure.favourite(content) {figures.push(format!("goes back to {}",content.pastimes[pastime.index()].title.to_lowercase()).into());}
            Some((player.id,vec![outings[at].len() as u64,with,spars[at]],figures))
        }).collect();
        Field::ranked("Company",None,"outings and feasts kept with someone, then how many people they were kept with",entries)
    }

    /// A skill of the pack that no other field is the practice of: whoever has practised it.
    fn practice(&self,skill:&a2_content::SkillDef)->Option<Field> {
        let entries=self.people().filter_map(|player|player.proficiency.get(&skill.id).filter(|held|held.get()>0).map(|held|(player.id,vec![u64::try_from(held.get()).unwrap_or(0)],Vec::new()))).collect();
        Field::ranked(heading(&skill.name),Some(skill.id),"proficiency",entries)
    }
}

/// Every field someone worked in, apart from fighting, which a caller ranks by the
/// standings it already keeps. The crafts come first in the pack's order, then the work
/// the world records by other means, then any skill of the pack none of those is the
/// practice of.
pub fn board(world:&World,content:&Content)->Vec<Field> {
    let read=Read::new(world,content);
    let mut fields=read.crafts();
    fields.extend([read.fishing(),read.keys(),read.trading(),read.searching(),read.teaching(),read.information(),read.homes(),read.care(),read.company()].into_iter().flatten());
    let fought=content.runtime.skill(SkillName::Combat);
    let covered:BTreeSet<SkillId>=fields.iter().filter_map(|field|field.skill).chain(fought).chain([SkillName::Fishing,SkillName::Searching].into_iter().filter_map(|name|content.runtime.skill(name))).collect();
    let crafts:BTreeSet<SkillId>=content.recipes.iter().map(|recipe|recipe.craft).collect();
    fields.extend(content.skills.iter().filter(|skill|!covered.contains(&skill.id)&&!crafts.contains(&skill.id)).filter_map(|skill|read.practice(skill)));
    fields
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    use a2_base::ids::{CommitmentId,EventId,ItemId,LocationId};
    use a2_protocol::{Bundle,Window};
    use a2_sim::state::{Commitment,ItemInstance,ItemOwner,Obligation,Duty};

    fn fixture()->(Content,World) {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=6;content.population.cast=false;
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();(content,world)
    }
    fn record(world:&mut World,content:&Content,kind:&str,actors:&[u32],value:i32)->EventId {
        let id=EventId(u32::try_from(world.chronicle.len()).unwrap());
        world.chronicle.push(ChronicleEvent {id,time:SimTime(100),kind:content.chronicle_kinds.iter().find(|def|def.name==kind).unwrap().id,actors:actors.iter().copied().map(PlayerId).collect(),location:LocationId(0),reasons:vec![],item:None,commitment:None,value,expedition:None,fact:None,second:None});id
    }
    fn titles(fields:&[Field])->Vec<&str> {fields.iter().map(|field|field.title.as_str()).collect()}
    fn order(field:&Field)->Vec<u32> {field.placings.iter().map(|placing|placing.player.0).collect()}
    fn said(placing:&Placing)->String {placing.figures.iter().map(|figure|figure.text.as_str()).collect::<Vec<_>>().join(" · ")}
    /// A kept exchange in which `seller` gave `goods` and `buyer` paid `col` for them.
    fn sold(world:&mut World,seller:u32,buyer:u32,goods:Vec<Good>,col:u32) {
        let window=Window {start:SimTime(0),end:SimTime(60)};
        let duty=|who:u32|Obligation {who:PlayerId(who),duty:Duty::BePresent,status:OStatus::Met};
        let id=CommitmentId(u32::try_from(world.standing.commitments.len()).unwrap());world.standing.commitments.push(Commitment {receipt:None,id,created:SimTime(0),created_by:PlayerId(seller),recipient:PlayerId(buyer),
            proposal:Proposal::Exchange {give:Bundle {goods},want:Bundle {goods:vec![Good::Col {amount:col}]},at:LocationId(0),window:window.clone()},window,location:Some(LocationId(0)),obligations:vec![duty(seller),duty(buyer)],phase:CPhase::Closed,via:None});
    }

    #[test]
    fn a_field_is_listed_only_when_someone_worked_in_it() {
        let (content,mut world)=fixture();
        assert!(board(&world,&content).is_empty(),"nobody has done anything yet: {:?}",titles(&board(&world,&content)));
        world.players[2].larder.angling.caught=5;world.players[2].larder.angling.hours=9;
        assert_eq!(titles(&board(&world,&content)),["Fishing"]);
        let key=content.keys[0].item;
        record(&mut world,&content,"key-taken",&[1],i32::from(key.0));
        assert_eq!(titles(&board(&world,&content)),["Fishing","Hunting for keys"]);
        // A craft is a field once someone has made something by it, under the pack's own name for the skill.
        let smithing=content.runtime.skill(SkillName::Smithing).unwrap();
        world.players[0].making.works.made[CRAFTS.iter().position(|craft|*craft==SkillName::Smithing).unwrap()]=[0,2,1,0,0];
        let fields=board(&world,&content);
        assert_eq!(titles(&fields),["Smithing","Fishing","Hunting for keys"]);
        assert_eq!((fields[0].skill,order(&fields[0])),(Some(smithing),vec![0]));
        assert_eq!(said(&fields[0].placings[0]),format!("3 pieces made · best {}",content.grade_word(ScaleName::GearGrade,3)));
        assert_eq!(said(&fields[1].placings[0]),"5 landed in 9 hours");
        assert_eq!(said(&fields[2].placings[0]),format!("1 key taken · {}",content.items[key.index()].name),"the rarest of one key is not said");
        assert_eq!(fields[2].placings[0].figures[1].mentions[0].entity,Entity::Kind(key),"the key is named so a page can link it");
        // Everyone listed did something in the field, and nobody who did is left out.
        for field in &fields {assert!(field.placings.iter().all(|placing|!placing.figures.is_empty()),"{}",field.title);}
        assert_eq!(fields.iter().map(|field|field.placings.len()).collect::<Vec<_>>(),[1,1,1]);
        record(&mut world,&content,"key-taken",&[1],i32::from(key.0));
        assert_eq!(said(&board(&world,&content)[2].placings[0]),format!("2 keys taken · rarest: {}",content.items[key.index()].name));
    }

    #[test]
    fn the_best_come_first_and_equal_scores_go_to_the_lower_id() {
        let (content,mut world)=fixture();
        for (player,caught) in [(5,7),(1,7),(3,9),(4,7),(0,2)] {world.players[player].larder.angling.caught=caught;}
        let fields=board(&world,&content);
        assert_eq!(order(&fields[0]),[3,1,4,5,0]);
        // A named fish outweighs any number of others, and the place of each is where they stand in that order.
        let named=content.waters.iter().find_map(|water|water.named_fish).expect("the floor has a named fish");
        record(&mut world,&content,"named-fish-landed",&[0],i32::from(named.0));
        let fields=board(&world,&content);
        assert_eq!(order(&fields[0]),[0,3,1,4,5]);
        assert!(said(&fields[0].placings[0]).contains(&format!("landed {}",content.items[named.index()].name)));
        assert_eq!(fields[0].place(PlayerId(4)).map(|(place,placing)|(place,placing.player)),Some((4,PlayerId(4))));
        assert_eq!(fields[0].place(PlayerId(2)),None,"someone who never fished has no place in it");
        assert_eq!(fields,board(&world,&content),"the same world is ranked the same way twice");
    }

    #[test]
    fn a_craft_or_a_skill_a_pack_adds_is_a_field_without_being_named_here() {
        let (mut content,mut world)=fixture();
        let skill=|content:&mut Content,name:&str|{let id=SkillId(u16::try_from(content.skills.len()).unwrap());content.skills.push(a2_content::SkillDef {id,name:name.into()});id};
        let (glass,herbs)=(skill(&mut content,"glass-blowing"),skill(&mut content,"herb-lore"));
        // A recipe of the new craft makes a kind of thing of its own, which carries its maker's name.
        let mut recipe=content.recipes.iter().find(|recipe|matches!(content.output(recipe),Some(Output::Unique(_)))).expect("the pack has a recipe for a made thing").clone();
        let Made::Item(kind)=recipe.makes else {unreachable!()};
        let made=ItemKindId(u16::try_from(content.items.len()).unwrap());
        let mut def=content.items[kind.index()].clone();def.id=made;def.name="Glass Float".into();def.rarity=ItemRarity::Rare;content.items.push(def);
        recipe.id=a2_base::ids::RecipeId(u16::try_from(content.recipes.len()).unwrap());recipe.craft=glass;recipe.makes=Made::Item(made);content.recipes.push(recipe);
        assert!(board(&world,&content).is_empty());
        let item=ItemId(u32::try_from(world.items.len()).unwrap());
        world.items.push(ItemInstance {id:item,kind:made,owner:ItemOwner::Player(PlayerId(4)),plus:0,durability:1,created:SimTime(0),maker:Some(PlayerId(4)),owners:vec![PlayerId(4)],upgrades:vec![],kills:0,facts:vec![],author:None,mended:None,won:None,grade:4});
        world.players[2].proficiency.insert(herbs,a2_base::Permille::new(300));
        world.players[1].proficiency.insert(herbs,a2_base::Permille::new(300));
        let fields=board(&world,&content);
        assert_eq!(titles(&fields),["Glass blowing","Herb lore"]);
        assert_eq!((fields[0].skill,order(&fields[0]),said(&fields[0].placings[0])),(Some(glass),vec![4],format!("1 piece made · best {} · 1 rare piece",content.grade_word(ScaleName::GearGrade,4))));
        assert_eq!((fields[1].skill,order(&fields[1])),(Some(herbs),vec![1,2]));
    }

    #[test]
    fn trading_counts_goods_sold_and_leaves_knowledge_to_its_own_field() {
        let (content,mut world)=fixture();
        record(&mut world,&content,"sell",&[0],40);record(&mut world,&content,"sell",&[0],90);
        sold(&mut world,1,2,vec![Good::Stock {stock:a2_base::Stock::Metal,amount:6}],200);
        sold(&mut world,1,3,vec![Good::Parts {part:a2_base::Part::Haft,qty:1}],20);
        sold(&mut world,4,0,vec![Good::Fact {fact:a2_protocol::FactRef {kind:a2_base::ids::FactKindId(0),a:1,b:0}}],500);
        record(&mut world,&content,"fact-sold",&[4,0],500);
        // A promise still open, and one that was broken, sold nothing.
        sold(&mut world,5,0,vec![Good::Parts {part:a2_base::Part::Haft,qty:1}],900);world.standing.commitments.last_mut().unwrap().phase=CPhase::Open;
        sold(&mut world,5,0,vec![Good::Parts {part:a2_base::Part::Haft,qty:1}],900);world.standing.commitments.last_mut().unwrap().obligations[0].status=OStatus::Broken(a2_sim::state::BreakReason::NoShow);
        world.players[3].larder.angling=a2_sim::life::Angling {hours:4,caught:3,traded:0,to_cooks:0,sold:3,earned:60,records:Vec::new()};
        let fields=board(&world,&content);
        assert_eq!(titles(&fields),["Fishing","Trading","Selling knowledge"]);
        let trading=&fields[1];
        assert_eq!(order(trading),[1,0,3]);
        assert_eq!(said(&trading.placings[0]),"220 col from selling · biggest sale 200 col · 2 sales to 2 people · 6 units of stock moved");
        assert_eq!(said(&trading.placings[1]),"130 col from selling · biggest sale 90 col");
        assert_eq!(said(&trading.placings[2]),"60 col from selling","what the catch brought is col from selling too");
        assert_eq!((order(&fields[2]),said(&fields[2].placings[0])),(vec![4],"1 sale to 1 person · 500 col".to_owned()));
    }
    /// A figure of a thousand or more sets its thousands apart wherever the board prints it, as the rest of the page does.
    #[test]
    fn the_facts_of_one_sale_are_one_sale_paid_once() {
        let (content,mut world)=fixture();
        let legs=[record(&mut world,&content,"fact-sold",&[4,0],500),record(&mut world,&content,"fact-sold",&[4,0],500),record(&mut world,&content,"fact-sold",&[4,1],70)];
        for id in &legs[..2] {world.chronicle[id.index()].commitment=Some(a2_base::ids::CommitmentId(0));}
        let fields=board(&world,&content);
        let selling=fields.iter().find(|field|field.title=="Selling knowledge").expect("a seller is ranked");
        assert_eq!(said(&selling.placings[0]),"2 sales to 2 people · 570 col");
    }

    #[test]
    fn a_col_figure_of_a_thousand_or_more_sets_its_thousands_apart() {
        let (content,mut world)=fixture();
        record(&mut world,&content,"sell",&[0],1500);record(&mut world,&content,"sell",&[0],8);
        world.players[2].home.rent_paid=1560;
        world.players[3].larder.angling=a2_sim::life::Angling {hours:4,caught:3,traded:0,to_cooks:0,sold:3,earned:1200,records:Vec::new()};
        let fields=board(&world,&content);
        let trading=fields.iter().find(|field|field.title=="Trading").expect("a seller is ranked");
        assert_eq!(said(&trading.placings[0]),"1,508 col from selling · biggest sale 1,500 col");
        let homes=fields.iter().find(|field|field.title=="Keeping a home").expect("a renter is ranked");
        assert!(said(&homes.placings[0]).contains("1,560 col in rent"),"{}",said(&homes.placings[0]));
        let fishing=fields.iter().find(|field|field.title=="Fishing").expect("an angler is ranked");
        assert!(said(&fishing.placings[0]).contains("1,200 col from the catch"),"{}",said(&fishing.placings[0]));
    }
}
