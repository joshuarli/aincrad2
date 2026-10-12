//! Time made visible: the world's timeline under the masthead and the lifeline on a sheet.
use super::*;
use a2_analysis::timeline::{self,RaidStep};
use a2_sim::state::Life;

/// The world's timeline in a story panel.
fn figure(story:&str)->&str {story.split("<figure id=\"").nth(1).expect("a timeline under the masthead").split("</figure>").next().unwrap()}
/// A lane of a timeline by its name: the figure under the name, and its drawing.
fn lane<'a>(timeline:&'a str,name:&str)->Option<(&'a str,&'a str)> {
    let rest=timeline.split(&format!("<span class=\"tl-name\">{name} <small>")).nth(1)?;
    let (figure,rest)=rest.split_once("</small>").unwrap();
    Some((figure,rest.split("</svg>").next().unwrap()))
}
/// The keys the marks of a drawing open.
fn marked(drawing:&str)->Vec<&str> {
    drawing.split("<a class=\"tl-mark\" data-ref=\"").skip(1).map(|rest|{
        let key=rest.split('"').next().unwrap();
        key
    }).collect()
}
/// A person's lifeline on their sheet.
fn lifeline(sheet:&str)->&str {super::section_of(sheet,"lifeline").expect("a sheet has a lifeline")}

#[test]
fn the_run_in_time_is_drawn_under_the_masthead_in_lanes_whose_figures_are_the_worlds() {
    let (saved,html)=climb();
    let (guide,story)=tab_panels(html,"floor-2");
    assert!(guide.contains("<li><a href=\"#floor-2/timeline\" data-chapter=\"floor-2/timeline\">Timeline</a></li>"));
    assert!(story.split("<main").next().unwrap().contains("<figure id=\"floor-2/timeline\" class=\"timeline\""),"the timeline is part of the masthead");
    let drawn=figure(story);let world=&saved.world;
    let told=timeline::world_timeline(world,&saved.content);
    let alive=world.players.iter().filter(|player|player.is_alive()).count();
    assert_eq!(lane(drawn,"Alive").unwrap().0,format!("{alive} of {}",world.players.len()));
    // Under the floors every lane is the stretch this tab tells: what has happened since the first floor fell.
    let since=saved.floors[0].time;
    let late:Vec<_>=told.deaths.iter().filter(|death|death.time>since).collect();
    let (count,deaths)=lane(drawn,"Deaths").unwrap();
    assert_eq!((count.parse::<usize>().unwrap(),deaths.matches("class=\"tl-death\"").count()),(late.len(),late.len()),"one square for each who died in the stretch");
    let mut fallen:Vec<String>=late.iter().map(|death|Ref::Death(death.player).key()).collect();fallen.sort();
    let mut squares:Vec<String>=marked(deaths).into_iter().map(str::to_owned).collect();squares.sort();
    assert_eq!(squares,fallen,"each square opens the death it is");
    let (kept,fights)=lane(drawn,"Kept fights").unwrap();
    let fought:Vec<_>=world.fights.iter().filter(|fight|fight.time>since).collect();
    // The tab gives sheets to the first few of its fights; each mark is one of the stretch's, in the order they were fought.
    let kept_keys:Vec<_>=fought.iter().map(|fight|Ref::Fight(fight.id).key()).collect();
    let marks=marked(fights);
    // Every attempt on a boss has a sheet; of the others, the first few.
    let sheets=fought.iter().filter(|fight|fight.boss.is_none()).count().min(crate::report::sheets::FIGHT_SHEETS)+fought.iter().filter(|fight|fight.boss.is_some()).count();
    assert_eq!(marks.len(),sheets,"a mark for each fight that has a sheet");
    assert_eq!(marks,kept_keys.iter().map(String::as_str).filter(|key|marks.contains(key)).collect::<Vec<_>>(),"each mark is a fight kept in the stretch, in the order they were fought");
    // A floor's tab draws its own floor alone, on the days it was told in.
    let floors=lane(drawn,"Floors").unwrap().1;
    let fell=saved.floors[0].time.day();
    assert!(floors.contains(&format!(">Floor 2 · opened day {fell} · standing</text>"))&&!floors.contains("Floor 1"),"{floors}");
    assert_eq!(floors.matches("class=\"tl-floor\"").count(),1,"a floor's tab draws no other floor");
    // The world draws every floor reached, on the days of the whole run.
    let whole=figure(tab_panels(html,"world").1);
    let all=lane(whole,"Floors").unwrap().1;
    assert!(all.contains(&format!(">Floor 1 · opened day 0 · fell day {fell}</text>"))&&all.contains(&format!(">Floor 2 · opened day {fell} · standing</text>")),"{all}");
    assert_eq!(all.matches("class=\"tl-floor\"").count(),2,"a floor nobody has opened is not drawn");
    // Whether a field boss falls within the run's days is the world's to decide, so the marks are read against the bosses that fell.
    let fallen_field:Vec<_>=saved.content.bosses.iter().filter(|boss|boss.field&&world.bosses[boss.id.index()].fallen.is_some()).map(|boss|Ref::Boss(boss.id).key()).collect();
    assert_eq!(marked(all),std::iter::once(Ref::Boss(BossId(0)).key()).chain(fallen_field).collect::<Vec<_>>(),"the fall opens the boss where no fight of it was kept, and a field boss that fell has a mark of its own");
    // A field boss that fell is drawn on its floor whatever the world's own course: the second floor's boss, made to fall on its last day.
    let mut felled=saved.clone();
    let field=saved.content.floors[1].locations.iter().find_map(|place|saved.content.bosses.iter().find(|boss|boss.field&&boss.location==*place)).expect("the second floor has a field boss").id;
    let by=world.bosses[0].fallen.expect("the first floor's boss fell").1;
    felled.world.bosses[field.index()].fallen=Some((world.time,by));
    let felled_html=render(&felled);
    let drawn_felled=lane(figure(tab_panels(&felled_html,"world").1),"Floors").unwrap().1;
    assert_eq!(marked(drawn_felled),vec![Ref::Boss(BossId(0)).key(),Ref::Boss(field).key()],"a field boss that fell has a mark of its own");
    assert!(drawn.contains(&format!("aria-label=\"Days {fell} to {}\"",world.time.day())),"the days under the lanes are the stretch's");
    // The raids lane counts the stretch's own musters and fights, and is there all the same when there are none.
    let in_stretch=|step:RaidStep|told.raids.iter().filter(|mark|mark.step==step&&mark.time>since).count();
    assert_eq!(lane(drawn,"Raids").unwrap().0,format!("{} mustered · {} fought",in_stretch(RaidStep::Mustered),in_stretch(RaidStep::Fought)));
    // The fights drawn (those with a sheet) are counted against the fights fought in it, not in the whole run.
    assert_eq!(kept,format!("{} of {}",sheets,grouped(u64::from(world.fight_count)-u64::from(saved.floors[0].world.fight_count))));
}

#[test]
fn a_raid_is_ticks_for_its_calls_a_ring_for_its_muster_and_a_mark_that_opens_the_fight() {
    let mut saved=fixture();
    for minute in [100,200,300] {event(&mut saved,"raid-announced",vec![PlayerId(0)],minute);}
    event(&mut saved,"raid-formed",vec![PlayerId(0),PlayerId(1)],340);
    saved.world.raids.push(a2_sim::state::Raid {id:a2_base::ids::RaidId(0),leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(1)],active:false,muster:None,loot_cursor:0,boss:BossId(0),prepared:Vec::new()});
    let attempt=event(&mut saved,"boss-attempt",vec![PlayerId(0),PlayerId(1)],350);
    let fight=boss_fight(&saved,vec![attempt]);saved.world.fights.push(fight);
    let told=timeline::world_timeline(&saved.world,&saved.content);
    assert_eq!(told.raids.iter().map(|mark|(mark.step,mark.company)).collect::<Vec<_>>(),vec![(RaidStep::Called,1),(RaidStep::Called,1),(RaidStep::Called,1),(RaidStep::Mustered,2),(RaidStep::Fought,2)]);
    let html=render(&saved);
    let (count,raids)=lane(figure(&html),"Raids").unwrap();
    assert_eq!(count,"1 mustered · 1 fought");
    assert!(html.contains("aria-label=\"3 called, 1 mustered, 1 fought\""));
    assert_eq!(raids.split("class=\"tl-call\" d=\"").nth(1).unwrap().split('"').next().unwrap().matches('M').count(),3,"a tick for each call");
    assert!(raids.contains("<title>Day 0 · a company of 2 mustered at "));
    assert_eq!(marked(raids),vec![Ref::Fight(FightId(0)).key()],"going through the door opens the fight");
    assert!(raids.contains("data-kind=\"battle\" data-result=\"defeated\"><path class=\"tl-fought\""));
}

#[test]
fn a_raid_that_went_in_on_an_outing_the_run_holds_is_a_mark_that_opens_the_outing() {
    let saved=super::expedition::raided();
    let drawn=context(&saved).timeline_figure("time");
    let (count,raids)=lane(&drawn,"Raids").unwrap();
    assert_eq!(count,"1 mustered · 1 fought");
    assert_eq!(marked(raids),vec![Ref::Expedition(a2_base::ids::ExpeditionId(0)).key()],"going through the door opens the raid told whole, which opens the fight");
    assert!(raids.contains("data-kind=\"expedition\" data-result=\"won\"><path class=\"tl-fought\""));
}

/// A day's mark is taken as the day begins, so what a person earns or spends and the level
/// they reach after the last morning are the figures the run ends on. The lifeline closes on
/// them, and agrees with the sheet's head.
#[test]
fn a_lifeline_ends_on_the_purse_and_level_the_run_ends_with_not_the_last_morning() {
    let mut saved=climb().0.clone();
    let id=Standings::new(&saved).order.iter().copied().find(|id|saved.world.players[id.index()].is_alive()&&!saved.world.players[id.index()].days.is_empty()).unwrap();
    let last=*saved.world.players[id.index()].days.last().unwrap();
    assert_eq!(last.day as u32,saved.world.time.day(),"the run ends on a day its last mark began");
    // After the last morning they spent some of their purse and rose a level.
    let player=&mut saved.world.players[id.index()];
    player.wallet=last.wallet/2;player.body.level=last.level+1;
    let (wallet,level)=(player.wallet,player.body.level);
    let ctx=context(&saved);
    let life=ctx.lifeline(id,&[]);
    let purse=format!("{} on day {}",grouped(u64::from(wallet)),saved.world.time.day());
    assert!(life.contains(&purse),"the purse line ends on the purse held at the end: {purse} in {life}");
    assert!(life.contains(&format!("{level} on day {}",saved.world.time.day())),"the level line ends on the level held at the end");
    let highlights=ctx.person_highlights(id);
    let figure=|name:&str|highlights.iter().find(|(label,_)|*label==name).unwrap().1.clone();
    assert!(figure("Purse").starts_with(&grouped(u64::from(wallet))),"the head's purse is the one the line ends on");
    assert!(figure("Level").ends_with(&format!("→ {level}")),"the head's level ends where the line does: {}",figure("Level"));
}

#[test]
fn a_tab_draws_time_up_to_its_own_moment_and_every_mark_opens_an_entry_of_that_tab() {
    let mut saved=climb().0.clone();
    // The later tab needs a death after the earlier one, independent of this seed's survival.
    // They are among the first in the standings, who alone have a lifeline to end.
    let gone=Standings::new(&saved).order.iter().copied().find(|id|saved.world.players[id.index()].is_alive()&&saved.floors[0].world.players[id.index()].is_alive()).unwrap();
    let minute=saved.world.time.0;
    let death=event(&mut saved,"death",vec![gone],minute);
    saved.world.players[gone.index()].life=Life::Dead {at:SimTime(minute),event:death};
    saved.world.players[gone.index()].body.hp=0;
    saved.world.players[gone.index()].activity=None;
    recognise_again(&mut saved);
    let html=render(&saved);let html=html.as_str();
    let entries=templates(html);
    for (tab,world,since) in [("floor-1",&saved.floors[0].world,None),("floor-2",&saved.world,Some(saved.floors[0].time))] {
        let within=|time:SimTime|since.is_none_or(|since|time>since);
        let (_,story)=tab_panels(html,tab);let drawn=figure(story);
        let serves=|key:&str|entries.iter().filter(|(known,tabs,_)|*known==key&&tabs.as_ref().is_none_or(|tabs|tabs.contains(&tab))).count();
        assert!(drawn.contains(&format!("aria-label=\"Days {} to {}\"",since.map_or(0,|since:SimTime|since.day()),world.time.day())),"{tab} runs from where its stretch began to its own day");
        let dead=world.players.iter().filter(|player|matches!(player.life,Life::Dead {at,..} if within(at))).count();
        assert_eq!(drawn.matches("class=\"tl-death\"").count(),dead,"{tab} counts the dead of its stretch");
        assert_eq!(drawn.matches("class=\"tl-fight\"").count(),world.fights.iter().filter(|fight|within(fight.time)&&fight.boss.is_none()).count().min(crate::report::sheets::FIGHT_SHEETS)+world.fights.iter().filter(|fight|within(fight.time)&&fight.boss.is_some()).count());
        let mut keys=marked(drawn);
        // A person's sheet is told once, as of the end of the run, so its lifeline is read in the tab that ends there.
        if tab!="floor-2" {
            for key in keys {assert!(opens_one_entry(serves(key),key),"{tab}: the mark for {key} opens one entry of this tab");}
            continue;
        }
        for player in &world.players {
            let sheet=entry_in(html,tab,&Ref::Player(player.id).key());
            // Only the first few places in the standings have the lifeline: the rest have the brief sheet.
            if sheet.contains("A brief sheet.") {continue;}
            let life=lifeline(sheet);
            keys.extend(marked(life));
            // The line of a life is its own days and no later ones: the level and purse it shows are that moment's.
            let last=player.days.last().unwrap();
            assert_eq!(lane(life,"Level").unwrap().0,"");
            assert_eq!(lane(life,"Purse").unwrap().0,format!("most {} col",grouped(u64::from(player.days.iter().map(|mark|mark.wallet).chain([player.wallet]).max().unwrap()))),"the purse the sheet heads with is today's, so the line says its highest");
            assert!(u32::from(last.day)<=world.time.day());
            match player.life {
                Life::Dead {at,..}=>assert!(life.contains(&format!("<title>Died day {}</title>",at.day()))),
                Life::Alive=>assert!(!life.contains("class=\"tl-died\""),"{tab}: someone alive at this moment has no end drawn"),
            }
        }
        assert!(!keys.is_empty());
        for key in keys {assert!(opens_one_entry(serves(key),key),"{tab}: the mark for {key} opens one entry of this tab");}
    }
    // Someone who died between the two moments ends in the later tab only.
    let later=&saved.world.players[gone.index()];assert!(matches!(later.life,Life::Dead {at,..} if at>saved.floors[0].time));
    let key=Ref::Player(later.id).key();
    assert!(lifeline(entry_in(html,"floor-2",&key)).contains("tl-died")&&entry_in(html,"floor-1",&key)==entry_in(html,"floor-2",&key),"one sheet serves both tabs, and it tells the death");
    // An entry that reads the same in several tabs is stored once and serves them. (Which fights have a sheet
    // is each tab's own choice, so no particular fight is bound to be shared.)
    // Equality includes the entry heading: an unchanged body can have a changed
    // guild tooltip or title. Only tab scope is excluded from a shared template.
    let shapes:Vec<_>=html.split("<template data-sheet=\"").skip(1).map(|rest| {
        let (head,body)=rest.split("</template>").next().unwrap().split_once('>').unwrap();
        let heading=match head.split_once(" data-floors=\"") {
            Some((before,scope))=>format!("{before}{}",scope.split_once('"').unwrap().1),
            None=>head.to_owned(),
        };
        (heading,body)
    }).collect();
    for (index,shape) in shapes.iter().enumerate() {
        assert!(!shapes[..index].contains(shape),"an identical heading and body are stored once");
    }
}

#[test]
fn a_lifeline_shows_what_a_life_held_and_the_courses_of_stress_karma_and_fame_with_a_dot_for_each_big_change() {
    let (saved,html)=climb();let world=&saved.world;
    let (mut held,mut dots)=(0,0);
    for player in &world.players {
        let sheet=entry_in(html,"floor-2",&Ref::Player(player.id).key());
        if sheet.contains("A brief sheet.") {continue;}
        let life=lifeline(sheet);
        // Neither where a life was spent nor a marker for each line of its story is drawn: the story is told beside it.
        assert!(lane(life,"Where").is_none()&&lane(life,"Story").is_none()&&!life.contains("tl-told"));
        // What they held: a row for each state some day of theirs carries, saying how many days.
        for (state,name) in [(a2_sim::state::DayMark::HOUSED,"Housed"),(a2_sim::state::DayMark::WOUNDED,"Wounded"),(a2_sim::state::DayMark::DRUNK,"Drunk")] {
            let days:u32=timeline::spells(&player.days,state).iter().map(|(from,to)|to-from+1).sum();
            assert_eq!(lane(life,name).map(|(figure,_)|figure.to_owned()),(days>0).then(||format!("{days} d")),"{name}");
            held+=days;
        }
        // Nerve broken is the last of the states, and the courses follow it in a fixed order.
        let order:Vec<_>=["Nerve broken","Stress","Karma","Fame"].into_iter().filter_map(|name|life.find(&format!("<span class=\"tl-name\">{name} <small>"))).collect();
        assert!(order.windows(2).all(|pair|pair[0]<pair[1]),"{order:?}");
        // A course has at most five dots, each saying what it was when pointed at.
        for name in ["Stress","Karma","Fame"] {
            if let Some((_,drawing))=lane(life,name) {
                let count=drawing.matches("class=\"tl-dot\"").count();
                assert!(count<=5,"{name}: {count}");dots+=count;
                // A dot opens the why of the event it marks where that has anything to say, and is a plain dot where it has not.
                if name!="Fame" {assert!(drawing.matches("<a class=\"tl-dot\" data-ref=\"y").count()<=count,"{name}: no dot opens more than its event");}
            }
        }
        // The life story is one chronology: no marker on the lifeline points at its lines.
        assert!(!sheet.contains("data-told"));
    }
    assert!(held>0,"some of two hundred people took a home, a wound or a drink in eight days");
    assert!(dots>0,"some of two hundred people were strained, judged or heard of in eight days");
    // The page's script says what a dot or a bar reveals, in the same tooltip a mention uses.
    let script=include_str!("../app.js");
    assert!(script.contains("const REVEAL = '[data-reveal]'")&&!script.contains("data-told"));
}

/// Fame goes on changing in other people's minds after a death, and karma goes on settling in the record, but a life
/// ends on the day it ended: its fame lane stops there and its sheet states the karma its chart ends on.
#[test]
fn a_dead_persons_fame_lane_and_karma_figure_are_those_of_the_day_they_died() {
    use a2_sim::state::FameDay;
    let series:Vec<FameDay>=(0..=90).map(|day|FameDay {day,fame:day*10}).collect();
    let until=super::super::renown::fame_until(&series,SimTime(71*1440+300));
    assert_eq!((until.first().map(|sample|sample.day),until.last().map(|sample|sample.day)),(Some(0),Some(71)),"the lane runs to the day of the death, not the end of the run");
    assert_eq!(super::super::renown::fame_until(&series,SimTime(90*1440)).len(),series.len(),"a life that has not ended runs to the present");

    let mut saved=fixture();
    saved.world.time=SimTime(40*1440);
    let id=PlayerId(0);
    let minute=10*1440;
    let death=event(&mut saved,"death",vec![id],minute);
    let player=&mut saved.world.players[id.index()];
    player.life=Life::Dead {at:SimTime(minute),event:death};
    // Settled on from the death to the end of the run, in the record, though the chart stops at the death.
    player.renown.karma=7;
    let ctx=context(&saved);
    let course=ctx.karma_course(id,SimTime(minute));
    let figure=ctx.karma_figure(id).expect("karma short of the limit has a figure");
    assert!(figure.contains(&format!("{:+}",course.last().unwrap().1)),"the figure is the karma at the death: {figure}");
    assert!(!figure.contains("+7"),"not the karma the record settled to afterwards: {figure}");
}

#[test]
fn a_month_in_one_town_and_a_level_that_stopped_are_said_in_figures() {
    let mut saved=fixture();
    saved.world.time=SimTime(40*1440);
    let player=&mut saved.world.players[0];
    player.body.level=3;
    player.days=(0..=40).map(|day|a2_sim::state::DayMark {day,level:if day<5 {1} else {3},held:0,wallet:100+u32::from(day)}).collect();
    let ctx=context(&saved);
    let sheet=sheet(&ctx,Ref::Player(PlayerId(0)));
    let life=lifeline(&sheet);
    let town=escape(&proper_name(&saved.content.locations[saved.content.population.start.index()].name));
    assert!(unlinked(life).contains(&format!("Longest in one place: 40 days in {town}, days 0–40. Level 3 since day 5: 35 days without another. Nothing is told of days 0–40: 40 days.")),"{}",unlinked(life));
    // The level is the head of the sheet's figures and is not said again beside its line.
    assert_eq!(lane(life,"Level").unwrap().0,"");
    // Days 0 to 40 span forty days, not forty-one, and the sheet's figures are one purse and one place among everyone, however many share a word.
    assert!(unlinked(&sheet).contains("Rose from level 1 to 3 over 40 days"),"{}",unlinked(life));
    assert!(sheet.contains("<span class=\"hl-label\">Purse</span> <b class=\"hl-value\">"),"a label and its figure are apart in the words of the page");
}

#[test]
fn the_one_snapshot_player_directory_shows_a_life_graph_for_each_person() {
    let mut saved=fixture();
    let died=event(&mut saved,"death",vec![PlayerId(1)],2*1440);
    saved.world.players[1].life=Life::Dead {at:SimTime(2*1440),event:died};
    let html=render(&saved);let world=&saved.world;let tab=tabs(&saved).last().unwrap().key.clone();
    let directory=entry_in(&html,&tab,"directory-floor");
    assert!(directory.contains("data-moments=")&&directory.contains("class=\"life-spark\""));
    assert_eq!(directory.matches("<svg class=\"life-spark\"").count(),world.players.len(),"one life graph for each person");
    assert!(!directory.contains("Level over days")&&!directory.contains("Rank progression")&&!directory.contains("class=\"rank-spark\""));
    let dead=world.players.iter().filter(|player|!player.is_alive()).count();
    assert!(dead>0);
    assert_eq!((directory.matches("class=\"tl-died\"").count(),directory.matches("class=\"life-now\"").count()),(dead,world.players.len()-dead));
    // The dead are marked as such wherever they are named.
    let key=Ref::Player(world.players[1].id).key();
    assert!(directory.contains(&format!("data-ref=\"{key}\" data-kind=\"player\""))&&directory.split(&format!("data-ref=\"{key}\"")).nth(1).unwrap().split('>').next().unwrap().contains("data-gone=\"true\""));
    assert_eq!(directory.matches("data-gone=\"true\"").count(),dead);
}

#[test]
fn a_later_tab_says_what_changed_since_the_floor_before_and_folds_what_an_earlier_tab_told() {
    let (_,html)=climb();
    let (_,story)=tab_panels(html,"floor-2");let (_,first)=tab_panels(html,"floor-1");
    assert!(!story.contains("class=\"since\"")&&!first.contains("class=\"tl-stretch\""),"no tab shows a since block, and the first tab has nothing before it");
    assert!(!story.contains("already cleared")&&!first.contains("already cleared"),"an earlier floor is not folded away: the floors are one line of the map each");
    assert_eq!(pager(html).into_iter().map(|(key,_,_,shown)|(key,shown)).collect::<Vec<_>>(),[("world".to_owned(),false),("floor-1".to_owned(),false),("floor-2".to_owned(),true)],"the world and then each floor are a pager whose page in view is the floor still being climbed");
    assert!(!html.contains("floor-tabs")&&!html.contains("floor-pick"));
}
