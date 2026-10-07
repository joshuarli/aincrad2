//! The nerve a fight left in its fighters and the deeds their companions remember.
use a2_battle::{Outcome,SocialKind};
use a2_analysis::told::Rule;
use a2_sim::bridge::FightRecord;
use super::super::{assets::html,escape,sheets::{Ctx,Ref}};

impl Ctx<'_> {
    pub(super) fn fight_tempo(&self,fight:&FightRecord,outcome:&Outcome,title:&str)->String {
        let person=|actor:a2_battle::ActorId|fight.players.get(usize::from(actor.0)).map_or_else(||fight.setup.combatants.iter().find(|c|c.id==actor).map_or_else(||escape("a newcomer"),|c|self.mention(Rule::Species(c.species))),|id|self.mention(Ref::Player(*id)));
        let deeds:Vec<_>=outcome.social.iter().filter_map(|fact|match fact.kind {
            SocialKind::TurnedFight=>Some(format!("{} turned the fight.",person(fact.subject))),
            SocialKind::Heartened=>Some(format!("{} put heart into {}.",person(fact.subject),fact.object.map_or_else(||escape("a companion"),person))),
            SocialKind::LostHeartFirst=>Some(format!("{} lost heart while still having the most strength left.",person(fact.subject))),
            _=>None,
        }).map(html).collect();
        // A fight nobody turned, with nothing said of anyone's heart, has no such section.
        if outcome.tempo.turns==0&&deeds.is_empty() {return String::new();}
        self.assets.render("fight-tempo.html",minijinja::context! {title,turns=>outcome.tempo.turns,deeds})
    }
}
