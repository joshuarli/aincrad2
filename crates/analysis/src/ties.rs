//! Who knew whom: how people stand toward one another, what passed between them, and the
//! groups they formed. A tie is weighed by what happened between two people and never by
//! how often they met. Each kind of thing that passed counts its authored significance,
//! less the commoner that kind of thing is in this world (as a notable work is weighed:
//! times `(limit + 1) / (limit + times)`, the limit one for every ten people), so a rescue
//! outweighs any number of refusals in a world where everyone refuses everyone; and it
//! counts once more each time its count doubles. Talk is counted and weighs nothing.
//! Everything is read from the chronicle and the world's records; nothing is resolved again.
use std::collections::{BTreeMap,BTreeSet};
use a2_base::{SimTime,ids::{BossId,DwellingId,EventId,FightId,LocationId,MonsterId,PlayerId,RaidId}};
use a2_content::{Content,runtime::ChronicleName};
use a2_sim::{World,bridge::FightResult,state::Life};

/// How one person stands toward another as the world keeps it now.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Standing {pub familiarity:i32,pub trust:i32,pub affinity:i32,pub respect:i32,pub friend:bool,pub last_contact:u32}
/// The word one scale reads most people's ties in, and how many of the ties it reads.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Crowding {pub scale:&'static str,pub word:String,pub held:u32,pub of:u32}

/// For warmth, trust and respect, the rung that holds most of the ties a world's people
/// keep in mind (those they have any familiarity with). A rung most ties share tells a
/// reader nothing about any one of them.
pub fn descriptor_crowding(world:&World,content:&Content)->Vec<Crowding> {
    use crate::scales;
    use a2_content::runtime::ScaleName;
    let mut held=[BTreeMap::<String,u32>::new(),BTreeMap::new(),BTreeMap::new()];let mut of=0u32;
    for player in &world.players {
        for (_,standing) in standings(world,player.id).into_iter().filter(|(_,standing)|standing.familiarity>0) {
            of+=1;
            for (counts,word) in held.iter_mut().zip([scales::read(content,ScaleName::Warmth,standing.affinity).short(),scales::read(content,ScaleName::Trust,standing.trust).short(),scales::read(content,ScaleName::Respect,standing.respect).short()]) {*counts.entry(word).or_default()+=1;}
        }
    }
    ["warmth","trust","respect"].into_iter().zip(held).filter_map(|(scale,counts)|counts.into_iter().max_by_key(|(word,count)|(*count,std::cmp::Reverse(word.clone()))).map(|(word,held)|Crowding {scale,word,held,of})).collect()
}

/// The one place the relationship record is read: whoever `from` keeps a record of,
/// ascending, with how they stand toward each.
pub fn standings(world:&World,from:PlayerId)->Vec<(PlayerId,Standing)> {
    world.players[from.index()].relations.iter().map(|edge|(edge.to,Standing {familiarity:i32::from(edge.familiarity.get()),trust:i32::from(edge.trust.get()),affinity:i32::from(edge.affinity.get()),respect:i32::from(edge.respect.get()),friend:edge.friend,last_contact:edge.last_contact})).collect()
}
/// How many people someone still has any familiarity with.
pub fn acquaintances(world:&World,from:PlayerId)->usize {standings(world,from).iter().filter(|(_,standing)|standing.familiarity>0).count()}

/// One kind of thing that passed between two people, as the one whose tie it is lived it.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum Bond {Befriended,HuntedWith,SavedBy,Saved,LeftBehindBy,LeftBehind,Traded,SoldKnowledgeTo,BoughtKnowledgeFrom,KeptWordTo,WordKeptBy,BrokeWordTo,WordBrokenBy,TurnedAway,TurnedAwayBy,MovedInWith,JoinedBy,MovedOutOn,LeftBy,Mourned,MournedBy,Tended,TendedBy,MisledBy,Misled,KeptCompany,Taught,TaughtBy,NamedHeir,NamedHeirBy,InheritedFrom,LeftTo,Wed,Intimate,DateKept,Steadied,SteadiedBy,Widowed,LeftWidowed,Separated,SeparatedBy,Unfaithful,Betrayed,Dueled,Killed,KilledBy}
/// What sort of tie a bond makes, for a drawing that tells sorts apart.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum Sort {Warm,Party,House,Trade,Harm,Loss}
/// How a bond reads for the tie: warm, harmful, or neither.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Valence {Warm,Harm,Neutral}
impl Bond {
    /// The bond named as a template key: `saved-by`, `broke-word-to`.
    pub fn name(self)->&'static str {
        match self {
            Self::Befriended=>"befriended",Self::HuntedWith=>"hunted-with",Self::SavedBy=>"saved-by",Self::Saved=>"saved",Self::LeftBehindBy=>"left-behind-by",Self::LeftBehind=>"left-behind",
            Self::Traded=>"traded",Self::SoldKnowledgeTo=>"sold-knowledge-to",Self::BoughtKnowledgeFrom=>"bought-knowledge-from",Self::KeptWordTo=>"kept-word-to",Self::WordKeptBy=>"word-kept-by",
            Self::BrokeWordTo=>"broke-word-to",Self::WordBrokenBy=>"word-broken-by",Self::TurnedAway=>"turned-away",Self::TurnedAwayBy=>"turned-away-by",Self::MovedInWith=>"moved-in-with",
            Self::JoinedBy=>"joined-by",Self::MovedOutOn=>"moved-out-on",Self::LeftBy=>"left-by",Self::Mourned=>"mourned",Self::MournedBy=>"mourned-by",Self::Tended=>"tended",Self::TendedBy=>"tended-by",
            Self::MisledBy=>"misled-by",Self::Misled=>"misled",Self::KeptCompany=>"kept-company",Self::Taught=>"taught",Self::TaughtBy=>"taught-by",Self::NamedHeir=>"named-heir",
            Self::NamedHeirBy=>"named-heir-by",Self::InheritedFrom=>"inherited-from",Self::LeftTo=>"left-to",
            Self::Wed=>"wed",Self::Intimate=>"intimate",Self::DateKept=>"date-kept",Self::Steadied=>"steadied",Self::SteadiedBy=>"steadied-by",
            Self::Widowed=>"widowed",Self::LeftWidowed=>"left-widowed",Self::Separated=>"separated",Self::SeparatedBy=>"separated-by",Self::Unfaithful=>"unfaithful",Self::Betrayed=>"betrayed",Self::Dueled=>"dueled",Self::Killed=>"killed",Self::KilledBy=>"killed-by",
        }
    }
    /// The same act as the other party lived it: every act is seen from either side.
    pub fn mirror(self)->Bond {
        match self {
            Self::Befriended|Self::HuntedWith|Self::Traded|Self::KeptCompany|Self::Wed|Self::Intimate|Self::DateKept|Self::Dueled=>self,
            Self::SavedBy=>Self::Saved,Self::Saved=>Self::SavedBy,Self::LeftBehindBy=>Self::LeftBehind,Self::LeftBehind=>Self::LeftBehindBy,
            Self::SoldKnowledgeTo=>Self::BoughtKnowledgeFrom,Self::BoughtKnowledgeFrom=>Self::SoldKnowledgeTo,Self::KeptWordTo=>Self::WordKeptBy,Self::WordKeptBy=>Self::KeptWordTo,
            Self::BrokeWordTo=>Self::WordBrokenBy,Self::WordBrokenBy=>Self::BrokeWordTo,Self::TurnedAway=>Self::TurnedAwayBy,Self::TurnedAwayBy=>Self::TurnedAway,
            Self::MovedInWith=>Self::JoinedBy,Self::JoinedBy=>Self::MovedInWith,Self::MovedOutOn=>Self::LeftBy,Self::LeftBy=>Self::MovedOutOn,Self::Mourned=>Self::MournedBy,Self::MournedBy=>Self::Mourned,
            Self::Tended=>Self::TendedBy,Self::TendedBy=>Self::Tended,Self::MisledBy=>Self::Misled,Self::Misled=>Self::MisledBy,Self::Taught=>Self::TaughtBy,Self::TaughtBy=>Self::Taught,
            Self::NamedHeir=>Self::NamedHeirBy,Self::NamedHeirBy=>Self::NamedHeir,Self::InheritedFrom=>Self::LeftTo,Self::LeftTo=>Self::InheritedFrom,
            Self::Steadied=>Self::SteadiedBy,Self::SteadiedBy=>Self::Steadied,
            Self::Widowed=>Self::LeftWidowed,Self::LeftWidowed=>Self::Widowed,Self::Separated=>Self::SeparatedBy,Self::SeparatedBy=>Self::Separated,
            Self::Unfaithful=>Self::Betrayed,Self::Betrayed=>Self::Unfaithful,Self::Killed=>Self::KilledBy,Self::KilledBy=>Self::Killed,
        }
    }
    /// Whether the other person did this to the one whose tie it is. Acts that are shared are neither.
    pub fn received(self)->Option<bool> {
        match self {
            Self::SavedBy|Self::LeftBehindBy|Self::WordKeptBy|Self::WordBrokenBy|Self::TurnedAwayBy|Self::JoinedBy|Self::LeftBy|Self::MournedBy|Self::TendedBy|Self::MisledBy|Self::TaughtBy|Self::NamedHeirBy|Self::BoughtKnowledgeFrom|Self::InheritedFrom|Self::SteadiedBy|Self::LeftWidowed|Self::SeparatedBy|Self::Betrayed|Self::KilledBy=>Some(true),
            Self::Saved|Self::LeftBehind|Self::KeptWordTo|Self::BrokeWordTo|Self::TurnedAway|Self::MovedInWith|Self::MovedOutOn|Self::Mourned|Self::Tended|Self::Misled|Self::Taught|Self::NamedHeir|Self::SoldKnowledgeTo|Self::LeftTo|Self::Steadied|Self::Widowed|Self::Separated|Self::Unfaithful|Self::Killed=>Some(false),
            Self::Befriended|Self::HuntedWith|Self::Traded|Self::KeptCompany|Self::Wed|Self::Intimate|Self::DateKept|Self::Dueled=>None,
        }
    }
    pub fn valence(self)->Valence {
        match self {
            Self::Befriended|Self::SavedBy|Self::Saved|Self::KeptWordTo|Self::WordKeptBy|Self::Tended|Self::TendedBy|Self::KeptCompany|Self::Taught|Self::TaughtBy|Self::NamedHeir|Self::NamedHeirBy|Self::InheritedFrom|Self::LeftTo|Self::Wed|Self::Intimate|Self::DateKept|Self::Steadied|Self::SteadiedBy=>Valence::Warm,
            // A proposal turned down is how a crowded world says no, and is no harm to a tie: faith broken, abandonment and lies are.
            Self::LeftBehindBy|Self::LeftBehind|Self::BrokeWordTo|Self::WordBrokenBy|Self::Unfaithful|Self::Betrayed|Self::Dueled|Self::Killed|Self::KilledBy=>Valence::Harm,
            _=>Valence::Neutral,
        }
    }
    pub fn sort(self)->Sort {
        match self {
            Self::Befriended|Self::SavedBy|Self::Saved|Self::Tended|Self::TendedBy|Self::KeptCompany|Self::Taught|Self::TaughtBy|Self::Wed|Self::Intimate|Self::DateKept|Self::Steadied|Self::SteadiedBy=>Sort::Warm,
            Self::HuntedWith=>Sort::Party,
            Self::MovedInWith|Self::JoinedBy|Self::MovedOutOn|Self::LeftBy=>Sort::House,
            Self::Traded|Self::SoldKnowledgeTo|Self::BoughtKnowledgeFrom|Self::KeptWordTo|Self::WordKeptBy|Self::MisledBy|Self::Misled=>Sort::Trade,
            Self::LeftBehindBy|Self::LeftBehind|Self::BrokeWordTo|Self::WordBrokenBy|Self::TurnedAway|Self::TurnedAwayBy|Self::Separated|Self::SeparatedBy|Self::Unfaithful|Self::Betrayed|Self::Dueled|Self::Killed|Self::KilledBy=>Sort::Harm,
            Self::Mourned|Self::MournedBy|Self::NamedHeir|Self::NamedHeirBy|Self::InheritedFrom|Self::LeftTo|Self::Widowed|Self::LeftWidowed=>Sort::Loss,
        }
    }
}

/// One kind of thing that passed, how often, the first and last events of it, and what it weighs.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Passed {pub bond:Bond,pub count:u32,pub first:EventId,pub last:EventId,pub weight:i64}
/// What one person's history holds of another: everything that passed, heaviest first.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Tie {
    pub other:PlayerId,pub weight:i64,pub passed:Vec<Passed>,
    /// The first event that names both, which is how they met.
    pub met:Option<EventId>,
    /// What passed that was warm or harmful, in the order it happened, a run of one kind once.
    pub seq:Vec<(EventId,Bond)>,
    /// Each promise broken between them, in the order it happened, with which way the breaking went (`BrokeWordTo` by this person,
    /// `WordBrokenBy` by the other).
    pub breaks:Vec<(EventId,Bond)>,
    /// How often the two talked, which weighs nothing.
    pub talked:u32,
    /// The kept fights both were in, ascending.
    pub fights:Vec<FightId>,
    /// When the other died, where this one was still alive then.
    pub outlived:Option<SimTime>,
}
impl Tie {
    /// The sort of tie it mostly is: that of the heaviest thing that passed.
    pub fn sort(&self)->Sort {self.passed.first().map_or(Sort::Warm,|passed|passed.bond.sort())}
}

/// What one kind of thing weighs when it has passed `count` times: once, and once more
/// each time the count doubles.
fn weight(once:i64,count:u32)->i64 {once*i64::from(1+count.ilog2())}
/// What one event of a kind weighs in a world it happened `times` in, in thousandths of
/// its authored significance's unit.
fn rarity(significance:u16,times:u32,limit:u32)->i64 {i64::from(significance)*1000*i64::from(limit+1)/i64::from(limit+times)}

#[derive(Clone,Default)]
struct Raw {passed:Vec<(Bond,u32,EventId,EventId,a2_base::ids::ChronicleKindId)>,talked:u32,met:Option<EventId>,seq:Vec<(EventId,Bond)>,
    /// Every broken promise between the two, in the order it happened, with which way the breaking went.
    breaks:Vec<(EventId,Bond)>}
/// What passed between every two people of a world, read once.
pub struct Ties {by:Vec<BTreeMap<PlayerId,Raw>>,
    /// What one event of each chronicle kind weighs in this world.
    once:Vec<i64>}
impl Ties {
    pub fn new(world:&World,content:&Content)->Self {
        let mut by:Vec<BTreeMap<PlayerId,Raw>>=vec![BTreeMap::new();world.players.len()];
        // Keeping a promise, being turned down, talking and learning a fact happen between strangers and are not how two people met.
        let not_meeting:Vec<a2_base::ids::ChronicleKindId>=[ChronicleName::CommitmentKept,ChronicleName::CommitmentRefused,ChronicleName::Conversation,ChronicleName::FactLearned].into_iter().filter_map(|name|content.runtime.chronicle(name)).collect();
        let mut note=|from:PlayerId,to:PlayerId,bond:Bond,event:EventId,kind:a2_base::ids::ChronicleKindId|{
            if from==to {return;}
            let raw=by[from.index()].entry(to).or_default();
            if !not_meeting.contains(&kind) {raw.met.get_or_insert(event);}
            // The order things happened in, a run of one kind of act told once.
            if bond.valence()!=Valence::Neutral&&raw.seq.last().is_none_or(|last|last.1!=bond) {raw.seq.push((event,bond));}
            if matches!(bond,Bond::BrokeWordTo|Bond::WordBrokenBy) {raw.breaks.push((event,bond));}
            match raw.passed.iter_mut().find(|known|known.0==bond) {Some(known)=>{known.1+=1;known.3=event;},None=>raw.passed.push((bond,1,event,event,kind))}
        };
        let mut talks:Vec<(PlayerId,PlayerId)>=Vec::new();
        let mut times=vec![0u32;content.chronicle_kinds.len()];
        for event in &world.chronicle {
            times[event.kind.index()]+=1;
            let Some(name)=content.runtime.chronicle_name(event.kind) else {continue;};
            let significance=event.kind;
            let Some(&first)=event.actors.first() else {continue;};
            let others=&event.actors[1..];
            // What the first actor lived, then what each other one did.
            let mut both=|ours:Bond,theirs:Bond|for other in others {note(first,*other,ours,event.id,significance);note(*other,first,theirs,event.id,significance);};
            match name {
                ChronicleName::Conversation=>if let Some(&other)=others.first() {talks.push((first,other));},
                ChronicleName::FriendAdded=>both(Bond::Befriended,Bond::Befriended),
                ChronicleName::Saved=>both(Bond::SavedBy,Bond::Saved),
                ChronicleName::Abandoned=>both(Bond::LeftBehindBy,Bond::LeftBehind),
                ChronicleName::FairTrade=>both(Bond::Traded,Bond::Traded),
                ChronicleName::FactSold=>both(Bond::SoldKnowledgeTo,Bond::BoughtKnowledgeFrom),
                ChronicleName::CommitmentBroken=>both(Bond::BrokeWordTo,Bond::WordBrokenBy),
                ChronicleName::CommitmentRefused=>both(Bond::TurnedAway,Bond::TurnedAwayBy),
                // A dormitory is where many people sleep and is the household's to tell; two who chose each other is a tie.
                ChronicleName::HouseholdFormed=>if event.actors.len()<=2 {both(Bond::MovedInWith,Bond::JoinedBy)},
                ChronicleName::HouseholdSplit=>if event.actors.len()<=2 {both(Bond::MovedOutOn,Bond::LeftBy)},
                ChronicleName::Grief=>both(Bond::Mourned,Bond::MournedBy),
                ChronicleName::Treated|ChronicleName::PatientSeen|ChronicleName::InfectionCuredBy|ChronicleName::LimbTakenBy|ChronicleName::BleedingStoppedBy|ChronicleName::ProstheticMade=>both(Bond::Tended,Bond::TendedBy),
                ChronicleName::Misinformed=>both(Bond::MisledBy,Bond::Misled),
                ChronicleName::OutingKept|ChronicleName::FeastKept|ChronicleName::Spar=>both(Bond::KeptCompany,Bond::KeptCompany),
                ChronicleName::LessonGiven=>both(Bond::Taught,Bond::TaughtBy),
                ChronicleName::HeirNamed=>both(Bond::NamedHeir,Bond::NamedHeirBy),
                ChronicleName::HomeInherited=>both(Bond::InheritedFrom,Bond::LeftTo),
                ChronicleName::Wedding=>both(Bond::Wed,Bond::Wed),
                // The survivor is recorded before the one who died, and whoever ended a marriage before the spouse.
                ChronicleName::Widowed=>both(Bond::Widowed,Bond::LeftWidowed),
                ChronicleName::Separated=>both(Bond::Separated,Bond::SeparatedBy),
                // The vow is broken against the spouse of the unfaithful one, who is not among the event's actors: the marriage names them.
                ChronicleName::FidelityBreached=>if let Some(spouse)=world.marriages.iter().find(|bond|i64::from(bond.id.0)==i64::from(event.value)).and_then(|bond|bond.other(first)) {note(first,spouse,Bond::Unfaithful,event.id,significance);note(spouse,first,Bond::Betrayed,event.id,significance);},
                ChronicleName::Duel=>if let Some(&opponent)=others.first() {note(first,opponent,Bond::Dueled,event.id,significance);note(opponent,first,Bond::Dueled,event.id,significance);},
                ChronicleName::KilledPlayer=>both(Bond::Killed,Bond::KilledBy),
                ChronicleName::IntimacyShared=>both(Bond::Intimate,Bond::Intimate),
                ChronicleName::DateKept=>both(Bond::DateKept,Bond::DateKept),
                // Whoever put heart back into a companion steadied them; the companion was steadied by them.
                ChronicleName::Heartened=>both(Bond::Steadied,Bond::SteadiedBy),
                // A word kept is kept to the other party of the agreement, whoever else the event names.
                ChronicleName::CommitmentKept=>if let Some(agreement)=event.commitment.and_then(|id|world.standing.commitments.get(id.index())) {
                    let other=if agreement.created_by==first {agreement.recipient} else {agreement.created_by};
                    note(first,other,Bond::KeptWordTo,event.id,significance);note(other,first,Bond::WordKeptBy,event.id,significance);
                },
                // Everyone who hunted in one party hunted with each of the others.
                ChronicleName::PartyHunt=>{
                    let mut members=event.actors.clone();members.sort();members.dedup();
                    for a in &members {for b in &members {note(*a,*b,Bond::HuntedWith,event.id,significance);}}
                },
                _=>{},
            }
        }
        for (a,b) in talks {
            for (from,to) in [(a,b),(b,a)] {let raw=by[from.index()].entry(to).or_default();raw.talked+=1;}
        }
        let limit=crate::works::rare_limit(world.players.len());
        let once=content.chronicle_kinds.iter().zip(&times).map(|(kind,times)|rarity(kind.significance,*times,limit)).collect();
        Self {by,once}
    }
    /// The people who mattered to someone, heaviest tie first; equal weights go to a friend, then to the lower id.
    pub fn of(&self,world:&World,player:PlayerId)->Vec<Tie> {
        let me=&world.players[player.index()];
        let ended=|who:PlayerId|match world.players[who.index()].life {Life::Dead {at,..}=>Some(at),Life::Alive=>None};
        let friends:BTreeSet<PlayerId>=standings(world,player).into_iter().filter(|(_,standing)|standing.friend).map(|(to,_)|to).collect();
        let mut ties:Vec<Tie>=self.by[player.index()].iter().filter(|(_,raw)|!raw.passed.is_empty()).map(|(other,raw)|{
            let mut passed:Vec<Passed>=raw.passed.iter().map(|(bond,count,first,last,kind)|Passed {bond:*bond,count:*count,first:*first,last:*last,weight:weight(self.once[kind.index()],*count)}).collect();
            passed.sort_by_key(|passed|(std::cmp::Reverse(passed.weight),passed.bond));
            let fights=world.fights.iter().filter(|fight|fight.players.contains(&player)&&fight.players.contains(other)).map(|fight|fight.id).collect();
            let outlived=ended(*other).filter(|at|ended(me.id).is_none_or(|mine|mine>*at));
            Tie {other:*other,weight:passed.iter().map(|passed|passed.weight).sum(),passed,met:raw.met,seq:raw.seq.clone(),breaks:raw.breaks.clone(),talked:raw.talked,fights,outlived}
        }).collect();
        ties.sort_by_key(|tie|(std::cmp::Reverse(tie.weight),!friends.contains(&tie.other),tie.other));
        ties
    }
}

/// How many hunts together make a roster a company worth a sheet: more than a few.
pub const COMPANY_HUNTS:u32=4;
/// How long after their last hunt together a falling-out among a company is what ended it: a
/// quarrel weeks later explains nothing about a company that had stopped hunting.
pub const QUARREL_WINDOW:u32=1440;
/// What one of them did to another in a falling-out.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Wrong {
    /// Ran from a fight and left the other on the ground.
    LeftOnTheGround,
    /// Did not keep a promise made to the other.
    BrokenWord,
}
/// How a company's hunting together stopped. A party's routine dissolution says nothing of why
/// it stopped, so only a death, a recorded wrong between two of them, one of them recorded leaving the party, or still being together is told.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Ended {
    /// Every one of them is alive and in one party at the world's moment.
    Together,
    /// One of them died, on or after their last hunt together.
    Died {who:PlayerId,at:SimTime},
    /// One of them wronged another within a day of their last hunt together, as the chronicle records it.
    Quarrel {wrong:Wrong,by:PlayerId,against:PlayerId,at:SimTime,event:EventId},
    /// One of them is recorded leaving their party within a day of their last hunt together.
    Left {who:PlayerId,at:SimTime},
    /// Nobody died and no wrong or leaving is recorded: they have not hunted together since.
    Apart,
}
/// What a company's people did for and with each other besides hunting, from the chronicle
/// events that name only members of the roster.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct Shared {
    /// Who put heart back into whom while they were hunting, and how often: (steadier, steadied, times), ascending.
    pub steadied:Vec<(PlayerId,PlayerId,u32)>,
    /// Dates kept between two of them.
    pub dates:u32,
    /// Marriages between two of them, with the day: (when, first spouse, second spouse).
    pub weddings:Vec<(SimTime,PlayerId,PlayerId)>,
    /// Who named whom heir: (when, owner, heir).
    pub heirs:Vec<(SimTime,PlayerId,PlayerId)>,
}
/// The same people hunting in one party, more than a few times: exactly this roster and
/// nobody else, each hunt one `party-hunt` event.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Company {
    /// Ascending.
    pub members:Vec<PlayerId>,
    /// Every hunt together, in order.
    pub hunts:Vec<EventId>,
    /// The fights won across those hunts.
    pub wins:u32,pub first:SimTime,pub last:SimTime,
    /// Where they hunted and how often, most first.
    pub grounds:Vec<(LocationId,u32)>,
    /// The kept fights exactly these people fought, ascending.
    pub fights:Vec<FightId>,
    /// What they hunted and how often, most first, from the hunts the chronicle records of exactly these people.
    pub prey:Vec<(MonsterId,u32)>,
    pub shared:Shared,
    pub ended:Ended,
}
/// Every company of a world, the most hunts first; equal counts by roster.
pub fn companies(world:&World,content:&Content)->Vec<Company> {
    let Some(hunt)=content.runtime.chronicle(ChronicleName::PartyHunt) else {return Vec::new();};
    let mut rosters=BTreeMap::<Vec<PlayerId>,Vec<&a2_sim::state::ChronicleEvent>>::new();
    for event in world.chronicle.iter().filter(|event|event.kind==hunt) {
        let mut members=event.actors.clone();members.sort();members.dedup();
        if members.len()>=2 {rosters.entry(members).or_default().push(event);}
    }
    // The few kinds of event that say what a company's people were to one another, read once.
    let named=|name:ChronicleName|content.runtime.chronicle(name);
    let (heartened,dated,wed,heir,abandoned,broke,left)=(named(ChronicleName::Heartened),named(ChronicleName::DateKept),named(ChronicleName::Wedding),named(ChronicleName::HeirNamed),named(ChronicleName::Abandoned),named(ChronicleName::CommitmentBroken),named(ChronicleName::PartyLeft));
    let between:Vec<&a2_sim::state::ChronicleEvent>=world.chronicle.iter().filter(|event|[heartened,dated,wed,heir,abandoned,broke,left].contains(&Some(event.kind))).collect();
    let hunted=named(ChronicleName::Hunt);
    let mut found:Vec<Company>=rosters.into_iter().filter(|(_,hunts)|hunts.len()>=COMPANY_HUNTS as usize).map(|(members,hunts)|{
        let (first,last)=(hunts[0].time,hunts[hunts.len()-1].time);
        let mut grounds=BTreeMap::<LocationId,u32>::new();
        for hunt in &hunts {*grounds.entry(hunt.location).or_default()+=1;}
        let mut grounds:Vec<_>=grounds.into_iter().collect();grounds.sort_by_key(|(place,count)|(std::cmp::Reverse(*count),*place));
        let party=world.players[members[0].index()].party;
        let together=party.is_some()&&members.iter().all(|member|world.players[member.index()].is_alive()&&world.players[member.index()].party==party);
        let died=members.iter().filter_map(|member|match world.players[member.index()].life {Life::Dead {at,..} if at>=last=>Some((at,*member)),_=>None}).min();
        let only_them=|event:&a2_sim::state::ChronicleEvent|event.actors.len()>=2&&event.actors.iter().all(|actor|members.contains(actor));
        let mut shared=Shared::default();
        let mut quarrel=None;
        let mut parted=None;
        for event in between.iter().copied() {
            let kind=Some(event.kind);
            if kind==heartened&&only_them(event)&&event.time>=first&&event.time<=last {
                let pair=(event.actors[0],event.actors[1]);
                match shared.steadied.iter_mut().find(|(by,who,_)|(*by,*who)==pair) {Some(known)=>known.2+=1,None=>shared.steadied.push((pair.0,pair.1,1))}
            } else if kind==dated&&only_them(event) {shared.dates+=1;}
            else if kind==wed&&only_them(event) {shared.weddings.push((event.time,event.actors[0],event.actors[1]));}
            else if kind==heir&&only_them(event) {shared.heirs.push((event.time,event.actors[0],event.actors[1]));}
            else if kind==left&&event.value>=i32::try_from(COMPANY_HUNTS).expect("a count fits")&&event.time>=last&&event.time.0-last.0<=QUARREL_WINDOW&&members.contains(&event.actors[0]) {parted=parted.or(Some((event.actors[0],event.time)));}
            else if event.time>=last&&event.time.0-last.0<=QUARREL_WINDOW&&quarrel.is_none() {
                // The one left on the ground is named first and the one who ran second; the one who broke a promise first and those wronged after.
                let wrong=if kind==abandoned&&only_them(event) {Some((Wrong::LeftOnTheGround,event.actors[1],event.actors[0]))}
                    else if kind==broke&&members.contains(&event.actors[0]) {event.actors[1..].iter().find(|wronged|members.contains(wronged)).map(|wronged|(Wrong::BrokenWord,event.actors[0],*wronged))} else {None};
                quarrel=wrong.map(|(wrong,by,against)|Ended::Quarrel {wrong,by,against,at:event.time,event:event.id});
            }
        }
        shared.steadied.sort();
        let ended=if together {Ended::Together} else {match (died,quarrel) {
            (Some((at,who)),Some(Ended::Quarrel {at:fell_out,..})) if at<=fell_out=>Ended::Died {who,at},
            (_,Some(quarrel))=>quarrel,
            (Some((at,who)),None)=>Ended::Died {who,at},
            (None,None)=>parted.map_or(Ended::Apart,|(who,at)|Ended::Left {who,at}),
        }};
        // What the hunts were against: each hunt of exactly these people records its opponent in the same minute and place.
        let mut prey=BTreeMap::<MonsterId,u32>::new();
        for hunt in &hunts {
            let from=world.chronicle.partition_point(|known|known.time<hunt.time);
            for met in world.chronicle[from..].iter().take_while(|known|known.time==hunt.time).filter(|known|Some(known.kind)==hunted&&known.location==hunt.location) {
                let mut hunters=met.actors.clone();hunters.sort();hunters.dedup();
                if hunters!=members {continue;}
                if let Some(monster)=usize::try_from(met.value).ok().filter(|index|*index<content.monsters.len()).and_then(|index|u16::try_from(index).ok()) {*prey.entry(MonsterId(monster)).or_default()+=1;}
            }
        }
        let mut prey:Vec<_>=prey.into_iter().collect();prey.sort_by_key(|(monster,count)|(std::cmp::Reverse(*count),*monster));
        let fights=world.fights.iter().filter(|fight|{let mut fought=fight.players.clone();fought.sort();fought==members}).map(|fight|fight.id).collect();
        Company {wins:hunts.iter().map(|hunt|u32::try_from(hunt.value.max(0)).expect("wins fit")).sum(),hunts:hunts.iter().map(|hunt|hunt.id).collect(),members,first,last,grounds,fights,prey,shared,ended}
    }).collect();
    found.sort_by_key(|company|(std::cmp::Reverse(company.hunts.len()),company.members.clone()));
    found
}

/// How a tenancy ended.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Leaving {
    /// Left a home others stayed on in.
    MovedOut,
    /// Put out with the rent unpaid.
    PutOut,
    Died,
    /// Gone by this minute: leaving a home nobody else lived in is not recorded, so this
    /// is when they next took a home, or the world's moment.
    GoneBy,
}
/// One person's time in one home.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Tenancy {pub who:PlayerId,pub from:SimTime,pub to:Option<(SimTime,Leaving)>}
/// A home that has held two people at once, and everyone who has lived in it.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Household {
    pub dwelling:DwellingId,
    /// In the order they moved in.
    pub tenancies:Vec<Tenancy>,
    /// The most living there at once.
    pub most:usize,
    /// What the chronicle records of the home, in order.
    pub events:Vec<EventId>,
}
impl Household {
    /// How many different people have lived there.
    pub fn people(&self)->usize {self.tenancies.iter().map(|tenancy|tenancy.who).collect::<BTreeSet<_>>().len()}
    /// Who lives there at the world's moment, ascending.
    pub fn living(&self)->Vec<PlayerId> {let mut living:Vec<_>=self.tenancies.iter().filter(|tenancy|tenancy.to.is_none()).map(|tenancy|tenancy.who).collect();living.sort();living}
}
/// Every household of a world, by dwelling.
pub fn households(world:&World,content:&Content)->Vec<Household> {
    let mut homes:BTreeMap<DwellingId,Household>=BTreeMap::new();
    // Where each person lives as the chronicle is read, so that a move is seen to end the home before.
    let mut at_home:Vec<Option<DwellingId>>=vec![None;world.players.len()];
    let close=|homes:&mut BTreeMap<DwellingId,Household>,dwelling:DwellingId,who:PlayerId,time:SimTime,how:Leaving|{
        if let Some(open)=homes.get_mut(&dwelling).and_then(|home|home.tenancies.iter_mut().find(|tenancy|tenancy.who==who&&tenancy.to.is_none())) {open.to=Some((time,how));}
    };
    for event in &world.chronicle {
        let Some(name)=content.runtime.chronicle_name(event.kind) else {continue;};
        let Some(&first)=event.actors.first() else {continue;};
        if name==ChronicleName::Death {
            if let Some(dwelling)=at_home[first.index()].take() {close(&mut homes,dwelling,first,event.time,Leaving::Died);}
            continue;
        }
        if !matches!(name,ChronicleName::HomeTaken|ChronicleName::HouseholdFormed|ChronicleName::HouseholdSplit|ChronicleName::Evicted|ChronicleName::RentMissed|ChronicleName::HomeFurnished|ChronicleName::HomeInherited|ChronicleName::HeirNamed|ChronicleName::StoreEmptied) {continue;}
        let moved_in=matches!(name,ChronicleName::HomeTaken|ChronicleName::HouseholdFormed);
        // An heir is named to a person and not at a home: it is told where the one who named them lives.
        let dwelling=if name==ChronicleName::HeirNamed {at_home[first.index()]} else {u16::try_from(event.value).ok().map(DwellingId)};
        let Some(dwelling)=dwelling.filter(|dwelling|dwelling.index()<content.dwellings.len()) else {continue;};
        if moved_in&&let Some(before)=at_home[first.index()].filter(|before|*before!=dwelling) {close(&mut homes,before,first,event.time,Leaving::GoneBy);}
        let home=homes.entry(dwelling).or_insert_with(||Household {dwelling,tenancies:Vec::new(),most:0,events:Vec::new()});
        home.events.push(event.id);
        match name {
            ChronicleName::HomeTaken|ChronicleName::HouseholdFormed=>{
                if !home.tenancies.iter().any(|tenancy|tenancy.who==first&&tenancy.to.is_none()) {home.tenancies.push(Tenancy {who:first,from:event.time,to:None});}
                at_home[first.index()]=Some(dwelling);
                home.most=home.most.max(home.tenancies.iter().filter(|tenancy|tenancy.to.is_none()).count());
            },
            ChronicleName::HouseholdSplit=>{at_home[first.index()]=None;close(&mut homes,dwelling,first,event.time,Leaving::MovedOut);},
            ChronicleName::Evicted=>{at_home[first.index()]=None;close(&mut homes,dwelling,first,event.time,Leaving::PutOut);},
            _=>{},
        }
    }
    // Whoever the world no longer has living in a home left it without a record of when.
    for (dwelling,home) in &mut homes {
        let tenants=&world.dwellings[dwelling.index()].tenants;
        for tenancy in home.tenancies.iter_mut().filter(|tenancy|tenancy.to.is_none()&&!tenants.contains(&tenancy.who)) {tenancy.to=Some((world.time,Leaving::GoneBy));}
    }
    homes.into_values().filter(|home|home.most>=2).collect()
}

/// How a raid's company came out of it.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RaidOutcome {
    /// They went in and the boss fell.
    Cleared(SimTime),
    /// They went in and came away with the boss standing.
    Repelled(SimTime),
    /// They broke up without going in.
    BrokeUp,
    /// Still mustered at the world's moment.
    Mustered,
}
/// The company of one raid: who mustered, under whom and against what, and what came of it.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RaidCompany {
    pub raid:RaidId,pub boss:BossId,pub leader:PlayerId,
    /// Who was at the muster, in the order the chronicle names them.
    pub mustered:Vec<PlayerId>,
    pub formed:SimTime,pub muster:EventId,pub place:LocationId,
    /// The calls to a raid that mustered nobody, since the muster before this one.
    pub calls_before:u32,
    /// Who walked away from it, and when.
    pub left:Vec<(PlayerId,SimTime)>,
    /// The kept fights of this raid, ascending.
    pub fights:Vec<FightId>,
    pub outcome:RaidOutcome,
}
/// Every raid that mustered, in the order they did. The world's raids and the chronicle's
/// musters are the same list: a raid is made in the minute its muster is recorded.
pub fn raids(world:&World,content:&Content)->Vec<RaidCompany> {
    let kind=|name|content.runtime.chronicle(name);
    let (Some(formed),called,left)=(kind(ChronicleName::RaidFormed),kind(ChronicleName::RaidAnnounced),kind(ChronicleName::RaidLeft)) else {return Vec::new();};
    let musters:Vec<_>=world.chronicle.iter().filter(|event|event.kind==formed).collect();
    assert_eq!(musters.len(),world.raids.len(),"every raid has its muster in the chronicle");
    let mut calls=0;let mut companies=Vec::new();let mut next=0;
    for event in &world.chronicle {
        if Some(event.kind)==called {calls+=1;}
        if event.kind!=formed {continue;}
        let raid=&world.raids[next];let muster=musters[next];next+=1;
        let until=musters.get(next).map_or(world.time,|later|later.time);
        let walked=world.chronicle[muster.id.index()..].iter().take_while(|later|later.time<=until).filter(|later|Some(later.kind)==left&&later.actors.first().is_some_and(|actor|muster.actors.contains(actor))).map(|later|(later.actors[0],later.time)).collect();
        let fights:Vec<&a2_sim::bridge::FightRecord>=world.fights.iter().filter(|fight|fight.raid==Some(raid.id)).collect();
        let outcome=match fights.last() {
            Some(fight) if fight.result==FightResult::Won&&world.bosses[raid.boss.index()].fallen.is_some_and(|(at,_)|at==fight.time)=>RaidOutcome::Cleared(fight.time),
            Some(fight)=>RaidOutcome::Repelled(fight.time),
            None if raid.active=>RaidOutcome::Mustered,
            None=>RaidOutcome::BrokeUp,
        };
        // The call that mustered them is not one that mustered nobody.
        companies.push(RaidCompany {raid:raid.id,boss:raid.boss,leader:raid.leader,mustered:muster.actors.clone(),formed:muster.time,muster:muster.id,place:muster.location,calls_before:u32::try_from(calls).expect("calls fit").saturating_sub(1),left:walked,fights:fights.iter().map(|fight|fight.id).collect(),outcome});
        calls=0;
    }
    companies
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_run::twelve_days;

    #[test]
    fn a_tie_weighs_what_passed_by_how_rare_it_is_and_once_more_each_time_its_count_doubles() {
        assert_eq!((weight(400,1),weight(400,2),weight(400,3),weight(400,5),weight(400,60)),(400,800,800,1200,2400));
        // With a limit of twenty, the one rescue of a world keeps its whole weight and a refusal among thousands almost none.
        assert_eq!((rarity(500,1,20),rarity(400,20,20),rarity(400,24928,20)),(500_000,210_000,336));
    }

    #[test]
    fn what_passed_between_two_people_is_what_the_chronicle_holds_of_them_and_is_lived_from_both_sides() {
        let (content,world)=twelve_days();
        let ties=Ties::new(world,content);
        let count=|name:ChronicleName|{let kind=content.runtime.chronicle(name).unwrap();world.chronicle.iter().filter(|event|event.kind==kind).count()};
        let mut refused=0;let mut turned_away=0;let mut mattered=0;
        for player in &world.players {
            let mine=ties.of(world,player.id);
            assert!(mine.windows(2).all(|pair|pair[0].weight>=pair[1].weight),"heaviest first");
            for tie in &mine {
                assert!(tie.other!=player.id&&tie.weight>0&&tie.weight==tie.passed.iter().map(|passed|passed.weight).sum::<i64>());
                assert!(tie.passed.windows(2).all(|pair|pair[0].weight>=pair[1].weight),"the weightiest thing that passed is told first");
                for passed in &tie.passed {
                    let (first,last)=(&world.chronicle[passed.first.index()],&world.chronicle[passed.last.index()]);
                    assert!(first.time<=last.time&&passed.count>=1&&(passed.count>1||passed.first==passed.last));
                    // A word kept is kept to the other party of the agreement, who need not be named by the event.
                    if !matches!(passed.bond,Bond::KeptWordTo|Bond::WordKeptBy) {assert!(first.actors.contains(&player.id)&&first.actors.contains(&tie.other),"both were in what passed");}
                    match passed.bond {Bond::TurnedAway=>turned_away+=passed.count as usize,Bond::TurnedAwayBy=>refused+=passed.count as usize,_=>{}}
                }
                // Each side of a tie holds the other's side of everything that passed.
                let theirs=ties.of(world,tie.other).into_iter().find(|back|back.other==player.id).expect("a tie has two ends");
                assert_eq!((theirs.talked,theirs.passed.len(),theirs.fights.clone()),(tie.talked,tie.passed.len(),tie.fights.clone()));
                if let Some(at)=tie.outlived {assert!(matches!(world.players[tie.other.index()].life,Life::Dead {at:died,..} if died==at));}
            }
            mattered+=mine.len();
        }
        let recorded=count(ChronicleName::CommitmentRefused);
        assert!(recorded>0&&mattered>world.players.len());
        assert_eq!((turned_away,refused),(recorded,recorded),"every refusal is one person turning another away");
    }

    #[test]
    fn how_people_stand_is_read_from_the_relationship_record() {
        let (_,world)=twelve_days();
        let player=world.players.iter().find(|player|player.relations.iter().any(|edge|edge.friend)).expect("someone has a friend");
        let read=standings(world,player.id);
        assert_eq!(read.len(),player.relations.len());
        for ((to,standing),edge) in read.iter().zip(&player.relations) {
            assert_eq!((*to,standing.friend,standing.trust,standing.affinity,standing.last_contact),(edge.to,edge.friend,i32::from(edge.trust.get()),i32::from(edge.affinity.get()),edge.last_contact));
        }
        assert_eq!(acquaintances(world,player.id),player.relations.iter().filter(|edge|edge.familiarity.get()>0).count());
    }

    #[test]
    fn a_company_is_one_roster_that_hunted_together_more_than_a_few_times() {
        let (content,world)=twelve_days();
        let found=companies(world,content);
        assert!(!found.is_empty(),"twelve days of this seed have parties that kept hunting");
        assert!(found.windows(2).all(|pair|pair[0].hunts.len()>=pair[1].hunts.len()));
        for company in &found {
            assert!(company.hunts.len()>=COMPANY_HUNTS as usize&&company.members.len()>=2&&company.members.windows(2).all(|pair|pair[0]<pair[1]));
            let mut wins=0;
            for hunt in &company.hunts {
                let event=&world.chronicle[hunt.index()];
                let mut hunters=event.actors.clone();hunters.sort();hunters.dedup();
                assert_eq!(hunters,company.members,"each hunt is of exactly this roster");
                assert!(event.time>=company.first&&event.time<=company.last);wins+=u32::try_from(event.value.max(0)).unwrap();
            }
            assert_eq!((wins,company.grounds.iter().map(|(_,count)|*count as usize).sum::<usize>()),(company.wins,company.hunts.len()));
            match company.ended {
                Ended::Together=>assert!(company.members.iter().all(|member|world.players[member.index()].is_alive()&&world.players[member.index()].party==world.players[company.members[0].index()].party)),
                Ended::Died {who,at}=>assert!(company.members.contains(&who)&&at>=company.last&&!world.players[who.index()].is_alive()),
                Ended::Quarrel {by,against,at,event,..}=>assert!(company.members.contains(&by)&&company.members.contains(&against)&&by!=against&&at>=company.last&&at.0-company.last.0<=QUARREL_WINDOW&&world.chronicle[event.index()].time==at),
                Ended::Left {who,at}=>assert!(company.members.contains(&who)&&at>=company.last&&at.0-company.last.0<=QUARREL_WINDOW),
                Ended::Apart=>assert!(company.members.iter().all(|member|world.players[member.index()].is_alive())),
            }
        }
    }

    #[test]
    fn a_households_open_tenancies_are_the_tenants_the_world_has_in_the_home() {
        let (content,world)=twelve_days();
        let homes=households(world,content);
        assert!(!homes.is_empty(),"people shared homes");
        for home in &homes {
            assert!(home.most>=2&&!home.events.is_empty());
            assert_eq!(home.living(),world.dwellings[home.dwelling.index()].tenants,"{}: who lives there is who the world has there",content.dwellings[home.dwelling.index()].name);
            for tenancy in &home.tenancies {
                if let Some((at,how))=tenancy.to {
                    assert!(at>=tenancy.from&&at<=world.time);
                    if how==Leaving::Died {assert!(matches!(world.players[tenancy.who.index()].life,Life::Dead {at:died,..} if died==at));}
                }
            }
        }
        // Everyone the world has in a shared home has a tenancy in it.
        for (index,_) in world.dwellings.iter().enumerate().filter(|(_,state)|state.tenants.len()>=2) {
            assert!(homes.iter().any(|home|home.dwelling.index()==index),"{} is shared and has a household",content.dwellings[index].name);
        }
    }

    /// The shipped packs with forty people and an empty chronicle to write a small history in.
    fn bare()->(Content,World) {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=40;
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();
        (content,world)
    }
    fn note(content:&Content,world:&mut World,time:u32,kind:&str,actors:&[u32],value:i32) {
        let id=EventId(u32::try_from(world.chronicle.len()).unwrap());
        world.chronicle.push(a2_sim::state::ChronicleEvent {id,time:SimTime(time),kind:content.chronicle_kinds.iter().find(|definition|definition.name==kind).unwrap().id,
            actors:actors.iter().copied().map(PlayerId).collect(),location:LocationId(0),reasons:vec![],item:None,commitment:None,value,expedition:None,fact:None,second:None});
    }

    /// A company is told by what it hunted and where the party ended: the creature most hunts were against, from the hunts the chronicle
    /// records of exactly these people, and one of them leaving a party that had hunted together many times.
    #[test]
    fn a_company_is_told_its_quarry_and_the_leaving_that_ended_a_party_that_had_hunted_together() {
        let (content,mut world)=bare();
        for day in 1..=4 {
            note(&content,&mut world,day*1440,"party-hunt",&[0,1],2);
            // Three of the four hunts were of one creature, the other of another; a hunt of someone else at the same minute is theirs.
            note(&content,&mut world,day*1440,"hunt",&[0,1],if day==4 {1} else {0});
            note(&content,&mut world,day*1440,"hunt",&[5,6],2);
        }
        note(&content,&mut world,4*1440+30,"party-left",&[1],4);
        let company=&companies(&world,&content)[0];
        assert_eq!(company.prey,vec![(a2_base::ids::MonsterId(0),3),(a2_base::ids::MonsterId(1),1)]);
        assert_eq!(company.ended,Ended::Left {who:PlayerId(1),at:SimTime(4*1440+30)});
        let teller=crate::tie_tales::CompanyTeller::new(&world,&content);
        let said=teller.row(company).text;
        assert!(said.contains(&format!("Their quarry was mostly the {}: 3 of 4 hunts.",content.monsters[0].name)),"{said}");
        assert!(said.ends_with(&format!("left the party on day {}; the roster did not hunt again.",SimTime(4*1440+30).day())),"{said}");
    }

    /// A party that breaks up after every outing says nothing of why. A company's end is told only
    /// for a death, a wrong recorded between two of them close to the last hunt, or still being together.
    #[test]
    fn a_company_ends_in_a_death_or_a_recorded_wrong_and_never_in_a_routine_party_leaving() {
        let (content,mut world)=bare();
        for day in 1..=4 {note(&content,&mut world,day*1440,"party-hunt",&[0,1],2);}
        for time in [1500,2000,3000] {note(&content,&mut world,time,"heartened",&[0,1],0);}
        note(&content,&mut world,2500,"heartened",&[1,0],0);
        note(&content,&mut world,3500,"date-kept",&[0,1],0);note(&content,&mut world,3600,"date-kept",&[1,0],0);
        note(&content,&mut world,4000,"wedding",&[0,1],0);
        note(&content,&mut world,4100,"heir-named",&[1,0],0);
        // Someone outside the roster is steadied by one of them, and is no part of the company's record.
        note(&content,&mut world,2200,"heartened",&[0,2],0);
        // The routine end of every outing.
        note(&content,&mut world,4 * 1440 + 30,"party-left",&[1],0);
        let company=&companies(&world,&content)[0];
        assert_eq!((company.members.clone(),company.hunts.len(),company.wins),(vec![PlayerId(0),PlayerId(1)],4,8));
        assert_eq!(company.shared.steadied,vec![(PlayerId(0),PlayerId(1),3),(PlayerId(1),PlayerId(0),1)]);
        assert_eq!((company.shared.dates,company.shared.weddings.clone(),company.shared.heirs.clone()),(2,vec![(SimTime(4000),PlayerId(0),PlayerId(1))],vec![(SimTime(4100),PlayerId(1),PlayerId(0))]));
        assert_eq!(company.ended,Ended::Apart,"walking away from a party is how every outing ends");
        // A promise broken within a day of the last hunt is a recorded wrong.
        note(&content,&mut world,4 * 1440 + 600,"commitment-broken",&[0,1],0);
        let broke=EventId(u32::try_from(world.chronicle.len()).unwrap()-1);
        assert_eq!(companies(&world,&content)[0].ended,Ended::Quarrel {wrong:Wrong::BrokenWord,by:PlayerId(0),against:PlayerId(1),at:SimTime(4 * 1440 + 600),event:broke});
        // Near misses: one weeks later, and one that wronged someone outside the roster.
        let (content,mut world)=bare();
        for day in 1..=4 {note(&content,&mut world,day*1440,"party-hunt",&[0,1],2);}
        note(&content,&mut world,4 * 1440 + 3000,"commitment-broken",&[0,1],0);
        note(&content,&mut world,4 * 1440 + 100,"commitment-broken",&[0,2],0);
        assert_eq!(companies(&world,&content)[0].ended,Ended::Apart);
        // Ran from a fight and left the other on the ground: the one left is named first.
        note(&content,&mut world,4 * 1440 + 200,"abandoned",&[1,0],0);
        assert!(matches!(companies(&world,&content)[0].ended,Ended::Quarrel {wrong:Wrong::LeftOnTheGround,by:PlayerId(0),against:PlayerId(1),..}));
        // A death closer than the quarrel is the end.
        world.players[1].life=Life::Dead {at:SimTime(4 * 1440 + 50),event:EventId(0)};
        assert_eq!(companies(&world,&content)[0].ended,Ended::Died {who:PlayerId(1),at:SimTime(4 * 1440 + 50)});
    }

    /// How two people met is not a promise kept, a proposal turned down, a word or a fact learned
    /// between strangers; a wedding, a date, an intimacy and a steadying are ties of their own.
    #[test]
    fn a_tie_began_with_the_first_thing_that_bound_them_and_holds_weddings_dates_and_steadying() {
        let (content,mut world)=bare();
        note(&content,&mut world,10,"conversation",&[0,1],0);
        note(&content,&mut world,20,"commitment-refused",&[0,1],0);
        note(&content,&mut world,30,"fact-learned",&[0,1],0);
        note(&content,&mut world,40,"date-kept",&[0,1],0);
        note(&content,&mut world,50,"intimacy-shared",&[0,1],0);
        note(&content,&mut world,60,"wedding",&[0,1],0);
        note(&content,&mut world,70,"heartened",&[0,1],0);
        note(&content,&mut world,80,"misinformed",&[0,1],0);
        let ties=Ties::new(&world,&content);
        let mine=ties.of(&world,PlayerId(0));
        let tie=mine.iter().find(|tie|tie.other==PlayerId(1)).expect("a tie");
        assert_eq!(tie.met,Some(EventId(3)),"the date, not the talk or the refusal before it");
        let bonds=|tie:&Tie|{let mut bonds:Vec<Bond>=tie.passed.iter().map(|passed|passed.bond).collect();bonds.sort();bonds};
        let (mut mine_expected,mut theirs_expected)=(vec![Bond::TurnedAway,Bond::Wed,Bond::Intimate,Bond::DateKept,Bond::Steadied,Bond::MisledBy],vec![Bond::TurnedAwayBy,Bond::Wed,Bond::Intimate,Bond::DateKept,Bond::SteadiedBy,Bond::Misled]);
        mine_expected.sort();theirs_expected.sort();
        assert_eq!(bonds(tie),mine_expected);
        assert_eq!(bonds(ties.of(&world,PlayerId(1)).iter().find(|tie|tie.other==PlayerId(0)).unwrap()),theirs_expected);
        // Something that turned out wrong is not a wrong done to anyone.
        assert!(tie.seq.iter().all(|(_,bond)|!matches!(bond,Bond::Misled|Bond::MisledBy)));
        // A pair who only ever talked or turned each other down has no first meeting to tell.
        let (content,mut world)=bare();
        note(&content,&mut world,10,"conversation",&[0,1],0);
        note(&content,&mut world,20,"commitment-refused",&[0,1],0);
        let ties=Ties::new(&world,&content);
        assert_eq!(ties.of(&world,PlayerId(0)).iter().find(|tie|tie.other==PlayerId(1)).map(|tie|tie.met),Some(None));
    }

    /// A company is told in what the record holds of it, counts and recorded acts only, and its end
    /// only for a death, a recorded wrong or still being together.
    #[test]
    fn a_company_is_told_by_its_hunts_what_its_people_were_to_each_other_and_how_it_ended() {
        let (content,mut world)=bare();
        for day in 1..=4 {note(&content,&mut world,day*1440,"party-hunt",&[0,1],3);}
        for time in [1500,2000,3000] {note(&content,&mut world,time,"heartened",&[0,1],0);}
        note(&content,&mut world,2500,"heartened",&[1,0],0);
        note(&content,&mut world,3500,"date-kept",&[0,1],0);note(&content,&mut world,3600,"date-kept",&[1,0],0);
        note(&content,&mut world,4000,"wedding",&[0,1],0);
        note(&content,&mut world,4100,"heir-named",&[0,1],0);note(&content,&mut world,4200,"heir-named",&[1,0],0);
        note(&content,&mut world,4 * 1440 + 30,"party-left",&[1],0);
        let teller=crate::tie_tales::CompanyTeller::new(&world,&content);
        let company=&companies(&world,&content)[0];
        let (n0,n1)=(crate::history::player_name(&world,&content,PlayerId(0)).to_owned(),crate::history::player_name(&world,&content,PlayerId(1)).to_owned());
        let ground=content.locations[0].name.clone();
        let said=teller.row(company).text;
        // A company's best fact comes first: the marriage, then what they did together.
        assert!(said.starts_with(&format!("{} and {} married on day {}.",n0,n1,SimTime(4000).day())),"{said}");
        assert!(said.contains(&format!("{} and {} hunted at {ground} 4 times and won 12 fights.",n0,n1)),"{said}");
        assert!(said.contains(&format!("{} steadied {} 3 times, and {} steadied {} once.",n0,n1,n1,n0)),"{said}");
        assert!(said.contains("They kept 2 dates.")&&said.contains(&format!("{} and {} married on day {}.",n0,n1,SimTime(4000).day())),"{said}");
        assert!(said.contains(&format!("Each named the other heir, {} on day {} and {} on day {}.",n0,SimTime(4100).day(),n1,SimTime(4200).day())),"{said}");
        for routine in ["walked away","fell out","left the party","broke faith"] {assert!(!said.contains(routine),"a routine party leaving is not a quarrel: {said}");}
        assert_eq!(teller.ended(company),None,"a roster that merely stopped hunting has no end to tell");
        // A recorded wrong, and a death, are told.
        note(&content,&mut world,4 * 1440 + 600,"commitment-broken",&[0,1],0);
        let teller=crate::tie_tales::CompanyTeller::new(&world,&content);
        let quarrelled=teller.ended(&companies(&world,&content)[0]).expect("a wrong is told").text;
        assert!(quarrelled.starts_with(&format!("{} broke faith with {} on day",n0,n1)),"{quarrelled}");
        world.players[1].life=Life::Dead {at:SimTime(4 * 1440 + 50),event:EventId(0)};
        let teller=crate::tie_tales::CompanyTeller::new(&world,&content);
        assert!(teller.ended(&companies(&world,&content)[0]).expect("a death is told").text.starts_with(&format!("{} died on day",n1)));
    }
}
