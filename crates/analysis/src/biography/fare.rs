//! What the table and the cup add to a life story: the firsts and the thresholds as they
//! were chronicled, a promise made drunk with what became of it, and two lines read from
//! what the person's eating and drinking came to.
use a2_base::ids::{ItemKindId,PlayerId};
use a2_content::runtime::ScaleName;
use a2_sim::state::{ChronicleEvent,Life};
use crate::told::{Entity,Told};
use super::{BiographyLine,Candidate,Context,Emphasis,Theme};

impl Context<'_> {
    fn dish(&self,value:i32)->Told {
        let kind=ItemKindId(u16::try_from(value).expect("a meal's chronicle names its dish"));
        Told::naming(&self.content.items[kind.index()].name,Entity::Kind(kind))
    }
    fn habit(&self,value:i32)->Told {self.content.habits[usize::try_from(value).expect("a habit's chronicle names it")].title.to_lowercase().into()}
    /// What became of a promise `player` made drunk: the last of their obligations under it
    /// to be kept or broken, a broken one before any kept.
    fn drunk_promise_outcome(&self,promise:&ChronicleEvent,player:PlayerId)->Option<(&ChronicleEvent,bool)> {
        let later=self.commitments.get(&promise.commitment?)?.iter().filter(|event|(event.time,event.id)>(promise.time,promise.id)&&event.actors.first()==Some(&player));
        let of=|kind:&str|later.clone().filter(|event|self.kind(event)==kind).last().copied();
        of("commitment-broken").map(|event|(event,false)).or_else(||of("commitment-kept").map(|event|(event,true)))
    }
    pub(super) fn fare_turn(&self,event:&ChronicleEvent,player:PlayerId)->Option<(BiographyLine,Emphasis,Theme)> {
        let primary=event.actors.first().copied()?;
        let personal=primary==player;
        let other=event.actors.get(1).copied();
        match self.kind(event) {
            "fine-meal" if personal=>Some((self.point(event,"biography-fine-meal",&[("{dish}",self.dish(event.value))]),Emphasis::Recognition,Theme::Table)),
            "taste-of-home" if personal=>Some((self.point(event,"biography-taste-of-home",&[("{dish}",self.dish(event.value))]),Emphasis::Consequence,Theme::Table)),
            "first-drunk" if personal=>Some((self.point(event,"biography-first-drunk",&[]),Emphasis::Recognition,Theme::Cup)),
            "secret-slipped" if personal=>Some((self.point(event,"biography-secret-slipped",&[("{other}",self.player(other?))]),Emphasis::Consequence,Theme::Cup)),
            "secret-slipped" if event.actors.contains(&player)=>Some((self.point(event,"biography-secret-heard",&[("{other}",self.player(primary))]),Emphasis::Consequence,Theme::Relationships)),
            "drunk-promise" if personal=>{
                let outcome=self.drunk_promise_outcome(event,player);
                let template=match outcome {Some((_,true))=>"biography-drunk-promise-kept",Some((_,false))=>"biography-drunk-promise-broken",None=>"biography-drunk-promise"};
                let mut line=self.point(event,template,&[("{other}",self.player(other?))]);
                if let Some((settled,_))=outcome {line.to=settled.time;line.evidence.push(settled.id);}
                Some((line,if outcome.is_some() {Emphasis::CausalConsequence}else{Emphasis::Consequence},Theme::Promises))
            }
            "became-dependent" if personal=>Some((self.point(event,"biography-became-dependent",&[("{habit}",self.habit(event.value))]),Emphasis::Consequence,Theme::Cup)),
            "got-out" if personal=>Some((self.point(event,"biography-got-out",&[("{habit}",self.habit(event.value))]),Emphasis::Consequence,Theme::Cup)),
            _=>None,
        }
    }
    /// The lines no one event carries: the days that went by without a proper meal, and a
    /// habit of the cup that had come to tolerance by the end. They stand at the end of the
    /// life and weigh least, so they are told only where there is room.
    pub(super) fn fare_lines(&self,player:PlayerId)->Vec<Candidate> {
        let Some(fare)=self.content.fare.as_ref() else {return Vec::new();};
        let person=&self.world.players[player.index()];
        let at=match person.life {Life::Alive=>self.world.time,Life::Dead {at,..}=>at};
        let line=|told:Told,theme:Theme|Candidate {line:BiographyLine::new(at,at,told,Vec::new()),emphasis:Emphasis::Recognition,theme,score:0,mandatory:false};
        let mut lines=Vec::new();
        let unfed=person.larder.tally.days-person.larder.tally.fed_days;
        if unfed>0 {lines.push(line(self.template("biography-table",&[("{days}",unfed.to_string().into())]),Theme::Table));}
        for habit in [fare.alcohol,fare.caffeine] {
            let level=person.habits.iter().find(|known|known.kind==habit).map_or(0,|known|known.level);
            if level<self.content.habits[habit.index()].tolerance_at {continue;}
            let word=crate::scales::read(self.content,ScaleName::Habit,i32::from(level)).word();
            lines.push(line(self.template("biography-habit",&[("{word}",word.into()),("{habit}",self.habit(i32::from(habit.0)))]),Theme::Cup));
        }
        lines
    }
}
