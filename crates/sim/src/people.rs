//! What a person knows of the people they know: where each was last seen and when,
//! whether they are dead, and what they do. It is kept on the relationship, by seeing
//! them and by hearing of them, and of a stranger nothing is kept.
use a2_base::ids::*;
use a2_protocol::{Action,ShareMode,Sighting};
use crate::state::*;
use crate::World;

/// What one person says of another in a conversation: as much of it as they hold.
struct News { about:PlayerId, seen:Option<Sighting>, dead:bool, occupation:Option<CareerId> }

impl World {
    /// What `player` sees of the people they know from where they stand: each one who is
    /// here is seen here and now, and at the Monument of Life every death among them is read.
    pub(crate) fn see_people(&mut self,player:PlayerId) {
        let location=self.players[player.index()].body.location;
        let monument=self.content.locations[location.index()].monument;
        let seen=Some(Sighting {at:location,time:self.time});
        // The list is taken out while the people on it are looked at, and put back as it was.
        let mut relations=std::mem::take(&mut self.players[player.index()].relations);
        let mut losses=Vec::new();
        for edge in &mut relations {
            let other=&self.players[edge.to.index()];
            if !other.is_alive() {if monument&&!edge.dead {edge.dead=true;losses.push(edge.to);}} else if other.body.location==location {edge.seen=seen;}
        }
        self.players[player.index()].relations=relations;
        for dead in losses {self.known_loss(player,dead);}
    }
    /// `player` has seen `gone` die, or has it for certain: it is on their record of them, if they keep one.
    pub(crate) fn learn_death(&mut self,player:PlayerId,gone:PlayerId) {
        if self.delivers_later(player) {self.defer_effect(crate::company_effects::Effect::LearnDeath {person:player,gone});return;}
        if let Some(edge)=self.players[player.index()].relations.iter_mut().find(|edge|edge.to==gone)&&!edge.dead {edge.dead=true;self.known_loss(player,gone);}
    }
    /// What two people who talk pass each other of people. Each says what they do, which
    /// the other keeps of them, and each hears of anyone they both know: a death, a later
    /// sighting, and a trade they had not heard. Someone who shares nothing but deaths
    /// says only those. Nothing said of a stranger to the hearer is kept.
    pub(crate) fn exchange_news(&mut self,a:PlayerId,b:PlayerId) {
        if self.is_outsider(a)||self.is_outsider(b) {self.defer_effect(crate::company_effects::Effect::ExchangeNews {a,b});return;}
        // Each speaks from what they held before the other spoke.
        let said=[self.news_for(a,b),self.news_for(b,a)];
        for ((speaker,hearer),news) in [(a,b),(b,a)].into_iter().zip(said) {
            let mut losses=Vec::new();let relations=&mut self.players[hearer.index()].relations;
            for told in news {
                let Ok(at)=relations.binary_search_by_key(&told.about,|edge|edge.to) else {continue;};
                let edge=&mut relations[at];
                if told.dead&&!edge.dead {edge.dead=true;losses.push(told.about);}
                if let Some(seen)=told.seen && edge.seen.is_none_or(|held|held.time<seen.time) {edge.seen=Some(seen);}
                // What someone says they do is taken from them; of anyone else it is hearsay, and fills only a blank.
                if told.occupation.is_some()&&(told.about==speaker||edge.occupation.is_none()) {edge.occupation=told.occupation;}
            }
            for dead in losses {self.known_loss(hearer,dead);}
        }
    }
    /// The record `player` keeps of `other`, made if they keep none: a fixture's way of saying two people know each other.
    #[cfg(test)]
    pub(crate) fn acquaint(&mut self,player:PlayerId,other:PlayerId)->&mut Relationship {
        let relations=&mut self.players[player.index()].relations;
        let at=relations.binary_search_by_key(&other,|edge|edge.to).unwrap_or_else(|at|{relations.insert(at,Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:other,familiarity:a2_base::Permille::ZERO,trust:a2_base::Signed::new(0),affinity:a2_base::Signed::new(0),respect:a2_base::Permille::ZERO,friend:false,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});at});
        &mut relations[at]
    }
    /// What `speaker` has to say to `hearer` of themself and of the people both know.
    fn news_for(&self,speaker:PlayerId,hearer:PlayerId)->Vec<News> {
        let (from,to)=(&self.players[speaker.index()],&self.players[hearer.index()]);
        let deaths_only=from.policy.share==ShareMode::Secretive;
        let mut news=Vec::new();
        if !deaths_only {
            let travelling=|player:&Player|matches!(player.activity.as_ref().map(|activity|&activity.action),Some(Action::Travel {..}));
            let together=from.body.location==to.body.location&&!travelling(from)&&!travelling(to);
            news.push(News {about:speaker,seen:together.then_some(Sighting {at:from.body.location,time:self.time}),dead:false,occupation:from.mind.career});
        }
        // Both lists ascend by whom they are of, so those on both are met in one pass.
        let mut theirs=to.relations.iter().map(|edge|edge.to).peekable();
        for edge in &from.relations {
            while theirs.next_if(|known|*known<edge.to).is_some() {}
            if theirs.peek()!=Some(&edge.to)||edge.to==hearer {continue;}
            let told=if deaths_only {News {about:edge.to,seen:None,dead:edge.dead,occupation:None}} else {News {about:edge.to,seen:edge.seen,dead:edge.dead,occupation:edge.occupation}};
            if told.dead||told.seen.is_some()||told.occupation.is_some() {news.push(told);}
        }
        news
    }
}

#[cfg(test)]
mod tests {
    use crate::receipt::Receipt;
    use super::*;
    use a2_base::SimTime;
        use a2_content::{CareerDef,FactKindDef,FactType};
    use a2_base::Permille;

    const TOWN:LocationId=LocationId(0);const FIELD:LocationId=LocationId(1);
    const ME:PlayerId=PlayerId(0);const FRIEND:PlayerId=PlayerId(1);const STRANGER:PlayerId=PlayerId(2);const THIRD:PlayerId=PlayerId(3);
    const SMITH:CareerId=CareerId(0);const HUNTER:CareerId=CareerId(1);

    /// Four people in a town with a field beside it, none of whom knows any other yet.
    fn four()->World {
        let mut content=crate::tests::fixture();
        content.population.count=4;content.names=vec!["One".into(),"Two".into(),"Three".into(),"Four".into()];
        for (id,name) in [(SMITH,"smith"),(HUNTER,"hunter")] {content.careers.push(CareerDef {id,name:name.into(),slot:None,goals:Vec::new(),considerations:Vec::new(),settled:None});}
        // A fact about a person, as reputation is: the one kind of thing still believed of people.
        content.facts.push(FactKindDef {id:FactKindId(0),name:"reputation".into(),args:vec![FactType::Player,FactType::Aspect],value:FactType::Opinion,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:None,track:false,floor:100,cap:40});
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        world.queue.clear();world.decision_queue.clear();
        world
    }
    fn known(world:&World,by:PlayerId,of:PlayerId)->Option<&Relationship> {world.players[by.index()].relations.iter().find(|edge|edge.to==of)}
    fn sighting(at:LocationId,time:u32)->Option<Sighting> {Some(Sighting {at,time:SimTime(time)})}

    #[test]
    fn a_friends_whereabouts_are_kept_and_a_strangers_are_not() {
        let mut world=four();
        world.acquaint(ME,FRIEND);
        world.move_clock(SimTime(100));world.observe_facts(ME);
        assert_eq!(known(&world,ME,FRIEND).unwrap().seen,sighting(TOWN,100),"someone known and here is seen here and now");
        assert!(known(&world,ME,STRANGER).is_none()&&world.players[ME.index()].relations.len()==1,"standing beside a stranger makes no record of them");
        assert!(world.players[ME.index()].beliefs.is_empty(),"and nothing of anyone's whereabouts is believed");
        // The friend walks off; what is kept is where they were last seen, and when.
        world.players[FRIEND.index()].body.location=FIELD;world.players[STRANGER.index()].body.location=FIELD;
        world.move_clock(SimTime(400));world.observe_facts(ME);
        assert_eq!(known(&world,ME,FRIEND).unwrap().seen,sighting(TOWN,100));
        let view=world.observe(ME);
        assert_eq!((view.relationships.len(),view.relationships[0].player,view.relationships[0].seen,view.relationships[0].dead),(1,FRIEND,sighting(TOWN,100),false),"a controller is told what the record holds");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_death_is_known_by_seeing_it_or_reading_it_at_the_monument_and_only_of_someone_known() {
        let mut world=four();
        world.acquaint(ME,FRIEND);
        let event=world.record(Receipt::Death {who:FRIEND,cause:DeathCause::Combatant(Combatant::Monster(MonsterId(0))),danger:None,believed_danger:None},FIELD);
        for gone in [FRIEND,STRANGER] {world.players[gone.index()].life=Life::Dead {at:SimTime::ZERO,event};world.players[gone.index()].body.hp=0;world.players[gone.index()].body.location=FIELD;}
        world.observe_facts(ME);
        assert!(!known(&world,ME,FRIEND).unwrap().dead,"a death out of sight is not known");
        std::sync::Arc::make_mut(&mut world.content).locations[TOWN.index()].monument=true;
        world.observe_facts(ME);
        assert!(known(&world,ME,FRIEND).unwrap().dead,"the monument tells it");
        assert!(known(&world,ME,STRANGER).is_none(),"of a stranger's death nothing is kept");
        // Whoever was there keeps it without any monument.
        world.acquaint(THIRD,FRIEND);world.learn_death(THIRD,FRIEND);world.learn_death(THIRD,STRANGER);
        assert!(known(&world,THIRD,FRIEND).unwrap().dead&&known(&world,THIRD,STRANGER).is_none());
    }

    #[test]
    fn talk_passes_on_what_each_does_and_news_of_whoever_both_know() {
        let mut world=four();
        world.players[ME.index()].mind.career=Some(SMITH);
        // I know the third as a hunter seen in the field at noon; my friend saw them in town earlier and holds them a smith. Only I know the stranger.
        let mine=world.acquaint(ME,THIRD);mine.seen=sighting(FIELD,720);mine.occupation=Some(HUNTER);
        let theirs=world.acquaint(FRIEND,THIRD);theirs.seen=sighting(TOWN,300);theirs.occupation=Some(SMITH);
        world.acquaint(ME,STRANGER).seen=sighting(FIELD,700);
        world.acquaint(ME,FRIEND);world.acquaint(FRIEND,ME);
        world.move_clock(SimTime(800));world.exchange_news(ME,FRIEND);
        let heard=known(&world,FRIEND,THIRD).unwrap();
        assert_eq!((heard.seen,heard.occupation),(sighting(FIELD,720),Some(SMITH)),"the later sighting is kept; a trade already held is not replaced by hearsay");
        assert_eq!(known(&world,ME,THIRD).unwrap().seen,sighting(FIELD,720),"an older sighting changes nothing");
        assert!(known(&world,FRIEND,STRANGER).is_none(),"nothing is kept of someone the hearer does not know");
        let of_me=known(&world,FRIEND,ME).unwrap();
        assert_eq!((of_me.occupation,of_me.seen),(Some(SMITH),sighting(TOWN,800)),"what someone does is taken from them, and they were here to say it");
        assert_eq!(known(&world,ME,FRIEND).unwrap().occupation,None,"someone with no trade says none");
        // A change of trade is heard from the one who changed it, and a death once it is known.
        world.players[ME.index()].mind.career=Some(HUNTER);world.acquaint(ME,THIRD).dead=true;
        world.exchange_news(FRIEND,ME);
        assert_eq!(known(&world,FRIEND,ME).unwrap().occupation,Some(HUNTER));
        assert!(known(&world,FRIEND,THIRD).unwrap().dead);
        assert!(world.players.iter().all(|player|player.beliefs.is_empty()),"none of it is a belief");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn someone_who_shares_nothing_but_deaths_says_only_those() {
        let mut world=four();
        world.players[ME.index()].mind.career=Some(SMITH);world.players[ME.index()].policy.share=ShareMode::Secretive;
        let mine=world.acquaint(ME,THIRD);mine.seen=sighting(FIELD,720);mine.occupation=Some(HUNTER);mine.dead=true;
        world.acquaint(FRIEND,THIRD);world.acquaint(FRIEND,ME);world.acquaint(ME,FRIEND);
        world.exchange_news(ME,FRIEND);
        let heard=known(&world,FRIEND,THIRD).unwrap();
        assert_eq!((heard.dead,heard.seen,heard.occupation),(true,None,None));
        let of_me=known(&world,FRIEND,ME).unwrap();
        assert_eq!((of_me.occupation,of_me.seen),(None,None),"nor do they say what they do themself");
    }
}
