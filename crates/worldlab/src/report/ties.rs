//! Who knew whom: on a person's sheet the people who mattered to them, a small drawing
//! of those ties, and the groups they were of; and a sheet for every company that kept
//! hunting together, every household and every raid's company. `a2_analysis::ties`
//! weighs and gathers; this words it and draws it.
use minijinja::{context,Value};
use super::assets::html;
use a2_analysis::expeditions::Line;
use a2_analysis::tie_tales::{Arc,TieTale,TieTeller};
use a2_analysis::tie_tales::CompanyTeller;
use a2_analysis::ties::{self,Company,Household,RaidCompany,RaidOutcome,Sort,Tie,Ties};
use a2_base::ids::{DwellingId,EventId,FightId,LocationId,PlayerId,RaidId};
use a2_base::SimTime;
use a2_sim::bridge::FightResult;
use super::sheets::{Ctx,Entry,Facts,Ref};
use super::works::plural;
use super::{escape,proper_name,Scope};

/// How many of the people who mattered a sheet tells in words, and how many it draws.
pub(super) const TOLD:usize=a2_base::calibration::highlights::MAX_TIES_TOLD;
const DRAWN:usize=12;
/// How many of the people who mattered a sheet's closest section tells in a row each.
const TOLD_ROWS:usize=3;
/// How many of each sort of group a tab lists.
const LISTED:usize=6;
/// How many people each list of a household's sheet names before it says how many more there are.
const HOUSEHOLD_ROWS:usize=9;
/// How many of a raid's battles its sheet tells one by one before it says how many more there were.
const RAID_BATTLES:usize=5;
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
    /// The company of a raid, where the run holds one: a fight can name a raid whose muster the chronicle does not keep.
    fn raid(&self,raid:RaidId)->Option<&RaidCompany> {self.groups().raids.iter().find(|company|company.raid==raid)}
    pub(super) fn group_label(&self,target:Ref)->String {
        match target {
            Ref::Company(hunt)=>self.roster_label(&self.company(hunt).members),
            Ref::Household(dwelling)=>proper_name(&self.saved.content.dwellings[dwelling.index()].name),
            Ref::Raid(raid)=>{
                let Some(company)=self.raid(raid) else {return self.say_plain("raid-name-unmustered",&[]);};
                let place=self.saved.world.expeditions_of_raid(raid).map(|outing|outing.deepest).last().map_or_else(||self.label(Ref::Location(company.place)),|place|self.label(Ref::Location(place)));
                let name=match company.outcome {RaidOutcome::Cleared(_)=>"raid-name-cleared",RaidOutcome::Repelled(_)=>"raid-name-repelled",RaidOutcome::BrokeUp=>"raid-name-broke-up",RaidOutcome::Mustered=>"raid-name-mustered"};
                self.say_plain(name,&[("{ordinal}",self.raid_ordinal(company)),("{boss}",self.label(Ref::Boss(company.boss))),("{place}",place)])
            },
            _=>unreachable!("only a group has a group's name"),
        }
    }

    /// The ties as a drawing: the person in the middle, those who mattered round them in order from the top, each joined
    /// by a line whose weight is the tie's and whose stroke is its sort, and each named. `near` are the people the rows
    /// under it tell, set in heavier type.
    fn ego(&self,id:PlayerId,mattered:&[Tie],near:&[PlayerId])->Value {
        let (width,height,cx,cy,rx,ry)=(380i64,190i64,190i64,95i64,82i64,62i64);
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
            let (anchor,tx,ty)=if ux>300 {("start",x+9,y+4)} else if ux< -300 {("end",x-9,y+4)} else if uy<0 {("middle",x,y-9)} else {("middle",x,y+17)};
            let gone=!world.players[tie.other.index()].is_alive();
            let name=self.label(Ref::Player(tie.other));
            context! {
                sort=>match sort_name(sort) {"party"=>"warm",other=>other},weight,x,y,anchor,tx,ty,key=>self.key(Ref::Player(tie.other)),
                name=>if gone {format!("{name}\u{2020}")} else {name},gone,near=>near.contains(&tie.other),tier=>self.standings.players[tie.other.index()].strength,
            }
        }).collect();
        sorts.sort();
        let mut named:Vec<&str>=Vec::new();
        for sort in &sorts {let kind=match sort_name(*sort) {"party"=>"warm",other=>other};if !named.contains(&kind) {named.push(kind);}}
        context! {
            width,height,cx,cy,nodes,
            sorts=>named.iter().map(|kind|{
                let sort=sorts.iter().find(|sort|match sort_name(**sort) {"party"=>"warm",other=>other}==*kind).expect("a named kind has a sort");
                context! {name=>*kind,said=>self.say_plain(&sort_template(*sort),&[])}
            }).collect::<Vec<_>>(),
            said=>format!("{} and the {} who mattered most to them",self.label(Ref::Player(id)),plural(i64::try_from(drawn.len()).expect("ties fit"),"person","people")),
        }
    }

    /// The people who mattered to someone, as the body of their sheet's closest section: the drawing with every name, and a
    /// row for each of the three closest (a spouse first, then the weightiest ties that have an act to tell) naming them
    /// once with what they do, how they stand and one sentence of what passed; then those they knew best who are not
    /// among them, and the count of the rest.
    pub(super) fn ties_section(&self,id:PlayerId)->Option<String> {
        let saved=self.saved;let world=&saved.world;
        let mattered=self.ties().of(world,id);
        let told_ties=self.told_ties(id,&mattered);
        let standings=ties::standings(world,id);
        let known=standings.iter().filter(|(_,standing)|standing.familiarity>0).count();
        // Those they know best: friends first, then by familiarity, of the people they can place.
        let player=&world.players[id.index()];
        let mut best:Vec<&a2_sim::state::Relationship>=player.relations.iter().filter(|edge|edge.familiarity.get()>0&&(edge.seen.is_some()||edge.occupation.is_some()||edge.dead)).collect();
        best.sort_by_key(|edge|(std::cmp::Reverse(edge.friend),std::cmp::Reverse(edge.familiarity.get()),edge.to));
        let best:Vec<PlayerId>=best.into_iter().take(3).map(|edge|edge.to).collect();
        // A marriage is the first row, and its spouse is not told again among the ties.
        let mut people:Vec<(PlayerId,Option<String>)>=Vec::new();
        for bond in world.marriages.iter().rev() {
            let Some(spouse)=bond.other(id) else {continue;};
            if people.iter().any(|(who,_)|*who==spouse) {continue;}
            people.push((spouse,Some(self.say_plain(if bond.ended.is_none() {"sheet-role-spouse"} else {"sheet-role-former-spouse"},&[]))));
        }
        for (tie,_) in &told_ties {if !people.iter().any(|(who,_)|*who==tie.other) {people.push((tie.other,None));}}
        people.truncate(TOLD_ROWS);
        let rows:Vec<Value>=people.iter().map(|(other,role)|{
            let tale=told_ties.iter().find(|(tie,_)|tie.other==*other).map(|(_,tale)|tale);
            let standing=standings.iter().find(|(to,_)|to==other).map(|(_,standing)|standing);
            let mut how:Vec<String>=Vec::new();
            match (role,tale.and_then(|tale|role_template(tale.arc))) {
                (Some(role),_)=>how.push(role.clone()),
                (None,Some(mourned))=>how.push(self.say_plain(mourned,&[])),
                (None,None)=>if standing.is_some_and(|standing|standing.friend)&&tale.is_none_or(|tale|!tale.marriage) {how.push(self.say_plain("tie-friend",&[]));},
            }
            if best.contains(other) {how.push(self.say_plain("tie-knows-well",&[]));}
            let career=world.players[other.index()].mind.career.map(|held|self.term_label(super::codex::Term::Career(held)).to_lowercase()).unwrap_or_default();
            // How often they hunted together leads, and what passed follows. A marriage and what came of it are lines of their life, and
            // are not said again beside their spouse's name.
            let hunted:usize=self.groups().companies.iter().filter(|company|company.members.contains(&id)&&company.members.contains(other)).map(|company|company.hunts.len()).sum();
            let mut said=if hunted>0 {escape(&self.say_counted("tie-hunted-together",hunted,&[]))} else {String::new()};
            if let Some(tale)=tale.filter(|_|role.is_none()) {
                if !said.is_empty() {said.push(' ');}
                said.push_str(&self.told(&tale.told.text,&tale.told.mentions));
            }
            context! {who=>html(self.mention(Ref::Player(*other))),career,how=>how.join(", "),said=>html(said)}
        }).collect();
        let near:Vec<PlayerId>=people.iter().map(|(who,_)|*who).collect();
        // Those known best who the rows do not name are one row of their own.
        let rest:Vec<String>=best.iter().filter(|who|!near.contains(who)).map(|who|self.mention(Ref::Player(*who))).collect();
        if rows.is_empty()&&rest.is_empty()&&mattered.is_empty() {return None;}
        let ego=if mattered.is_empty() {None} else {Some(self.ego(id,&mattered,&near))};
        // Those by sight are the people they know whom nothing that passed set apart: every tie that mattered is a name, drawn or not.
        let drawn:Vec<PlayerId>=mattered.iter().map(|tie|tie.other).collect();
        let placed=known_among(&standings,&near,&best,&drawn);
        let by_sight=known.saturating_sub(placed);
        let others=(by_sight>0).then(||context! {said=>self.say_counted("tie-others",by_sight,&[]),key=>self.key(Ref::Directory(super::sheets::Directory::Floor))});
        Some(self.assets.render("ties-of.html",context! {ego,rows,knows_well=>super::works::capital(&self.say_plain("tie-knows-well",&[])),best=>html(super::list_and(&saved.world.telling,&rest)),has_best=>!rest.is_empty(),others}))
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
        let company=self.company(first_hunt);
        let span=days(company.first.day(),company.last.day());
        let tip=company_tip(company.hunts.len(),&span,company.wins);
        let lede=format!("{} {}",self.company_said(company,self.people(&company.members)),self.company_record(company));
        // Who hunted is the lede's own sentence; where and how it ended are the figures, and the rosters that share two of them a list.
        let mut facts=Facts::default().add("Where",company.grounds.iter().map(|(place,count)|format!("{} ×{count}",self.mention(Ref::Location(*place)))).collect::<Vec<_>>().join(" · "));
        if let Some(ended)=self.ended_said(company) {facts=facts.add("How it ended",ended);}
        let near:Vec<Value>=self.groups().companies.iter().filter(|other|other.hunts[0]!=first_hunt&&other.members.iter().filter(|member|company.members.contains(member)).count()>=2)
            .map(|other|context! {name=>html(self.mention(Ref::company(other))),said=>days(other.first.day(),other.last.day())}).collect();
        let fights:String=company.fights.iter().map(|fight|self.mention(Ref::Fight(*fight))).collect();
        let body=self.assets.render("company-sheet.html",context! {lede=>html(lede),facts_rows=>facts.rows(),near,fights=>html(fights)});
        Entry {kind:"group",eyebrow:"Hunting party".into(),title:self.roster_label(&company.members),tip,body,attrs:String::new()}
    }

    pub(super) fn household_sheet(&self,dwelling:DwellingId)->Entry {
        let home=self.household(dwelling);let saved=self.saved;let def=&saved.content.dwellings[dwelling.index()];
        let living=home.living();let people=home.people();
        let tip=format!("{} have lived here, {} at once at the most · {} {}",people,home.most,living.len(),if living.len()==1 {"lives here"} else {"live here"});
        let now=match living.len() {0=>self.say_html("household-now-none",&[("{when}",self.moment.when(&self.saved.world.telling).to_string())]),1=>self.say_html("household-now-one",&[("{when}",self.moment.when(&self.saved.world.telling).to_string())]),count=>self.say_html("household-now-many",&[("{count}",count.to_string()),("{when}",self.moment.when(&self.saved.world.telling).to_string())])};
        let lede=self.say_html("household-lede",&[("{place}",self.mention(Ref::Location(def.location))),("{people}",plural(i64::try_from(people).expect("tenants fit"),"person","people")),("{most}",home.most.to_string()),("{now}",now)]);
        let rank=|who:PlayerId|self.standings.players[who.index()].rank;
        let total=saved.world.players.len();
        let person=|who:PlayerId,level:bool|{
            let player=&saved.world.players[who.index()];
            let career=player.mind.career.map(|held|self.term_label(super::codex::Term::Career(held)).to_lowercase());
            // Someone who fell is told by their name; the level they held is not a thing they hold now.
            let detail=[career,(level&&player.is_alive()).then(||format!("level {}",player.body.level))].into_iter().flatten().collect::<Vec<_>>().join(" · ");
            (html(self.mention(Ref::Player(who))),detail)
        };
        // Everyone who lives there, the best ranked first.
        let mut living=living;living.sort_by_key(|who|(rank(*who),*who));
        let living_rows:Vec<Value>=living.iter().take(HOUSEHOLD_ROWS).map(|who|{let (name,detail)=person(*who,true);context! {name,detail,value=>format!("#{} of {total}",rank(*who))}}).collect();
        // The stays that ended, the latest first.
        let mut ended:Vec<&ties::Tenancy>=home.tenancies.iter().filter(|tenancy|tenancy.to.is_some()).collect();
        let stays_ended=ended.len();
        ended.sort_by_key(|tenancy|(std::cmp::Reverse(tenancy.to.map(|(at,_)|at)),std::cmp::Reverse(tenancy.from),tenancy.who));
        let stay_rows:Vec<Value>=ended.iter().take(HOUSEHOLD_ROWS).map(|tenancy|{
            let (name,detail)=person(tenancy.who,true);
            let (at,_)=tenancy.to.expect("only stays that ended are told");
            context! {name,detail,value=>days(tenancy.from.day(),at.day())}
        }).collect();
        // Who named whom to have their place: two who named each other, several who named one, or one who named another.
        let mut named:Vec<(PlayerId,PlayerId,u32)>=Vec::new();
        for event in home.events.iter().map(|id|&saved.world.chronicle[id.index()]) {
            if saved.content.chronicle_kinds[event.kind.index()].name!="heir-named" {continue;}
            if let [owner,heir,..]=event.actors[..] {named.push((owner,heir,event.time.day()));}
        }
        // Two who named each other come first, then those several named, then one's naming of one; each in the order of the heir's name.
        let mut heirs:Vec<(u8,String,String,String)>=Vec::new();
        let mut taken=vec![false;named.len()];
        for at in 0..named.len() {
            if taken[at] {continue;}
            let (owner,heir,day)=named[at];
            // Each pair that named each other is one line.
            if let Some(back)=(0..named.len()).find(|other|!taken[*other]&&*other!=at&&named[*other].0==heir&&named[*other].1==owner) {
                taken[at]=true;taken[back]=true;
                let (a,b)=(self.mention(Ref::Player(owner)),self.mention(Ref::Player(heir)));
                heirs.push((0,self.label(Ref::Player(owner)),self.say_html("household-heirs-each",&[("{a}",a),("{b}",b)]),days_said(&[day,named[back].2])));
                continue;
            }
            let owners:Vec<usize>=(0..named.len()).filter(|other|!taken[*other]&&named[*other].1==heir).collect();
            for other in &owners {taken[*other]=true;}
            let who:Vec<PlayerId>=owners.iter().map(|other|named[*other].0).collect();
            let heir_said=self.mention(Ref::Player(heir));
            let names=who.iter().map(|owner|self.mention(Ref::Player(*owner))).collect::<Vec<_>>();
            let said=if who.len()>1 {self.say_html("household-heirs-both",&[("{names}",super::list_and(&saved.world.telling,&names)),("{heir}",heir_said)])} else {self.say_html("household-heirs-one",&[("{who}",names[0].clone()),("{heir}",heir_said)])};
            let at_days:Vec<u32>=owners.iter().map(|other|named[*other].2).collect();
            heirs.push((if who.len()>1 {1} else {2},self.label(Ref::Player(heir)),said,days_said(&at_days)));
        }
        let heirs_total=heirs.len();
        heirs.sort_by(|a,b|(a.0,&a.1).cmp(&(b.0,&b.1)));
        let heir_rows:Vec<Value>=heirs.into_iter().take(LISTED-1).map(|(_,_,said,when)|context! {said=>html(said),when}).collect();
        let mut facts=Facts::default();
        if let Some(rent)=def.rent_weekly {facts=facts.add("Rent",format!("{} {} a week",super::grouped(u64::from(rent)),self.mention(super::codex::Word::Col)));}
        if stays_ended>0 {facts=facts.add("Stays that ended",stays_ended);}
        let body=self.assets.render("household-sheet.html",context! {
            lede=>html(lede),figures=>facts.rows(),living=>living_rows,living_more=>living.len().saturating_sub(HOUSEHOLD_ROWS),
            stays=>stay_rows,stays_more=>stays_ended.saturating_sub(HOUSEHOLD_ROWS),heirs=>heir_rows,heirs_more=>heirs_total.saturating_sub(LISTED-1),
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
        match self.raid(raid).map_or(RaidOutcome::Mustered,|company|company.outcome) {RaidOutcome::Cleared(_)=>"won",RaidOutcome::Repelled(_)=>"defeated",RaidOutcome::BrokeUp=>"retreated",RaidOutcome::Mustered=>"out"}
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
        let Some(company)=self.raid(raid) else {
            // A fight named this raid, but its muster is not in the record: the sheet says so.
            let body=self.assets.render("company-sheet.html",context! {lede=>html(escape(&self.say_plain("raid-name-unmustered",&[]))),facts_rows=>Vec::<Value>::new(),near=>Vec::<Value>::new(),fights=>html(String::new())});
            return Entry {kind:"group",eyebrow:"Raid company".into(),title:self.say_plain("raid-name-unmustered",&[]),tip:String::new(),body,attrs:String::new()};
        };
        let tip=format!("{} mustered on day {} · {}",company.mustered.len(),company.formed.day(),match company.outcome {RaidOutcome::Cleared(_)=>"the boss fell",RaidOutcome::Repelled(_)=>"the boss stood",RaidOutcome::BrokeUp=>"broke up without going in",RaidOutcome::Mustered=>"still mustered"});
        let lede=self.raid_story(company);
        let (battles,missing)=self.raid_battle_log(company);
        let body=self.assets.render("raid-sheet.html",context! {
            lede=>html(lede),battles_more=>battles.len().saturating_sub(RAID_BATTLES),badge=>match company.outcome {RaidOutcome::Cleared(_)=>"Boss fell",RaidOutcome::Repelled(_)=>"Boss stood",RaidOutcome::BrokeUp=>"Broke up",RaidOutcome::Mustered=>"Mustered"},result=>self.raid_result(raid),battles=>battles.into_iter().take(RAID_BATTLES).collect::<Vec<_>>(),missing,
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

    /// The bands and guilds destination: how many bands, parties and raids there were, the companies still together, the parties that
    /// hunted most, the households that held the most, and every raid that mustered. What has dates is drawn on the stretch's own
    /// days, a span for a party or a march and a ring for each muster.
    pub(super) fn groups_section(&self,anchor:&str,scope:Scope)->String {
        let groups=self.scoped_groups(scope);
        let listing=self.band_listing(scope);
        if groups.is_empty()&&listing.founded==0 {return String::new();}
        let world=&self.saved.world;
        // The strips share one scale: the days of the stretch told.
        let (from,end)=(scope.since().unwrap_or(SimTime(0)),world.time);
        let axis=super::timeline::Scale::between(from,end,STRIP);
        let strip=|first:SimTime,last:SimTime,said:String,marks:Vec<Value>,key:Option<String>|{
            let (x0,x1)=(axis.x(first),axis.x(last));
            context! {x=>x0,wide=>(x1-x0).max(2),said,marks,key}
        };
        let parties:Vec<Value>=groups.companies.iter().take(LISTED).map(|company| {
            let teller_days=days(company.first.day(),company.last.day());
            let hunts=company.hunts.len();
            let mut facts=vec![if company.wins as usize>=hunts {format!("{} hunts, all won",hunts)} else {format!("{hunts} hunts, {} won",company.wins)}];
            if hunts==1 {facts[0]=format!("1 hunt, {}",if company.wins>=1 {"won"} else {"not won"});}
            if let Some((place,_))=company.grounds.first() {facts.push(self.mention(Ref::Location(*place)));}
            if let Some((prey,count)) = company.prey.first() {
                facts.push(if *count as usize==hunts {format!("{}, every hunt",self.mention(Ref::Monster(*prey)))} else {format!("{}, {count} of {hunts}",self.mention(Ref::Monster(*prey)))});
            }
            context! {
                strip=>strip(company.first,company.last,teller_days,Vec::new(),Some(self.key(Ref::company(company)))),
                who=>html(self.people(&company.members)),
                wed=>company.shared.weddings.iter().map(|(at,..)|format!("married day {}",at.day())).collect::<Vec<_>>(),
                told=>html(facts.join(" · ")),
            }
        }).collect();
        let mut homes=groups.households.clone();
        homes.sort_by_key(|home|(std::cmp::Reverse(home.people()),home.dwelling));
        let households:Vec<Value>=homes.iter().take(LISTED).map(|home| {
            let first=home.tenancies.iter().map(|tenancy|tenancy.from.day()).min().expect("a household has had tenants");
            context! {
                name=>html(self.mention(Ref::Household(home.dwelling))),
                place=>html(self.mention(Ref::Location(self.saved.content.dwellings[home.dwelling.index()].location))),
                since=>first,people=>home.people(),peak=>home.most,
            }
        }).collect();
        // Several marches mustered on one boss are one line: how many, over which days, how many broke up before going in, and the one that decided it.
        let mut bosses=Vec::new();
        for company in &groups.raids {if !bosses.contains(&company.boss) {bosses.push(company.boss);}}
        let raids:Vec<Value>=bosses.into_iter().map(|boss| {
            let marches:Vec<&RaidCompany>=groups.raids.iter().copied().filter(|company|company.boss==boss).collect();
            // A march's end is when it went in and came out; one that broke up or is still mustered ends where it was called.
            let ended=|company:&RaidCompany|match company.outcome {RaidOutcome::Cleared(at)|RaidOutcome::Repelled(at)=>at,_=>company.formed};
            let (first,last)=(marches[0].formed,marches.iter().map(|company|ended(company)).max().expect("a boss has a march"));
            let marks:Vec<Value>=marches.iter().flat_map(|company|{
                let mut marks=vec![context! {kind=>"muster",x=>axis.x(company.formed)}];
                if matches!(company.outcome,RaidOutcome::Cleared(_)|RaidOutcome::Repelled(_)) {marks.push(context! {kind=>"fought",x=>axis.x(ended(company))});}
                marks
            }).collect();
            context! {
                strip=>strip(first,last,days(first.day(),last.day()),marks,None),
                boss=>html(self.mention(Ref::Boss(boss))),told=>html(self.raid_summary(&marches)),
            }
        }).collect();
        let more_parties=groups.companies.len().saturating_sub(LISTED);
        let more=listing.more_together+listing.more_gone;
        let more_bands_wanted=more>0;
        let bands=|count:usize|format!("{count} more band{}",if count==1 {""} else {"s"});
        let more_bands=match (listing.more_together,listing.more_gone) {
            (0,0)=>None,
            (0,gone)=>Some(format!("and {}, gone or alone",bands(gone))),
            (together,0)=>Some(format!("and {}, still together",bands(together))),
            (together,gone)=>Some(format!("and {}: {together} still together, {gone} gone or alone",bands(more))),
        };
        self.assets.render("groups.html",context! {
            anchor,title=>TITLE,founded=>listing.founded,together=>listing.together,
            parties_total=>groups.companies.len(),raids_total=>groups.raids.len(),
            bands=>listing.rows,more_bands,more_bands_key=>more_bands_wanted.then(||self.key(Ref::BandRoll)),
            parties,more_parties=>(more_parties>0).then(||format!("and {more_parties} more part{}",if more_parties==1 {"y"} else {"ies"})),
            households,raids,
        })
    }

    /// A boss's marches as the one line under its name: how many, how many broke up before going in, and the one that decided
    /// it; a boss mustered on once is told as that march and who was in it.
    fn raid_summary(&self,marches:&[&RaidCompany])->String {
        let leader=|company:&RaidCompany|self.mention(Ref::Player(company.leader));
        let [only]=marches else {
            let never=marches.iter().filter(|company|matches!(company.outcome,RaidOutcome::BrokeUp)).count();
            // The march that settled it: the one that took the boss, else the last that went in, else the last mustered.
            let deciding=marches.iter().rev().find(|company|matches!(company.outcome,RaidOutcome::Cleared(_)))
                .or_else(||marches.iter().rev().find(|company|matches!(company.outcome,RaidOutcome::Repelled(_)))).unwrap_or(&marches[marches.len()-1]);
            let mut said=format!("{} marches",marches.len());
            if never==marches.len() {said.push_str(", all broke up before going in");}
            else {
                if never>0 {said.push_str(&format!(", {} broke up before going in",a2_base::prose::number_word(never)));}
                said.push_str(&match deciding.outcome {
                    RaidOutcome::Cleared(_)=>format!("; {}'s took it",leader(deciding)),
                    RaidOutcome::Repelled(_)=>format!("; {}'s went in and the boss stood",leader(deciding)),
                    RaidOutcome::Mustered=>format!("; {}'s is still mustered",leader(deciding)),
                    RaidOutcome::BrokeUp=>String::new(),
                });
            }
            return said;
        };
        let how=match only.outcome {RaidOutcome::Cleared(_)=>"which took it",RaidOutcome::Repelled(_)=>"which went in and left the boss standing",RaidOutcome::BrokeUp=>"which broke up before going in",RaidOutcome::Mustered=>"still mustered"};
        let who=if only.mustered.len()==1 {format!("{} went alone",leader(only))} else {format!("{} led {}",leader(only),only.mustered.len())};
        format!("the {} march, {how}: {who}",self.raid_ordinal(only))
    }
}

/// How wide the day strips of the destination are, in the drawing's own units.
const STRIP:i64=96;

/// What the guide's chapter list calls the section.
pub(super) const TITLE:&str="Companies and households";
pub(super) fn any(ctx:&Ctx,scope:Scope)->bool {!ctx.scoped_groups(scope).is_empty()}

/// How many of the people someone knows are named somewhere on their sheet: in a row, among those they know best or in the drawing.
fn known_among(standings:&[(PlayerId,ties::Standing)],rows:&[PlayerId],best:&[PlayerId],drawn:&[PlayerId])->usize {
    standings.iter().filter(|(who,standing)|standing.familiarity>0&&(rows.contains(who)||best.contains(who)||drawn.contains(who))).count()
}

/// The day or days a row says it was on: "day 4", "days 2 and 4", "days 2, 4 and 9".
fn days_said(days:&[u32])->String {
    let mut days=days.to_vec();days.sort_unstable();days.dedup();
    match days.as_slice() {
        []=>String::new(),[day]=>format!("day {day}"),
        [first,second]=>format!("days {first} and {second}"),
        [rest @ ..,last]=>format!("days {} and {last}",rest.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")),
    }
}

/// A hunting party's tooltip: how often it hunted, over which days, and how many fights it won.
pub(super) fn company_tip(hunts:usize,span:&str,wins:impl Into<i64>)->String {
    format!("{} together, {span} · {}",plural(i64::try_from(hunts).expect("a count fits"),"hunt","hunts"),plural(wins,"fight won","fights won"))
}
