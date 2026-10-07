//! An expedition as a sheet: what it came to at the head, then everything that happened
//! on it in order, each line dated and opening what it names. A raid's sheet tells the
//! whole of the raid: the call, who signed and who came, the plan and whether it held,
//! the march, the fights, who got what, and what came after.
use minijinja::{context,Value};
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
use super::{grouped,proper_name};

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
    /// The told expeditions someone went on, in the order they set out: the ones whose logs
    /// were kept, and every raid, for a life story to tell among its other lines.
    pub(super) fn expeditions_of(&self,player:PlayerId)->Vec<&Expedition> {
        self.saved.world.expeditions.iter().filter(|expedition|expedition.members.contains(&player)&&(expedition.detail.is_some()&&!expedition.open()||expedition.raid().is_some())).collect()
    }
    /// One outing as a line of a life story: the days it lasted, what opens it, and how far it got and what it fought.
    pub(super) fn expedition_told(&self,expedition:&Expedition)->(String,String) {
        let (from,to)=(expedition.started.day(),expedition.ended.map_or(expedition.started.day(),|at|at.day()));
        (if from==to {format!("Day {from}")} else {format!("Days {from}–{to}")},
            format!("{} as far as {}, {}.",self.mention(Ref::Expedition(expedition.id)),self.place_with_depth(expedition),plural(i64::from(expedition.tally.fights()),"fight","fights")))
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

    /// The raid around a march: the call, who signed and who came, the plan and whether it held.
    fn raid_part(&self,expedition:&Expedition)->Option<Value> {
        let (raid,boss)=expedition.raid()?;
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        let story=expeditions::raid_story(world,content,raid);
        let who=|id:PlayerId|html(self.mention(Ref::Player(id)));
        let call=story.announced.zip(story.call).map(|(announced,call)| {
            let window=&world.standing.commitments[call.index()].window;
            context! {who=>who(world.standing.commitments[call.index()].created_by),boss=>html(self.mention(Ref::Boss(boss))),place=>html(self.mention(Ref::Location(announced.location))),day=>announced.time.day(),
                gather_day=>window.start.day(),gather_clock=>format!("{:02}:{:02}",window.start.minute_of_day()/60,window.start.minute_of_day()%60)}
        });
        let pattern=|id:i32|u16::try_from(id).ok().filter(|id|usize::from(*id)<content.patterns.len()).map_or_else(||"something nobody could name".to_owned(),|id|self.mention(Term::Pattern(PatternId(id))));
        Some(context! {
            call,
            signed=>story.signed.iter().map(|(signer,status)|context! {who=>who(*signer),kept=>match status {OStatus::Met=>"came",OStatus::Broken(BreakReason::NoShow)=>"did not come",OStatus::Broken(_)=>"broke the promise",OStatus::Withdrawn=>"withdrew beforehand",OStatus::Void=>"released",OStatus::Pending=>"still promised"}}).collect::<Vec<_>>(),
            muster=>story.mustered.map(|mustered|context! {day=>mustered.time.day(),place=>html(self.mention(Ref::Location(mustered.location))),count=>plural(i64::try_from(story.came.len()).expect("a raid fits"),"person","people"),people=>html(self.people(&story.came))}),
            left=>story.left.iter().map(|left|html(self.told_event(left))).collect::<Vec<_>>(),
            plan=>story.plan.iter().map(|(phase,believed,confidence,truth)|context! {
                number=>phase,expected=>html(pattern(*believed)),sure=>scales::percent(i64::from(*confidence)),
                held=>match truth {Some(truth) if i32::from(truth.0)==*believed=>"right",Some(_)=>"wrong",None=>"none"},
                truth=>html(truth.map_or(String::new(),|truth|pattern(i32::from(truth.0)))),
            }).collect::<Vec<_>>(),
            marches=>story.marches.len(),
            others=>html(if story.marches.len()>1 {story.marches.iter().filter(|id|**id!=expedition.id).map(|id|self.mention(Ref::Expedition(*id))).collect::<String>()} else {String::new()}),
        })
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
    fn expedition_log(&self,expedition:&Expedition,lines:&[Line<'_>])->Vec<Value> {
        let saved=self.saved;let content=&saved.content;
        lines.iter().map(|line| {
            let (kind,told,fight)=match *line {
                Line::Fight {fight,place,monster,count,boss,result,harm,remedies,xp,col:won,..}=>{
                    let met=match boss {Some(boss)=>self.mention(Ref::Boss(boss)),None=>format!("{} ×{count}",self.mention(Ref::Monster(monster)))};
                    let how=match result {FightResult::Won=>"won",FightResult::Fled=>"ran",FightResult::Defeated=>"lost",FightResult::Stalemate=>"broke off with nothing settled"};
                    let mut came=vec![format!("{} HP lost",grouped(u64::from(harm)))];
                    if remedies>0 {came.push(plural(i64::from(remedies),"remedy used","remedies used"));}
                    if xp>0 {came.push(format!("{} XP",grouped(u64::from(xp))));}
                    if won>0 {came.push(col(i64::from(won)));}
                    // A fight the run kept ends in what opens it.
                    let kept=saved.world.fights.binary_search_by_key(&fight,|kept|kept.id).is_ok();
                    ("fight",format!("Met {met} at {} and {how}: {}.",self.mention(Ref::Location(place)),came.join(", ")),kept.then(||html(self.mention(Ref::Fight(fight)))))
                },
                // An arrival is told of whoever arrived: all of them, unless the group had parted.
                Line::Event {mark:mark @ (Mark::Came|Mark::Reached),event,..}=>{
                    let who=if event.actors.len()+expedition.lost.len()>=expedition.members.len() {String::new()} else {format!("{} ",self.people(&event.actors))};
                    let came=match (content.locations[event.location.index()].safe,who.is_empty()) {(true,true)=>"Came in to",(true,false)=>"came in to",(false,true)=>"Reached",(false,false)=>"reached"};
                    ("came",format!("{who}{came} {}{}.",self.mention(Ref::Location(event.location)),if mark==Mark::Reached {", where one of them had never stood"} else {""}),None)
                },
                Line::Event {event,..}=>("event",self.told_event(event),None),
            };
            context! {kind,when=>clock(line.time()),told=>html(told),fight}
        }).collect()
    }

    pub(super) fn expedition_sheet(&self,id:ExpeditionId)->Entry {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        let expedition=self.expedition(id);
        let lines=expeditions::lines(world,content,expedition);
        let tally=&expedition.tally;
        let (ending,ended)=expeditions::ending_words(content,expedition);
        let until=expedition.ended.unwrap_or(world.time);
        let back=expedition.returned().count();
        let mut totals=Facts::default()
            .add("Set out",clock(expedition.started))
            .add(if expedition.open() {"Out so far"} else {"Out for"},scales::duration(until.0-expedition.started.0))
            .add("Led by",self.mention(Ref::Player(expedition.leader)))
            .add("Went",plural(i64::try_from(expedition.members.len()).expect("members fit"),"person","people"))
            .add("Came back",if expedition.open() {"still out".to_owned()} else {format!("{back} of {}",expedition.members.len())})
            .add("Lost",if expedition.lost.is_empty() {"nobody".to_owned()} else {self.people(&expedition.lost)});
        // A raid's company has a sheet of its own: who was at the muster, the calls before it and who walked away.
        if let Band::Raid {raid,boss}=expedition.company {totals=totals.add("Against",self.mention(Ref::Boss(boss))).add("Company",self.mention(Ref::Raid(raid)));}
        // Fights by outcome, as the tally has them; the log's own count is the same unless it ran out of room.
        let outcomes=[(tally.won,"won"),(tally.fled,"run from"),(tally.lost,"lost"),(tally.stalled,"unresolved")];
        let heads=u32::try_from(expedition.members.len()).expect("members fit").max(1);
        let mut found=Vec::new();
        for (count,one,many) in [(tally.chests,"chest opened","chests opened"),(tally.finds,"hidden thing found","hidden things found"),(tally.sprung,"trap sprung","traps sprung"),(tally.spotted,"trap spotted","traps spotted"),(tally.disarmed,"trap disarmed","traps disarmed"),(tally.chance,"chance meeting","chance meetings"),(tally.reached,"place first stood in","places first stood in"),(tally.left,"thing left behind","things left behind")] {
            if count>0 {found.push(plural(i64::from(count),one,many));}
        }
        let logged=expeditions::fights_by_outcome(&lines);
        let unlogged=expedition.detail.as_ref().map_or(0,|detail|detail.unlogged);
        let log_state=if expedition.detail.is_none() {"unkept"} else if unlogged>0||logged!=[u32::from(tally.won),u32::from(tally.fled),u32::from(tally.lost),u32::from(tally.stalled)] {"overrun"} else {"kept"};
        // What a boss's fall paid, where its fight was kept: who got what.
        let rewards:String=lines.iter().filter_map(|line|match line {Line::Fight {fight,boss:Some(_),..}=>world.fights.binary_search_by_key(fight,|kept|kept.id).ok(),_=>None}).map(|at|self.fight_rewards(&world.fights[at])).collect();
        // How each member's stress ran where the outing kept its stages.
        let stages=expedition.detail.as_ref().map_or(&[][..],|detail|&detail.nerve[..]);
        let course=|player:PlayerId|{
            let read:Vec<u16>=stages.iter().filter(|stage|stage.player==player).map(|stage|stage.stress.min(100)).collect();
            if read.len()<2 {return None;}
            let last=i64::try_from(read.len()-1).expect("stages fit");
            let points=read.iter().enumerate().map(|(index,stress)|format!("{},{}",2+a2_base::fixed::mul_div(i64::try_from(index).expect("stages fit"),116,last),22-i64::from(*stress)/5)).collect::<Vec<_>>().join(" ");
            Some(context! {stages=>read.len(),first=>read[0],last=>read[read.len()-1],highest=>read.iter().max().expect("stages were read"),points})
        };
        let body=self.assets.render("expedition-sheet.html",context! {
            result=>self.expedition_result(expedition.id),ending,ending_name=>proper_name(ending),band=>self.expedition_band(expedition),
            origin=>html(self.mention(Ref::Location(expedition.origin))),ended,reached=>html(self.place_with_depth(expedition)),
            totals=>totals.rows(),
            fights=>context! {said=>outcomes.iter().filter(|(count,_)|*count>0).map(|(count,word)|format!("{count} {word}")).collect::<Vec<_>>().join(" · "),counts=>[tally.won,tally.fled,tally.lost,tally.stalled],kept=>tally.kept},
            cost=>format!("{} HP{}{}",grouped(u64::from(tally.harm)),if tally.remedies>0 {format!(" · {}",plural(i64::from(tally.remedies),"remedy","remedies"))} else {String::new()},if tally.wounds>0 {format!(" · {}",plural(i64::from(tally.wounds),"lasting wound","lasting wounds"))} else {String::new()}),
            takings=>context! {xp=>grouped(u64::from(tally.xp)),col=>col(i64::from(tally.col)),xp_a_head=>grouped(u64::from(tally.xp/heads)),col_a_head=>col(i64::from(tally.col/heads))},
            found=>if found.is_empty() {"nothing of note".to_owned()} else {found.join(" · ")},
            log_state,unlogged=>plural(i64::from(unlogged),"thing","things"),
            // Where it went comes before who and what: the route is the outing at a glance.
            route=>html(self.expedition_route(expedition,&lines)),raid=>self.raid_part(expedition),
            members=>expedition.members.iter().map(|member|context! {name=>html(self.mention(Ref::Player(*member))),fate=>if expedition.lost.contains(member) {"died"} else if expedition.open() {if world.players[member.index()].expedition==Some(id) {"still out"} else {"home"}} else {"came back"}}).collect::<Vec<_>>(),
            rewards=>html(rewards),
            nerve=>expedition.nerve.iter().map(|member|context! {name=>html(self.mention(Ref::Player(member.player))),entering=>html(self.nerve_bar(member.entered,"Entering")),course=>course(member.player),after=>html(self.nerve_bar(member.after,"After")),strain=>member.strain,eased=>member.eased}).collect::<Vec<_>>(),
            log=>self.expedition_log(expedition,&lines),
            after=>expeditions::aftermath(world,content,expedition,AFTERMATH_MINUTES).into_iter().map(|event|context! {when=>clock(event.time),told=>html(self.told_event(event))}).collect::<Vec<_>>(),
        });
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
