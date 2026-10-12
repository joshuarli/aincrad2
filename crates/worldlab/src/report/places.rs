//! Where it happened: a schematic of each floor reached, with who is where and where the
//! dead fell, and a sheet for every place.
//! `a2_analysis::places` lays a floor out and counts; this draws and words it.
use minijinja::context;
use super::assets::html;
use a2_analysis::places::{self,Layout,PlaceFigures,Spot};
use a2_base::fixed::mul_div;
use a2_base::ids::{LocationId,MonsterId,PlayerId};
use a2_content::{EdgeDef,FloorDef,LocationDef,LocationKind,Opens,runtime::ChronicleName};
use a2_sim::bridge::FightResult;
use super::codex::{place_name,Term,Word};
use super::sheets::{level_band,Ctx,Entry,Ref};
use super::skeleton::{Skeleton,MAX_HIGHLIGHTS};
use super::presentation::LIST_ROWS;
use super::strata::{bead_x,room,Strata,BAND,LEFT,NARROW};
use super::timeline::ground;
use super::works::{capital,col};
use super::{escape,grouped,proper_name};

/// A map's width in its own units, how far apart its rows sit, and its margins. A boss room's
/// column is the last, with `NAMES` beside it for the names of the places that stand in it.
const WIDTH:i64=880;
const PITCH:i64=87;
const EDGE:i64=100;
const NAMES:i64=180;
const TOP:i64=44;
/// How far the lowest row's marks reach under it.
const BELOW:i64=6;
/// How many of anything a place's sheet lists before it counts the rest.
const LISTED:usize=8;
/// How many outings through a place its drawing reads, the latest ones, so that a long
/// run costs no more to draw than a short one.
const OUTINGS_READ:usize=2000;
/// How many deaths and how many fights of note the drawing marks at one place.
const DEATHS_DRAWN:usize=6;
const FIGHTS_DRAWN:usize=3;
/// The least a chronicle kind must weigh for its events to be told as a place's own.
const TOLD_FROM:u16=500;

/// The largest whole number whose square is no more than `value`.
/// How often hunting meets something, from the meetings an hour in thousandths: "1 meeting an
/// hour", "2 meetings an hour", "0.5 meetings an hour".
pub(super) fn meetings_said(telling:&a2_content::telling::TellingPack,thousandths:i64)->String {
    let number=if thousandths%1000==0 {(thousandths/1000).to_string()} else {format!("{}.{:03}",thousandths/1000,thousandths%1000).trim_end_matches('0').to_owned()};
    super::told::say(telling,if thousandths==1000 {"places-meetings-one"} else {"places-meetings"},&[("{number}",number)])
}
fn root(value:usize)->i64 {let mut root=0i64;while (root+1)*(root+1)<=i64::try_from(value).expect("a count fits") {root+=1;}root}

impl<'a> Ctx<'a> {
    pub(super) fn place_figures(&self)->&[PlaceFigures] {self.places.get_or_init(||places::figures(&self.saved.world,&self.saved.content))}
    /// The floors this history tells and has reached: its own floor, or every floor the world reached.
    fn floors_told(&self)->Vec<&'a FloorDef> {self.saved.content.floors.iter().filter(|floor|self.reached.is_none_or(|reached|floor.number<=reached)&&self.floor.is_none_or(|told|floor.number==told)).collect()}
    /// Why a way is shut, where the pack makes it wait on something.
    fn waits_on(&self,edge:&EdgeDef)->String {
        match edge.opens {Opens::Always=>String::new(),Opens::Fallen(boss)=>self.say_plain("places-closed-boss",&[("{boss}",self.label(Ref::Boss(boss)))]),Opens::Reached(floor)=>self.say_plain("places-closed-floor",&[("{floor}",floor.to_string())])}
    }
    /// One floor as a schematic with its legend: its places where the layout stands them, its ways
    /// between them, and at each place how many are there and a square for each who died there.
    /// It draws the world this page tells, so a floor that has fallen is the floor as it stood at
    /// the fall (its gates open, nobody of its later days on it) and an unfinished one is the floor
    /// as the run left it, its dead under the places they fell in. A floor with no places is "".
    pub(super) fn floor_map(&self,floor:&FloorDef)->String {
        let layout=places::layout(&self.saved.content,floor);
        if layout.spots.is_empty() {return String::new();}
        self.drawn_floor(floor,&layout)
    }
    fn drawn_floor(&self,floor:&FloorDef,layout:&Layout)->String {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);let figures=self.place_figures();
        // A floor is as tall as its own tallest column of places.
        let rows=i64::from(layout.spots.iter().map(|spot|spot.of).max().unwrap_or(1));
        let height=TOP+(rows-1)*PITCH+BELOW;
        let step=if layout.columns>1 {(WIDTH-EDGE-NAMES)/i64::from(layout.columns-1)} else {0};
        let at=|spot:&Spot|{
            let x=EDGE+i64::from(spot.column)*step;
            let y=if spot.deep {TOP+(rows-1)*PITCH-i64::from(spot.slot)*PITCH} else {TOP+(rows-1)*PITCH/2+(2*i64::from(spot.slot)-i64::from(spot.of-1))*PITCH/2};
            (x,y)
        };
        let name=|place:LocationId|self.label(Ref::Location(place));
        let mut ways=Vec::new();let mut gates=Vec::new();
        let mut spurs=vec![0i64;content.locations.len()];
        for edge in content.edges.iter().filter(|edge|!content.is_retired(edge.id)) {
            let open=places::way_open(world,content,edge);
            let said=self.say_counted("places-way-said",edge.minutes,&[("{from}",name(edge.from)),("{to}",name(edge.to)),("{hidden}",if edge.hidden {self.say_plain("places-way-hidden",&[])} else {String::new()}),("{closed}",if open {String::new()} else {self.say_plain("places-way-closed",&[("{why}",self.waits_on(edge))])})]);
            match (layout.spot(edge.from),layout.spot(edge.to)) {
                (Some(from),Some(to))=>{
                    let ((x0,y0),(x1,y1))=(at(from),at(to));
                    ways.push(context! {closed=>!open,hidden=>edge.hidden,x0,y0,x1,y1,said});
                },
                // A way off the floor is a short spur with the floor it leads to.
                (Some(here),None)|(None,Some(here))=>{
                    let other=if layout.spot(edge.from).is_some() {edge.to} else {edge.from};
                    let Some(beyond)=a2_analysis::floors::of_location(content,other) else {continue;};
                    if self.reached.is_some_and(|reached|beyond.number>reached)&&open {continue;}
                    let (x,y)=at(here);
                    // A boss room's spur runs up and out of the column; any other place's run down and left, one under another.
                    let nth=&mut spurs[here.place.index()];
                    let (dx,dy)=if here.deep {(26,-20)} else {(-18,18+*nth*12)};
                    *nth+=1;
                    gates.push(context! {closed=>!open,said,x,y,dx,dy,label_x=>x+dx+if here.deep {3} else {-3},label_y=>y+dy+3,anchor=>if here.deep {"start"} else {"end"},floor=>beyond.number});
                },
                (None,None)=>{},
            }
        }
        let drawn:Vec<_>=layout.spots.iter().map(|spot| {
            let (x,y)=at(spot);let place=&content.locations[spot.place.index()];let held=&figures[spot.place.index()];
            let radius=7+root(held.here.len());
            let mut note=vec![self.say_plain("places-here",&[("{count}",held.here.len().to_string())])];
            if !held.fell.is_empty() {note.push(self.say_plain("places-died-here",&[("{count}",held.fell.len().to_string())]));}
            if held.hunts>0 {note.push(self.say_counted("places-hunts",held.hunts,&[]));}
            let under=!spot.deep&&spot.column%2==1;
            // The dead: a square each under the place, a row of eight at most.
            let below=y+radius+if under {17} else {3};
            context! {
                key=>self.key(Ref::Location(spot.place)),ground=>ground(place.kind),note=>note.join(" · "),x,y,radius,here=>held.here.len(),deep=>spot.deep,name=>name(spot.place),
                name_y=>if under {y+radius+12} else {y-radius-5},
                fell=>held.fell.iter().enumerate().map(|(index,(player,at,_))|{let index=i64::try_from(index).expect("deaths fit");context! {key=>self.key(Ref::Death(*player)),day=>at.day(),x=>x-radius+(index%8)*7,y=>below+(index/8)*7}}).collect::<Vec<_>>(),
            }
        }).collect();
        let here:usize=layout.spots.iter().map(|spot|figures[spot.place.index()].here.len()).sum();
        let fell:usize=layout.spots.iter().map(|spot|figures[spot.place.index()].fell.len()).sum();
        self.assets.render("floor-map.html",context! {width=>WIDTH,height,floor=>floor.number,here,fell,ways,gates,places=>drawn})
    }
    /// The floors told as a section of the story: a floor's tab draws its own floor, and the
    /// world draws a map for every floor it reached.
    pub(super) fn places_section(&self,anchor:&str)->String {
        let maps:Vec<_>=self.floors_told().into_iter().filter_map(|floor| {
            let map=self.floor_map(floor);
            (!map.is_empty()).then(||context! {floor=>floor.number,map=>html(map)})
        }).collect();
        if maps.is_empty() {return String::new();}
        self.assets.render("places.html",context! {anchor,maps})
    }

    /// How dangerous the living take a place to be, as a few bars by level with what it is marked.
    fn danger_drawn(&self,held:&PlaceFigures)->String {
        let Some(actual)=held.actual else {return String::new();};
        let (low,high)=(held.believed.first().copied().unwrap_or(actual).min(actual),held.believed.last().copied().unwrap_or(actual).max(actual));
        let count=|level:i32|held.believed.iter().filter(|believed|**believed==level).count();
        let most=(low..=high).map(count).max().unwrap_or(0).max(1);
        let bars:Vec<_>=(low..=high).enumerate().map(|(index,level)|context! {
            level,count=>count(level),actual=>level==actual,x=>i64::try_from(index).expect("levels fit")*18,
            tall=>mul_div(i64::try_from(count(level)).expect("a count fits"),30,i64::try_from(most).expect("a count fits")),
        }).collect();
        self.assets.render("danger.html",context! {width=>i64::from(high-low+1)*18,bars})
    }
    /// How a fight the outings met ended, as a clause that follows "met it and".
    pub(super) fn fight_how(&self,result:FightResult)->String {
        self.say_plain(match result {FightResult::Won=>"fight-how-won",FightResult::Fled=>"fight-how-ran",FightResult::Defeated=>"fight-how-lost",FightResult::Stalemate=>"fight-how-broke-off"},&[])
    }
    /// What a death was of, in a few words: the creature or the boss, or that it was not in a fight.
    fn death_cause(&self,player:PlayerId)->String {
        let story=a2_analysis::why::death_story(&self.saved.world,&self.saved.content,&self.decisions,player).expect("the dead have a story");
        match (story.monster,story.boss) {(Some(monster),_)=>self.say_plain("sheet-killer-monster",&[("{monster}",self.label(Ref::Monster(monster)))]),(None,Some(boss))=>self.label(Ref::Boss(boss)),(None,None)=>self.say_plain("places-cause-none",&[])}
    }
    /// Everyone's recorded outings through a place, drawn on the ground of its floor as an
    /// outing's route is: each way walked a stroke that thickens and darkens with the outings
    /// that walked it and opens the weightiest of them, the dead a square where they fell, and
    /// a boss's fight or a lost one a mark that opens the fight where the run kept it. A place
    /// no recorded outing went through, or one that is not out in the open, has no drawing.
    fn place_routes(&self,id:LocationId,held:&PlaceFigures)->Option<String> {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        if !matches!(content.locations[id.index()].kind,LocationKind::Field|LocationKind::Labyrinth|LocationKind::Boss)||held.outings.is_empty() {return None;}
        let floor=a2_analysis::floors::of_location(content,id)?;
        let figures=self.place_figures();
        let traffic=places::traffic(world,figures,floor,id,OUTINGS_READ,FIGHTS_DRAWN);
        let strata=Strata::new(world,content,traffic.stood.keys().copied());
        let mut order:Vec<LocationId>=traffic.stood.keys().copied().collect();
        order.sort_by_key(|place|(strata.y(*place),*place));
        let day=|at:a2_base::SimTime|at.day();
        // A stop for each place the outings stood in, left to right from the highest ground down, each with its marks.
        let mut x=LEFT;let mut marked=false;
        let mut at:std::collections::BTreeMap<LocationId,i64>=std::collections::BTreeMap::new();
        let stops:Vec<_>=order.iter().map(|place| {
            let here=*place==id;let name=self.label(Ref::Location(*place));
            let mut marks=Vec::new();
            let fell=&figures[place.index()].fell;
            for (player,when,_) in fell.iter().take(DEATHS_DRAWN) {
                marks.push(("death",Some(self.key(Ref::Death(*player))),"death","",self.say_plain("places-death-mark",&[("{who}",self.label(Ref::Player(*player))),("{day}",day(*when).to_string()),("{cause}",self.death_cause(*player))])));
            }
            if fell.len()>DEATHS_DRAWN {marks.push(("note",None,"","",self.say_counted("places-more-died",fell.len()-DEATHS_DRAWN,&[])));}
            for fought in traffic.notable.iter().filter(|fought|fought.place==*place) {
                let met=match fought.boss {Some(boss)=>self.label(Ref::Boss(boss)),None=>self.label(Ref::Monster(fought.monster))};
                let how=self.fight_how(fought.result);
                marks.push((if fought.boss.is_some() {"boss"} else {"fight"},fought.kept.then(||self.kept_fight_key(fought.fight)).flatten(),"battle",super::fight::result_name(fought.result).1,
                    self.say_plain("places-fought",&[("{met}",met),("{how}",how),("{harm}",grouped(u64::from(fought.harm))),("{outing}",self.expedition_label(fought.expedition))])));
            }
            marked|=!marks.is_empty();
            let (stood,fought)=(traffic.stood[place],traffic.fought.get(place).copied().unwrap_or(0));
            let mut note=vec![self.say_counted("places-outings-stood",traffic.read,&[("{stood}",stood.to_string())])];
            if fought>0 {note.push(self.say_counted("places-fights",fought,&[]));}
            if !fell.is_empty() {note.push(self.say_plain("places-died-here",&[("{count}",fell.len().to_string())]));}
            let here_x=x;at.insert(*place,here_x);
            x+=room(marks.len(),Some(&name));
            context! {
                x=>here_x,y=>strata.y(*place),here,key=>(!here).then(||self.key(Ref::Location(*place))),ground=>ground(content.locations[place.index()].kind),note=>note.join(" · "),name,
                marks=>marks.into_iter().enumerate().map(|(index,(shape,key,kind,result,said))|context! {shape,key,kind,result,said,x=>bead_x(here_x,index)}).collect::<Vec<_>>(),
            }
        }).collect();
        // A way is as thick and as dark as it is busy, against the busiest.
        let busiest=i64::from(traffic.corridors.iter().map(|corridor|corridor.walked).max().unwrap_or(1));
        let ways:Vec<_>=traffic.corridors.iter().map(|corridor| {
            let ((x0,y0),(x1,y1))=((at[&corridor.a],strata.y(corridor.a)),(at[&corridor.b],strata.y(corridor.b)));
            let middle=(y0+y1)/2;
            let busy=i64::from(corridor.walked);
            context! {
                key=>self.key(Ref::Expedition(corridor.weightiest)),d=>format!("M{x0} {y0}C{x0} {middle} {x1} {middle} {x1} {y1}"),
                width=>2+mul_div(busy,8,busiest),opacity=>format!("0.{:02}",30+mul_div(busy,55,busiest)),
                said=>self.say_counted("places-corridor-said",corridor.walked,&[("{a}",self.label(Ref::Location(corridor.a))),("{b}",self.label(Ref::Location(corridor.b))),("{outing}",self.expedition_label(corridor.weightiest))]),
            }
        }).collect();
        if ways.is_empty()&&!marked {return None;}
        let width=(x+8).max(NARROW);
        Some(self.assets.render("place-routes.html",context! {
            width,height=>strata.height(),band=>BAND,levels=>strata.levels(),ways,stops,
            scroll=>if width>NARROW {width} else {0},
            read=>traffic.read,unread=>traffic.unread,
            said=>self.say_plain("places-routes-said",&[("{place}",self.label(Ref::Location(id))),("{ways}",self.say_counted("places-routes-ways",traffic.corridors.len(),&[])),("{outings}",self.say_counted("places-routes-outings",traffic.read,&[]))]),
        }))
    }
    /// Whether nobody has been to a place, nobody is there, nothing has happened there and no outing has walked through.
    pub(super) fn unvisited(&self,id:LocationId)->bool {
        let held=&self.place_figures()[id.index()];
        held.visitors==0&&held.here.is_empty()&&held.fell.is_empty()&&held.outings.is_empty()&&held.hunts==0
    }
    pub(super) fn place_sheet(&self,id:LocationId)->Entry {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        let place:&LocationDef=&content.locations[id.index()];let held=&self.place_figures()[id.index()];
        let ground_word=if place.safe {Word::SafeHaven} else {Word::DangerousGround};
        let people=world.players.len();
        // A place no one has been to has no visitors to count, and no one's belief of its danger to set against it.
        let unvisited=self.unvisited(id);
        let floor=if content.floors.len()>1 {a2_analysis::floors::of_location(content,id)} else {None};
        // The lede is what the place is like, in the codex's words where it has them; a place the codex says nothing of says what kind it is.
        let lede=match saved.codex.place(id) {
            Some(text)=>escape(text),
            None=>escape(&match floor {
                Some(floor)=>self.say_plain("sheet-place-lede-floor",&[("{kind}",capital(&place_name(place.kind))),("{floor}",floor.number.to_string())]),
                None=>self.say_plain("sheet-place-lede",&[("{kind}",capital(&place_name(place.kind)))]),
            }),
        };
        // The one line of facts under it: the most a reader looks for, in the order they look.
        let mut figures:Vec<(String,String)>=Vec::new();
        if place.level_max>0 {figures.push((self.mention_as(Word::LevelBand,"Level band"),level_band(place)));}
        // Safe ground is worth saying; dangerous ground is what a level band already says.
        if place.safe {figures.push(("Ground".into(),self.mention(ground_word)));}
        if let Some(floor)=floor {figures.push(("Floor".into(),floor.number.to_string()));}
        if !unvisited {
            figures.push(("Visited by".into(),format!("{} of {people}",held.visitors)));
            figures.push((format!("Here {}",if matches!(self.moment,super::sheets::Moment::End) {"now"} else {"then"}),held.here.len().to_string()));
        }
        if !held.fell.is_empty() {figures.push(("Died here".into(),held.fell.len().to_string()));}
        let mut sheet=Skeleton::new(lede);
        for (label,value) in figures.into_iter().take(MAX_HIGHLIGHTS) {sheet=sheet.highlight(label,value);}
        let line=crate::report::presentation::line_break(self.assets);
        // What lives there, with the numbers its encounters run on.
        if let Some(table)=place.encounter_table {
            let groups=&content.encounter_tables[table.index()].groups;
            let whole:i64=groups.iter().map(|group|i64::from(group.weight)).sum::<i64>().max(1);
            // Nobody has met them there, so what lives there is told by name and number, not by how often it was met.
            let met=if unvisited {groups.iter().map(|group|format!("{} ×{}",self.mention(Ref::Monster(group.monster)),group.count)).collect::<Vec<_>>().join(", ")} else {groups.iter().map(|group|self.meta(format!("{} ×{}",self.mention(Ref::Monster(group.monster)),group.count),self.say_plain("sheet-place-meeting",&[("{level}",content.monsters[group.monster.index()].level.to_string()),("{share}",a2_analysis::scales::percent(mul_div(i64::from(group.weight),1000,whole)))]))).collect::<Vec<_>>().join(&line)};
            let frequency=i64::from(place.encounters_per_hour)*i64::from(content.encounter_frequency);
            let mut kinds:Vec<MonsterId>=Vec::new();
            for group in groups {if !kinds.contains(&group.monster) {kinds.push(group.monster);}}
            let names:Vec<String>=kinds.iter().map(|kind|self.label(Ref::Monster(*kind)).to_lowercase()).collect();
            let lead=match names.as_slice() {
                []=>String::new(),
                [one]=>self.say_plain("sheet-place-home-one",&[("{a}",one.clone())]),
                [first,second]=>self.say_plain("sheet-place-home-two",&[("{a}",first.clone()),("{b}",second.clone())]),
                [first,second,..]=>self.say_counted("sheet-place-home-many",names.len()-2,&[("{a}",first.clone()),("{b}",second.clone())]),
            };
            if !names.is_empty() {sheet=sheet.section("creatures",escape(&lead),Some(kinds.len()),format!("<p>{}</p>",self.lines([met,self.assets.render_inline("inline-meta-only.html",&[("said",&meetings_said(&saved.world.telling,frequency))])])));}
        }
        // How dangerous it is taken to be against how dangerous it is; a place no one has been to has no belief to set against it.
        if let Some(actual)=held.actual.filter(|_|!place.safe&&!unvisited) {
            let living=world.players.iter().filter(|player|player.is_alive()).count();
            let said=if held.believed.is_empty() {self.say_plain("sheet-place-danger-unbelieved",&[("{actual}",actual.to_string())])} else {
                let middle=held.believed[held.believed.len()/2];
                self.say_plain("sheet-place-danger-believed",&[("{believed}",held.believed.len().to_string()),("{living}",living.to_string()),("{low}",held.believed[0].to_string()),("{high}",held.believed[held.believed.len()-1].to_string()),("{middle}",middle.to_string()),("{actual}",actual.to_string()),("{under}",held.underrate().to_string())])
            };
            let drawn=self.danger_drawn(held);
            if !drawn.is_empty() {sheet=sheet.section("danger",escape(&said),None,format!("<p>{}</p>{drawn}",self.mention_as(Term::Fact(content.runtime.fact(a2_content::runtime::FactName::ZoneDanger).expect("a place with a danger has the fact of it")),&self.say_plain("sheet-place-danger-term",&[]))));}
        }
        if !held.hunters.is_empty() {
            let rows=held.hunters.iter().take(5).map(|(player,hunts,wins)|self.meta(self.mention(Ref::Player(*player)),self.say_plain("sheet-hunter-row",&[("{hunts}",self.say_counted("sheet-hunter-hunts",*hunts,&[])),("{won}",self.say_counted("sheet-hunter-won",*wins,&[]))]))).collect::<Vec<_>>().join(&line);
            sheet=sheet.section("hunters",escape(&self.say_counted("sheet-place-hunted",held.hunters.len(),&[("{times}",grouped(u64::from(held.hunts)))])),Some(held.hunters.len()),format!("<p>{rows}</p>"));
        }
        // The drawing marks every death here that it has room for, each opening its sheet, so the row would only say it again.
        let routes=self.place_routes(id,held);
        if !held.fell.is_empty()&&!(routes.is_some()&&held.fell.len()<=DEATHS_DRAWN) {
            let told=held.fell.iter().take(LIST_ROWS).map(|(player,at,_)|{
                self.meta(self.mention_as(Ref::Death(*player),&self.label(Ref::Player(*player))),self.say_plain("places-died-row",&[("{day}",at.day().to_string()),("{cause}",self.death_cause(*player))]))
            }).collect::<Vec<_>>();
            sheet=sheet.section("died",escape(&self.say_counted("sheet-place-died",held.fell.len(),&[])),Some(held.fell.len()),format!("<p>{}</p>",self.capped(told,held.fell.len())));
        }
        // What was found there: chests, waters, views, and the ways that have to be found.
        let mut found=Vec::new();
        for (chest,state) in content.chests.iter().zip(&world.chests).filter(|(chest,_)|chest.location==id) {
            found.push(match state.opened_by {
                Some(by)=>self.say_plain("places-found-chest-opened",&[("{name}",escape(&proper_name(&chest.name))),("{who}",self.mention(Ref::Player(by)))]),
                None=>self.say_plain("places-found-chest-unopened",&[("{name}",escape(&proper_name(&chest.name)))]),
            });
        }
        for (water,state) in content.waters.iter().zip(&world.waters).filter(|(water,_)|water.location==id) {
            let caught:u32=state.tally.caught.iter().flatten().sum();
            let named=match water.named_fish {Some(fish)=>self.say_plain("places-found-water-named",&[("{fish}",self.mention(Ref::Kind(fish))),("{times}",self.say_counted("places-times",state.tally.landed,&[]))]),None=>String::new()};
            found.push(self.say_plain(if water.hidden {"places-found-water-hidden"} else {"places-found-water"},&[("{name}",escape(&proper_name(&water.name))),("{hours}",self.say_counted("places-hours-fished",state.tally.hours,&[])),("{caught}",self.say_counted("places-fish-landed",caught,&[])),("{named}",named),("{rising}",water.catches.iter().map(|catch|self.mention(Ref::Kind(catch.fish))).collect::<Vec<_>>().join(", "))]));
        }
        let views=self.events_at(id).iter().filter(|event|content.runtime.chronicle_name(event.kind)==Some(ChronicleName::VistaFound)).count();
        for vista in content.vistas.iter().filter(|vista|vista.location==id) {found.push(self.say_plain("places-found-view",&[("{name}",escape(&proper_name(&vista.name)))]));}
        if views>0 {found.push(self.say_counted("places-found-views",views,&[]));}
        for edge in content.edges.iter().filter(|edge|edge.hidden&&(edge.from==id||edge.to==id)&&!content.is_retired(edge.id)) {
            let other=if edge.from==id {edge.to} else {edge.from};
            if self.reached_location(other) {found.push(self.say_plain("places-found-way",&[("{place}",self.mention(Ref::Location(other)))]));}
        }
        if !found.is_empty() {sheet=sheet.section("found",escape(&self.say_counted("sheet-place-found",found.len(),&[])),Some(found.len()),format!("<p>{}</p>",found.join(&line)));}
        // What is sold and lived in there.
        let mut kept=Vec::new();
        let mut sells=Vec::new();
        let vendors=content.vendors.iter().filter(|vendor|vendor.location==id).count();
        // Vendors are said once, as a count, however many keep shop there.
        if vendors>0 {sells.push(self.say_counted("sheet-sells-vendor",vendors,&[]));}
        for vendor in content.vendors.iter().filter(|vendor|vendor.location==id) {
            let stock=vendor.stock.iter().take(LISTED).map(|stock|self.meta(self.mention(Ref::Kind(stock.item)),col(stock.price))).collect::<Vec<_>>().join(", ")+&if vendor.stock.len()>LISTED {self.say_counted("places-stock-more",vendor.stock.len()-LISTED,&[])} else {String::new()};
            kept.push(self.say_plain(if vendor.smith {"places-vendor-smith"} else {"places-vendor"},&[("{name}",escape(&proper_name(&vendor.name))),("{stock}",stock)]));
        }
        if place.inn_price>0 {sells.push(self.say_plain("sheet-sells-inn",&[]));kept.push(self.say_plain("sheet-kept-inn",&[("{col}",col(place.inn_price))]));}
        if let Some(town)=content.towns.iter().find(|town|town.location==id) {sells.push(self.say_plain("sheet-sells-tavern",&[]));kept.push(self.say_plain("sheet-kept-tavern",&[("{name}",escape(&proper_name(&town.tavern)))]));}
        let homes:Vec<_>=content.dwellings.iter().zip(&world.dwellings).filter(|(dwelling,_)|dwelling.location==id).collect();
        if !homes.is_empty() {
            let tenants:usize=homes.iter().map(|(_,state)|state.tenants.len()).sum();
            let shared:Vec<String>=self.groups().households.iter().filter(|home|content.dwellings[home.dwelling.index()].location==id).map(|home|self.mention(Ref::Household(home.dwelling))).collect();
            sells.push(self.say_plain("sheet-sells-homes",&[]));
            kept.push(self.say_counted("places-homes",homes.len(),&[("{tenants}",tenants.to_string()),("{when}",self.moment.when(&self.saved.world.telling).to_string()),("{households}",if shared.is_empty() {String::new()} else {self.say_plain("places-households",&[("{list}",shared.join(" · "))])})]));
        }
        if !kept.is_empty() {
            sheet=sheet.section("kept",escape(&self.say_plain("sheet-place-kept",&[("{list}",super::list_and(&self.saved.world.telling,&sells))])),Some(kept.len()),format!("<p>{}</p>",kept.join(&line)));
        }
        if let Some(routes)=routes {
            sheet=sheet.section("routes",escape(&self.say_counted("sheet-place-routes",held.outings.len(),&[])),Some(held.outings.len()),routes);
        }
        // Its own chronicle: the weightiest things recorded there, in the order they happened.
        // The deaths are told above, each with its own sheet.
        let mut told:Vec<&a2_sim::state::ChronicleEvent>=self.events_at(id).iter().copied().filter(|event|content.chronicle_kinds[event.kind.index()].significance>=TOLD_FROM&&!event.actors.is_empty()&&content.runtime.chronicle_name(event.kind)!=Some(ChronicleName::Death)).collect();
        let all=told.len();
        told.sort_by_key(|event|(std::cmp::Reverse(content.chronicle_kinds[event.kind.index()].significance),event.id));
        // Two of one kind at most, so that what happens there every week does not crowd out what happened once.
        let mut of_kind=vec![0usize;content.chronicle_kinds.len()];
        told.retain(|event|{let count=&mut of_kind[event.kind.index()];*count+=1;*count<=2});
        told.truncate(LISTED);told.sort_by_key(|event|event.id);
        let chronicle=self.assets.render("place-sheet.html",context! {
            of=>all,of_said=>grouped(u64::try_from(all).expect("events fit")),
            chronicle=>told.iter().map(|event|context! {day=>event.time.day(),told=>html(self.told_event(event)),fights=>html(self.fights(&[event.id],&mut std::collections::BTreeSet::new()))}).collect::<Vec<_>>(),
        });
        if !told.is_empty() {sheet=sheet.section("chronicle",escape(&self.say_counted("sheet-place-chronicle",told.len(),&[])),Some(told.len()),chronicle);}
        let body=sheet.html(self.assets);
        let mut tip=vec![self.term_label(Term::Word(ground_word)),level_band(place),self.say_plain("places-here",&[("{count}",held.here.len().to_string())])];
        if !held.fell.is_empty() {tip.push(self.say_plain("places-died-here",&[("{count}",held.fell.len().to_string())]));}
        Entry {kind:"location",eyebrow:proper_name(&place_name(place.kind)),title:self.label(Ref::Location(id)),tip:capital(&tip.join("\n")),body,attrs:String::new()}
    }
}

/// What the guide's chapter list calls the section.
pub(super) const TITLE:&str="Floors";
