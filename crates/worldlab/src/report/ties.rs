//! Who knew whom: on a person's sheet the people who mattered to them, a small drawing
//! of those ties, and the groups they were of; and a sheet for every company that kept
//! hunting together, every household and every raid's company. `a2_analysis::ties`
//! weighs and gathers; this words it and draws it.
use minijinja::{context,Value};
use super::assets::html;
use a2_analysis::expeditions::Line;
use a2_analysis::tie_tales::{Arc,TieTale,TieTeller};
use a2_analysis::tie_tales::CompanyTeller;
use a2_analysis::ties::{self,Company,Household,Leaving,RaidCompany,RaidOutcome,Sort,Tie,Ties};
use a2_base::ids::{DwellingId,EventId,FightId,LocationId,PlayerId,RaidId};
use a2_base::SimTime;
use a2_content::runtime::ChronicleName;
use a2_sim::bridge::FightResult;
use a2_sim::state::Life;
use super::sheets::{Ctx,Entry,Facts,Ref};
use super::works::plural;
use super::{proper_name,Scope};

/// How many of the people who mattered a sheet tells in words, and how many it draws.
pub(super) const TOLD:usize=a2_base::calibration::highlights::MAX_TIES_TOLD;
const DRAWN:usize=12;
/// How many things that passed a row tells of one tie.
pub(super) const PASSED:usize=3;
/// How many stays a household's sheet tells one by one.
const STAYS_TOLD:usize=24;
/// How many of each sort of group a tab lists.
const LISTED:usize=6;
/// Twelve places round a drawing's middle, clockwise from the top, as thousandths of the radius.
const ROUND:[(i64,i64);DRAWN]=[(0,-1000),(500,-866),(866,-500),(1000,0),(866,500),(500,866),(0,1000),(-500,866),(-866,500),(-1000,0),(-866,-500),(-500,-866)];

/// The groups of one history that a scope tells.
pub(super) struct ScopedGroups<'a> {pub(super) companies:Vec<&'a Company>,pub(super) households:Vec<&'a Household>,pub(super) raids:Vec<&'a RaidCompany>}
impl ScopedGroups<'_> {pub(super) fn is_empty(&self)->bool {self.companies.is_empty()&&self.households.is_empty()&&self.raids.is_empty()}}

/// The groups of one history, gathered once.
pub(super) struct Groups {pub(super) companies:Vec<Company>,pub(super) households:Vec<Household>,pub(super) raids:Vec<RaidCompany>}

/// A dungeon battle as much as the saved outing log or retained fight record can tell.
struct RaidBattle {
    id:FightId,time:SimTime,place:LocationId,enemy:Ref,count:u16,result:FightResult,
    harm:Option<u32>,remedies:Option<u16>,xp:u32,col:u32,
}

fn sort_name(sort:Sort)->&'static str {match sort {Sort::Warm=>"warm",Sort::Party=>"party",Sort::House=>"home",Sort::Trade=>"trade",Sort::Harm=>"harm",Sort::Loss=>"loss"}}
/// The legend's words for a sort of tie, from the telling pack.
fn sort_template(sort:Sort)->String {format!("tie-sort-{}",sort_name(sort))}
/// The telling pack's template for the badge a tie wears, where what the other person is to this one is a plain fact of the record: a spouse, a
/// former spouse, or someone they mourned. How a tie went is told in its sentence and not in a label that has to be learned.
fn role_template(arc:Arc)->Option<&'static str> {
    match arc {Arc::Bereaved=>Some("sheet-role-mourned"),_=>None}
}
fn days(from:u32,to:u32)->String {if from==to {format!("day {from}")} else {format!("days {from}–{to}")}}

impl Ref {
    /// The company a roster is, by the first hunt it made together.
    pub(super) fn company(company:&Company)->Self {Self::Company(company.hunts[0])}
}

impl<'a> Ctx<'a> {
    /// The ties a sheet tells in words, the weightiest first and no more than a few: those that have an act to tell. A tie
    /// that held nothing but goods traded and proposals turned down is not told, and a person with no other is told no ties.
    pub(super) fn told_ties<'t>(&self,id:PlayerId,mattered:&'t [Tie])->Vec<(&'t Tie,TieTale)> {
        let standings=ties::standings(&self.saved.world,id);
        let teller=self.tie_teller();
        // That someone counts a person a friend against the record is said of one tie of theirs, the first it holds of.
        let mut said_against_record=false;
        mattered.iter().map(|tie|{
            let standing=standings.iter().find(|(to,_)|*to==tie.other).map(|(_,standing)|standing);
            let tale=teller.tell(tie,standing,!said_against_record);
            said_against_record|=tale.contradicts_friend;
            (tie,tale)
        }).filter(|(_,tale)|tale.arc!=Arc::Brief).take(TOLD).collect()
    }
    pub(super) fn tie_teller(&self)->&TieTeller<'a> {self.tie_teller.get_or_init(||TieTeller::new(&self.saved.world,&self.saved.content))}
    pub(super) fn ties(&self)->&Ties {self.ties.get_or_init(||a2_analysis::frozen::ties(&self.saved.world,&self.saved.content))}
    pub(super) fn groups(&self)->&Groups {
        self.groups.get_or_init(||{let (world,content)=(&self.saved.world,&self.saved.content);Groups {companies:ties::companies(world,content),households:ties::households(world,content),raids:ties::raids(world,content)}})
    }
    /// The groups still at it in the stretch told, and on the floor told: a company that last
    /// hunted before the stretch began, a household that emptied before it or stands on another
    /// floor, and a raid on another floor's boss are other tabs' to tell.
    pub(super) fn scoped_groups(&self,scope:Scope)->ScopedGroups<'_> {
        let groups=self.groups();let content=&self.saved.content;
        ScopedGroups {
            companies:groups.companies.iter().filter(|company|scope.tells(company.last)&&(company.grounds.is_empty()||company.grounds.iter().any(|(place,_)|scope.holds(*place)))).collect(),
            households:groups.households.iter().filter(|home|scope.holds(content.dwellings[home.dwelling.index()].location)&&home.tenancies.iter().any(|tenancy|tenancy.to.is_none_or(|(left,_)|scope.tells(left)))).collect(),
            raids:groups.raids.iter().filter(|company|scope.tells(company.formed)&&scope.holds(content.bosses[company.boss.index()].location)).collect(),
        }
    }
    /// Everyone named, as links, in a sentence's list.
    pub(super) fn people(&self,who:&[PlayerId])->String {
        // Someone recorded twice is named once.
        let mut once=Vec::<PlayerId>::new();
        for id in who {if !once.contains(id) {once.push(*id);}}
        let named:Vec<String>=once.iter().map(|id|self.mention(Ref::Player(*id))).collect();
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
            Ref::Raid(raid)=>{
                let company=self.raid(raid);
                let place=self.saved.world.expeditions_of_raid(raid).map(|outing|outing.deepest).last().map_or_else(||self.label(Ref::Location(company.place)),|place|self.label(Ref::Location(place)));
                let name=match company.outcome {RaidOutcome::Cleared(_)=>"raid-name-cleared",RaidOutcome::Repelled(_)=>"raid-name-repelled",RaidOutcome::BrokeUp=>"raid-name-broke-up",RaidOutcome::Mustered=>"raid-name-mustered"};
                self.say_plain(name,&[("{ordinal}",self.raid_ordinal(company)),("{boss}",self.label(Ref::Boss(company.boss))),("{place}",place)])
            },
            _=>unreachable!("only a group has a group's name"),
        }
    }

    /// The ties as a drawing: the person in the middle, those who mattered round them in
    /// order from the top, each joined by a line whose weight is the tie's and whose
    /// colour and stroke are its sort.
    fn ego(&self,id:PlayerId,mattered:&[Tie])->Value {
        let (width,height,cx,cy,rx,ry)=(470i64,236i64,235i64,118i64,138i64,88i64);
        let drawn=&mattered[..mattered.len().min(DRAWN)];
        let heaviest=drawn.first().map_or(1,|tie|tie.weight).max(1);
        let world=&self.saved.world;
        let mut sorts=Vec::new();
        let nodes:Vec<_>=drawn.iter().enumerate().map(|(index,tie)| {
            let (ux,uy)=ROUND[index*DRAWN/drawn.len()];
            let (x,y)=(cx+ux*rx/1000,cy+uy*ry/1000);
            let sort=tie.sort();if !sorts.contains(&sort) {sorts.push(sort);}
            let weight=if tie.weight*3>=heaviest*2 {"heavy"} else if tie.weight*3>=heaviest {"middling"} else {"light"};
            // A name is set outside its dot: beside it at the sides, above or below it elsewhere.
            let (anchor,tx,ty)=if ux>300 {("start",x+9,y+3)} else if ux< -300 {("end",x-9,y+3)} else if uy<0 {("middle",x,y-9)} else {("middle",x,y+16)};
            context! {sort=>sort_name(sort),weight,x,y,anchor,tx,ty,key=>self.key(Ref::Player(tie.other)),name=>self.label(Ref::Player(tie.other)),gone=>!world.players[tie.other.index()].is_alive()}
        }).collect();
        sorts.sort();
        context! {
            width,height,cx,cy,nodes,
            sorts=>sorts.iter().map(|sort|context! {name=>sort_name(*sort),said=>self.say_plain(&sort_template(*sort),&[])}).collect::<Vec<_>>(),
            said=>format!("{} and the {} who mattered most to them",self.label(Ref::Player(id)),plural(i64::try_from(drawn.len()).expect("ties fit"),"person","people")),
        }
    }

    /// The people who mattered to someone, as a section of their sheet: the sentence that heads it, how many mattered, and under it
    /// the drawing, a row for each marriage and for each of the weightiest ties, and the groups they were of. A row names the
    /// person once, with the sort of tie they were as a badge, the arc in a sentence, and what made it as chips.
    pub(super) fn ties_section(&self,id:PlayerId)->Option<(String,usize,String)> {
        let saved=self.saved;let world=&saved.world;
        let mattered=self.ties().of(world,id);
        // A marriage is a row of its own, first, and its spouse is not told again among the ties.
        let mut spouses=Vec::new();
        let rows:Vec<Value>=world.marriages.iter().filter_map(|bond|{
            let spouse=bond.other(id)?;
            spouses.push(spouse);
            let began=("{began}",bond.began.day().to_string());
            let (role,said)=match bond.ended {
                None=>(self.say_plain("sheet-role-spouse",&[]),self.say_plain("sheet-marriage",&[began])),
                Some((at,a2_protocol::MarriageEnd::Death))=>(self.say_plain("sheet-role-former-spouse",&[]),self.say_plain("sheet-marriage-widowed",&[began,("{ended}",at.day().to_string())])),
                Some((at,a2_protocol::MarriageEnd::Separation))=>(self.say_plain("sheet-role-former-spouse",&[]),self.say_plain("sheet-marriage-parted",&[began,("{ended}",at.day().to_string())])),
            };
            Some(context! {who=>html(self.mention(Ref::Player(spouse))),role,arc=>"married",tags=>Vec::<String>::new(),told=>said,chips=>html(String::new())})
        }).collect();
        let standings=ties::standings(world,id);
        let told_ties=self.told_ties(id,&mattered);
        let told:Vec<_>=told_ties.iter().filter(|(tie,_)|!spouses.contains(&tie.other)).map(|(tie,tale)| {
            let standing=standings.iter().find(|(to,_)|*to==tie.other).map(|(_,standing)|standing);
            let mut tags=Vec::new();
            if !tale.marriage&&standing.is_some_and(|standing|standing.friend) {tags.push(self.say_plain("tie-friend",&[]));}
            match (tie.outlived,&world.players[tie.other.index()].life) {
                (Some(at),_)=>tags.push(self.say_plain("tie-outlived",&[("{day}",at.day().to_string())])),
                (None,Life::Dead {at,..})=>tags.push(self.say_plain("tie-died",&[("{day}",at.day().to_string())])),
                _=>{},
            }
            // What made the tie opens where the page has a sheet for it: the kept fights and notable works among its events.
            let evidence:Vec<EventId>=tie.passed.iter().take(PASSED).flat_map(|passed|[passed.first,passed.last]).collect();
            let mut chips=self.work_chips(&evidence);
            for fight in tie.fights.iter().take(2) {chips.push_str(&self.mention(Ref::Fight(*fight)));}
            context! {who=>html(self.mention(Ref::Player(tie.other))),role=>role_template(tale.arc).map_or_else(String::new,|name|self.say_plain(name,&[])),arc=>tale.arc.name(),tags,told=>html(self.told(&tale.told.text,&tale.told.mentions)),chips=>html(chips)}
        }).collect();
        let known=standings.iter().filter(|(_,standing)|standing.familiarity>0).count();
        let by_sight=known.saturating_sub(told.len()+rows.len());
        // The groups they were of, each a link to its own sheet.
        let groups=self.groups();let mut of=Facts::default();
        let companies:Vec<String>=groups.companies.iter().filter(|company|company.members.contains(&id)).map(|company|self.meta(self.mention(Ref::company(company)),self.say_counted("company-hunts-count",company.hunts.len(),&[]))).collect();
        if !companies.is_empty() {of=of.add("Hunted with",companies.join(&crate::report::presentation::line_break(self.assets)));}
        let homes:Vec<String>=groups.households.iter().filter(|home|home.tenancies.iter().any(|tenancy|tenancy.who==id)).map(|home|self.mention(Ref::Household(home.dwelling))).collect();
        if !homes.is_empty() {of=of.add("Lived at",homes.join(" · "));}
        let raids:Vec<String>=groups.raids.iter().filter(|company|company.mustered.contains(&id)).map(|company|self.mention(Ref::Raid(company.raid))).collect();
        if !raids.is_empty() {of=of.add("Mustered for",raids.join(" · "));}
        let in_groups=!companies.is_empty()||!homes.is_empty()||!raids.is_empty();
        if rows.is_empty()&&told.is_empty()&&!in_groups {return None;}
        // The sentence names the closest, spouse first, as the section's claim.
        let mut closest:Vec<PlayerId>=Vec::new();
        for other in spouses.iter().copied().chain(told_ties.iter().map(|(tie,_)|tie.other)) {if !closest.contains(&other) {closest.push(other);}}
        let closest:Vec<String>=closest.into_iter().take(3).map(|other|self.label(Ref::Player(other))).collect();
        let lead=if closest.is_empty() {self.say_plain("sheet-ties-groups",&[])} else {self.say_plain("sheet-ties-closest",&[("{names}",super::list_and(&self.saved.world.telling,&closest))])};
        let rows:Vec<Value>=rows.into_iter().chain(told).collect();
        let count=if rows.is_empty() {companies.len()+homes.len()+raids.len()} else {rows.len()};
        let ego=if rows.is_empty() {None} else {Some(self.ego(id,&mattered))};
        let body=self.assets.render("ties-of.html",context! {ties=>rows,ego,others=>if by_sight>0 {self.say_plain("tie-others",&[("{count}",by_sight.to_string())])} else {String::new()},groups=>of.rows()});
        Some((super::escape(&lead),count,body))
    }

    /// How their hunting stopped, where a death, a recorded wrong or still being together says so.
    fn ended_said(&self,company:&Company)->Option<String> {
        CompanyTeller::new(&self.saved.world,&self.saved.content).ended(company).map(|told|self.told(&told.text,&told.mentions))
    }
    /// What the record holds of a company: its hunts, who steadied whom, dates kept, a wedding, heirs named.
    fn company_record(&self,company:&Company)->String {
        let told=CompanyTeller::new(&self.saved.world,&self.saved.content).tell(company);
        self.told(&told.text,&told.mentions)
    }
    /// A company's account in a sentence: when it began hunting together and when it last did.
    fn company_said(&self,company:&Company,people:String)->String {
        let (first,last)=(company.first.day().to_string(),company.last.day().to_string());
        if first==last {self.say_html("company-lede-one-day",&[("{people}",people),("{first}",first)])} else {self.say_html("company-lede",&[("{people}",people),("{first}",first),("{last}",last)])}
    }
    pub(super) fn company_sheet(&self,first_hunt:EventId)->Entry {
        let company=self.company(first_hunt);let saved=self.saved;
        let span=days(company.first.day(),company.last.day());
        let tip=format!("{} hunts together, {span} · {} fights won",company.hunts.len(),company.wins);
        let lede=format!("{} {}",self.company_said(company,self.people(&company.members)),self.company_record(company));
        let state=|id:&PlayerId|{let player=&saved.world.players[id.index()];self.meta(self.mention(Ref::Player(*id)),match player.life {Life::Alive=>format!("level {}",player.body.level),Life::Dead {at,..}=>format!("died day {}",at.day())})};
        let mut facts=Facts::default().add("Who",company.members.iter().map(state).collect::<Vec<_>>().join(&crate::report::presentation::line_break(self.assets)))
            .add("Where",company.grounds.iter().map(|(place,count)|format!("{} ×{count}",self.mention(Ref::Location(*place)))).collect::<Vec<_>>().join(" · "))
        ;
        if let Some(ended)=self.ended_said(company) {facts=facts.add("How it ended",ended);}
        // The same people in other rosters: a company that took one more on, or went on without one.
        let near:Vec<String>=self.groups().companies.iter().filter(|other|other.hunts[0]!=first_hunt&&other.members.iter().filter(|member|company.members.contains(member)).count()>=2).map(|other|self.meta(self.mention(Ref::company(other)),format!("({} hunts, {})",other.hunts.len(),days(other.first.day(),other.last.day())))).collect();
        if !near.is_empty() {facts=facts.add("Rosters that share two of them",near.join(&crate::report::presentation::line_break(self.assets)));}
        let fights:String=company.fights.iter().map(|fight|self.mention(Ref::Fight(*fight))).collect();
        let body=self.assets.render("company-sheet.html",context! {lede=>html(lede),facts_rows=>facts.rows(),fights=>html(fights)});
        Entry {kind:"group",eyebrow:"Hunting party".into(),title:self.roster_label(&company.members),tip,body,attrs:String::new()}
    }

    pub(super) fn household_sheet(&self,dwelling:DwellingId)->Entry {
        let home=self.household(dwelling);let saved=self.saved;let def=&saved.content.dwellings[dwelling.index()];
        let living=home.living();let people=home.people();
        let tip=format!("{} have lived here, {} at once at the most · {} {}",people,home.most,living.len(),if living.len()==1 {"lives here"} else {"live here"});
        let now=match living.len() {0=>self.say_html("household-now-none",&[("{when}",self.moment.when(&self.saved.world.telling).to_string())]),1=>self.say_html("household-now-one",&[("{when}",self.moment.when(&self.saved.world.telling).to_string())]),count=>self.say_html("household-now-many",&[("{count}",count.to_string()),("{when}",self.moment.when(&self.saved.world.telling).to_string())])};
        let lede=self.say_html("household-lede",&[("{place}",self.mention(Ref::Location(def.location))),("{people}",plural(i64::try_from(people).expect("tenants fit"),"person","people")),("{most}",home.most.to_string()),("{now}",now)]);
        let mut facts=Facts::default().add("Beds",def.beds);
        if let Some(rent)=def.rent_weekly {facts=facts.add("Rent",format!("{rent} {} a week",self.mention(super::codex::Word::Col)));}
        // Those who live there now are the row above; the stays told are the ones that ended. A dormitory
        // has had more of them than a sheet can tell: the longest are told, in the order they began.
        let ended:Vec<&ties::Tenancy>=home.tenancies.iter().filter(|tenancy|tenancy.to.is_some()).collect();
        let mut told:Vec<&ties::Tenancy>=ended.clone();
        let length=|tenancy:&ties::Tenancy|tenancy.to.map_or(saved.world.time,|(at,_)|at).0-tenancy.from.0;
        if told.len()>STAYS_TOLD {told.sort_by_key(|tenancy|(std::cmp::Reverse(length(tenancy)),tenancy.from,tenancy.who));told.truncate(STAYS_TOLD);told.sort_by_key(|tenancy|(tenancy.from,tenancy.who));}
        let stays_title=if told.len()<ended.len() {self.say_counted("household-stays-longest",told.len(),&[("{total}",ended.len().to_string())])} else {self.say_plain("household-stays-all",&[])};
        let stays:Vec<_>=told.into_iter().map(|tenancy| {
            let Some((at,how))=tenancy.to else {unreachable!("only stays that ended are told")};
            let span=capital_days(tenancy.from.day(),at.day());
            // Someone who moved back in is among the living too: the stay that ended says so.
            let back=home.tenancies.iter().find(|later|later.who==tenancy.who&&later.from>=at).map(|later|later.from.day());
            let words=match (how,back) {
                (Leaving::MovedOut,None)=>"household-stay-moved-out",(Leaving::MovedOut,Some(_))=>"household-stay-moved-out-back",
                (Leaving::PutOut,None)=>"household-stay-put-out",(Leaving::PutOut,Some(_))=>"household-stay-put-out-back",
                (Leaving::GoneBy,None)=>"household-stay-gone-by",(Leaving::GoneBy,Some(_))=>"household-stay-gone-by-back",
                (Leaving::Died,_)=>"household-stay-died",
            };
            context! {day=>span,told=>html(self.say_html(words,&[("{who}",self.mention(Ref::Player(tenancy.who))),("{day}",at.day().to_string()),("{back}",back.map_or_else(String::new,|day|day.to_string()))]))}
        }).collect();
        // What the chronicle tells of the home beyond who came and went.
        let events:Vec<&a2_sim::state::ChronicleEvent>=home.events.iter().map(|id|&saved.world.chronicle[id.index()]).filter(|event|!matches!(saved.content.runtime.chronicle_name(event.kind),Some(ChronicleName::HomeTaken|ChronicleName::HouseholdFormed|ChronicleName::HouseholdSplit))).collect();
        let body=self.assets.render("household-sheet.html",context! {
            lede=>html(lede),figures=>facts.rows(),stays_title,stays,
            living=>if living.is_empty() {Vec::new()} else {Facts::default().add("Living here",living.iter().map(|id|self.mention(Ref::Player(*id))).collect::<Vec<_>>().join(" · ")).rows()},
            events=>events.iter().take(LISTED*2).map(|event|context! {day=>format!("Day {}",event.time.day()),told=>html(self.told_event(event))}).collect::<Vec<_>>(),
            more_events=>events.len().saturating_sub(LISTED*2),
        });
        Entry {kind:"group",eyebrow:"Household".into(),title:proper_name(&def.name),tip,body,attrs:String::new()}
    }

    /// Every fight the raid's outings still identify, including those too small to have
    /// kept a complete combat record. The outing log keeps its outcome and receipt; a
    /// retained fight opens the full battle sheet.
    fn raid_battle_log(&self,company:&RaidCompany)->(Vec<Value>,u32) {
        let world=&self.saved.world;
        let outings:Vec<_>=world.expeditions_of_raid(company.raid).collect();
        let outing_ids:Vec<_>=outings.iter().map(|expedition|expedition.id).collect();
        let mut battles=Vec::<RaidBattle>::new();
        let mut seen=Vec::<FightId>::new();
        for expedition in &outings {
            for line in self.outings.chronicled().lines(world,&self.saved.content,expedition) {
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
        let told=battles.iter().map(|battle| {
            let (_,result_key)=super::fight::result_name(battle.result);
            let enemy=match battle.enemy {
                Ref::Boss(id)=>self.mention(Ref::Boss(id)),
                Ref::Monster(id)=>format!("{} ×{}",self.mention(Ref::Monster(id)),battle.count),
                _=>unreachable!("a raid battle is against a monster or boss"),
            };
            let mut receipt=Vec::new();
            if let Some(harm)=battle.harm {receipt.push(format!("{} HP lost",super::grouped(u64::from(harm))));}
            if let Some(remedies)=battle.remedies.filter(|count|*count>0) {receipt.push(plural(i64::from(remedies),"remedy used","remedies used"));}
            if battle.xp>0 {receipt.push(format!("{} XP",super::grouped(u64::from(battle.xp))));}
            if battle.col>0 {receipt.push(super::works::col(i64::from(battle.col)));}
            context! {
                id=>battle.id.0,result_key,day=>battle.time.day(),clock=>format!("{:02}:{:02}",battle.time.minute_of_day()/60,battle.time.minute_of_day()%60),
                enemy=>html(enemy),place=>html(self.mention(Ref::Location(battle.place))),receipt,
                result=>html(self.outcome(match battle.result {FightResult::Won=>"won",FightResult::Fled=>"ran",FightResult::Defeated=>"lost",FightResult::Stalemate=>"broke off with nothing settled"},result_key)),
                sheet=>world.fights.binary_search_by_key(&battle.id,|kept|kept.id).ok().map(|_|html(self.mention_as(Ref::Fight(battle.id),"Full battle sheet"))),
            }
        }).collect();
        // Battles the outing totals count whose own log entries were not kept.
        let expected:u32=outings.iter().map(|expedition|expedition.tally.fights()).sum();
        (told,expected.saturating_sub(u32::try_from(battles.len()).expect("raid battles fit")))
    }

    /// How a raid came out, in the report's one outcome vocabulary: the boss fell is a win,
    /// going in and leaving it standing a defeat, breaking up without going in a retreat, and
    /// a company still mustered has settled nothing.
    pub(super) fn raid_result(&self,raid:RaidId)->&'static str {
        match self.raid(raid).outcome {RaidOutcome::Cleared(_)=>"won",RaidOutcome::Repelled(_)=>"defeated",RaidOutcome::BrokeUp=>"retreated",RaidOutcome::Mustered=>"out"}
    }

    /// Which march on its boss a raid company was, counting from the first called.
    fn raid_ordinal(&self,company:&RaidCompany)->String {
        let nth=self.groups().raids.iter().filter(|other|other.boss==company.boss&&(other.formed,other.raid)<=(company.formed,company.raid)).count();
        // The first ten are words; after them it is the figure with the suffix its last digits take.
        if (1..=10).contains(&nth) {self.say_plain(&format!("ordinal-{nth}"),&[])} else {super::livelihood::ordinal(&self.saved.world.telling,nth)}
    }

    /// The raid's account in the telling pack's words: the call, who answered and who walked away,
    /// how it ended, and how the march itself went.
    fn raid_story(&self,company:&RaidCompany)->String {
        let (world,boss)=(&self.saved.world,self.mention(Ref::Boss(company.boss)));
        let ordinal=self.raid_ordinal(company);
        let calls=if company.calls_before==0 {None} else {Some(plural(i64::from(company.calls_before),"call","calls"))};
        let mut parts=vec![match calls {
            Some(calls)=>self.say_html("raid-story-call",&[("{leader}",self.mention(Ref::Player(company.leader))),("{ordinal}",ordinal),("{boss}",boss.clone()),("{day}",company.formed.day().to_string()),("{calls}",calls)]),
            None=>self.say_html("raid-story-first-call",&[("{leader}",self.mention(Ref::Player(company.leader))),("{ordinal}",ordinal),("{boss}",boss.clone()),("{day}",company.formed.day().to_string())]),
        }];
        parts.push(self.say_html("raid-story-muster",&[("{count}",company.mustered.len().to_string()),("{place}",self.mention(Ref::Location(company.place))),("{people}",self.people(&company.mustered))]));
        if !company.left.is_empty() {parts.push(self.say_html("raid-story-left",&[("{people}",self.people(&company.left.iter().map(|(who,_)|*who).collect::<Vec<_>>()))]));}
        parts.push(match company.outcome {
            RaidOutcome::Cleared(at)=>self.say_html("raid-story-cleared",&[("{day}",at.day().to_string())]),
            RaidOutcome::Repelled(at)=>self.say_html("raid-story-repelled",&[("{day}",at.day().to_string()),("{boss}",boss)]),
            RaidOutcome::BrokeUp=>self.say_html("raid-story-broke-up",&[]),
            RaidOutcome::Mustered=>self.say_html("raid-story-mustered",&[]),
        });
        // A raid may set out more than once (to the foot of the labyrinth, then into it): the march told is the one that decided it, the one
        // that brought the boss down or lost someone, and else the one that went furthest down. The first to come home is the earliest only
        // where nothing separates them.
        let decisive=world.expeditions_of_raid(company.raid).filter(|outing|!outing.open())
            .max_by_key(|outing|(matches!(outing.ending,a2_sim::expedition::Ending::BossFell(_)),outing.lost.len(),outing.depth,std::cmp::Reverse(outing.id)));
        if let Some(outing)=decisive {
            if let Some((_,told))=self.outings.tell(outing,None) {parts.push(self.say_html("raid-story-march",&[("{outing}",self.told(&told.text,&told.mentions))]));}
        }
        parts.join(" ")
    }

    pub(super) fn raid_sheet(&self,raid:RaidId)->Entry {
        let company=self.raid(raid);
        let tip=format!("{} mustered on day {} · {}",company.mustered.len(),company.formed.day(),match company.outcome {RaidOutcome::Cleared(_)=>"the boss fell",RaidOutcome::Repelled(_)=>"the boss stood",RaidOutcome::BrokeUp=>"broke up without going in",RaidOutcome::Mustered=>"still mustered"});
        let lede=self.raid_story(company);
        let (battles,missing)=self.raid_battle_log(company);
        let body=self.assets.render("raid-sheet.html",context! {
            lede=>html(lede),badge=>match company.outcome {RaidOutcome::Cleared(_)=>"Boss fell",RaidOutcome::Repelled(_)=>"Boss stood",RaidOutcome::BrokeUp=>"Broke up",RaidOutcome::Mustered=>"Mustered"},result=>self.raid_result(raid),battles,missing,
            left=>if company.left.is_empty() {Vec::new()} else {Facts::default().add("Walked away",company.left.iter().map(|(who,at)|self.meta(self.mention(Ref::Player(*who)),format!("day {}",at.day()))).collect::<Vec<_>>().join(" · ")).rows()},
            fights=>html(company.fights.iter().map(|fight|self.mention(Ref::Fight(*fight))).collect::<String>()),
            // Each time they set out is told whole on its own sheet, from the call to what came after, where the run still holds it.
            marches=>html(self.saved.world.expeditions_of_raid(raid).map(|expedition|self.mention(Ref::Expedition(expedition.id))).collect::<String>()),
        });
        Entry {kind:"group",eyebrow:"Raid company".into(),title:self.group_label(Ref::Raid(raid)),tip,body,attrs:self.data("result",self.raid_result(raid))}
    }

    /// The marches mustered on one boss as a line: how many, when, how many broke up before going in, and how the one that decided it came out. A
    /// boss mustered on once is told as that march.
    fn raid_boss_row(&self,marches:&[&RaidCompany])->String {
        let boss=self.mention(Ref::Boss(marches[0].boss));
        let [only]=marches else {
            let (first,last)=(marches[0].formed.day(),marches[marches.len()-1].formed.day());
            let never=marches.iter().filter(|company|matches!(company.outcome,RaidOutcome::BrokeUp)).count();
            // The march that settled it: the one that took the boss, else the last that went in, else the last mustered.
            let deciding=marches.iter().rev().find(|company|matches!(company.outcome,RaidOutcome::Cleared(_)))
                .or_else(||marches.iter().rev().find(|company|matches!(company.outcome,RaidOutcome::Repelled(_)))).unwrap_or(&marches[marches.len()-1]);
            let deciding_said=self.say_html("raid-deciding",&[("{ordinal}",self.mention_as(Ref::Raid(deciding.raid),&self.raid_ordinal(deciding))),("{leader}",self.mention(Ref::Player(deciding.leader)))]);
            let count=super::works::capital(&a2_base::prose::number_word(marches.len()));
            let mut text=if first==last {self.say_html("raid-boss-count-day",&[("{count}",count),("{boss}",boss),("{day}",first.to_string())])} else {self.say_html("raid-boss-count",&[("{count}",count),("{boss}",boss),("{first}",first.to_string()),("{last}",last.to_string())])};
            if never==marches.len() {text.push_str(&self.say_html("raid-boss-never-any",&[]));}
            else if never>0 {text.push_str(&self.say_html("raid-boss-never",&[("{never}",a2_base::prose::number_word(never))]));}
            text.push_str(&match deciding.outcome {
                RaidOutcome::Cleared(_)=>self.say_html("raid-boss-took",&[("{deciding}",deciding_said)]),
                RaidOutcome::Repelled(_)=>self.say_html("raid-boss-turned",&[("{deciding}",deciding_said)]),
                RaidOutcome::Mustered=>self.say_html("raid-boss-mustered",&[("{deciding}",deciding_said)]),
                RaidOutcome::BrokeUp=>self.say_html("raid-boss-ended",&[]),
            });
            return text;
        };
        let name=if only.mustered.len()==1 {"raid-row-alone"} else {"raid-row"};
        self.say_html(name,&[("{raid}",self.mention(Ref::Raid(only.raid))),("{leader}",self.mention(Ref::Player(only.leader))),("{count}",only.mustered.len().to_string())])
    }

    /// The notable groups of a history as a section of the story: the companies with the
    /// most hunts, the households that held the most, and every raid that mustered.
    pub(super) fn groups_section(&self,anchor:&str,scope:Scope)->String {
        let groups=self.scoped_groups(scope);
        if groups.is_empty() {return String::new();}
        let row=|when:String,told:String|context! {when=>html(when),told=>html(told)};
        let mut lists=Vec::new();
        if !groups.companies.is_empty() {
            let teller=CompanyTeller::new(&self.saved.world,&self.saved.content);
            let rows:Vec<_>=groups.companies.iter().take(LISTED).map(|company|{
                let told=teller.row(company);
                // The days it hunted over open its sheet; the sentence is the company's own record and is not followed by a link that only says so.
                row(self.mention_as(Ref::company(company),&capital_days(company.first.day(),company.last.day())),self.told(&told.text,&[]))
            }).collect();
            lists.push(context! {title=>"Hunting parties",rows,more=>groups.companies.len().saturating_sub(LISTED)});
        }
        if !groups.households.is_empty() {
            let mut homes=groups.households.clone();
            homes.sort_by_key(|home|(std::cmp::Reverse(home.people()),home.dwelling));
            let rows:Vec<_>=homes.iter().take(LISTED).map(|home| {
                let first=home.tenancies.iter().map(|tenancy|tenancy.from.day()).min().expect("a household has had tenants");
                row(format!("Day {first} on"),self.say_html("household-row",&[("{home}",self.mention(Ref::Household(home.dwelling))),("{place}",self.mention(Ref::Location(self.saved.content.dwellings[home.dwelling.index()].location))),("{people}",plural(i64::try_from(home.people()).expect("tenants fit"),"person","people")),("{most}",home.most.to_string())]))
            }).collect();
            lists.push(context! {title=>"Households",rows,more=>0});
        }
        if !groups.raids.is_empty() {
            // Several marches mustered on one boss are one line: how many, over which days, how many broke up before going in and the one that decided it.
            let mut bosses=Vec::new();
            for company in &groups.raids {if !bosses.contains(&company.boss) {bosses.push(company.boss);}}
            let rows:Vec<_>=bosses.into_iter().map(|boss| {
                let marches:Vec<&RaidCompany>=groups.raids.iter().copied().filter(|company|company.boss==boss).collect();
                let (first,last)=(marches[0].formed.day(),marches[marches.len()-1].formed.day());
                row(capital_days(first,last),self.raid_boss_row(&marches))
            }).collect();
            lists.push(context! {title=>"Raid companies",rows,more=>0});
        }
        self.assets.render("groups.html",context! {anchor,title=>TITLE,hunts=>ties::COMPANY_HUNTS,lists})
    }
}

fn capital_days(from:u32,to:u32)->String {if from==to {format!("Day {from}")} else {format!("Days {from}–{to}")}}

/// What the guide's chapter list calls the section.
pub(super) const TITLE:&str="Companies and households";
pub(super) fn any(ctx:&Ctx,scope:Scope)->bool {!ctx.scoped_groups(scope).is_empty()}
