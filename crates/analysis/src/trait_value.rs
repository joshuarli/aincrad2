//! What a trait is worth, measured. Across the finished runs of a batch, the people who
//! hold a trait at a level are set against everyone who does not, on whether they lived,
//! how far they levelled, what they held and how they were regarded. A price is its
//! author's guess; this is the evidence it is corrected from.
//!
//! Every mean is kept in thousandths of what it counts. Whether a difference is beyond
//! noise is judged as a comparison of batches is, by a 95% bootstrap interval; the runs
//! are what is resampled, since the people of one world share its luck and are not
//! independent draws.

use a2_base::fixed::mul_div;
use a2_base::ids::TraitId;
use a2_content::{Content,TraitFamily};
use a2_sim::World;
use a2_sim::rng::{stream,RngTag};
use serde::Serialize;

/// How many times the runs are drawn again for an interval.
const RESAMPLES:u32=1000;
/// The fewest holders a verdict is given on. Drawing the runs again cannot see the luck
/// of a few individuals: seven holders who all happened to live look certain to it.
pub const JUDGED:usize=20;

/// One person at the end of one run.
#[derive(Clone,Debug)]
pub struct Person {
    /// Which run of the batch they lived in, counted from 0.
    pub run:usize,
    pub alive:bool,pub level:u8,pub col:u32,
    /// The mean respect of everyone who holds an opinion of them, out of 1000; nothing
    /// when nobody does.
    pub standing:Option<i64>,
    pub traits:Vec<(TraitId,u8)>,
    /// Where they stood on each temperament axis when they arrived, 0..=1000. Where they
    /// ended is partly what happened to them, which is what is being measured.
    pub temperament:Vec<(TraitId,i32)>,
}

/// Everyone of a finished world, as the `run`th run of a batch.
pub fn people(world:&World,run:usize)->Vec<Person> {
    let mut regard=vec![(0i64,0i64);world.players.len()];
    for player in &world.players {for edge in &player.relations {let held=&mut regard[edge.to.index()];held.0+=i64::from(edge.respect.get());held.1+=1;}}
    world.players.iter().zip(regard).map(|(player,(sum,count))|Person {run,alive:player.is_alive(),level:player.body.level,col:player.wallet,
        standing:(count>0).then(||mul_div(sum,1,count)),traits:player.sheet.traits.clone(),temperament:player.base_traits.iter().map(|(axis,value)|(*axis,i32::from(value.get()))).collect()}).collect()
}

#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize)]
#[serde(rename_all="kebab-case")]
pub enum Measure {Alive,Level,Col,Standing}
impl Measure {
    pub const ALL:[Measure;4]=[Measure::Alive,Measure::Level,Measure::Col,Measure::Standing];
    /// What the measure counts of one person; nothing where it cannot be said of them.
    fn of(self,person:&Person)->Option<i64> {
        match self {Measure::Alive=>Some(i64::from(person.alive)),Measure::Level=>Some(i64::from(person.level)),Measure::Col=>Some(i64::from(person.col)),Measure::Standing=>person.standing}
    }
}

/// A group against everyone else on one measure: the mean of each and the group's less
/// the rest's, in thousandths of what the measure counts. `interval` is the 95% bootstrap
/// interval of the difference; there is none for a batch of one run, which has no other
/// run to vary against.
#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize)]
pub struct Effect {pub group:i64,pub rest:i64,pub difference:i64,pub interval:Option<(i64,i64)>}
impl Effect {
    pub fn above_noise(&self)->bool {self.interval.is_some_and(|(low,_)|low>0)}
    pub fn below_noise(&self)->bool {self.interval.is_some_and(|(_,high)|high<0)}
}

/// A group on every measure, in the order of [`Measure::ALL`]. A measure is absent when
/// it can be said of nobody on one side.
#[derive(Clone,Debug,Serialize)]
pub struct Measured {pub people:usize,pub effects:[Option<Effect>;4]}
impl Measured {
    pub fn of(&self,measure:Measure)->Option<&Effect> {self.effects[measure as usize].as_ref()}
}

#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize)]
#[serde(rename_all="kebab-case")]
pub enum Verdict {
    /// It costs points, and those who hold it lived less or levelled less, beyond noise.
    Liability,
    /// It gives points back, and those who hold it lived more or levelled more, beyond noise.
    Advantage,
    /// It measures beyond noise the way it is priced, and not the other way on either count.
    AsPriced,
    WithinNoise,
    /// Fewer than [`JUDGED`] hold it, so its row is shown and nothing is concluded from it.
    TooFew,
}
impl Verdict {
    /// Whether the price and the measurement disagree.
    pub fn flagged(self)->bool {matches!(self,Verdict::Liability|Verdict::Advantage)}
}

/// One trait at one level, or with `level` absent at any level it is held at.
#[derive(Clone,Debug,Serialize)]
pub struct TraitRow {pub name:String,pub title:String,pub family:&'static str,pub weight:i8,pub level:Option<u8>,pub measured:Measured,pub verdict:Verdict}

/// One third of a temperament axis: `low` below 334, `high` from 667, `middle` between.
#[derive(Clone,Debug,Serialize)]
pub struct AxisRow {pub name:String,pub title:String,pub third:&'static str,pub measured:Measured}

#[derive(Clone,Debug,Serialize)]
pub struct TraitValue {
    pub runs:usize,pub people:usize,
    /// The fewest holders a row is drawn up for.
    pub handful:usize,
    pub measures:[Measure;4],
    pub traits:Vec<TraitRow>,
    /// The traits no row was drawn up for, with how many hold each at any level.
    pub scarce:Vec<(String,usize)>,
    pub temperament:Vec<AxisRow>,
}

/// The group against the rest on one measure. Each resampling draws as many runs as the
/// batch has, with replacement, and pools everyone in them; one that leaves a side empty
/// says nothing and is passed over.
fn effect(people:&[Person],runs:usize,measure:Measure,key:u64,in_group:&dyn Fn(&Person)->bool)->Option<Effect> {
    // For each run, the sum and the count of the measure in the group and in the rest.
    let mut sides=vec![[(0i64,0i64);2];runs];
    for person in people {
        if let Some(value)=measure.of(person) {let side=&mut sides[person.run][usize::from(!in_group(person))];side.0+=value;side.1+=1;}
    }
    let pooled=|drawn:&[usize]|{
        let mut total=[(0i64,0i64);2];
        for &run in drawn {for (side,of_run) in total.iter_mut().zip(&sides[run]) {side.0+=of_run.0;side.1+=of_run.1;}}
        (total[0].1>0&&total[1].1>0).then(||(i64::try_from((i128::from(total[0].0)*1000).div_euclid(i128::from(total[0].1))).expect("cohort mean fits"),i64::try_from((i128::from(total[1].0)*1000).div_euclid(i128::from(total[1].1))).expect("cohort mean fits")))
    };
    let every:Vec<usize>=(0..runs).collect();
    let (group,rest)=pooled(&every)?;
    let mut interval=None;
    if runs>1 {
        let count=u32::try_from(runs).expect("a batch has few runs");
        let mut rng=stream(0,RngTag::Storylet,key,u64::from(RESAMPLES));
        let mut differences:Vec<i64>=(0..RESAMPLES).filter_map(|_|{
            let drawn:Vec<usize>=(0..runs).map(|_|rng.range(0,count) as usize).collect();
            pooled(&drawn).map(|(group,rest)|group-rest)
        }).collect();
        differences.sort_unstable();
        let said=i64::try_from(differences.len()).expect("resamplings fit");
        let at=|thousandth:i64|usize::try_from(mul_div(said,thousandth,1000)).expect("an index fits");
        if said>0 {interval=Some((differences[at(25)],differences[at(975).max(1)-1]));}
    }
    Some(Effect {group,rest,difference:group-rest,interval})
}

fn measured(people:&[Person],runs:usize,row:usize,in_group:&dyn Fn(&Person)->bool)->Measured {
    let row=u64::try_from(row).expect("a row index fits");
    Measured {people:people.iter().filter(|person|in_group(person)).count(),effects:Measure::ALL.map(|measure|effect(people,runs,measure,row*4+measure as u64,in_group))}
}

fn verdict(weight:i8,measured:&Measured)->Verdict {
    let judged=||[Measure::Alive,Measure::Level].into_iter().filter_map(|measure|measured.of(measure));
    let (worse,better)=(judged().any(Effect::below_noise),judged().any(Effect::above_noise));
    match (weight.signum(),worse,better) {
        (1,true,_)=>Verdict::Liability,(-1,_,true)=>Verdict::Advantage,
        (1,false,true)|(-1,true,false)=>Verdict::AsPriced,
        _=>Verdict::WithinNoise,
    }
}

/// Every trait a sheet can hold, at any level and at each level at least `handful` people
/// of the batch hold it at, and every third of every temperament axis. `people` are of
/// runs `0..runs`.
pub fn measure(content:&Content,people:&[Person],runs:usize,handful:usize)->TraitValue {
    let mut value=TraitValue {runs,people:people.len(),handful,measures:Measure::ALL,traits:Vec::new(),scarce:Vec::new(),temperament:Vec::new()};
    let mut row=0;
    for def in content.traits.iter().filter(|def|def.family!=TraitFamily::Temperament) {
        let level_of=|person:&Person|person.traits.iter().find(|(kind,_)|*kind==def.id).map_or(0,|(_,level)|*level);
        let holders:Vec<u8>=people.iter().map(level_of).filter(|level|*level>0).collect();
        let levels:Vec<u8>=(1..=5).filter(|level|holders.iter().filter(|held|*held==level).count()>=handful).collect();
        if holders.len()<handful {value.scarce.push((def.name.clone(),holders.len()));continue;}
        // Where everyone who holds it holds it at one level, that level's row is the whole of it.
        let any=(holders.iter().any(|level|*level!=holders[0])).then_some(None);
        for level in any.into_iter().chain(levels.into_iter().map(Some)) {
            let measured=measured(people,runs,row,&|person|{let held=level_of(person);held>0&&level.is_none_or(|level|held==level)});
            row+=1;
            value.traits.push(TraitRow {name:def.name.clone(),title:def.title.clone(),family:def.family.name(),weight:def.weight,level,verdict:if measured.people<JUDGED {Verdict::TooFew} else {verdict(def.weight,&measured)},measured});
        }
    }
    for def in content.traits.iter().filter(|def|def.family==TraitFamily::Temperament) {
        for (third,from,to) in [("low",0,333),("middle",334,666),("high",667,1000)] {
            let measured=measured(people,runs,row,&|person|person.temperament.iter().any(|(axis,value)|*axis==def.id&&(from..=to).contains(value)));
            row+=1;
            value.temperament.push(AxisRow {name:def.name.clone(),title:def.title.clone(),third,measured});
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_content::TraitDef;

    fn person(run:usize,alive:bool,level:u8,traits:&[(u16,u8)],courage:i32)->Person {
        Person {run,alive,level,col:100,standing:None,traits:traits.iter().map(|&(kind,level)|(TraitId(kind),level)).collect(),temperament:vec![(TraitId(0),courage)]}
    }
    /// An axis, a gift, a flaw, a gift almost nobody holds and a gift a few hold.
    fn content()->Content {
        let mut content=Content::empty("worth");
        content.traits.push(TraitDef::axis(TraitId(0),"boldness"));
        for (id,name,family,weight) in [(1,"hardy",TraitFamily::Gift,2),(2,"clumsy",TraitFamily::Flaw,-1),(3,"rare",TraitFamily::Gift,1),(4,"thin",TraitFamily::Gift,1)] {
            content.traits.push(TraitDef {family,weight,..TraitDef::axis(TraitId(id),name)});
        }
        content
    }

    #[test]
    fn a_gift_whose_holders_die_and_a_flaw_whose_holders_thrive_are_flagged_and_noise_is_not() {
        let content=content();
        let mut everyone=Vec::new();
        for run in 0..6 {
            // In every run the hardy die and the clumsy out-level everyone, by the same margin.
            for _ in 0..4 {everyone.push(person(run,false,2,&[(1,1)],800));}
            for _ in 0..4 {everyone.push(person(run,true,6,&[(2,2)],500));}
            for _ in 0..5 {everyone.push(person(run,true,2,&[],200));}
            // One in each run holds the thin gift and dies of it; one in the batch holds the rare one.
            everyone.push(person(run,false,2,&[(4,1)],200));
            if run==0 {everyone.push(person(run,true,2,&[(3,1)],500));}
        }
        let value=measure(&content,&everyone,6,5);
        assert_eq!((value.runs,value.people),(6,85));
        assert_eq!(value.traits.iter().map(|row|(row.name.as_str(),row.level,row.measured.people,row.verdict)).collect::<Vec<_>>(),
            [("hardy",Some(1),24,Verdict::Liability),("clumsy",Some(2),24,Verdict::Advantage),("thin",Some(1),6,Verdict::TooFew)],"one level held is one row, a trait a handful do not hold has none, and a few holders are shown and not judged");
        assert_eq!(value.scarce,[("rare".to_owned(),1)]);
        let alive=value.traits[0].measured.of(Measure::Alive).unwrap();
        assert_eq!((alive.group,alive.rest,alive.difference),(0,901,-901));
        assert!(alive.below_noise()&&value.traits[2].measured.of(Measure::Alive).unwrap().below_noise(),"{alive:?}");
        let level=value.traits[1].measured.of(Measure::Level).unwrap();
        assert_eq!((level.group,level.rest,level.interval),(6000,2000,Some((4000,4000))),"an effect the same in every run has no spread");
        assert_eq!(value.traits[0].measured.of(Measure::Standing),None,"nobody was known to anybody");
        // The axis is read in thirds, each against the other two.
        assert_eq!(value.temperament.iter().map(|row|(row.third,row.measured.people)).collect::<Vec<_>>(),[("low",36),("middle",25),("high",24)]);
        assert!(value.temperament[2].measured.of(Measure::Alive).unwrap().below_noise());
    }

    #[test]
    fn an_effect_that_turns_from_run_to_run_is_within_noise_and_one_run_has_no_interval() {
        let content=content();
        let mut everyone=Vec::new();
        for run in 0..6 {
            for _ in 0..4 {everyone.push(person(run,run%2==0,2,&[(1,1)],500));}
            for _ in 0..6 {everyone.push(person(run,run%2==1,2,&[],500));}
        }
        let value=measure(&content,&everyone,6,5);
        let alive=value.traits[0].measured.of(Measure::Alive).unwrap();
        assert!(!alive.above_noise()&&!alive.below_noise(),"{alive:?}");
        assert_eq!(value.traits[0].verdict,Verdict::WithinNoise);
        // Both levels held make a row for any level as well.
        everyone[0].traits=vec![(TraitId(1),2)];
        assert_eq!(measure(&content,&everyone,6,5).traits.iter().map(|row|(row.level,row.measured.people)).collect::<Vec<_>>(),[(None,24),(Some(1),23)]);
        // One run has no other to vary against, however many hold the trait in it.
        let one:Vec<Person>=everyone.iter().map(|person|Person {run:0,..person.clone()}).collect();
        let alone=measure(&content,&one,1,5);
        assert_eq!((alone.traits[0].measured.people,alone.traits[0].measured.of(Measure::Alive).unwrap().interval,alone.traits[0].verdict),(24,None,Verdict::WithinNoise));
    }
}
