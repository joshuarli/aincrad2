//! `worldlab prose`: how the page's own sentences read, as numbers, and a fixed sample of
//! them as plain text for a person to read. It reads the structures the page is built
//! from (life stories, the tie rows a sheet tells, the chapters) and strips the markup from
//! the few sentences the page only has as markup, so a gate cannot be met by changing how
//! the page is drawn.
use std::collections::{BTreeMap,BTreeSet};
use std::fmt::Write;
use std::time::Instant;
use a2_analysis::{history,scales,stories::StoryLine,told::{Entity,Mentioned}};
use a2_base::ids::PlayerId;
use a2_base::prose::takes_an;
use a2_content::runtime::ScaleName;
use a2_sim::state::Life;
use crate::storage::SavedRun;
use super::person::story::StoryItem;
use super::sheets::{Ctx,Ref};
use super::ties::TOLD;
use super::{assets::Assets,biographies,chapters,rich,current_tab,Standings};
mod html;
mod lint;
mod surfaces;

/// No rung of a scale shown to a reader may hold more than this share of the people or of
/// the ties it reads, in thousandths: a word most of a world shares tells a reader nothing.
const MAX_RUNG_SHARE:u32=600;
/// Gates, as thousandths of what they are measured over.
const MAX_COUNTED_LINES:u32=150;
const MAX_COMMONEST_LINE:u32=200;
/// Distinct sentence shapes in every hundred life lines. The telling began at 56 and the count
/// cannot pass 100, so doubling it was never possible; two thirds of the ceiling is the bar.
const MIN_SHAPES:usize=66;
/// Chronicle kinds that at least one storylet reads, so that the stories told are not drawn from a corner of the world.
const MIN_KINDS_READ:usize=100;
const MAX_MODAL_DESCRIPTORS:u32=150;
/// A storylet matching in more than a tenth of lives is noise.
const MAX_STORYLET_LIVES:u32=100;

/// The sentences of a page that a person reads, with what each is.
#[derive(Default)]
struct Sentences {
    /// Every dated line of every life, in the order the page tells them.
    life:Vec<Sentence>,
    /// The line of each tie row a sheet tells, and the words it reads the standing in.
    ties:Vec<Sentence>,
    chapters:Vec<Sentence>,
}
struct Sentence {text:String,evidence:bool}

/// One measure: what it reads now and what the gate asks of it.
pub struct Measure {pub name:&'static str,pub now:String,pub gate:String,pub met:Option<bool>}

pub struct Prose {pub players:usize,pub seed:u64,pub measures:Vec<Measure>,pub defects:BTreeMap<&'static str,(usize,Option<String>)>,pub chronicle_defects:BTreeMap<&'static str,(usize,Option<String>)>,pub rungs:Vec<String>}

/// Markup removed and the entities it escapes put back: what a reader would read.
pub(super) fn plain(html:&str)->String {
    let mut out=String::with_capacity(html.len());let mut tag=false;
    for letter in html.chars() {
        match letter {'<'=>tag=true,'>' if tag=>tag=false,_ if tag=>{},_=>out.push(letter)}
    }
    out.replace("&amp;","&").replace("&lt;","<").replace("&gt;",">").replace("&quot;","\"").replace("&#x27;","'").replace("&#39;","'")
}

const NUMBER_WORDS:[&str;9]=["four","five","six","seven","eight","nine","ten","eleven","twelve"];
fn is_figure(word:&str)->bool {!word.is_empty()&&word.chars().all(|letter|letter.is_ascii_digit())}
fn is_number(word:&str)->bool {is_figure(word)||NUMBER_WORDS.contains(&word.to_lowercase().as_str())}

/// Whether a line carries a count: a figure, or a number word past three. A day, a level
/// and an age are not counts of anything told.
fn carries_count(text:&str)->bool {
    let raw:Vec<&str>=text.split_whitespace().collect();
    let bare=|token:&str|token.trim_matches(|letter:char|!(letter.is_alphanumeric()||letter=='+')).to_lowercase();
    raw.iter().enumerate().any(|(at,token)| {
        let word=bare(token);
        if NUMBER_WORDS.contains(&word.as_str()) {return true;}
        // A bonus such as "+3" is a grade of a thing, not how many.
        if !is_figure(&word) {return false;}
        let before=at.checked_sub(1).map(|before|bare(raw[before]));
        !matches!(before.as_deref(),Some("day"|"days"|"level"|"levels"|"floor"|"floors"))
    })
}

/// The kinds of grammar defect the gate knows, each a way a template has been seen to go
/// wrong. A defect found by reading is added here with the sentence that showed it.
/// Each looks at the words as written, so a comma between two of them keeps them apart.
const PATTERNS:[(&str,fn(&[&str])->usize);9]=[
    ("count before 'times' and a noun",|raw|raw.windows(3).filter(|run|{
        let (count,noun)=(run[0].trim_matches(|letter:char|!letter.is_alphanumeric()),run[2].trim_matches(|letter:char|!letter.is_alphanumeric()));
        run[1]=="times"&&is_number(count)&&noun.ends_with('s')&&!noun.ends_with("ss")&&!matches!(noun,"as"|"is"|"was"|"this")
    }).count()),
    ("article disagrees with the next word",|raw|raw.windows(2).filter(|run|{
        let article=run[0].to_lowercase();
        let next=run[1].trim_matches(|letter:char|!letter.is_alphanumeric());
        next.chars().next().is_some_and(char::is_alphanumeric)&&((article=="a"&&takes_an(next))||(article=="an"&&!takes_an(next)))&&!(article=="a"&&next.len()==1)
    }).count()),
    ("one with a plural",|raw|raw.windows(2).filter(|run|{
        let noun=run[1].trim_matches(|letter:char|!letter.is_alphanumeric());
        // "1 fights", or "there were 1 recorded ...": the number and the word that agrees with it disagree.
        run[0]=="1"&&(noun.ends_with('s')&&!noun.ends_with("ss")&&!noun.ends_with("us")&&noun.len()>3||noun=="people")||run[0]=="were"&&run[1]=="1"
    }).count()),
    ("zero said as a relief",|raw|raw.windows(3).filter(|run|run[0]=="easing"&&run[1]=="0"&&run[2]=="points").count()),
    ("a list's 'more' before a count",|raw|raw.windows(2).filter(|run|run[0]=="more"&&is_figure(run[1].trim_matches(|letter:char|!letter.is_alphanumeric()))).count()),
    ("a word said twice running",|raw|raw.windows(2).filter(|run|run[0].len()>2&&run[0].eq_ignore_ascii_case(run[1])&&run[0].chars().all(char::is_alphanumeric)&&!matches!(run[0],"had"|"that")).count()),
    ("a name ends in a bare apostrophe",|raw|raw.iter().filter(|word|{
        let word=word.trim_end_matches(|letter:char|matches!(letter,'.'|','|':'|';'));
        word.len()>2&&word.ends_with('\'')&&!word[..word.len()-1].ends_with(['s','S'])
    }).count()),
    ("the same four words twice in one sentence",|raw|{
        const PLAIN:[&str;14]=["the","of","a","an","and","to","in","at","on","for","with","was","were","their"];
        let words:Vec<String>=raw.iter().map(|word|word.trim_matches(|letter:char|!letter.is_alphanumeric()).to_lowercase()).collect();
        (0..words.len().saturating_sub(3)).filter(|at|{
            let run=&words[*at..*at+4];
            !run.iter().all(|word|PLAIN.contains(&word.as_str()))&&run.iter().all(|word|!word.is_empty())
                // Only a name or a title said twice is a defect: a plain phrase may be said twice on purpose.
                &&raw[*at+1..*at+4].iter().any(|word|word.chars().next().is_some_and(char::is_uppercase))
                &&(*at+4..words.len().saturating_sub(3)).any(|later|words[later..later+4]==*run)
        }).count()
    }),
    ("an unfilled token",|raw|raw.iter().filter(|word|word.contains('{')||word.contains('}')).count()),
];

/// How many of each defect a sentence holds.
fn defects(text:&str,into:&mut BTreeMap<&'static str,(usize,Option<String>)>) {
    let raw:Vec<&str>=text.split_whitespace().collect();
    for (name,find) in PATTERNS {
        let hits=find(&raw);
        if hits>0 {let entry=into.entry(name).or_insert((0,None));entry.0+=hits;entry.1.get_or_insert_with(||text.to_owned());}
    }
}

/// What a line is when the lives of a world are compared: its words without the people
/// it names or its figures.
fn shape(text:&str,mentions:&[Mentioned])->String {
    let mut shape=String::new();let mut at=0;
    for mention in mentions.iter().filter(|mention|matches!(mention.entity,Entity::Player(_))) {shape.push_str(&text[at..mention.range.start]);at=mention.range.end;}
    shape.push_str(&text[at..]);shape.retain(|letter|!letter.is_ascii_digit());shape
}

fn share(part:usize,whole:usize)->u32 {if whole==0 {0} else {u32::try_from(part*1000/whole).expect("a share fits")}}
fn permille(share:u32)->String {format!("{}.{}%",share/10,share%10)}

pub fn measure(saved:&SavedRun,render:bool)->Prose {
    let tab=current_tab(saved);
    let (world,content)=(&tab.saved.world,&tab.saved.content);
    let scores=a2_analysis::notability::scores(world,content);
    let ctx=Ctx::new(&tab.saved,Standings::new(&tab.saved),biographies(&tab.saved,&scores)).made_of(Assets::built_in()).standing(tab.moment(),tab.reached,tab.floor,false).telling_since(None);
    let mut sentences=Sentences::default();
    let (mut told_lives,mut doubled)=(0usize,0usize);
    let mut holders=BTreeMap::<String,usize>::new();
    let mut shapes=BTreeSet::<String>::new();
    let mut biography_lines=0usize;
    let mut told_texts=hashbrown::HashSet::<(PlayerId,String)>::new();
    for player in &world.players {
        let items=ctx.story_items(player.id);let nerve=ctx.biographies.nerve(player.id);
        if !items.is_empty()||!nerve.is_empty() {told_lives+=1;}
        for item in &items {if let StoryItem::Line(line)=item {told_texts.insert((player.id,line.text.clone()));}}
        let mut mine=BTreeSet::new();
        let mut covered=BTreeSet::new();
        for item in &items {
            match item {
                StoryItem::Line(line)=>{
                    sentences.life.push(Sentence {text:line.text.clone(),evidence:line.tally||!line.evidence.is_empty()});
                    mine.insert(shape(&line.text,&line.mentions));shapes.insert(shape(&line.text,&line.mentions));biography_lines+=1;
                    covered.extend(line.evidence.iter().filter_map(|event|world.chronicle.get(event.index()).and_then(|event|event.expedition)));
                },
                StoryItem::Outing(expedition)=>sentences.life.push(Sentence {text:ctx.outings.tell(expedition,Some(player.id)).map_or_else(String::new,|(_,told)|told.text),evidence:true}),
            }
        }
        // An outing a line tells and the page also tells as an item of its own is a doubled line.
        doubled+=items.iter().filter(|item|matches!(item,StoryItem::Outing(expedition) if covered.contains(&expedition.id))).count();
        for line in nerve {sentences.life.push(Sentence {text:line.text.clone(),evidence:line.tally||!line.evidence.is_empty()});}
        for shape in mine {*holders.entry(shape).or_default()+=1;}
    }
    let (commonest,commonest_shape)=holders.iter().max_by_key(|(shape,lives)|(**lives,std::cmp::Reverse(shape.to_owned()))).map_or((0,String::new()),|(shape,lives)|(*lives,shape.clone()));
    let lines_told=sentences.life.len();
    let counted=sentences.life.iter().filter(|sentence|carries_count(&sentence.text)).count();
    // The tie rows a sheet tells, each by the arc it has and where it says it stands.
    let mut crowded_shown=0usize;
    let (mut rows,mut cut,mut triples)=(0usize,0usize,BTreeMap::<String,usize>::new());
    for player in &world.players {
        let ties=ctx.ties().of(world,player.id);
        for (_,tale) in ctx.told_ties(player.id,&ties) {
            rows+=1;
            let words:Vec<&str>=tale.told.text.split_whitespace().collect();
            if words.windows(3).any(|run|run[0]=="and"&&run[1].chars().all(|letter|letter.is_ascii_digit())&&run[2].starts_with("more")) {cut+=1;}
            *triples.entry(tale.skeleton.clone()).or_default()+=1;
            if ctx.tie_teller().shows_crowded(&tale.stands) {crowded_shown+=1;}
            sentences.ties.push(Sentence {text:tale.told.text.clone(),evidence:true});
        }
    }
    let modal=triples.values().copied().max().unwrap_or(0);
    // Fame is read on the people rather than on ties.
    let mut fame=BTreeMap::<&'static str,usize>::new();
    for player in &world.players {if let Some((level,_))=ctx.renown_figures(player.id) {*fame.entry(level).or_default()+=1;}}
    let mut rung_notes=Vec::new();
    let mut crowded=crowded_shown;
    for crowding in a2_analysis::ties::descriptor_crowding(world,content) {
        // An over-full rung stays on the sheet; the gate is whether the page shows it as if it told ties apart.
        let held=share(crowding.held as usize,crowding.of as usize);
        rung_notes.push(format!("{}: '{}' reads {} of {} ties{}",crowding.scale,crowding.word,permille(held),crowding.of,if held>MAX_RUNG_SHARE {" — over the limit, so tie rows say it relative to this world"} else {""}));
    }
    if let Some((word,count))=fame.iter().max_by_key(|(word,count)|(**count,std::cmp::Reverse(**word))) {
        let held=share(*count,world.players.len());if held>MAX_RUNG_SHARE {crowded+=1;}
        rung_notes.push(format!("fame: '{word}' reads {} of {} people{}",permille(held),world.players.len(),if held>MAX_RUNG_SHARE {" — over the limit"} else {""}));
    }
    // The chapters, as a reader meets them.
    for chapter in chapters(&tab,&scores) {for paragraph in &chapter.paragraphs {sentences.chapters.push(Sentence {text:plain(&rich(&ctx,&paragraph.text)),evidence:paragraph.counts||!paragraph.evidence.is_empty()});}}
    let mut found=BTreeMap::new();
    for sentence in sentences.life.iter().chain(&sentences.ties).chain(&sentences.chapters) {defects(&sentence.text,&mut found);}
    // Every event of the chronicle in its kind's words, which the page tells wherever it opens one.
    let mut chronicle_found=BTreeMap::new();
    for event in &world.chronicle {defects(&history::sentence(world,event,&[]),&mut chronicle_found);}
    let evidence_missing=sentences.life.iter().chain(&sentences.ties).chain(&sentences.chapters).filter(|sentence|!sentence.evidence).count();
    // Storylets: how many lives each touches, and how much of the chronicle they read.
    let program=&saved.story_program;
    // A storylet is noise by the lives its line is told in, not by the lives it recognises: a shape that is
    // true of many may still be told of few.
    let mut by_pattern=BTreeMap::<u16,BTreeSet<PlayerId>>::new();
    for StoryLine {player,pattern,told,..} in &saved.recognised.lines {
        if told_texts.contains(&(*player,told.text.clone())) {by_pattern.entry(*pattern).or_default().insert(*player);}
    }
    let noisy:Vec<String>=by_pattern.iter().filter(|(_,lives)|share(lives.len(),world.players.len())>MAX_STORYLET_LIVES).map(|(pattern,lives)|format!("{} ({} lives)",program.definition.patterns[usize::from(*pattern)].name,lives.len())).collect();
    let read:BTreeSet<&str>=program.definition.patterns.iter().flat_map(|pattern|pattern.stages.iter().chain(pattern.unless.iter().map(|negative|&negative.stage))).flat_map(|stage|stage.kinds.iter().map(String::as_str)).collect();
    let unjudged=world.expeditions.iter().filter(|outing|!outing.open()&&ctx.outings.tell(outing,None).is_none()).count();
    let mut measures=vec![
        Measure {name:"lives with a told story",now:format!("{told_lives} of {}",world.players.len()),gate:"all".into(),met:Some(told_lives==world.players.len())},
        Measure {name:"dated life lines carrying a count",now:permille(share(counted,lines_told)),gate:format!("under {}",permille(MAX_COUNTED_LINES)),met:Some(share(counted,lines_told)<MAX_COUNTED_LINES)},
        Measure {name:"lives sharing their commonest line",now:format!("{} ({:?})",permille(share(commonest,told_lives)),commonest_shape.trim()),gate:format!("under {}",permille(MAX_COMMONEST_LINE)),met:Some(share(commonest,told_lives)<MAX_COMMONEST_LINE)},
        Measure {name:"ended outings told without a verdict",now:unjudged.to_string(),gate:"0".into(),met:Some(unjudged==0)},
        Measure {name:"outings told twice in one life",now:doubled.to_string(),gate:"0".into(),met:Some(doubled==0)},
        Measure {name:"tie rows cut off with 'and N more'",now:format!("{} ({cut} of {rows})",permille(share(cut,rows))),gate:"0".into(),met:Some(cut==0)},
        Measure {name:"modal tie sentence skeleton, share of told tie rows",now:permille(share(modal,rows)),gate:format!("under {}",permille(MAX_MODAL_DESCRIPTORS)),met:Some(share(modal,rows)<MAX_MODAL_DESCRIPTORS)},
        Measure {name:"crowded words shown as if they told ties apart",now:crowded.to_string(),gate:"0".into(),met:Some(crowded==0)},
        Measure {name:"grammar defect hits in told sentences",now:found.values().map(|(hits,_)|hits).sum::<usize>().to_string(),gate:"0".into(),met:Some(found.is_empty())},
        Measure {name:"grammar defect hits in chronicle sentences",now:chronicle_found.values().map(|(hits,_)|hits).sum::<usize>().to_string(),gate:"0".into(),met:Some(chronicle_found.is_empty())},
        Measure {name:"distinct sentence shapes per 100 life lines",now:format!("{}",shapes.len()*100/biography_lines.max(1)),gate:format!("at least {MIN_SHAPES}"),met:Some(shapes.len()*100/biography_lines.max(1)>=MIN_SHAPES)},
        Measure {name:"told sentences with no evidence",now:evidence_missing.to_string(),gate:"0".into(),met:Some(evidence_missing==0)},
        Measure {name:"storylets matching in over a tenth of lives",now:if noisy.is_empty() {"0".into()} else {format!("{}: {}",noisy.len(),noisy.join(", "))},gate:"0".into(),met:Some(noisy.is_empty())},
        Measure {name:"chronicle kinds a storylet reads",now:format!("{} of {}",read.len(),content.chronicle_kinds.len()),gate:format!("at least {MIN_KINDS_READ}"),met:Some(read.len()>=MIN_KINDS_READ)},
    ];
    if render {
        let started=Instant::now();
        let (html,timings)=super::render_with_timings(saved,Assets::built_in());
        let _=timings;
        measures.push(Measure {name:"size of the page",now:format!("{:.1} MB",html.len() as f64/1_000_000.0),gate:"within 15% of the ST0 baseline".into(),met:None});
        measures.push(Measure {name:"time to render the page",now:format!("{:.1} s",started.elapsed().as_secs_f64()),gate:"within 15% of the ST0 baseline".into(),met:None});
    }
    Prose {players:world.players.len(),seed:saved.meta.seed,measures,defects:found,chronicle_defects:chronicle_found,rungs:rung_notes}
}

impl Prose {
    /// Whether every measure that has a gate is met.
    pub fn passes(&self)->bool {self.measures.iter().all(|measure|measure.met!=Some(false))}
    pub fn render(&self)->String {
        let mut out=String::new();
        writeln!(out,"worldlab prose · seed {} · {} people",self.seed,self.players).expect("string write");
        let width=self.measures.iter().map(|measure|measure.name.len()).max().unwrap_or(0);
        for measure in &self.measures {
            writeln!(out,"{:<width$}  {:<40}  {:<28}  {}",measure.name,measure.now,measure.gate,match measure.met {Some(true)=>"met",Some(false)=>"NOT MET",None=>"recorded"}).expect("string write");
        }
        for (title,defects) in [("grammar defects in told sentences",&self.defects),("grammar defects in chronicle sentences",&self.chronicle_defects)] {
            if defects.is_empty() {continue;}
            writeln!(out,"\n{title}").expect("string write");
            for (name,(hits,example)) in defects {writeln!(out,"  {hits:>6}  {name}\n          e.g. {}",example.as_deref().unwrap_or("")).expect("string write");}
        }
        if !self.rungs.is_empty() {
            writeln!(out,"\nwhat a reader's scales hold").expect("string write");
            for note in &self.rungs {writeln!(out,"  {note}").expect("string write");}
        }
        out
    }
}

/// A fixed sample of what the page tells, as plain text: the world's chapters, the page's
/// list of outings, ten lives with their ties, and every death. Five lives are the
/// highest ranked and five come from a seeded draw, the same for one run every time.
pub fn packet(saved:&SavedRun)->String {
    let tab=current_tab(saved);
    let (world,content)=(&tab.saved.world,&tab.saved.content);
    let scores=a2_analysis::notability::scores(world,content);
    let standings=Standings::new(&tab.saved);
    let order=standings.order.clone();
    let ctx=Ctx::new(&tab.saved,standings,biographies(&tab.saved,&scores)).made_of(Assets::built_in()).standing(tab.moment(),tab.reached,tab.floor,false).telling_since(None);
    let mut out=String::new();
    writeln!(out,"READING PACKET · seed {} · {} people · day {}\n",saved.meta.seed,world.players.len(),world.time.day()).expect("string write");
    writeln!(out,"== THE WORLD ==").expect("string write");
    for chapter in chapters(&tab,&scores) {
        writeln!(out,"\n-- {} --",chapter.title).expect("string write");
        for paragraph in &chapter.paragraphs {writeln!(out,"{}",plain(&rich(&ctx,&paragraph.text))).expect("string write");}
    }
    writeln!(out,"\n== NOTABLE OUTINGS ==").expect("string write");
    for (note,id) in a2_analysis::expeditions::notable(world,content,|_|true,3) {
        writeln!(out,"[{}] day {}: {}",note.title(),ctx.expedition(id).started.day(),plain(&ctx.expedition_line(ctx.expedition(id)))).expect("string write");
    }
    // Five by rank and five by a seeded draw from the rest.
    let mut chosen:Vec<PlayerId>=order.iter().copied().take(5).collect();
    let mut rest:Vec<PlayerId>=world.players.iter().map(|player|player.id).filter(|id|!chosen.contains(id)).collect();
    let mut rng=a2_sim::rng::stream(saved.meta.seed,a2_sim::rng::RngTag::Storylet,2,0);
    for at in (1..rest.len()).rev() {let other=rng.range(0,u32::try_from(at+1).expect("a draw fits")) as usize;rest.swap(at,other);}
    chosen.extend(rest.into_iter().take(5));
    writeln!(out,"\n== TEN LIVES ==").expect("string write");
    for id in chosen {
        let player=&world.players[id.index()];
        writeln!(out,"\n-- {} (rank {}) · {} --",ctx.label(Ref::Player(id)),ctx.standings.players[id.index()].rank,match player.life {Life::Alive=>"alive".to_owned(),Life::Dead {at,..}=>format!("died day {}",at.day())}).expect("string write");
        writeln!(out,"{}",ctx.biographies.opening(id).text).expect("string write");
        for item in ctx.story_items(id) {
            match item {
                StoryItem::Line(line)=>writeln!(out,"{}",line.render(false)).expect("string write"),
                StoryItem::Outing(expedition)=>{let days=ctx.expedition_told(expedition,id).0;writeln!(out,"{days} · {}",ctx.outings.tell(expedition,Some(id)).map_or_else(String::new,|(_,told)|told.text)).expect("string write");},
            }
        }
        for line in ctx.biographies.nerve(id) {writeln!(out,"{}",line.render(false)).expect("string write");}
        let ties=ctx.ties().of(world,id);
        writeln!(out,"  ties:").expect("string write");
        for (_,tale) in ctx.told_ties(id,&ties) {writeln!(out,"    [{}] {}",tale.arc.name(),tale.told.text).expect("string write");}
        let known=a2_analysis::ties::acquaintances(world,id).saturating_sub(TOLD);
        if known>0 {writeln!(out,"    and {known} others they knew by sight").expect("string write");}
    }
    writeln!(out,"\n== EVERY DEATH ==").expect("string write");
    let mut deaths=0;
    for event in world.chronicle.iter().filter(|event|content.chronicle_kinds[event.kind.index()].name=="death") {
        deaths+=1;
        writeln!(out,"day {}: {}",event.time.day(),history::sentence(world,event,&[])).expect("string write");
    }
    if deaths==0 {writeln!(out,"nobody died").expect("string write");}
    out
}

/// The most notable events of a run, each with the parts of its score, or the parts of one event
/// and the causes and rank that explain it.
pub fn notable(saved:&SavedRun,top:usize,explain:Option<u32>)->crate::Result<String> {
    let (world,content)=(&saved.world,&saved.content);
    let reckoning=a2_analysis::notability::Reckoning::new(world,content);
    let mut out=String::new();
    let line=|at:usize|{
        let (event,parts)=(&world.chronicle[at],reckoning.parts(at));
        format!("#{} day {} total {} = rarity {} + consequence {} + stakes {} + novelty {} + closure {}\n    {}\n",event.id.0,event.time.day(),parts.total(),parts.rarity,parts.consequence,parts.stakes,parts.novelty,parts.closure,history::sentence(world,event,&[]))
    };
    match explain {
        Some(id)=>{
            let at=world.chronicle.iter().position(|event|event.id.0==id).ok_or_else(||format!("no event #{id}"))?;
            out.push_str(&line(at));
            let rank=(0..reckoning.len()).filter(|other|reckoning.parts(*other).total()>reckoning.parts(at).total()).count()+1;
            writeln!(out,"ranks {rank} of {} events",reckoning.len())?;
            for cause in history::Causes::new(world).direct(&world.chronicle[at]) {
                if let Some(c)=world.chronicle.iter().position(|event|event.id==cause) {write!(out,"caused by {}",line(c))?;}
            }
        }
        None=>{
            let mut order:Vec<usize>=(0..reckoning.len()).collect();
            order.sort_by_key(|at|(std::cmp::Reverse(reckoning.parts(*at).total()),*at));
            for at in order.into_iter().take(top) {out.push_str(&line(at));}
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text:&str)->Vec<&'static str> {let mut into=BTreeMap::new();defects(text,&mut into);into.into_keys().collect()}

    #[test]
    fn each_known_defect_is_found_in_the_sentence_that_showed_it() {
        assert_eq!(found("Put heart back into Keita in eleven times fights."),["count before 'times' and a noun"]);
        assert_eq!(found("Walked into 26 traps: a alarm wire, snare and pit."),["article disagrees with the next word"]);
        assert_eq!(found("There were 1 recorded successful upgrades for another player."),["one with a plural"]);
        assert_eq!(found("discovered a leaf, easing 0 points of strain."),["zero said as a relief"]);
        assert_eq!(found("Broke under dark and one more 20 times."),["a list's 'more' before a count"]);
        assert_eq!(found("Went to the the hall."),["a word said twice running"]);
        assert_eq!(found("met a turn of fortune, with a lean of {second} per thousand."),["an unfilled token"]);
    }

    #[test]
    fn a_comma_or_a_sound_keeps_good_sentences_clear() {
        for good in ["broke faith with them 6 times, days 20–27","Walked into an alarm wire, a pit and a one-way door.","easing 1 point of strain","Throne, Throne Approach","won 1 fight","in 53 fights"] {
            assert!(found(good).is_empty(),"{good} is not a defect: {:?}",found(good));
        }
    }

    #[test]
    fn a_count_is_a_figure_or_a_number_word_past_three() {
        assert!(carries_count("fought 5 fights")&&carries_count("in eleven fights")&&carries_count("a party of 2"));
        assert!(!carries_count("fought three fights, twice")&&!carries_count("on day 12 at level 5, with the +3 sword")&&!carries_count("a 7-year-old"));
    }
}

/// Every surface of every tab written as plain text under `dir`, one file for each, so that a
/// person can read exactly what the measures read.
pub fn dump(saved:&SavedRun,dir:&std::path::Path)->crate::Result<()> {
    let rendered=surfaces::render(saved);
    for surface in &rendered.surfaces {
        let folder=dir.join(&surface.tab).join(surface.group.replace(' ',"-"));
        std::fs::create_dir_all(&folder)?;
        let name:String=surface.name.chars().map(|letter|if letter.is_ascii_alphanumeric()||letter=='-' {letter} else {'_'}).take(60).collect();
        let file=match surface.chapter {Some(at)=>format!("{at:02}-{name}.txt"),None=>format!("{name}.txt")};
        std::fs::write(folder.join(file),surfaces::dump(surface))?;
    }
    Ok(())
}
