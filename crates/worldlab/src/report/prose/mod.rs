//! `worldlab prose`: how the page's own sentences read, as numbers, and a fixed sample of
//! them as plain text for a person to read.
//!
//! The measures judge what a reader is shown. The finished markup of every surface of every tab
//! (each chapter, each panel, each sheet of the library) is read back as lines, and the lines
//! are held to lints for vague referents and machine tokens, counted for what they repeat, and
//! checked against the chronicle for what they claim. What the page is built from (the lines of
//! each life, the tie rows, the outings) is measured beside it, and the Rust sentence frames of
//! the report are rendered at several counts from its source. A gate cannot be met by changing
//! how the page is drawn.
use std::collections::BTreeMap;
use std::fmt::Write;
use std::time::Instant;
use a2_analysis::history;
use a2_base::ids::PlayerId;
use a2_base::prose::takes_an;
use a2_sim::state::Life;
use crate::storage::SavedRun;
use super::person::story::StoryItem;
use super::sheets::{Ctx,Ref};
use super::ties::TOLD;
use super::{assets::Assets,biographies,chapters,rich,current_tab,Standings};
mod frames;
mod html;
mod language;
mod lint;
pub mod motive;
mod redundancy;
mod structure;
mod surfaces;
mod table;
mod text;
mod truth;
pub use table::{Report,Status};

/// Markup removed and the entities it escapes put back: what a reader would read.
pub(super) fn plain(html:&str)->String {
    let mut out=String::with_capacity(html.len());let mut tag=false;
    for letter in html.chars() {
        match letter {'<'=>tag=true,'>' if tag=>tag=false,_ if tag=>{},_=>out.push(letter)}
    }
    out.replace("&amp;","&").replace("&lt;","<").replace("&gt;",">").replace("&quot;","\"").replace("&#x27;","'").replace("&#39;","'")
}

pub(super) const MAX_COUNTED_LIFE_LINES:u32=250;
fn is_figure(word:&str)->bool {!word.is_empty()&&word.chars().all(|letter|letter.is_ascii_digit())}
fn is_number(word:&str)->bool {is_figure(word)||text::is_number_word(word)}

fn carries_count(text:&str)->bool {
    let raw:Vec<&str>=text.split_whitespace().collect();
    let bare=|token:&str|token.trim_matches(|letter:char|!(letter.is_alphanumeric()||letter=='+')).to_lowercase();
    if text::has_quantity_word(text) {return true;}
    raw.iter().enumerate().any(|(at,token)| {
        let word=bare(token);
        if !is_figure(&word) {return false;}
        let before=at.checked_sub(1).map(|before|bare(raw[before]));
        !matches!(before.as_deref(),Some("day"|"days"|"level"|"levels"|"floor"|"floors"))
    })
}

fn counted_life_line(text:&str)->bool {carries_count(text)||text::has_quantity_word(text)}

fn counted_life_share_passes(counted:usize,total:usize)->bool {
    let share=if total==0 {0} else {u32::try_from(counted*1000/total).expect("a share fits")};
    share<MAX_COUNTED_LIFE_LINES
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
                &&raw[*at..*at+4].iter().filter(|word|word.chars().next().is_some_and(char::is_uppercase)).count()==1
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

fn sentence_defects(text:&str,into:&mut BTreeMap<&'static str,(usize,Option<String>)>) {
    for sentence in text::sentences(text) {defects(&sentence,into);}
}


/// The kebab-case ids of the run's content and the proper names it uses, for the lints that
/// must tell an engine's word from an English one and a name from a label.
fn lexicon(saved:&SavedRun)->lint::Words {
    let content=&saved.content;
    let mut words=lint::Words::default();
    let mut ids=|names:&mut dyn Iterator<Item=&String>|words.ids.extend(names.filter(|name|name.contains('-')).cloned());
    ids(&mut content.chronicle_kinds.iter().map(|kind|&kind.name));
    ids(&mut content.goals.iter().map(|goal|&goal.name));
    ids(&mut content.methods.iter().map(|method|&method.name));
    ids(&mut content.careers.iter().map(|career|&career.name));
    ids(&mut content.traits.iter().map(|known|&known.name));
    ids(&mut content.considerations.iter().map(|known|&known.name));
    ids(&mut content.skills.iter().map(|known|&known.name));
    ids(&mut content.facts.iter().map(|known|&known.name));
    ids(&mut content.commitment_kinds.iter().map(|known|&known.name));
    ids(&mut content.memory_kinds.iter().map(|known|&known.name));
    ids(&mut content.verbs.iter().map(|known|&known.name));
    ids(&mut content.habits.iter().map(|known|&known.name));
    ids(&mut content.conditions.iter().map(|known|&known.name));
    ids(&mut content.storylets.iter().map(|known|&known.name));
    ids(&mut content.items.iter().map(|known|&known.name));
    words.readable.extend(content.traits.iter().map(|known|known.title.to_lowercase()).filter(|title|title.contains('-')));
    words.names.extend(content.names.iter().cloned());
    words.names.extend(content.locations.iter().map(|place|place.name.clone()));
    words.names.extend(content.bosses.iter().map(|boss|boss.name.clone()));
    words.names.extend(content.monsters.iter().map(|monster|monster.name.clone()));
    words.names.extend(content.items.iter().map(|item|super::proper_name(&item.name)));
    words.names.extend(content.waters.iter().map(|water|super::proper_name(&water.name)));
    words.names.sort_by_key(|name|std::cmp::Reverse(name.len()));
    words.names.dedup();
    words
}

/// The share of the company rows the page lists that name a creature, boss, item or fact.
fn company_specificity(rendered:&surfaces::Rendered)->(usize,usize) {
    let (mut specific,mut told)=(0,0);
    for surface in rendered.surfaces.iter().filter(|surface|surface.group=="companies") {
        for block in surface.blocks.iter().filter(|block|block.class.split_whitespace().any(|class|class=="row")&&block.class.split_whitespace().any(|class|class=="dated")) {
            told+=1;
            specific+=usize::from(block.links.iter().any(|link|link.target.starts_with(['b','m','k','g','s','f','w'])&&!link.target.contains('-')));
        }
    }
    (specific,told)
}

#[cfg(unix)]
fn stand_in_root(root:&std::path::Path,code:&str)->crate::Result<std::path::PathBuf> {
    let source=root.canonicalize()?;
    let key=format!("{}\n{code}",source.to_string_lossy());
    let name=a2_sim::world::hex(blake3::hash(key.as_bytes()).as_bytes());
    let dir=std::env::temp_dir().join("worldlab-prose").join(&name[..16]);
    std::fs::create_dir_all(&dir)?;
    for entry in std::fs::read_dir(&source)? {
        let entry=entry?;
        if entry.file_name()=="economy-days.bin"||entry.file_name()==crate::decisions::REPLAYED_FILE {continue;}
        let link=dir.join(entry.file_name());
        if std::fs::read_link(&link).is_ok_and(|target|target==entry.path()) {continue;}
        if std::fs::symlink_metadata(&link).is_ok() {std::fs::remove_file(&link)?;}
        std::os::unix::fs::symlink(entry.path(),&link)?;
    }
    Ok(dir)
}

#[cfg(unix)]
pub fn stand_in_for_the_run(saved:&mut SavedRun)->crate::Result<()> {
    let code=crate::storage::code_identity()?;
    saved.root=stand_in_root(&saved.root,&code)?;
    Ok(())
}

/// Measures the page. With `render` the whole page is made, tab by tab, and its surfaces are
/// read; without it only the structures the page is built from are.
pub fn measure(saved:&SavedRun,render:bool)->Report {
    let started=Instant::now();
    let mut report=Report {seed:saved.meta.seed,players:saved.world.players.len(),rendered:render,..Report::default()};
    let stamp=|report:&mut Report,phase:&str,since:&mut Instant| {report.timings.push((phase.to_owned(),u64::try_from(since.elapsed().as_millis()).expect("a duration fits")));*since=Instant::now();};
    let mut since=Instant::now();
    structure::measure(saved,&mut report);
    stamp(&mut report,"structure",&mut since);
    motive::measure(saved,&mut report);
    stamp(&mut report,"motive",&mut since);
    if render {
        let (rendered,tabs)=surfaces::render(saved);
        stamp(&mut report,"render",&mut since);
        let words=lexicon(saved);let names=text::Names::of(saved);
        language::measure(&rendered,&words,&mut report);
        stamp(&mut report,"language",&mut since);
        redundancy::measure(saved,&rendered,&names,&mut report);
        stamp(&mut report,"redundancy",&mut since);
        truth::measure(&tabs,&rendered,&names,&mut report);
        stamp(&mut report,"truth",&mut since);
        let (specific,told)=company_specificity(&rendered);
        if let Some(row)=report.rows.iter_mut().find(|row|row.id=="specificity") {row.values.push(("companies".into(),table::Cell::share(specific,told)));}
    }
    if let Some(row)=report.rows.iter_mut().find(|row|row.id=="specificity") {
        let worst=row.best();
        let (fix,passed)=("P0.5, P0.6, P3",worst>=i64::try_from(structure::MIN_SPECIFIC).expect("a share fits"));
        row.status=if passed {Status::Pass} else {Status::Fail};
        row.fix=(!passed).then_some(fix);
    }
    frames::measure(&mut report);
    stamp(&mut report,"frames",&mut since);
    report.timings.push(("total".to_owned(),u64::try_from(started.elapsed().as_millis()).expect("a duration fits")));
    report
}

/// Every surface of every tab written as plain text under `dir`, one file for each, so that a
/// person can read exactly what the measures read.
pub fn dump(saved:&SavedRun,dir:&std::path::Path)->crate::Result<()> {
    let (rendered,_)=surfaces::render(saved);
    for surface in &rendered.surfaces {
        let folder=dir.join(&surface.tab).join(surface.group.replace(' ',"-"));
        std::fs::create_dir_all(&folder)?;
        let name:String=surface.name.chars().map(|letter|if letter.is_ascii_alphanumeric()||letter=='-' {letter} else {'_'}).take(60).collect();
        let file=match surface.chapter {Some(at)=>format!("{at:02}-{name}.txt"),None=>format!("{name}.txt")};
        std::fs::write(folder.join(file),surfaces::dump(surface))?;
    }
    Ok(())
}

/// A fixed sample of what the page tells, as plain text: the world's chapters, the page's
/// list of outings, ten lives with their ties, and every death. Five lives are the
/// highest ranked and five come from a seeded draw, the same for one run every time.
pub fn packet(saved:&SavedRun)->String {
    let tab=current_tab(saved,std::sync::Arc::new(super::told::Told::new(saved)));
    let (world,content)=(&tab.saved.world,&tab.saved.content);
    let scores=a2_analysis::notability::scores(world,content);
    let standings=Standings::at(&tab.saved,&tab.tiers);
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
    for (note,id) in a2_analysis::expeditions::notable(world,content,ctx.outings.chronicled(),|_|true,3) {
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
    fn repeated_company_names_do_not_count_as_repeated_phrases() {
        assert!(found("Aoi Nakamura and Takumi Yamazaki made a pact between Lantern Company of the West Gate and Lantern Company of the East Gate.").is_empty(),"{:?}",found("Aoi Nakamura and Takumi Yamazaki made a pact between Lantern Company of the West Gate and Lantern Company of the East Gate."));
        assert_eq!(found("They thought well of Ducker and they thought well of Ducker."),["the same four words twice in one sentence"]);
    }

    #[test]
    fn repeated_names_in_separate_sentences_are_not_a_grammar_defect() {
        let text="Sota Abe heard that Aoi Nakamura and Takumi Nakamura were having an affair. The next day, Honoka Matsumoto heard that Aoi Nakamura and Takumi Nakamura were having an affair.";
        let mut into=BTreeMap::new();sentence_defects(text,&mut into);
        assert!(!into.contains_key("the same four words twice in one sentence"));
        assert_eq!(found("They thought well of Ducker and they thought well of Ducker."),["the same four words twice in one sentence"]);
    }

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
    fn company_specificity_reads_dated_company_rows() {
        let surface=surfaces::Surface {
            tab:"world".into(),served:vec!["world".into()],group:"companies",name:"companies".into(),voice:surfaces::Voice::Told,
            blocks:vec![
                html::Block {class:"row dated".into(),links:vec![html::Link {target:"b12".into(),..html::Link::default()}],..html::Block::default()},
                html::Block {class:"row dated".into(),links:vec![html::Link {target:"c12".into(),..html::Link::default()}],..html::Block::default()},
            ],chapter:None,head:None,
        };
        let rendered=surfaces::Rendered {surfaces:vec![surface],tabs:Vec::new()};
        assert_eq!(company_specificity(&rendered),(1,2));
    }

    #[test]
    fn an_exact_number_word_is_a_count_but_a_day_level_or_age_is_not() {
        assert!(carries_count("fought three fights")&&carries_count("fought 5 fights")&&carries_count("in eleven fights")&&carries_count("a party of 2"));
        assert!(!carries_count("on day 12 at level 5, with the +3 sword")&&!carries_count("a 7-year-old"));
        assert!(!carries_count("Turned down proposals from Hina and Hayato, every one of whom had broken their word first")&&!carries_count("They married Harry Two in Town of Beginnings"));
    }

    #[cfg(unix)]
    #[test]
    fn a_relative_run_root_links_to_its_resolved_files() {
        let cwd=std::env::current_dir().unwrap();
        let source=cwd.join(format!(".work/tmp/worldlab-prose-relative-{}",std::process::id()));
        std::fs::create_dir_all(&source).unwrap();
        std::fs::write(source.join("chronicle.bin"),b"history").unwrap();
        let relative=source.strip_prefix(&cwd).unwrap();
        let stand_in=stand_in_root(relative,&format!("test-{}",std::process::id())).unwrap();
        let link=stand_in.join("chronicle.bin");
        assert!(std::fs::read_link(&link).unwrap().is_absolute());
        assert_eq!(std::fs::read(&link).unwrap(),b"history");
        std::fs::remove_dir_all(stand_in).unwrap();
        std::fs::remove_dir_all(source).unwrap();
    }

    #[test]
    fn the_counted_life_limit_is_strictly_below_one_quarter() {
        assert!(counted_life_share_passes(1,5));
        assert!(!counted_life_share_passes(1,4));
        assert!(counted_life_share_passes(0,0));
    }
}
