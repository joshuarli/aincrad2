//! Food and keepsakes change hands through the same rules for every controller.
use a2_base::ids::*;
use a2_content::{ItemKind, MomentOccasion};
use a2_content::runtime::RelRuleName;
use a2_protocol::{Action, Failure, Gift, Good};
use crate::{ItemOwner, World};
use crate::receipt::Receipt;

impl World {
    pub(crate) fn picnic_members(&self,id:PlayerId,action:&Action)->Vec<PlayerId> {
        let mut members=self.group_members(id);
        if let Action::Picnic {with,..}=action {members.push(*with);members.sort();members.dedup();}
        members
    }
    /// The host owns the scheduled completion. Their death releases the friend
    /// immediately, so a shared outing never strands an independent participant.
    pub(crate) fn cancel_picnic_on_death(&mut self,id:PlayerId) {
        let Some(activity)=self.players[id.index()].activity.clone() else {return;};
        let Action::Picnic {moment,food,with,..}=activity.action else {return;};
        if with==id||!self.players[with.index()].is_alive()||!self.players[with.index()].activity.as_ref().is_some_and(|held|held.id==activity.id) {return;}
        let location=self.players[with.index()].body.location;
        self.record(Receipt::PicnicSpoiled {host:id,companion:with,moment,food},location);
        self.current_episode_ended(with,crate::tuning_trace::EpisodeEnd::Interrupted);
        self.players[with.index()].activity=None;self.activity_changed(with);
        self.players[with.index()].wake_gen=self.players[with.index()].wake_gen.checked_add(1).expect("wake generation fits");
        self.tuning_activity_state(with);
        if !self.decision_queue.contains(&with) {self.decision_queue.push(with);}
    }
    pub(crate) fn start_picnic(&self,id:PlayerId,moment:MomentId,food:ItemKindId,grade:u8,with:PlayerId)->Result<u32,Failure> {
        let person=&self.players[id.index()];
        let def=self.content.moments.get(moment.index()).ok_or(Failure::TargetUnavailable)?;
        if def.occasion!=MomentOccasion::Vista {return Err(Failure::InvalidParams);}
        if def.location!=person.body.location {return Err(Failure::NotAtLocation);}
        let friend=self.players.get(with.index()).ok_or(Failure::TargetUnavailable)?;
        if with==id||!friend.is_alive()||friend.body.location!=person.body.location {return Err(Failure::NotAtLocation);}
        if !person.relations.iter().any(|tie|tie.to==with&&tie.friend) {return Err(Failure::NotAllowedHere);}
        // Accepted future episodes reserve both people before their activities begin.
        if person.romance.episode.is_some()||friend.romance.episode.is_some()
            ||friend.activity.is_some()||self.group_leader(with).is_some_and(|leader|leader!=id)
            ||self.group_members(id).iter().any(|&member|member!=id&&member!=with) {return Err(Failure::NotAllowedHere);}
        if !self.content.items.get(food.index()).is_some_and(|item|matches!(item.kind,ItemKind::Food|ItemKind::Ingredient)) {return Err(Failure::InvalidParams);}
        if !person.larder.pantry.iter().any(|held|(held.kind,held.grade)==(food,grade)&&held.qty>0) {return Err(Failure::MissingItems);}
        let verb=self.content.runtime.verb(a2_content::runtime::VerbName::Picnic).expect("picnic requires authored timing");
        Ok(u32::from(self.content.verbs[verb.index()].min_minutes))
    }
    pub(crate) fn complete_picnic(&mut self,id:PlayerId,moment:MomentId,food:ItemKindId,grade:u8,with:PlayerId)->Result<(),Failure> {
        let def=self.content.moments[moment.index()].clone();
        let location=self.players[id.index()].body.location;
        let present=[id,with].iter().all(|&who|self.players[who.index()].is_alive()&&self.players[who.index()].body.location==def.location);
        // An outing can be spoiled after it starts: its food and elapsed time are still spent.
        self.eat_or_drink(id,food,grade)?;
        let hour=u8::try_from(a2_base::fixed::mul_div(i64::from(self.time.minute_of_day()),1,60)).expect("hour fits");
        if !present||location!=def.location||!super::whimsy::at_hour(hour,def.hours)
            ||def.weather.is_some_and(|weather|weather!=self.weather)
            ||self.time.day()<u32::from(def.days.0)||self.time.day()>u32::from(def.days.1) {
            self.record(Receipt::PicnicSpoiled {host:id,companion:with,moment,food},location);return Ok(());
        }
        let fresh=[id,with].iter().any(|&who|!self.players[who.index()].whimsy.has(super::whimsy::First::Moment(moment)));
        self.record(Receipt::Picnic {host:id,companion:with,moment,food},location);
        let mut finders=[id,with];finders.sort();
        for who in finders {if !self.players[who.index()].whimsy.has(super::whimsy::First::Moment(moment)) {self.find_moment(who,&def);self.apply_condition(who,def.condition,self.content.whimsy.picnic_grade);}}
        if fresh {
            let event=self.record(Receipt::MomentShared {finder:id,companion:with,moment},location);
            self.warm_pair(id,with,RelRuleName::MomentShared,event);
        }
        Ok(())
    }
    pub(crate) fn give_gift(&mut self,id:PlayerId,gift:Gift,to:PlayerId)->Result<(),Failure> {
        let location=self.players[id.index()].body.location;
        let receiver=self.players.get(to.index()).ok_or(Failure::TargetUnavailable)?;
        if to==id||!receiver.is_alive()||receiver.body.location!=location||matches!(receiver.activity.as_ref().map(|activity|&activity.action),Some(Action::Travel {..})) {return Err(Failure::NotAtLocation);}
        let (kind,keepsake,grade)=match gift {
            Gift::Keepsake {item}=>{
                let held=self.items.get(item.index()).ok_or(Failure::MissingItems)?;
                if held.owner!=ItemOwner::Player(id) {return Err(Failure::MissingItems);}
                if self.keepsake_moment(item).is_none() {return Err(Failure::InvalidParams);}
                if receiver.unique_items.len()>=16||!super::apothecary::fits(&self.content,receiver,&Good::Item {item}) {return Err(Failure::NoRoom);}
                (held.kind,Some(item),None)
            },
            Gift::Food {kind,grade}=>{
                if !self.content.items.get(kind.index()).is_some_and(|def|matches!(def.kind,ItemKind::Food|ItemKind::Ingredient|ItemKind::Drink))||!(1..=5).contains(&grade) {return Err(Failure::InvalidParams);}
                if !self.players[id.index()].larder.pantry.iter().any(|held|(held.kind,held.grade)==(kind,grade)&&held.qty>0) {return Err(Failure::MissingItems);}
                self.refuse_harmful_food(id,kind)?;
                let pantry=&receiver.larder.pantry;
                if !super::apothecary::fits(&self.content,receiver,&Good::Graded {kind,grade,qty:1})
                    ||match pantry.binary_search_by_key(&(kind,grade),|held|(held.kind,held.grade)) {Ok(at)=>pantry[at].qty==u16::MAX,Err(_)=>pantry.len()>=super::larder::MAX_PANTRY} {return Err(Failure::NoRoom);}
                (kind,None,Some(i32::from(grade)))
            }
        };
        let fresh=keepsake.is_none_or(|item|self.keepsake_moment(item).is_some_and(|moment|!receiver.whimsy.has(super::whimsy::First::Keepsake(moment))));
        let rule=self.content.countryside.gifts.iter().find(|rule|rule.item==kind);
        let matches=|&(kind,threshold):&(TraitId,u16)|receiver.traits.get(&kind).is_some_and(|value|value.get()>=threshold);
        let welcomed=rule.map_or(keepsake.is_some(),|rule|rule.welcomes.iter().any(matches)&&!rule.slights.iter().any(matches));
        match gift {
            Gift::Keepsake {item}=>{
                let moment=self.keepsake_moment(item).expect("validated keepsake");let lore=self.items[item.index()].facts.clone();
                self.transfer_item(item,ItemOwner::Player(to));
                for belief in lore {self.tell_fact(id,to,belief);}
                self.note_first(to,super::whimsy::First::Keepsake(moment));
                self.record(Receipt::KeepsakeGiven {giver:id,recipient:to,keepsake:item,moment},location);
            },
            Gift::Food {kind,grade}=>{
                let (cut,bad)=(self.lots_cut(id,kind,grade,1),self.bad_cut(id,kind,grade,1));
                self.take_graded(id,kind,grade,1,None).expect("validated serving");
                self.add_graded(to,kind,grade,1,None).expect("validated receiver pantry");
                self.note_graded_given(id,to,kind,1);
                self.pass_lots(id,to,&cut,None);
                self.pass_bad(id,to,&bad);
            }
        }
        let receipt=if welcomed {Receipt::GiftWelcomed {giver:id,recipient:to,gift:kind,keepsake,grade}}else{Receipt::GiftSlighted {giver:id,recipient:to,gift:kind,keepsake,grade}};
        let event=self.record(receipt,location);
        if !welcomed||fresh {self.warm_pair(id,to,if welcomed {RelRuleName::GiftWelcomed}else{RelRuleName::GiftSlighted},event);}
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{Permille, Signed, Weather};
    use a2_content::{Content, GiftRule};
    use a2_content::runtime::{ChronicleName, TraitName};
    use a2_protocol::{Act, Turn};
    use std::{path::Path, sync::{Arc, OnceLock}};
    const HOST:PlayerId=PlayerId(0);
    const FRIEND:PlayerId=PlayerId(1);
    pub(super) fn world()->(World,MomentId,ItemKindId) {
        static PACKS:OnceLock<(Content,a2_battle::BattlePack)>=OnceLock::new();
        let (content,battle)=PACKS.get_or_init(||{let path=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");(a2_cardinal::compile(&path).unwrap(),a2_cardinal::battle::compile_battle(&path).unwrap())});
        let mut content=content.clone();
        let moment=content.moments.iter_mut().find(|def|def.occasion==MomentOccasion::Vista).unwrap();
        moment.location=content.population.start;moment.weather=None;moment.hours=(0,23);moment.days=(0,u16::MAX);moment.temperament=None;moment.notice=0;
        let moment=moment.id;let food=content.dishes[0].item;
        let axis=content.runtime.trait_kind(TraitName::Curiosity).unwrap();
        content.countryside.gifts.retain(|rule|rule.item!=food);
        content.countryside.gifts.push(GiftRule {item:food,welcomes:vec![(axis,0)],slights:vec![(axis,700)]});
        let mut world=World::new(&content,battle,402);
        world.players[HOST.index()].controller=crate::Controller::External(0);world.players[FRIEND.index()].controller=crate::Controller::External(1);
        world.players[FRIEND.index()].body.location=world.players[HOST.index()].body.location;
        for (from,to) in [(HOST,FRIEND),(FRIEND,HOST)] {world.players[from.index()].relations.retain(|tie|tie.to!=to);world.players[from.index()].relations.push(crate::Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to,familiarity:Permille::ONE,trust:Signed::new(500),affinity:Signed::new(500),respect:Permille::ONE,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});world.players[from.index()].relations.sort_by_key(|tie|tie.to);}
        world.add_graded(HOST,food,4,4,Some(crate::ledger::Source::Found)).unwrap();
        (world,moment,food)
    }
    fn count(world:&World,name:ChronicleName)->usize {world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(name)).count()}
    fn picnic(world:&mut World,moment:MomentId,food:ItemKindId) {
        let report=world.apply(HOST,Turn {acts:vec![],action:Action::Picnic {moment,food,grade:4,with:FRIEND}});assert_eq!(report.action_failure,None);
        world.time=world.players[HOST.index()].activity.as_ref().unwrap().ends;world.complete_episode(HOST);
    }
    #[test]
    fn picnic_reserves_both_friends_consumes_food_and_records_shared_firsts() {
        let (mut world,moment,food)=world();
        let report=world.apply(HOST,Turn {acts:vec![],action:Action::Picnic {moment,food,grade:4,with:FRIEND}});assert_eq!(report.action_failure,None);
        assert_eq!(world.players[HOST.index()].activity,world.players[FRIEND.index()].activity);
        assert_eq!(world.players[HOST.index()].larder.pantry.iter().find(|held|held.kind==food).unwrap().qty,4);
        world.time=world.players[HOST.index()].activity.as_ref().unwrap().ends;world.complete_episode(HOST);
        assert_eq!(count(&world,ChronicleName::Picnic),1);assert_eq!(count(&world,ChronicleName::MomentShared),1);
        for id in [HOST,FRIEND] {
            assert!(world.players[id.index()].whimsy.has(super::super::whimsy::First::Moment(moment)));
            assert!(world.players[id.index()].conditions.iter().any(|held|held.kind==world.content.moments[moment.index()].condition&&held.grade==world.content.whimsy.picnic_grade));
            assert!(world.players[id.index()].last_outcome.as_ref().unwrap().events.contains(&"picnic".into()));
            assert!(world.players[id.index()].activity.is_none());
        }
        assert_eq!(world.players[HOST.index()].larder.pantry.iter().find(|held|held.kind==food).unwrap().qty,3);
        let events=count(&world,ChronicleName::MomentFound);picnic(&mut world,moment,food);
        assert_eq!(count(&world,ChronicleName::MomentFound),events);assert_eq!(count(&world,ChronicleName::MomentEcho),0);assert_eq!(count(&world,ChronicleName::MomentShared),1);
        world.ledger.validate(&world.ledger_holdings()).unwrap();
    }
    #[test]
    fn simultaneous_picnic_firsts_name_the_lower_player_id_as_first_finder() {
        let (mut world,moment,food)=world();world.add_graded(FRIEND,food,4,1,Some(crate::ledger::Source::Found)).unwrap();
        world.complete_picnic(FRIEND,moment,food,4,HOST).unwrap();
        assert_eq!(world.moments[moment.index()].first_finder,Some(HOST));
    }
    #[test]
    fn wrong_hour_or_weather_spoils_a_picnic_and_still_spends_the_food() {
        for weather in [false,true] {
            let (mut world,moment,food)=world();
            if weather {Arc::make_mut(&mut world.content).moments[moment.index()].weather=Some(if world.weather==Weather::Clear {Weather::Rain}else{Weather::Clear});}
            else {Arc::make_mut(&mut world.content).moments[moment.index()].hours=(20,20);}
            picnic(&mut world,moment,food);
            assert_eq!(count(&world,ChronicleName::PicnicSpoiled),1);assert_eq!(count(&world,ChronicleName::MomentFound),0);assert_eq!(count(&world,ChronicleName::MomentShared),0);
            assert_eq!(world.players[HOST.index()].larder.pantry.iter().find(|held|held.kind==food).unwrap().qty,3);
        }
    }
    #[test]
    fn picnic_requires_owned_food_and_a_friend_who_can_stay() {
        let (mut world,moment,food)=world();
        world.players[HOST.index()].relations.iter_mut().find(|tie|tie.to==FRIEND).unwrap().friend=false;
        assert_eq!(world.start_picnic(HOST,moment,food,4,FRIEND),Err(Failure::NotAllowedHere));
        world.players[HOST.index()].relations.iter_mut().find(|tie|tie.to==FRIEND).unwrap().friend=true;
        assert_eq!(world.start_picnic(HOST,moment,food,3,FRIEND),Err(Failure::MissingItems));
        world.players[FRIEND.index()].body.location=LocationId(u16::MAX);
        assert_eq!(world.start_picnic(HOST,moment,food,4,FRIEND),Err(Failure::NotAtLocation));
    }
    #[test]
    fn a_future_date_reservation_prevents_a_picnic_from_claiming_either_partner() {
        for reserved in [FRIEND,HOST] {
            let (mut world,moment,food)=world();let partner=PlayerId(2);
            let at=world.players[HOST.index()].body.location;
            for player in [HOST,FRIEND,partner] {world.players[player.index()].activity=None;world.players[player.index()].body.location=at;}
            world.players[reserved.index()].gender=a2_base::Gender::Man;
            world.players[partner.index()].gender=a2_base::Gender::Woman;
            for player in [reserved,partner] {world.players[player.index()].sheet.age=22;}
            let start=world.time.plus_minutes(120);
            let window=a2_protocol::Window {start,end:start.plus_minutes(u32::from(world.content.relationships.date_minutes)+60)};
            world.propose(reserved,partner,a2_protocol::Proposal::Date {at,window},None).unwrap();
            let promise=world.standing.commitments.last().unwrap().id;
            let message=*world.players[partner.index()].standing.inbox.last().unwrap();
            world.reply(partner,message,true).unwrap();
            let before=[reserved,partner].map(|id|{
                let person=&world.players[id.index()];
                assert_eq!(person.romance.episode,Some(promise));assert!(person.activity.is_none());
                (person.romance.clone(),person.activity.clone(),person.wake_gen)
            });
            let scheduled=world.queue.clone();let pantry=world.players[HOST.index()].larder.pantry.clone();
            let report=world.apply(HOST,Turn {acts:vec![],action:Action::Picnic {moment,food,grade:4,with:FRIEND}});
            assert_eq!(report.action_failure,Some(Failure::NotAllowedHere));
            assert_eq!(world.start_picnic(HOST,moment,food,4,FRIEND),Err(Failure::NotAllowedHere));
            for (id,expected) in [reserved,partner].into_iter().zip(before) {
                let person=&world.players[id.index()];
                assert_eq!((person.romance.clone(),person.activity.clone(),person.wake_gen),expected);
            }
            assert_eq!(world.queue,scheduled);assert_eq!(world.players[HOST.index()].larder.pantry,pantry);
        }
    }
    #[test]
    fn gifts_transfer_exact_owned_grade_and_temperament_decides_bilateral_response() {
        for (taste,expected) in [(0,ChronicleName::GiftWelcomed),(900,ChronicleName::GiftSlighted)] {
            let (mut world,_,food)=world();let axis=world.content.runtime.trait_kind(TraitName::Curiosity).unwrap();world.players[FRIEND.index()].traits.insert(axis,Permille::new(taste));
            let affinity=world.players[HOST.index()].relations.iter().find(|tie|tie.to==FRIEND).unwrap().affinity.get();
            let report=world.apply(HOST,Turn {acts:vec![Act::GiveGift {gift:Gift::Food {kind:food,grade:4},to:FRIEND}],action:Action::Wait {minutes:1}});assert!(report.act_failures.is_empty());
            assert_eq!(count(&world,expected),1);assert_eq!(world.players[FRIEND.index()].larder.pantry.iter().find(|held|held.kind==food).unwrap().grade,4);
            assert_eq!(world.players[HOST.index()].larder.pantry.iter().find(|held|held.kind==food).unwrap().qty,3);
            assert_eq!(world.players[HOST.index()].relations.iter().find(|tie|tie.to==FRIEND).unwrap().affinity.get()>affinity,expected==ChronicleName::GiftWelcomed);
            assert!(world.players[FRIEND.index()].relations.iter().find(|tie|tie.to==HOST).unwrap().memories.iter().any(|memory|world.chronicle[memory.event.index()].actors==vec![HOST,FRIEND]));
            world.ledger.validate(&world.ledger_holdings()).unwrap();
        }
    }
    #[test]
    fn a_drink_gift_transfers_the_serving_without_consuming_it() {
        let (mut world,_,_)=world();let drink=world.content.drinks[0].item;
        world.add_graded(HOST,drink,3,1,Some(crate::ledger::Source::Found)).unwrap();
        world.give_gift(HOST,Gift::Food {kind:drink,grade:3},FRIEND).unwrap();
        assert!(!world.players[HOST.index()].larder.pantry.iter().any(|held|held.kind==drink));
        assert!(world.players[FRIEND.index()].larder.pantry.iter().any(|held|(held.kind,held.grade,held.qty)==(drink,3,1)));
        assert_eq!(world.players[FRIEND.index()].larder.drunk_today,0);
        world.ledger.validate(&world.ledger_holdings()).unwrap();
    }
    #[test]
    fn a_gift_that_will_not_fit_is_refused_before_ownership_changes() {
        let (mut world,_,food)=world();
        let content=Arc::make_mut(&mut world.content);content.apothecary.pack_places=1;content.apothecary.pack_per_carry=0;
        world.create_item(world.content.population.weapon,FRIEND,crate::ledger::Source::Found);
        let before=world.players[HOST.index()].larder.clone();let receiver=world.players[FRIEND.index()].larder.clone();
        assert_eq!(world.give_gift(HOST,Gift::Food {kind:food,grade:4},FRIEND),Err(Failure::NoRoom));
        assert_eq!(world.players[HOST.index()].larder,before);assert_eq!(world.players[FRIEND.index()].larder,receiver);
    }
    #[test]
    fn invalid_or_unowned_gifts_leave_both_packs_unchanged() {
        let (mut world,_,food)=world();let before=world.players[HOST.index()].larder.clone();let receiver=world.players[FRIEND.index()].larder.clone();
        assert_eq!(world.give_gift(HOST,Gift::Food {kind:food,grade:3},FRIEND),Err(Failure::MissingItems));
        assert_eq!(world.give_gift(HOST,Gift::Keepsake {item:world.players[FRIEND.index()].weapon.unwrap()},FRIEND),Err(Failure::MissingItems));
        assert_eq!(world.players[HOST.index()].larder,before);assert_eq!(world.players[FRIEND.index()].larder,receiver);
    }
}

#[cfg(test)]
mod provenance_tests {
    use super::*;
    use a2_protocol::Turn;
    #[test]
    fn keepsake_gifts_retain_the_finder_lore_and_restore_shared_picnic_activity() {
        let (mut world,moment,food)=super::tests::world();
        let def=world.content.moments.iter().find(|def|def.keepsake.is_some()).unwrap().clone();world.find_moment(PlayerId(0),&def);
        let item=*world.players[0].unique_items.iter().find(|&&item|world.keepsake_moment(item)==Some(def.id)).unwrap();
        let facts=world.items[item.index()].facts.clone();let finder=world.items[item.index()].author;
        world.give_gift(PlayerId(0),Gift::Keepsake {item},PlayerId(1)).unwrap();
        assert_eq!(world.items[item.index()].owner,ItemOwner::Player(PlayerId(1)));assert_eq!(world.items[item.index()].author,finder);assert_eq!(world.items[item.index()].facts,facts);
        assert!(world.observe(PlayerId(1)).me.whimsy.keepsakes.iter().any(|held|held.item==item&&held.moment==def.id));
        assert!(!world.players[1].whimsy.has(super::super::whimsy::First::Moment(def.id)));
        let warmed=world.players[1].relations.iter().find(|tie|tie.to==PlayerId(0)).unwrap().affinity;
        world.give_gift(PlayerId(1),Gift::Keepsake {item},PlayerId(0)).unwrap();
        world.give_keepsake(PlayerId(0),item,PlayerId(1)).unwrap();
        assert_eq!(world.players[1].relations.iter().find(|tie|tie.to==PlayerId(0)).unwrap().affinity,warmed,"returning the same keepsake cannot farm warmth");
        let report=world.apply(PlayerId(0),Turn {acts:vec![],action:Action::Picnic {moment,food,grade:4,with:PlayerId(1)}});assert_eq!(report.action_failure,None);
        let snapshot=world.snapshot();let mut restored=World::restore(&world.content,&world.battle,&snapshot).unwrap();assert_eq!(restored.snapshot(),snapshot);
        restored.time=restored.players[0].activity.as_ref().unwrap().ends;restored.complete_episode(PlayerId(0));
        assert!(restored.players[1].activity.is_none());assert_eq!(restored.items[item.index()].owner,ItemOwner::Player(PlayerId(1)));
        restored.ledger.validate(&restored.ledger_holdings()).unwrap();
    }
}

#[cfg(test)]
mod interruption_tests {
    use super::*;
    use a2_protocol::Turn;
    #[test]
    fn a_hosts_death_releases_the_reserved_friend_once() {
        let (mut world,moment,food)=super::tests::world();let host=PlayerId(0);let friend=PlayerId(1);
        assert_eq!(world.apply(host,Turn {acts:vec![],action:Action::Picnic {moment,food,grade:4,with:friend}}).action_failure,None);
        world.decision_queue.clear();
        world.die(host,world.players[host.index()].body.location,&[],&[],&[],crate::DeathCause::Unknown);
        assert!(world.players[friend.index()].activity.is_none());assert_eq!(world.decision_queue.iter().filter(|&&player|player==friend).count(),1);
        world.cancel_picnic_on_death(host);assert_eq!(world.decision_queue.iter().filter(|&&player|player==friend).count(),1);
        let spoiled=world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(a2_content::runtime::ChronicleName::PicnicSpoiled)).collect::<Vec<_>>();
        assert_eq!(spoiled.len(),1);assert_eq!(spoiled[0].actors,vec![host,friend]);
    }
}
