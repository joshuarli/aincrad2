//! An expedition as a sheet: what it came to at the head, then everything that happened
//! on it in order, each line dated and opening what it names. A raid's sheet tells the
//! whole of the raid: the call, who signed and who came, the plan and whether it held,
//! the march, the fights, who got what, and what came after.
use minijinja::context;
use super::assets::html;
use std::fmt::Write;
use a2_analysis::expeditions::{self,Line,Note};
use a2_analysis::scales;
use a2_base::SimTime;
use a2_base::ids::{EventId,ExpeditionId,LocationId,PatternId,PlayerId};
use a2_sim::bridge::FightResult;
use a2_sim::expedition::{Band,Ending,Expedition,Mark};
use a2_sim::state::{BreakReason,OStatus};
use super::codex::Term;
use super::sheets::{Ctx,Entry,Facts,Ref};
use super::works::{col,plural};
use super::{escape,grouped,proper_name};

/// How many outings the page lists under each heading but the raids', which are all listed.
const PER_NOTE:usize=5;
/// How long after an outing ends what happened to its people is still told as its aftermath.
const AFTERMATH_MINUTES:u32=1440;
pub(super) const TITLE:&str="Notable expeditions";

fn clock(time:SimTime)->String {format!("Day {} · {:02}:{:02}",time.day(),time.minute_of_day()/60,time.minute_of_day()%60)}

impl<'a> Ctx<'a> {
    pub(super) fn expedition(&self,id:ExpeditionId)->&'a Expedition {self.saved.world.expedition(id).expect("a mentioned expedition is one the run holds")}
    /// The colour a chip or a badge of it takes: a boss brought down as a win, nobody back
    /// as a defeat, driven off or turned back as a retreat, and no colour for coming home.
    pub(super) fn expedition_result(&self,id:ExpeditionId)->&'static str {
        let expedition=self.expedition(id);
        if expedition.open() {return "out";}
        match expedition.ending {Ending::BossFell(_)=>"won",Ending::WipedOut=>"defeated",Ending::Fled|Ending::TurnedBack(_)=>"retreated",Ending::Home=>"home"}
    }
    /// What it set out as, in plain words: "Raid on Illfang the Kobold Lord", "Klein's party of 3", "Kirito alone".
    fn expedition_band(&self,expedition:&Expedition)->String {
        let leader=a2_analysis::history::player_name(&self.saved.world,&self.saved.content,expedition.leader);
        match expedition.company {
            Band::Raid {boss,..}=>format!("Raid on {}",proper_name(&self.saved.content.bosses[boss.index()].name)),
            Band::Party(_)=>format!("{leader}'s party of {}",expedition.members.len()),
            Band::Alone=>format!("{leader} alone"),
        }
    }
    pub(super) fn expedition_label(&self,id:ExpeditionId)->String {
        let expedition=self.expedition(id);
        let ended=match self.expedition_result(id) {"won"=>"boss fell","defeated"=>"none came back","retreated"=>if expedition.ending==Ending::Fled {"driven off"} else {"turned back"},"out"=>"still out",_=>"came home"};
        format!("{} · {ended}",self.expedition_band(expedition))
    }
    /// Chips for the expeditions behind some evidence that are worth opening from a line of
    /// prose: the ones whose logs were kept, and every raid.
    pub(super) fn expedition_chips(&self,evidence:&[EventId])->String {
        let world=&self.saved.world;
        let mut shown=Vec::new();
        for event in evidence {
            let Some(id)=world.chronicle.get(event.index()).and_then(|event|event.expedition) else {continue;};
            let Some(expedition)=world.expedition(id) else {continue;};
            if (expedition.detail.is_some()&&!expedition.open()||expedition.raid().is_some())&&!shown.contains(&id) {shown.push(id);}
        }
        if shown.is_empty() {return String::new();}
        format!("<span class=\"fights\">{}</span>",shown.into_iter().map(|id|self.mention(Ref::Expedition(id))).collect::<String>())
    }
    /// Chips for the told expeditions someone went on, in order.
    pub(super) fn expeditions_of(&self,player:PlayerId)->String {
        let theirs:Vec<String>=self.saved.world.expeditions.iter().filter(|expedition|expedition.members.contains(&player)&&(expedition.detail.is_some()&&!expedition.open()||expedition.raid().is_some())).map(|expedition|self.mention(Ref::Expedition(expedition.id))).collect();
        if theirs.is_empty() {String::new()} else {format!("<span class=\"fights\">{}</span>",theirs.concat())}
    }
    /// A place, with how far down the labyrinth it is when it is in one.
    fn place_with_depth(&self,expedition:&Expedition)->String {
        let place=self.mention(Ref::Location(expedition.deepest));
        if expedition.depth==0 {place} else {format!("{place}, level {} of the labyrinth",expedition.depth)}
    }
    /// One outing in a sentence, for the page's list.
    fn expedition_line(&self,expedition:&Expedition)->String {
        let content=&self.saved.content;
        let who=match expedition.company {
            Band::Raid {boss,..}=>format!("{} led {} against {}",self.mention(Ref::Player(expedition.leader)),plural(i64::try_from(expedition.members.len()).expect("a raid fits"),"person","people"),self.mention(Ref::Boss(boss))),
            Band::Party(_)=>format!("{} led a party of {}",self.mention(Ref::Player(expedition.leader)),expedition.members.len()),
            Band::Alone=>format!("{} went alone",self.mention(Ref::Player(expedition.leader))),
        };
        let fights=expedition.tally.fights();
        format!("{who} from {} as far as {}, fought {}, and {}.",self.mention(Ref::Location(expedition.origin)),self.place_with_depth(expedition),plural(i64::from(fights),"fight","fights"),expeditions::ending_words(content,expedition).1)
    }

    /// What the outing came to, at the head of its sheet.
    fn expedition_summary(&self,expedition:&Expedition,lines:&[Line<'_>])->String {
        let content=&self.saved.content;let tally=&expedition.tally;
        let (key,ended)=expeditions::ending_words(content,expedition);
        let until=expedition.ended.unwrap_or(self.saved.world.time);
        let mut out=String::from("<section class=\"tally\" data-expedition-summary>");
        write!(out,"<p class=\"lede\"><span class=\"badge\" data-result=\"{}\" data-ending=\"{key}\">{}</span>{} set out from {} and {}, having got as far as {}.</p>",
            self.expedition_result(expedition.id),escape(&proper_name(key)),escape(&self.expedition_band(expedition)),self.mention(Ref::Location(expedition.origin)),escape(&ended),self.place_with_depth(expedition)).expect("string write");
        let back=expedition.returned().count();
        let mut facts=Facts::default()
            .add("Set out",clock(expedition.started))
            .add(if expedition.open() {"Out so far"} else {"Out for"},scales::duration(until.0-expedition.started.0))
            .add("Led by",self.mention(Ref::Player(expedition.leader)))
            .add("Went",plural(i64::try_from(expedition.members.len()).expect("members fit"),"person","people"))
            .add("Came back",if expedition.open() {"still out".to_owned()} else {format!("{back} of {}",expedition.members.len())})
            .add("Lost",if expedition.lost.is_empty() {"nobody".to_owned()} else {self.people(&expedition.lost)});
        // A raid's company has a sheet of its own: who was at the muster, the calls before it and who walked away.
        if let Band::Raid {raid,boss}=expedition.company {facts=facts.add("Against",self.mention(Ref::Boss(boss))).add("Company",self.mention(Ref::Raid(raid)));}
        out.push_str(&facts.html(self.assets,"totals"));
        // Fights by outcome, as the tally has them; the log's own count is the same unless it ran out of room.
        let outcomes=[(tally.won,"won"),(tally.fled,"run from"),(tally.lost,"lost"),(tally.stalled,"unresolved")];
        let fought=outcomes.iter().filter(|(count,_)|*count>0).map(|(count,word)|format!("{count} {word}")).collect::<Vec<_>>().join(" · ");
        let fights=if tally.fights()==0 {"none".to_owned()} else {format!("<span data-fights=\"{} {} {} {}\">{fought}</span>{}",tally.won,tally.fled,tally.lost,tally.stalled,if tally.kept>0 {format!(" <span class=\"meta\">({} kept)</span>",tally.kept)} else {String::new()})};
        let heads=u32::try_from(expedition.members.len()).expect("members fit").max(1);
        let mut found=Vec::new();
        for (count,one,many) in [(tally.chests,"chest opened","chests opened"),(tally.finds,"hidden thing found","hidden things found"),(tally.sprung,"trap sprung","traps sprung"),(tally.spotted,"trap spotted","traps spotted"),(tally.disarmed,"trap disarmed","traps disarmed"),(tally.chance,"chance meeting","chance meetings"),(tally.reached,"place first stood in","places first stood in"),(tally.left,"thing left behind","things left behind")] {
            if count>0 {found.push(plural(i64::from(count),one,many));}
        }
        let figures=Facts::default().add("Fights",fights)
            .add("Cost",format!("{} HP{}{}",grouped(u64::from(tally.harm)),if tally.remedies>0 {format!(" · {}",plural(i64::from(tally.remedies),"remedy","remedies"))} else {String::new()},if tally.wounds>0 {format!(" · {}",plural(i64::from(tally.wounds),"lasting wound","lasting wounds"))} else {String::new()}))
            .add("Takings",format!("{} XP · {} <span class=\"meta\">({} XP and {} a head)</span>",grouped(u64::from(tally.xp)),col(i64::from(tally.col)),grouped(u64::from(tally.xp/heads)),col(i64::from(tally.col/heads))))
            .add("Found",if found.is_empty() {"nothing of note".to_owned()} else {found.join(" · ")});
        out.push_str(&figures.html(self.assets,"wide"));
        let logged=expeditions::fights_by_outcome(lines);
        let unlogged=expedition.detail.as_ref().map_or(0,|detail|detail.unlogged);
        if expedition.detail.is_none() {
            out.push_str("<p class=\"note\">This outing's log was not kept: its fights are counted above, and what follows is what the chronicle holds of it.</p>");
        } else if unlogged>0||logged!=[u32::from(tally.won),u32::from(tally.fled),u32::from(tally.lost),u32::from(tally.stalled)] {
            write!(out,"<p class=\"note\">The log ran out of room: {} more happened than it has lines for.</p>",plural(i64::from(unlogged),"thing","things")).expect("string write");
        }
        out.push_str("</section>");out
    }

    /// The raid around a march: the call, who signed and who came, the plan and whether it held.
    fn raid_part(&self,expedition:&Expedition)->String {
        let Some((raid,boss))=expedition.raid() else {return String::new();};
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        let story=expeditions::raid_story(world,content,raid);
        let mut out=String::from("<h3>The call</h3>");
        match (story.announced,story.call) {
            (Some(announced),Some(call))=>{
                let window=&world.standing.commitments[call.index()].window;
                write!(out,"<p>{} sounded the call against {} at {} on day {}, to gather on day {} at {:02}:{:02}.</p>",self.mention(Ref::Player(world.standing.commitments[call.index()].created_by)),self.mention(Ref::Boss(boss)),self.mention(Ref::Location(announced.location)),announced.time.day(),window.start.day(),window.start.minute_of_day()/60,window.start.minute_of_day()%60).expect("string write");
            },
            _=>out.push_str("<p class=\"empty\">The chronicle does not hold the call this raid gathered from.</p>"),
        }
        if !story.signed.is_empty() {
            out.push_str("<ul class=\"gearlist\" data-signed>");
            for (who,status) in &story.signed {
                let kept=match status {OStatus::Met=>"came",OStatus::Broken(BreakReason::NoShow)=>"did not come",OStatus::Broken(_)=>"broke the promise",OStatus::Withdrawn=>"withdrew beforehand",OStatus::Void=>"released",OStatus::Pending=>"still promised"};
                write!(out,"<li><span>{}</span><span class=\"slot\">{kept}</span></li>",self.mention(Ref::Player(*who))).expect("string write");
            }
            out.push_str("</ul>");
        }
        if let Some(mustered)=story.mustered {
            write!(out,"<p>It mustered on day {} at {} with {}: {}.</p>",mustered.time.day(),self.mention(Ref::Location(mustered.location)),plural(i64::try_from(story.came.len()).expect("a raid fits"),"person","people"),self.people(&story.came)).expect("string write");
        }
        for left in &story.left {write!(out,"<p>{}</p>",self.told_event(left)).expect("string write");}
        out.push_str("<h3>The plan</h3>");
        if story.plan.is_empty() {
            out.push_str("<p class=\"empty\">It went with no word of what the boss does.</p>");
        } else {
            out.push_str("<ol class=\"phases\" data-plan>");
            for (phase,believed,confidence,truth) in &story.plan {
                let pattern=|id:i32|u16::try_from(id).ok().filter(|id|usize::from(*id)<content.patterns.len()).map_or_else(||"something nobody could name".to_owned(),|id|self.mention(Term::Pattern(PatternId(id))));
                let held=match truth {
                    Some(truth) if i32::from(truth.0)==*believed=>"<span class=\"state\" data-state=\"alive\">right</span>".to_owned(),
                    Some(truth)=>format!("<span class=\"state\" data-state=\"dead\">wrong</span> it was {}",pattern(i32::from(truth.0))),
                    None=>"a phase the boss does not have".to_owned(),
                };
                write!(out,"<li>Phase {phase}: expected {}, {} sure. {held}</li>",pattern(*believed),scales::percent(i64::from(*confidence))).expect("string write");
            }
            out.push_str("</ol>");
        }
        if story.marches.len()>1 {
            let others:Vec<String>=story.marches.iter().filter(|id|**id!=expedition.id).map(|id|self.mention(Ref::Expedition(*id))).collect();
            write!(out,"<p>It set out {} times; the others: <span class=\"fights\">{}</span></p>",story.marches.len(),others.concat()).expect("string write");
        }
        out
    }

    /// The outing as the ground it crossed: a stop for each place it came to in the order it
    /// was walked, set at the depth of the place, with what happened there strung after it.
    fn expedition_route(&self,expedition:&Expedition,lines:&[Line<'_>])->String {
        use a2_content::LocationKind as Kind;
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        // How far apart the levels sit, where the first stop stands, and the room a stop and a mark take.
        const BAND:i64=34;const TOP:i64=22;const LEFT:i64=132;const STOP:i64=24;const BEAD:i64=11;const NARROW:i64=640;
        struct Stop {place:LocationId,time:SimTime,marks:Vec<(&'static str,Option<String>,&'static str,&'static str,String)>}
        let mut stops=vec![Stop {place:expedition.origin,time:expedition.started,marks:Vec::new()}];
        // A thing is told at the place it happened: where the log has no arrival for that place, it is a stop all the same.
        let at=|stops:&mut Vec<Stop>,place:LocationId,time:SimTime|if stops.last().is_none_or(|stop|stop.place!=place) {stops.push(Stop {place,time,marks:Vec::new()});};
        for line in lines {
            match *line {
                Line::Fight {time,fight,place,monster,count,boss,result,harm,..}=>{
                    at(&mut stops,place,time);
                    let met=match boss {Some(boss)=>self.label(Ref::Boss(boss)),None=>format!("{} ×{count}",self.label(Ref::Monster(monster)))};
                    let how=match result {FightResult::Won=>"won",FightResult::Fled=>"ran",FightResult::Defeated=>"lost",FightResult::Stalemate=>"broke off with nothing settled"};
                    let kept=world.fights.binary_search_by_key(&fight,|kept|kept.id).is_ok();
                    stops.last_mut().expect("a stop was made").marks.push(("fight",kept.then(||self.key(Ref::Fight(fight))),"battle",super::fight::result_name(result).1,format!("{}: met {met} and {how}, {} HP lost",clock(time),grouped(u64::from(harm)))));
                },
                Line::Event {time,mark:Mark::Came|Mark::Reached,event}=>at(&mut stops,event.location,time),
                Line::Event {time,mark,event}=>{
                    at(&mut stops,event.location,time);
                    let (shape,key,kind)=match mark {
                        Mark::Chest|Mark::ChestEmpty|Mark::Found|Mark::RoomFound|Mark::Loot|Mark::Foraged|Mark::Floor=>("find",None,""),
                        Mark::TrapSprung=>("trap",None,""),
                        Mark::TrapSpotted|Mark::TrapDisarmed=>("trap-safe",None,""),
                        Mark::Death=>("death",event.actors.first().map(|dead|self.key(Ref::Death(*dead))),"death"),
                        Mark::BossFell=>("boss",None,""),
                        _=>("note",None,""),
                    };
                    stops.last_mut().expect("a stop was made").marks.push((shape,key,kind,"",format!("{}: {}",clock(time),a2_analysis::history::sentence(world,event,&[]))));
                },
            }
        }
        if stops.len()<2&&stops[0].marks.is_empty() {return String::new();}
        // Safe ground, then the field, then each level of the labyrinth: only the levels it stood on are drawn.
        let depth=|place:LocationId|match content.locations[place.index()].kind {Kind::Town|Kind::Village=>0,Kind::Field=>1,Kind::Labyrinth|Kind::Boss=>1+i64::from(world.depth_of(place))};
        let mut depths:Vec<i64>=stops.iter().map(|stop|depth(stop.place)).collect();depths.sort_unstable();depths.dedup();
        let y=|place:LocationId|TOP+BAND*i64::try_from(depths.binary_search(&depth(place)).expect("a stop's level is drawn")).expect("levels fit");
        let levels:Vec<_>=depths.iter().enumerate().map(|(row,level)| {
            let boss=stops.iter().any(|stop|depth(stop.place)==*level&&content.locations[stop.place.index()].kind==Kind::Boss);
            context! {
                y=>TOP+BAND*i64::try_from(row).expect("levels fit"),
                ground=>match level {0=>"haven",1=>"field",_ if boss=>"boss",_=>"labyrinth"},
                name=>match level {0=>"Safe ground".to_owned(),1=>"Field".to_owned(),_ if boss=>"Boss room".to_owned(),level=>format!("Labyrinth, level {}",level-1)},
            }
        }).collect();
        // A place is named under its first stop, which is given the room its name takes.
        let mut named:Vec<LocationId>=Vec::new();
        let mut x=LEFT;let mut path=String::new();
        let drawn:Vec<_>=stops.iter().map(|stop| {
            let name=(!named.contains(&stop.place)).then(||{named.push(stop.place);self.label(Ref::Location(stop.place))});
            let (here,height)=(x,y(stop.place));
            if path.is_empty() {write!(path,"M{here} {height}").expect("string write");} else {write!(path,"H{here}V{height}").expect("string write");}
            let marks:Vec<_>=stop.marks.iter().enumerate().map(|(index,(shape,key,kind,result,said))|context! {shape,key,kind,result,said,x=>here+STOP/2+4+BEAD*i64::try_from(index).expect("marks fit")}).collect();
            let wide=STOP+BEAD*i64::try_from(stop.marks.len()).expect("marks fit");
            x+=wide.max(name.as_ref().map_or(0,|name|i64::try_from(name.chars().count()).expect("a name fits")*6+12));
            context! {x=>here,y=>height,key=>self.key(Ref::Location(stop.place)),ground=>super::timeline::ground(content.locations[stop.place.index()].kind),note=>format!("Came here {}",clock(stop.time)),name,marks}
        }).collect();
        let width=(x+8).max(NARROW);
        self.assets.render("route.html",context! {
            width,height=>TOP+BAND*i64::try_from(depths.len()).expect("levels fit")+6,band=>BAND,levels,path,stops=>drawn,
            // A long outing keeps its scale and scrolls; a short one fills the width it is given.
            scroll=>if width>NARROW {width} else {0},
            said=>format!("The route of {}: {} from {}",self.expedition_band(expedition),plural(i64::try_from(stops.len()).expect("stops fit"),"stop","stops"),self.label(Ref::Location(expedition.origin))),
        })
    }

    /// The outing's log: every line dated, in order.
    fn expedition_log(&self,expedition:&Expedition,lines:&[Line<'_>])->String {
        let saved=self.saved;let content=&saved.content;
        let mut out=String::from("<ol class=\"story\" data-expedition-log>");
        for line in lines {
            let (told,chip)=match *line {
                Line::Fight {fight,place,monster,count,boss,result,harm,remedies,xp,col:won,..}=>{
                    let met=match boss {Some(boss)=>self.mention(Ref::Boss(boss)),None=>format!("{} ×{count}",self.mention(Ref::Monster(monster)))};
                    let how=match result {FightResult::Won=>"won",FightResult::Fled=>"ran",FightResult::Defeated=>"lost",FightResult::Stalemate=>"broke off with nothing settled"};
                    let mut came=vec![format!("{} HP lost",grouped(u64::from(harm)))];
                    if remedies>0 {came.push(plural(i64::from(remedies),"remedy used","remedies used"));}
                    if xp>0 {came.push(format!("{} XP",grouped(u64::from(xp))));}
                    if won>0 {came.push(col(i64::from(won)));}
                    let kept=saved.world.fights.binary_search_by_key(&fight,|kept|kept.id).is_ok();
                    (format!("Met {met} at {} and {how}: {}.",self.mention(Ref::Location(place)),came.join(", ")),if kept {format!("<span class=\"fights\">{}</span>",self.mention(Ref::Fight(fight)))} else {String::new()})
                },
                // An arrival is told of whoever arrived: all of them, unless the group had parted.
                Line::Event {mark:mark @ (Mark::Came|Mark::Reached),event,..}=>{
                    let who=if event.actors.len()+expedition.lost.len()>=expedition.members.len() {String::new()} else {format!("{} ",self.people(&event.actors))};
                    let came=match (content.locations[event.location.index()].safe,who.is_empty()) {(true,true)=>"Came in to",(true,false)=>"came in to",(false,true)=>"Reached",(false,false)=>"reached"};
                    (format!("{who}{came} {}{}.",self.mention(Ref::Location(event.location)),if mark==Mark::Reached {", where one of them had never stood"} else {""}),String::new())
                },
                Line::Event {event,..}=>(self.told_event(event),String::new()),
            };
            write!(out,"<li data-line=\"{}\"><span class=\"day\">{}</span>{told}{chip}</li>",match line {Line::Fight {..}=>"fight",Line::Event {mark:Mark::Came|Mark::Reached,..}=>"came",Line::Event {..}=>"event"},clock(line.time())).expect("string write");
        }
        out.push_str("</ol>");out
    }

    pub(super) fn expedition_sheet(&self,id:ExpeditionId)->Entry {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        let expedition=self.expedition(id);
        let lines=expeditions::lines(world,content,expedition);
        let mut body=self.expedition_summary(expedition,&lines);
        // Where it went comes before who and what: the route is the outing at a glance.
        let route=self.expedition_route(expedition,&lines);
        if !route.is_empty() {write!(body,"<h3>The route</h3>{route}").expect("string write");}
        body.push_str(&self.raid_part(expedition));
        body.push_str("<h3>Who went</h3><ul class=\"gearlist\" data-members>");
        for member in &expedition.members {
            let fate=if expedition.lost.contains(member) {"died"} else if expedition.open() {if world.players[member.index()].expedition==Some(id) {"still out"} else {"home"}} else {"came back"};
            write!(body,"<li><span>{}</span><span class=\"slot\">{fate}</span></li>",self.mention(Ref::Player(*member))).expect("string write");
        }
        body.push_str("</ul>");
        // What a boss's fall paid, where its fight was kept: who got what.
        for line in &lines {
            if let Line::Fight {fight,boss:Some(_),..}=line && let Ok(at)=world.fights.binary_search_by_key(fight,|kept|kept.id) {body.push_str(&self.fight_rewards(&world.fights[at]));}
        }
        // What the outing did to each member's nerve: how they went in, how it ran where the
        // outing kept its stages, how they came out, and what it put on and took off between.
        if !expedition.nerve.is_empty() {
            let stages=expedition.detail.as_ref().map_or(&[][..],|detail|&detail.nerve[..]);
            let course=|player:PlayerId|{
                let read:Vec<u16>=stages.iter().filter(|stage|stage.player==player).map(|stage|stage.stress.min(100)).collect();
                if read.len()<2 {return String::new();}
                let last=i64::try_from(read.len()-1).expect("stages fit");
                let points=read.iter().enumerate().map(|(index,stress)|format!("{},{}",2+a2_base::fixed::mul_div(i64::try_from(index).expect("stages fit"),116,last),22-i64::from(*stress)/5)).collect::<Vec<_>>().join(" ");
                format!("<svg class=\"nerve-spark\" viewBox=\"0 0 120 24\" role=\"img\" aria-label=\"Stress at {} stages of the outing, from {} to {}, highest {}\"><path class=\"nerve-grid\" d=\"M2 22.5H118\"/><polyline class=\"nerve-line\" points=\"{points}\"/></svg>",read.len(),read[0],read[read.len()-1],read.iter().max().expect("stages were read"))
            };
            body.push_str("<h3>Nerve</h3><div class=\"tally-scroll\"><table class=\"tally-table\"><thead><tr><th>Member</th><th>Entering</th><th>On the way</th><th>After</th><th class=\"num\">Strain</th><th class=\"num\">Relief</th></tr></thead><tbody>");
            for member in &expedition.nerve {write!(body,"<tr><th>{}</th><td>{}</td><td>{}</td><td>{}</td><td class=\"num\"><span data-valence=\"bad\">+{}</span></td><td class=\"num\"><span data-valence=\"good\">−{}</span></td></tr>",self.mention(Ref::Player(member.player)),super::nerve::bar(member.entered,"Entering"),course(member.player),super::nerve::bar(member.after,"After"),member.strain,member.eased).expect("string write");}
            body.push_str("</tbody></table></div>");
        }
        // The route shows where everything happened; the log says each thing in words, for whoever wants them.
        if lines.is_empty() {body.push_str("<h3>The log</h3><p class=\"empty\">Nothing the chronicle tells happened on it.</p>");} else {write!(body,"<details class=\"more\"><summary>The log, line by line ({})</summary>{}</details>",lines.len(),self.expedition_log(expedition,&lines)).expect("string write");}
        let after=expeditions::aftermath(world,content,expedition,AFTERMATH_MINUTES);
        if !after.is_empty() {
            body.push_str("<h3>Afterwards</h3><ol class=\"story\" data-aftermath>");
            for event in after {write!(body,"<li><span class=\"day\">{}</span>{}</li>",clock(event.time),self.told_event(event)).expect("string write");}
            body.push_str("</ol>");
        }
        let eyebrow=format!("{} · day {}",match expedition.company {Band::Raid {..}=>"Raid",Band::Party(_)=>"Party expedition",Band::Alone=>"Solo expedition"},expedition.started.day());
        let title=match expedition.company {
            Band::Raid {..}=>self.expedition_band(expedition),
            _=>format!("{} to {}",self.expedition_band(expedition),proper_name(&content.locations[expedition.deepest.index()].name)),
        };
        let tip=format!("{} · {} · {}",plural(i64::try_from(expedition.members.len()).expect("members fit"),"person","people"),plural(i64::from(expedition.tally.fights()),"fight","fights"),expeditions::ending_words(content,expedition).1);
        Entry {kind:"expedition",eyebrow,title,tip,body,attrs:format!(" data-size=\"wide\" data-result=\"{}\"",self.expedition_result(id))}
    }
}

pub(super) fn any(ctx:&Ctx,tells:impl Fn(SimTime)->bool)->bool {!expeditions::notable(&ctx.saved.world,&ctx.saved.content,tells,PER_NOTE).is_empty()}

/// The page's list of them, beside the notable works: every raid, then the few that went
/// deepest, cost most, paid most and found most, each opening its sheet.
pub(super) fn section(ctx:&Ctx,tells:impl Fn(SimTime)->bool,anchor:&str)->String {
    let world=&ctx.saved.world;
    let listed=expeditions::notable(world,&ctx.saved.content,&tells,PER_NOTE);
    if listed.is_empty() {return String::new();}
    let told=world.expeditions.iter().filter(|expedition|tells(expedition.started)).count();
    // A heading for each note, in the order the notes come.
    let mut lists:Vec<(Note,Vec<minijinja::Value>)>=Vec::new();
    for (note,id) in listed {
        if lists.last().is_none_or(|(last,_)|*last!=note) {lists.push((note,Vec::new()));}
        let expedition=ctx.expedition(id);
        lists.last_mut().expect("a list was begun").1.push(minijinja::context! {kind=>note.name(),when=>format!("Day {}",expedition.started.day()),told=>html(ctx.expedition_line(expedition)),lean=>"",opens=>html(ctx.mention(Ref::Expedition(id)))});
    }
    ctx.assets.render("records.html",minijinja::context! {
        anchor,class=>"works expeditions",title=>TITLE,key=>"note",
        note=>html(format!("Every time a person or a group left a safe place is one expedition, from the gate until the last of them was home or dead. The history keeps {} of them in this stretch. Listed here are the raids, and the few that went deepest, cost most, paid most and found most. Each opens what it came to and its log, where every fight the run kept opens that fight.",grouped(u64::try_from(told).expect("a count fits")))),
        lists=>lists.into_iter().map(|(note,rows)|minijinja::context! {title=>note.title(),rows}).collect::<Vec<_>>(),
    })
}
