use crate::state::Player;
use crate::World;
use a2_base::ids::{LocationId,PlayerId};
use std::borrow::Cow;

#[derive(Clone,Debug,Default)]
pub(crate) struct Presence {at:Vec<Vec<PlayerId>>,settled:Vec<Vec<PlayerId>>,keepers:Vec<PlayerId>,treating:Vec<PlayerId>,running:u32}

impl PartialEq for Presence {fn eq(&self,_:&Self)->bool {true}}
impl Eq for Presence {}

impl Presence {
    fn rebuilt(players:&[Player],locations:usize,counted:impl Fn(&Player)->bool)->Vec<Vec<PlayerId>> {
        let mut at=vec![Vec::new();locations];
        for player in players.iter().filter(|player|counted(player)) {at[player.body.location.index()].push(player.id);}
        at
    }
    fn keepers(players:&[Player])->Vec<PlayerId> {players.iter().filter(|player|player.counter.is_some()).map(|player|player.id).collect()}
    fn treating(players:&[Player])->Vec<PlayerId> {players.iter().filter(|player|under_a_medic(player)).map(|player|player.id).collect()}
}

fn bucket(buckets:&mut Vec<Vec<PlayerId>>,location:LocationId)->&mut Vec<PlayerId> {
    if location.index()>=buckets.len() {buckets.resize_with(location.index()+1,Vec::new);}
    &mut buckets[location.index()]
}
fn file(bucket:&mut Vec<PlayerId>,id:PlayerId,listed:bool) {
    match (bucket.binary_search(&id),listed) {(Err(place),true)=>bucket.insert(place,id),(Ok(place),false)=>{bucket.remove(place);},_=>{}}
}
/// Whether someone can be met where they stand: alive and not on the road.
fn settled(player:&Player)->bool {player.is_alive()&&!matches!(player.activity.as_ref().map(|activity|&activity.action),Some(a2_protocol::Action::Travel {..}))}

fn under_a_medic(player:&Player)->bool {matches!(player.activity.as_ref().map(|activity|&activity.action),Some(a2_protocol::Action::Treat {care:a2_protocol::Care::Medic {..},..}))}

impl World {
    /// Everyone at `location` who is alive and not travelling, in id order.
    pub(crate) fn settled_at(&self,location:LocationId)->Cow<'_,[PlayerId]> {
        if self.presence.running>0 {
            return Cow::Borrowed(self.presence.settled.get(location.index()).map_or(&[][..],|bucket|bucket.as_slice()));
        }
        Cow::Owned(self.players.iter().filter(|player|player.body.location==location&&settled(player)).map(|player|player.id).collect())
    }
    /// Keeps who is settled where up to date after `id` starts or ends an activity or dies.
    pub(crate) fn activity_changed(&mut self,id:PlayerId) {
        if self.presence.running==0 {return;}
        let player=&self.players[id.index()];let (location,listed)=(player.body.location,settled(player));
        file(bucket(&mut self.presence.settled,location),id,listed);
    }
    pub(crate) fn players_at(&self,location:LocationId)->Cow<'_,[PlayerId]> {
        if self.presence.running>0 {
            return Cow::Borrowed(self.presence.at.get(location.index()).map_or(&[][..],|bucket|bucket.as_slice()));
        }
        Cow::Owned(self.players.iter().filter(|player|player.body.location==location).map(|player|player.id).collect())
    }
    /// Everyone who keeps a counter, in id order.
    pub(crate) fn counter_keepers(&self)->Cow<'_,[PlayerId]> {
        if self.presence.running>0 {return Cow::Borrowed(&self.presence.keepers);}
        Cow::Owned(Presence::keepers(&self.players))
    }
    /// Everyone who may be under a medic's care, in id order: all who are, and perhaps some whose course has ended.
    pub(crate) fn maybe_under_a_medic(&self)->Cow<'_,[PlayerId]> {
        if self.presence.running>0 {return Cow::Borrowed(&self.presence.treating);}
        Cow::Owned(Presence::treating(&self.players))
    }
    pub(crate) fn medic_course_started(&mut self,patients:&[PlayerId]) {
        if self.presence.running==0 {return;}
        for &id in patients {if let Err(place)=self.presence.treating.binary_search(&id) {self.presence.treating.insert(place,id);}}
    }
    pub(crate) fn kept_counter(&mut self,id:PlayerId,keeps:bool) {
        if self.presence.running==0 {return;}
        match (self.presence.keepers.binary_search(&id),keeps) {(Err(place),true)=>self.presence.keepers.insert(place,id),(Ok(place),false)=>{self.presence.keepers.remove(place);},_=>{}}
    }
    pub(crate) fn place_player(&mut self,id:PlayerId,to:LocationId) {
        let from=self.players[id.index()].body.location;
        if from==to {return;}
        if self.presence.running>0 {
            file(bucket(&mut self.presence.at,from),id,false);file(bucket(&mut self.presence.at,to),id,true);
            let listed=settled(&self.players[id.index()]);
            file(bucket(&mut self.presence.settled,from),id,false);file(bucket(&mut self.presence.settled,to),id,listed);
        }
        self.players[id.index()].body.location=to;
    }
    pub(crate) fn begin_presence(&mut self) {
        if self.presence.running==0 {self.presence.at=Presence::rebuilt(&self.players,self.content.locations.len(),|_|true);self.presence.settled=Presence::rebuilt(&self.players,self.content.locations.len(),settled);self.presence.keepers=Presence::keepers(&self.players);self.presence.treating=Presence::treating(&self.players);}
        self.presence.running+=1;
    }
    pub(crate) fn end_presence(&mut self) {
        self.presence.running-=1;
        debug_assert!(self.presence.running>0||self.validate_presence().is_ok(),"presence differs from where players stand");
    }
    pub(crate) fn validate_presence(&self)->Result<(),String> {
        let expected=Presence::rebuilt(&self.players,self.content.locations.len(),|_|true);
        for (at,bucket) in expected.iter().enumerate() {
            if self.presence.at.get(at).map_or(&[][..],|held|held.as_slice())!=bucket.as_slice() {return Err(format!("presence at location {at} differs from where players stand"));}
        }
        let expected=Presence::rebuilt(&self.players,self.content.locations.len(),settled);
        for (at,bucket) in expected.iter().enumerate() {
            if self.presence.settled.get(at).map_or(&[][..],|held|held.as_slice())!=bucket.as_slice() {return Err(format!("who is settled at location {at} differs from who is alive there and not travelling"));}
        }
        if self.presence.keepers!=Presence::keepers(&self.players) {return Err("counter keepers differ from who keeps a counter".into());}
        if Presence::treating(&self.players).iter().any(|id|self.presence.treating.binary_search(id).is_err()) {return Err("someone under a medic's care is not among those who may be".into());}
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::World;
    use a2_base::ids::{LocationId,PlayerId};

    #[test]
    fn who_is_here_follows_every_move_in_id_order_and_is_rebuilt_from_where_people_stand() {
        let content=crate::tests::fixture();
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        let (here,there)=(LocationId(0),LocationId(1));
        world.players[0].body.location=there;
        world.begin_presence();
        assert!(world.players_at(there).contains(&PlayerId(0)),"a player moved by hand before the clock runs is found where they stand");
        world.place_player(PlayerId(1),there);
        world.place_player(PlayerId(0),here);
        world.place_player(PlayerId(0),there);
        let scan=|location:LocationId|world.players.iter().filter(|player|player.body.location==location).map(|player|player.id).collect::<Vec<_>>();
        assert_eq!(world.players_at(here).to_vec(),scan(here));
        assert_eq!(world.players_at(there).to_vec(),vec![PlayerId(0),PlayerId(1)]);
        assert_eq!(world.players_at(there).to_vec(),scan(there));
        assert!(world.players_at(there).windows(2).all(|pair|pair[0]<pair[1]),"people are listed in id order");
        world.validate_presence().unwrap();
        world.end_presence();
        world.players[1].body.location=here;
        assert!(world.players_at(here).contains(&PlayerId(1))&&!world.players_at(there).contains(&PlayerId(1)),"outside the clock a hand-moved player is still found");
    }
}
