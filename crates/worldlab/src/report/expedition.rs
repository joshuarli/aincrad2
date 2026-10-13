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
use a2_base::ids::{EventId,ExpeditionId,FightId,LocationId,PlayerId};

use a2_sim::bridge::FightResult;
use a2_sim::expedition::{Band,Ending,Expedition,Mark};
use super::sheets::{Ctx,Entry,Ref};
use super::skeleton::{Column,Skeleton};
use super::works::{col,plural};
use super::{escape,grouped,proper_name};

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
/// The most stops a raid's story is told in, and the most things it tells beside the call.
const STOPS:usize=4;
const RAID_BEATS:usize=4;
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
    pub(super) fn expedition_verdict(&self,expedition:&Expedition)->Option<Verdict> {self.outings.judged(expedition).map(|judged|judged.verdict)}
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

    /// The first stop of a raid's story: when it was called to gather and what it knew of the boss going in, as a
    /// label with the time and the sentence under it.
    fn raid_first_stop(&self,expedition:&Expedition)->Option<(String,String)> {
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
                let commitment=&world.standing.commitments[call.index()];
                let start=commitment.window.start;
                (format!("{:02}:{:02} · called",start.minute_of_day()/60,start.minute_of_day()%60),
                    format!("{} called it, on day {}. It went in {knew}.",self.mention(Ref::Player(commitment.created_by)),announced.time.day()))
            },
            None=>("set out".to_owned(),format!("It went in {knew}.")),
        })
    }
    /// A link to a thing's sheet in the color of what it is and no other: the way a row names a battle or a march whose outcome
    /// is in its words. None where the tab gives the thing no sheet.
    pub(super) fn plain_link(&self,target:Ref,kind:&str,label:&str)->Option<String> {
        if !self.has_sheet(target) {return None;}
        Some(self.assets.render_inline("mention.html",&[("class","ref"),("key",&self.key(target)),("kind",kind),("attrs",""),("label",label)]))
    }
    /// A fight's sheet as a plain link, where the run kept one the tab gives a sheet.
    pub(super) fn battle_link(&self,fight:FightId,label:&str)->Option<String> {self.plain_link(Ref::Fight(fight),"battle",label)}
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
            let (told,fight,weight,place,short,row)=match *line {
                Line::Fight {fight,place,monster,count,boss,result,harm,remedies,xp,col:won,..}=>{
                    let met=match boss {Some(boss)=>self.mention(Ref::Boss(boss)),None=>format!("{} ×{count}",self.mention(Ref::Monster(monster)))};
                    let how=self.fight_how(result);
                    let mut came=vec![self.say_plain("expedition-log-hp",&[("{hp}",grouped(u64::from(harm)))])];
                    if remedies>0 {came.push(self.say_counted("sheet-cost-remedies",remedies,&[]));}
                    // What a march took is the sheet's own figure, so a stop tells only what the fight cost.
                    let cost=came.join(", ");
                    if xp>0 {came.push(self.say_plain("board-xp",&[("{xp}",grouped(u64::from(xp)))]));}
                    if won>0 {came.push(col(i64::from(won)));}
                    // A fight the run kept ends in what opens it.
                    let kept=saved.world.fights.binary_search_by_key(&fight,|kept|kept.id).is_ok();
                    let outcome=super::fight::result_name(result).1;
                    let mut short=match (boss,result) {
                        (Some(boss),FightResult::Won)=>format!("{} fell: {cost}.",self.mention(Ref::Boss(boss))),
                        _=>format!("Met {met} and {}: {cost}.",self.outcome(&how,outcome)),
                    };
                    if let Some(link)=self.battle_link(fight,"The battle") {short.push(' ');short.push_str(&link);}
                    let figures=self.outcome(&how,outcome)+&format!(" · {}",self.say_plain("expedition-log-hp",&[("{hp}",grouped(u64::from(harm)))]))+&if remedies>0 {format!(" · {}",self.say_counted("sheet-cost-remedies",remedies,&[]))} else {String::new()};
                    let row=FightRow {met,figures,battle:self.battle_link(fight,"battle")};
                    (self.say_plain("expedition-log-fought",&[("{met}",row.met.clone()),("{place}",self.mention(Ref::Location(place))),("{how}",how),("{came}",came.join(", "))]),kept.then(||self.mention(Ref::Fight(fight))),FIGHT_WEIGHT,Some(place),Some(short),Some(row))
                },
                // An arrival is told of whoever arrived: all of them, unless the group had parted.
                Line::Event {mark:mark @ (Mark::Came|Mark::Reached),event,..}=>{
                    let who=if event.actors.len()+expedition.lost.len()>=went {None} else {Some(self.people(&event.actors))};
                    let came=match (content.locations[event.location.index()].safe,who.is_some()) {(true,false)=>"expedition-arrive-home",(true,true)=>"expedition-arrive-home-who",(false,false)=>"expedition-arrive",(false,true)=>"expedition-arrive-who"};
                    (self.say_plain(came,&[("{who}",who.unwrap_or_default()),("{place}",self.mention(Ref::Location(event.location))),("{note}",if mark==Mark::Reached {self.say_plain("expedition-arrive-first",&[])} else {String::new()})]),None,1,Some(event.location),None,None)
                },
                Line::Event {event,..}=>(self.told_event(event),None,content.chronicle_kinds[event.kind.index()].significance.max(2).saturating_add(if event.item.is_some() {ITEM_WEIGHT} else {0}),Some(event.location),None,None),
            };
            let this=match *line {Line::Event {mark,time,..}=>Some((time,mark)),Line::Fight {..}=>None};
            // Each death is its own line: a count after one name would hide who else died.
            if this.is_some_and(|(_,mark)|mark!=Mark::Death)&&this==last {
                // What happened to several at once weighs less than what happened to one.
                let last=beats.last_mut().expect("a run has a first beat");
                last.1+=1;
                if last.1==2 {last.0.weight/=2;}
            } else {
                beats.push((Beat {time:line.time(),seq:beats.len(),told,fight,weight,place,short,row},1));
            }
            last=this;
        }
        let beats:Vec<Beat>=beats.into_iter().map(|(beat,count)|if count>1 {Beat {told:self.say_html("outing-log-repeat",&[("{what}",beat.told.trim_end_matches('.').to_owned()),("{count}",count.to_string())])+".",..beat} } else {beat}).collect();
        // Fights the run kept no sheet of that read alike on one day at one place are one line that says how often: it is the same
        // words over again otherwise.
        let mut folded:Vec<(Beat,u32)>=Vec::new();
        for beat in beats {
            let alike=beat.row.as_ref().filter(|row|row.battle.is_none());
            let same=alike.and_then(|row|folded.iter().position(|(held,_)|held.place==beat.place&&held.time.day()==beat.time.day()&&held.row.as_ref().is_some_and(|other|other.battle.is_none()&&other.met==row.met&&other.figures==row.figures)));
            match same {Some(at)=>folded[at].1+=1,None=>folded.push((beat,1))}
        }
        folded.into_iter().map(|(beat,times)| {
            if times==1 {return beat;}
            let often=if times==2 {"twice".to_owned()} else {format!("{times} times")};
            let said=|told:&str|format!("{}, {often}.",told.trim_end_matches('.'));
            Beat {told:said(&beat.told),short:beat.short.as_deref().map(said),row:beat.row.map(|row|FightRow {figures:format!("{} · {often}",row.figures),..row}),..beat}
        }).collect()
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
        let solo=went.len()<=1;
        // The lede: the one tag that says how it ended, then the march it was (a raid) or where it got to.
        let said=match expedition.raid() {
            Some((raid,_))=>self.raid_march_said(raid),
            None=>{
                let fights=expedition.tally.fights();
                let mut said=format!("Set out from {} and got as far as {}",self.mention(Ref::Location(expedition.origin)),self.place_with_depth(expedition));
                said.push_str(&if fights==0 {", without a fight".to_owned()} else {format!(", {} {} in",a2_base::prose::number_word(fights as usize),if fights==1 {"fight"} else {"fights"})});
                // Why it turned back, where the telling gives a reason, is the one clause the tag does not say.
                if let Some((_,why))=ended.split_once(", after ") {said.push_str(&format!(", after {why}"));}
                said.push('.');
                said
            },
        };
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
        let lede=self.assets.render("expedition-sheet.html",context! {view=>"lede",ending=>tag,tone,said=>html(said)});
        let mut sheet=Skeleton::new(lede).highlight(if expedition.open() {"Out so far"} else {"Out for"},scales::duration(until.0-expedition.started.0));
        // What it took, or that it took nothing: a figure the reader looks for either way.
        sheet=sheet.highlight("Takings",self.assets.render("expedition-sheet.html",context! {view=>"takings",nothing=>tally.xp==0&&tally.col==0,xp=>grouped(u64::from(tally.xp)),col=>col(i64::from(tally.col))}));
        // What happened, in the order it did, and what came after it.
        let mut beats=self.expedition_beats(expedition,&lines);
        for event in self.after_the_outing(expedition) {
            beats.push(Beat {time:event.time,seq:usize::MAX,told:self.told_event(event),fight:None,weight:content.chronicle_kinds[event.kind.index()].significance.max(2),place:Some(event.location),short:None,row:None});
        }
        let raid=expedition.raid().is_some();
        // The way through the ground it reached, where the record keeps a path: a raid is told by its stops instead.
        if !raid {
            let fought:Vec<LocationId>=lines.iter().filter_map(|line|match line {Line::Fight {place,..}=>Some(*place),_=>None}).collect();
            let fell:Vec<LocationId>=expedition.lost.iter().filter_map(|dead|match world.players[dead.index()].life {a2_sim::state::Life::Dead {event,..}=>Some(world.chronicle[event.index()].location),_=>None}).collect();
            if let Some(way) = self.outing_way(expedition,&fought,&fell) {sheet=sheet.section("way","",None,way);}
        }
        // Who went, and how each came out of it. A raid is told by the call they answered.
        let caller=self.raid_caller(expedition);
        // Whoever called or led it first, then the rest as they went.
        let mut order=went.clone();
        order.sort_by_key(|member|*member!=caller.unwrap_or(expedition.leader));
        let nerve_of=|member:&PlayerId|expedition.nerve.iter().find(|nerve|nerve.player==*member);
        // A gauge that is empty for everyone says nothing.
        let gauged=!solo&&expedition.nerve.iter().filter(|nerve|went.contains(&nerve.player)).any(|nerve|nerve.entered>0||nerve.after>0);
        let people:Vec<Value>=order.iter().map(|member| {
            let mut said=Vec::new();
            if caller==Some(*member) {said.push("called it".to_owned());} else if caller.is_none()&&expedition.leader==*member&&went.len()>1 {said.push("led it".to_owned());}
            if last_blow==Some(*member) {said.push("struck the last blow".to_owned());}
            let fell=expedition.lost.contains(member);
            // Nerve from setting out to the end: two gauges and an arrow. Someone who fell has no gauge at all, only where it stood going in.
            let nerve=nerve_of(member).filter(|_|gauged).map(|nerve|{
                let (before,after)=(i64::from(nerve.entered.min(100)),i64::from(nerve.after.min(100)));
                if fell {context! {fell=>true,said=>format!("{before} of 100 going in")}}
                else {context! {fell=>false,before,after,before_share=>before*10,after_share=>after*10,said=>format!("{after} of 100")}}
            });
            context! {name=>html(self.mention(Ref::Player(*member))),detail=>said.join(" · "),nerve}
        }).collect();
        // A person alone, with nothing said of them, is the title: no list.
        let lead=match (raid,gauged) {(true,true)=>"Who answered the call, and their nerve from setting out to the end",(true,false)=>"Who answered the call",(false,true)=>"Who went, and their nerve from setting out to the end",(false,false)=>"Who went"};
        let listed=people.len()>1||order.iter().any(|member|caller==Some(*member)||last_blow==Some(*member));
        if raid {
            // A raid is a short run of stops, each with the time and the place and what happened there.
            let stops=self.outing_stops(expedition,beats);
            sheet=sheet.section("happened","",None,self.assets.render("expedition-sheet.html",context! {view=>"stops",stops}));
            if listed {sheet=sheet.section("people",lead,None,self.assets.render("expedition-sheet.html",context! {view=>"people",rows=>people}));}
        } else if solo {
            // One who went alone is told by how it came to this: what weighed on them in the days before, then the outing's own end.
            let left:Vec<String>=expedition.lost.iter().take(2).filter_map(|dead|self.run().cards.get(dead)).flat_map(|card|[card.cost.clone(),card.mourned.clone().or_else(||card.grief.clone())]).flatten().map(|line|super::rich(self,&line)).collect();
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
            let mut came:Vec<Beat>=prior.into_iter().map(|event|Beat {time:event.time,seq:usize::MAX,told:self.told_event(event),fight:None,weight:u16::MAX,place:None,short:None,row:None}).collect();
            let room=SOLO_ROWS.saturating_sub(came.len()).max(beats.iter().filter(|beat|beat.fight.is_some()).count());
            came.extend(heaviest_in_order(beats,room));
            came.sort_by_key(|beat|(beat.time,beat.seq));
            let rows:Vec<Value>=came.into_iter().map(|beat|{
                let when=format!("Day {} ·",beat.time.day());
                match beat.row {
                    Some(row)=>context! {told=>html(row.met),right=>html(match row.battle {Some(link)=>format!("{} · {link}",row.figures),None=>row.figures}),when},
                    None=>context! {told=>html(beat.told),right=>"",when},
                }
            }).collect();
            // Two lists of unequal weight stand side by side, the story the wider; one alone has the sheet's width.
            let story=(!rows.is_empty()).then(||self.assets.render("expedition-sheet.html",context! {view=>"came",rows}));
            let behind=(!left.is_empty()).then(||self.assets.render("expedition-sheet.html",context! {view=>"left",rows=>left.into_iter().map(|told|context! {told=>html(told)}).collect::<Vec<_>>()}));
            sheet=match (story,behind) {
                (Some(story),Some(behind))=>sheet.section_in(Column::Left,"came","How it came to this",None,story).section_in(Column::Right,"left","Left behind",None,behind),
                (Some(story),None)=>sheet.section("came","How it came to this",None,story),
                (None,Some(behind))=>sheet.section("left","Left behind",None,behind),
                (None,None)=>sheet,
            };
        } else {
            if listed {sheet=sheet.section("people",lead,None,self.assets.render("expedition-sheet.html",context! {view=>"people",rows=>people}));}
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
        // The names in the title are links, each marked as it is everywhere: who it was, and where it went or what it went for.
        let refs=match expedition.company {
            Band::Raid {boss,..}=>vec![self.key(Ref::Boss(boss))],
            _=>vec![self.key(Ref::Player(expedition.leader)),self.key(Ref::Location(expedition.deepest))],
        };
        let tip=format!("{}\n{}\n{}",self.say_counted("knowledge-persons",went.len(),&[]),self.say_counted("places-fights",expedition.tally.fights(),&[]),ended);
        Entry {kind:"expedition",eyebrow,title,tip,body,attrs:format!("{}{}{}",self.data("size","wide"),self.data("result",self.expedition_result(id)),self.data("title-refs",refs.join(" ")))}
    }
    /// A raid's march as the words that follow its tag: the march it was, linked to its company, and how that march came out.
    fn raid_march_said(&self,raid:a2_base::ids::RaidId)->String {
        let Some(company)=self.groups().raids.iter().find(|company|company.raid==raid) else {return self.mention(Ref::Raid(raid));};
        let (before,after)=self.raid_name_parts(company);
        let head=before.strip_suffix(" on ").unwrap_or(&before);
        format!("{}{}.",self.plain_link(Ref::Raid(raid),"group",head).unwrap_or_else(||escape(head)),escape(&after))
    }
    /// The stops of a raid's story: the call first, then what weighed most of what happened, those of one minute and one place
    /// together under the time and the place's name. Never more than four stops: the lightest beats go first.
    fn outing_stops(&self,expedition:&Expedition,beats:Vec<Beat>)->Vec<Value> {
        let mut kept=heaviest_in_order(beats,RAID_BEATS);
        let group=|kept:&[Beat]|{let mut stops:Vec<(SimTime,Option<LocationId>)>=Vec::new();for beat in kept {let key=(beat.time,beat.place);if stops.last()!=Some(&key) {stops.push(key);}}stops};
        while group(&kept).len()>STOPS {
            let lightest=(0..kept.len()).min_by_key(|at|(kept[*at].weight,std::cmp::Reverse(*at))).expect("a march has beats");
            kept.remove(lightest);
        }
        let mut stops=Vec::<Value>::new();
        if let Some((label,said))=self.raid_first_stop(expedition) {stops.push(context! {at=>html(escape(&label)),said=>vec![html(said)]});}
        let mut at=0;
        while at<kept.len() {
            let (time,place)=(kept[at].time,kept[at].place);
            let mut said=Vec::<Value>::new();
            while at<kept.len()&&kept[at].time==time&&kept[at].place==place {
                let beat=&kept[at];
                let line=beat.short.clone().unwrap_or_else(||beat.told.clone());
                said.push(html(line));
                at+=1;
            }
            let clock=self.when_on(time,expedition.started);
            let label=match place {Some(place)=>format!("{} · {}",escape(&clock),self.mention(Ref::Location(place))),None=>escape(&clock)};
            stops.push(context! {at=>html(label),said});
        }
        stops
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
struct Beat {time:SimTime,seq:usize,told:String,fight:Option<String>,weight:u16,
    /// Where it happened, and a fight's short telling for the stops of a march and its figures for the rows of a lone outing.
    place:Option<LocationId>,short:Option<String>,row:Option<FightRow>}

/// A fight as a row of a lone outing: what was met, how it came out and what it cost, and the link that opens it where the run kept it.
#[derive(Clone)]
struct FightRow {met:String,figures:String,battle:Option<String>}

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
    fn beat(seq:usize,told:&str,kept:bool,weight:u16)->Beat {Beat {time:SimTime(26785),seq,told:told.into(),fight:kept.then(||"link".into()),weight,place:None,short:None,row:None}}
    #[test]
    fn beats_of_one_minute_are_told_in_the_order_they_were_logged() {
        // A win with no kept sheet, a loss with one, and the death, all logged in one minute: the weight picks the loss first.
        let told:Vec<String>=heaviest_in_order(vec![beat(0,"won",false,100),beat(1,"lost",true,100),beat(2,"died",false,40)],3).into_iter().map(|beat|beat.told).collect();
        assert_eq!(told,["won","lost","died"]);
    }
}
