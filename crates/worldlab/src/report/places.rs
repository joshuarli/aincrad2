//! Where it happened: a schematic of each floor reached, with who is where and where the
//! dead fell, a strip of where everyone was week by week, and a sheet for every place.
//! `a2_analysis::places` lays a floor out and counts; this draws and words it.
use std::fmt::Write;
use a2_analysis::places::{self,Layout,PlaceFigures,Spot};
use a2_base::fixed::mul_div;
use a2_base::ids::LocationId;
use a2_base::time::MINUTES_PER_DAY;
use a2_content::{EdgeDef,FloorDef,LocationDef,Opens,runtime::ChronicleName};
use super::codex::{place_name,Term,Word};
use super::sheets::{level_band,Ctx,Entry,Facts,Ref};
use super::timeline::ground;
use super::works::{capital,plural};
use super::{escape,grouped,proper_name};

/// A map's width in its own units, how far apart its rows sit, and its margins.
const WIDTH:i64=580;
const PITCH:i64=56;
const EDGE:i64=58;
const TOP:i64=30;
/// How tall a week's column of the traffic strip can stand.
const STRIP:i64=56;
/// How many of anything a place's sheet lists before it counts the rest.
const LISTED:usize=8;
/// The least a chronicle kind must weigh for its events to be told as a place's own.
const TOLD_FROM:u16=500;

/// The largest whole number whose square is no more than `value`.
fn root(value:usize)->i64 {let mut root=0i64;while (root+1)*(root+1)<=i64::try_from(value).expect("a count fits") {root+=1;}root}

impl<'a> Ctx<'a> {
    pub(super) fn place_figures(&self)->&[PlaceFigures] {self.places.get_or_init(||places::figures(&self.saved.world,&self.saved.content))}
    fn floors_reached(&self)->Vec<&'a FloorDef> {self.saved.content.floors.iter().filter(|floor|self.reached.is_none_or(|reached|floor.number<=reached)).collect()}
    /// Why a way is shut, where the pack makes it wait on something.
    fn waits_on(&self,edge:&EdgeDef)->String {
        match edge.opens {Opens::Always=>String::new(),Opens::Fallen(boss)=>format!("closed until {} falls",self.label(Ref::Boss(boss))),Opens::Reached(floor)=>format!("closed until someone stands on floor {floor}")}
    }
    /// One floor as a schematic: its places where the layout stands them, its ways between
    /// them, and at each place how many are there and a square for each who died there.
    fn floor_map(&self,floor:&FloorDef,layout:&Layout)->String {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);let figures=self.place_figures();
        let rows=i64::from(layout.spots.iter().map(|spot|spot.of).max().unwrap_or(1));
        let height=TOP+(rows-1)*PITCH+40;
        let step=if layout.columns>1 {(WIDTH-2*EDGE-60)/i64::from(layout.columns-1)} else {0};
        let at=|spot:&Spot|{
            let x=EDGE+i64::from(spot.column)*step;
            let y=if spot.deep {TOP+(rows-1)*PITCH-i64::from(spot.slot)*PITCH} else {TOP+(rows-1)*PITCH/2+(2*i64::from(spot.slot)-i64::from(spot.of-1))*PITCH/2};
            (x,y)
        };
        let name=|place:LocationId|self.label(Ref::Location(place));
        let mut ways=String::new();let mut gates=String::new();
        let mut spurs=vec![0i64;content.locations.len()];
        for edge in content.edges.iter().filter(|edge|!content.is_retired(edge.id)) {
            let open=places::way_open(world,content,edge);
            let state=if open {""} else {" data-closed"};
            let said=format!("{} to {}: {} minutes{}{}",name(edge.from),name(edge.to),edge.minutes,if edge.hidden {", hidden until found"} else {""},if open {String::new()} else {format!(", {}",self.waits_on(edge))});
            match (layout.spot(edge.from),layout.spot(edge.to)) {
                (Some(from),Some(to))=>{
                    let ((x0,y0),(x1,y1))=(at(from),at(to));
                    write!(ways,"<path class=\"map-way\"{state}{} d=\"M{x0} {y0}L{x1} {y1}\"><title>{}</title></path>",if edge.hidden {" data-hidden"} else {""},escape(&said)).expect("string write");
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
                    write!(gates,"<g class=\"map-gate\"{state}><title>{}</title><path d=\"M{x} {y}l{dx} {dy}\"/><text x=\"{}\" y=\"{}\" text-anchor=\"{}\">floor {}</text></g>",escape(&said),x+dx+if here.deep {3} else {-3},y+dy+3,if here.deep {"start"} else {"end"},beyond.number).expect("string write");
                },
                (None,None)=>{},
            }
        }
        let mut nodes=String::new();
        for spot in &layout.spots {
            let (x,y)=at(spot);let place=&content.locations[spot.place.index()];let held=&figures[spot.place.index()];
            let radius=7+root(held.here.len());
            let key=self.key(Ref::Location(spot.place));
            let mut note=vec![format!("{} here",held.here.len())];
            if !held.fell.is_empty() {note.push(format!("{} died here",held.fell.len()));}
            if held.hunts>0 {note.push(format!("{} hunts",grouped(u64::from(held.hunts))));}
            // The name stands beside a labyrinth's level; over any other place, and under it
            // in every other column so that neighbours' names do not meet.
            let under=!spot.deep&&spot.column%2==1;
            let label=if spot.deep {format!("<text class=\"map-name\" x=\"{}\" y=\"{}\">{}</text>",x+radius+6,y+3,escape(&name(spot.place)))} else {format!("<text class=\"map-name\" x=\"{x}\" y=\"{}\" text-anchor=\"middle\">{}</text>",if under {y+radius+12} else {y-radius-5},escape(&name(spot.place)))};
            let count=if held.here.is_empty() {String::new()} else {format!("<text class=\"map-count\" x=\"{x}\" y=\"{}\" text-anchor=\"middle\">{}</text>",y+3,held.here.len())};
            write!(nodes,"<a class=\"tl-mark map-place\" data-ref=\"{key}\" data-kind=\"location\" data-ground=\"{}\" data-note=\"{}\"><circle cx=\"{x}\" cy=\"{y}\" r=\"{radius}\"/>{count}{label}</a>",ground(place.kind),escape(&note.join(" · "))).expect("string write");
            // The dead: a square each under the place, a row of eight at most. Each is a mark
            // of its own beside the place's, so that it opens the death it stands for.
            let below=y+radius+if under {17} else {3};
            for (index,(player,at,_)) in held.fell.iter().enumerate() {
                let index=i64::try_from(index).expect("deaths fit");
                write!(nodes,"<a class=\"tl-mark\" data-ref=\"{}\" data-kind=\"death\" data-note=\"Died here on day {}\"><rect class=\"tl-death\" x=\"{}\" y=\"{}\" width=\"5\" height=\"5\"/></a>",self.key(Ref::Death(*player)),at.day(),x-radius+(index%8)*7,below+(index/8)*7).expect("string write");
            }
        }
        let here:usize=layout.spots.iter().map(|spot|figures[spot.place.index()].here.len()).sum();
        let fell:usize=layout.spots.iter().map(|spot|figures[spot.place.index()].fell.len()).sum();
        format!("<svg class=\"tl-plot map\" viewBox=\"0 0 {WIDTH} {height}\" role=\"img\" aria-label=\"Floor {}: {here} people in {} places, {fell} deaths here\">{ways}{gates}{nodes}</svg>",floor.number,layout.spots.len())
    }
    /// Where everyone was on one floor, week by week: a column a week, as tall as the
    /// time spent on the floor that week, divided by place in the order of the map.
    fn traffic_strip(&self,layout:&Layout)->String {
        let saved=self.saved;let content=&saved.content;
        let weeks=self.traffic.get_or_init(||{let stays=a2_analysis::timeline::stays(&saved.world,content);places::traffic(&saved.world,content,&stays)});
        let on_floor=|week:&Vec<u64>|layout.spots.iter().map(|spot|week[spot.place.index()]).sum::<u64>();
        let most=weeks.iter().map(on_floor).max().unwrap_or(0);
        if most==0 {return String::new();}
        let pitch=(WIDTH/i64::try_from(weeks.len()).expect("weeks fit")).min(48);
        let scale=|minutes:u64|mul_div(i64::try_from(minutes).expect("minutes fit"),STRIP,i64::try_from(most).expect("minutes fit"));
        let mut body=String::new();
        for (index,week) in weeks.iter().enumerate() {
            let x=i64::try_from(index).expect("weeks fit")*pitch;let mut y=STRIP;
            for spot in &layout.spots {
                let minutes=week[spot.place.index()];let tall=scale(minutes);
                if tall<1 {continue;}
                y-=tall;
                let place=&content.locations[spot.place.index()];
                write!(body,"<rect data-ground=\"{}\" x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"{}\"><title>Week {}: {} person-days in {}</title></rect>",ground(place.kind),pitch-2,(tall-1).max(1),index+1,grouped(minutes/u64::from(MINUTES_PER_DAY)),escape(&self.label(Ref::Location(spot.place)))).expect("string write");
            }
            write!(body,"<text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",x+(pitch-2)/2,STRIP+12,index+1).expect("string write");
        }
        format!("<svg class=\"tl-plot traffic\" viewBox=\"0 0 {WIDTH} {}\" role=\"img\" aria-label=\"Where people were on the floor, week by week\">{body}</svg>",STRIP+14)
    }
    /// The floors reached as a section of the story: for each a map and a strip of its weeks.
    pub(super) fn places_section(&self,anchor:&str)->String {
        let content=&self.saved.content;
        let floors=self.floors_reached();
        if floors.is_empty() {return String::new();}
        let mut out=format!("<section id=\"{anchor}\" class=\"places\"><p class=\"label\">Where it happened</p><h2>{TITLE}</h2><p class=\"note\">Each floor as its places and the ways between them, {}: a place is drawn larger the more people are in it and says how many, and has a square for each death there. A dashed way is closed, a dotted one hidden until found. Under each map, where everyone was week by week: a column is the time spent on the floor that week, divided by place. Hover names a place and a click opens it.</p><ul class=\"map-legend\">{}</ul>",self.moment.when(),
            [("haven","safe ground"),("field","field"),("labyrinth","labyrinth"),("boss","boss room")].iter().map(|(ground,said)|format!("<li data-ground=\"{ground}\"><i aria-hidden=\"true\"></i>{said}</li>")).collect::<String>());
        for floor in floors {
            let layout=places::layout(content,floor);
            if layout.spots.is_empty() {continue;}
            let drawn=format!("<h3>Floor {}</h3>{}{}",floor.number,self.floor_map(floor,&layout),self.traffic_strip(&layout));
            // A floor already told in an earlier tab is folded away under the one this tab tells.
            if self.since.is_some()&&self.reached.is_some_and(|reached|floor.number<reached) {write!(out,"<details class=\"more\"><summary>Floor {}, already cleared</summary>{drawn}</details>",floor.number).expect("string write");}
            else {out.push_str(&drawn);}
        }
        out.push_str("</section>");
        out
    }

    /// How dangerous the living take a place to be, as a few bars by level with what it is marked.
    fn danger_drawn(&self,held:&PlaceFigures)->String {
        let Some(actual)=held.actual else {return String::new();};
        let (low,high)=(held.believed.first().copied().unwrap_or(actual).min(actual),held.believed.last().copied().unwrap_or(actual).max(actual));
        let count=|level:i32|held.believed.iter().filter(|believed|**believed==level).count();
        let most=(low..=high).map(count).max().unwrap_or(0).max(1);
        let mut body=String::new();
        for (index,level) in (low..=high).enumerate() {
            let x=i64::try_from(index).expect("levels fit")*18;let tall=mul_div(i64::try_from(count(level)).expect("a count fits"),30,i64::try_from(most).expect("a count fits"));
            write!(body,"<rect class=\"danger-bar\"{} x=\"{x}\" y=\"{}\" width=\"14\" height=\"{}\"><title>{} take it for level {level}</title></rect><text x=\"{}\" y=\"44\" text-anchor=\"middle\">{level}</text>",if level==actual {" data-actual"} else {""},32-tall,tall.max(1),count(level),x+7).expect("string write");
        }
        let width=i64::from(high-low+1)*18;
        format!("<svg class=\"tl-plot danger\" viewBox=\"0 0 {width} 46\" width=\"{width}\" height=\"46\" role=\"img\" aria-label=\"How dangerous the living take it to be, by level\">{body}</svg>")
    }
    pub(super) fn place_sheet(&self,id:LocationId)->Entry {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        let place:&LocationDef=&content.locations[id.index()];let held=&self.place_figures()[id.index()];
        let ground_word=if place.safe {Word::SafeHaven} else {Word::DangerousGround};
        let people=world.players.len();
        let mut facts=Facts::default().add("Ground",self.mention(ground_word)).add(self.mention_as(Word::LevelBand,"Level band"),level_band(place))
            .add("Visited by",format!("{} of {people} players",held.visitors)).add(format!("Here {}",self.moment.when()),held.here.len());
        if content.floors.len()>1&&let Some(floor)=a2_analysis::floors::of_location(content,id) {facts=facts.add("Floor",floor.number);}
        if let Some(text)=saved.codex.place(id) {facts=facts.add("Described as",super::escape(text));}
        let mut body=facts.html("");
        let mut wide=Facts::default();
        // What lives there, with the numbers its encounters run on.
        if let Some(table)=place.encounter_table {
            let groups=&content.encounter_tables[table.index()].groups;
            let whole:i64=groups.iter().map(|group|i64::from(group.weight)).sum::<i64>().max(1);
            let met=groups.iter().map(|group|format!("{} ×{} <span class=\"meta\">level {}, {} of meetings</span>",self.mention(Ref::Monster(group.monster)),group.count,content.monsters[group.monster.index()].level,a2_analysis::scales::percent(mul_div(i64::from(group.weight),1000,whole)))).collect::<Vec<_>>().join("<br>");
            wide=wide.add("What lives here",format!("{met}<br><span class=\"meta\">{} meetings an hour of hunting; {} groups at once, {} more an hour</span>",place.encounters_per_hour,place.spawn_pool,place.respawn_per_hour));
        }
        if !held.hunters.is_empty() {
            wide=wide.add(format!("Who hunted here most ({} hunts by {})",grouped(u64::from(held.hunts)),plural(i64::try_from(held.hunters.len()).expect("hunters fit"),"person","people")),held.hunters.iter().take(5).map(|(player,hunts,wins)|format!("{} <span class=\"meta\">{hunts} hunts, {wins} fights won</span>",self.mention(Ref::Player(*player)))).collect::<Vec<_>>().join("<br>"));
        }
        if !held.fell.is_empty() {
            let told=held.fell.iter().take(LISTED).map(|(player,at,_)|{
                let story=a2_analysis::why::death_story(world,content,&self.decisions,*player).expect("the dead have a story");
                format!("{} <span class=\"meta\">day {}, {}</span>",self.mention_as(Ref::Death(*player),&self.label(Ref::Player(*player))),at.day(),match (story.monster,story.boss) {(Some(monster),_)=>format!("a {}",self.label(Ref::Monster(monster))),(None,Some(boss))=>self.label(Ref::Boss(boss)),(None,None)=>"not in a fight".into()})
            }).collect::<Vec<_>>().join("<br>");
            wide=wide.add(format!("Died here ({}): who, the day, and of what",held.fell.len()),format!("{told}{}",if held.fell.len()>LISTED {format!("<br>and {} more",held.fell.len()-LISTED)} else {String::new()}));
        }
        // What was found there: chests, waters, views, and the ways that have to be found.
        let mut found=Vec::new();
        for (chest,state) in content.chests.iter().zip(&world.chests).filter(|(chest,_)|chest.location==id) {
            found.push(format!("a chest, {}: {}",escape(&proper_name(&chest.name)),state.opened_by.map_or_else(||"unopened".to_owned(),|by|format!("opened by {}",self.mention(Ref::Player(by))))));
        }
        for (water,state) in content.waters.iter().zip(&world.waters).filter(|(water,_)|water.location==id) {
            let caught:u32=state.tally.caught.iter().flatten().sum();
            found.push(format!("{}, a {}water: {} hours fished, {} fish landed{}; rising here: {}",escape(&proper_name(&water.name)),if water.hidden {"hidden "} else {""},state.tally.hours,caught,match water.named_fish {Some(fish)=>format!(", its named fish {} landed {}",self.mention(Ref::Kind(fish)),plural(i64::from(state.tally.landed),"time","times")),None=>String::new()},water.catches.iter().map(|catch|self.mention(Ref::Kind(catch.fish))).collect::<Vec<_>>().join(", ")));
        }
        let views=world.chronicle.iter().filter(|event|event.location==id&&content.runtime.chronicle_name(event.kind)==Some(ChronicleName::VistaFound)).count();
        for vista in content.vistas.iter().filter(|vista|vista.location==id) {found.push(format!("a view, {}",escape(&proper_name(&vista.name))));}
        if views>0 {found.push(format!("{} of a view here",plural(i64::try_from(views).expect("finds fit"),"finding","findings")));}
        for edge in content.edges.iter().filter(|edge|edge.hidden&&(edge.from==id||edge.to==id)&&!content.is_retired(edge.id)) {
            let other=if edge.from==id {edge.to} else {edge.from};
            if self.reached_location(other) {found.push(format!("a hidden way to {}",self.mention(Ref::Location(other))));}
        }
        if !found.is_empty() {wide=wide.add("To be found here",found.join("<br>"));}
        // What is sold and lived in there.
        let mut kept=Vec::new();
        for vendor in content.vendors.iter().filter(|vendor|vendor.location==id) {
            kept.push(format!("{}{}: {}",escape(&proper_name(&vendor.name)),if vendor.smith {", a smith"} else {""},vendor.stock.iter().take(LISTED).map(|stock|format!("{} <span class=\"meta\">{} col</span>",self.mention(Ref::Kind(stock.item)),stock.price)).collect::<Vec<_>>().join(", ")+&if vendor.stock.len()>LISTED {format!(" and {} more",vendor.stock.len()-LISTED)} else {String::new()}));
        }
        if place.inn_price>0 {kept.push(format!("a bed at the inn for {} col a night",place.inn_price));}
        if let Some(town)=content.towns.iter().find(|town|town.location==id) {kept.push(format!("a tavern, {}",escape(&proper_name(&town.tavern))));}
        let homes:Vec<_>=content.dwellings.iter().zip(&world.dwellings).filter(|(dwelling,_)|dwelling.location==id).collect();
        if !homes.is_empty() {
            let tenants:usize=homes.iter().map(|(_,state)|state.tenants.len()).sum();
            let shared:Vec<String>=self.groups().households.iter().filter(|home|content.dwellings[home.dwelling.index()].location==id).map(|home|self.mention(Ref::Household(home.dwelling))).collect();
            kept.push(format!("{} to live in, {} living in them {}{}",plural(i64::try_from(homes.len()).expect("homes fit"),"home","homes"),tenants,self.moment.when(),if shared.is_empty() {String::new()} else {format!("; households: {}",shared.join(" · "))}));
        }
        if !kept.is_empty() {wide=wide.add("Sold and lived in here",kept.join("<br>"));}
        // How dangerous it is taken to be against how dangerous it is.
        if let Some(actual)=held.actual.filter(|_|!place.safe) {
            let living=world.players.iter().filter(|player|player.is_alive()).count();
            let said=if held.believed.is_empty() {format!("None of the {living} living hold a belief of its danger; it is level {actual}.")} else {
                let middle=held.believed[held.believed.len()/2];
                format!("{} of the {living} living hold a belief of its danger: from level {} to level {}, level {middle} in the middle. It is level {actual}; {} take it for less.",held.believed.len(),held.believed[0],held.believed[held.believed.len()-1],held.underrate())
            };
            wide=wide.add(self.mention_as(Term::Fact(content.runtime.fact(a2_content::runtime::FactName::ZoneDanger).expect("a place with a danger has the fact of it")),"Danger believed and danger there is"),format!("{said}{}",self.danger_drawn(held)));
        }
        body.push_str(&wide.html("wide"));
        // Its own chronicle: the weightiest things recorded there, in the order they happened.
        // The deaths are told above, each with its own sheet.
        let mut told:Vec<&a2_sim::state::ChronicleEvent>=world.chronicle.iter().filter(|event|event.location==id&&content.chronicle_kinds[event.kind.index()].significance>=TOLD_FROM&&!event.actors.is_empty()&&content.runtime.chronicle_name(event.kind)!=Some(ChronicleName::Death)).collect();
        let all=told.len();
        told.sort_by_key(|event|(std::cmp::Reverse(content.chronicle_kinds[event.kind.index()].significance),event.id));
        // Two of one kind at most, so that what happens there every week does not crowd out what happened once.
        let mut of_kind=vec![0usize;content.chronicle_kinds.len()];
        told.retain(|event|{let count=&mut of_kind[event.kind.index()];*count+=1;*count<=2});
        told.truncate(LISTED);told.sort_by_key(|event|event.id);
        if !told.is_empty() {
            body.push_str("<h3>Its own chronicle</h3><ol class=\"story\">");
            for event in &told {write!(body,"<li><span class=\"day\">Day {}</span>{}{}</li>",event.time.day(),self.told_event(event),self.fights(&[event.id],&mut std::collections::BTreeSet::new())).expect("string write");}
            body.push_str("</ol>");
            if all>told.len() {write!(body,"<p class=\"note\">The {} weightiest of {} things of weight recorded here, two of a kind at the most.</p>",told.len(),grouped(u64::try_from(all).expect("events fit"))).expect("string write");}
        }
        let mut tip=vec![self.term_label(Term::Word(ground_word)),level_band(place),format!("{} here",held.here.len())];
        if !held.fell.is_empty() {tip.push(format!("{} died here",held.fell.len()));}
        Entry {kind:"location",eyebrow:proper_name(&place_name(place.kind)),title:self.label(Ref::Location(id)),tip:capital(&tip.join(" · ")),body,attrs:String::new()}
    }
}

/// What the guide's chapter list calls the section.
pub(super) const TITLE:&str="Floors";
