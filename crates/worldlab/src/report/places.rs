//! Where it happened: a schematic of each floor reached, with who is where and where the
//! dead fell, and a sheet for every place.
//! `a2_analysis::places` lays a floor out and counts; this draws and words it.
use std::collections::{BTreeMap,BTreeSet};
use minijinja::context;
use super::assets::html;
use a2_analysis::places::{self,Layout,PlaceFigures,Spot};
use a2_base::fixed::mul_div;
use a2_base::ids::{LocationId,MonsterId,PlayerId};
use a2_content::{EdgeDef,FloorDef,LocationDef,LocationKind,Opens,runtime::ChronicleName};
use a2_sim::bridge::FightResult;
use super::codex::{place_name,Term,Word};
use super::sheets::{level_band,Blocks,Ctx,Entry,Ref};
use super::skeleton::{Column,Skeleton,MAX_HIGHLIGHTS};
use super::strata::Strata;
use super::timeline::ground;
use super::works::{capital,col,plural};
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
/// How much of the margin above a map's first row an unfinished floor's map leaves out.
const TIGHT_TOP:i64=20;
/// How far below a dagger's top its line stands, how far apart rows of daggers are, and how far a dagger's foot reaches.
const DAGGER_DROP:i64=10;
const DAGGER_PITCH:i64=12;
/// How many of anything a place's sheet lists before it counts the rest.
const LISTED:usize=8;
/// How many outings through a place its drawing reads, the latest ones, so that a long
/// run costs no more to draw than a short one.
const OUTINGS_READ:usize=2000;
/// How many places stand on the way through a place, and how many of those who fell on one day the day strip names.
const STOPS_DRAWN:usize=7;
const FELL_NAMED:usize=3;
/// The most rows the histogram of hunts a person made shows.
const HUNT_ROWS:usize=4;
/// How many places beyond where an outing got to its way shows as ground that lay ahead.
const AHEAD_DRAWN:usize=3;

/// The largest whole number whose square is no more than `value`.
/// How often hunting meets something, from the meetings an hour in thousandths: "1 meeting an
/// hour", "2 meetings an hour", "0.5 meetings an hour".
pub(super) fn meetings_said(telling:&a2_content::telling::TellingPack,thousandths:i64)->String {
    let number=if thousandths%1000==0 {(thousandths/1000).to_string()} else {format!("{}.{:03}",thousandths/1000,thousandths%1000).trim_end_matches('0').to_owned()};
    super::told::say(telling,if thousandths==1000 {"places-meetings-one"} else {"places-meetings"},&[("{number}",number)])
}
fn root(value:usize)->i64 {let mut root=0i64;while (root+1)*(root+1)<=i64::try_from(value).expect("a count fits") {root+=1;}root}

/// The places outings stood in on their way through one place, highest ground first, each with how far down that ground is, and how many
/// outings were read for it.
struct Way {read:usize,stops:Vec<(LocationId,i64)>}

/// Gates that leave one place, shut alike, toward floors that follow one another as one: "floor 1" and "floors 3 to 5".
/// Each is the place it leaves, whether it is shut, its words and what its ways say, in the order of place and floor.
pub(super) fn merged_gates(mut leaving:Vec<(LocationId,bool,u8,String)>)->Vec<(LocationId,bool,String,String)> {
    leaving.sort();
    let mut merged=Vec::new();
    let mut index=0;
    while index<leaving.len() {
        let (place,closed,first,_)=leaving[index].clone();
        let mut last=first;let mut said:Vec<String>=Vec::new();
        while index<leaving.len()&&leaving[index].0==place&&leaving[index].1==closed&&leaving[index].2<=last+1 {
            last=leaving[index].2;
            if !said.contains(&leaving[index].3) {said.push(leaving[index].3.clone());}
            index+=1;
        }
        let label=if first==last {format!("floor {first}")} else {format!("floors {first} to {last}")};
        merged.push((place,closed,label,said.join("; ")));
    }
    merged
}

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
    pub(super) fn floor_map(&self,floor:&FloorDef)->String {self.floor_figure(floor,false)}
    /// The map a floor's own tab opens with. A floor still unfinished draws the way to its boss in ink and says what its
    /// numbers count; the sheet of places leaves both to the reading around it.
    pub(super) fn tab_floor_map(&self,floor:&FloorDef)->String {self.floor_figure(floor,true)}
    fn floor_figure(&self,floor:&FloorDef,own_tab:bool)->String {
        let layout=places::layout(&self.saved.content,floor);
        if layout.spots.is_empty() {return String::new();}
        self.drawn_floor(floor,&layout,own_tab)
    }
    /// The ways of an unfinished floor that lead from where it is entered to its boss's room, the shortest in minutes, as pairs
    /// of places in both directions. Where the floor is entered is where a way from a lower floor arrives, and on the first
    /// floor its towns. A way not yet found is not on the road.
    pub(super) fn road_to_boss(&self,floor:&FloorDef,layout:&Layout)->BTreeSet<(LocationId,LocationId)> {
        let content=&self.saved.content;
        let here=|place:LocationId|layout.spot(place).is_some();
        let live=|edge:&&EdgeDef|!content.is_retired(edge.id);
        let mut entrances:Vec<LocationId>=content.edges.iter().filter(live).filter_map(|edge|{
            let (inside,outside)=match (here(edge.from),here(edge.to)) {(true,false)=>(edge.from,edge.to),(false,true)=>(edge.to,edge.from),_=>return None};
            a2_analysis::floors::of_location(content,outside).filter(|below|below.number<floor.number).map(|_|inside)
        }).collect();
        if entrances.is_empty() {entrances=layout.spots.iter().map(|spot|spot.place).filter(|place|content.locations[place.index()].kind==LocationKind::Town).collect();}
        let Some(room)=layout.spots.iter().map(|spot|spot.place).find(|place|content.locations[place.index()].kind==LocationKind::Boss) else {return BTreeSet::new();};
        let ways:Vec<&EdgeDef>=content.edges.iter().filter(live).filter(|edge|!edge.hidden&&here(edge.from)&&here(edge.to)).collect();
        // Minutes from the nearest entrance, and the place each was reached from; a floor has a dozen places, so the relaxation is cheap.
        let mut reached:BTreeMap<LocationId,(u32,Option<LocationId>)>=entrances.into_iter().map(|place|(place,(0,None))).collect();
        loop {
            let mut changed=false;
            for edge in &ways {
                for (from,to) in [(edge.from,edge.to),(edge.to,edge.from)] {
                    let Some(&(so_far,_))=reached.get(&from) else {continue;};
                    let total=so_far+u32::from(edge.minutes);
                    if reached.get(&to).is_none_or(|(known,_)|total<*known) {reached.insert(to,(total,Some(from)));changed=true;}
                }
            }
            if !changed {break;}
        }
        let mut road=BTreeSet::new();
        let mut at=room;
        while let Some((_,Some(from)))=reached.get(&at).copied() {
            road.insert((from,at));road.insert((at,from));
            at=from;
        }
        road
    }
    fn drawn_floor(&self,floor:&FloorDef,layout:&Layout,own_tab:bool)->String {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);let figures=self.place_figures();
        // A floor is as tall as its own tallest column of places.
        let rows=i64::from(layout.spots.iter().map(|spot|spot.of).max().unwrap_or(1));
        let height=TOP+(rows-1)*PITCH+BELOW;
        let step=if layout.columns>1 {(WIDTH-EDGE-NAMES)/i64::from(layout.columns-1)} else {0};
        // The fields stand centred on their own tallest column, and the labyrinth is read from the foot of the figure up, so
        // that a labyrinth taller than the fields does not push them down.
        let field_rows=i64::from(layout.spots.iter().filter(|spot|!spot.deep).map(|spot|spot.of).max().unwrap_or(1));
        let at=|spot:&Spot|{
            let x=EDGE+i64::from(spot.column)*step;
            let y=if spot.deep {TOP+(rows-1)*PITCH-i64::from(spot.slot)*PITCH} else {TOP+(field_rows-1)*PITCH/2+(2*i64::from(spot.slot)-i64::from(spot.of-1))*PITCH/2};
            (x,y)
        };
        let name=|place:LocationId|self.label(Ref::Location(place));
        // The road to a boss still standing is drawn in ink; every other way is the muted line.
        let unfinished=own_tab&&a2_analysis::floors::clears(world,content).iter().all(|clear|clear.floor!=floor.number);
        let road=if unfinished {self.road_to_boss(floor,layout)} else {BTreeSet::new()};
        let mut ways=Vec::new();
        // A way off the floor, as the place it leaves from, whether it is shut, the floor it leads to and what it says.
        let mut leaving:Vec<(LocationId,bool,u8,String)>=Vec::new();
        for edge in content.edges.iter().filter(|edge|!content.is_retired(edge.id)) {
            let open=places::way_open(world,content,edge);
            let said=self.say_counted("places-way-said",edge.minutes,&[("{from}",name(edge.from)),("{to}",name(edge.to)),("{hidden}",if edge.hidden {self.say_plain("places-way-hidden",&[])} else {String::new()}),("{closed}",if open {String::new()} else {self.say_plain("places-way-closed",&[("{why}",self.waits_on(edge))])})]);
            match (layout.spot(edge.from),layout.spot(edge.to)) {
                (Some(from),Some(to))=>{
                    let ((x0,y0),(x1,y1))=(at(from),at(to));
                    ways.push(context! {closed=>!open,hidden=>edge.hidden,route=>road.contains(&(edge.from,edge.to)),x0,y0,x1,y1,said});
                },
                (Some(here),None)|(None,Some(here))=>{
                    let other=if layout.spot(edge.from).is_some() {edge.to} else {edge.from};
                    let Some(beyond)=a2_analysis::floors::of_location(content,other) else {continue;};
                    if self.reached.is_some_and(|reached|beyond.number>reached)&&open {continue;}
                    leaving.push((here.place,!open,beyond.number,said));
                },
                (None,None)=>{},
            }
        }
        // Gates that leave one place toward floors in a run are one spur, said once: "floors 3 to 5" and not three labels.
        let mut gates=Vec::new();
        let mut spurs=vec![0i64;content.locations.len()];
        for (place,closed,label,said) in merged_gates(leaving) {
            let here=layout.spot(place).expect("a gate leaves a place of the floor");
            let (x,y)=at(here);
            // A boss room's spur runs up and out of the column; any other place's run down and left, one under another.
            let nth=&mut spurs[place.index()];
            let (dx,dy)=if here.deep {(26,-20)} else {(-18,18+*nth*12)};
            *nth+=1;
            gates.push(context! {closed,said,x,y,dx,dy,label_x=>x+dx+if here.deep {3} else {-3},label_y=>y+dy+3,anchor=>if here.deep {"start"} else {"end"},label});
        }
        // The map reaches as far down as its lowest name or dagger, so that the legend under it never stands on one.
        let mut bottom=height;
        let drawn:Vec<_>=layout.spots.iter().map(|spot| {
            let (x,y)=at(spot);let place=&content.locations[spot.place.index()];let held=&figures[spot.place.index()];
            let radius=7+root(held.here.len());
            let mut note=vec![self.say_plain("places-here",&[("{count}",held.here.len().to_string())])];
            if !held.fell.is_empty() {note.push(self.say_plain("places-died-here",&[("{count}",held.fell.len().to_string())]));}
            if held.hunts>0 {note.push(self.say_counted("places-hunts",held.hunts,&[]));}
            let under=!spot.deep&&spot.column%2==1;
            // The dead: a dagger each under the place, a row of eight at most.
            let below=y+radius+if under {17} else {3};
            let name_y=if under {y+radius+12} else {y-radius-5};
            let rows=i64::try_from(held.fell.len().div_ceil(8)).expect("deaths fit");
            bottom=bottom.max(y+radius).max(if under {name_y+4} else {0});
            if rows>0 {bottom=bottom.max(below+DAGGER_DROP+(rows-1)*DAGGER_PITCH+3);}
            context! {
                key=>self.key(Ref::Location(spot.place)),ground=>ground(place.kind),note=>note.join(" · "),x,y,radius,here=>held.here.len(),deep=>spot.deep,name=>name(spot.place),
                name_y,
                fell=>held.fell.iter().enumerate().map(|(index,(player,at,_))|{let index=i64::try_from(index).expect("deaths fit");context! {key=>self.key(Ref::Death(*player)),day=>at.day(),x=>x-radius+3+(index%8)*7,y=>below+DAGGER_DROP+(index/8)*DAGGER_PITCH}}).collect::<Vec<_>>(),
            }
        }).collect();
        let height=bottom;
        let here:usize=layout.spots.iter().map(|spot|figures[spot.place.index()].here.len()).sum();
        let fell:usize=layout.spots.iter().map(|spot|figures[spot.place.index()].fell.len()).sum();
        // Said once for a screen reader, with each count agreeing with its noun.
        let label=format!("Floor {}: {} in {}, {} here",floor.number,plural(i64::try_from(here).expect("people fit"),"person","people"),plural(i64::try_from(drawn.len()).expect("places fit"),"place","places"),plural(i64::try_from(fell).expect("deaths fit"),"death","deaths"));
        let explained=unfinished.then_some("number: people there now");
        // An unfinished floor's map is drawn tight: nothing stands in the margin above its first row.
        let crop=if unfinished {TIGHT_TOP} else {0};
        self.assets.render("floor-map.html",context! {width=>WIDTH,height=>height-crop,crop,floor=>floor.number,label,here,fell,ways,gates,places=>drawn,explained})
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

    /// How a fight the outings met ended, as a clause that follows "met it and".
    pub(super) fn fight_how(&self,result:FightResult)->String {
        self.say_plain(match result {FightResult::Won=>"fight-how-won",FightResult::Fled=>"fight-how-ran",FightResult::Defeated=>"fight-how-lost",FightResult::Stalemate=>"fight-how-broke-off"},&[])
    }
    /// The places the recorded outings stood in on their way through a place, from the highest ground down, and how many
    /// outings that is of. The busiest places stand on the way and always `keep` and the place itself. A place no recorded
    /// outing went through, or one that is not out in the open, has no way.
    fn way_through(&self,id:LocationId,keep:&[LocationId])->Option<Way> {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        let held=&self.place_figures()[id.index()];
        if !matches!(content.locations[id.index()].kind,LocationKind::Field|LocationKind::Labyrinth|LocationKind::Boss)||held.outings.is_empty() {return None;}
        let floor=a2_analysis::floors::of_location(content,id)?;
        let traffic=places::traffic(world,self.place_figures(),floor,id,OUTINGS_READ,0);
        if traffic.corridors.is_empty() {return None;}
        let mut stood:Vec<LocationId>=traffic.stood.keys().copied().collect();
        let strata=Strata::new(world,content,stood.iter().chain(keep).copied());
        if stood.len()>STOPS_DRAWN {
            stood.sort_by_key(|place|(*place!=id,!keep.contains(place),std::cmp::Reverse(traffic.stood[place]),*place));
            stood.truncate(STOPS_DRAWN);
        }
        for place in keep {if !stood.contains(place) {stood.push(*place);}}
        stood.sort_by_key(|place|(strata.y(*place),*place));
        let stops=stood.into_iter().map(|place|(place,strata.y(place))).collect();
        Some(Way {read:traffic.read,stops})
    }
    /// The way outings went through a place as a strip of its stops, this place accented, with the one line that says how many outings it is of.
    fn place_routes(&self,id:LocationId)->Option<String> {
        let way=self.way_through(id,&[])?;
        let stops:Vec<_>=way.stops.iter().map(|(place,_)|context! {link=>html(self.mention(Ref::Location(*place))),here=>*place==id,end=>false,ahead=>false,fights=>0,fell=>0}).collect();
        let caption=format!("The way of the {} through here.",plural(i64::try_from(way.read).expect("outings fit"),"outing","outings"));
        Some(self.assets.render("place-routes.html",context! {stops,caption}))
    }
    /// The way through the furthest place an outing reached, as a strip of its stops: those it stood in filled, the ground beyond
    /// where it got to dashed and hollow, a dot over the place of each fight and a dagger where someone fell. `fights` is the place
    /// of each fight it fought, and `fell` where each who fell fell.
    pub(super) fn outing_way(&self,expedition:&a2_sim::expedition::Expedition,fights:&[LocationId],fell:&[LocationId])->Option<String> {
        let world=&self.saved.world;
        let mut stood=places::stood(world,expedition);
        for place in [expedition.origin,expedition.deepest] {if !stood.contains(&place) {stood.push(place);}}
        let way=self.way_through(expedition.deepest,&stood)?;
        // The way outings walked may end where this one did; the ground beyond that the run's outings reached is what lay ahead.
        let mut places:Vec<LocationId>=way.stops.iter().map(|(place,_)|*place).collect();
        let strata_of=|places:&[LocationId]|Strata::new(world,&self.saved.content,places.iter().copied());
        let here_y=strata_of(&places).y(expedition.deepest);
        let beyond_way=way.stops.iter().any(|(_,y)|*y>here_y);
        if !beyond_way {
            if let Some(floor)=a2_analysis::floors::of_location(&self.saved.content,expedition.deepest) {
                let figures=self.place_figures();
                let mut more:Vec<LocationId>=floor.locations.iter().copied().filter(|place|!places.contains(place)&&!figures[place.index()].outings.is_empty()).collect();
                let wide=strata_of(&[places.clone(),more.clone()].concat());
                more.retain(|place|wide.y(*place)>wide.y(expedition.deepest));
                more.sort_by_key(|place|(wide.y(*place),*place));
                places.extend(more.into_iter().take(AHEAD_DRAWN));
            }
        }
        let strata=strata_of(&places);
        places.sort_by_key(|place|(strata.y(*place),*place));
        let here=strata.y(expedition.deepest);
        let beyond=places.iter().any(|place|strata.y(*place)>here);
        let stops:Vec<_>=places.iter().map(|place| {
            let (place,y)=(*place,strata.y(*place));
            let count=fights.iter().filter(|at|**at==place).count();
            context! {link=>html(self.mention(Ref::Location(place))),here=>place==expedition.deepest,end=>place==expedition.deepest&&beyond,ahead=>y>here,
                fights=>count,fell=>fell.iter().filter(|at|**at==place).count()}
        }).collect();
        let marks=[(!fights.is_empty()).then_some("● a fight"),(!fell.is_empty()).then_some("† where they fell"),beyond.then_some("the dashed places lay ahead")];
        let marks:Vec<&str>=marks.into_iter().flatten().collect();
        let name=self.label(Ref::Location(expedition.deepest));
        let caption=if marks.is_empty() {format!("The way through {name}.")} else {format!("The way through {name}; {}.",marks.join(", "))};
        Some(self.assets.render("place-routes.html",context! {stops,caption}))
    }
    /// The days a place was hunted on, one column to a day of the run, each as tall as the hunts of that day, and a fallen person's
    /// name over the day they fell. The days' own figures are what pointing at a column says.
    fn hunt_days(&self,id:LocationId,held:&PlaceFigures)->String {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let days=usize::try_from(world.time.day()).expect("days fit")+1;
        let mut hunts=vec![0u32;days];
        let hunt=content.runtime.chronicle(ChronicleName::Hunt);
        for event in self.events_at(id).iter().filter(|event|Some(event.kind)==hunt) {
            if let Some(count)=hunts.get_mut(usize::try_from(event.time.day()).expect("days fit")) {*count+=1;}
        }
        let most=hunts.iter().copied().max().unwrap_or(0).max(1);
        // A bar is a unit to a hunt while the busiest day fits the strip, and scaled to it past that (a day with hunts is never flat).
        let tall=|count:u32|if most<=14 || count==0 {count} else {(count*14/most).max(1)};
        // A name over a day is lifted a step where the one before it stands close enough to meet it.
        let mut last_named:Option<(usize,usize)>=None;
        let columns:Vec<_>=hunts.iter().enumerate().map(|(day,count)| {
            let fell:Vec<&(PlayerId,a2_base::SimTime,a2_base::ids::EventId)>=held.fell.iter().filter(|(_,at,_)|usize::try_from(at.day()).is_ok_and(|fell|fell==day)).collect();
            let tier=if fell.is_empty() {0} else {
                let tier=match last_named {Some((at,tier)) if day-at<5=>(tier+1)%3,_=>0};
                last_named=Some((day,tier));tier
            };
            context! {
                height=>tall(*count),tier,
                said=>(*count>0).then(||format!("Day {day}: {}",plural(i64::from(*count),"hunt","hunts"))),
                fell=>(!fell.is_empty()).then(||{
                    let named:Vec<String>=fell.iter().take(FELL_NAMED).map(|(player,..)|self.mention(Ref::Player(*player))).collect();
                    let rest=fell.len().saturating_sub(FELL_NAMED);
                    html(if rest>0 {format!("{} and {rest} more",named.join(", "))} else {named.join(", ")})
                }),
                daggers=>fell.len(),
            }
        }).collect();
        let ticks:Vec<_>=(0..days).map(|day|if day%5==0 {day.to_string()} else {String::new()}).collect();
        let first=hunts.iter().position(|count|*count>0);
        let total:u32=hunts.iter().sum();
        let mut caption=if total==0 {"Nobody hunted here".to_owned()} else {format!("Hunts here on each day, {} in all",grouped(u64::from(total)))};
        if let Some(first)=first.filter(|first|*first>0) {caption.push_str(&format!(", none before day {first}"));}
        if !held.fell.is_empty() {caption.push_str("; † a person who fell");}
        caption.push('.');
        self.assets.render("place-sheet.html",context! {view=>"days",columns,ticks,caption,days})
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
        let unvisited=self.unvisited(id);
        let floor=if content.floors.len()>1 {a2_analysis::floors::of_location(content,id)} else {None};
        // The lede is what the place is like, in the codex's words where it has them, two sentences at most;
        // a place the codex says nothing of says what kind it is.
        let lede=match saved.codex.place(id) {
            Some(text)=>escape(&first_sentences(text,2)),
            None=>escape(&match floor {
                Some(floor)=>self.say_plain("sheet-place-lede-floor",&[("{kind}",capital(&place_name(place.kind))),("{floor}",floor.number.to_string())]),
                None=>self.say_plain("sheet-place-lede",&[("{kind}",capital(&place_name(place.kind)))]),
            }),
        };
        // What it is, where, and at what level it is hunted.
        let mut eyebrow=proper_name(&place_name(place.kind));
        if let Some(floor)=floor {eyebrow=format!("{eyebrow} · Floor {}",floor.number);}
        if place.level_max>0 {
            let said=level_band(place);
            let mut letters=said.chars();
            let band:String=letters.next().map(|first|first.to_lowercase().chain(letters).collect()).unwrap_or_default();
            eyebrow=format!("{eyebrow} · hunted at {band}");
        }
        // A place nobody has been to has no figures or history to give a sheet: it is its description, which a mention says
        // in its tooltip and the index of such places sets down by level and kind.
        if unvisited {
            return Entry {kind:"location",eyebrow,title:self.label(Ref::Location(id)),tip:String::new(),body:Blocks::default().lede(lede).html(self.assets),attrs:self.data("size","wide")};
        }
        // The figures a reader looks for: the level it is hunted at and the ground it stands on (each a term
        // the glossary explains), who has been, and how much was hunted and by whom.
        let mut figures:Vec<(String,String)>=Vec::new();
        if place.level_max>0 {figures.push((self.mention_as(Word::LevelBand,"Level band"),level_band(place)));}
        if place.safe {figures.push(("Ground".into(),self.mention(ground_word)));}
        figures.push(("Visited by".into(),format!("{} of {people}",held.visitors)));
        if held.hunts>0 {figures.push(("Hunts".into(),format!("{}, by {}",grouped(u64::from(held.hunts)),plural(i64::try_from(held.hunters.len()).expect("hunters fit"),"person","people"))));}
        let mut sheet=Skeleton::new(lede);
        for (label,value) in figures.into_iter().take(MAX_HIGHLIGHTS) {sheet=sheet.highlight(label,value);}
        let line=crate::report::presentation::line_break(self.assets);
        // The days it was hunted on, then two columns: what lives there and who hunts there. A column with nothing in
        // the other beside it stands the sheet's width.
        if held.hunts>0||!held.fell.is_empty() {sheet=sheet.section("days","",None,self.hunt_days(id,held));}
        let mut left:Vec<(&str,String,Option<usize>,String)>=Vec::new();
        let mut right:Vec<(&str,String,Option<usize>,String)>=Vec::new();
        // What lives there, one creature to a row, with how often a meeting is of how many of it.
        if let Some(table)=place.encounter_table {
            let groups=&content.encounter_tables[table.index()].groups;
            let whole:i64=groups.iter().map(|group|i64::from(group.weight)).sum::<i64>().max(1);
            let mut kinds:Vec<MonsterId>=Vec::new();
            for group in groups {if !kinds.contains(&group.monster) {kinds.push(group.monster);}}
            // The meetings an hour are the place's, said once: on a creature's row where one lives there, and else in the heading.
            let rate=meetings_said(&saved.world.telling,i64::from(place.encounters_per_hour)*i64::from(content.encounter_frequency));
            let several=kinds.len()>1;
            let rows:Vec<_>=kinds.iter().map(|kind| {
                let mut sizes:std::collections::BTreeMap<u16,i64>=std::collections::BTreeMap::new();
                for group in groups.iter().filter(|group|group.monster==*kind) {*sizes.entry(group.count).or_insert(0)+=i64::from(group.weight);}
                let most=sizes.values().copied().max().unwrap_or(0);
                let packs:Vec<_>=sizes.iter().map(|(count,weight)|{
                    let share=mul_div(*weight,1000,whole);
                    context! {width=>format!("{}.{}",share/10,share%10),common=>*weight==most&&sizes.len()>1,said=>if *weight==most&&sizes.len()>1 {format!("×{count}, most often")} else {format!("×{count}")},
                        tip=>format!("{} of meetings",a2_analysis::scales::percent(share))}
                }).collect();
                context! {name=>html(self.mention(Ref::Monster(*kind))),rate=>if several {None} else {Some(rate.clone())},packs}
            }).collect();
            let lead=if several {format!("Lives here, {rate}")} else {"Lives here".to_owned()};
            if !rows.is_empty() {left.push(("creatures",escape(&lead),None,self.assets.render("place-sheet.html",context! {view=>"creatures",rows})));}
        }
        // Who hunts there: one dot a person, a row for each number of hunts, the busiest named.
        if !held.hunters.is_empty() {
            let mut counts:Vec<u32>=held.hunters.iter().map(|(_,hunts)|*hunts).collect();
            counts.sort_unstable_by(|a,b|b.cmp(a));counts.dedup();
            // A busy place has many distinct totals; past four rows the top ones fold into one "N or more" row, so the
            // histogram stays a small shape and the busiest is still named below it.
            let rows:Vec<_>=if counts.len()>HUNT_ROWS {
                let threshold=counts[counts.len()-HUNT_ROWS];
                let mut rows=vec![context! {said=>format!("{threshold} or more hunts"),people=>held.hunters.iter().filter(|(_,each)|*each>=threshold).count()}];
                rows.extend(counts[counts.len()-HUNT_ROWS+1..].iter().map(|hunts|context! {said=>plural(i64::from(*hunts),"hunt","hunts"),people=>held.hunters.iter().filter(|(_,each)|each==hunts).count()}));
                rows
            } else {
                counts.iter().map(|hunts|context! {said=>plural(i64::from(*hunts),"hunt","hunts"),people=>held.hunters.iter().filter(|(_,each)|each==hunts).count()}).collect()
            };
            let top=counts[0];
            let busiest:Vec<&PlayerId>=held.hunters.iter().filter(|(_,each)|*each==top).map(|(player,_)|player).collect();
            let named:Vec<String>=busiest.iter().take(3).map(|player|self.mention(Ref::Player(**player))).collect();
            let rest=busiest.len().saturating_sub(3);
            let busiest_said=if rest>0 {format!("{} and {rest} more",named.join(", "))} else {super::list_and(&saved.world.telling,&named)};
            let each=if busiest.len()>1 {format!("{top} each")} else {top.to_string()};
            let note=format!("One dot a person, {} in all. Most hunts, {each}: {busiest_said}.",held.hunters.len());
            right.push(("hunters","Who hunts here".to_owned(),None,self.assets.render("place-sheet.html",context! {view=>"hunters",rows,note=>html(note)})));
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
        if !found.is_empty() {right.push(("found",escape(&self.say_counted("sheet-place-found",found.len(),&[])),Some(found.len()),format!("<p>{}</p>",found.join(&line))));}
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
            right.push(("kept",escape(&self.say_plain("sheet-place-kept",&[("{list}",super::list_and(&self.saved.world.telling,&sells))])),Some(kept.len()),format!("<p>{}</p>",kept.join(&line))));
        }
        // Both columns where there are two lists to set in them; one list is the sheet's own width.
        let both=!left.is_empty()&&!right.is_empty();
        for (key,lead,count,body) in left {sheet=if both {sheet.section_in(Column::Left,key,lead,count,body)} else {sheet.section(key,lead,count,body)};}
        for (key,lead,count,body) in right {sheet=if both {sheet.section_in(Column::Right,key,lead,count,body)} else {sheet.section(key,lead,count,body)};}
        // The way the outings went through it closes the sheet.
        if let Some(routes)=self.place_routes(id) {sheet=sheet.section("routes","",None,routes);}
        let body=sheet.html(self.assets);
        let mut tip=vec![self.term_label(Term::Word(ground_word)),level_band(place),self.say_plain("places-here",&[("{count}",held.here.len().to_string())])];
        if !held.fell.is_empty() {tip.push(self.say_plain("places-died-here",&[("{count}",held.fell.len().to_string())]));}
        // What it is, where, and at what level it is hunted.
        let mut eyebrow=proper_name(&place_name(place.kind));
        if let Some(floor)=floor {eyebrow=format!("{eyebrow} · Floor {}",floor.number);}
        Entry {kind:"location",eyebrow,title:self.label(Ref::Location(id)),tip:capital(&tip.join("\n")),body,attrs:self.data("size","wide")}
    }
}

/// The first `count` sentences of a text: where a longer description is kept short.
fn first_sentences(text:&str,count:usize)->String {
    let mut ended=0;
    for (at,_) in text.match_indices(". ") {
        ended+=1;
        if ended==count {return text[..=at].to_owned();}
    }
    text.to_owned()
}

