//! Who knew whom: on a person's sheet the people who mattered to them, a small drawing
//! of those ties, and the groups they were of; and a sheet for every company that kept
//! hunting together, every household and every raid's company. `a2_analysis::ties`
//! weighs and gathers; this words it and draws it.
use std::fmt::Write;
use a2_analysis::expeditions::{self,Line};
use a2_analysis::ties::{self,Bond,Company,Ended,Household,Leaving,RaidCompany,RaidOutcome,Sort,Tie,Ties};
use a2_base::ids::{DwellingId,EventId,FightId,LocationId,PlayerId,RaidId};
use a2_base::SimTime;
use a2_content::runtime::{ChronicleName,ScaleName};
use a2_sim::bridge::FightResult;
use a2_sim::state::Life;
use super::sheets::{Ctx,Entry,Facts,Ref};
use super::works::plural;
use super::{escape,proper_name};

/// How many of the people who mattered a sheet tells in words, and how many it draws.
const TOLD:usize=6;
const DRAWN:usize=12;
/// How many things that passed a row tells of one tie.
const PASSED:usize=3;
/// How many stays a household's sheet tells one by one.
const STAYS_TOLD:usize=24;
/// How many of each sort of group a tab lists.
const LISTED:usize=6;
/// Twelve places round a drawing's middle, clockwise from the top, as thousandths of the radius.
const ROUND:[(i64,i64);DRAWN]=[(0,-1000),(500,-866),(866,-500),(1000,0),(866,500),(500,866),(0,1000),(-500,866),(-866,500),(-1000,0),(-866,-500),(-500,-866)];

/// The groups of one history, gathered once.
pub(super) struct Groups {pub(super) companies:Vec<Company>,pub(super) households:Vec<Household>,pub(super) raids:Vec<RaidCompany>}

/// A dungeon battle as much as the saved outing log or retained fight record can tell.
struct RaidBattle {
    id:FightId,time:SimTime,place:LocationId,enemy:Ref,count:u16,result:FightResult,
    harm:Option<u32>,remedies:Option<u16>,xp:u32,col:u32,
}

fn sort_name(sort:Sort)->&'static str {match sort {Sort::Warm=>"warm",Sort::Party=>"party",Sort::House=>"home",Sort::Trade=>"trade",Sort::Harm=>"harm",Sort::Loss=>"loss"}}
fn sort_said(sort:Sort)->&'static str {
    match sort {Sort::Warm=>"friendship, care and company",Sort::Party=>"hunting in one party",Sort::House=>"a shared home",Sort::Trade=>"trade and promises kept",Sort::Harm=>"harm: left behind, turned away, faith broken, misled",Sort::Loss=>"loss: mourning and what the dead left"}
}
/// What passed, in the words of the one whose tie it is; the row has already named the other.
fn bond_words(bond:Bond)->&'static str {
    match bond {
        Bond::Befriended=>"became friends",Bond::HuntedWith=>"hunted in one party",
        Bond::SavedBy=>"was saved by them",Bond::Saved=>"saved them",
        Bond::LeftBehindBy=>"was left on the ground when they ran",Bond::LeftBehind=>"ran and left them on the ground",
        Bond::Traded=>"traded fairly",Bond::SoldKnowledgeTo=>"sold them knowledge",Bond::BoughtKnowledgeFrom=>"bought knowledge from them",
        Bond::KeptWordTo=>"kept their word to them",Bond::WordKeptBy=>"had their word kept",
        Bond::BrokeWordTo=>"broke faith with them",Bond::WordBrokenBy=>"had faith broken by them",
        Bond::TurnedAway=>"turned them away",Bond::TurnedAwayBy=>"was turned away by them",
        Bond::MovedInWith=>"moved in with them",Bond::JoinedBy=>"was joined at home by them",Bond::MovedOutOn=>"moved out on them",Bond::LeftBy=>"was left at home by them",
        Bond::Mourned=>"mourned them",Bond::MournedBy=>"was mourned by them",
        Bond::Tended=>"tended their wounds",Bond::TendedBy=>"was tended by them",
        Bond::MisledBy=>"was told something false by them",Bond::Misled=>"told them something false",
        Bond::KeptCompany=>"kept company: an outing, a feast or a bout",
        Bond::Taught=>"taught them a recipe",Bond::TaughtBy=>"was taught a recipe by them",
        Bond::NamedHeir=>"named them heir",Bond::NamedHeirBy=>"was named their heir",
        Bond::InheritedFrom=>"was left their home",Bond::LeftTo=>"left them their home",
    }
}
fn times(count:u32)->String {match count {1=>String::new(),2=>" twice".into(),count=>format!(" {count} times")}}
/// What passed as a row says it: how often, and on which days. Becoming friends is said
/// once however many of the two recorded it.
fn passed_said(ctx:&Ctx,passed:&ties::Passed)->String {
    let often=if passed.bond==Bond::Befriended {String::new()} else {times(passed.count)};
    format!("{}{often}, {}",bond_words(passed.bond),days(ctx.day_of(passed.first),ctx.day_of(passed.last)))
}
fn days(from:u32,to:u32)->String {if from==to {format!("day {from}")} else {format!("days {from}–{to}")}}

impl Ref {
    /// The company a roster is, by the first hunt it made together.
    pub(super) fn company(company:&Company)->Self {Self::Company(company.hunts[0])}
}

impl<'a> Ctx<'a> {
    pub(super) fn ties(&self)->&Ties {self.ties.get_or_init(||Ties::new(&self.saved.world,&self.saved.content))}
    pub(super) fn groups(&self)->&Groups {
        self.groups.get_or_init(||{let (world,content)=(&self.saved.world,&self.saved.content);Groups {companies:ties::companies(world,content),households:ties::households(world,content),raids:ties::raids(world,content)}})
    }
    fn day_of(&self,event:EventId)->u32 {self.saved.world.chronicle[event.index()].time.day()}
    /// Everyone named, as links, in a sentence's list.
    pub(super) fn people(&self,who:&[PlayerId])->String {
        let named:Vec<String>=who.iter().map(|id|self.mention(Ref::Player(*id))).collect();
        match named.as_slice() {[]=>"nobody".into(),[one]=>one.clone(),[first,second]=>format!("{first} and {second}"),_=>format!("{} and {}",named[..named.len()-1].join(", "),named[named.len()-1])}
    }
    /// A roster under the names of its first two and how many more there are.
    fn roster_label(&self,members:&[PlayerId])->String {
        let name=|id:&PlayerId|self.label(Ref::Player(*id));
        match members {[one]=>name(one),[first,second]=>format!("{} and {}",name(first),name(second)),[first,second,third]=>format!("{}, {} and {}",name(first),name(second),name(third)),[first,second,rest @ ..]=>format!("{}, {} and {} more",name(first),name(second),rest.len()),[]=>"nobody".into()}
    }
    fn company(&self,first_hunt:EventId)->&Company {self.groups().companies.iter().find(|company|company.hunts[0]==first_hunt).expect("a mentioned company is one of the history's")}
    fn household(&self,dwelling:DwellingId)->&Household {self.groups().households.iter().find(|home|home.dwelling==dwelling).expect("a mentioned household is one of the history's")}
    fn raid(&self,raid:RaidId)->&RaidCompany {self.groups().raids.iter().find(|company|company.raid==raid).expect("a mentioned raid is one of the history's")}
    pub(super) fn group_label(&self,target:Ref)->String {
        match target {
            Ref::Company(hunt)=>self.roster_label(&self.company(hunt).members),
            Ref::Household(dwelling)=>proper_name(&self.saved.content.dwellings[dwelling.index()].name),
            Ref::Raid(raid)=>{let company=self.raid(raid);format!("The day {} raid on {}",company.formed.day(),self.label(Ref::Boss(company.boss)))},
            _=>unreachable!("only a group has a group's name"),
        }
    }

    /// How one person stands toward another now, in the scales' words.
    fn standing_said(&self,from:PlayerId,standing:Option<&ties::Standing>,other:PlayerId)->String {
        let Some(standing)=standing else {return "no longer kept in mind".into();};
        let (me,them)=(self.label(Ref::Player(from)),self.label(Ref::Player(other)));
        let read=|scale:ScaleName,value:i32,what:&str|self.reading(self.scale(scale).read(value),&format!("{me}'s {what} toward {them}"));
        format!("warmth {} · trust {} · respect {} · last met day {}",read(ScaleName::Warmth,standing.affinity,"warmth"),read(ScaleName::Trust,standing.trust,"trust"),read(ScaleName::Respect,standing.respect,"respect"),standing.last_contact)
    }

    /// The ties as a drawing: the person in the middle, those who mattered round them in
    /// order from the top, each joined by a line whose weight is the tie's and whose
    /// colour and stroke are its sort.
    fn ego(&self,id:PlayerId,mattered:&[Tie])->String {
        let (width,height,cx,cy,rx,ry)=(470i64,236i64,235i64,118i64,138i64,88i64);
        let drawn=&mattered[..mattered.len().min(DRAWN)];
        let heaviest=drawn.first().map_or(1,|tie|tie.weight).max(1);
        let world=&self.saved.world;
        let mut lines=String::new();let mut nodes=String::new();let mut sorts=Vec::new();
        for (index,tie) in drawn.iter().enumerate() {
            let (ux,uy)=ROUND[index*DRAWN/drawn.len()];
            let (x,y)=(cx+ux*rx/1000,cy+uy*ry/1000);
            let sort=tie.sort();if !sorts.contains(&sort) {sorts.push(sort);}
            let weight=if tie.weight*3>=heaviest*2 {"heavy"} else if tie.weight*3>=heaviest {"middling"} else {"light"};
            write!(lines,"<path class=\"ego-tie\" data-sort=\"{}\" data-weight=\"{weight}\" d=\"M{cx} {cy}L{x} {y}\"/>",sort_name(sort)).expect("string write");
            let (anchor,tx,ty)=if ux>300 {("start",x+9,y+3)} else if ux< -300 {("end",x-9,y+3)} else if uy<0 {("middle",x,y-9)} else {("middle",x,y+16)};
            let key=self.key(Ref::Player(tie.other));
            let gone=if world.players[tie.other.index()].is_alive() {""} else {" data-gone"};
            write!(nodes,"<a class=\"ego-node\" data-ref=\"{key}\" data-kind=\"player\"{gone}><circle cx=\"{x}\" cy=\"{y}\" r=\"5\"/><text x=\"{tx}\" y=\"{ty}\" text-anchor=\"{anchor}\">{}</text></a>",escape(&self.label(Ref::Player(tie.other)))).expect("string write");
        }
        sorts.sort();
        let legend:String=sorts.iter().map(|sort|format!("<li data-sort=\"{}\"><i aria-hidden=\"true\"></i>{}</li>",sort_name(*sort),sort_said(*sort))).collect();
        let said=format!("{} and the {} who mattered most to them",self.label(Ref::Player(id)),plural(i64::try_from(drawn.len()).expect("ties fit"),"person","people"));
        format!("<figure class=\"ego\"><svg class=\"tl-plot\" viewBox=\"0 0 {width} {height}\" role=\"img\" aria-label=\"{}\">{lines}<circle class=\"ego-self\" cx=\"{cx}\" cy=\"{cy}\" r=\"7\"/>{nodes}</svg><figcaption><ul class=\"ego-legend\">{legend}</ul><p class=\"note\">A line's weight is the tie's and its colour the sort of its weightiest part. A hollow dot has died.</p></figcaption></figure>",escape(&said))
    }

    /// The people who mattered to someone, as a block of their sheet: the drawing, a row
    /// for each of the weightiest ties, and the groups they were of.
    pub(super) fn ties_of(&self,id:PlayerId)->String {
        let saved=self.saved;let world=&saved.world;
        let mattered=self.ties().of(world,id);
        let mut out=String::new();
        if !mattered.is_empty() {
            let standings=ties::standings(world,id);
            write!(out,"<h3>Relationships</h3>{}<ol class=\"ties\">",self.ego(id,&mattered)).expect("string write");
            for tie in mattered.iter().take(TOLD) {
                let standing=standings.iter().find(|(to,_)|*to==tie.other).map(|(_,standing)|standing);
                let mut tags=Vec::new();
                if standing.is_some_and(|standing|standing.friend) {tags.push("friend".to_owned());}
                match (tie.outlived,&world.players[tie.other.index()].life) {
                    (Some(at),_)=>tags.push(format!("outlived: they died day {}",at.day())),
                    (None,Life::Dead {at,..})=>tags.push(format!("died day {}",at.day())),
                    _=>{},
                }
                if tie.talked>0 {tags.push(format!("talked {}",plural(i64::from(tie.talked),"time","times")));}
                let passed=tie.passed.iter().take(PASSED).map(|passed|passed_said(self,passed)).collect::<Vec<_>>().join("; ");
                let more=tie.passed.len().saturating_sub(PASSED);
                // What made the tie opens where the page has a sheet for it: the kept fights and notable works among its events.
                let evidence:Vec<EventId>=tie.passed.iter().take(PASSED).flat_map(|passed|[passed.first,passed.last]).collect();
                let mut chips=self.work_chips(&evidence);
                for fight in tie.fights.iter().take(2) {chips.push_str(&self.mention(Ref::Fight(*fight)));}
                write!(out,"<li><div class=\"tie-who\">{}<small>{}</small></div><p class=\"tie-now\">{}</p><p class=\"tie-passed\">{}{}.</p>{}</li>",self.mention(Ref::Player(tie.other)),tags.join(" · "),self.standing_said(id,standing,tie.other),super::works::capital(&passed),if more>0 {format!("; and {more} more")} else {String::new()},if chips.is_empty() {String::new()} else {format!("<span class=\"fights\">{chips}</span>")}).expect("string write");
            }
            out.push_str("</ol>");
            if mattered.len()>TOLD {write!(out,"<p class=\"note\">And {} more; the drawing shows the first {}.</p>",mattered.len()-TOLD,mattered.len().min(DRAWN)).expect("string write");}
        }
        // The groups they were of, each a link to its own sheet.
        let groups=self.groups();let mut of=Facts::default();
        let companies:Vec<String>=groups.companies.iter().filter(|company|company.members.contains(&id)).map(|company|format!("{} <span class=\"meta\">({} hunts)</span>",self.mention(Ref::company(company)),company.hunts.len())).collect();
        if !companies.is_empty() {of=of.add("Hunted with",companies.join("<br>"));}
        let homes:Vec<String>=groups.households.iter().filter(|home|home.tenancies.iter().any(|tenancy|tenancy.who==id)).map(|home|self.mention(Ref::Household(home.dwelling))).collect();
        if !homes.is_empty() {of=of.add("Lived at",homes.join(" · "));}
        let raids:Vec<String>=groups.raids.iter().filter(|company|company.mustered.contains(&id)).map(|company|self.mention(Ref::Raid(company.raid))).collect();
        if !raids.is_empty() {of=of.add("Mustered for",raids.join(" · "));}
        if !(companies.is_empty()&&homes.is_empty()&&raids.is_empty()) {
            if mattered.is_empty() {out.push_str("<h3>Groups</h3>");}
            out.push_str(&of.html("wide"));
        }
        out
    }

    fn ended_said(&self,company:&Company)->String {
        match company.ended {
            Ended::Together=>format!("They are one party {}.",self.moment.when()),
            Ended::Died {who,at}=>format!("{} died on day {}; the roster did not hunt again.",self.mention(Ref::Player(who)),at.day()),
            Ended::Left {who,at,..}=>format!("{} walked away from the party on day {}; the roster did not hunt again.",self.mention(Ref::Player(who)),at.day()),
            Ended::Apart=>format!("Nobody died and nobody is recorded walking away: they have not hunted together since day {}.",company.last.day()),
        }
    }
    pub(super) fn company_sheet(&self,first_hunt:EventId)->Entry {
        let company=self.company(first_hunt);let saved=self.saved;
        let span=days(company.first.day(),company.last.day());
        let tip=format!("{} hunts together, {span} · {} fights won",company.hunts.len(),company.wins);
        let mut body=format!("<p class=\"lede\">{} hunted in one party {}, {span}, and won {} between them.</p>",self.people(&company.members),plural(i64::try_from(company.hunts.len()).expect("hunts fit"),"time","times"),plural(i64::from(company.wins),"fight","fights"));
        let state=|id:&PlayerId|{let player=&saved.world.players[id.index()];format!("{} <span class=\"meta\">{}</span>",self.mention(Ref::Player(*id)),match player.life {Life::Alive=>format!("level {}",player.body.level),Life::Dead {at,..}=>format!("died day {}",at.day())})};
        let mut facts=Facts::default().add("Who",company.members.iter().map(state).collect::<Vec<_>>().join("<br>"))
            .add("Where",company.grounds.iter().map(|(place,count)|format!("{} ×{count}",self.mention(Ref::Location(*place)))).collect::<Vec<_>>().join(" · "))
            .add("How it ended",self.ended_said(company));
        // The same people in other rosters: a company that took one more on, or went on without one.
        let near:Vec<String>=self.groups().companies.iter().filter(|other|other.hunts[0]!=first_hunt&&other.members.iter().filter(|member|company.members.contains(member)).count()>=2).map(|other|format!("{} <span class=\"meta\">({} hunts, {})</span>",self.mention(Ref::company(other)),other.hunts.len(),days(other.first.day(),other.last.day()))).collect();
        if !near.is_empty() {facts=facts.add("Rosters that share two of them",near.join("<br>"));}
        body.push_str(&facts.html("wide"));
        let chips:String=company.fights.iter().map(|fight|self.mention(Ref::Fight(*fight))).collect();
        if !chips.is_empty() {write!(body,"<h3>Kept fights of exactly these people</h3><p class=\"fights\">{chips}</p>").expect("string write");}
        Entry {kind:"group",eyebrow:"Hunting party".into(),title:self.roster_label(&company.members),tip,body,attrs:String::new()}
    }

    pub(super) fn household_sheet(&self,dwelling:DwellingId)->Entry {
        let home=self.household(dwelling);let saved=self.saved;let def=&saved.content.dwellings[dwelling.index()];
        let living=home.living();let people=home.people();
        let tip=format!("{} have lived here, {} at once at the most · {} {}",people,home.most,living.len(),if living.len()==1 {"lives here"} else {"live here"});
        let mut body=format!("<p class=\"lede\">A home in {} that {} have lived in, {} at once at the most. {} {} {}.</p>",self.mention(Ref::Location(def.location)),plural(i64::try_from(people).expect("tenants fit"),"person","people"),home.most,living.len(),if living.len()==1 {"lives here"} else {"live here"},self.moment.when());
        let mut facts=Facts::default().add("Beds",def.beds);
        if let Some(rent)=def.rent_weekly {facts=facts.add("Rent",format!("{rent} {} a week",self.mention(super::codex::Word::Col)));}
        body.push_str(&facts.html(""));
        if !living.is_empty() {body.push_str(&Facts::default().add("Living here",living.iter().map(|id|self.mention(Ref::Player(*id))).collect::<Vec<_>>().join(" · ")).html("wide"));}
        // A dormitory has had more stays than a sheet can tell: the longest are told, in the order they began.
        let mut told:Vec<&ties::Tenancy>=home.tenancies.iter().collect();
        let length=|tenancy:&ties::Tenancy|tenancy.to.map_or(saved.world.time,|(at,_)|at).0-tenancy.from.0;
        if told.len()>STAYS_TOLD {told.sort_by_key(|tenancy|(std::cmp::Reverse(length(tenancy)),tenancy.from,tenancy.who));told.truncate(STAYS_TOLD);told.sort_by_key(|tenancy|(tenancy.from,tenancy.who));}
        write!(body,"<h3>{}</h3><ol class=\"story\">",if told.len()<home.tenancies.len() {format!("The {} longest of {} stays",told.len(),home.tenancies.len())} else {"Everyone who lived here".to_owned()}).expect("string write");
        for tenancy in told {
            let (span,how)=match tenancy.to {
                None=>(format!("Day {} on",tenancy.from.day()),"lives here".to_owned()),
                Some((at,how))=>(capital_days(tenancy.from.day(),at.day()),match how {Leaving::MovedOut=>"moved out while others stayed".to_owned(),Leaving::PutOut=>"was put out with the rent unpaid".to_owned(),Leaving::Died=>"died".to_owned(),Leaving::GoneBy=>format!("gone by day {}: the day they left is not recorded",at.day())}),
            };
            write!(body,"<li><span class=\"day\">{span}</span>{} {how}.</li>",self.mention(Ref::Player(tenancy.who))).expect("string write");
        }
        body.push_str("</ol>");
        // What the chronicle tells of the home beyond who came and went.
        let told:Vec<&a2_sim::state::ChronicleEvent>=home.events.iter().map(|id|&saved.world.chronicle[id.index()]).filter(|event|!matches!(saved.content.runtime.chronicle_name(event.kind),Some(ChronicleName::HomeTaken|ChronicleName::HouseholdFormed|ChronicleName::HouseholdSplit))).collect();
        if !told.is_empty() {
            body.push_str("<h3>What happened here</h3><ol class=\"story\">");
            for event in told.iter().take(LISTED*2) {write!(body,"<li><span class=\"day\">Day {}</span>{}</li>",event.time.day(),self.told_event(event)).expect("string write");}
            body.push_str("</ol>");
            if told.len()>LISTED*2 {write!(body,"<p class=\"note\">And {} more of the same kinds.</p>",told.len()-LISTED*2).expect("string write");}
        }
        Entry {kind:"group",eyebrow:"Household".into(),title:proper_name(&def.name),tip,body,attrs:String::new()}
    }

    /// Every fight the raid's outings still identify, including those too small to have
    /// kept a complete combat record. The outing log keeps its outcome and receipt; a
    /// retained fight opens the full battle sheet.
    fn raid_battle_log(&self,company:&RaidCompany)->String {
        let world=&self.saved.world;
        let outings:Vec<_>=world.expeditions_of_raid(company.raid).collect();
        let outing_ids:Vec<_>=outings.iter().map(|expedition|expedition.id).collect();
        let mut battles=Vec::<RaidBattle>::new();
        let mut seen=Vec::<FightId>::new();
        for expedition in &outings {
            for line in expeditions::lines(world,&self.saved.content,expedition) {
                let Line::Fight {time,fight,place,monster,count,boss,result,harm,remedies,xp,col}=line else {continue;};
                if seen.contains(&fight) {continue;}
                seen.push(fight);
                battles.push(RaidBattle {id:fight,time,place,enemy:boss.map_or(Ref::Monster(monster),Ref::Boss),count,result,harm:Some(harm),remedies:Some(remedies),xp,col});
            }
        }
        // A retained battle still belongs in the raid account if its outing log was not
        // kept, or if the detail log filled before it reached that fight.
        for fight in world.fights.iter().filter(|fight|fight.raid==Some(company.raid)||fight.expedition.is_some_and(|id|outing_ids.contains(&id))) {
            if seen.contains(&fight.id) {continue;}
            seen.push(fight.id);
            let (xp,col)=fight.rewards.iter().fold((0u32,0u32),|(xp,col),reward|(xp+reward.xp,col+reward.col));
            battles.push(RaidBattle {id:fight.id,time:fight.time,place:fight.location,enemy:fight.boss.map_or(Ref::Monster(fight.monster),Ref::Boss),count:fight.count,result:fight.result,harm:None,remedies:None,xp,col});
        }
        battles.sort_by_key(|battle|(battle.time,battle.id));
        if battles.is_empty() {return String::new();}

        let mut out=String::from("<h3>Every battle</h3><ol class=\"story\" data-raid-battles>");
        for battle in &battles {
            let (_,result_key)=super::fight::result_name(battle.result);
            let result=match battle.result {FightResult::Won=>"won",FightResult::Fled=>"ran",FightResult::Defeated=>"lost",FightResult::Stalemate=>"broke off with nothing settled"};
            let enemy=match battle.enemy {
                Ref::Boss(id)=>self.mention(Ref::Boss(id)),
                Ref::Monster(id)=>format!("{} ×{}",self.mention(Ref::Monster(id)),battle.count),
                _=>unreachable!("a raid battle is against a monster or boss"),
            };
            let mut receipt=Vec::new();
            if let Some(harm)=battle.harm {receipt.push(format!("{} HP lost",super::grouped(u64::from(harm))));}
            if let Some(remedies)=battle.remedies.filter(|count|*count>0) {receipt.push(plural(i64::from(remedies),"remedy used","remedies used"));}
            if battle.xp>0 {receipt.push(format!("{} XP",super::grouped(u64::from(battle.xp))));}
            if battle.col>0 {receipt.push(format!("{} col",super::works::col(i64::from(battle.col))));}
            let at=world.fights.binary_search_by_key(&battle.id,|kept|kept.id).ok();
            let detail=at.map_or_else(||"<span class=\"meta\">Outing log only</span>".to_owned(),|_|format!("<span class=\"fights\">{}</span>",self.mention_as(Ref::Fight(battle.id),"Full battle sheet")));
            write!(out,"<li data-battle=\"{}\" data-result=\"{result_key}\"><span class=\"day\">Day {} · {:02}:{:02}</span>Met {enemy} at {} and {result}{}.{detail}</li>",battle.id.0,battle.time.day(),battle.time.minute_of_day()/60,battle.time.minute_of_day()%60,self.mention(Ref::Location(battle.place)),if receipt.is_empty(){String::new()}else{format!(": {}",receipt.join(", "))}).expect("string write");
        }
        out.push_str("</ol>");
        let expected:u32=outings.iter().map(|expedition|expedition.tally.fights()).sum();
        let missing=expected.saturating_sub(u32::try_from(battles.len()).expect("raid battles fit"));
        if missing>0 {
            write!(out,"<p class=\"note\">{} more {} are counted in the outing totals, but their individual log entries were not kept.</p>",missing,if missing==1{"battle"}else{"battles"}).expect("string write");
        }
        out
    }

    pub(super) fn raid_sheet(&self,raid:RaidId)->Entry {
        let company=self.raid(raid);
        let outcome=match company.outcome {
            RaidOutcome::Cleared(at)=>format!("They went in on day {} and the boss fell.",at.day()),
            RaidOutcome::Repelled(at)=>format!("They went in on day {} and came away with the boss standing.",at.day()),
            RaidOutcome::BrokeUp=>"They broke up without going in.".to_owned(),
            RaidOutcome::Mustered=>format!("They are still mustered {}.",self.moment.when()),
        };
        let tip=format!("{} mustered on day {} · {}",company.mustered.len(),company.formed.day(),match company.outcome {RaidOutcome::Cleared(_)=>"the boss fell",RaidOutcome::Repelled(_)=>"the boss stood",RaidOutcome::BrokeUp=>"broke up without going in",RaidOutcome::Mustered=>"still mustered"});
        let mut body=format!("<p class=\"lede\">{} mustered at {} on day {} against {}, under {}, after {} that mustered nobody. {outcome}</p>",self.people(&company.mustered),self.mention(Ref::Location(company.place)),company.formed.day(),self.mention(Ref::Boss(company.boss)),self.mention(Ref::Player(company.leader)),plural(i64::from(company.calls_before),"call","calls"));
        if !company.left.is_empty() {body.push_str(&Facts::default().add("Walked away",company.left.iter().map(|(who,at)|format!("{} <span class=\"meta\">day {}</span>",self.mention(Ref::Player(*who)),at.day())).collect::<Vec<_>>().join(" · ")).html("wide"));}
        // What they did together is the boss fight: its sheet tells it blow by blow.
        let chips:String=company.fights.iter().map(|fight|self.mention(Ref::Fight(*fight))).collect();
        if !chips.is_empty() {write!(body,"<h3>The fight</h3><p class=\"fights\">{chips}</p>").expect("string write");}
        body.push_str(&self.raid_battle_log(company));
        // Each time they set out is told whole on its own sheet, from the call to what came after, where the run still holds it.
        let marches:String=self.saved.world.expeditions_of_raid(raid).map(|expedition|self.mention(Ref::Expedition(expedition.id))).collect();
        if !marches.is_empty() {write!(body,"<h3>The march</h3><p class=\"fights\" data-marches>{marches}</p>").expect("string write");}
        Entry {kind:"group",eyebrow:"Raid company".into(),title:self.group_label(Ref::Raid(raid)),tip,body,attrs:String::new()}
    }

    /// The notable groups of a history as a section of the story: the companies with the
    /// most hunts, the households that held the most, and every raid that mustered.
    pub(super) fn groups_section(&self,anchor:&str)->String {
        let groups=self.groups();
        if groups.companies.is_empty()&&groups.households.is_empty()&&groups.raids.is_empty() {return String::new();}
        let mut out=format!("<section id=\"{anchor}\" class=\"groups\"><p class=\"label\">Who knew whom</p><h2>{TITLE}</h2><p class=\"works-note\">A company is one roster that hunted in one party at least {} times; a household is a home that has held two people at once; a raid's company is whoever was at its muster. Each opens who, from when to when, what they did together and how it ended.</p>",ties::COMPANY_HUNTS);
        let row=|out:&mut String,when:String,told:String|write!(out,"<li><span class=\"day\">{when}</span><span class=\"told\">{told}</span></li>").expect("string write");
        if !groups.companies.is_empty() {
            out.push_str("<h3>Hunting parties</h3><ul class=\"worklist\">");
            for company in groups.companies.iter().take(LISTED) {
                row(&mut out,capital_days(company.first.day(),company.last.day()),format!("{}: {} together, {} won.",self.mention(Ref::company(company)),plural(i64::try_from(company.hunts.len()).expect("hunts fit"),"hunt","hunts"),plural(i64::from(company.wins),"fight","fights")));
            }
            out.push_str("</ul>");
            if groups.companies.len()>LISTED {write!(out,"<p class=\"works-note\">{} more companies are linked from the sheets of the people in them.</p>",groups.companies.len()-LISTED).expect("string write");}
        }
        if !groups.households.is_empty() {
            let mut homes:Vec<&Household>=groups.households.iter().collect();
            homes.sort_by_key(|home|(std::cmp::Reverse(home.people()),home.dwelling));
            out.push_str("<h3>Households</h3><ul class=\"worklist\">");
            for home in homes.iter().take(LISTED) {
                let first=home.tenancies.iter().map(|tenancy|tenancy.from.day()).min().expect("a household has had tenants");
                row(&mut out,format!("Day {first} on"),format!("{} in {}: {} have lived there, {} at once at the most.",self.mention(Ref::Household(home.dwelling)),self.mention(Ref::Location(self.saved.content.dwellings[home.dwelling.index()].location)),plural(i64::try_from(home.people()).expect("tenants fit"),"person","people"),home.most));
            }
            out.push_str("</ul>");
        }
        if !groups.raids.is_empty() {
            out.push_str("<h3>Raid companies</h3><ul class=\"worklist\">");
            for company in &groups.raids {
                row(&mut out,format!("Day {}",company.formed.day()),format!("{}: {} mustered under {}.",self.mention(Ref::Raid(company.raid)),company.mustered.len(),self.mention(Ref::Player(company.leader))));
            }
            out.push_str("</ul>");
        }
        out.push_str("</section>");
        out
    }
}

fn capital_days(from:u32,to:u32)->String {if from==to {format!("Day {from}")} else {format!("Days {from}–{to}")}}

/// What the guide's chapter list calls the section.
pub(super) const TITLE:&str="Companies and households";
pub(super) fn any(ctx:&Ctx)->bool {let groups=ctx.groups();!(groups.companies.is_empty()&&groups.households.is_empty()&&groups.raids.is_empty())}
