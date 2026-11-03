use crate::state::Player;
use crate::World;
use a2_base::ids::{LocationId,PlayerId};
use std::borrow::Cow;

#[derive(Clone,Debug,Default)]
pub(crate) struct Presence {at:Vec<Vec<PlayerId>>,settled:Vec<Vec<PlayerId>>,keepers:Vec<Vec<PlayerId>>,practices:Vec<Vec<PlayerId>>,marked:Vec<PlayerId>,accusing:Vec<Vec<u32>>,treating:Vec<PlayerId>,running:u32}

impl PartialEq for Presence {fn eq(&self,_:&Self)->bool {true}}
impl Eq for Presence {}

impl Presence {
    fn rebuilt(players:&crate::state::PlayerTable,locations:usize,counted:impl Fn(&Player)->bool)->Vec<Vec<PlayerId>> {
        let mut at=vec![Vec::new();locations];
        for player in players.iter().filter(|player|counted(player)) {at[player.body.location.index()].push(player.id);}
        at
    }
    fn by_place(players:&crate::state::PlayerTable,locations:usize,place:impl Fn(&Player)->Option<LocationId>)->Vec<Vec<PlayerId>> {
        let mut at=vec![Vec::new();locations];
        for player in players {if let Some(location)=place(player) {at[location.index()].push(player.id);}}
        at
    }
    fn keepers(players:&crate::state::PlayerTable,locations:usize)->Vec<Vec<PlayerId>> {Self::by_place(players,locations,|player|player.counter.as_ref().map(|counter|counter.at))}
    fn practices(players:&crate::state::PlayerTable,locations:usize)->Vec<Vec<PlayerId>> {Self::by_place(players,locations,|player|player.medicine.practice)}
    fn accusing(crimes:&crate::crime::CrimeState,players:usize)->Vec<Vec<u32>> {
        let mut by=vec![Vec::new();players];
        for (index,accusation) in crimes.accusations.iter().enumerate() {by[accusation.accuser.index()].push(u32::try_from(index).expect("accusations fit"));}
        by
    }
    fn marked(players:&crate::state::PlayerTable)->Vec<PlayerId> {players.iter().filter(|player|player.renown.mark!=a2_protocol::Mark::Clear).map(|player|player.id).collect()}
    fn treating(players:&crate::state::PlayerTable)->Vec<PlayerId> {players.iter().filter(|player|under_a_medic(player)).map(|player|player.id).collect()}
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

/// What a person contributes to the presence buckets, small enough to hold while a copy's
/// entry is merged into the world's.
#[derive(Clone, Copy)]
pub(crate) struct PresenceFacts {id:PlayerId,location:LocationId,settled:bool,keeper:Option<LocationId>,practice:Option<LocationId>,marked:bool,treated:bool}
impl PresenceFacts {
    pub(crate) fn of(player:&Player)->Self {Self {id:player.id,location:player.body.location,settled:settled(player),keeper:player.counter.as_ref().map(|counter|counter.at),practice:player.medicine.practice,marked:player.renown.mark!=a2_protocol::Mark::Clear,treated:under_a_medic(player)}}
}
impl Presence {
    /// Files one person again after a company's copy wrote them.
    pub(crate) fn reflect(&mut self,before:PresenceFacts,after:PresenceFacts) {
        if self.running==0 {return;}
        if before.location!=after.location {file(bucket(&mut self.at,before.location),before.id,false);file(bucket(&mut self.at,after.location),after.id,true);}
        if before.location!=after.location||before.settled!=after.settled {file(bucket(&mut self.settled,before.location),before.id,false);file(bucket(&mut self.settled,after.location),after.id,after.settled);}
        if before.keeper!=after.keeper {if let Some(at)=before.keeper {file(bucket(&mut self.keepers,at),before.id,false);}if let Some(at)=after.keeper {file(bucket(&mut self.keepers,at),after.id,true);}}
        if before.practice!=after.practice {if let Some(at)=before.practice {file(bucket(&mut self.practices,at),before.id,false);}if let Some(at)=after.practice {file(bucket(&mut self.practices,at),after.id,true);}}
        if before.marked!=after.marked {file(&mut self.marked,after.id,after.marked);}
        if before.treated!=after.treated {
            if after.treated {if let Err(at)=self.treating.binary_search(&after.id) {self.treating.insert(at,after.id);}}
            else if let Ok(at)=self.treating.binary_search(&after.id) {self.treating.remove(at);}
        }
    }
}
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
    pub(crate) fn counter_keepers_at(&self,location:LocationId)->Cow<'_,[PlayerId]> {
        if self.presence.running>0 {return Cow::Borrowed(self.presence.keepers.get(location.index()).map_or(&[][..],|bucket|bucket.as_slice()));}
        Cow::Owned(self.players.iter().filter(|player|player.counter.as_ref().is_some_and(|counter|counter.at==location)).map(|player|player.id).collect())
    }
    pub(crate) fn practices_at(&self,location:LocationId)->Cow<'_,[PlayerId]> {
        if self.presence.running>0 {return Cow::Borrowed(self.presence.practices.get(location.index()).map_or(&[][..],|bucket|bucket.as_slice()));}
        Cow::Owned(self.players.iter().filter(|player|player.medicine.practice==Some(location)).map(|player|player.id).collect())
    }
    pub(crate) fn accusations_by(&self,id:PlayerId)->Cow<'_,[u32]> {
        if self.presence.running>0 {return Cow::Borrowed(self.presence.accusing.get(id.index()).map_or(&[][..],|made|made.as_slice()));}
        Cow::Owned(Presence::accusing(&self.crimes,self.players.len()).swap_remove(id.index()))
    }
    pub(crate) fn accusation_made(&mut self) {
        if self.presence.running==0 {return;}
        let index=self.crimes.accusations.len().checked_sub(1).expect("an accusation was made");
        let accuser=self.crimes.accusations[index].accuser;
        if accuser.index()>=self.presence.accusing.len() {self.presence.accusing.resize_with(accuser.index()+1,Vec::new);}
        self.presence.accusing[accuser.index()].push(u32::try_from(index).expect("accusations fit"));
    }
    pub(crate) fn marked(&self)->Cow<'_,[PlayerId]> {
        if self.presence.running>0 {return Cow::Borrowed(&self.presence.marked);}
        Cow::Owned(Presence::marked(&self.players))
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
    pub(crate) fn kept_counter(&mut self,id:PlayerId,at:LocationId,keeps:bool) {
        if self.presence.running==0 {return;}
        file(bucket(&mut self.presence.keepers,at),id,keeps);
    }
    pub(crate) fn set_practice(&mut self,id:PlayerId,practice:Option<LocationId>) {
        let kept=std::mem::replace(&mut self.players[id.index()].medicine.practice,practice);
        if self.presence.running==0 {return;}
        if let Some(at)=kept {file(bucket(&mut self.presence.practices,at),id,false);}
        if let Some(at)=practice {file(bucket(&mut self.presence.practices,at),id,true);}
    }
    pub(crate) fn set_mark(&mut self,id:PlayerId,mark:a2_protocol::Mark) {
        self.players[id.index()].renown.mark=mark;
        self.wanted_board.take();
        if self.presence.running==0 {return;}
        file(&mut self.presence.marked,id,mark!=a2_protocol::Mark::Clear);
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
        self.enter_scene(id,Some(from));
    }
    pub(crate) fn begin_presence(&mut self) {
        if self.presence.running==0 {self.presence.at=Presence::rebuilt(&self.players,self.content.locations.len(),|_|true);self.presence.settled=Presence::rebuilt(&self.players,self.content.locations.len(),settled);self.presence.keepers=Presence::keepers(&self.players,self.content.locations.len());self.presence.practices=Presence::practices(&self.players,self.content.locations.len());self.presence.marked=Presence::marked(&self.players);self.presence.accusing=Presence::accusing(&self.crimes,self.players.len());self.presence.treating=Presence::treating(&self.players);}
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
        let filed=|buckets:&[Vec<PlayerId>],expected:&[Vec<PlayerId>]|expected.iter().enumerate().all(|(at,bucket)|buckets.get(at).map_or(&[][..],|held|held.as_slice())==bucket.as_slice())&&buckets.iter().skip(expected.len()).all(Vec::is_empty);
        if !filed(&self.presence.keepers,&Presence::keepers(&self.players,self.content.locations.len())) {return Err("counter keepers differ from who keeps a counter where".into());}
        if !filed(&self.presence.practices,&Presence::practices(&self.players,self.content.locations.len())) {return Err("practices differ from who keeps a practice where".into());}
        if self.presence.marked!=Presence::marked(&self.players) {return Err("the marked differ from who bears a mark".into());}
        let accusing=Presence::accusing(&self.crimes,self.players.len());
        if accusing.iter().enumerate().any(|(at,made)|self.presence.accusing.get(at).map_or(&[][..],|held|held.as_slice())!=made.as_slice())||self.presence.accusing.iter().skip(accusing.len()).any(|made|!made.is_empty()) {return Err("accusations filed by accuser differ from the crime records".into());}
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
