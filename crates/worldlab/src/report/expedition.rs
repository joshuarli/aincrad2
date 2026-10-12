//! An expedition as a sheet: what it came to at the head, then everything that happened
//! on it in order, each line dated and opening what it names. A raid's sheet tells the
//! whole of the raid: the call, who signed and who came, the plan and whether it held,
//! the march, the fights, who got what, and what came after.
use minijinja::{context,Value};
use super::assets::html;
use std::collections::BTreeSet;
use std::fmt::Write;
use a2_analysis::expeditions::{self,Line,Note};
use a2_analysis::verdicts::Verdict;
use a2_analysis::scales;
use a2_base::SimTime;
use a2_base::ids::{EventId,ExpeditionId,LocationId,PatternId,PlayerId};

use a2_sim::expedition::{Band,Ending,Expedition,Mark};
use a2_sim::state::{BreakReason,OStatus};
use super::codex::Term;
use super::sheets::{Ctx,Entry,Facts,Ref};
use super::strata::{bead_x,room,Strata,BAND,LEFT,NARROW};
use super::works::{col,plural};
use super::{grouped,proper_name};

/// How many outings the page lists under each heading. The list is for what stands out,
/// so it stays short however long the run.
const PER_NOTE:usize=3;
/// How long after an outing ends what happened to its people is still told as its aftermath.
const AFTERMATH_MINUTES:u32=1440;
pub(super) const TITLE:&str="Notable expeditions";

fn clock(time:SimTime)->String {format!("Day {} · {:02}:{:02}",time.day(),time.minute_of_day()/60,time.minute_of_day()%60)}

/// An outing's aftermath with walking away from a party said once for each who did. An outing of one person had no party to walk away
/// from, so it says none.
pub(super) fn walking_away_once<'e>(events:Vec<&'e a2_sim::state::ChronicleEvent>,content:&a2_content::Content,members:usize)->Vec<&'e a2_sim::state::ChronicleEvent> {
    let mut left=BTreeSet::new();
    events.into_iter().filter(|event|{
        if content.runtime.chronicle_name(event.kind)!=Some(a2_content::runtime::ChronicleName::PartyLeft) {return true;}
        members>1&&left.insert(event.actors.first().copied())
    }).collect()
}

impl<'a> Ctx<'a> {
    /// What came to an outing's people once it was over.
    fn after_the_outing(&self,expedition:&Expedition)->Vec<&'a a2_sim::state::ChronicleEvent> {
        let (world,content)=(&self.saved.world,&self.saved.content);
        walking_away_once(expeditions::aftermath(world,content,expedition,AFTERMATH_MINUTES),content,expedition.members.len())
    }
    pub(super) fn expedition(&self,id:ExpeditionId)->&'a Expedition {self.saved.world.expedition(id).expect("a mentioned expedition is one the run holds")}
    /// How an ended outing went, where it can be judged.
    fn expedition_verdict(&self,expedition:&Expedition)->Option<Verdict> {self.outings.judged(expedition).map(|judged|judged.verdict)}
    /// The colour a chip or a badge of it takes: a boss brought down as a win, nobody back
    /// as a defeat, driven off or turned back with nothing as a retreat, and no colour for coming home,
    /// which an outing that turned back with something to show for it did.
    pub(super) fn expedition_result(&self,id:ExpeditionId)->&'static str {
        let expedition=self.expedition(id);
        if expedition.open() {return "out";}
        match expedition.ending {
            Ending::BossFell(_)=>"won",
            Ending::WipedOut=>"defeated",
            Ending::Fled|Ending::TurnedBack(_) if expeditions::retreated(expedition,self.expedition_verdict(expedition))=>"retreated",
            Ending::Fled|Ending::TurnedBack(_)|Ending::Home=>"home",
        }
    }
    /// What it set out as, in plain words: "Raid on Illfang the Kobold Lord", "Klein's party of 3", "Kirito alone".
    fn expedition_band(&self,expedition:&Expedition)->String {
        let leader=a2_analysis::history::player_name(&self.saved.world,&self.saved.content,expedition.leader);
        match expedition.company {
            Band::Raid {boss,..}=>self.say_plain("expedition-band-raid",&[("{boss}",proper_name(&self.saved.content.bosses[boss.index()].name))]),
            Band::Party(_)=>self.say_counted("expedition-band-party",self.outings.chronicled().went(&self.saved.world,expedition).len(),&[("{leader}",leader.to_owned())]),
            Band::Alone=>self.say_plain("expedition-band-alone",&[("{leader}",leader.to_owned())]),
        }
    }
    pub(super) fn expedition_label(&self,id:ExpeditionId)->String {
        let expedition=self.expedition(id);
        // An outing that lost one of its own did not simply come home, and a label that says it did is not what the record says.
        let lost=!expedition.lost.is_empty();
        let ended=match self.expedition_result(id) {"won"=>"expedition-label-boss","defeated"=>"expedition-label-wiped","retreated"=>if expedition.ending==Ending::Fled {"expedition-label-fled"} else {"expedition-label-turned"},"out"=>return self.expedition_band(expedition),_ if lost=>return self.expedition_band(expedition),_=>"expedition-label-home"};
        self.say_plain("expedition-label",&[("{band}",self.expedition_band(expedition)),("{ended}",self.say_plain(ended,&[]))])
    }
    /// Chips for the expeditions behind some evidence that are worth opening from a line of
    /// prose: the ones whose logs were kept, and every raid.
    /// An outing `shown` holds is not offered again; the ones offered here are held after.
    #[cfg(test)]
    pub(super) fn expedition_chips(&self,evidence:&[EventId],shown:&mut BTreeSet<ExpeditionId>)->String {
        let offered=self.offered_outings(evidence,shown);
        self.outing_chips(&offered)
    }
    /// The outings behind some evidence that are worth a chip and that `shown` does not hold yet; they are held after.
    pub(super) fn offered_outings(&self,evidence:&[EventId],shown:&mut BTreeSet<ExpeditionId>)->Vec<ExpeditionId> {
        let world=&self.saved.world;
        let mut offered=Vec::new();
        for event in evidence {
            let Some(id)=world.chronicle.get(event.index()).and_then(|event|event.expedition) else {continue;};
            let Some(expedition)=world.expedition(id) else {continue;};
            if (expedition.detail.is_some()&&!expedition.open()||expedition.raid().is_some())&&shown.insert(id) {offered.push(id);}
        }
        offered
    }
    pub(super) fn outing_chips(&self,offered:&[ExpeditionId])->String {
        if offered.is_empty() {return String::new();}
        self.fight_chips(offered.iter().map(|id|self.mention(Ref::Expedition(*id))).collect::<Vec<_>>().join(" "))
    }
    /// The told expeditions someone went on, in the order they set out: the ones whose logs
    /// were kept, and every raid, for a life story to tell among its other lines.
    pub(super) fn expeditions_of(&self,player:PlayerId)->Vec<&Expedition> {
        self.saved.world.expeditions.iter().filter(|expedition|expedition.members.contains(&player)&&(expedition.detail.is_some()&&!expedition.open()||expedition.raid().is_some())).collect()
    }
    /// One outing as a line of a life story: the days it lasted, and the sentence the one teller gives it.
    pub(super) fn expedition_told(&self,expedition:&Expedition,whose:PlayerId)->(String,String) {
        let (from,to)=(expedition.started.day(),expedition.ended.map_or(expedition.started.day(),|at|at.day()));
        (if from==to {self.say_plain("expedition-day",&[("{day}",from.to_string())])} else {self.say_plain("expedition-days",&[("{from}",from.to_string()),("{to}",to.to_string())])},self.outing_said(expedition,Some(whose),true))
    }
    /// The outing in the teller's sentence, with its links and a chip that opens it.
    fn outing_said(&self,expedition:&Expedition,viewpoint:Option<PlayerId>,chip:bool)->String {
        match self.outings.tell(expedition,viewpoint) {
            Some((_,told)) if !chip=>self.told(&told.text,&told.mentions),
            Some((_,told))=>format!("{} {}",self.told(&told.text,&told.mentions),self.mention(Ref::Expedition(expedition.id))),
            None=>self.say_plain("expedition-still-out",&[("{outing}",self.mention(Ref::Expedition(expedition.id)))]),
        }
    }
    /// A place, with how far down the labyrinth it is when it is in one.
    fn place_with_depth(&self,expedition:&Expedition)->String {
        let place=self.mention(Ref::Location(expedition.deepest));
        if expedition.depth==0 {place} else {self.say_plain("outing-where-deep",&[("{place}",place),("{level}",expedition.depth.to_string())])}
    }
    /// One outing in a sentence, for the page's list, told by its leader's name.
    pub(super) fn expedition_line(&self,expedition:&Expedition)->String {self.outing_said(expedition,None,false)}
    /// One outing in the page's list: the figure that put it under its heading, then what happened.
    pub(super) fn expedition_listed(&self,note:Note,expedition:&Expedition)->String {
        let facet=self.outings.facet(note,expedition);
        format!("<strong>{}</strong> {} ",self.told(&facet.text,&facet.mentions),self.expedition_line(expedition))
    }

    /// The raid around a march: the call, who signed and who came, the plan and whether it held.
    fn raid_part(&self,expedition:&Expedition)->Option<Value> {
        let (raid,boss)=expedition.raid()?;
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        let story=expeditions::raid_story(world,content,self.outings.chronicled(),raid);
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
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        struct Stop {place:LocationId,time:SimTime,marks:Vec<(&'static str,Option<String>,&'static str,&'static str,String)>}
        let mut stops=vec![Stop {place:expedition.origin,time:expedition.started,marks:Vec::new()}];
        // A thing is told at the place it happened: where the log has no arrival for that place, it is a stop all the same.
        let at=|stops:&mut Vec<Stop>,place:LocationId,time:SimTime|if stops.last().is_none_or(|stop|stop.place!=place) {stops.push(Stop {place,time,marks:Vec::new()});};
        for line in lines {
            match *line {
                Line::Fight {time,fight,place,monster,count,boss,result,harm,..}=>{
                    at(&mut stops,place,time);
                    let met=match boss {Some(boss)=>self.label(Ref::Boss(boss)),None=>format!("{} ×{count}",self.label(Ref::Monster(monster)))};
                    let how=self.fight_how(result);
                    let kept=world.fights.binary_search_by_key(&fight,|kept|kept.id).is_ok();
                    stops.last_mut().expect("a stop was made").marks.push(("fight",kept.then(||self.kept_fight_key(fight)).flatten(),"battle",super::fight::result_name(result).1,self.say_plain("expedition-route-fought",&[("{clock}",clock(time)),("{met}",met),("{how}",how),("{harm}",grouped(u64::from(harm)))])));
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
        let strata=Strata::new(world,content,stops.iter().map(|stop|stop.place));
        // A place is named under its first stop, which is given the room its name takes.
        let mut named:Vec<LocationId>=Vec::new();
        let mut x=LEFT;let mut path=String::new();
        let drawn:Vec<_>=stops.iter().map(|stop| {
            let name=(!named.contains(&stop.place)).then(||{named.push(stop.place);self.label(Ref::Location(stop.place))});
            let (here,height)=(x,strata.y(stop.place));
            if path.is_empty() {write!(path,"M{here} {height}").expect("string write");} else {write!(path,"H{here}V{height}").expect("string write");}
            let marks:Vec<_>=stop.marks.iter().enumerate().map(|(index,(shape,key,kind,result,said))|context! {shape=>*shape,key=>key.clone(),kind=>*kind,result=>*result,said=>said.clone(),x=>bead_x(here,index)}).collect();
            x+=room(stop.marks.len(),name.as_deref());
            context! {x=>here,y=>height,key=>self.key(Ref::Location(stop.place)),ground=>super::timeline::ground(content.locations[stop.place.index()].kind),note=>self.say_plain("expedition-came-here",&[("{clock}",clock(stop.time))]),name,marks}
        }).collect();
        let width=(x+8).max(NARROW);
        self.assets.render("route.html",context! {
            width,height=>strata.height(),band=>BAND,levels=>strata.levels(),path,stops=>drawn,
            // A long outing keeps its scale and scrolls; a short one fills the width it is given.
            scroll=>if width>NARROW {width} else {0},
            said=>self.say_counted("expedition-route-said",stops.len(),&[("{band}",self.expedition_band(expedition)),("{origin}",self.label(Ref::Location(expedition.origin)))]),
        })
    }

    /// The outing's log: every line dated, in order. Several events of one kind in one minute, such as
    /// five traps unseen at once, are one beat that says how many. Deaths are never joined, since each is of a person.
    fn expedition_log(&self,expedition:&Expedition,lines:&[Line<'_>])->Vec<Value> {
        let saved=self.saved;let content=&saved.content;
        let went=self.outings.chronicled().went(&saved.world,expedition).len();
        let mut beats:Vec<(String,SimTime,String,Option<String>,usize)>=Vec::new();
        let mut last:Option<(SimTime,Mark)>=None;
        for line in lines {
            let (kind,told,fight)=match *line {
                Line::Fight {fight,place,monster,count,boss,result,harm,remedies,xp,col:won,..}=>{
                    let met=match boss {Some(boss)=>self.mention(Ref::Boss(boss)),None=>format!("{} ×{count}",self.mention(Ref::Monster(monster)))};
                    let how=self.fight_how(result);
                    let mut came=vec![self.say_plain("expedition-log-hp",&[("{hp}",grouped(u64::from(harm)))])];
                    if remedies>0 {came.push(self.say_counted("sheet-cost-remedies",remedies,&[]));}
                    if xp>0 {came.push(self.say_plain("board-xp",&[("{xp}",grouped(u64::from(xp)))]));}
                    if won>0 {came.push(col(i64::from(won)));}
                    // A fight the run kept ends in what opens it.
                    let kept=saved.world.fights.binary_search_by_key(&fight,|kept|kept.id).is_ok();
                    ("fight",self.say_plain("expedition-log-fought",&[("{met}",met),("{place}",self.mention(Ref::Location(place))),("{how}",how),("{came}",came.join(", "))]),kept.then(||html(self.mention(Ref::Fight(fight))).to_string()))
                },
                // An arrival is told of whoever arrived: all of them, unless the group had parted.
                Line::Event {mark:mark @ (Mark::Came|Mark::Reached),event,..}=>{
                    let who=if event.actors.len()+expedition.lost.len()>=went {None} else {Some(self.people(&event.actors))};
                    let came=match (content.locations[event.location.index()].safe,who.is_some()) {(true,false)=>"expedition-arrive-home",(true,true)=>"expedition-arrive-home-who",(false,false)=>"expedition-arrive",(false,true)=>"expedition-arrive-who"};
                    ("came",self.say_plain(came,&[("{who}",who.unwrap_or_default()),("{place}",self.mention(Ref::Location(event.location))),("{note}",if mark==Mark::Reached {self.say_plain("expedition-arrive-first",&[])} else {String::new()})]),None)
                },
                Line::Event {event,..}=>("event",self.told_event(event),None),
            };
            let this=match *line {Line::Event {mark,time,..}=>Some((time,mark)),Line::Fight {..}=>None};
            // Each death is its own line: a count after one name would hide who else died.
            if this.is_some_and(|(_,mark)|mark!=Mark::Death)&&this==last {
                let beat=beats.last_mut().expect("a run has a first beat");
                beat.4+=1;
            } else {
                beats.push((kind.to_owned(),line.time(),told,fight,1));
            }
            last=this;
        }
        beats.into_iter().map(|(kind,time,told,fight,count)|{
            let told=if count>1 {self.say_html("outing-log-repeat",&[("{what}",told.trim_end_matches('.').to_owned()),("{count}",count.to_string())])+"."} else {told};
            context! {kind,when=>clock(time),told=>html(told),fight=>fight.map(html)}
        }).collect()
    }

    pub(super) fn expedition_sheet(&self,id:ExpeditionId)->Entry {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        let expedition=self.expedition(id);
        let lines=self.outings.chronicled().lines(world,content,expedition);
        let tally=&expedition.tally;
        let (ending,ended)=expeditions::ending_words(world,content,expedition,self.expedition_verdict(expedition));
        let until=expedition.ended.unwrap_or(world.time);
        // Those who left where it began went nowhere: the counts are of those who set out.
        let went=self.outings.chronicled().went(world,expedition);
        let back=went.iter().filter(|member|expedition.ended.is_some()&&!expedition.lost.contains(member)).count();
        let mut totals=Facts::default()
            .add("Set out",clock(expedition.started))
            .add(if expedition.open() {"Out so far"} else {"Out for"},scales::duration(until.0-expedition.started.0))
            .add("Led by",self.mention(Ref::Player(expedition.leader)))
            .add("Went",self.say_counted("knowledge-persons",went.len(),&[]))
            .add("Came back",if expedition.open() {self.say_plain("expedition-still-out-short",&[])} else {self.say_plain("expedition-came-back",&[("{back}",back.to_string()),("{went}",went.len().to_string())])})
            .add("Lost",if expedition.lost.is_empty() {self.say_plain("expedition-nobody",&[])} else {self.people(&expedition.lost)});
        // A raid's company has a sheet of its own: who was at the muster, the calls before it and who walked away.
        if let Band::Raid {raid,boss}=expedition.company {totals=totals.add("Against",self.mention(Ref::Boss(boss))).add("Company",self.mention(Ref::Raid(raid)));}
        // Fights by outcome, as the tally has them; the log's own count is the same unless it ran out of room.
        let outcomes=[(tally.won,"expedition-outcome-won"),(tally.fled,"expedition-outcome-fled"),(tally.lost,"expedition-outcome-lost"),(tally.stalled,"expedition-outcome-unresolved")];
        let heads=u32::try_from(went.len()).expect("members fit").max(1);
        let mut found=Vec::new();
        for (count,name) in [(tally.chests,"expedition-found-chests"),(tally.finds,"expedition-found-hidden"),(tally.sprung,"expedition-found-sprung"),(tally.spotted,"expedition-found-spotted"),(tally.disarmed,"expedition-found-disarmed"),(tally.chance,"expedition-found-chance"),(tally.reached,"expedition-found-reached"),(tally.left,"expedition-found-left")] {
            if count>0 {found.push(self.say_counted(name,count,&[]));}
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
            origin=>html(self.mention(Ref::Location(expedition.origin))),ended=>ended.clone(),reached=>html(self.place_with_depth(expedition)),
            totals=>totals.rows(),
            fights=>context! {said=>outcomes.iter().filter(|(count,_)|*count>0).map(|(count,name)|self.say_counted(name,*count,&[])).collect::<Vec<_>>().join(" · "),counts=>[tally.won,tally.fled,tally.lost,tally.stalled],kept=>tally.kept},
            // What it cost is what can be held in the mind: the remedies used up, the wounds that lasted and those who died. The damage taken, summed over every blow, is not a cost.
            cost=>[(tally.remedies>0).then(||self.say_counted("sheet-cost-remedies",tally.remedies,&[])),(tally.wounds>0).then(||self.say_counted("sheet-cost-wounds",tally.wounds,&[])),(!expedition.lost.is_empty()).then(||self.say_counted("sheet-cost-died",expedition.lost.len(),&[]))].into_iter().flatten().collect::<Vec<_>>().join(" · "),
            takings=>context! {xp=>grouped(u64::from(tally.xp)),col=>col(i64::from(tally.col)),xp_a_head=>grouped(u64::from(tally.xp/heads)),col_a_head=>col(i64::from(tally.col/heads))},
            found=>if found.is_empty() {self.say_plain("expedition-found-nothing",&[])} else {found.join(" · ")},
            log_state,unlogged=>self.say_counted("expedition-unlogged",unlogged,&[]),
            // Where it went comes before who and what: the route is the outing at a glance.
            route=>html(self.expedition_route(expedition,&lines)),raid=>self.raid_part(expedition),
            members=>went.iter().map(|member|context! {name=>html(self.mention(Ref::Player(*member))),fate=>if expedition.lost.contains(member) {"died"} else if expedition.open() {if world.players[member.index()].expedition==Some(id) {"still out"} else {"home"}} else {"came back"}}).collect::<Vec<_>>(),
            rewards=>html(rewards),
            // The outing keeps a row for everyone it set out with; one who walked away where it began did not go.
            nerve=>expedition.nerve.iter().filter(|member|went.contains(&member.player)).map(|member|context! {name=>html(self.mention(Ref::Player(member.player))),entering=>html(self.nerve_bar(member.entered,"Entering")),course=>course(member.player),after=>html(self.nerve_bar(member.after,"After")),strain=>member.strain,eased=>member.eased}).collect::<Vec<_>>(),
            log=>self.expedition_log(expedition,&lines),
            after=>self.after_the_outing(expedition).into_iter().map(|event|context! {when=>clock(event.time),told=>html(self.told_event(event))}).collect::<Vec<_>>(),
        });
        let eyebrow=self.say_plain(match expedition.company {Band::Raid {..}=>"expedition-eyebrow-raid",Band::Party(_)=>"expedition-eyebrow-party",Band::Alone=>"expedition-eyebrow-alone"},&[("{day}",expedition.started.day().to_string())]);
        let title=match expedition.company {
            Band::Raid {..}=>self.expedition_band(expedition),
            _=>self.say_plain("expedition-title",&[("{band}",self.expedition_band(expedition)),("{place}",proper_name(&content.locations[expedition.deepest.index()].name))]),
        };
        let tip=format!("{}\n{}\n{}",self.say_counted("knowledge-persons",went.len(),&[]),self.say_counted("places-fights",expedition.tally.fights(),&[]),ended);
        Entry {kind:"expedition",eyebrow,title,tip,body,attrs:format!("{}{}",self.data("size","wide"),self.data("result",self.expedition_result(id)))}
    }
}

pub(super) fn any(ctx:&Ctx,tells:impl Fn(SimTime)->bool)->bool {!expeditions::notable(&ctx.saved.world,&ctx.saved.content,ctx.outings.chronicled(),tells,PER_NOTE).is_empty()}

/// The page's list of them, beside the notable works: the raids that brought down a boss,
/// lost someone or went in force, and the few that got furthest down, lost most people,
/// took most col and found most, each opening its sheet.
pub(super) fn section(ctx:&Ctx,tells:impl Fn(SimTime)->bool,anchor:&str)->String {
    let world=&ctx.saved.world;
    let listed=expeditions::notable(world,&ctx.saved.content,ctx.outings.chronicled(),&tells,PER_NOTE);
    if listed.is_empty() {return String::new();}
    let told=world.expeditions.iter().filter(|expedition|tells(expedition.started)).count();
    // A heading for each note, in the order the notes come.
    let mut lists:Vec<(Note,Vec<minijinja::Value>)>=Vec::new();
    for (note,id) in listed {
        if lists.last().is_none_or(|(last,_)|*last!=note) {lists.push((note,Vec::new()));}
        let expedition=ctx.expedition(id);
        lists.last_mut().expect("a list was begun").1.push(minijinja::context! {kind=>note.name(),when=>ctx.say_plain("expedition-day",&[("{day}",expedition.started.day().to_string())]),told=>html(ctx.expedition_listed(note,expedition)),lean=>"",opens=>html(ctx.mention(Ref::Expedition(id)))});
    }
    ctx.assets.render("records.html",minijinja::context! {
        anchor,class=>"works expeditions",title=>TITLE,key=>"note",
        note=>html(ctx.say_counted("expedition-section-note",told,&[])),
        lists=>lists.into_iter().map(|(note,rows)|minijinja::context! {title=>note.title(),rows}).collect::<Vec<_>>(),
    })
}
