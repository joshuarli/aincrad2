//! What a home would have a person do now: where they sleep and when they go to bed,
//! which door they take and when they give it up, who they ask in, who it all goes to,
//! and what they keep there.

use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_base::Lodging;
use a2_content::runtime::{FactName, SkillName, TraitName};
use a2_content::stats::Stat;
use a2_content::{Content, Dues, DwellingDef, DwellingFeature, Entry, ItemKind};
use a2_protocol::{Act, Action, Bundle, DwellingQuote, Failure, Good, HomeStatus, Proposal};
use super::{hours, means, outweighs, until_morning, Candidate, Hours};
use crate::agent::actions::uncommitted_col;
use crate::agent::{group_follower, known_dead, leads_company, route, safe_town, trait_value, Deliberation};
use crate::view::AgentView;

/// The craft that works at what a feature of a dwelling gives.
const fn craft_of(feature:DwellingFeature)->Option<SkillName> {
    match feature {
        DwellingFeature::Forge=>Some(SkillName::Smithing),
        DwellingFeature::Bench=>Some(SkillName::Carpentry),
        DwellingFeature::Loom|DwellingFeature::CuringRack=>Some(SkillName::Tailoring),
        // A shopfront is a cook's dining room: with a kitchen behind it, the home is a house to serve from.
        DwellingFeature::Kitchen|DwellingFeature::Larder|DwellingFeature::Shopfront=>Some(SkillName::Cooking),
        DwellingFeature::Still|DwellingFeature::Cellar=>Some(SkillName::Mixing),
        DwellingFeature::Dock=>Some(SkillName::Fishing),
        DwellingFeature::Bath|DwellingFeature::Garden|DwellingFeature::View|DwellingFeature::Stable=>None,
    }
}

/// Where the person would lie down away from a home: out of doors when paying for a
/// bunk would leave them nothing to eat on, a room of the inn when their purse covers
/// the pack's count of nights in one, a bunk otherwise. Away from any inn they keep the
/// choice they had.
pub(in crate::agent) fn lodging(view:&Deliberation,content:&Content)->Lodging {
    let beds=&view.here.life.housing.beds;
    let fee=|bed:Lodging|beds.iter().find(|quote|quote.bed==bed).map(|quote|quote.fee);
    let (Some(bunk),Some(room))=(fee(Lodging::Bunk),fee(Lodging::Room)) else {return view.me.policy.lodging;};
    // Food comes before a bed: a day's plain meals are kept back from what a bunk is paid with.
    if bunk>0&&u64::from(uncommitted_col(view))<u64::from(bunk)+u64::from(means(view,content).board) {return Lodging::Rough;}
    let nights=i64::from(content.household.room_nights);
    if nights>0&&room>0&&i64::from(uncommitted_col(view).saturating_sub(means(view,content).board))>=i64::from(room)*nights {Lodging::Room} else {Lodging::Bunk}
}

/// What an invitation to share a home is worth to the one asked. It is worth nothing to
/// someone who could not keep up their share, or who already lives somewhere no worse;
/// otherwise as much as company is to them.
pub(in crate::agent) fn tenancy_value(view:&AgentView<'_>,content:&Content,dwelling:DwellingId)->i32 {
    let refused=-i32::from(content.tuning.proposal_threshold)-i32::from(content.agent_scoring.tenancy_refusal_margin);
    let Some(def)=content.dwellings.get(dwelling.index()) else {return refused;};
    let Some(tenure)=content.household.tenure(def.rung) else {return refused;};
    // What their share would be is plain where the place is; asked from afar, they reckon
    // that the one who asked lives there, so a shared rent is split two ways at least.
    let weekly=view.here.life.housing.dwellings.iter().find(|quote|quote.dwelling==dwelling).map_or_else(
        ||match tenure.dues {Dues::Each=>def.rent_weekly.unwrap_or(0),Dues::Shared=>def.rent_weekly.unwrap_or(0).div_ceil(2),Dues::Once=>0},|quote|quote.weekly);
    if i64::from(uncommitted_col(view))<i64::from(weekly)*i64::from(content.household.reserve_weeks) {return refused;}
    if let Some(home)=&view.me.home && (home.comfort>=def.comfort&&home.share<=weekly) {return refused;}
    trait_value(view,content,TraitName::Sociability)
}

/// Whether a kind of thing is a furnishing that adds places to the store of a home it stands in.
fn keeps_things(content:&Content,kind:ItemKindId)->bool {
    content.furnishings.iter().find(|furnishing|furnishing.item==kind).is_some_and(|furnishing|content.household.storing.iter().any(|storing|storing.kind==furnishing.kind&&storing.places>0))
}
/// Whether the person's home has no place left in its store and a slot free for something
/// that would give it more: they would stand a chest or a shelf there if they had one,
/// and anyone who makes such things has a buyer in them.
pub(in crate::agent) fn wants_storage(view:&AgentView<'_>,content:&Content)->bool {
    view.me.home.as_deref().is_some_and(|home|home.places_used>=home.places&&home.furnishings.len()<usize::from(content.dwellings[home.dwelling.index()].furnish_slots))
}

fn slotted(view:&AgentView<'_>,content:&Content,name:SkillName)->bool {content.runtime.skill(name).is_some_and(|skill|view.me.skills.iter().any(|held|held.skill==skill))}
fn friends(view:&AgentView<'_>)->Vec<PlayerId> {
    let mut company:Vec<_> = view.relationships.iter().filter(|relation|relation.friend).map(|relation|relation.player).collect();
    // The standing spouse remains a household companion after ordinary memory eviction.
    if let Some(spouse)=view.me.romance.marriage.as_ref().and_then(|bond|bond.other(view.me.id)) {company.push(spouse);}
    company.sort();company.dedup();company
}

/// How well a place suits who the person is: a station for a craft they practise, a
/// room to themself if they are timid, a friend already under its roof.
fn suits(view:&AgentView<'_>,content:&Content,def:&DwellingDef,tenants:&[PlayerId],friends:&[PlayerId])->i32 {
    let trade=def.features.iter().filter(|feature|craft_of(**feature).is_some_and(|craft|slotted(view,content,craft))).count();
    let quiet=def.beds==1&&trait_value(view,content,TraitName::Boldness)<i32::from(content.agent_scoring.quiet_home_boldness);
    let company=tenants.iter().any(|tenant|friends.contains(tenant));
    i32::try_from(trade).expect("a dwelling has few features")*content.agent_scoring.home_trade_weight+i32::from(quiet)*content.agent_scoring.home_quiet_weight+i32::from(company)*content.agent_scoring.home_company_weight
}

/// What the person reckons a week of a place would cost them once they lived there. An
/// empty place held for one rent between its tenants is reckoned as shared with the
/// friends standing here who have no place in this town, as far as it has beds for them:
/// whoever takes a house with friends about counts on asking them in.
fn reckoned_weekly(view:&AgentView<'_>,content:&Content,quote:&DwellingQuote,friends:&[PlayerId])->u32 {
    let def=&content.dwellings[quote.dwelling.index()];
    if !quote.tenants.is_empty()||friends.is_empty()||content.household.tenure(def.rung).is_none_or(|tenure|tenure.dues!=Dues::Shared) {return quote.weekly;}
    let housed=|who:PlayerId|view.here.life.housing.dwellings.iter().any(|other|other.tenants.contains(&who));
    let company=view.here.players.iter().filter(|seen|friends.contains(&seen.player)&&!housed(seen.player)).count().min(usize::from(def.beds).saturating_sub(1));
    quote.weekly.div_ceil(u32::try_from(company).expect("no more than its beds")+1)
}

/// How a night in a bed of some comfort would leave this person: 2 slept well, 1 neither
/// well nor badly, 0 badly.
fn night_in(view:&AgentView<'_>,content:&Content,comfort:u8)->u8 {
    let rules=&content.household;
    let need=view.stat(content,Stat::ComfortNeed,i32::from(rules.comfort_need));
    if i32::from(comfort)>=need {2} else if i32::from(comfort)+i32::from(rules.badly_short)<=need {0} else {1}
}
/// How a night in the bed the person would lie down in tonight, away from any home,
/// would leave them, on the same scale; a night out of doors is worse than any bed.
fn night_now(view: &Deliberation,content:&Content)->Option<u8> {
    let bed=content.household.bed(lodging(view,content))?;
    if bed.leaves.is_some() {None} else {Some(night_in(view,content,bed.comfort))}
}

/// The door the person would take of those open to them here: the one that suits them
/// best among those their purse covers, and the cheapest of those. Someone with no home
/// takes no door they would sleep worse behind than in the bed they have, unless they
/// are hard up and its week is cheaper than a week of that bed. One whose
/// week costs no more than a week of the inn's bunks is covered once its first week and
/// a day's meals are; a dearer one once the purse also covers the rest of the pack's
/// weeks of what it costs beyond the bunks. `than` is the home they have, which only
/// something that suits them better, or as well and more comfortably, is worth
/// leaving, and only with the pack's weeks of its rent in hand.
fn door<'a>(view:&'a Deliberation,content:&Content,spare:u32,than:Option<&HomeStatus>)->Option<&'a DwellingQuote> {
    let quotes=&view.here.life.housing.dwellings;
    if !quotes.iter().any(|quote|quote.open&&quote.due<=spare) {
        for quote in quotes {view.note(crate::instrumentation::Stage::HousingCandidate,None,Err(if quote.open {crate::instrumentation::Reason::InsufficientCol}else{crate::instrumentation::Reason::NoVacancy}));}return None;
    }
    let weeks=i64::from(content.household.reserve_weeks);
    let friends=friends(view);
    let purse=means(view,content);
    let (bunks,slept)=(i64::from(purse.bed)*7,night_now(view,content));
    let covered=|quote:&DwellingQuote|{
        let weekly=i64::from(reckoned_weekly(view,content,quote,&friends));
        if than.is_some() {i64::from(quote.due)+weekly*weeks} else {i64::from(quote.due)+i64::from(purse.board)+(weekly-bunks).max(0)*(weeks-1).max(0)}
    };
    // Someone hard up takes a worse night for a cheaper week: it is better than the ground they are headed for.
    let cheaper=|quote:&DwellingQuote|purse.hard_up()&&i64::from(reckoned_weekly(view,content,quote,&friends))<bunks;
    let within=|quote:&&DwellingQuote|{
        use crate::instrumentation::{Stage,Reason as R};
        let reason=if !quote.open {Some(R::NoVacancy)}else if than.is_some_and(|home|home.dwelling==quote.dwelling) {Some(R::NoNeed)}
            else if quote.due>spare {Some(R::InsufficientCol)}else if i64::from(spare)<covered(quote) {Some(R::Reserve)}
            else if !(than.is_some()||cheaper(quote)||slept.is_none_or(|now|night_in(view,content,content.dwellings[quote.dwelling.index()].comfort)>=now)) {Some(R::WorseHome)}else{None};
        view.note(Stage::HousingCandidate,None,reason.map_or(Ok(()),Err));reason.is_none()
    };
    let held=than.map(|home|{let def=&content.dwellings[home.dwelling.index()];(suits(view,content,def,&home.housemates,&friends),home.comfort)});
    quotes.iter().filter(within).map(|quote|(quote,&content.dwellings[quote.dwelling.index()]))
        .map(|(quote,def)|(quote,suits(view,content,def,&quote.tenants,&friends),def.comfort))
        .filter(|(_,suit,comfort)|view.gate(crate::instrumentation::Stage::HousingOffer,None,held.is_none_or(|(now,had)|*suit>now||*suit==now&&*comfort>had),crate::instrumentation::Reason::WorseHome))
        .min_by_key(|(quote,suit,_)|(std::cmp::Reverse(*suit),quote.weekly,quote.dwelling)).map(|(quote,..)|quote)
}

/// Going to bed. At night a person sleeps till morning, where they are if it is safe
/// and otherwise in the nearest town they know: in their home, in the bed they would
/// take at the inn if they can pay for it, or out of doors. Home is also where the
/// tired go to bed by day, long before they would pay an inn to. A night's sleep
/// matters what the pack says and more the more tired the person is; by day it is only
/// the tiredness that asks. Either is weighed against what they meant to do. Someone
/// who follows another sleeps when the one they follow does, and nobody mustered for a
/// raid turns in on it. A bed refused for want of col or of leave to sleep here is not asked
/// for again at once; a failure of anything else (a late answer, a short purchase) is no
/// reason to stay up.
fn bed(view:&Deliberation,content:&Content)->Option<Candidate> {
    let (rules,day)=(&content.household,&content.leisure.day);
    let refused=view.failures.iter().any(|failure|matches!(failure,Failure::InsufficientCol|Failure::NotAllowedHere));
    if day.night_urge==0||group_follower(view)||view.me.raid.is_some()||refused {return None;}
    let tired=i32::try_from(mul_div(i64::from(day.night_urge),i64::from(view.me.fatigue),i64::from(content.tuning.fatigue_penalty_at.max(1)))).expect("tiredness fits");
    let at_home=view.me.home.as_deref().is_some_and(|home|content.dwellings[home.dwelling.index()].location==view.me.location);
    let (score,minutes)=if hours(view,content)==Hours::Night {(i32::from(day.night_urge)+tired,until_morning(view,content))}
        else if at_home&&!leads_company(view)&&view.me.party.is_none()&&view.me.fatigue>=rules.bedtime_fatigue&&view.me.fatigue>0 {(tired,u32::from(content.tuning.max_episode_minutes))}
        else {return None;};
    let asleep=u8::try_from(minutes.div_ceil(60).clamp(1,6)).expect("a rest is a few hours");
    let action=if content.locations[view.me.location.index()].safe {
        // Nobody asks for a bed they cannot pay for: the bed they would take is the one their purse allows.
        let fee=if at_home {0} else {let bed=lodging(view,content);view.here.life.housing.beds.iter().find(|quote|quote.bed==bed).map(|quote|quote.fee).or(view.here.inn.as_ref().map(|quote|quote.fee))?};
        if fee>view.me.col {return None;}
        Action::Rest {hours:asleep}
    } else {Action::Travel {to:safe_town(view,content,false).and_then(|town|route(view,content,town))?.0}};
    outweighs(view,content,score,&action).then(||Candidate {score,acts:Vec::new(),action:Some(action)})
}

/// Someone who holds a close friend to be dead, and holds that friend to have had a
/// place in another town, goes there to see to what was left: whoever was named heir
/// finds what is theirs and the bed kept for them. Nobody knows whether they were named,
/// so it is the friends who were close enough to have been who go. It weighs as a promise
/// does. Standing in the town shows them who holds the place now, and that ends it.
fn to_a_dead_friends_door(view:&Deliberation,content:&Content)->Option<Candidate> {
    let holder=content.runtime.fact(FactName::DwellingHolder)?;
    let close=|player:PlayerId|view.relationships.with(player).is_some_and(|tie|tie.friend&&tie.affinity>=content.household.heir_affinity);
    let (_,to,_)=view.beliefs.outlines_of_kind(holder).filter_map(|held|{
        let friend=PlayerId(u32::try_from(held.value).ok()?);
        let place=content.dwellings.get(usize::try_from(held.fact.a).ok()?)?.location;
        if place==view.me.location||!close(friend)||!known_dead(view,friend) {return None;}
        route(view,content,place).map(|(to,walk)|(place,to,walk))
    }).min_by_key(|(place,_,walk)|(*walk,*place))?;
    let score=i32::from(content.tuning.obligation_base);
    let action=Action::Travel {to};
    (!group_follower(view)&&!leads_company(view)&&outweighs(view,content,score,&action)).then(||Candidate {score,acts:Vec::new(),action:Some(action)})
}

pub(super) fn candidates(view:&Deliberation,content:&Content)->Vec<Candidate> {
    let rules=&content.household;
    if rules.tenures.is_empty()||!view.me.alive {return Vec::new();}
    let housing=&view.here.life.housing;
    let spare=uncommitted_col(view);
    let passing=|score:i32,acts:Vec<Act>|Candidate {score,acts,action:None};
    let mut offered:Vec<Candidate>=to_a_dead_friends_door(view,content).into_iter().collect();
    // What a dead friend left in a place the person does not live in is fetched when they are there.
    if let Some(left)=housing.dwellings.iter().find(|quote|!quote.left.is_empty()) {
        let room=16usize.saturating_sub(view.me.inventory.iter().filter(|entry|entry.item.is_some()).count());
        let goods:Vec<Good>=left.left.iter().filter(|good|matches!(good,Good::Item {..})).take(room).cloned().collect();
        if !goods.is_empty() {offered.push(passing(content.agent_scoring.claim_bequest_priority,vec![Act::Take {goods:Bundle {goods}}]));}
    }
    let Some(home)=view.me.home.as_deref() else {
        // A door is looked for in the town where they have a bed paid for tonight, and in
        // one where they would lie down out of doors: where their nights are spent is
        // where a home is worth having.
        let slept_here=housing.beds.iter().any(|quote|matches!(quote.bed,Lodging::Bunk|Lodging::Room)&&quote.fee==0);
        let sleeps_out=!housing.beds.is_empty()&&lodging(view,content)==Lodging::Rough;
        if (slept_here||sleeps_out) && let Some(quote)=door(view,content,spare,None) {offered.push(passing(content.agent_scoring.rent_home_priority,vec![Act::Rent {dwelling:quote.dwelling}]));}
        offered.extend(bed(view,content));
        return offered;
    };
    let def=&content.dwellings[home.dwelling.index()];
    let at_home=def.location==view.me.location;
    // A home they have stopped coming back to is given up from wherever they are, for a
    // door where they are now if one fits.
    if rules.leave_after_nights>0&&home.nights_away>=rules.leave_after_nights {
        let mut acts=vec![Act::MoveOut];
        if let Some(quote)=door(view,content,spare,None) {acts.push(Act::Rent {dwelling:quote.dwelling});}
        offered.push(passing(content.agent_scoring.leave_home_priority,acts));
        return offered;
    }
    if at_home {
        // Behind, the week of grace is for finding the col. On its last day, still unable
        // to catch up: go somewhere cheaper, or go, before being put out.
        if home.missed>0&&view.time.day>=home.paid_through_day&&u64::from(spare)<u64::from(home.share)+u64::from(home.owed) {
            let mut acts=vec![Act::MoveOut];
            if let Some(quote)=housing.dwellings.iter().filter(|quote|quote.open&&quote.dwelling!=home.dwelling&&quote.weekly<home.share&&quote.due<=spare).min_by_key(|quote|(quote.weekly,quote.dwelling)) {acts.push(Act::Rent {dwelling:quote.dwelling});}
            offered.push(passing(content.agent_scoring.leave_home_priority,acts));
            return offered;
        }
        if let Some(quote)=door(view,content,spare,Some(home)) {offered.push(passing(content.agent_scoring.rent_home_priority,vec![Act::MoveOut,Act::Rent {dwelling:quote.dwelling}]));}
        let unique=||view.me.inventory.iter().filter(|entry|entry.item.is_some());
        let kind=|entry:&a2_protocol::InventoryEntry|content.items[entry.kind.index()].kind;
        // A weapon kept at home is fetched when the one carried is gone or broken.
        if view.me.weapon.as_ref().is_none_or(|weapon|weapon.durability==0)&&!unique().any(|entry|kind(&entry)==ItemKind::Weapon&&entry.durability>0)&&unique().count()<16
            && let Some(lot)=home.store.iter().find(|lot|lot.by==view.me.id&&matches!(lot.good,Good::Item {..})) {
            offered.push(passing(content.agent_scoring.retrieve_weapon_priority,vec![Act::Take {goods:Bundle {goods:vec![lot.good.clone()]}}]));
        }
        // A furnishing they hold is stood in a free slot: one that keeps things first when
        // the store has no place left, and otherwise whatever they have.
        let full=wants_storage(view,content);
        if home.furnishings.len()<usize::from(def.furnish_slots) && let Some(entry)=unique().filter(|entry|kind(entry)==ItemKind::Furnishing).min_by_key(|entry|(!(full&&keeps_things(content,entry.kind)),entry.item)) {
            offered.push(passing(content.agent_scoring.furnish_home_priority,vec![Act::Furnish {item:entry.item.expect("a thing of a kind")}]));
        }
        // With no place left and nothing to stand, a chest or shelf from a cleared home is
        // bought if the purse still covers the weeks of rent a home is taken on.
        let reserve=u64::from(home.share)*u64::from(rules.reserve_weeks)+u64::from(home.owed);
        if full&&unique().count()<16&&!unique().any(|entry|keeps_things(content,entry.kind))
            && let Some(lot)=housing.estate.iter().filter(|lot|lot.item.is_some()&&keeps_things(content,lot.kind)&&u64::from(lot.price)+reserve<=u64::from(spare)).min_by_key(|lot|(lot.price,lot.item)) {
            offered.push(passing(content.agent_scoring.buy_home_storage_priority,vec![Act::Buy {vendor:lot.vendor,item:lot.kind,qty:1}]));
        }
        // Gear that is not worn is left at home, but for one weapon to fall back on: once
        // the best of what they hold is what they wear, so that nothing about to be put on
        // is put away instead.
        let promised=|item:ItemId|view.commitments.iter().flat_map(|commitment|&commitment.offered_items).any(|offered|offered.item==item);
        let worn=|item:ItemId|view.me.weapon.as_ref().is_some_and(|weapon|weapon.item==item)||view.me.armor.contains(item);
        let spares:Vec<_>=unique().filter(|entry|matches!(kind(entry),ItemKind::Weapon|ItemKind::Armor)).filter_map(|entry|entry.item.map(|item|(kind(&entry),item))).filter(|(_,item)|!worn(*item)&&!promised(*item)).collect();
        let kept=spares.iter().find(|(kind,_)|*kind==ItemKind::Weapon).map(|(_,item)|*item);
        let room=usize::from(home.places.saturating_sub(home.places_used)).min(a2_model::reckon::MAX_STORE.saturating_sub(home.store.len()));
        let goods:Vec<Good>=spares.iter().filter(|(_,item)|Some(*item)!=kept).map(|(_,item)|Good::Item {item:*item}).take(room).collect();
        let settled=||{let mut worn=Vec::new();crate::agent::actions::equip_owned(view,content,&mut worn);worn.is_empty()};
        if !goods.is_empty()&&settled() {offered.push(passing(content.agent_scoring.stow_home_goods_priority,vec![Act::Stow {goods:Bundle {goods}}]));}
        // A friend who is here and has no place in this town is asked in, where a bed is
        // free and the place is not open to all: on the day a week of rent begins, so that
        // someone who said no is not asked again before the next.
        let asked=|to:PlayerId|view.commitments.iter().any(|commitment|commitment.proposer==view.me.id&&commitment.recipient==to&&matches!(commitment.proposal,Proposal::Tenancy {..}));
        let housed=|who:PlayerId|housing.dwellings.iter().any(|quote|quote.tenants.contains(&who));
        let week_begins=home.paid_through_day.wrapping_sub(view.time.day)%7==6;
        if week_begins&&content.household.tenure(def.rung).is_some_and(|tenure|tenure.entry==Entry::Invited)&&housing.dwellings.iter().any(|quote|quote.dwelling==home.dwelling&&quote.vacant>0)&&!view.here.players.is_empty() {
            let friends=friends(view);
            let spouse=view.me.romance.marriage.as_ref().and_then(|bond|bond.other(view.me.id));
            if let Some(to)=view.here.players.iter().map(|seen|seen.player).filter(|seen|friends.contains(seen)&&!housed(*seen)&&!asked(*seen))
                .min_by_key(|seen|(Some(*seen)!=spouse,*seen)) {
                offered.push(passing(content.agent_scoring.invite_tenant_priority,vec![Act::Propose {to,proposal:Proposal::Tenancy {dwelling:home.dwelling},via:None}]));
            }
        }
    }
    offered.extend(bed(view,content));
    // What is theirs goes to the friend they like best, if they like one well enough.
    if view.me.heir.is_none_or(|heir|known_dead(view,heir)) {
        let best=view.relationships.iter().filter(|relation|relation.friend&&relation.affinity>=rules.heir_affinity&&!relation.dead).min_by_key(|relation|(std::cmp::Reverse(relation.affinity),relation.player)).map(|relation|relation.player);
        if best!=view.me.heir {offered.push(passing(content.agent_scoring.name_heir_priority,vec![Act::NameHeir {heir:best}]));}
    }
    offered
}

#[cfg(test)]
mod tests;
