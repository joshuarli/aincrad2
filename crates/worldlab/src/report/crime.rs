//! The crime ledger of the Fame and karma panel, curated: each kind of wrongdoing shows
//! the few acts most worth reading, a strip of figures over all of them, and how many
//! more there were. The sheets of the people in it hold the rest.
use std::collections::BTreeMap;
use minijinja::{context,Value};
use a2_base::ids::{EventId,PlayerId};
use a2_protocol::{AttackSituation,BribePurpose,DuelTerms,Good,Mark,Proposal,TheftTarget};
use a2_sim::state::CPhase;
use a2_sim::violence::ViolenceKind;
use super::{assets::html,escape,grouped,sheets::{Ctx,Ref}};

/// How many acts of one list are shown; the rest are a count.
const SHOWN:usize=5;
/// How many witnesses a line names before it counts the others.
const NAMED_WITNESSES:usize=3;
/// How many kinds of killing the tally names.
const TALLIED:usize=4;

/// How an act ended, as a reader tints it: the harm was answered, it was part answered or
/// is still open, or it stands.
#[derive(Clone,Copy)]
enum Tone {Answered,Open,Stands}
impl Tone {
    fn name(self)->&'static str {match self {Self::Answered=>"good",Self::Open=>"warn",Self::Stands=>"bad"}}
}

/// One act as a line: the day it fell on (none for what has no day), who did what with the way into why it was done, a pill for
/// what is worth marking on it, a quiet line of small facts under it, and a figure at its right (what it was worth, or how it
/// ended, in the tone of how it ended). A name on the wanted list is no one act and has no event to ask about.
fn row(ctx:&Ctx,day:Option<u32>,head:String,why:Option<EventId>,tags:Vec<String>,notes:Vec<String>,tone:Option<Tone>,value:&str)->Value {
    // Only the link to a why's own sheet is kept: a why with no sheet of its own is a sentence that repeats under every act of
    // a kind, and the ledger is a list of acts.
    let head=match why.map(|event|ctx.why_mention(event)).filter(|link|link.starts_with("<a ")) {Some(link)=>format!("{head} {link}"),None=>head};
    context! {day,head=>html(head),tags=>tags.into_iter().map(html).collect::<Vec<_>>(),notes=>notes.into_iter().map(html).collect::<Vec<_>>(),tone=>tone.map_or("",Tone::name),value}
}
/// A list's rows, and how many more acts there were than are shown.
fn list(ctx:&Ctx,rows:Vec<Value>,count:usize,more_template:&str)->Value {
    let more=count.saturating_sub(rows.len());
    context! {rows,more=>if more>0 {Some(ctx.say_counted(more_template,more,&[]))}else{None}}
}
/// A figure of a strip. `tone` names how it reads: "bad" for what is to the ill of the world, "col" for money.
fn figure(label:&str,value:impl std::fmt::Display,tone:&str)->Value {context! {label,value=>value.to_string(),tone}}

/// The shop worth of what a theft took: its col and the shop price of the things in it.
/// Goods with no price (stock, parts, what someone knows) add nothing.
fn worth(ctx:&Ctx,goods:&a2_protocol::Bundle)->u64 {
    let (content,world)=(&ctx.saved.content,&ctx.saved.world);
    goods.goods.iter().map(|good|match good {
        Good::Col {amount}=>u64::from(*amount),
        Good::Items {kind,qty}|Good::Graded {kind,qty,..}=>u64::from(content.items[kind.index()].buy_price)*u64::from(*qty),
        Good::Item {item}=>u64::from(content.items[world.items[item.index()].kind.index()].buy_price),
        _=>0,
    }).sum()
}

/// Names for some people, the first few of them and then how many more.
fn named(ctx:&Ctx,people:&[PlayerId],limit:usize)->String {
    let mut names:Vec<String>=people.iter().take(limit).map(|id|ctx.mention(Ref::Player(*id))).collect();
    if people.len()>limit {names.push(ctx.say_counted("crime-names-more",people.len()-limit,&[]));}
    names.join(", ")
}

fn thefts(ctx:&Ctx,scope:super::Scope)->Option<Value> {
    let (world,content)=(&ctx.saved.world,&ctx.saved.content);
    // Only the thefts of the stretch told.
    let crimes:Vec<&a2_sim::crime::CrimeRecord>=world.crimes.ledger.iter().filter(|crime|scope.tells(world.chronicle[crime.event.index()].time)).collect();
    if crimes.is_empty() {return None;}
    let scored:Vec<(u64,usize)>=crimes.iter().map(|crime|worth(ctx,&crime.goods)).zip(0..).collect();
    let caught=|crime:&a2_sim::crime::CrimeRecord|!crime.recognised.is_empty();
    // The most valuable first; among equals, the most seen, then the earliest.
    let mut order:Vec<usize>=(0..crimes.len()).collect();
    order.sort_by_key(|&at|(std::cmp::Reverse(scored[at].0),std::cmp::Reverse(crimes[at].witnesses.len()+crimes[at].recognised.len()),at));
    let rows:Vec<Value>=order.iter().take(SHOWN).map(|&at| {
        let crime=&crimes[at];let event=&world.chronicle[crime.event.index()];
        let from=match (crime.victim,&crime.target) {
            (Some(victim),_)=>ctx.mention(Ref::Player(victim)),
            (None,TheftTarget::Person(victim))=>ctx.mention(Ref::Player(*victim)),
            (None,TheftTarget::Group(group))=>ctx.mention(Ref::Group(*group)),
            (None,TheftTarget::Home(home))=>escape(&content.dwellings[home.index()].name),
        };
        // The pill says only what sets an act apart: who saw it, or that the thing stolen was recognised on the thief. A theft nobody
        // saw is the common one, and the strip counts those.
        let mut tags=Vec::new();
        if !crime.witnesses.is_empty() {tags.push(ctx.say_plain("crime-seen-by",&[("{names}",named(ctx,&crime.witnesses,NAMED_WITNESSES))]));}
        if !crime.recognised.is_empty() {tags.push(ctx.say_counted("crime-recognitions",crime.recognised.len(),&[]));}
        row(ctx,Some(event.time.day()),ctx.say_plain("crime-robbed",&[("{thief}",ctx.mention(Ref::Player(crime.thief))),("{from}",from)]),Some(crime.event),tags,Vec::new(),None,&format!("{} col",grouped(scored[at].0)))
    }).collect();
    let unseen=crimes.iter().filter(|crime|crime.witnesses.is_empty()&&!caught(crime)).count();
    let stats=vec![
        figure("Thefts",crimes.len(),""),figure("Got away",unseen,"bad"),
        figure("Caught",crimes.iter().filter(|crime|caught(crime)).count(),""),
        figure("Worth taken",format!("{} col",grouped(scored.iter().map(|(worth,_)|worth).sum())),"col"),
    ];
    Some(context! {
        key=>"thefts",title=>"Thefts",count=>crimes.len(),stats,tally=>Vec::<Value>::new(),undated=>false,
        list=>list(ctx,rows,crimes.len(),"crime-more-thefts"),
    })
}

fn purpose_words(ctx:&Ctx,purpose:&BribePurpose)->String {
    ctx.say_plain(match purpose {BribePurpose::Silence {..}=>"crime-purpose-silence",BribePurpose::FalseWitness {..}=>"crime-purpose-false-witness",BribePurpose::Vote {..}=>"crime-purpose-vote",BribePurpose::BlindEye {..}=>"crime-purpose-blind-eye"},&[])
}

fn bribes_and_accusations(ctx:&Ctx,scope:super::Scope)->Option<Value> {
    let world=&ctx.saved.world;
    // Every bribe offered: those taken, with whether the taker then broke the word, and
    // those refused. An offer nobody answered is not a bribe.
    struct Offer {at:usize,day:u32,briber:PlayerId,taker:PlayerId,purpose:String,amount:u32,tone:Tone,outcome:&'static str,event:Option<EventId>}
    let mut offers=Vec::new();
    for bribe in world.crimes.bribes.iter().filter(|bribe|scope.tells(world.chronicle[bribe.taken.index()].time)) {
        let amount=match world.standing.commitments.get(bribe.commitment.index()).expect("commitment ID is valid").proposal {Proposal::Bribe {amount,..}=>amount,_=>unreachable!("a bribe agreement keeps a bribe")};
        let (tone,outcome)=if bribe.broken.is_some() {(Tone::Open,"Broken")}else{(Tone::Stands,"Taken")};
        offers.push(Offer {at:offers.len(),day:world.chronicle[bribe.taken.index()].time.day(),briber:bribe.briber,taker:bribe.taker,purpose:purpose_words(ctx,&bribe.purpose),amount,tone,outcome,event:Some(bribe.taken)});
    }
    for commitment in world.standing.commitments.iter().filter(|commitment|commitment.phase==CPhase::Refused&&scope.tells(commitment.created)) {
        let Proposal::Bribe {amount,purpose,..}=&commitment.proposal else {continue;};
        offers.push(Offer {at:offers.len(),day:commitment.created.day(),briber:commitment.created_by,taker:commitment.recipient,purpose:purpose_words(ctx,purpose),amount:*amount,tone:Tone::Answered,outcome:"Refused",event:commitment.receipt});
    }
    let postings:Vec<&a2_sim::crime::Posting>=world.crimes.postings.iter().filter(|posting|scope.tells(world.chronicle[posting.event.index()].time)).collect();
    if offers.is_empty()&&postings.is_empty() {return None;}
    // The largest sums first, and a bribe that worked before one that did not.
    offers.sort_by_key(|offer|(std::cmp::Reverse(offer.amount),matches!(offer.tone,Tone::Answered),offer.at));
    let bribe_rows:Vec<Value>=offers.iter().take(SHOWN).map(|offer|row(
        ctx,Some(offer.day),ctx.say_plain("crime-offered",&[("{briber}",ctx.mention(Ref::Player(offer.briber))),("{taker}",ctx.mention(Ref::Player(offer.taker))),("{amount}",super::works::col(offer.amount)),("{purpose}",offer.purpose.clone())]),
        offer.event,Vec::new(),Vec::new(),Some(offer.tone),offer.outcome,
    )).collect();
    // The heaviest accusations first; a name still posted before one that came down.
    let mut posted:Vec<usize>=(0..postings.len()).collect();
    posted.sort_by_key(|&at|(std::cmp::Reverse(postings[at].weight),postings[at].fell.is_some()||postings[at].penance.is_some(),at));
    let posting_rows:Vec<Value>=posted.iter().take(SHOWN).map(|&at| {
        let posting=&postings[at];
        let (tone,outcome)=if posting.penance.is_some() {(Tone::Answered,"Atoned")}else if posting.fell.is_some() {(Tone::Open,"Removed")}else{(Tone::Stands,"Posted")};
        row(ctx,Some(world.chronicle[posting.event.index()].time.day()),
            ctx.say_plain("crime-posted",&[("{person}",ctx.mention(Ref::Player(posting.person))),("{place}",ctx.mention(Ref::Location(posting.location)))]),
            Some(posting.event),Vec::new(),vec![ctx.say_plain("crime-weight",&[("{weight}",posting.weight.to_string())]),ctx.say_plain("crime-accused-by",&[("{names}",named(ctx,&posting.accusers,NAMED_WITNESSES))])],Some(tone),outcome)
    }).collect();
    let taken=offers.iter().filter(|offer|!matches!(offer.tone,Tone::Answered)).count();
    let stats=vec![
        figure("Bribes taken",taken,""),figure("Refused",offers.len()-taken,""),
        figure("Col paid",grouped(world.crimes.bribes.iter().map(|bribe|match world.standing.commitments.get(bribe.commitment.index()).expect("commitment ID is valid").proposal {Proposal::Bribe {amount,..}=>u64::from(amount),_=>0}).sum()),"col"),
        figure("Names posted",postings.len(),""),figure("Still posted",postings.iter().filter(|posting|posting.fell.is_none()&&posting.penance.is_none()).count(),""),
    ];
    let mut lists=Vec::new();
    if !offers.is_empty() {lists.push(context! {heading=>"Bribes",list=>list(ctx,bribe_rows,offers.len(),"crime-more-bribes")});}
    if !postings.is_empty() {lists.push(context! {heading=>"Postings on a Registry",list=>list(ctx,posting_rows,postings.len(),"crime-more-postings")});}
    Some(context! {key=>"bribes",title=>"Bribes and accusations",stats,tally=>Vec::<Value>::new(),undated=>false,lists})
}

/// The kind of a fight in a few words, and the one word for a tally of killings.
fn kind_words(ctx:&Ctx,kind:&ViolenceKind)->(String,String) {
    match kind {
        ViolenceKind::Duel {terms,public,..}=>{
            let terms=ctx.say_plain(match terms {DuelTerms::FirstBlood=>"crime-terms-first-blood",DuelTerms::Half=>"crime-terms-half",DuelTerms::Death=>"crime-terms-death"},&[]);
            (ctx.say_plain("crime-duel",&[("{terms}",terms.clone())]),ctx.say_plain(if *public {"crime-duel-public"} else {"crime-duel-private"},&[("{terms}",terms)]))
        },
        ViolenceKind::Attack {situation,..}=>{
            let situation=ctx.say_plain(match situation {
                AttackSituation::Defense=>"crime-attack-defense",AttackSituation::Vengeance=>"crime-attack-vengeance",AttackSituation::Witness=>"crime-attack-witness",
                AttackSituation::Desperation=>"crime-attack-desperation",AttackSituation::Order=>"crime-attack-order",AttackSituation::Break=>"crime-attack-break",
                AttackSituation::Bounty=>"crime-attack-bounty",AttackSituation::Evil=>"crime-attack-evil",
            },&[]);
            let said=ctx.say_plain("crime-attack",&[("{situation}",situation)]);
            (said.clone(),said)
        },
    }
}

fn duels_and_killings(ctx:&Ctx,scope:super::Scope)->Option<Value> {
    let world=&ctx.saved.world;
    let fights:Vec<&a2_sim::violence::ViolenceRecord>=world.violence.fights.iter().filter(|fight|scope.tells(fight.time)).collect();
    if fights.is_empty() {return None;}
    let deaths=|fight:&a2_sim::violence::ViolenceRecord|fight.dead.iter().filter(|dead|**dead).count();
    // The deadliest first, then the most watched, then the most famous together, then the earliest.
    let mut order:Vec<usize>=(0..fights.len()).collect();
    order.sort_by_key(|&at|{
        let fight=&fights[at];
        (std::cmp::Reverse(deaths(fight)),std::cmp::Reverse(fight.witnesses.len()),std::cmp::Reverse(fight.pair.iter().map(|id|u64::from(ctx.fame_now(*id))).sum::<u64>()),at)
    });
    let rows:Vec<Value>=order.iter().take(SHOWN).map(|&at| {
        let fight=&fights[at];
        let who=|id:PlayerId|ctx.mention(Ref::Player(id));
        let head=match &fight.kind {
            ViolenceKind::Attack {attacker,..}=>{let target=if fight.pair[0]==*attacker {fight.pair[1]}else{fight.pair[0]};ctx.say_plain("crime-attacked",&[("{attacker}",who(*attacker)),("{target}",who(target))])},
            ViolenceKind::Duel {..}=>ctx.say_plain("crime-duelled",&[("{first}",who(fight.pair[0])),("{second}",who(fight.pair[1]))]),
        };
        let fell:Vec<PlayerId>=fight.pair.iter().zip(fight.dead).filter(|(_,dead)|*dead).map(|(id,_)|*id).collect();
        let mut meta=vec![kind_words(ctx,&fight.kind).1];
        match fight.winner {Some(winner)=>meta.push(ctx.say_plain("crime-won",&[("{who}",who(winner))])),None=>meta.push(ctx.say_plain("crime-no-winner",&[]))}
        if !fell.is_empty() {meta.push(ctx.say_plain("crime-fell",&[("{names}",fell.iter().map(|id|who(*id)).collect::<Vec<_>>().join(", "))]));}
        if !fight.witnesses.is_empty() {meta.push(ctx.say_plain("crime-watching",&[("{count}",fight.witnesses.len().to_string())]));}
        if world.fights.iter().any(|kept|kept.id==fight.fight) {meta.push(ctx.mention(Ref::Fight(fight.fight)));}
        let duel=matches!(fight.kind,ViolenceKind::Duel {..});
        let (tone,outcome)=match (fell.len(),fight.winner,duel) {
            (2,..)=>(Tone::Stands,"Both fell"),(1..,..)=>(Tone::Stands,"Killed"),
            (_,Some(_),true)=>(Tone::Answered,"Yielded"),(_,_,false)=>(Tone::Open,"Survived"),(_,None,true)=>(Tone::Open,"Drawn"),
        };
        row(ctx,Some(fight.time.day()),head,Some(fight.event),Vec::new(),meta,Some(tone),outcome)
    }).collect();
    let killed:usize=fights.iter().map(|fight|deaths(fight)).sum();
    let mut by_kind:BTreeMap<String,usize>=BTreeMap::new();
    for fight in &fights {let n=deaths(fight);if n>0 {*by_kind.entry(kind_words(ctx,&fight.kind).0).or_default()+=n;}}
    let mut tally:Vec<(String,usize)>=by_kind.into_iter().collect();
    tally.sort_by(|a,b|b.1.cmp(&a.1).then_with(||a.0.cmp(&b.0)));
    let tally:Vec<Value>=tally.into_iter().take(TALLIED).map(|(kind,count)|context! {kind,count}).collect();
    let duels=fights.iter().filter(|fight|matches!(fight.kind,ViolenceKind::Duel {..})).count();
    let stats=vec![figure("Fights",fights.len(),""),figure("Dead",killed,"bad"),figure("Duels",duels,""),figure("Attacks",fights.len()-duels,"")];
    Some(context! {
        key=>"fights",title=>"Duels and killings",stats,tally,undated=>false,
        list=>list(ctx,rows,fights.len(),"crime-more-fights"),
    })
}

/// The open wanted names: the Red before the Orange, then the largest bounty.
fn wanted(ctx:&Ctx)->Option<Value> {
    let world=&ctx.saved.world;
    let mut names:Vec<(Mark,u64,PlayerId)>=world.players.iter().filter(|person|person.renown.mark!=Mark::Clear).map(|person|{
        let bounty:u64=world.crimes.bounties.iter().filter(|bounty|bounty.target==person.id&&bounty.collected.is_none()).map(|bounty|u64::from(bounty.amount)).sum();
        (person.renown.mark,bounty,person.id)
    }).collect();
    if names.is_empty() {return None;}
    names.sort_by_key(|(mark,bounty,id)|(std::cmp::Reverse(matches!(mark,Mark::Red)),std::cmp::Reverse(*bounty),*id));
    let limit=ctx.saved.content.renown.karma_limit;
    let rows:Vec<Value>=names.iter().take(SHOWN).map(|(mark,bounty,id)|{
        let karma=ctx.assets.render("karma-bar.html",context! {karma=>super::renown::karma_bar(world.players[id.index()].renown.karma,limit)});
        let mut meta=vec![karma];
        if *bounty>0 {meta.insert(0,ctx.say_plain("crime-bounty",&[("{amount}",super::works::col(i64::try_from(*bounty).expect("bounties fit")))]));}
        let (tone,outcome)=if matches!(mark,Mark::Red) {(Tone::Stands,"Red")}else{(Tone::Open,"Orange")};
        row(ctx,None,ctx.mention(Ref::Player(*id)),None,Vec::new(),meta,Some(tone),outcome)
    }).collect();
    let red=names.iter().filter(|(mark,..)|matches!(mark,Mark::Red)).count();
    let stats=vec![figure("Marked",names.len(),""),figure("Red",red,"bad"),figure("Open bounty",format!("{} col",grouped(names.iter().map(|(_,bounty,_)|bounty).sum())),"col")];
    Some(context! {
        key=>"wanted",title=>"Wanted names",stats,tally=>Vec::<Value>::new(),undated=>true,
        list=>list(ctx,rows,names.len(),"crime-more-names"),
    })
}

/// The few counts a front page says of the stretch's wrongdoing.
pub(super) struct Tally {pub(super) thefts:usize,pub(super) got_away:usize,pub(super) duels:usize}
/// Thefts, the thefts nobody saw or recognised, and duels fought in the stretch told.
pub(super) fn tally(ctx:&Ctx,scope:super::Scope)->Tally {
    let world=&ctx.saved.world;
    let crimes:Vec<_>=world.crimes.ledger.iter().filter(|crime|scope.tells(world.chronicle[crime.event.index()].time)).collect();
    let got_away=crimes.iter().filter(|crime|crime.witnesses.is_empty()&&crime.recognised.is_empty()).count();
    let duels=world.violence.fights.iter().filter(|fight|scope.tells(fight.time)&&matches!(fight.kind,ViolenceKind::Duel {..})).count();
    Tally {thefts:crimes.len(),got_away,duels}
}

/// The ledger: nothing at all where no one in the history did wrong.
// These ledgers are a reader projection. A controller never receives them.
pub(super) fn section(ctx:&Ctx,scope:super::Scope)->String {
    let parts:Vec<Value>=[wanted(ctx),thefts(ctx,scope),bribes_and_accusations(ctx,scope),duels_and_killings(ctx,scope)].into_iter().flatten().collect();
    if parts.is_empty() {return String::new();}
    ctx.assets.render("crime-ledger.html",context! {parts})
}
