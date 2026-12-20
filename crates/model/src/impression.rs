//! What a person's incidents add up to: the impressions they hold of the people those
//! incidents are of. Reading is pure and reads nothing but one person's own incidents, so a
//! person who has not heard of an act holds nothing on its account, whatever happened.
use a2_base::ids::{ImpressionId,PlayerId};
use a2_base::SimTime;
use a2_content::{ImpressionAbout,ImpressionCount,ImpressionDef,ImpressionHook,ImpressionTarget};
use a2_protocol::{Impression,Incident,IncidentStatus,IMPRESSION_SUPPORT};

/// Whose incidents are read, when, and under what bound: the pack's impressions, the holder,
/// who the holder counts a friend, the day it is and how many impressions one person holds.
#[derive(Clone,Copy)]
pub struct Reading<'a> {pub impressions:&'a [ImpressionDef],pub holder:PlayerId,pub friend:&'a dyn Fn(PlayerId)->bool,pub today:u32,pub limit:usize}

/// Whom an incident makes an impression of, by the field the impression reads its subject from.
fn subject(about:ImpressionAbout,incident:&Incident)->Option<PlayerId> {match about {ImpressionAbout::Doer=>Some(incident.doer),ImpressionAbout::Target=>incident.target}}

impl Reading<'_> {
    /// Whether one incident counts toward a clause. A withdrawn incident counts for nothing:
    /// its holder no longer takes it to be so.
    fn counts(&self,clause:&ImpressionCount,incident:&Incident)->bool {
        incident.status!=IncidentStatus::Withdrawn&&clause.kinds.contains(&incident.kind)&&clause.admits_source(incident.source.distance())
            &&i32::from(clause.min_confidence)<=i32::from(incident.confidence.get())&&self.today.saturating_sub(incident.day)<=u32::from(clause.within_days)
            &&match clause.target {ImpressionTarget::Any=>true,ImpressionTarget::Holder=>incident.target==Some(self.holder),ImpressionTarget::Friend=>incident.target.is_some_and(|target|(self.friend)(target))}
    }
    /// Whether some clause of some impression could ever count `incident`, whatever its source,
    /// confidence or day: one no clause takes by kind and target changes no reading by being held.
    pub fn could_count(&self,incident:&Incident)->bool {
        self.impressions.iter().flat_map(|definition|std::iter::once(&definition.count).chain(&definition.unless).chain(&definition.then)).any(|clause|clause.kinds.contains(&incident.kind)
            &&match clause.target {ImpressionTarget::Any=>true,ImpressionTarget::Holder=>incident.target==Some(self.holder),ImpressionTarget::Friend=>incident.target.is_some_and(|target|(self.friend)(target))})
    }
    /// Whether enough incidents are counted, going back to enough different people. An incident
    /// goes back to whoever first saw it and to everyone whose separate word supports it; copies
    /// of one person's word are that one person however many mouths they came by.
    fn met(clause:&ImpressionCount,counted:&[&Incident])->bool {
        if counted.len()<usize::from(clause.at_least) {return false;}
        if clause.roots<=1 {return true;}
        let mut roots:Vec<PlayerId>=counted.iter().flat_map(|incident|incident.evidence.known_origin.into_iter().chain(incident.evidence.support.iter().flatten().copied())).map(|root|root.actor).collect();
        roots.sort_unstable();roots.dedup();
        roots.len()>=usize::from(clause.roots)
    }
    /// One impression of one person, from the holder's incidents of them, with what it rests on.
    /// Whether a required impression is held is the caller's to settle.
    fn read_one(&self,definition:&ImpressionDef,of:&[(PlayerId,&Incident)])->Option<[Option<a2_protocol::IncidentRef>;IMPRESSION_SUPPORT]> {
        let needed=usize::from(definition.count.at_least);
        let mut matched=0usize;
        for &(_,incident) in of {
            if self.counts(&definition.count,incident) {matched+=1;}
        }
        if matched<needed {return None;}
        let mut counted:Vec<&Incident>=Vec::with_capacity(matched);
        for &(_,incident) in of {
            if self.counts(&definition.count,incident) {counted.push(incident);}
        }
        if !Self::met(&definition.count,&counted) {return None;}
        // "Then" and "after" are the order the holder came by things, which is the order their
        // reading of the person formed in; the day an act is said to have happened is not it.
        let (earliest,latest)=(counted.iter().map(|incident|incident.learned).min().unwrap_or(SimTime::ZERO),counted.iter().map(|incident|incident.learned).max().unwrap_or(SimTime::ZERO));
        if let Some(unless)=&definition.unless {
            let against:Vec<&Incident>=of.iter().map(|&(_,incident)|incident).filter(|incident|self.counts(unless,incident)&&(!definition.unless_after||incident.learned>latest)).collect();
            if Self::met(unless,&against) {return None;}
        }
        let newest_first=|incidents:&mut Vec<&Incident>|incidents.sort_by_key(|incident|(std::cmp::Reverse(incident.learned),incident.key()));
        newest_first(&mut counted);
        let mut support:Vec<&Incident>=Vec::with_capacity(IMPRESSION_SUPPORT);
        if let Some(then)=&definition.then {
            let mut later:Vec<&Incident>=of.iter().map(|&(_,incident)|incident).filter(|incident|self.counts(then,incident)&&incident.learned>earliest).collect();
            if !Self::met(then,&later) {return None;}
            newest_first(&mut later);
            // Each clause is shown by its newest incident before the rest fill what room is left.
            support.push(later[0]);
            if !std::ptr::eq(counted[0],later[0]) {support.push(counted[0]);}
            let mut rest:Vec<&Incident>=later[1..].iter().chain(&counted[1..]).copied().collect();
            newest_first(&mut rest);
            for incident in rest {if support.len()<IMPRESSION_SUPPORT&&!support.iter().any(|kept|std::ptr::eq(*kept,incident)) {support.push(incident);}}
        } else {
            support.extend(counted.iter().take(IMPRESSION_SUPPORT));
        }
        newest_first(&mut support);
        let mut kept=[None;IMPRESSION_SUPPORT];
        for (slot,incident) in kept.iter_mut().zip(support) {*slot=Some(incident.reference());}
        Some(kept)
    }
    /// Every impression the holder's incidents make, ascending by whom it is of and then by
    /// impression. Past the bound, the impressions whose newest support is oldest go first, then the
    /// higher subject, then the higher impression. A bound of zero holds none.
    pub fn read(&self,incidents:&[Incident])->Vec<Impression> {
        if self.limit==0||self.impressions.is_empty()||incidents.is_empty() {return Vec::new();}
        // Each person's incidents, once for each field an impression reads its subject from.
        let mut by_about:Vec<(ImpressionAbout,Vec<(PlayerId,&Incident)>)>=Vec::new();
        for about in ImpressionAbout::ALL {
            if !self.impressions.iter().any(|definition|definition.about==*about) {continue;}
            let mut of:Vec<(PlayerId,&Incident)>=incidents.iter().filter_map(|incident|subject(*about,incident).filter(|subject|*subject!=self.holder).map(|subject|(subject,incident))).collect();
            if of.is_empty() {continue;}
            of.sort_by_key(|(subject,incident)|(*subject,incident.key()));
            by_about.push((*about,of));
        }
        let mut found:Vec<Impression>=Vec::new();
        // What is required requires nothing, so all of it is read before anything that needs it.
        for requiring in [false,true] {
            for (about,of) in &by_about {
                for group in of.chunk_by(|left,right|left.0==right.0) {
                    let person=group[0].0;
                    for definition in self.impressions.iter().filter(|definition|definition.about==*about&&definition.requires.is_some()==requiring) {
                        if definition.requires.is_some_and(|required|!found.iter().any(|held|held.about==person&&held.impression==required)) {continue;}
                        if let Some(support)=self.read_one(definition,group) {found.push(Impression {impression:definition.id,about:person,support});}
                    }
                }
            }
        }
        found.sort_by_key(Impression::key);
        if found.len()>self.limit {
            let newest=|held:&Impression|held.supporting().filter_map(|key|incidents.binary_search_by_key(&(key.kind,key.doer,key.target,key.day),Incident::key).ok().map(|at|incidents[at].learned)).max().unwrap_or(SimTime::ZERO);
            found.sort_by_key(|held|(std::cmp::Reverse(newest(held)),held.key()));
            found.truncate(self.limit);
            found.sort_by_key(Impression::key);
        }
        found
    }
}

/// The impressions held of one person, among impressions in their kept order.
pub fn held_of(impressions:&[Impression],about:PlayerId)->&[Impression] {
    let start=impressions.partition_point(|held|held.about<about);
    &impressions[start..start+impressions[start..].partition_point(|held|held.about==about)]
}

/// What the impressions held of one person add at a hook: a term for each that weighs there, for or against.
pub fn weighed<'a>(impressions:&'a [Impression],definitions:&'a [ImpressionDef],about:PlayerId,hook:ImpressionHook)->impl Iterator<Item=(ImpressionId,i32)>+'a {
    held_of(impressions,about).iter().map(move |held|(held.impression,definitions[held.impression.index()].weight(hook))).filter(|(_,weight)|*weight!=0)
}
/// The sum of those terms: nothing where no impression of the person weighs at the hook.
pub fn weight(impressions:&[Impression],definitions:&[ImpressionDef],about:PlayerId,hook:ImpressionHook)->i32 {weighed(impressions,definitions,about,hook).map(|(_,weight)|weight).sum()}

/// What a restored list of impressions must satisfy before anything reads it.
pub fn validate(impressions:&[Impression],known:usize,limit:usize)->Result<(),String> {
    if impressions.len()>limit {return Err("a person's impressions exceed their bound".into());}
    if impressions.windows(2).any(|pair|pair[0].key()>=pair[1].key()) {return Err("a person's impressions are not in order".into());}
    if impressions.iter().any(|held|held.impression.index()>=known) {return Err("a person holds an unknown impression".into());}
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::IncidentKindId;
    use a2_base::Permille;
    use a2_protocol::{EvidenceId,EvidenceStatus,IncidentSource};

    const HOLDER:PlayerId=PlayerId(0);
    const THEM:PlayerId=PlayerId(1);
    const FRIEND:PlayerId=PlayerId(2);
    const BROKE:IncidentKindId=IncidentKindId(0);
    const KEPT:IncidentKindId=IncidentKindId(1);
    const STOLE:IncidentKindId=IncidentKindId(2);
    const FIRST_HAND:u8=0b00011;
    const TOLD:u8=0b00100;

    fn count(kinds:&[IncidentKindId],target:ImpressionTarget,sources:u8,at_least:u16,roots:u8)->ImpressionCount {ImpressionCount {kinds:kinds.to_vec(),target,sources,at_least,within_days:30,min_confidence:500,roots}}
    fn definition(id:u16,count:ImpressionCount)->ImpressionDef {ImpressionDef {id:ImpressionId(id),name:format!("impression-{id}"),says:String::new(),about:ImpressionAbout::Doer,count,then:None,requires:None,unless:None,unless_after:false,weighs:vec![(ImpressionHook::Reply,-100)]}}
    /// An act of `doer`'s on `day`, come by that day: at first hand when no root is given, and otherwise told as that root saw it.
    fn incident(kind:IncidentKindId,doer:PlayerId,target:Option<PlayerId>,day:u32,root:Option<u32>)->Incident {
        let learned=SimTime(day*1440);
        let (source,origin,hops)=match root {None=>(if target==Some(HOLDER) {IncidentSource::TookPart} else {IncidentSource::Saw},HOLDER,0),Some(root)=>(IncidentSource::Told {by:PlayerId(root)},PlayerId(root),1)};
        Incident {kind,doer,target,day,place:None,source,evidence:EvidenceStatus {known_origin:Some(EvidenceId {actor:origin,at:learned}),..Default::default()},confidence:Permille::new(if root.is_some() {700} else {1000}),hops,learned,status:IncidentStatus::Held}
    }
    fn read(definitions:&[ImpressionDef],today:u32,limit:usize,mut incidents:Vec<Incident>)->Vec<Impression> {
        incidents.sort_by_key(Incident::key);
        Reading {impressions:definitions,holder:HOLDER,friend:&|person|person==FRIEND,today,limit}.read(&incidents)
    }
    fn held(found:&[Impression])->Vec<(u32,u16)> {found.iter().map(|held|(held.about.0,held.impression.0)).collect()}
    fn let_down()->ImpressionDef {definition(0,count(&[BROKE],ImpressionTarget::Holder,FIRST_HAND,2,1))}

    #[test]
    fn an_incident_no_clause_could_count_changes_no_reading() {
        const OTHER:PlayerId=PlayerId(3);
        let let_down=ImpressionDef {unless:Some(count(&[KEPT],ImpressionTarget::Holder,FIRST_HAND,1,1)),..definition(0,count(&[BROKE],ImpressionTarget::Holder,FIRST_HAND,1,1))};
        let for_a_friend=definition(1,count(&[STOLE],ImpressionTarget::Friend,FIRST_HAND,1,1));
        let borne=ImpressionDef {then:Some(count(&[KEPT],ImpressionTarget::Holder,FIRST_HAND,1,1)),..definition(2,count(&[STOLE],ImpressionTarget::Any,TOLD,1,1))};
        let definitions=[let_down,for_a_friend,borne];
        let reading=Reading {impressions:&definitions,holder:HOLDER,friend:&|person|person==FRIEND,today:12,limit:8};
        let every:Vec<Incident>=[BROKE,KEPT,STOLE].into_iter().flat_map(|kind|[THEM,FRIEND].into_iter().flat_map(move |doer|[None,Some(HOLDER),Some(FRIEND),Some(OTHER)].into_iter().flat_map(move |target|[(2,None),(5,Some(7)),(9,None)].into_iter().map(move |(day,root)|incident(kind,doer,target,day,root))))).collect();
        let (bystanders,counted):(Vec<&Incident>,Vec<&Incident>)=every.iter().partition(|incident|!reading.could_count(incident));
        assert!(!bystanders.is_empty()&&!counted.is_empty());
        for size in [0,3,7,counted.len()] {
            let mut held:Vec<Incident>=counted.iter().take(size).map(|incident|(*incident).clone()).collect();
            held.sort_by_key(Incident::key);
            let before=reading.read(&held);
            for bystander in &bystanders {
                let mut with=held.clone();
                if with.binary_search_by_key(&bystander.key(),Incident::key).is_ok() {continue;}
                with.push((*bystander).clone());with.sort_by_key(Incident::key);
                assert_eq!(reading.read(&with),before,"{bystander:?} among {size}");
            }
        }
    }

    #[test]
    fn an_impression_holds_when_its_count_is_met_and_keeps_the_newest_incidents_behind_it() {
        let definitions=[let_down()];
        let broke=|day|incident(BROKE,THEM,Some(HOLDER),day,None);
        assert!(read(&definitions,12,8,vec![broke(3)]).is_empty(),"one is too few");
        let found=read(&definitions,12,8,vec![broke(3),broke(11)]);
        assert_eq!(held(&found),[(1,0)]);
        assert_eq!(found[0].supporting().map(|key|key.day).collect::<Vec<_>>(),[11,3],"newest first");
        // Six of them: the four newest are kept as its support.
        let found=read(&definitions,12,8,(1..=6).map(broke).collect());
        assert_eq!(found[0].supporting().map(|key|key.day).collect::<Vec<_>>(),[6,5,4,3]);
        // Done to somebody else, known only by word, doubted, withdrawn or long ago, an act does not count.
        let cases:[(&str,Incident);5]=[
            ("target",incident(BROKE,THEM,Some(FRIEND),11,None)),("source",incident(BROKE,THEM,Some(HOLDER),11,Some(5))),
            ("min-confidence",Incident {confidence:Permille::new(499),..broke(11)}),("status",Incident {status:IncidentStatus::Withdrawn,..broke(11)}),("kind",incident(KEPT,THEM,Some(HOLDER),11,None))];
        for (clause,second) in cases {assert!(read(&definitions,12,8,vec![broke(3),second]).is_empty(),"{clause}");}
        assert_eq!(held(&read(&definitions,33,8,vec![broke(3),broke(11)])),[(1,0)]);
        assert!(read(&definitions,34,8,vec![broke(3),broke(11)]).is_empty(),"the older act has left the window");
        // Nobody holds an impression of themself, and none is held where the pack keeps none.
        assert!(read(&definitions,12,8,vec![incident(BROKE,HOLDER,Some(HOLDER),3,None),incident(BROKE,HOLDER,Some(HOLDER),11,None)]).is_empty());
        assert!(read(&definitions,12,0,vec![broke(3),broke(11)]).is_empty());
    }

    #[test]
    fn told_copies_of_one_root_are_one_piece_of_evidence_and_two_roots_are_two() {
        let definitions=[definition(0,count(&[STOLE,BROKE],ImpressionTarget::Any,TOLD,2,2))];
        let told=|kind,day,root|incident(kind,THEM,Some(PlayerId(7)),day,Some(root));
        assert!(read(&definitions,12,8,vec![told(STOLE,3,5),told(BROKE,4,5)]).is_empty(),"two acts on one person's word");
        assert_eq!(held(&read(&definitions,12,8,vec![told(STOLE,3,5),told(BROKE,4,6)])),[(1,0)]);
        // One act heard from two who each saw it is one incident: not enough of them, however well supported.
        let mut twice=told(STOLE,3,5);twice.evidence.support[0]=Some(EvidenceId {actor:PlayerId(6),at:SimTime(0)});
        assert!(read(&definitions,12,8,vec![twice.clone()]).is_empty());
        // Its second root counts as a root once another incident is held beside it.
        assert_eq!(held(&read(&definitions,12,8,vec![twice,told(BROKE,4,5)])),[(1,0)]);
        // What the holder saw is not hearsay.
        assert!(read(&definitions,12,8,vec![incident(STOLE,THEM,Some(PlayerId(7)),3,None),incident(BROKE,THEM,Some(PlayerId(7)),4,None)]).is_empty());
    }

    #[test]
    fn a_second_count_reads_what_came_after_and_a_required_impression_must_be_held_of_the_same_person() {
        let spoken=definition(0,count(&[STOLE],ImpressionTarget::Any,TOLD,2,2));
        let borne=ImpressionDef {requires:Some(ImpressionId(0)),then:Some(count(&[STOLE,BROKE],ImpressionTarget::Any,FIRST_HAND,1,1)),..definition(1,count(&[STOLE],ImpressionTarget::Any,TOLD,2,2))};
        let definitions=[spoken,borne];
        let told=|day,root|incident(STOLE,THEM,Some(PlayerId(7)),day,Some(root));
        let hearsay=vec![told(3,5),told(4,6)];
        assert_eq!(held(&read(&definitions,12,8,hearsay.clone())),[(1,0)]);
        let mut seen_after=hearsay.clone();seen_after.push(incident(BROKE,THEM,Some(HOLDER),9,None));
        let found=read(&definitions,12,8,seen_after);
        assert_eq!(held(&found),[(1,0),(1,1)]);
        assert_eq!(found[1].supporting().map(|key|(key.kind,key.day)).collect::<Vec<_>>(),[(BROKE,9),(STOLE,4),(STOLE,3)],"each clause is shown");
        // Seen before anything was heard, the same act bears nothing out.
        let mut seen_before=hearsay.clone();seen_before.push(incident(BROKE,THEM,Some(HOLDER),2,None));
        assert_eq!(held(&read(&definitions,12,8,seen_before)),[(1,0)]);
        // The same hearsay of one person and the act of another: the requirement is of the same person.
        let mut other=hearsay;other.push(incident(BROKE,PlayerId(3),Some(HOLDER),9,None));
        assert_eq!(held(&read(&definitions,12,8,other)),[(1,0)]);
    }

    #[test]
    fn an_unless_stops_an_impression_only_on_incidents_the_holder_holds() {
        let unless=count(&[KEPT],ImpressionTarget::Holder,FIRST_HAND,2,1);
        let anytime=[ImpressionDef {unless:Some(unless.clone()),..let_down()}];
        let since=[ImpressionDef {unless:Some(unless),unless_after:true,..let_down()}];
        let (broke,kept)=(|day|incident(BROKE,THEM,Some(HOLDER),day,None),|day|incident(KEPT,THEM,Some(HOLDER),day,None));
        // Holding nothing of kept promises never satisfies the exception: the impression stands.
        assert_eq!(held(&read(&anytime,12,8,vec![broke(3),broke(8)])),[(1,0)]);
        assert_eq!(held(&read(&anytime,12,8,vec![broke(3),broke(8),kept(1)])),[(1,0)]);
        assert!(read(&anytime,12,8,vec![broke(3),broke(8),kept(1),kept(2)]).is_empty());
        // Asked for afterwards, only what came after the last letdown makes it good.
        assert_eq!(held(&read(&since,12,8,vec![broke(3),broke(8),kept(1),kept(2)])),[(1,0)]);
        assert_eq!(held(&read(&since,12,8,vec![broke(3),broke(8),kept(2),kept(9)])),[(1,0)]);
        assert!(read(&since,12,8,vec![broke(3),broke(8),kept(9),kept(10)]).is_empty());
    }

    #[test]
    fn a_friend_is_whoever_the_holder_counts_one_and_the_subject_may_be_the_one_an_act_was_done_to() {
        let wronged=[definition(0,count(&[BROKE],ImpressionTarget::Friend,FIRST_HAND,1,1))];
        assert_eq!(held(&read(&wronged,12,8,vec![incident(BROKE,THEM,Some(FRIEND),3,None)])),[(1,0)]);
        assert!(read(&wronged,12,8,vec![incident(BROKE,THEM,Some(PlayerId(9)),3,None)]).is_empty());
        let put_upon=[ImpressionDef {about:ImpressionAbout::Target,..definition(0,count(&[BROKE],ImpressionTarget::Any,FIRST_HAND,2,1))}];
        let found=read(&put_upon,12,8,vec![incident(BROKE,THEM,Some(FRIEND),3,None),incident(BROKE,PlayerId(4),Some(FRIEND),5,None),incident(BROKE,THEM,None,6,None)]);
        assert_eq!(held(&found),[(2,0)],"of the one let down twice, by whomever");
    }

    #[test]
    fn impressions_are_kept_in_order_and_past_the_bound_the_stalest_go_first() {
        let definitions=[definition(0,count(&[BROKE],ImpressionTarget::Any,FIRST_HAND,1,1)),definition(1,count(&[KEPT],ImpressionTarget::Any,FIRST_HAND,1,1))];
        let incidents=vec![incident(BROKE,PlayerId(5),None,3,None),incident(KEPT,PlayerId(5),None,9,None),incident(BROKE,PlayerId(3),None,7,None),incident(KEPT,PlayerId(8),None,7,None),incident(BROKE,PlayerId(2),None,1,None)];
        let all=read(&definitions,12,8,incidents.clone());
        assert_eq!(held(&all),[(2,0),(3,0),(5,0),(5,1),(8,1)]);
        assert_eq!(held(held_of(&all,PlayerId(5))),[(5,0),(5,1)]);
        // Each weighs where its definition says, and only of the person it is of.
        let mut weighing=definitions.to_vec();weighing[1].weighs=vec![(ImpressionHook::Reply,40),(ImpressionHook::Approach,25)];
        assert_eq!(weighed(&all,&weighing,PlayerId(5),ImpressionHook::Reply).collect::<Vec<_>>(),[(ImpressionId(0),-100),(ImpressionId(1),40)]);
        assert_eq!((weight(&all,&weighing,PlayerId(5),ImpressionHook::Reply),weight(&all,&weighing,PlayerId(5),ImpressionHook::Approach),weight(&all,&weighing,PlayerId(4),ImpressionHook::Reply)),(-60,25,0));assert!(held_of(&all,PlayerId(4)).is_empty()&&held_of(&all,PlayerId(9)).is_empty());
        // Three are kept: the newest, and of the two as new as each other the lower subject.
        assert_eq!(held(&read(&definitions,12,3,incidents.clone())),[(3,0),(5,1),(8,1)]);
        assert_eq!(held(&read(&definitions,12,2,incidents)),[(3,0),(5,1)]);
        validate(&all,2,8).unwrap();
        assert!(validate(&all,2,4).unwrap_err().contains("bound"));assert!(validate(&all,1,8).unwrap_err().contains("unknown"));
        let mut reversed=all.clone();reversed.reverse();assert!(validate(&reversed,2,8).unwrap_err().contains("order"));
    }
}
