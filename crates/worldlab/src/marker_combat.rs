//! Cohesion and combat observations from complete passive traces and saved snapshots.

use super::Result;
use a2_base::fixed::mul_div;
use a2_base::ids::{EpisodeId,FightId,PlayerId};
use a2_protocol::{Action,Proposal};
use a2_sim::state::{CPhase,OStatus};
use a2_sim::tuning_trace::{EncounterOutcome,TuningEvent};
use a2_sim::World;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

const COHESION:&str="Cohesion";
const OUTINGS:&str="Outings and fights";
const BANDS:&str="Bands and promises";
const DEATH_COMPARISON:&str="Death rate per fight alone, against in a group, at the same level difference";
const COHESION_ROWS:&[&str]=&[
    "Field hours spent in a group of two or more",DEATH_COMPARISON,"Have at least one friend","Have no tie to anyone",
    "Friendships first made outside a tavern","Hold a soured tie","Of those with a home, sharing it",
    "Deaths that someone living counted a friend","In a party that has gone out together three times, or in a band",
    "Promises kept, of those that came due","Deaths laid to wrong information",
];
const OUTING_ROWS:&[&str]=&[
    "Outings that end at home","Outings turned back by choice","Outings wiped out",
    "Deaths per person per ordinary fight at an even level","Ordinary fights taken two or more levels above the fighter",
    "People who left a fight still going","The downed in a group who were brought back",
    "Group fights in which heart turned at least once","Fights that began with one side surprised",
    "Creatures seen first and left alone","Traps met that were spotted or disarmed","Deaths laid to traps",
    "Sustained farming of creatures that cannot hurt the farmer",
];
const BAND_ROWS:&[&str]=&[
    "Bands that are still together a week after founding","Death rate of the banded in the field, against the unbanded at the same level",
    "Dues paid, of dues owed","Bands whose store has been both put into and taken from",
    "Largest single reason for leaving a band, of all leavings","Commissions delivered inside their window",
    "Refusals whose top reason is a remembered broken promise",
];

// Lifetime dues and encounter counters retain their checked report range;
// the scaled comparison can fit after a product that exceeds i64.
fn reading(section:&str,marker:&str,day:u32,numerator:Option<u64>,denominator:Option<u64>,reason:Option<&str>)->Value {
    let observed=reason.is_none()&&numerator.is_some()&&denominator.is_some_and(|n|n>0);
    json!({"section":section,"marker":marker,"day":day,"status":if observed {"observed"}else{"unobserved"},
        "numerator":numerator,"denominator":denominator,
        "value_milli":if observed {Some(i64::try_from((i128::from(i64::try_from(numerator.unwrap()).expect("marker numerator fits"))*i128::from(1000)).div_euclid(i128::from(i64::try_from(denominator.unwrap()).expect("marker denominator fits")))).expect("combat rate fits"))}else{None},
        "reason":if observed {None}else{Some(reason.unwrap_or("zero denominator"))}})
}
fn share(section:&str,marker:&str,day:u32,count:u64,total:u64)->Value {reading(section,marker,day,Some(count),Some(total),None)}
fn missing(section:&str,marker:&str,day:u32,reason:&str)->Value {reading(section,marker,day,None,None,Some(reason))}
fn put(rows:&mut Vec<Value>,row:Value) {
    let at=rows.iter().position(|old|old["section"]==row["section"]&&old["marker"]==row["marker"]&&old["day"]==row["day"]);
    if let Some(at)=at {rows[at]=row;}else{rows.push(row);}
}

#[derive(Clone,Copy,Default)]
struct Counts {exposures:u64,deaths:u64}
#[derive(Clone,Copy,Default)]
struct Stratum {solo:Counts,group:Counts}

// Every observed danger difference receives the same weight on each side. Raw
// exposure mixtures must not make group safety appear better by choosing easier
// fights. Missing counterparts keep the comparison unobserved rather than silently
// dropping the hardest strata. Nine decimal places preserve rare observed deaths;
// a positive rate below that reporting precision is explicitly unobserved.
fn death_comparison(day:u32,strata:&BTreeMap<i32,Stratum>,coverage:Option<&str>)->Value {
    const RATE_SCALE:i64=1_000_000_000;
    let mut solo=0u64;let mut group=0u64;
    let mut reason=coverage;
    if reason.is_none()&&strata.is_empty() {reason=Some("no ordinary outside encounters");}
    let mut detail=Vec::new();
    for (&difference,stratum) in strata {
        let rates=[stratum.solo,stratum.group].map(|counts|{
            (counts.exposures>0).then(||u64::try_from(mul_div(i64::try_from(counts.deaths).expect("death count fits"),RATE_SCALE,i64::try_from(counts.exposures).expect("encounter count fits"))).expect("risk is nonnegative"))
        });
        if reason.is_none()&&rates.iter().any(Option::is_none) {reason=Some("level-difference stratum lacks solo or group exposure");}
        if reason.is_none()&&[stratum.solo,stratum.group].into_iter().zip(rates).any(|(counts,rate)|counts.deaths>0&&rate==Some(0)) {reason=Some("positive death risk is below reporting precision");}
        solo+=rates[0].unwrap_or(0);group+=rates[1].unwrap_or(0);
        detail.push(json!({"effective_danger_minus_starting_level":difference,
            "solo":{"exposures":stratum.solo.exposures,"deaths":stratum.solo.deaths,"risk_billionths":rates[0]},
            "group":{"exposures":stratum.group.exposures,"deaths":stratum.group.deaths,"risk_billionths":rates[1]}}));
    }
    let mut row=reading(COHESION,DEATH_COMPARISON,day,Some(solo),Some(group),reason);
    row["strata"]=json!(detail);
    row["details"]=json!({"method":"equal-weight direct standardization over all observed level-difference strata; ratio of standardized solo to group death risks",
        "cohort":"ordinary lethal encounters outside safe places; one exposure per player per fight; boss encounters and practice bouts excluded",
        "numerator_denominator_unit":"sum of stratum death risks in billionths; common stratum count cancels in the ratio",
        "zero_group_death_risk":"unobserved; no infinite or silently favorable ratio"});
    row
}

// Shared episode identities retain each person's actual interval. Segmenting at
// arrivals and departures avoids counting a survivor's solo tail as grouped work.
fn group_minutes(intervals:&[(u32,u32)])->(u64,u64) {
    let mut changes=BTreeMap::<u32,i64>::new();
    for &(start,end) in intervals {if end>start {*changes.entry(start).or_default()+=1;*changes.entry(end).or_default()-=1;}}
    let (mut previous,mut active,mut grouped,mut total)=(0u32,0i64,0u64,0u64);
    for (minute,change) in changes {
        let duration=u64::from(minute-previous)*u64::try_from(active).expect("active interval count is nonnegative");
        total+=duration;if active>=2 {grouped+=duration;}
        active+=change;assert!(active>=0,"episode intervals cannot depart before arrival");previous=minute;
    }
    assert_eq!(active,0,"episode intervals close");(grouped,total)
}

struct BandLifetime {id:u32,founded:u32,dissolved:Option<u32>}

// A band that dissolved after its first week survived that week even if nobody is
// a member now. Lifecycle dates answer this historical question; current rosters
// and the bounded band ledger do not. Bands too young to reach the anniversary
// remain outside the denominator, including at an early campaign completion.
fn band_survival(day:u32,through:u32,lifetimes:&[BandLifetime],coverage:Option<&str>)->Value {
    let (mut mature,mut together)=(0u64,0u64);
    let mut dates=Vec::new();
    for lifetime in lifetimes {
        let anniversary=u64::from(lifetime.founded)+7*u64::from(a2_base::time::MINUTES_PER_DAY);
        let eligible=anniversary<=u64::from(through);
        let survived=eligible.then(||lifetime.dissolved.is_none_or(|at|u64::from(at)>anniversary));
        if eligible {mature+=1;if survived==Some(true) {together+=1;}}
        dates.push(json!({"band_id":lifetime.id,"founded_minute":lifetime.founded,"anniversary_minute":anniversary,
            "dissolved_minute":lifetime.dissolved,"eligible":eligible,"together_at_anniversary":survived}));
    }
    let reason=coverage.or(if mature==0 {Some("no band has reached its first-week anniversary at this checkpoint")}else{None});
    let mut row=reading(BANDS,BAND_ROWS[0],day,Some(together),Some(mature),reason);
    row["dates"]=json!(dates);
    row["details"]=json!({"cohort":"bands whose seventh-day anniversary is at or before the actual checkpoint minute",
        "method":"survived means dissolution absent or strictly after the anniversary; current membership is not used",
        "source":"founding and dissolution receipts checked against retained lifecycle timestamps","through_minute":through});
    row
}

fn band_survival_from_world(world:&World,day:u32)->Result<Value> {
    let mut founded=BTreeMap::new();let mut dissolved=BTreeMap::new();
    for event in world.chronicle.iter().filter(|event|event.time<=world.time) {
        let name=world.content.chronicle_kinds[event.kind.index()].name.as_str();
        let dates=match name {"band-founded"=>&mut founded,"group-dissolved"=>&mut dissolved,_=>continue};
        let band=u32::try_from(event.value).map_err(|_|"band lifecycle receipt has a negative identity")?;
        if dates.insert(band,event.time.0).is_some() {return Err(format!("duplicate {name} receipt for band {band}").into());}
    }
    let mut lifetimes=Vec::new();let mut coverage=None;
    for band in &world.groups {
        match founded.get(&band.id.0) {
            Some(&at) if at==band.founded.0=>{},
            Some(_)=>return Err("band founding receipt disagrees with its retained timestamp".into()),
            None=>coverage=Some("band lifecycle receipts are incomplete"),
        }
        match (dissolved.get(&band.id.0).copied(),band.dissolved.map(|at|at.0)) {
            (Some(receipt),Some(retained)) if receipt==retained=>{},
            (Some(_),_)=>return Err("band dissolution receipt disagrees with its retained timestamp".into()),
            (None,Some(_))=>coverage=Some("band lifecycle receipts are incomplete"),
            (None,None)=>{},
        }
        lifetimes.push(BandLifetime {id:band.id.0,founded:band.founded.0,dissolved:band.dissolved.map(|at|at.0)});
    }
    Ok(band_survival(day,world.time.0,&lifetimes,coverage))
}

fn trace_rows(world:&World,events:&[TuningEvent],day:u32,coverage:Option<&str>,rows:&mut Vec<Value>)->Result<()> {
    let through=world.time.0;
    let mut strata=BTreeMap::<i32,Stratum>::new();let mut missing_danger=false;
    let mut rosters=BTreeMap::<FightId,(u16,u64)>::new();
    let mut seen=BTreeSet::<(FightId,PlayerId)>::new();
    let mut fighters=BTreeSet::new();let mut fled=BTreeSet::new();
    let (mut even_fights,mut even_deaths,mut ordinary,mut above)=(0u64,0u64,0u64,0u64);
    let mut episodes=BTreeMap::<EpisodeId,Vec<(u32,u32)>>::new();
    for event in events {
        match event {
            TuningEvent::Encounter {fight,time,player,starting_level,effective_danger,location,boss,party_size,nonlethal,actor_outcome,..}
                if time.0<=through&&!*nonlethal&&!world.content.locations[location.index()].safe=>{
                if !seen.insert((*fight,*player)) {return Err(format!("duplicate combat marker exposure for fight {} player {}",fight.0,player.0).into());}
                fighters.insert(*player);if *actor_outcome==EncounterOutcome::Fled {fled.insert(*player);}
                if boss.is_some() {continue;}
                ordinary+=1;
                if *party_size==0 {return Err("combat marker encounter has an empty party".into());}
                let roster=rosters.entry(*fight).or_insert((*party_size,0));
                if roster.0!=*party_size {return Err("combat marker fight has contradictory party sizes".into());}
                roster.1+=1;
                let Some(danger)=effective_danger else {missing_danger=true;continue;};
                let difference=*danger-i32::from(*starting_level);
                let stratum=strata.entry(difference).or_default();let counts=if *party_size==1 {&mut stratum.solo}else{&mut stratum.group};
                counts.exposures+=1;counts.deaths+=u64::from(*actor_outcome==EncounterOutcome::Dead);
                if difference==0 {even_fights+=1;even_deaths+=u64::from(*actor_outcome==EncounterOutcome::Dead);}
                if difference>=2 {above+=1;}
            },
            TuningEvent::Episode {episode,action,location,observed_from,end,..}
                if !world.content.locations[location.index()].safe&&matches!(action,Action::Hunt {..}|Action::Explore|Action::Forage {..}|Action::Travel {..})=>{
                episodes.entry(*episode).or_default().push((observed_from.0.min(through),end.0.min(through)));
            },
            _=>{},
        }
    }
    let reason=coverage.or(if missing_danger {Some("ordinary encounter is missing effective danger")}
        else if rosters.values().any(|&(expected,observed)|u64::from(expected)!=observed) {Some("ordinary fight lacks its complete actor roster")}
        else{None});
    let mut comparison=death_comparison(day,&strata,reason);comparison["minute"]=json!(through);put(rows,comparison);
    for (name,count,total) in [(OUTING_ROWS[3],even_deaths,even_fights),(OUTING_ROWS[4],above,ordinary)] {
        let mut row=reading(OUTINGS,name,day,Some(count),Some(total),reason);
        row["details"]=json!({"cohort":"ordinary lethal outside-safe actor-fight participations; boss fights and practice excluded","level_difference":"effective danger minus actor starting level"});put(rows,row);
    }
    put(rows,reading(OUTINGS,OUTING_ROWS[5],day,Some(fled.len() as u64),Some(fighters.len() as u64),coverage));
    let (mut grouped,mut total)=(0u64,0u64);
    for intervals in episodes.values() {let (group,all)=group_minutes(intervals);grouped+=group;total+=all;}
    let mut row=reading(COHESION,COHESION_ROWS[0],day,Some(grouped),Some(total),coverage);
    row["details"]=json!({"unit":"actor minutes; share is unchanged by conversion to hours","cohort":"hunting, exploring, foraging and travel episodes originating outside safe places; actual overlap within a shared episode"});put(rows,row);
    Ok(())
}

fn snapshot_rows(world:&World,day:u32,rows:&mut Vec<Value>)->Result<()> {
    let living:Vec<_>=world.players.iter().filter(|person|person.is_alive()).collect();
    let total=living.len() as u64;
    let friends=living.iter().filter(|person|person.relations.iter().any(|tie|tie.friend&&world.players[tie.to.index()].is_alive())).count();
    let untied=living.iter().filter(|person|!person.relations.iter().any(|tie|world.players[tie.to.index()].is_alive())).count();
    put(rows,share(COHESION,COHESION_ROWS[2],day,friends as u64,total));
    put(rows,share(COHESION,COHESION_ROWS[3],day,untied as u64,total));
    let housed:Vec<_>=living.iter().filter(|person|person.home.dwelling.is_some()).collect();
    let sharing=housed.iter().filter(|person|{
        world.dwellings[person.home.dwelling.unwrap().index()].tenants.iter().any(|other|*other!=person.id&&world.players[other.index()].is_alive())
    }).count();
    put(rows,share(COHESION,COHESION_ROWS[6],day,sharing as u64,housed.len() as u64));
    let grouped=living.iter().filter(|person|person.group.is_some()||person.party.is_some_and(|party|world.parties[party.index()].active&&world.parties[party.index()].hunts>=3)).count();
    let mut party=share(COHESION,COHESION_ROWS[8],day,grouped as u64,total);
    party["details"]=json!({"cohort":"living current band members or members of an active party with at least three completed hunting outings; party outing count is not an individual's attendance history"});put(rows,party);

    // Lifecycle receipts count fulfilled or broken obligations separately. Withdrawn
    // and void obligations never came due; proposed/refused invitations are excluded.
    let (mut kept,mut due)=(0u64,0u64);
    for promise in &world.standing.commitments {
        if promise.window.end>world.time {continue;}
        for obligation in &promise.obligations {
            if matches!(obligation.status,OStatus::Met|OStatus::Broken(_)) {due+=1;if obligation.status==OStatus::Met {kept+=1;}}
        }
    }
    let mut promises=share(COHESION,COHESION_ROWS[9],day,kept,due);
    promises["details"]=json!({"unit":"obligations with deadlines through the observation minute; fulfilled and broken counted, void and withdrawn excluded"});put(rows,promises);
    let outings=&world.outings;
    // Ending codes are exhaustive cumulative counts, including outings whose detailed
    // record was discarded. Non-wiped outings settle only after survivors leave them.
    put(rows,share(OUTINGS,OUTING_ROWS[0],day,u64::from(outings.ended-outings.endings[3]),u64::from(outings.ended)));
    put(rows,share(OUTINGS,OUTING_ROWS[1],day,u64::from(outings.endings[1]),u64::from(outings.ended)));
    put(rows,share(OUTINGS,OUTING_ROWS[2],day,u64::from(outings.endings[3]),u64::from(outings.ended)));
    let mut stored=BTreeSet::new();let mut taken=BTreeSet::new();let mut leaving=BTreeMap::<i32,u64>::new();
    let (mut dues_paid,mut dues_owed)=(0u64,0u64);
    let (mut deaths,mut trap_deaths)=(0u64,0u64);
    for event in world.chronicle.iter().filter(|event|event.time<=world.time) {
        let name=world.content.chronicle_kinds[event.kind.index()].name.as_str();
        match name {
            "group-stored"=>{stored.insert(event.value);},
            "group-taken"=>{taken.insert(event.value);},
            "group-left"=>{
                let reason=event.second.ok_or("group-left receipt lacks its typed reason")?;
                *leaving.entry(reason).or_default()+=1;
            },
            "group-dues"|"group-dues-broken"=>{
                let amount=u64::try_from(event.second.ok_or("dues receipt lacks its typed amount")?).map_err(|_|"dues receipt has a negative amount")?;
                dues_owed+=amount;if name=="group-dues" {dues_paid+=amount;}
            },
            "death"=>{
                deaths+=1;
                let trap=i32::try_from(world.content.monsters.len()+world.content.bosses.len()).expect("death cause discriminant fits");
                if event.value==trap {trap_deaths+=1;}
            },
            _=>{},
        }
    }
    let live_groups:BTreeSet<_>=world.groups.iter().filter(|group|group.dissolved.is_none()).map(|group|i32::try_from(group.id.0).expect("group identity fits receipt")).collect();
    put(rows,share(BANDS,BAND_ROWS[2],day,dues_paid,dues_owed));
    let mut store=share(BANDS,BAND_ROWS[3],day,stored.intersection(&taken).filter(|group|live_groups.contains(*group)).count() as u64,live_groups.len() as u64);
    store["details"]=json!({"cohort":"bands not dissolved at the snapshot; both store receipt kinds observed since founding"});put(rows,store);
    let mut leaves=share(BANDS,BAND_ROWS[4],day,leaving.values().copied().max().unwrap_or(0),leaving.values().sum());
    leaves["strata"]=json!(leaving.into_iter().map(|(reason,count)|json!({"reason":reason,"count":count})).collect::<Vec<_>>());put(rows,leaves);
    put(rows,share(OUTINGS,OUTING_ROWS[11],day,trap_deaths,deaths));
    put(rows,band_survival_from_world(world,day)?);
    let commissions:Vec<_>=world.standing.commitments.iter().filter(|promise|matches!(promise.proposal,Proposal::Commission {..})&&promise.window.end<=world.time&&matches!(promise.phase,CPhase::Open|CPhase::Closed)).collect();
    // A commission's ordered duties are handover, work, delivery and payment.
    // Making the output replaces its delivery duty's payload, but not that slot.
    let mut delivered=0u64;
    for promise in &commissions {
        if promise.obligations.len()!=4 {return Err("accepted commission has an invalid obligation sequence".into());}
        if promise.obligations[2].status==OStatus::Met {delivered+=1;}
    }
    let mut delivery=share(BANDS,BAND_ROWS[5],day,delivered,commissions.len() as u64);
    delivery["details"]=json!({"unit":"accepted commissions whose window has ended; fulfilled delivery obligations resolve only inside the commission window"});put(rows,delivery);
    Ok(())
}

pub(super) fn observe(context:&super::balance_markers::Context<'_>)->Result<Vec<Value>> {
    let mut rows=Vec::new();
    for day in [7,14,30] {
        for (section,names) in [(COHESION,COHESION_ROWS),(OUTINGS,OUTING_ROWS),(BANDS,BAND_ROWS)] {
            for name in names {
                rows.push(missing(section,name,day,"historical evidence or an exact cohort definition is unavailable"));
            }
        }
        let Some(world)=context.day(day) else {
            for row in rows.iter_mut().filter(|row|row["day"]==day) {row["reason"]=json!("no verified snapshot at the requested day");}
            continue;
        };
        snapshot_rows(world,day,&mut rows)?;
        if let Some(events)=context.events {
            let coverage=if context.trace_from_minute==Some(0) {None}else{Some("trace does not cover the cohort from the beginning")};
            trace_rows(world,events,day,coverage,&mut rows)?;
        }else{
            put(&mut rows,missing(COHESION,DEATH_COMPARISON,day,"passive encounter trace unavailable"));
        }
        for row in rows.iter_mut().filter(|row|row["day"]==day) {row["minute"]=json!(world.time.0);row["actual_day_milli"]=json!(mul_div(i64::from(world.time.0),1000,1440));}
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn band_longevity_day_seven_is_read_even_without_a_mature_band() {
        let lifetimes=[BandLifetime {id:0,founded:1,dissolved:None}];
        let row=band_survival(7,10080,&lifetimes,None);
        assert_eq!(row["section"],BANDS);assert_eq!(row["marker"],BAND_ROWS[0]);assert_eq!(row["day"],7);
        assert_eq!(row["status"],"unobserved");assert_eq!(row["denominator"],0);
        assert_eq!(row["reason"],"no band has reached its first-week anniversary at this checkpoint");
        assert!(row["value_milli"].is_null());
    }

    #[test]
    fn snapshot_reader_emits_the_day_seven_band_longevity_watch() {
        let content=crate::test_support::content();let mut world=World::new(content,&a2_battle::BattlePack::default(),1);
        world.time=a2_base::SimTime(10080);
        let before=world.hash();let mut rows=Vec::new();snapshot_rows(&world,7,&mut rows).unwrap();
        let row=rows.iter().find(|row|row["section"]==BANDS&&row["marker"]==BAND_ROWS[0]&&row["day"]==7).expect("day seven is a registered checkpoint even without a required band");
        assert_eq!(row["status"],"unobserved");assert_eq!(row["denominator"],0);
        assert_eq!(row["reason"],"no band has reached its first-week anniversary at this checkpoint");
        assert_eq!(world.hash(),before);
    }

    #[test]
    fn band_longevity_uses_anniversary_dates_instead_of_current_membership() {
        let lifetimes=[
            BandLifetime {id:0,founded:0,dissolved:Some(10081)},
            BandLifetime {id:1,founded:0,dissolved:Some(10080)},
            BandLifetime {id:2,founded:0,dissolved:Some(10079)},
            BandLifetime {id:3,founded:20000,dissolved:None},
        ];
        let row=band_survival(14,20160,&lifetimes,None);
        assert_eq!(row["status"],"observed");assert_eq!(row["numerator"],1);assert_eq!(row["denominator"],3);
        assert_eq!(row["value_milli"],333);
        assert_eq!(row["dates"][0]["together_at_anniversary"],true);
        assert_eq!(row["dates"][3]["eligible"],false);
        assert!(row["dates"][3]["together_at_anniversary"].is_null());
    }

    #[test]
    fn missing_band_lifecycle_receipts_do_not_become_a_longevity_rate() {
        let lifetimes=[BandLifetime {id:0,founded:0,dissolved:None}];
        let row=band_survival(7,10080,&lifetimes,Some("band lifecycle receipts are incomplete"));
        assert_eq!(row["status"],"unobserved");assert_eq!(row["reason"],"band lifecycle receipts are incomplete");
        assert!(row["value_milli"].is_null());
    }

    #[test]
    fn matched_risk_comparison_keeps_equal_weights_when_exposure_mix_differs() {
        let strata=BTreeMap::from([
            (0,Stratum {solo:Counts {exposures:10,deaths:2},group:Counts {exposures:100,deaths:10}}),
            (2,Stratum {solo:Counts {exposures:100,deaths:40},group:Counts {exposures:10,deaths:2}}),
        ]);
        let row=death_comparison(7,&strata,None);
        assert_eq!(row["status"],"observed");
        assert_eq!(row["value_milli"],2000);
        assert_eq!(row["strata"][0]["solo"]["exposures"],10);
        assert_eq!(row["strata"][1]["group"]["deaths"],2);
    }

    #[test]
    fn unmatched_risk_stratum_cannot_produce_a_pooled_comparison() {
        let strata=BTreeMap::from([(0,Stratum {solo:Counts {exposures:10,deaths:2},group:Counts::default()})]);
        let row=death_comparison(7,&strata,None);
        assert_eq!(row["status"],"unobserved");
        assert!(row["value_milli"].is_null());
        assert_eq!(row["strata"][0]["group"]["exposures"],0);
    }

    #[test]
    fn zero_group_deaths_and_missing_trace_are_not_numeric_successes() {
        let strata=BTreeMap::from([(0,Stratum {solo:Counts {exposures:10,deaths:2},group:Counts {exposures:10,deaths:0}})]);
        let row=death_comparison(7,&strata,None);
        assert_eq!(row["status"],"unobserved");
        assert_eq!(row["denominator"],0);
        assert!(row["value_milli"].is_null());
        let row=death_comparison(7,&strata,Some("trace starts after the cohort window"));
        assert_eq!(row["reason"],"trace starts after the cohort window");
    }

    #[test]
    fn group_hours_change_when_an_actor_leaves_the_shared_episode() {
        assert_eq!(group_minutes(&[(0,60),(0,30)]),(60,90));
        assert_eq!(group_minutes(&[(0,60)]),(0,60));
    }

    fn encounter(fight:u32,player:u32,party_size:u16,died:bool,location:a2_base::ids::LocationId)->TuningEvent {
        TuningEvent::Encounter {fight:FightId(fight),episode:None,index:0,time:a2_base::SimTime(60),player:PlayerId(player),starting_level:3,
            effective_danger:Some(3),monster:Some(a2_base::ids::MonsterId(0)),count:1,location,boss:None,party_size,nonlethal:false,
            result:if died&&party_size==1 {a2_sim::bridge::FightResult::Defeated}else{a2_sim::bridge::FightResult::Won},
            actor_outcome:if died {EncounterOutcome::Dead}else{EncounterOutcome::Active},xp:0,col:0,new_wounds:Vec::new(),combat_ticks:1}
    }

    #[test]
    fn complete_encounter_cohort_excludes_boss_practice_safe_and_future_fights() {
        let content=crate::test_support::content();let mut world=World::new(content,&a2_battle::BattlePack::default(),1);
        world.time=a2_base::SimTime(100);
        let field=world.content.locations.iter().find(|place|!place.safe).unwrap().id;
        let town=world.content.locations.iter().find(|place|place.safe).unwrap().id;
        let mut events=vec![encounter(0,0,1,true,field),encounter(1,1,1,false,field),encounter(2,2,2,true,field),encounter(2,3,2,false,field)];
        events.extend([encounter(3,4,2,false,field),encounter(3,5,2,false,field)]);
        let mut boss=encounter(4,0,1,true,field);if let TuningEvent::Encounter {boss:held,..}=&mut boss {*held=Some(a2_base::ids::BossId(0));}events.push(boss);
        let mut practice=encounter(5,0,1,true,field);if let TuningEvent::Encounter {nonlethal,..}=&mut practice {*nonlethal=true;}events.push(practice);
        events.push(encounter(6,0,1,true,town));
        let mut future=encounter(7,0,1,true,field);if let TuningEvent::Encounter {time,..}=&mut future {*time=a2_base::SimTime(101);}events.push(future);
        let before=world.hash();let mut rows=Vec::new();trace_rows(&world,&events,7,None,&mut rows).unwrap();
        let row=rows.iter().find(|row|row["marker"]==DEATH_COMPARISON).unwrap();
        assert_eq!(row["status"],"observed");assert_eq!(row["value_milli"],2000);
        assert_eq!(row["strata"][0]["solo"]["exposures"],2);assert_eq!(row["strata"][0]["group"]["exposures"],4);
        assert_eq!(world.hash(),before);
        events.remove(5);let mut rows=Vec::new();trace_rows(&world,&events,7,None,&mut rows).unwrap();
        let row=rows.iter().find(|row|row["marker"]==DEATH_COMPARISON).unwrap();
        assert_eq!(row["status"],"unobserved");assert_eq!(row["reason"],"ordinary fight lacks its complete actor roster");
    }
}

#[cfg(test)]
mod numeric_boundary_tests {
    use super::*;
    #[test]
    fn full_lifetime_dues_counters_retain_their_share() {
        let maximum=i64::MAX as u64;
        let row=reading("bands","dues",7,Some(maximum),Some(maximum),None);
        assert_eq!(row["value_milli"],1000);
        assert_eq!(row["denominator"],maximum);
    }

}
