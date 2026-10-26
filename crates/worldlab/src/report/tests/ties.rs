//! Who knew whom: the people who mattered on a sheet, the drawing of them, and group sheets.
use super::*;
use a2_analysis::ties::{self,Ties};
use a2_base::ids::{ExpeditionId,RaidId};

/// The block of a person's sheet that tells who mattered to them, where it has one.
fn mattered(sheet:&str)->Option<&str> {super::section_of(sheet,"relationships")}
/// The keys a fragment's links open, in order.
fn opened(fragment:&str)->Vec<&str> {fragment.split("data-ref=\"").skip(1).map(|rest|rest.split('"').next().unwrap()).collect()}
/// The rows of the block: one for each of the closest.
fn rows(block:&str)->Vec<&str> {block.split("<div class=\"row person\">").skip(1).map(|row|row.split("</div>").next().unwrap()).collect()}

#[test]
fn a_sheet_ranks_the_people_who_mattered_by_what_passed_and_says_how_things_stand_now() {
    let (saved,html)=climb();
    let entries=templates(html);
    // A sheet is told once, as of the end of the run, so it is read against that world and not against an earlier tab's.
    for (tab,world) in [("floor-2",&saved.world)] {
        let weighed=Ties::new(world,&saved.content);
        let serves=|key:&str|entries.iter().filter(|(known,tabs,_)|*known==key&&tabs.as_ref().is_none_or(|tabs|tabs.contains(&tab))).count();
        let (mut told_rows,mut full)=(0,0);
        for player in &world.players {
            // Only the first few places in the standings have the full sheet.
            let Some(sheet)=full_sheet(html,tab,player.id) else {continue;};
            full+=1;
            let ranked=weighed.of(world,player.id);
            // A tie with no act of either to tell is not told, so a person whose every tie is of that kind has no block.
            let teller=a2_analysis::tie_tales::TieTeller::new(world,&saved.content);
            let Some(block)=mattered(sheet) else {
                let standings=ties::standings(world,player.id);
                assert!(ranked.iter().all(|tie|teller.tell_for(player.id,tie,standings.iter().find(|(to,_)|*to==tie.other).map(|(_,standing)|standing),true).arc==a2_analysis::tie_tales::Arc::Brief),"{tab}: someone with a tie to tell has a block");continue;
            };
            let standings=ties::standings(world,player.id);
            // The drawing: a dot for each of the first twelve, in rank order, each a link.
            // A person known only by the groups they were of has a block with no ties to draw or rank.
            let Some(drawn_part)=block.split("<svg class=\"ego\"").nth(1) else {
                assert!(ranked.is_empty(),"{tab}: a block with ties is drawn");continue;
            };
            let drawing=drawn_part.split("</svg>").next().unwrap();
            let drawn:Vec<String>=ranked.iter().take(12).map(|tie|Ref::Player(tie.other).key()).collect();
            assert_eq!(opened(drawing),drawn,"{tab}: the drawing is of the weightiest ties in order");
            assert_eq!(drawing.matches("<path class=").count(),drawn.len());
            // Every one of them is named, the fallen by a dagger and a hollow dot.
            assert_eq!(drawing.matches("<text ").count(),drawn.len(),"{tab}: every name is drawn");
            let fallen=ranked.iter().take(12).filter(|tie|!world.players[tie.other.index()].is_alive()).count();
            assert_eq!(drawing.split("<circle class=\"t").skip(1).filter(|dot|dot.split('"').next().unwrap().ends_with(" gone")).count(),fallen,"a hollow dot has fallen");
            assert_eq!(drawing.matches('\u{2020}').count(),fallen);
            // The rows: the closest three, each opening on who it is.
            let listed=rows(block);
            let ctx_ties=weighed.of(world,player.id);
            // "Against the record" is said of one friend of a person at most, the first it holds of.
            let mut said_against_record=false;
            let tales:Vec<_>=ctx_ties.iter().map(|tie|{let standing=standings.iter().find(|(to,_)|*to==tie.other).map(|(_,standing)|standing);let tale=teller.tell_for(player.id,tie,standing,!said_against_record);said_against_record|=tale.contradicts_friend;(tie,tale)}).collect();
            let order:Vec<_>=tales.into_iter().filter(|(_,tale)|tale.arc!=a2_analysis::tie_tales::Arc::Brief).take(super::super::ties::TOLD).collect();
            // A marriage is a row of its own, first (the latest first), and its spouse is not told again among the ties.
            let mut spouses:Vec<_>=Vec::new();
            for bond in world.marriages.iter().rev() {if let Some(spouse)=bond.other(player.id)&&!spouses.contains(&spouse) {spouses.push(spouse);}}
            let order:Vec<_>=order.into_iter().filter(|(tie,_)|!spouses.contains(&tie.other)).collect();
            let expected:usize=(spouses.len()+order.len()).min(3);
            assert_eq!(listed.len(),expected,"the rows are each marriage, then the first few of those with an act to tell, three at most");
            for (row,spouse) in listed.iter().zip(&spouses) {
                assert_eq!(opened(row)[0],Ref::Player(*spouse).key());
                assert!(row.contains("<span class=\"detail\">spouse")||row.contains("<span class=\"detail\">former spouse"),"a spouse is said to be one: {row}");
            }
            for (row,(tie,tale)) in listed.iter().skip(spouses.len()).zip(&order) {
                assert_eq!(opened(row)[0],Ref::Player(tie.other).key());
                let standing=standings.iter().find(|(to,_)|*to==tie.other).map(|(_,standing)|standing);
                // What passed is one sentence under the name, as the one teller says the tie.
                if let Some(said)=row.split("<span class=\"said\">").nth(1) {
                    // How often they hunted together leads; what passed follows as the one teller says it.
                    let said=unlinked(said.trim_end_matches("</span>")).replace("&#39;","'").replace("&quot;","\"");
                    assert!(said.ends_with(&tale.told.text),"the sheet says the tie as the one teller does: {said}");
                }
                let how=row.split("<span class=\"said\">").next().unwrap().rsplit("<span class=\"detail\">").next().unwrap();
                let friend=how.starts_with("friend");
                let mourned=tale.arc==a2_analysis::tie_tales::Arc::Bereaved;
                assert_eq!(friend,standing.is_some_and(|standing|standing.friend)&&!tale.marriage&&!mourned,"a friend is told so, and a spouse is not: {row}");
                assert!(!unlinked(row).contains(" more."),"no row is cut off with a count: {row}");
                told_rows+=1;
            }
            for key in opened(block) {assert!(opens_one_entry(serves(key),key),"{tab}: {key} opens one entry of this tab");}
            // Those they knew by sight are one link to the directory, and are counted once in it.
            let named:std::collections::BTreeSet<&str>=opened(block).into_iter().filter(|key|key.starts_with('p')).collect();
            assert!(block.contains(" they knew by sight")||ties::acquaintances(world,player.id)<=named.len(),"{tab}: the rest of those they know are counted");
        }
        assert!(full>0&&told_rows>=full,"{tab}: most people had someone who mattered");
    }
}

#[test]
fn every_company_and_household_has_a_sheet_that_agrees_with_the_world_and_people_link_to_theirs() {
    let (saved,html)=climb();
    let coverage:Vec<_>=[("floor-1",&saved.floors[0].world),("floor-2",&saved.world)].into_iter().map(|(tab,world)|(tab,world.time.day(),ties::companies(world,&saved.content).len(),ties::households(world,&saved.content).len())).collect();
    // A native run need not form each group type by every captured moment.
    assert!(coverage.iter().any(|(_,_,companies,_)|*companies>0),"the sample exercises a real hunting company: {coverage:?}");
    assert!(coverage.iter().any(|(_,_,_,homes)|*homes>0),"the sample exercises real households: {coverage:?}");
    for (tab,world) in [("floor-1",&saved.floors[0].world),("floor-2",&saved.world)] {
        let (guide,story)=tab_panels(html,tab);
        let companies=ties::companies(world,&saved.content);let homes=ties::households(world,&saved.content);
        let anchor=format!("{tab}/companies");
        assert!(guide.contains(">Bands and guilds</a>"),"the companies and households are part of the Bands and guilds destination");
        let section=story.split(&format!("<section id=\"{anchor}\" class=\"groups\">")).nth(1).expect("the groups section");
        // The tab lists the companies still at it in its stretch and on its floor, with the most hunts first.
        let since=(tab!="floor-1").then(||saved.floors[0].time);
        let floor=saved.content.floors.iter().find(|floor|format!("floor-{}",floor.number)==tab);
        let scoped:Vec<_>=companies.iter().filter(|company|since.is_none_or(|since|company.last>since)&&(company.grounds.is_empty()||company.grounds.iter().any(|(place,_)|floor.is_none_or(|floor|floor.locations.contains(place))))).collect();
        // Each party's strip opens its company's sheet; the people named beside it open their own.
        match section.split("<h2>Hunting parties</h2>").nth(1) {
            Some(listed)=>assert_eq!(opened(listed.split("</section>").next().unwrap()).into_iter().filter(|key|key.starts_with('c')&&key[1..].chars().all(|digit|digit.is_ascii_digit())).collect::<Vec<_>>(),scoped.iter().take(6).map(|company|Ref::company(company).key()).collect::<Vec<_>>()),
            None=>assert!(scoped.is_empty(),"{tab}: companies at it in the stretch are listed"),
        }
        // A sheet is told once, as of the end of the run, so it is read against that world and not against an earlier tab's.
        if tab!="floor-2" {continue;}
        for company in &companies {
            let key=Ref::company(company).key();
            // Everyone in a company links to it from their own sheet, and its sheet says what the world holds of it.
            // A company is told in its tab's list and in the sheets of its rosters, and its members' sheets tell how often they hunted with each.
            // Past the page's list a company has a sheet only where a full sheet links it.
            if !has_entry(html,tab,&key) {continue;}
            let sheet=entry_in(html,tab,&key);
            let (from,to)=(company.first.day(),company.last.day());
            assert!(unlinked(sheet).contains(&if from==to {format!("Hunted together on day {from}")} else {format!("Hunted together from day {from} to day {to}")}),"{}",unlinked(sheet));
            // The lede says when and where; who hunted together is the title, whose names are links.
            let lede=sheet.split("<p class=\"lede\">").nth(1).unwrap().split("</p>").next().unwrap();
            assert!(opened(lede).iter().all(|key|key.starts_with('l')),"the lede links places only: {lede}");
            assert_eq!(sheet.contains("<dt>How it ended</dt>"),company.ended!=ties::Ended::Apart,"a company stopped by nothing recorded has no end to tell");
        }
        for home in &homes {
            if !has_entry(html,tab,&Ref::Household(home.dwelling).key()) {continue;}
            let sheet=entry_in(html,tab,&Ref::Household(home.dwelling).key());
            let tenants=&world.dwellings[home.dwelling.index()].tenants;
            // Who lives there, the best ranked first and five at most, is who the world has there.
            let standings=Standings::new(saved);
            let mut best:Vec<_>=tenants.iter().copied().collect();best.sort_by_key(|tenant|(standings.players[tenant.index()].rank,*tenant));best.truncate(5);
            match super::section_of(sheet,"living") {
                Some(living)=>assert_eq!(opened(living),best.iter().map(|tenant|Ref::Player(*tenant).key()).collect::<Vec<_>>(),"{tab}: who lives there is who the world has there"),
                None=>assert!(tenants.is_empty()),
            }
            for tenant in tenants {if let Some(sheet)=full_sheet(html,tab,*tenant) {assert!(sheet.contains(&format!("data-ref=\"{}\"",Ref::Household(home.dwelling).key())),"{tab}: a tenant's sheet links their household");}}
        }
    }
    // A company that hunted on after the first fall has more hunts in the later tab, and is stored once, told as of the later.
    let (early,late)=(ties::companies(&saved.floors[0].world,&saved.content),ties::companies(&saved.world,&saved.content));
    assert!(late.len()>=early.len());
    let entries=templates(html);
    for company in &early {
        let key=Ref::company(company).key();
        let later=late.iter().find(|other|other.members==company.members).expect("a company of the first tab is one of the second");
        let stored=entries.iter().filter(|(known,_,_)|*known==key).count();
        if stored>0&&later.hunts.len()>company.hunts.len() {assert_eq!(stored,1,"{key} is stored once, as the later tab tells it");}
    }
}

#[test]
fn a_raids_company_has_a_sheet_that_opens_its_fight_and_says_how_it_came_out() {
    let mut saved=fixture();
    for minute in [100,200] {event(&mut saved,"raid-announced",vec![PlayerId(0)],minute);}
    let muster=event(&mut saved,"raid-formed",vec![PlayerId(0),PlayerId(1)],300);
    saved.world.raids.push(a2_sim::state::Raid {id:RaidId(0),leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(1)],active:false,muster:None,loot_cursor:0,boss:BossId(0)});
    let attempt=event(&mut saved,"boss-attempt",vec![PlayerId(0),PlayerId(1)],320);
    let mut fight=boss_fight(&saved,vec![attempt]);fight.raid=Some(RaidId(0));fight.time=SimTime(320);saved.world.fights.push(fight);
    let found=ties::raids(&saved.world,&saved.content);
    assert_eq!(found.len(),1);
    assert_eq!((found[0].mustered.clone(),found[0].muster,found[0].calls_before,found[0].outcome),(vec![PlayerId(0),PlayerId(1)],muster,1,ties::RaidOutcome::Repelled(SimTime(320))),"the call that mustered them is not one that mustered nobody");
    let html=render(&saved);
    let sheet=sheet_in(&html,"r0");
    assert!(unlinked(sheet).contains(" called the march, and 2 answered. They went in on day 0 and came away with Illfang the Kobold Lord still standing."),"{}",unlinked(sheet));
    assert!(unlinked(sheet).contains("after 1 call that mustered nobody"),"{}",unlinked(sheet));
    // The march as its stages, and the fight it fought as a row that opens its sheet.
    assert!(sheet.contains("<span class=\"k\">Boss stood</span><span class=\"v end\">Defeat</span>"),"{sheet}");
    assert!(sheet.contains("<h2>The fight</h2>")&&sheet.contains("<a class=\"ref\" data-ref=\"e0\" data-kind=\"battle\">Raid battle · Illfang the Kobold Lord · Defeated</a>"),"what the company did together opens the boss fight: {sheet}");
    for member in [0,1] {assert!(sheet_in(&html,&format!("p{member}")).contains("<a class=\"more\" data-ref=\"r0\" data-kind=\"group\">Marches they mustered for</a>"));}
    let section=html.split("<section id=\"companies\" class=\"groups\">").nth(1).unwrap();
    assert!(section.contains("<h2>Raid companies</h2>")&&opened(section).contains(&"r0"));
}

/// A chip or mention of an outing or a raid says how it came out in the one outcome vocabulary,
/// so that success and failure read in different colours; its sheet and the words about it agree.
#[test]
fn outing_and_raid_mentions_carry_how_they_came_out() {
    let mut saved=super::expedition::raided();
    {
        let ctx=context(&saved);
        assert!(ctx.mention(Ref::Expedition(ExpeditionId(0))).contains("class=\"chip outing\" data-ref=\"x0\" data-kind=\"expedition\" data-result=\"won\""));
        assert!(ctx.mention(Ref::Raid(RaidId(0))).contains("data-ref=\"r0\" data-kind=\"group\" data-result=\"won\""));
        let raid=sheet(&ctx,Ref::Raid(RaidId(0)));
        assert!(raid.contains("data-result=\"won\""),"the company's own sheet is ruled in the colour of the outcome: {raid}");
        assert!(raid.contains("<span class=\"tag good\">Boss fell</span>"));
        assert!(raid.contains("<span class=\"k\">Boss fell</span><span class=\"v end\">Victory</span>"),"{raid}");
    }
    // The same march, wiped out by a boss left standing.
    saved.world.bosses[0].fallen=None;saved.world.fights[0].result=FightResult::Defeated;
    saved.world.expeditions[0].ending=a2_sim::expedition::Ending::WipedOut;
    let ctx=context(&saved);
    assert!(ctx.mention(Ref::Expedition(ExpeditionId(0))).contains("data-result=\"defeated\""));
    assert!(ctx.mention(Ref::Raid(RaidId(0))).contains("data-result=\"defeated\""));
    let raid=sheet(&ctx,Ref::Raid(RaidId(0)));
    assert!(raid.contains("<span class=\"tag bad\">Boss stood</span>"),"{raid}");
    // Turned back is partial, and coming home with nothing to show settled nothing.
    for (ending,result) in [(a2_sim::expedition::Ending::Fled,"retreated"),(a2_sim::expedition::Ending::Home,"home")] {
        let mut saved=saved.clone();saved.world.expeditions[0].ending=ending;
        assert!(context(&saved).mention(Ref::Expedition(ExpeditionId(0))).contains(&format!("data-result=\"{result}\"")));
    }
}

/// Someone who moved out of a home and later moved back in has a stay that ended and one that
/// has not: the ended one is told with the return, so the row of those living there and the
/// list of stays that ended do not seem to disagree, and the list is of stays, not of people.
#[test]
fn a_household_tells_a_stay_that_ended_in_a_return_as_one() {
    let mut saved=fixture();
    let home=a2_base::ids::DwellingId(0);
    let (stays,returns)=(PlayerId(0),PlayerId(1));
    for (name,who,minute) in [("home-taken",stays,100),("household-formed",returns,200),("household-split",returns,1600),("household-formed",returns,3100)] {event(&mut saved,name,vec![who],minute);}
    saved.world.dwellings[home.index()].tenants=vec![stays,returns];
    recognise_again(&mut saved);
    let sheet=unlinked(&sheet(&context(&saved),Ref::Household(home)));
    let returner=a2_analysis::history::player_name(&saved.world,&saved.content,returns);
    // The list is of stays, and someone who came back is among the living too: they are in both, once each.
    let (living,ended)=(unlinked(super::section_of(&sheet,"living").unwrap()),unlinked(super::section_of(&sheet,"stays").unwrap()));
    assert_eq!((living.matches(returner).count(),ended.matches(returner).count()),(1,1),"{sheet}");
    assert!(ended.contains("days 0–1")||ended.contains("days 1–2")||ended.contains("days 0–2"),"{ended}");
}
