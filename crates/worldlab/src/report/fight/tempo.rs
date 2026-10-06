//! The nerve a fight left in its fighters and the deeds their companions remember.
use std::fmt::Write;
use a2_battle::{Outcome,SocialKind};
use a2_analysis::told::Rule;
use a2_sim::bridge::FightRecord;
use super::super::{escape,sheets::{Ctx,Ref}};

impl Ctx<'_> {
    pub(super) fn fight_tempo(&self,fight:&FightRecord,outcome:&Outcome,title:&str)->String {
        let mut out=format!("<h3>{title}</h3><p>The fight crossed from behind to ahead {} times.</p><ul>",outcome.tempo.turns);
        let person=|actor:a2_battle::ActorId|fight.players.get(usize::from(actor.0)).map_or_else(||fight.setup.combatants.iter().find(|c|c.id==actor).map_or_else(||escape("a newcomer"),|c|self.mention(Rule::Species(c.species))),|id|self.mention(Ref::Player(*id)));
        for fact in &outcome.social {
            match fact.kind {
                SocialKind::TurnedFight=>write!(out,"<li>{} turned the fight.</li>",person(fact.subject)),
                SocialKind::Heartened=>write!(out,"<li>{} put heart into {}.</li>",person(fact.subject),fact.object.map_or_else(||escape("a companion"),person)),
                SocialKind::LostHeartFirst=>write!(out,"<li>{} lost heart while still having the most strength left.</li>",person(fact.subject)),
                _=>continue,
            }.expect("string write");
        }
        out.push_str("</ul>");out
    }
}
