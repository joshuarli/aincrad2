//! An expedition as a sheet: one sentence of how it went, what it was out for and took, who
//! went and how they were at the end, and the few things that happened on it that weighed most.
//! The company a raid belonged to and each person, fight and place are links away.
use minijinja::{context,Value};
use super::assets::html;
use std::collections::BTreeSet;
use a2_analysis::expeditions::{self,Line,Note};
use a2_analysis::verdicts::Verdict;
use a2_analysis::scales;
use a2_base::SimTime;
use a2_base::ids::{EventId,ExpeditionId,PlayerId};

use a2_sim::expedition::{Band,Ending,Expedition,Mark};
use super::sheets::{Ctx,Entry,Ref};
use super::skeleton::{Column,Skeleton};
use super::works::{col,plural};
use super::{grouped,proper_name};

/// How many outings the page lists under each heading. The list is for what stands out,
/// so it stays short however long the run.
const PER_NOTE:usize=3;
/// How many of what happened on an outing its sheet tells: the ones that weighed most.
const HAPPENED:usize=5;
/// How many lines a lone outing tells in all, what led to it and what happened on it: it has fewer people to name.
const SOLO_ROWS:usize=4;
/// What a fight weighs against the events of the chronicle, whose kinds weigh from one to a thousand: the
/// events that say what it did to people count for more than that it was fought.
const FIGHT_WEIGHT:u16=450;
/// What a thing changing hands adds to its event: a prize taken is more to read than a fact learned.
const ITEM_WEIGHT:u16=100;
/// How far back an outing's sole member is looked at for what led to it, and how many of those lines are told.
const PRIOR_DAYS:u32=14;
const PRIOR_ROWS:usize=1;
/// How long after an outing ends what happened to its people is still told as its aftermath.
const AFTERMATH_MINUTES:u32=1440;
pub(super) const TITLE:&str="Notable expeditions";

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
        self.expedition_band_led_by(expedition,a2_analysis::history::player_name(&self.saved.world,&self.saved.content,expedition.leader))
    }
    /// The same with the leader as the caller words them, a mention where the outing is drawn in a sentence.
    fn expedition_band_led_by(&self,expedition:&Expedition,leader:&str)->String {
        match expedition.company {
            Band::Raid {boss,..}=>self.say_plain("expedition-band-raid",&[("{boss}",proper_name(&self.saved.content.bosses[boss.index()].name))]),
            Band::Party(_)=>self.say_counted("expedition-band-party",self.outings.chronicled().went(&self.saved.world,expedition).len(),&[("{leader}",leader.to_owned())]),
            Band::Alone=>self.say_plain("expedition-band-alone",&[("{leader}",leader.to_owned())]),
        }
    }
    pub(super) fn expedition_label(&self,id:ExpeditionId)->String {
        let name=a2_analysis::history::player_name(&self.saved.world,&self.saved.content,self.expedition(id).leader).to_owned();
        self.expedition_label_led_by(id,&name)
    }
    /// The label of an outing with no sheet of its own, its leader linked so that a leader who has since died is drawn as dead.
    pub(super) fn expedition_label_linked(&self,id:ExpeditionId)->String {
        self.expedition_label_led_by(id,&self.mention(Ref::Player(self.expedition(id).leader)))
    }
    fn expedition_label_led_by(&self,id:ExpeditionId,leader:&str)->String {
        let expedition=self.expedition(id);
        // An outing that lost one of its own did not simply come home, and a label that says it did is not what the record says.
        let lost=!expedition.lost.is_empty();
        let ended=match self.expedition_result(id) {"won"=>"expedition-label-boss","defeated"=>"expedition-label-wiped","retreated"=>if expedition.ending==Ending::Fled {"expedition-label-fled"} else {"expedition-label-turned"},"out"=>return self.expedition_band_led_by(expedition,leader),_ if lost=>return self.expedition_band_led_by(expedition,leader),_=>"expedition-label-home"};
        self.say_plain("expedition-label",&[("{band}",self.expedition_band_led_by(expedition,leader)),("{ended}",self.say_plain(ended,&[]))])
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

    /// How a raid went in, in the words that follow the tag in its lede: when it was called and what it
    /// knew of the boss.
    fn raid_lede(&self,expedition:&Expedition)->Option<String> {
        let (raid,_)=expedition.raid()?;
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        let story=expeditions::raid_story(world,content,self.outings.chronicled(),raid);
        let right=story.plan.iter().filter(|(_,believed,_,truth)|truth.is_some_and(|truth|i32::from(truth.0)==*believed)).count();
        let knew=match story.plan.len() {
            0=>"with no word of what the boss does".to_owned(),
            phases=>format!("having worked out {} of the boss and been right about {right}",plural(i64::try_from(phases).expect("phases fit"),"phase","phases")),
        };
        Some(match story.announced.zip(story.call) {
            Some((announced,call))=>{
                let window=&world.standing.commitments[call.index()].window;
                format!("Called on day {} to gather at {:02}:{:02}, it went in {knew}.",announced.time.day(),window.start.minute_of_day()/60,window.start.minute_of_day()%60)
            },
            None=>format!("It went in {knew}."),
        })
    }
    /// Who called a raid: the one whose call the company mustered on.
    fn raid_caller(&self,expedition:&Expedition)->Option<PlayerId> {
        let (raid,_)=expedition.raid()?;
        let story=expeditions::raid_story(&self.saved.world,&self.saved.content,self.outings.chronicled(),raid);
        story.call.map(|call|self.saved.world.standing.commitments[call.index()].created_by)
    }

    /// What happened on an outing, a line each, with how much it weighed: a fight is the most, a chronicled
    /// event what its kind weighs and a mere arrival the least. Several events of one kind in one minute,
    /// such as five traps unseen at once, are one line that says how many. Deaths are never joined, since each is of a person.
    fn expedition_beats(&self,expedition:&Expedition,lines:&[Line<'_>])->Vec<Beat> {
        let saved=self.saved;let content=&saved.content;
        let went=self.outings.chronicled().went(&saved.world,expedition).len();
        let mut beats:Vec<(Beat,usize)>=Vec::new();
        let mut last:Option<(SimTime,Mark)>=None;
        for line in lines {
            let (told,fight,weight)=match *line {
                Line::Fight {fight,place,monster,count,boss,result,harm,remedies,xp,col:won,..}=>{
                    let met=match boss {Some(boss)=>self.mention(Ref::Boss(boss)),None=>format!("{} ×{count}",self.mention(Ref::Monster(monster)))};
                    let how=self.fight_how(result);
                    let mut came=vec![self.say_plain("expedition-log-hp",&[("{hp}",grouped(u64::from(harm)))])];
                    if remedies>0 {came.push(self.say_counted("sheet-cost-remedies",remedies,&[]));}
                    if xp>0 {came.push(self.say_plain("board-xp",&[("{xp}",grouped(u64::from(xp)))]));}
                    if won>0 {came.push(col(i64::from(won)));}
                    // A fight the run kept ends in what opens it.
                    let kept=saved.world.fights.binary_search_by_key(&fight,|kept|kept.id).is_ok();
                    (self.say_plain("expedition-log-fought",&[("{met}",met),("{place}",self.mention(Ref::Location(place))),("{how}",how),("{came}",came.join(", "))]),kept.then(||self.mention(Ref::Fight(fight))),FIGHT_WEIGHT)
                },
                // An arrival is told of whoever arrived: all of them, unless the group had parted.
                Line::Event {mark:mark @ (Mark::Came|Mark::Reached),event,..}=>{
                    let who=if event.actors.len()+expedition.lost.len()>=went {None} else {Some(self.people(&event.actors))};
                    let came=match (content.locations[event.location.index()].safe,who.is_some()) {(true,false)=>"expedition-arrive-home",(true,true)=>"expedition-arrive-home-who",(false,false)=>"expedition-arrive",(false,true)=>"expedition-arrive-who"};
                    (self.say_plain(came,&[("{who}",who.unwrap_or_default()),("{place}",self.mention(Ref::Location(event.location))),("{note}",if mark==Mark::Reached {self.say_plain("expedition-arrive-first",&[])} else {String::new()})]),None,1)
                },
                Line::Event {event,..}=>(self.told_event(event),None,content.chronicle_kinds[event.kind.index()].significance.max(2).saturating_add(if event.item.is_some() {ITEM_WEIGHT} else {0})),
            };
            let this=match *line {Line::Event {mark,time,..}=>Some((time,mark)),Line::Fight {..}=>None};
            // Each death is its own line: a count after one name would hide who else died.
            if this.is_some_and(|(_,mark)|mark!=Mark::Death)&&this==last {
                // What happened to several at once weighs less than what happened to one.
                let last=beats.last_mut().expect("a run has a first beat");
                last.1+=1;
                if last.1==2 {last.0.weight/=2;}
            } else {
                beats.push((Beat {time:line.time(),seq:beats.len(),told,fight,weight},1));
            }
            last=this;
        }
        beats.into_iter().map(|(beat,count)|if count>1 {Beat {told:self.say_html("outing-log-repeat",&[("{what}",beat.told.trim_end_matches('.').to_owned()),("{count}",count.to_string())])+".",..beat} } else {beat}).collect()
    }

    pub(super) fn expedition_sheet(&self,id:ExpeditionId)->Entry {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        let expedition=self.expedition(id);
        let lines=self.outings.chronicled().lines(world,content,expedition);
        let tally=&expedition.tally;
        let (ending,ended)=expeditions::ending_words(world,content,expedition,self.expedition_verdict(expedition));
        let until=expedition.ended.unwrap_or(world.time);
        // Those who left where it began went nowhere: those who set out are the ones told.
        let went=self.outings.chronicled().went(world,expedition);
        // The lede: the one tag that says how it ended, then how it went in (a raid) or where it got to.
        let lede=match self.raid_lede(expedition) {
            Some(said)=>said,
            None=>format!("Set out from {} and {ended}, having got as far as {}.",self.mention(Ref::Location(expedition.origin)),self.place_with_depth(expedition)),
        };
        // The company it belonged to is one link under the lede, worded as the march it was.
        let company=expedition.raid().map(|(raid,_)|{
            let said=self.label(Ref::Raid(raid));
            let mut letters=said.chars();
            let lowered:String=letters.next().map(|first|first.to_lowercase().chain(letters).collect()).unwrap_or_default();
            context! {said=>format!("The company: {lowered}"),key=>self.key(Ref::Raid(raid))}
        });
        // The one tag that says how it ended; a raid that brought its boss down says so whatever way home it took.
        let last_blow=expedition.raid().and_then(|(_,boss)|world.bosses[boss.index()].fallen).filter(|(at,_)|*at>=expedition.started&&expedition.ended.is_none_or(|end|*at<=end)).map(|(_,by)|by);
        let (tag,tone)=match (last_blow.is_some(),ending) {
            (true,_)|(_,"boss-fell")=>("Boss fell","good"),
            (_,"wiped-out")=>("Wiped out","bad"),
            (_,"fled")=>("Driven off",""),
            (_,"turned-back")=>("Turned back",""),
            (_,"out")=>("Still out",""),
            _=>("Came home",""),
        };
        let lede=self.assets.render("expedition-sheet.html",context! {view=>"lede",ending=>tag,tone,said=>html(lede),company});
        let mut sheet=Skeleton::new(lede).highlight(if expedition.open() {"Out so far"} else {"Out for"},scales::duration(until.0-expedition.started.0));
        // What it took, or that it took nothing: a figure the reader looks for either way.
        sheet=sheet.highlight("Takings",self.assets.render("expedition-sheet.html",context! {view=>"takings",nothing=>tally.xp==0&&tally.col==0,xp=>grouped(u64::from(tally.xp)),col=>col(i64::from(tally.col))}));
        // Who went, and how each came out of it. A raid is told by the call they answered.
        let caller=self.raid_caller(expedition);
        // Whoever called or led it first, then the rest as they went.
        let mut order=went.clone();
        order.sort_by_key(|member|*member!=caller.unwrap_or(expedition.leader));
        let people:Vec<(String,String,&str,&str)>=order.iter().map(|member| {
            let mut said=Vec::new();
            if caller==Some(*member) {said.push("called it".to_owned());} else if caller.is_none()&&expedition.leader==*member&&went.len()>1 {said.push("led it".to_owned());}
            if last_blow==Some(*member) {said.push("struck the last blow".to_owned());}
            let (fate,tone)=if expedition.lost.contains(member) {("fell","bad")} else if expedition.open() {if world.players[member.index()].expedition==Some(id) {("still out","")} else {("home","")}} else {("came back","good")};
            (self.mention(Ref::Player(*member)),said.join(" · "),fate,tone)
        }).collect();
        let nerve:Vec<Value>=expedition.nerve.iter().filter(|member|went.contains(&member.player)).map(|member| {
            let stress=member.after.min(100);
            context! {name=>html(self.mention(Ref::Player(member.player))),share=>i64::from(stress)*10,said=>format!("{stress} of 100")}
        }).collect();
        // A gauge that is empty for everyone says nothing.
        let solo=went.len()<=1;
        let nerve=if solo||nerve.iter().all(|row|row.get_attr("share").is_ok_and(|share|share.as_i64()==Some(0))) {Vec::new()} else {nerve};
        // Both columns stand side by side only when there are two lists to put in them.
        let people_lead=if expedition.raid().is_some() {"Who answered the call"} else {"Who went"};
        let (people_at,nerve_at)=if went.len()>1&&!nerve.is_empty() {(Some(Column::Left),Some(Column::Right))} else {(None,None)};
        let place=|column:Option<Column>,sheet:Skeleton,key:&str,lead:&str,body:String|match column {Some(column)=>sheet.section_in(column,key,lead,None,body),None=>sheet.section(key,lead,None,body)};
        // A person alone, with nothing said of them, is the title: no list.
        if people.len()>1||people.iter().any(|(_,said,_,_)|!said.is_empty()) {
            let rows:Vec<Value>=people.into_iter().map(|(name,detail,fate,tone)|context! {name=>html(name),detail,fate,tone}).collect();
            let body=self.assets.render("expedition-sheet.html",context! {view=>"people",rows});
            sheet=place(people_at,sheet,"people",people_lead,body);
        }
        if !nerve.is_empty() {
            let body=self.assets.render("expedition-sheet.html",context! {view=>"nerve",rows=>nerve});
            sheet=place(nerve_at,sheet,"nerve","Nerve at the end",body);
        }
        // What weighed most of what happened, then in the order it happened: the log and what came after it.
        let mut beats=self.expedition_beats(expedition,&lines);
        for event in self.after_the_outing(expedition) {
            beats.push(Beat {time:event.time,seq:usize::MAX,told:self.told_event(event),fight:None,weight:content.chronicle_kinds[event.kind.index()].significance.max(2)});
        }
        if solo {
            // One who went alone is told by how it came to this: what weighed on them in the days before, then the outing's own end.
            let left:Vec<String>=expedition.lost.iter().take(2).filter_map(|dead|self.run().cards.get(dead)).flat_map(|card|[card.cost.clone(),card.mourned.clone().or_else(||card.grief.clone())]).flatten().map(|line|super::rich(self,&line)).collect();
            if !left.is_empty() {
                let rows:Vec<Value>=left.into_iter().map(|told|context! {told=>html(told)}).collect();
                sheet=sheet.section_in(Column::Left,"left","Who they left",None,self.assets.render("expedition-sheet.html",context! {view=>"left",rows}));
            }
            let from=SimTime(expedition.started.0.saturating_sub(PRIOR_DAYS*1440));
            let begin=world.chronicle.partition_point(|event|event.time<from);
            let mut prior:Vec<&a2_sim::state::ChronicleEvent>=world.chronicle[begin..].iter().take_while(|event|event.time<expedition.started)
                .filter(|event|event.expedition.is_none()&&event.actors.first()==Some(&expedition.leader)&&!event.actors.is_empty()).collect();
            prior.sort_by_key(|event|(std::cmp::Reverse(content.chronicle_kinds[event.kind.index()].significance),event.id));
            // One of each kind: two of a kind say what one does.
            let mut kinds=Vec::new();
            prior.retain(|event|{let new=!kinds.contains(&event.kind);kinds.push(event.kind);new});
            // A fight the run kept opens from its row before anything else is given room.
            let fights=beats.iter().filter(|beat|beat.fight.is_some()).count();
            prior.truncate(PRIOR_ROWS.min(SOLO_ROWS.saturating_sub(fights)));
            let mut came:Vec<Beat>=prior.into_iter().map(|event|Beat {time:event.time,seq:usize::MAX,told:self.told_event(event),fight:None,weight:u16::MAX}).collect();
            let room=SOLO_ROWS.saturating_sub(came.len()).max(beats.iter().filter(|beat|beat.fight.is_some()).count());
            came.extend(heaviest_in_order(beats,room));
            came.sort_by_key(|beat|(beat.time,beat.seq));
            let rows:Vec<Value>=came.into_iter().map(|beat|context! {told=>html(beat.told),fight=>beat.fight.map(html),when=>format!("Day {} ·",beat.time.day())}).collect();
            if !rows.is_empty() {
                sheet=sheet.section_in(Column::Right,"came","How it came to this",None,self.assets.render("expedition-sheet.html",context! {view=>"came",rows}));
            }
        } else {
            let beats=heaviest_in_order(beats,HAPPENED);
            if !beats.is_empty() {
                let rows:Vec<Value>=beats.into_iter().map(|beat|context! {told=>html(beat.told),fight=>beat.fight.map(html),when=>self.when_on(beat.time,expedition.started)}).collect();
                sheet=sheet.section("happened","What happened",None,self.assets.render("expedition-sheet.html",context! {view=>"happened",rows}));
            }
        }
        let body=sheet.html(self.assets);
        let eyebrow=self.say_plain(match expedition.company {Band::Raid {..}=>"expedition-eyebrow-raid",Band::Party(_)=>"expedition-eyebrow-party",Band::Alone=>"expedition-eyebrow-alone"},&[("{day}",expedition.started.day().to_string())]);
        let title=match expedition.company {
            Band::Raid {..}=>self.expedition_band(expedition),
            _=>self.say_plain("expedition-title",&[("{band}",self.expedition_band(expedition)),("{place}",proper_name(&content.locations[expedition.deepest.index()].name))]),
        };
        let tip=format!("{}\n{}\n{}",self.say_counted("knowledge-persons",went.len(),&[]),self.say_counted("places-fights",expedition.tally.fights(),&[]),ended);
        Entry {kind:"expedition",eyebrow,title,tip,body,attrs:format!("{}{}",self.data("size","wide"),self.data("result",self.expedition_result(id)))}
    }
    /// When something happened on an outing: the time of day on the day it set out, else the day too.
    fn when_on(&self,time:SimTime,started:SimTime)->String {
        let day_time=format!("{:02}:{:02}",time.minute_of_day()/60,time.minute_of_day()%60);
        if time.day()==started.day() {day_time} else {format!("Day\u{a0}{} · {day_time}",time.day())}
    }
}

/// One thing that happened on an outing: when, what is told of it, the fight it opens where the run kept
/// one, and how much it weighed against the rest.
/// `seq` is its place in the outing's log, which tells what came first among things logged in one minute.
struct Beat {time:SimTime,seq:usize,told:String,fight:Option<String>,weight:u16}

/// The `limit` beats that weighed most, kept fights first, back in the order they happened. Beats of one minute
/// stay in the order the log has them, not the order their weight picked them: a fight won, a fight lost and a
/// death logged in one minute are told in that order.
fn heaviest_in_order(mut beats:Vec<Beat>,limit:usize)->Vec<Beat> {
    beats.sort_by_key(|beat|(beat.fight.is_none(),std::cmp::Reverse(beat.weight),beat.time));
    beats.truncate(limit);
    beats.sort_by_key(|beat|(beat.time,beat.seq));
    beats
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

#[cfg(test)]
mod tests {
    use super::*;
    fn beat(seq:usize,told:&str,kept:bool,weight:u16)->Beat {Beat {time:SimTime(26785),seq,told:told.into(),fight:kept.then(||"link".into()),weight}}
    #[test]
    fn beats_of_one_minute_are_told_in_the_order_they_were_logged() {
        // A win with no kept sheet, a loss with one, and the death, all logged in one minute: the weight picks the loss first.
        let told:Vec<String>=heaviest_in_order(vec![beat(0,"won",false,100),beat(1,"lost",true,100),beat(2,"died",false,40)],3).into_iter().map(|beat|beat.told).collect();
        assert_eq!(told,["won","lost","died"]);
    }
}
