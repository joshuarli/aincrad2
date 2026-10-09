//! What medicine would have a person do now: stop a bleed before anything else, dress
//! what is open, see to an infection where it can be ended, and for whoever has made
//! tending people their trade, keep a practice and go after what the shelf is made from.
//! All of it from what they carry, what they can see of the people with them, what they
//! believe of the medics about, and what the place they stand in offers.

use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_content::runtime::{CareerName, FactName, SkillName, VerbName};
use a2_content::{CarePlace, Content, Origin, RemedyKind};
use a2_protocol::{Act, Action, Care, CareQuote, Hurt};
use super::Candidate;
use crate::agent::actions::{group_follower, leads_company, uncommitted_col};
use crate::agent::routes::{risk, route, safe_town};
use crate::agent::{belief, Deliberation};

fn is_medic(view:&Deliberation,content:&Content)->bool {view.mind.career.is_some()&&view.mind.career==content.runtime.career(CareerName::Medic)}
/// The points of the best thing this person carries to dress a wound with.
fn kit_points(view:&Deliberation,content:&Content)->i32 {
    view.me.larder.pantry.iter().filter_map(|held|content.medicine.kit_points(held.kind,held.grade)).max().unwrap_or(0)
}
/// How good a dressing their own hand would make where they stand, with `kit` points of
/// something to do it with. Their company may have a better hand, and then it comes out better.
fn own_quality(view:&Deliberation,content:&Content,kit:i32)->u8 {
    let place=if !content.locations[view.me.location.index()].safe {CarePlace::Road} else if view.me.medicine.practice==Some(view.me.location) {CarePlace::Practice} else {CarePlace::Town};
    content.medicine.quality(view.me.medicine.hand,kit,place)
}
/// What is plain of their own state, as they would see it of anyone.
fn own_hurt(view:&Deliberation,content:&Content)->Hurt {
    let rules=&content.medicine;
    let open=||view.me.injuries.iter().filter(|wound|wound.open);
    Hurt {bleeding:rules.bleeding_out.is_some_and(|condition|view.me.conditions.iter().any(|held|held.kind==condition)),open:u8::try_from(open().count()).unwrap_or(u8::MAX),dressing:open().map(|wound|wound.dressing).min().unwrap_or(0),
        unset:view.me.injuries.iter().any(|wound|wound.needs_treatment&&!wound.treated&&!wound.permanent),infection:view.me.conditions.iter().find_map(|held|rules.stage(held.kind)).map_or(0,|stage|u8::try_from(stage+1).expect("stages fit"))}
}
/// What a visit that does all `hurt` asks would cost at `quote`, where the care is of
/// `quality`, and whether it would end the infection: a town's healer ends any, a medic
/// what their work is good enough for.
fn visit(content:&Content,quote:&CareQuote,quality:u8,hurt:Hurt,town:bool)->(u32,bool) {
    let stage=usize::from(hurt.infection).checked_sub(1);
    let ends=stage.is_some_and(|stage|town||content.medicine.cures_at.get(stage).is_some_and(|needed|quality>=*needed));
    (quote.visit+if hurt.bleeding {quote.staunch} else {0}+stage.filter(|_|ends).and_then(|stage|quote.cures.get(stage)).copied().unwrap_or(0),ends)
}
/// The quoted fee of a selected course, using the same patient and claimed quality
/// that admitted it. Passing purchases must leave this payment available.
pub(super) fn fee(view:&Deliberation,content:&Content,patient:PlayerId,care:Care)->u32 {
    if care==Care::Own {return 0;}
    let hurt=if patient==view.me.id {own_hurt(view,content)} else {view.here.players.iter().find(|person|person.player==patient).expect("selected treatment requires a visible patient").hurt};
    match care {
        Care::Own=>0,
        Care::Town=>{
            let quote=view.here.life.care.healer.as_ref().expect("selected town care requires its public quote");
            visit(content,quote,quote.quality,hurt,true).0
        },
        Care::Medic {medic}=>{
            let practice=view.here.life.care.practices.iter().find(|practice|practice.medic==medic).expect("selected practitioner requires their public quote");
            visit(content,&practice.quote,believed_quality(view,content,medic),hurt,false).0
        },
    }
}

/// How good they believe a medic's work at their practice to be: by what they have
/// heard of the hand, or the least a practice asks where they have heard nothing, with
/// the best kit there is.
fn believed_quality(view:&Deliberation,content:&Content,medic:PlayerId)->u8 {
    let rules=&content.medicine;
    let heard=content.runtime.skill(SkillName::FirstAid).and_then(|skill|belief(view,content,FactName::PlayerSkill,medic.0,u32::from(skill.0)));
    let level=heard.map_or(rules.practice_level.max(1),|held|u8::try_from((1+mul_div(i64::from(held.value.max(0)),1,i64::from(content.apothecary.aid_step.max(1)))).min(5)).expect("at most five"));
    let kit=rules.dressings.iter().map(|kit|i32::from(kit.points)).max().unwrap_or(0);
    rules.quality(level,kit,CarePlace::Practice)
}
/// Whose hands to put a patient in, here and now. Their own company's if that ends what
/// must be ended and leaves the wounds dressed as well as `wanted`; failing that the
/// cheapest care for pay that does and can be afforded; failing that their own
/// company's again if it helps at all. `kit` is what they have to dress with.
fn choose_care(view:&Deliberation,content:&Content,hurt:Hurt,wanted:u8,kit:i32)->Option<Care> {
    let rules=&content.medicine;
    let own=own_quality(view,content,kit);
    let stage=usize::from(hurt.infection).checked_sub(1);
    let own_ends=stage.is_none_or(|stage|rules.cures_at.get(stage).is_some_and(|needed|own>=*needed));
    let own_helps=hurt.bleeding||hurt.unset||hurt.open>0&&hurt.dressing<own||stage.is_some()&&own_ends;
    let left=if hurt.open>0 {hurt.dressing.max(own)} else {u8::MAX};
    if own_helps&&own_ends&&left>=wanted {view.note(crate::instrumentation::Stage::TreatmentAvailable,None,Ok(()));return Some(Care::Own);}
    // A life is paid for out of everything; a better dressing only out of what is to spare.
    let grave=hurt.bleeding||stage.is_some();
    let purse=if grave {view.me.col} else {uncommitted_col(view)};
    let better=|quality:u8|hurt.open>0&&quality>=wanted&&quality>left;
    let care=&view.here.life.care;
    let mut offers:Vec<(u32,u8,u32,Care)>=Vec::new();
    for practice in &care.practices {
        let quality=believed_quality(view,content,practice.medic);
        let (fee,ends)=visit(content,&practice.quote,quality,hurt,false);
        if view.gate(crate::instrumentation::Stage::TreatmentQuality,None,(stage.is_none()||ends)&&(grave||better(quality)),crate::instrumentation::Reason::InsufficientQuality) {offers.push((fee,0,practice.medic.0,Care::Medic {medic:practice.medic}));}
    }
    if let Some(quote)=&care.healer {
        let (fee,_)=visit(content,quote,quote.quality,hurt,true);
        if view.gate(crate::instrumentation::Stage::TreatmentQuality,None,grave||better(quote.quality),crate::instrumentation::Reason::InsufficientQuality) {offers.push((fee,1,0,Care::Town));}
    }
    let selected=offers.into_iter().filter(|(fee,..)|view.gate(crate::instrumentation::Stage::TreatmentCandidate,None,*fee<=purse,crate::instrumentation::Reason::InsufficientCol)).min_by_key(|(fee,order,medic,_)|(*fee,std::cmp::Reverse(view.relationships.with(PlayerId(*medic)).map_or(0,|tie|i32::from(tie.reliability[2])+i32::from(tie.affinity))),*order,*medic)).map(|(_,_,_,care)|care).or(own_helps.then_some(Care::Own));
    view.note(crate::instrumentation::Stage::TreatmentAvailable,None,if selected.is_some() {Ok(())}else{Err(crate::instrumentation::Reason::NoCare)});
    selected
}
/// The dressing a wound should have: as good as a town's healer would leave it for
/// anything serious, and one short of that for a scratch.
fn wanted(content:&Content,severe:bool)->u8 {if severe {content.medicine.town_quality} else {content.medicine.town_quality.saturating_sub(1)}.max(1)}
/// The best thing to dress a wound with that a shop here sells and they can pay for out
/// of what is to spare, if it is better than what they carry: who sells it, what it is
/// and the points it adds.
fn kit_for_sale(view:&Deliberation,content:&Content,held:i32)->Option<(VendorId,ItemKindId,i32)> {
    let spare=uncommitted_col(view);
    if view.me.pack.used>=view.me.pack.places {return None;}
    view.here.vendors.iter().flat_map(|vendor|vendor.stock.iter().map(move |quote|(vendor.vendor,quote)))
        .filter_map(|(vendor,quote)|content.medicine.kit_points(quote.kind,a2_content::making::PLAIN).filter(|points|*points>held&&quote.buy_price<=spare).map(|points|(points,std::cmp::Reverse(quote.buy_price),std::cmp::Reverse(quote.kind),vendor)))
        .max().map(|(points,_,kind,vendor)|(vendor,kind.0,points))
}

/// A closed serious injury needs a first supporting course only when the patient's
/// own prognosis or an available practitioner's service quote promises real benefit.
/// Paid support preserves tonight's bed and meals; immediate bleeding and infection
/// remain the separate urgent-care path that can spend everything.
fn closed_support(view:&Deliberation,content:&Content,acts:&[Act])->Option<Care> {
    let now=crate::agent::now(view);
    let pending=|wound:&&a2_protocol::InjuryStatus|!wound.permanent&&!wound.treated&&wound.severity>=2&&!wound.open&&wound.mends.is_some_and(|mends|mends>now);
    let mut wounds=view.me.injuries.iter().filter(pending).peekable();
    if wounds.peek().is_none() {return None;}
    let hurt=own_hurt(view,content);
    if hurt.bleeding||hurt.infection>0 {return None;}
    view.note(crate::instrumentation::Stage::TreatmentNeeded,None,Ok(()));
    if wounds.any(|wound|wound.support_until.zip(wound.mends).is_some_and(|(support,mends)|support<mends)) {return Some(Care::Own);}
    let means=super::means(view,content);
    let spent:u64=acts.iter().map(|act|super::cost(view,act)).sum();
    let purse=u64::from(means.free).saturating_sub(spent).saturating_sub(u64::from(means.board)+u64::from(means.bed));
    view.here.life.care.practices.iter().filter(|practice|practice.supports_closed_wound)
        .filter(|practice|view.gate(crate::instrumentation::Stage::TreatmentCandidate,None,u64::from(practice.quote.visit)<=purse,crate::instrumentation::Reason::InsufficientCol))
        .min_by_key(|practice|(practice.quote.visit,practice.medic)).map(|practice|Care::Medic {medic:practice.medic})
}

/// What cannot wait for the plan. Whoever decides for themself, or for a company, sees
/// first to whoever among them is bleeding out, then to an infection, then to what is
/// open or wants setting; and heads for a town when an infection is past what they can
/// end where they stand. In a town a kit is bought first if one would be of use.
/// Nothing is tried again that has just been refused.
pub(in crate::agent) fn urgent(view:&Deliberation,content:&Content,acts:&mut Vec<Act>)->Option<Action> {
    let rules=&content.medicine;
    if !rules.on()||!view.me.alive {return None;}
    let me=own_hurt(view,content);
    let needs=me.bleeding||me.open>0||me.unset||me.infection>0;
    if needs {view.note(crate::instrumentation::Stage::TreatmentNeeded,None,Ok(()));}
    if group_follower(view)||!view.failures.is_empty() {
        if needs {view.note(crate::instrumentation::Stage::TreatmentAvailable,None,Err(if group_follower(view) {crate::instrumentation::Reason::Follower}else{crate::instrumentation::Reason::Busy}));}return None;
    }
    let company=view.me.party.as_ref().filter(|party|!party.suspended&&party.leader==view.me.id).map(|party|party.members.as_slice()).unwrap_or(&[]);
    let selfless=super::super::renown::nature(view,content,a2_content::runtime::TraitName::Selfless);
    let with_me=||view.here.players.iter().filter(|other|company.contains(&other.player)||selfless
        ||view.me.raid.as_ref().is_some_and(|raid|raid.members.contains(&other.player)));
    let treat=|patient:PlayerId,care:Care|Some(Action::Treat {patient,care});
    // A bleed first: theirs, then a companion's. There is no time to shop for it.
    let carried=kit_points(view,content);
    if me.bleeding {return treat(view.me.id,choose_care(view,content,me,0,carried).unwrap_or(Care::Own));}
    if let Some(other)=with_me().filter(|other|other.hurt.bleeding).min_by_key(|other|(std::cmp::Reverse(other.hurt.open),std::cmp::Reverse(view.relationships.with(other.player).map_or(0,|tie|tie.affinity)),other.player)) {return treat(other.player,choose_care(view,content,other.hurt,0,carried).unwrap_or(Care::Own));}
    let mut sick:Vec<(PlayerId,Hurt)>=std::iter::once((view.me.id,me)).chain(with_me().map(|other|(other.player,other.hurt))).filter(|(_,hurt)|hurt.infection>0).collect();
    sick.sort_by_key(|(player,hurt)|(std::cmp::Reverse(hurt.infection),*player));
    let severe=view.me.injuries.iter().any(|wound|wound.open&&wound.severity>=2);
    let needs=|hurt:Hurt,wanted:u8,own:u8|hurt.unset||hurt.open>0&&(hurt.dressing<wanted||hurt.dressing<own);
    // With something to tend and a shop that sells better to tend it with than is carried, that is bought first.
    let tending=!sick.is_empty()||needs(me,wanted(content,severe),0)||with_me().any(|other|other.hurt.open>0&&other.hurt.dressing<rules.town_quality);
    let bought=kit_for_sale(view,content,carried).filter(|_|tending&&acts.len()<a2_protocol::MAX_ACTS_PER_TURN);
    let kit=bought.map_or(carried,|(_,_,points)|points);
    let own=own_quality(view,content,kit);
    let buy=|acts:&mut Vec<Act>|if let Some((vendor,item,_))=bought {acts.push(Act::Buy {vendor,item,qty:1});};
    // An infection: a poultice in passing while it is only inflamed, or whoever can end it.
    let poultice=view.me.larder.pantry.iter().filter(|held|content.remedy_kind(held.kind)==Some(RemedyKind::Poultice)).min_by_key(|held|(held.grade,held.kind));
    for &(patient,hurt) in &sick {
        if hurt.infection<=rules.poultice_cures && let Some(held)=poultice {
            acts.push(Act::Use {kind:held.kind,grade:held.grade,on:(patient!=view.me.id).then_some(patient)});
            return None;
        }
        let stage=usize::from(hurt.infection)-1;
        let own_ends=rules.cures_at.get(stage).is_some_and(|needed|own>=*needed);
        if !own_ends {view.note(crate::instrumentation::Stage::TreatmentQuality,None,Err(crate::instrumentation::Reason::InsufficientQuality));}
        if let Some(care)=choose_care(view,content,hurt,0,kit).filter(|care|*care!=Care::Own||own_ends) {
            if care==Care::Own {buy(acts);}
            return treat(patient,care);
        }
        // Their own last stage in a limb, with nobody here who can end it: their own hands take the limb off.
        if patient==view.me.id&&usize::from(hurt.infection)==rules.stages.len()&&view.me.injuries.iter().any(|wound|wound.infected&&wound.severable) {return treat(patient,Care::Own);}
    }
    // What nobody here can end is taken to a town, where a healer can.
    if !sick.is_empty()&&!content.healer_at(view.me.location) && let Some((to,_))=safe_town(view,content,false).filter(|town|*town!=view.me.location).and_then(|town|route(view,content,town)) {
        return Some(Action::Travel {to});
    }
    if let Some(care)=closed_support(view,content,acts) {return treat(view.me.id,care);}
    // What is open or wants setting: theirs, then a companion's.
    let asked=wanted(content,severe);
    if needs(me,asked,own) && let Some(care)=choose_care(view,content,me,asked,kit) {
        if care==Care::Own {buy(acts);}
        return treat(view.me.id,care);
    }
    let patient=with_me().filter(|other|other.hurt.unset||other.hurt.open>0&&other.hurt.dressing<own).min_by_key(|other|other.player)?;
    buy(acts);
    treat(patient.player,Care::Own)
}

/// The herbs and the like a person carries: what is foraged somewhere.
fn foraged(content:&Content,kind:ItemKindId)->bool {content.ingredients.iter().any(|ingredient|ingredient.item==kind&&matches!(ingredient.from,Origin::Forage(_)))}
fn herbs(view:&Deliberation,content:&Content)->u32 {view.me.larder.pantry.iter().filter(|held|foraged(content,held.kind)).map(|held|u32::from(held.qty)).sum()}
/// The nearest place they know where something grows and that is not beyond them.
fn forage_zone(view:&Deliberation,content:&Content)->Option<LocationId> {
    let mut places:Vec<LocationId>=content.ingredients.iter().filter_map(|ingredient|match ingredient.from {Origin::Forage(place)=>Some(place),_=>None}).collect();
    places.sort();places.dedup();
    places.into_iter().filter(|place|{let def=&content.locations[place.index()];!def.safe&&def.kind==a2_content::LocationKind::Field&&!content.is_retired(*place)&&risk(view,content,*place)<=0})
        .filter_map(|place|if place==view.me.location {Some((0,place))} else {route(view,content,place).map(|(_,minutes)|(minutes,place))}).min().map(|(_,place)|place)
}

pub(super) fn candidates(view:&Deliberation,content:&Content)->Vec<Candidate> {
    let rules=&content.medicine;
    if !rules.on()||!view.me.alive {return Vec::new();}
    let here=view.me.location;
    let place=&content.locations[here.index()];
    let medic=is_medic(view,content);
    let mut offered=Vec::new();
    // A follower cannot stop to treat anyone; what is only inflamed they draw with a poultice in passing.
    let infection=own_hurt(view,content).infection;
    if group_follower(view)&&infection>0&&infection<=rules.poultice_cures
        && let Some(held)=view.me.larder.pantry.iter().filter(|held|content.remedy_kind(held.kind)==Some(RemedyKind::Poultice)).min_by_key(|held|(held.grade,held.kind)) {
        offered.push(Candidate {score:content.agent_scoring.poultice_priority,acts:vec![Act::Use {kind:held.kind,grade:held.grade,on:None}],action:None});
    }
    // A medic keeps a practice where they are at home, or where they stand if they keep none.
    let town=place.safe&&matches!(place.kind,a2_content::LocationKind::Town|a2_content::LocationKind::Village);
    let at_home=view.me.home.as_deref().is_some_and(|home|content.dwellings[home.dwelling.index()].location==here);
    if medic&&town&&view.me.medicine.hand>=rules.practice_level.max(1)&&view.me.medicine.practice!=Some(here)&&(view.me.medicine.practice.is_none()||at_home) {
        offered.push(Candidate {score:content.agent_scoring.open_medic_practice_priority,acts:vec![Act::Practise {open:true}],action:None});
    }
    if rules.forage_per_hour==0||group_follower(view)||leads_company(view)||view.me.raid.is_some() {return offered;}
    // What the shelf is made from. Whoever has first aid picks what grows where they
    // already are; a medic goes out for it, and sells in town what they brought back.
    let aid=view.me.medicine.hand>0;
    let want=u32::from(content.apothecary.shelf_stock)*if medic {u32::from(content.agent_scoring.medic_herb_stock_multiple)} else {1};
    let held=herbs(view,content);
    let room=view.me.pack.used<view.me.pack.places;
    let fit=mul_div(i64::from(view.me.hp),1000,i64::from(view.me.hp_max.max(1)))>=i64::from(content.apothecary.drink_below)&&view.me.fatigue<content.household.bedtime_fatigue.max(1);
    let longest=content.runtime.verb(VerbName::Forage).map_or(content.tuning.max_episode_minutes,|verb|content.verbs[verb.index()].max_minutes.min(content.tuning.max_episode_minutes));
    let hours=u8::try_from(mul_div(i64::from(longest),1,60).clamp(1,6)).expect("clamped");
    if (medic||aid)&&!place.safe&&room&&fit&&held<want&&forage_zone(view,content)==Some(here) {
        offered.push(Candidate {score:content.agent_scoring.forage_herbs_priority,acts:Vec::new(),action:Some(Action::Forage {hours})});
    } else if medic&&room&&fit&&u64::from(held)*1000<u64::from(want)*u64::from(content.agent_scoring.herb_refill_share) && let Some((to,_))=forage_zone(view,content).filter(|zone|*zone!=here).and_then(|zone|route(view,content,zone)) {
        offered.push(Candidate {score:content.agent_scoring.forage_herbs_priority,acts:Vec::new(),action:Some(Action::Travel {to})});
    } else if medic&&!place.safe&&held>=want && let Some((to,_))=safe_town(view,content,false).filter(|town|*town!=here).and_then(|town|route(view,content,town)) {
        offered.push(Candidate {score:content.agent_scoring.forage_herbs_priority,acts:Vec::new(),action:Some(Action::Travel {to})});
    }
    // Back in a town with a full bag, a medic sells it over the counter.
    if medic&&place.safe&&held>=want && let Some(vendor)=view.here.vendors.iter().map(|vendor|vendor.vendor).min() {
        let mut kinds:Vec<(ItemKindId,u32)>=Vec::new();
        for stack in view.me.larder.pantry.iter().filter(|stack|foraged(content,stack.kind)) {
            match kinds.iter_mut().find(|(kind,_)|*kind==stack.kind) {Some(entry)=>entry.1+=u32::from(stack.qty),None=>kinds.push((stack.kind,u32::from(stack.qty)))}
        }
        let acts:Vec<Act>=kinds.into_iter().take(usize::from(content.agent_scoring.herb_sale_lots)).map(|(item,qty)|Act::Sell {vendor,item,qty:u16::try_from(qty).unwrap_or(u16::MAX)}).collect();
        if !acts.is_empty() {offered.push(Candidate {score:content.agent_scoring.sell_herbs_priority,acts,action:None});}
    }
    offered
}

#[cfg(test)]
mod diagnostic_tests {
    use super::*;
    use crate::instrumentation::{DecisionTallies,Tallies,Stage,Reason as R};
    use crate::agent::fixtures::{pack,subjective,view};
    #[test]
    fn packed_herb_lot_limit_changes_the_emitted_sale_batch() {
        let mut content=pack();content.careers[1].name="medic".into();
        content.medicine.quality_step=1;content.medicine.forage_per_hour=1;
        let mut actor=view();actor.mind.career=Some(CareerId(1));
        actor.here.vendors.push(a2_protocol::VendorStatus {vendor:VendorId(0),stock:Vec::new(),buyback:Vec::new(),services:Vec::new()});
        for raw in 0..5 {
            let kind=ItemKindId(raw);
            content.items.push(a2_content::ItemKindDef {id:kind,name:format!("herb-{raw}"),kind:a2_content::ItemKind::Ingredient,rarity:a2_content::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:4,sell_price:1,weapon_type:None,armor_slot:None});
            content.ingredients.push(a2_content::IngredientDef {item:kind,group:a2_content::FoodGroup::Greens,from:Origin::Forage(LocationId(1)),raw_risk:None});
            actor.me.larder.pantry.push(a2_protocol::Graded {kind,grade:2,qty:1});
        }
        for (limit, expected) in [(4,4),(1,1),(0,0)] {
            content.agent_scoring.herb_sale_lots=limit;
            let held=subjective(&actor,&mut content);
            let sales=candidates(&Deliberation::new(&held,&content),&content).into_iter().flat_map(|candidate|candidate.acts).filter(|act|matches!(act,Act::Sell {..})).count();
            assert_eq!(sales,expected);
        }
    }

    #[test]
    fn treatment_diagnostics_name_care_that_is_too_dear_and_choose_it_when_affordable() {
        let mut content=pack();content.medicine.cures_at=vec![2,3,4];
        let mut actor=view();actor.here.life.care.healer=Some(CareQuote {quality:5,visit:100,staunch:0,cures:vec![0,0,500]});
        let sick=Hurt {infection:3,..Hurt::default()};
        for (col,expected) in [(599,None),(600,Some(Care::Town))] {
            actor.me.col=col;let seen=subjective(&actor,&mut content);let mut local=DecisionTallies::default();
            let care=choose_care(&Deliberation::counted(&seen,&content,Some(&local)),&content,sick,0,0);assert_eq!(care,expected);
            let mut tallies=Tallies::new(0);tallies.merge(&mut local);let counted=tallies.count(Stage::TreatmentCandidate);assert_eq!(counted.attempts,1);
            if expected.is_none() {assert_eq!(counted.refused(R::InsufficientCol),1);assert_eq!(tallies.count(Stage::TreatmentAvailable).refused(R::NoCare),1);}else{assert!(counted.passed>0);}
        }
    }
    #[test]
    fn economy_closed_support_uses_a_real_self_or_practitioner_quote() {
        use a2_base::SimTime;
        use a2_protocol::{InjuryStatus,PracticeQuote};
        let mut content=pack();
        let mut actor=view();actor.me.col=100;
        actor.me.injuries.push(InjuryStatus {part:1,part_name:"ankle".into(),wound:Some("sprain".into()),severity:2,permanent:false,needs_treatment:false,treated:false,open:false,dressing:0,infected:false,severable:false,prosthetic:None,limb:None,mends:Some(SimTime(5000)),support_until:None});
        actor.here.life.care.practices=vec![PracticeQuote {medic:PlayerId(7),supports_closed_wound:true,quote:CareQuote {visit:40,staunch:0,cures:Vec::new(),quality:0}}];
        let offered=|actor:&a2_protocol::Observation,content:&mut Content|closed_support(&Deliberation::new(&subjective(actor,content),content),content,&[]);
        assert_eq!(offered(&actor,&mut content),Some(Care::Medic {medic:PlayerId(7)}),"an untrained patient can buy the doctor's advertised beneficial course without guessing their skill");
        actor.here.life.care.practices[0].supports_closed_wound=false;
        assert_eq!(offered(&actor,&mut content),None,"a presence or a remembered medic does not establish a useful course");
        actor.me.injuries[0].support_until=Some(SimTime(4000));
        assert_eq!(offered(&actor,&mut content),Some(Care::Own));
        actor.me.injuries[0].treated=true;
        assert_eq!(offered(&actor,&mut content),None,"a treated sprain needs recovery instead of another course");
    }

    #[test]
    fn economy_paid_closed_support_keeps_tonights_bed_and_meals() {
        use a2_base::SimTime;
        use a2_protocol::{InjuryStatus,PracticeQuote,VendorStatus,VendorStock};
        let mut content=pack();content.locations[0].inn_price=10;content.leisure.day.meals_a_day=2;
        let bread=ItemKindId(u16::try_from(content.items.len()).unwrap());
        content.items.push(a2_content::ItemKindDef {id:bread,name:"bread".into(),kind:a2_content::ItemKind::Food,rarity:a2_content::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:3,sell_price:1,weapon_type:None, armor_slot: None});
        let mut actor=view();actor.me.col=55;
        actor.here.vendors=vec![VendorStatus {vendor:VendorId(0),stock:vec![VendorStock {kind:bread,buy_price:3,sell_price:1}],buyback:Vec::new(),services:Vec::new()}];
        actor.me.injuries.push(InjuryStatus {part:1,part_name:"ankle".into(),wound:Some("sprain".into()),severity:2,permanent:false,needs_treatment:false,treated:false,open:false,dressing:0,infected:false,severable:false,prosthetic:None,limb:None,mends:Some(SimTime(5000)),support_until:None});
        actor.here.life.care.practices=vec![PracticeQuote {medic:PlayerId(7),supports_closed_wound:true,quote:CareQuote {visit:40,staunch:0,cures:Vec::new(),quality:0}}];
        let offered=|actor:&a2_protocol::Observation,content:&mut Content|closed_support(&Deliberation::new(&subjective(actor,content),content),content,&[]);
        assert_eq!(offered(&actor,&mut content),None,"forty col would leave less than the sixteen-col bed and board");
        actor.me.col=56;
        assert_eq!(offered(&actor,&mut content),Some(Care::Medic {medic:PlayerId(7)}));
    }

}
