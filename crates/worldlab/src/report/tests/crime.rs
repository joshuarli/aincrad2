use super::*;
use a2_base::ids::{CommitmentId,PlayerId,PostingId};
use a2_protocol::{AttackSituation,BribePurpose,Bundle,DuelTerms,Good,Proposal,TheftTarget,Window};
use a2_sim::crime::{BribeAgreement,CrimeRecord,Posting};
use a2_sim::state::{CPhase,Commitment};
use a2_sim::violence::{ViolenceKind,ViolenceRecord};

/// One part of the ledger as the page writes it, from its heading to the end of the block that holds it.
fn part<'a>(html:&'a str,key:&str)->&'a str {
    let rest=html.split(&format!("<div class=\"crime-part\" data-part=\"{key}\"")).nth(1).unwrap_or_else(||panic!("no {key} part"));
    let (mut depth,mut end)=(1,0);
    while depth>0 {
        let close=end+rest[end..].find("</div>").expect("a part closes");
        match rest[end..close].find("<div") {
            Some(open)=>{depth+=1;end+=open+"<div".len();},
            None=>{depth-=1;end=close+"</div>".len();},
        }
    }
    &rest[..end]
}
/// The lines of a part as (outcome word, text with links taken away).
fn lines(part:&str)->Vec<(String,String)> {
    part.split("<li data-tone=\"").skip(1).map(|line|{
        let outcome=line.split("class=\"crime-badge\" data-tone=\"").nth(1).unwrap().split_once("\">").unwrap().1.split("</span>").next().unwrap().to_owned();
        (outcome,unlinked(line.split("</li>").next().unwrap()))
    }).collect()
}
fn happening(saved:&mut SavedRun,day:u32)->a2_base::ids::EventId {
    let kind=saved.content.chronicle_kinds[0].name.clone();
    event(saved,&kind,vec![PlayerId(0)],day*1440)
}
pub(super) fn theft(saved:&mut SavedRun,col:u32,witnesses:Vec<PlayerId>,recognised:bool)->CrimeRecord {
    // A theft is an event of the theft's kind, which is what the why of a ledger row reads its circumstance from.
    let event=event(saved,"stole",vec![PlayerId(0),PlayerId(1)],3*1440);
    let item=a2_base::ids::ItemId(0);
    CrimeRecord {event,thief:PlayerId(0),victim:Some(PlayerId(1)),target:TheftTarget::Person(PlayerId(1)),goods:Bundle {goods:vec![Good::Col {amount:col}]},witnesses,recognised:if recognised {vec![(PlayerId(2),item)]}else{Vec::new()},weighed:None}
}

#[test]
fn an_empty_history_has_no_ledger() {
    assert!(!render(&fixture()).contains("<div class=\"crime-ledger\">"));
}

#[test]
fn thefts_show_the_richest_few_with_how_they_ended_and_count_the_rest() {
    let mut saved=fixture();
    for step in 1..=8 {
        // The largest haul was seen and its thief known; the second largest was seen; the rest were not.
        let crime=match step {8=>theft(&mut saved,100*step,vec![PlayerId(3)],true),7=>theft(&mut saved,100*step,vec![PlayerId(3),PlayerId(4)],false),_=>theft(&mut saved,100*step,Vec::new(),false)};
        saved.world.crimes.ledger.push(crime);
    }
    let html=render(&saved);let thefts=part(&html,"thefts");
    let shown=lines(thefts);
    assert_eq!(shown.len(),5,"only the most notable are listed: {thefts}");
    assert!(shown[0].1.contains("took 800 col")&&shown[0].0=="Caught","{shown:?}");
    assert!(shown[1].1.contains("took 700 col")&&shown[1].0=="Seen"&&shown[1].1.contains("seen by"),"{shown:?}");
    assert!(shown[2].1.contains("took 600 col")&&shown[2].0=="Got away"&&shown[2].1.contains("unseen"),"{shown:?}");
    assert!(!shown.iter().any(|line|line.1.contains("took 100 col")),"the smallest haul is left out");
    assert!(thefts.contains("and 3 more thefts"));
    // The strip counts all of them, shown or not: 3,600 col in 8 thefts, 1 caught, 6 got away.
    let strip=thefts.split("<dl class=\"facts summary\">").nth(1).unwrap().split("</dl>").next().unwrap();
    for said in ["<dt>Thefts</dt><dd>8</dd>","<dt>Got away</dt><dd>6</dd>","<dt>Caught</dt><dd>1</dd>","<dt>Worth taken</dt><dd>3,600 col</dd>"] {assert!(strip.contains(said),"{said}: {strip}");}
    // Thief and victim are links; a tone says how it ended.
    let first=thefts.split("<li data-tone=\"").nth(1).unwrap();
    assert!(first.starts_with("good\"")&&first.split("<p class=\"crime-head\">").nth(1).unwrap().split("</p>").next().unwrap().matches("<a class=\"ref\"").count()==2,"{first}");
    // A theft says why only where the record names a motive, and then in a line under it and not a sheet: this one's digest holds only
    // its circumstances (how many thefts, who watched), so the row offers no why at all.
    let row=first.split("</li>").next().unwrap();
    assert!(!row.contains("<span class=\"why-line\">")&&!row.contains("<a class=\"why\""),"{first}");
}

#[test]
fn bribes_and_postings_say_taken_refused_and_posted() {
    let mut saved=fixture();
    let bribe=|saved:&mut SavedRun,amount:u32,phase:CPhase|{
        let id=CommitmentId(u32::try_from(saved.world.standing.commitments.len()).unwrap());
        saved.world.standing.commitments.push(Commitment {id,created:SimTime(2*1440),created_by:PlayerId(0),recipient:PlayerId(1),proposal:Proposal::Bribe {amount,purpose:BribePurpose::BlindEye {group:a2_base::ids::GroupId(0)},at:saved.content.population.start,window:Window {start:SimTime(0),end:SimTime(9999)}},window:Window {start:SimTime(0),end:SimTime(9999)},location:None,obligations:Vec::new(),phase,via:None,receipt:None});id
    };
    let taken=bribe(&mut saved,300,CPhase::Closed);let broken=bribe(&mut saved,200,CPhase::Closed);bribe(&mut saved,900,CPhase::Refused);
    for (commitment,broke) in [(taken,false),(broken,true)] {
        let event=happening(&mut saved,4);let breach=broke.then(||happening(&mut saved,5));
        saved.world.crimes.bribes.push(BribeAgreement {commitment,briber:PlayerId(0),taker:PlayerId(1),purpose:BribePurpose::Silence {fact:a2_protocol::FactRef {kind:a2_base::ids::FactKindId(0),a:0,b:0}},taken:event,broken:breach});
    }
    let event=happening(&mut saved,6);
    saved.world.crimes.postings.push(Posting {id:PostingId(0),person:PlayerId(2),location:saved.content.population.start,accusers:vec![PlayerId(3)],weight:700,event,fell:None,penance:None});
    let html=render(&saved);let part=part(&html,"bribes");
    let shown=lines(part);
    // Largest sums first: the refused 900, then the taken 300, then the broken 200, then the posting.
    let words:Vec<_>=shown.iter().map(|(outcome,_)|outcome.as_str()).collect();
    assert_eq!(words,["Refused","Taken","Broken","Posted"],"{part}");
    assert!(shown[0].1.contains("offered")&&shown[0].1.contains("900 col"));
    assert!(shown[3].1.contains("weight 700")&&shown[3].1.contains("accused by"));
    assert!(part.contains("data-tone=\"good\">Refused")&&part.contains("data-tone=\"bad\">Taken")&&part.contains("data-tone=\"warn\">Broken"));
    assert!(!part.contains(" more"),"nothing is hidden when it all fits");
}

#[test]
fn fights_put_the_killings_first_and_tally_them_by_kind() {
    let mut saved=fixture();
    let at=|saved:&mut SavedRun,kind:ViolenceKind,dead:[bool;2],winner:Option<PlayerId>,watching:usize|{
        let event=happening(saved,7);
        let recorded=u32::try_from(saved.world.violence.fights.len()).unwrap();saved.world.violence.fights.push(ViolenceRecord {episode:a2_base::ids::EpisodeId(900+recorded),killers:std::array::from_fn(|slot|dead[slot].then_some(PlayerId(1-u32::try_from(slot).unwrap()))),fight:a2_base::ids::FightId(900+recorded),time:SimTime(7*1440),pair:[PlayerId(0),PlayerId(1)],kind,winner,dead,harmed:[true,true],witnesses:(2..2+u32::try_from(watching).unwrap()).map(PlayerId).collect(),event});
    };
    let duel=|public|ViolenceKind::Duel {promise:CommitmentId(0),terms:DuelTerms::FirstBlood,public};
    for _ in 0..5 {at(&mut saved,duel(true),[false,false],Some(PlayerId(0)),0);}
    at(&mut saved,duel(false),[false,false],Some(PlayerId(1)),1);
    at(&mut saved,ViolenceKind::Attack {attacker:PlayerId(1),situation:AttackSituation::Vengeance,exempt:false},[true,false],Some(PlayerId(1)),2);
    let html=render(&saved);let part=part(&html,"fights");
    let shown=lines(part);
    assert_eq!(shown.len(),5);
    assert_eq!(shown[0].0,"Killed");assert!(shown[0].1.contains("attacked")&&shown[0].1.contains("fell:")&&shown[0].1.contains("Attack: vengeance"),"{shown:?}");
    assert_eq!(shown[1].0,"Yielded");assert!(shown[1].1.contains("Duel to first blood, private")&&shown[1].1.contains("1 watching"),"{shown:?}");
    assert!(part.contains("and 2 more fights"));
    assert!(part.contains("<span>Killings</span><span class=\"crime-chip\">Attack: vengeance <b>1</b></span>"),"{part}");
}

#[test]
fn the_wanted_are_the_marked_red_first() {
    let mut saved=fixture();
    saved.world.players[0].renown.mark=a2_protocol::Mark::Orange;
    saved.world.players[1].renown.mark=a2_protocol::Mark::Red;
    let html=render(&saved);
    let shown=lines(part(&html,"wanted"));
    assert_eq!(shown.iter().map(|line|line.0.as_str()).collect::<Vec<_>>(),["Red","Orange"]);
}
