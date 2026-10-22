//! Uptake and consequences of integrated company and personal mechanics.
use std::collections::{BTreeMap,BTreeSet};
use a2_base::{ids::*,fixed::mul_div};
use a2_sim::{World,ChronicleEvent,tuning_trace::TuningEvent};
use serde_json::{Value,json};
use super::{Result,balance_markers::Context};

pub(super) const SECTION:&str="Integrated mechanics";

// These are observations of opportunities and completed behavior. Their numeric
// bands require evidence across seeds; zero uptake is not a functional success.
pub(super) const MARKERS:&[(&str,&str)]=&[
    ("guild.members","Living members of travelling companies"),
    ("guild.registered","Companies registered as guilds"),
    ("guild.offices","Registered guilds with occupied offices"),
    ("guild.squads","Registered guilds with squads"),
    ("guild.standards","Combat standards actually used"),
    ("guild.orders","Guild orders entering fights"),
    ("guild.bounties","Guild bounties collected"),
    ("guild.halls","Registered guilds with halls"),
    ("guild.upkeep","Built guild works currently lit"),
    ("renown.crime","Thefts with witness or possession testimony"),
    ("renown.testimony","Accused people reaching a posting"),
    ("renown.marks","Living people carrying an orange or red mark"),
    ("renown.duels","Duel invitations ending in a completed duel"),
    ("renown.pvp","Player attacks ending in a kill"),
    ("whimsy.moments","Living people who found a moment"),
    ("whimsy.shared","Moment findings shared with someone"),
    ("whimsy.keepsakes","Made keepsakes given to someone else"),
    ("whimsy.ways","Living people with an earned journal way"),
    ("whimsy.inspired","Living people currently inspired"),
    ("whimsy.work","Recorded cooking and fishing contests"),
    ("whimsy.quality","Retained work contests yielding above-plain quality"),
    ("relationships.dates","Living people who completed a date"),
    ("relationships.marriage","Living people currently married"),
    ("relationships.intimacy","Marriages whose partners shared intimacy"),
    ("relationships.breaches","Marriages with a recorded fidelity breach"),
    ("relationships.discovery","Recorded fidelity breaches learned by a nonparticipant"),
    ("relationships.separation","Marriages ending in separation"),
    ("relationships.widowhood","Marriages ending in widowhood"),
    ("fame.complete","Fame history covers every subject and calendar day"),
    ("fame.parity","Fame history agrees with sparse held deeds and sealed checkpoints"),
    ("tempo.teamwork","Retained group fights with cover or switch teamwork"),
    ("nerve.current_v","Current effective nerve V among living people"),
    ("nerve.ever_v_initial","Reached effective nerve V among initial people"),
    ("nerve.ever_v_living","Reached effective nerve V among people still living"),
    ("nerve.first_v","First effective nerve V, in days"),
    ("nerve.sources","Recorded strain and relief with exact source attribution"),
];

fn measurement(numerator:u64,denominator:u64,details:Value)->Value {
    let observed=denominator>0;
    json!({"status":if observed {"observed"}else{"unobserved"},"numerator":numerator,"denominator":denominator,
        "value_milli":if observed {Some(mul_div(i64::try_from(numerator).expect("marker numerator fits"),1000,i64::try_from(denominator).expect("marker denominator fits")))}else{None},
        "reason":if observed {None}else{Some("no eligible opportunities")},"details":details})
}
fn absent(reason:&str,details:Value)->Value {json!({"status":"unobserved","numerator":null,"denominator":null,"value_milli":null,"reason":reason,"details":details})}
fn named<'a>(world:&'a World,name:&'a str)->impl Iterator<Item=&'a ChronicleEvent> {
    world.chronicle.iter().filter(move |event|event.time<=world.time&&world.content.chronicle_kinds[event.kind.index()].name==name)
}
fn ids(people:impl IntoIterator<Item=PlayerId>)->Vec<u32> {people.into_iter().collect::<BTreeSet<_>>().into_iter().map(|person|person.0).collect()}
fn alive(world:&World,person:PlayerId)->bool {world.players[person.index()].is_alive()}
fn living(world:&World)->u64 {world.players.iter().filter(|person|person.is_alive()).count() as u64}
fn living_receipts(world:&World,name:&str,roles:usize)->Value {
    let people=ids(named(world,name).flat_map(|event|event.actors.iter().take(roles).copied()).filter(|person|alive(world,*person)));
    measurement(people.len() as u64,living(world),json!({"source":"chronicle","receipt":name,"people":people,"cohort":"people living at checkpoint; first actor roles only"}))
}

fn nerve_incidence(world:&World,events:&[TuningEvent])->Value {
    let mut ever:BTreeMap<PlayerId,u8>=world.players.iter().map(|player|(player.id,player.nerve.course.highest)).collect();let mut first=None;
    // Combat can cross and ease a band before its terminal passive sample. The
    // crossing receipt and retained peak preserve those intermediate crossings.
    for receipt in named(world,"level-reached") {
        let Some(&player)=receipt.actors.first() else {continue;};
        let was_alive=match world.players[player.index()].life {a2_sim::state::Life::Alive=>true,a2_sim::state::Life::Dead {at,event}=>receipt.time<at||receipt.time==at&&receipt.id<event};
        if !was_alive {continue;}
        let Ok(band)=u8::try_from(receipt.value) else {continue;};
        ever.entry(player).and_modify(|peak|*peak=(*peak).max(band)).or_insert(band);
        if band>=5 {first=Some(first.map_or(receipt.time.0,|minute:u32|minute.min(receipt.time.0)));}
    }
    for event in events {if let TuningEvent::NerveState {time,player,band,alive:true,..}=event {
        if *time>world.time {continue;}
        ever.entry(*player).and_modify(|peak|*peak=(*peak).max(*band)).or_insert(*band);
        if *band>=5 {first=Some(first.map_or(time.0,|minute:u32|minute.min(time.0)));}
    }}
    let initial=ids(ever.iter().filter(|(_,peak)|**peak>=5).map(|(player,_)|*player));
    let survivors=initial.iter().copied().filter(|person|alive(world,PlayerId(*person))).collect::<Vec<_>>();
    let by_band=(0..=5).map(|band|json!({"band":band,"at_or_above_initial":ever.values().filter(|peak|**peak>=band).count(),"at_or_above_living":ever.iter().filter(|(person,peak)|**peak>=band&&alive(world,**person)).count()})).collect::<Vec<_>>();
    json!({"initial":measurement(initial.len() as u64,world.players.len() as u64,json!({"people":initial,"source":"retained nerve crossing peak, level-reached receipts, and complete passive effective bands while alive"})),
        "living":measurement(survivors.len() as u64,living(world),json!({"people":survivors,"source":"retained nerve crossing peak, level-reached receipts, and complete passive effective bands while alive; living at checkpoint"})),
        "first_v_minute":first,"unique_ever_bands":by_band})
}

// Stress receipts hold the resulting value. Only ordered passive states establish
// the amount changed; a corpse's unreceipted carry changes cannot create relief.
fn stress_sources(world:&World,events:&[TuningEvent])->Result<Value> {
    let mut previous=vec![None;world.players.len()];let mut sources=BTreeMap::<Option<usize>,(u64,u64,u64)>::new();let mut unknown=0u64;let mut excluded_dead=0u64;
    for event in events {if let TuningEvent::NerveState {time,player,stress,..}=event {if time.0==0&&previous[player.index()].is_none() {previous[player.index()]=Some(*stress);}}}
    // Every combat stress line has a receipt, even when several lines occur before
    // a passive sample. Walking receipt order retains the gross changes, not their net.
    for receipt in &world.chronicle {
        if receipt.time>world.time {continue;}
        let name=world.content.chronicle_kinds[receipt.kind.index()].name.as_str();if !matches!(name,"nerve-strained"|"nerve-eased") {continue;}
        let player=*receipt.actors.first().ok_or("nerve receipt lacks its actor")?;
        let slot=previous.get_mut(player.index()).ok_or("nerve receipt refers to an absent person")?;
        let after=u16::try_from(receipt.value)?;
        let was_alive=match world.players[player.index()].life {a2_sim::state::Life::Alive=>true,a2_sim::state::Life::Dead {at,event}=>receipt.time<at||receipt.time==at&&receipt.id<event};
        if !was_alive {excluded_dead+=1;*slot=Some(after);continue;}
        let source=receipt.second.map(usize::try_from).transpose()?;
        if source.is_some_and(|source|source>=world.content.stress_causes.len()) {return Err("nerve receipt names an absent stress source".into());}
        let Some(before)=*slot else {unknown+=1;*slot=Some(after);continue;};
        let rising=name=="nerve-strained";
        if rising&&after<=before||!rising&&after>=before {unknown+=1;*slot=Some(after);continue;}
        let row=sources.entry(source).or_default();row.2+=1;let amount=u64::from(after.abs_diff(before));if rising {row.0+=amount;}else{row.1+=amount;}
        *slot=Some(after);
    }
    let rows=sources.iter().map(|(source,(strain,relief,events))|json!({"source_id":source,"source":source.map(|id|world.content.stress_causes[id].name.as_str()).unwrap_or("unattributed"),"strain":strain,"relief":relief,"events":events,"unit":"actual stress points"})).collect::<Vec<_>>();
    let total=sources.values().map(|row|row.2).sum::<u64>();let exact=sources.iter().filter(|(source,_)|source.is_some()).map(|(_,row)|row.2).sum::<u64>();
    let details=json!({"source":"initial passive stress plus every ordered typed nerve-strained / nerve-eased resulting value","sources":rows,"unknown_live_deltas":unknown,"excluded_dead_changes":excluded_dead});
    let result=if unknown==0 {measurement(exact,total,details)}else{absent("some live stress receipts lack a known consistent preceding stress value",details)};
    Ok(json!({"measurement":result,"sources":rows}))
}

fn fame_readings(context:&Context<'_>,world:&World)->Result<(Value,Value)> {
    let calendar=world.time.day()+1;let expected_cells=u64::from(calendar)*world.players.len() as u64;
    let covered=world.players.iter().map(|person|world.fame_series(person.id).iter().enumerate().filter(|(day,sample)|sample.day as usize==*day&&sample.day<calendar).count() as u64).sum();
    let complete=measurement(covered,expected_cells,json!({"source":"authoritative fame_series","calendar_days":calendar,"subjects":world.players.len(),"cohort":"all initial subject slots, including deceased people","latest_day":"current partial calendar day; preceding days are sealed"}));
    let Some(deed)=world.content.runtime.fact(a2_content::runtime::FactName::Deed) else {return Ok((complete,absent("saved pack has no deed fact domain",Value::Null)));};
    let mut expected=vec![0u64;world.players.len()];
    // Each holder's sorted deed subjects are visited once. Calling fame for each
    // person would rescan every holder and turn this validation into quadratic work.
    for holder in world.players.iter().filter(|person|person.is_alive()) {
        let mut previous=None;
        for belief in holder.beliefs.iter().filter(|belief|belief.key.kind==deed) {
            let subject=PlayerId(belief.key.a);if previous==Some(subject) {continue;}previous=Some(subject);
            let target=expected.get_mut(subject.index()).ok_or("deed belief has an absent fame subject")?;
            *target=target.checked_add(u64::from(world.held_name(holder.id,subject).weight)).ok_or("fame marker overflow")?;
        }
    }
    let mut matched=0u64;let mut checked=0u64;let mut missing_days=Vec::new();
    for person in &world.players {
        checked+=1;if world.fame_series(person.id).last().is_some_and(|sample|u64::from(sample.fame)==expected[person.id.index()]) {matched+=1;}
    }
    for day in 0..world.time.day() {
        let Some(sealed)=context.day(day+1) else {missing_days.push(day);continue;};
        for person in &world.players {
            checked+=1;
            let found=world.fame_series(person.id).get(day as usize);let reference=sealed.fame_series(person.id).get(day as usize);
            if found.zip(reference).is_some_and(|(found,reference)|found==reference) {matched+=1;}
        }
    }
    let details=json!({"source":"sparse current held-deed reduction and next-day sealed fame checkpoint cells","checked_cells":checked,"expected_cells":expected_cells,"missing_sealed_days":missing_days,"quadratic_fame_calls":0,"current_sparse_totals":expected});
    let parity=if missing_days.is_empty() {measurement(matched,checked,details)}else{absent("historical sealed fame checkpoints are incomplete",details)};
    Ok((complete,parity))
}

fn retained_teamwork(world:&World,cache:&mut BTreeMap<FightId,bool>)->Result<Value> {
    let mut total=0u64;let mut used=0u64;let mut fights=Vec::new();
    for fight in &world.fights {
        let entering=&fight.setup.combatants[..fight.players.len()];
        let same_side=|a:a2_battle::ActorId,b:a2_battle::ActorId|a!=b&&entering.iter().find(|actor|actor.id==a).zip(entering.iter().find(|actor|actor.id==b)).is_some_and(|(a,b)|a.side==b.side);
        if !entering.iter().enumerate().any(|(at,a)|entering[at+1..].iter().any(|b|a.side==b.side)) {continue;}
        total+=1;
        let meaningful=if let Some(found)=cache.get(&fight.id) {*found}else {
            let outcome=fight.resolve(&world.battle,a2_battle::Recorder::Log);
            if outcome.state_digest!=fight.digest {return Err("retained teamwork fight differs on replay".into());}
            let found=outcome.log.events.iter().any(|event|match event.kind {
                a2_battle::EventKind::Covered {actor,target,..}=>same_side(actor,target),
                a2_battle::EventKind::Switched {actor,partner,timely:true,..}=>same_side(actor,partner),
                _=>false,
            });cache.insert(fight.id,found);found
        };
        if meaningful {used+=1;fights.push(fight.id.0);}
    }
    Ok(measurement(used,total,json!({"source":"digest-verified replay of retained fights; at least two player combatants on the same side","meaningful":"a cover of another player or a timely switch between teammates","retained_only":true,"total_world_fights":world.fight_count,"qualifying_fights":fights,"population_rate":"unobserved; unretained fights are not replayable"})))
}

fn early_nerve_series(context:&Context<'_>,through_day:u32)->Vec<Value> {
    [1,3,7,14,30].into_iter().filter(|day|*day<=through_day).map(|day|{
        let Some(world)=context.day(day) else {return json!({"day":day,"status":"unobserved","reason":"exact early checkpoint unavailable"});};
        let mut bands=[0u64;6];for person in world.players.iter().filter(|person|person.is_alive()) {let band=world.nerve_level(person.id);if let Some(count)=bands.get_mut(usize::from(band)) {*count+=1;}}
        let complete=context.passive_gate_records&&context.trace_from_minute==Some(0);
        json!({"day":day,"actual_minute":world.time.0,"early_completed":world.time.0<day*a2_base::time::MINUTES_PER_DAY,"living":living(world),"initial":world.players.len(),"current_effective_bands":bands,
            "unique_ever":if complete {nerve_incidence(world,context.events.unwrap_or(&[]))}else{absent("complete initial effective-band capture unavailable",Value::Null)},
            "definition":"nerve band, not character level or permanent mark grade"})
    }).collect()
}

fn campaign_readings(context:&Context<'_>,world:&World,cache:&mut BTreeMap<FightId,bool>,day:u32)->Result<Vec<Value>> {
    let mut rows=vec![absent("mechanic evidence unavailable",Value::Null);MARKERS.len()];
    let active=world.groups.iter().filter(|group|group.dissolved.is_none()).collect::<Vec<_>>();let registered=active.iter().copied().filter(|group|group.guild.level>0).collect::<Vec<_>>();
    let members=ids(world.players.iter().filter(|person|person.is_alive()&&person.group.is_some()).map(|person|person.id));
    rows[0]=measurement(members.len() as u64,living(world),json!({"source":"saved memberships","people":members,"active_companies":active.len(),"registered_guilds":registered.len()}));
    rows[1]=measurement(registered.len() as u64,active.len() as u64,json!({"source":"saved company level > 0","registered_ids":registered.iter().map(|group|group.id.0).collect::<Vec<_>>()}));
    rows[2]=measurement(registered.iter().filter(|group|!group.guild.officers.is_empty()).count() as u64,registered.len() as u64,json!({"source":"saved typed guild offices","office_counts":registered.iter().map(|group|json!({"guild":group.id.0,"offices":group.guild.officers})).collect::<Vec<_>>()}));
    rows[3]=measurement(registered.iter().filter(|group|!group.guild.squads.is_empty()).count() as u64,registered.len() as u64,json!({"source":"saved typed squads","squads":registered.iter().map(|group|json!({"guild":group.id.0,"squads":group.guild.squads})).collect::<Vec<_>>()}));
    let chosen=named(world,"guild-standard-chosen").filter_map(|event|event.second.map(|standard|(event.value,standard))).filter(|(_,standard)|usize::try_from(*standard).ok().and_then(|index|world.content.guilds.standards.get(index)).is_some_and(|standard|standard.condition.is_some())).collect::<BTreeSet<_>>();
    let used=named(world,"guild-standard-used").filter_map(|event|event.second.map(|standard|(event.value,standard))).collect::<BTreeSet<_>>();
    rows[4]=measurement(chosen.intersection(&used).count() as u64,chosen.len() as u64,json!({"source":"guild-standard-chosen and completed-fight guild-standard-used receipts","dimension":"distinct company and authored combat standard","chosen":chosen,"used":used}));
    let mut guild_fights=0u64;let mut order_fights=0u64;
    for fight in &world.fights {let entering=&fight.setup.combatants[..fight.players.len()];if entering.iter().enumerate().any(|(at,a)|a.company.is_some()&&entering[at+1..].iter().any(|b|a.company==b.company&&a.side==b.side)) {guild_fights+=1;if entering.iter().any(|actor|actor.company.is_some()&&!actor.orders.is_empty()) {order_fights+=1;}}}
    rows[5]=measurement(order_fights,guild_fights,json!({"source":"retained frozen combatant scoped orders","retained_only":true,"published_order_receipts":named(world,"guild-order-given").count(),"interpretation":"orders reached a combat recipient; actual obedience or causal benefit is not inferred"}));
    let bounties=world.crimes.bounties.iter().filter(|bounty|bounty.group.is_some()).collect::<Vec<_>>();
    rows[6]=measurement(bounties.iter().filter(|bounty|bounty.collected.is_some()).count() as u64,bounties.len() as u64,json!({"source":"objective typed guild bounty ledger","offered_col":bounties.iter().map(|bounty|u64::from(bounty.amount)).sum::<u64>()}));
    rows[7]=measurement(registered.iter().filter(|group|!group.guild.halls.is_empty()).count() as u64,registered.len() as u64,json!({"source":"saved guild hall leases"}));
    let works=registered.iter().flat_map(|group|&group.guild.works).collect::<Vec<_>>();
    rows[8]=measurement(works.iter().filter(|work|work.lit).count() as u64,works.len() as u64,json!({"source":"saved lit work state","dark_receipts":named(world,"guild-work-dark").count(),"lit_receipts":named(world,"guild-work-lit").count(),"interpretation":"upkeep availability, not proof of a member using the facility"}));
    rows[9]=measurement(world.crimes.ledger.iter().filter(|crime|!crime.witnesses.is_empty()||!crime.recognised.is_empty()).count() as u64,world.crimes.ledger.len() as u64,json!({"source":"objective theft ledger","dimension":"completed theft; witness or recognized possession"}));
    let accused=world.crimes.accusations.iter().map(|accusation|accusation.person).collect::<BTreeSet<_>>();let posted=world.crimes.postings.iter().map(|posting|posting.person).collect::<BTreeSet<_>>();
    rows[10]=measurement(accused.intersection(&posted).count() as u64,accused.len() as u64,json!({"source":"typed accusation and posting ledger","dimension":"distinct accused person","accusations":world.crimes.accusations.len(),"postings":world.crimes.postings.len()}));
    let marked=ids(world.players.iter().filter(|person|person.is_alive()&&person.renown.mark!=a2_protocol::Mark::Clear).map(|person|person.id));
    rows[11]=measurement(marked.len() as u64,living(world),json!({"source":"objective saved Mark","people":marked,"orange":world.players.iter().filter(|person|person.is_alive()&&person.renown.mark==a2_protocol::Mark::Orange).count(),"red":world.players.iter().filter(|person|person.is_alive()&&person.renown.mark==a2_protocol::Mark::Red).count()}));
    let completed=named(world,"duel").filter_map(|event|event.commitment).collect::<BTreeSet<_>>();let invitations=world.standing.commitments.iter().filter(|promise|matches!(promise.proposal,a2_protocol::Proposal::Duel {..})).collect::<Vec<_>>();
    let settled=invitations.iter().cloned().filter(|promise|promise.window.end<=world.time||!matches!(promise.phase,a2_sim::state::CPhase::Proposed|a2_sim::state::CPhase::Open)).collect::<Vec<_>>();
    rows[12]=measurement(settled.iter().filter(|promise|completed.contains(&promise.id)).count() as u64,settled.len() as u64,json!({"source":"typed due or terminal duel invitations joined to duel receipt commitment ID","pending_excluded":invitations.len()-settled.len()}));
    let attacks=world.violence.fights.iter().filter(|fight|matches!(fight.kind,a2_sim::violence::ViolenceKind::Attack {..})).collect::<Vec<_>>();
    rows[13]=measurement(attacks.iter().filter(|fight|fight.dead.iter().any(|dead|*dead)).count() as u64,attacks.len() as u64,json!({"source":"complete objective violence ledger","dimension":"completed player attack, excluding consensual duels","attacks_with_any_casualty":attacks.iter().filter(|fight|fight.dead.iter().any(|dead|*dead)).count()}));
    let moment_people=ids(world.players.iter().filter(|person|person.is_alive()&&person.whimsy.journal.iter().any(|entry|matches!(entry.first,a2_sim::life::whimsy::First::Moment(_)))).map(|person|person.id));
    rows[14]=measurement(moment_people.len() as u64,living(world),json!({"source":"saved journal firsts","people":moment_people}));
    let shared=named(world,"moment-shared").flat_map(|event|event.actors.iter().map(move |person|(*person,event.time,event.value))).collect::<BTreeSet<_>>();
    let findings=world.chronicle.iter().filter(|event|matches!(world.content.chronicle_kinds[event.kind.index()].name.as_str(),"moment-found"|"moment-echo")).filter_map(|event|event.actors.first().map(|person|(*person,event.time,event.value))).collect::<Vec<_>>();
    rows[15]=measurement(findings.iter().filter(|finding|shared.contains(finding)).count() as u64,findings.len() as u64,json!({"source":"moment found/echo joined to shared finder, minute and MomentId","dimension":"individual moment finding; both companions count"}));
    let keepsakes=world.items.iter().filter(|item|world.content.moments.iter().any(|moment|moment.keepsake==Some(item.kind))).collect::<Vec<_>>();let given=named(world,"keepsake-given").filter_map(|event|event.item).collect::<BTreeSet<_>>();
    rows[16]=measurement(keepsakes.iter().filter(|item|given.contains(&item.id)).count() as u64,keepsakes.len() as u64,json!({"source":"created unique keepsake slots joined to kept transfer receipts","given_items":given}));
    rows[17]=measurement(world.players.iter().filter(|person|person.is_alive()&&!person.whimsy.ways.is_empty()).count() as u64,living(world),json!({"source":"saved journal-derived ways; excludes other lifestyle marks","way_receipts":named(world,"way-earned").count()}));
    let inspired=ids(world.players.iter().filter(|person|person.is_alive()&&person.conditions.iter().any(|held|held.until>world.time&&world.content.moments.iter().any(|moment|moment.condition==held.kind))).map(|person|person.id));
    rows[18]=measurement(inspired.len() as u64,living(world),json!({"source":"unexpired authored moment inspiration conditions","people":inspired,"flavours":world.content.moments.iter().map(|moment|json!({"condition_id":moment.condition.0,"flavour":moment.flavour.name()})).collect::<Vec<_>>()}));
    rows[19]=measurement(u64::from(world.work.count),1,json!({"source":"complete saved work contest counters","cooking":world.work.cooking,"fishing":world.work.fishing,"retained":world.work.records.len(),"lifecycle":"prepared projections are excluded; counters increment on committed completed contests"}));
    rows[20]=measurement(world.work.records.iter().filter(|record|record.grade>=4).count() as u64,world.work.records.len() as u64,json!({"source":"retained typed work records","retained_only":true,"grade_threshold":4,"products_known":world.work.records.iter().filter(|record|record.product.is_some()).count(),"profile_counts":world.work.records.iter().fold(BTreeMap::<u16,u64>::new(),|mut counts,record|{*counts.entry(record.profile.0).or_default()+=1;counts})}));
    rows[21]=living_receipts(world,"date-kept",2);
    rows[22]=measurement(world.players.iter().filter(|person|person.is_alive()&&person.romance.marriage.is_some()).count() as u64,living(world),json!({"source":"saved standing MarriageId","historical_bonds":world.marriages.len()}));
    let intimacy=named(world,"intimacy-shared").collect::<Vec<_>>();
    rows[23]=measurement(world.marriages.iter().filter(|bond|intimacy.iter().any(|event|event.time>=bond.began&&bond.ended.is_none_or(|(ended,_)|event.time<=ended)&&event.actors.contains(&bond.first_spouse)&&event.actors.contains(&bond.second_spouse))).count() as u64,world.marriages.len() as u64,json!({"source":"typed marriage spans and private intimacy receipts","dimension":"one marriage bond; only its actual spouses during its active span"}));
    let breaches=named(world,"fidelity-breached").collect::<Vec<_>>();let breached=breaches.iter().map(|event|event.value).collect::<BTreeSet<_>>();
    rows[24]=measurement(breached.len() as u64,world.marriages.len() as u64,json!({"source":"objective private fidelity-breached receipt MarriageId","dimension":"distinct marriage bond","breach_receipts":breaches.len()}));
    let discoveries=named(world,"affair-discovered").collect::<Vec<_>>();
    rows[25]=measurement(breaches.iter().filter(|breach|discoveries.iter().any(|event|event.value==1&&event.time>=breach.time&&event.actors.len()==3&&breach.actors.len()==2&&event.actors[1..]==breach.actors[..]&&!breach.actors.contains(&event.actors[0]))).count() as u64,breaches.len() as u64,json!({"source":"actual breach receipts joined to positive nonparticipant affair-discovered claims by accused and lover","dimension":"breach receipt; untruthful rumours and participant-only knowledge do not count"}));
    rows[26]=measurement(world.marriages.iter().filter(|bond|matches!(bond.ended,Some((_,a2_protocol::MarriageEnd::Separation)))).count() as u64,world.marriages.len() as u64,json!({"source":"typed ended marriage spans","dimension":"marriage bond"}));
    rows[27]=measurement(world.marriages.iter().filter(|bond|matches!(bond.ended,Some((_,a2_protocol::MarriageEnd::Death)))).count() as u64,world.marriages.len() as u64,json!({"source":"typed ended marriage spans","widowed_survivors":ids(named(world,"widowed").filter_map(|event|event.actors.first().copied()))}));
    let (coverage,parity)=fame_readings(context,world)?;rows[28]=coverage;rows[29]=parity;rows[30]=retained_teamwork(world,cache)?;
    if world.content.nerve.levels.len()==5 {
        let mut bands=[0u64;6];for person in world.players.iter().filter(|person|person.is_alive()) {bands[usize::from(world.nerve_level(person.id))]+=1;}
        let early=early_nerve_series(context,day);
        rows[31]=measurement(bands[5],living(world),json!({"source":"pure current personal nerve calculation","current_bands":bands,"authored_thresholds":world.content.nerve.levels.iter().enumerate().map(|(index,level)|json!({"band":index+1,"title":level.title,"base_threshold":level.at})).collect::<Vec<_>>(),"early_series":early,"definition":"effective nerve band V, not character level or permanent mark grade"}));
        if context.passive_gate_records&&context.events.is_some()&&context.trace_from_minute==Some(0) {
            let incidence=nerve_incidence(world,context.events.unwrap());rows[32]=incidence["initial"].clone();rows[33]=incidence["living"].clone();
            rows[32]["details"]["early_series"]=Value::Array(early);rows[33]["details"]["unique_ever_bands"]=incidence["unique_ever_bands"].clone();
            rows[34]=incidence["first_v_minute"].as_u64().map(|minute|measurement(minute,u64::from(a2_base::time::MINUTES_PER_DAY),json!({"source":"earliest live LevelReached V receipt or effective NerveState V; combat tick within that world minute is not saved","minute":minute}))).unwrap_or_else(||absent("no observed nerve V attainment timestamp",json!({"through_minute":world.time.0,"definition":"absence is not a zero-day attainment"})));
            rows[35]=stress_sources(world,context.events.unwrap())?["measurement"].clone();
        } else {for index in 32..=35 {rows[index]=absent("complete initial passive nerve capture unavailable; current bands and retained crossing peaks are separate observations",json!({"confirmed_crossing_peaks":world.players.iter().filter(|person|person.nerve.course.highest>=5).map(|person|person.id.0).collect::<Vec<_>>()}));}}
    }else{for index in 31..=35 {rows[index]=absent("saved pack does not define the five nerve grades",Value::Null);}}
    Ok(rows)
}

pub(super) fn observe(context:&Context<'_>)->Result<Vec<Value>> {
    let mut rows=Vec::new();let mut replayed=BTreeMap::new();
    for day in [7,14,30] {
        let world=context.day(day);
        let readings=if let Some(world)=world {campaign_readings(context,world,&mut replayed,day)?}else{MARKERS.iter().map(|_|absent("saved checkpoint unavailable",Value::Null)).collect()};
        for ((id,marker),mut row) in MARKERS.iter().zip(readings) {row["section"]=json!(SECTION);row["marker"]=json!(marker);row["mechanic_id"]=json!(id);row["day"]=json!(day);row["source_dimensions"]=json!({"checkpoint":"saved world or final completed prefix","window":"cumulative through observed minute unless details state otherwise"});rows.push(row);}
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    fn world()->World {
        let mut content=crate::test_support::content().clone();content.population.count=4;
        World::new(&content,&a2_battle::BattlePack::default(),1)
    }
    fn receipt(world:&mut World,name:&str,actors:Vec<PlayerId>,minute:u32,value:i32,second:Option<i32>) {
        let kind=world.content.chronicle_kinds.iter().find(|kind|kind.name==name).expect("authored receipt").id;
        world.chronicle.push(ChronicleEvent {id:EventId(world.chronicle.len() as u32),time:SimTime(minute),kind,actors,location:world.content.population.start,reasons:Vec::new(),item:None,commitment:None,fact:None,value,second,expedition:None});
    }
    #[test]
    fn nerve_incidence_counts_people_once_and_keeps_casualties_in_the_initial_cohort() {
        let mut world=world();world.time=SimTime(7*1440);world.players[1].body.level=17;
        world.players[0].life=a2_sim::state::Life::Dead {at:SimTime(4000),event:EventId(0)};
        let trace=vec![
            TuningEvent::NerveState {time:SimTime(0),player:PlayerId(0),stress:0,band:0,actor_level:1,alive:true},
            TuningEvent::NerveState {time:SimTime(1440),player:PlayerId(0),stress:100,band:5,actor_level:2,alive:true},
            TuningEvent::NerveState {time:SimTime(2880),player:PlayerId(0),stress:0,band:0,actor_level:2,alive:true},
            TuningEvent::NerveState {time:SimTime(3000),player:PlayerId(0),stress:100,band:5,actor_level:2,alive:true},
        ];
        let value=nerve_incidence(&world,&trace);
        assert_eq!(value["initial"]["numerator"],1);assert_eq!(value["initial"]["denominator"],4);
        assert_eq!(value["living"]["numerator"],0);assert_eq!(value["living"]["denominator"],3);
        assert_eq!(value["first_v_minute"],1440);
    }
    #[test]
    fn strain_and_relief_use_resulting_stress_and_the_typed_source() {
        let mut world=world();world.time=SimTime(10);
        let source=world.content.stress_causes[0].id;
        receipt(&mut world,"nerve-strained",vec![PlayerId(0)],2,40,Some(i32::from(source.0)));
        receipt(&mut world,"nerve-eased",vec![PlayerId(0)],3,25,Some(i32::from(source.0)));
        let trace=[
            TuningEvent::NerveState {time:SimTime(0),player:PlayerId(0),stress:10,band:0,actor_level:1,alive:true},
            TuningEvent::NerveState {time:SimTime(2),player:PlayerId(0),stress:40,band:2,actor_level:1,alive:true},
            TuningEvent::NerveState {time:SimTime(3),player:PlayerId(0),stress:25,band:1,actor_level:1,alive:true},
        ];
        let value=stress_sources(&world,&trace).unwrap();
        assert_eq!(value["sources"][0]["strain"],30);assert_eq!(value["sources"][0]["relief"],15);
        assert_eq!(value["sources"][0]["source_id"],source.0);
    }
    #[test]
    fn an_empty_opportunity_is_unobserved_and_a_known_empty_population_rate_is_zero() {
        assert_eq!(measurement(0,0,Value::Null)["status"],"unobserved");
        assert_eq!(measurement(0,4,Value::Null)["value_milli"],0);
    }
    #[test]
    fn a_combat_crossing_survives_a_lower_terminal_nerve_sample() {
        let mut world=world();world.time=SimTime(200);
        receipt(&mut world,"level-reached",vec![PlayerId(0)],100,5,None);
        world.players[0].nerve.course.highest=5;
        let trace=[TuningEvent::NerveState {time:SimTime(200),player:PlayerId(0),stress:0,band:0,actor_level:9,alive:true}];
        let value=nerve_incidence(&world,&trace);assert_eq!(value["initial"]["numerator"],1);assert_eq!(value["first_v_minute"],100);
    }
}
