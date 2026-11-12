//! What became of the authored people of a world. They are found by name: a handle is
//! its owner's alone, and nothing in a world says who was written.

use a2_content::{CastDef,Content};
use a2_sim::{World,state::{Life,Player}};
use crate::history;

/// The authored people who are in `world`, each with the player they are.
pub fn members<'a,'w>(world:&'w World,content:&'a Content)->impl Iterator<Item=(&'a CastDef,&'w Player)> {
    content.cast.iter().filter_map(move |member|world.players.iter().find(|player|player.name==member.handle).map(|player|(member,player)))
}

/// How one authored person stood when a world's record closed.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Fate {
    pub handle:String,
    /// The day they died and what killed them; nothing for someone still alive.
    pub died:Option<(u32,String)>,
    pub level:u8, pub career:Option<String>,
    /// What they held at the end. The dead hold nothing: what they carried passed on or fell.
    pub weapon:Option<String>,
    /// Whoever they ended fondest of, and whether that was a friend.
    pub closest:Option<(String,bool)>,
    /// The most significant thing the chronicle has them doing, other than dying.
    pub known_for:Option<String>,
}
impl Fate {
    /// How it ended for them: alive, or what they died to.
    pub fn outcome(&self)->String {self.died.as_ref().map_or_else(||"alive".to_owned(),|(_,cause)|format!("died to {cause}"))}
}

/// The fate of each authored person in `world`, in the order they are written.
pub fn fates(world:&World,content:&Content)->Vec<Fate> {
    // What an event is worth by its kind and its size alone, so that what someone is known
    // for does not turn on who else happened to be there or how early in the world it came.
    let worth=|event:&a2_sim::state::ChronicleEvent|{let kind=&content.chronicle_kinds[event.kind.index()];i64::from(kind.significance)+kind.magnitude_curve.map_or(0,|curve|i64::from(content.curves[curve.index()].curve.eval(event.value)))};
    members(world,content).map(|(member,player)|{
        let died=match player.life {
            Life::Alive=>None,
            Life::Dead {at,event}=>{
                let death=&world.chronicle[event.index()];
                // The shared combatant domain puts boss IDs after monster IDs in the pack.
                let killer=usize::try_from(death.value).ok().and_then(|index|if index<content.monsters.len() {content.monsters.get(index).map(|monster|monster.name.as_str())} else {content.bosses.get(index-content.monsters.len()).map(|boss|boss.name.as_str())});
                Some((at.day(),killer.unwrap_or("something unrecorded").to_owned()))
            }
        };
        let weapon=player.weapon.map(|item|{let item=&world.items[item.index()];format!("{} +{}",content.items[item.kind.index()].name,item.plus)});
        // Fondest first, then most trusted, then best known; the lower id on a tie.
        let closest=player.relations.iter().max_by_key(|tie|(tie.affinity.get(),tie.trust.get(),tie.familiarity.get(),std::cmp::Reverse(tie.to))).map(|tie|(history::player_name(world,content,tie.to).to_owned(),tie.friend));
        let own_death=match player.life {Life::Dead {event,..}=>Some(event),Life::Alive=>None};
        // What someone did is an event that names them first. The earliest on a tie.
        let known_for=world.chronicle.iter().filter(|event|event.actors.first()==Some(&player.id)&&Some(event.id)!=own_death).max_by_key(|event|(worth(event),std::cmp::Reverse(event.id)))
            .map(|event|format!("d{} {}",event.time.day(),history::sentence(world,event,&event.reasons)));
        Fate {handle:content.names[member.handle.index()].clone(),died,level:player.body.level,career:player.mind.career.map(|career|content.careers[career.index()].name.clone()),weapon,closest,known_for}
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;

    #[test]
    fn the_authored_are_found_by_name_and_counted_only_where_they_are() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&directory).unwrap();
        let battle=a2_cardinal::battle::compile_battle_unlocked(&directory).unwrap().0;
        let mut world=crate::test_run::told_world(&content,&battle,5);
        let found:Vec<_>=members(&world,&content).map(|(member,player)|(member.id,player.id.index())).collect();
        assert_eq!(found,content.cast_present().enumerate().map(|(place,member)|(member.id,place)).collect::<Vec<_>>(),"each is the player in their place");
        world.run_until(SimTime(4*1440));
        let (told,measured)=(fates(&world,&content),crate::metrics::measure(&world,&content));
        assert_eq!(told.len(),35);
        for (fate,(_,player)) in told.iter().zip(members(&world,&content)) {
            assert_eq!((fate.died.is_none(),fate.level,fate.outcome()=="alive"),(player.is_alive(),player.body.level,player.is_alive()),"{}",fate.handle);
            assert_eq!((measured.values[&format!("cast.{}.alive",fate.handle)],measured.values[&format!("cast.{}.level",fate.handle)]),(i64::from(player.is_alive()),i64::from(player.body.level)));
            if let Some((day,cause))=&fate.died {assert!(*day<=4&&(content.monsters.iter().any(|monster|monster.name==*cause)||content.bosses.iter().any(|boss|boss.name==*cause)),"{}: {cause}",fate.handle);}
            assert!(fate.known_for.as_ref().is_some_and(|line|line.contains(&fate.handle)),"{}: {:?}",fate.handle,fate.known_for);
        }
        assert_eq!(measured.values["cast.alive"],i64::try_from(told.iter().filter(|fate|fate.died.is_none()).count()).unwrap());
        // With the cast off nobody is anybody written.
        content.population.cast=false;
        let world=crate::test_run::told_world(&content,&battle,5);
        assert!(fates(&world,&content).is_empty());
        let measured=crate::metrics::measure(&world,&content);
        assert_eq!((measured.values["cast.alive"],measured.values.keys().filter(|name|name.starts_with("cast.")).count()),(0,1));
    }
}
