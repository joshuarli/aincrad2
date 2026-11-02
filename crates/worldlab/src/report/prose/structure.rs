//! Measures taken on the structures the page is built from, for the world as it ended: the
//! lines of each life, the tie rows a sheet tells, the outings and what the chronicle holds that
//! none of them tell. They need no rendering, so `--no-render` still has them.
use std::collections::{BTreeMap,BTreeSet};
use a2_analysis::{history,notability,stories::StoryLine,told::{Entity,Mentioned,Told}};
use a2_analysis::verdicts::Beat;
use a2_base::ids::{EventId,PlayerId};
use a2_sim::expedition::Expedition;
use crate::storage::SavedRun;
use super::super::person::story::StoryItem;
use super::super::{assets::Assets,biographies,chapters,current_tab,rich,Standings};
use super::super::sheets::Ctx;
use super::table::{Cell,Report,Row};
use super::{defects,plain,text};

/// No rung of a scale shown to a reader may hold more than this share of the people or of
/// the ties it reads, in thousandths: a word most of a world shares tells a reader nothing.
const MAX_RUNG_SHARE:u32=600;
/// Gates, as thousandths of what they are measured over.
const MAX_COMMONEST_LINE:u32=200;
/// The largest share of the told outings one verdict, and one beat, may have.
const MAX_VERDICT_SHARE:usize=600;
const MAX_BEAT_SHARE:usize=400;
/// The least share of told outing, company and tie sentences that name something beyond who and where.
pub const MIN_SPECIFIC:usize=800;
/// The share of the most notable events with something at stake that a life, a tie or an outing must tell.
const MIN_RECALL:usize=950;
/// Distinct sentence shapes in every hundred life lines. The telling began at 56 and the count
/// cannot pass 100, so doubling it was never possible; two thirds of the ceiling is the bar.
const MIN_SHAPES:usize=66;
/// Chronicle kinds that at least one storylet reads, so that the stories told are not drawn from a corner of the world.
const MIN_KINDS_READ:usize=100;
const MAX_MODAL_DESCRIPTORS:u32=150;
/// A storylet matching in more than a tenth of lives is noise.
const MAX_STORYLET_LIVES:u32=100;
/// What an event must put at stake to be one a life must tell or count: a line that tells one is exempt from the
/// gates that count how many lives share a line or a storylet, which every world has some of for its weddings and deaths.
const MANDATORY_STAKES:u16=a2_base::calibration::highlights::MANDATORY_STAKES;
/// The most characters a life story holds on average: its lines, its outings, its nerve and its close.
const MAX_STORY_CHARS:usize=600;

fn share(part:usize,whole:usize)->u32 {if whole==0 {0} else {u32::try_from(part*1000/whole).expect("a share fits")}}
fn permille(share:u32)->String {format!("{}.{}%",share/10,share%10)}

/// What a line is when the lives of a world are compared: its words without the people
/// it names or its figures.
fn shape(text:&str,mentions:&[Mentioned])->String {
    let mut shape=String::new();let mut at=0;
    for mention in mentions.iter().filter(|mention|matches!(mention.entity,Entity::Player(_))) {shape.push_str(&text[at..mention.range.start]);at=mention.range.end;}
    shape.push_str(&text[at..]);shape.retain(|letter|!letter.is_ascii_digit());shape
}

/// Whether a told sentence names a thing beyond who and where: a person who is not one of its
/// subjects, a creature, a boss or something carried. A place never makes a sentence specific.
fn names_beyond(told:&Told,subjects:&[PlayerId])->bool {
    told.mentions.iter().any(|mention|match mention.entity {
        Entity::Player(who)=>!subjects.contains(&who),
        Entity::Boss(_)|Entity::Monster(_)|Entity::Kind(_)|Entity::Gear(_)=>true,
        _=>false,
    })
}

/// The verdict and the beat an outing was told by, as the words a reader could count.
fn beat_name(content:&a2_content::Content,beat:&Beat)->String {
    if let Beat::Cost {hardest:Some(met),..}=beat {
        return format!("Cost against {}",content.monsters[met.monster.index()].name);
    }
    let said=format!("{beat:?}");
    // A beat may be a bare name, a tuple or a struct; its kind is the leading word.
    let name=said.split(|c:char|!c.is_alphanumeric()).next().unwrap_or_default();
    match said.strip_prefix(name).and_then(|rest|rest.strip_prefix('(')) {
        Some(inside) if name=="Turned"=>format!("{name}-{}",inside.trim_end_matches(')')),
        _=>name.to_owned(),
    }
}

struct Sentence {text:String,evidence:bool}

/// The defects in every event of the chronicle told in its kind's words. Each worker takes a run of the
/// chronicle and the runs are put together in order, so the first example is the same every time.
fn chronicle_defects(world:&a2_sim::World)->BTreeMap<&'static str,(usize,Option<String>)> {
    let workers=std::thread::available_parallelism().map_or(1,usize::from).min(8);
    let size=world.chronicle.len().div_ceil(workers).max(1);
    let parts:Vec<BTreeMap<&'static str,(usize,Option<String>)>>=std::thread::scope(|scope| {
        let len=world.chronicle.len();
        let handles:Vec<_>=(0..len).step_by(size).map(|start|world.chronicle.range(start..(start+size).min(len))).map(|run|scope.spawn(move || {
            let mut found=BTreeMap::new();
            for event in run {defects(&history::sentence(world,event,&[]),&mut found);}
            found
        })).collect();
        handles.into_iter().map(|handle|handle.join().expect("a worker reads its run of the chronicle")).collect()
    });
    let mut merged=BTreeMap::<&'static str,(usize,Option<String>)>::new();
    for part in parts {
        for (name,(count,example)) in part {
            let entry=merged.entry(name).or_insert((0,None));
            entry.0+=count;
            if entry.1.is_none() {entry.1=example;}
        }
    }
    merged
}

/// One tab's worth of structure: the world as it ended.
pub fn measure(saved:&SavedRun,report:&mut Report) {
    let tab=current_tab(saved,std::sync::Arc::new(super::super::told::Told::new(saved)));
    let (world,content)=(&tab.saved.world,&tab.saved.content);
    let reckoning=a2_analysis::notability::Reckoning::new(world,content);
    let scores=reckoning.scores();
    let ctx=Ctx::new(&tab.saved,Standings::new(&tab.saved),biographies(&tab.saved,&scores)).made_of(Assets::built_in()).standing(tab.moment(),tab.reached,tab.floor,false).telling_since(None);
    let mut life=Vec::<Sentence>::new();let mut ties=Vec::<Sentence>::new();let mut chaptered=Vec::<Sentence>::new();
    let (mut told_lives,mut doubled)=(0usize,0usize);
    let mut holders=BTreeMap::<String,usize>::new();
    let mut shapes=BTreeSet::<String>::new();let mut shape_counts=BTreeMap::<String,usize>::new();
    let mut biography_lines=0usize;
    let mut told_texts=hashbrown::HashSet::<(PlayerId,String)>::new();
    // What each person's life and ties tell, by event, for the recall of the notable.
    let mut told_of:Vec<BTreeSet<EventId>>=vec![BTreeSet::new();world.players.len()];
    let mut variety=Vec::<usize>::new();
    let mut lives_without_stake=0usize;
    // The words of each told life, the felt clauses and whether each is read from an event of its person's, and the lives padded past two sentences.
    let mut lengths=Vec::<usize>::new();let (mut felt_total,mut felt_grounded,mut highlights)=(0usize,0usize,0usize);
    let tells_stakes=|events:&[EventId]|events.iter().any(|event|world.chronicle.get(event.index()).is_some_and(|event|world.telling.stakes(event.kind)>=MANDATORY_STAKES));
    for player in &world.players {
        let items=ctx.story_items(player.id);let nerve=ctx.biographies.nerve(player.id);
        if !items.is_empty()||!nerve.is_empty() {told_lives+=1;}
        for item in &items {if let StoryItem::Line(line)=item {told_texts.insert((player.id,line.text.clone()));}}
        let mut mine=BTreeSet::new();
        let mut covered=BTreeSet::new();
        let mut staked=false;let mut kinds_here=Vec::<String>::new();
        let (mut chars,mut sentences)=(0usize,0usize);
        for item in &items {
            match item {
                StoryItem::Line(line)=>{
                    life.push(Sentence {text:line.text.clone(),evidence:line.tally||!line.evidence.is_empty()});
                    // A line that tells a wedding, a death or another event that put something at stake is as alike across lives as the world is.
                    if !tells_stakes(&line.evidence) {mine.insert(text::masked(&line.text));}
                    if !tells_stakes(&line.evidence) {*shape_counts.entry(shape(&line.text,&line.mentions)).or_default()+=1;shapes.insert(shape(&line.text,&line.mentions));biography_lines+=1;}
                    chars+=line.text.chars().count();sentences+=1;highlights+=usize::from(!line.tally);
                    if let Some(felt)=line.felt {
                        felt_total+=1;
                        felt_grounded+=usize::from(felt.who()==player.id&&line.evidence.contains(&felt.event())&&world.chronicle.get(felt.event().index()).is_some_and(|event|event.id==felt.event()&&event.actors.contains(&felt.who())));
                    }
                    covered.extend(line.evidence.iter().filter_map(|event|world.chronicle.get(event.index()).and_then(|event|event.expedition)));
                    told_of[player.id.index()].extend(line.evidence.iter().copied());
                    kinds_here.push(line.evidence.first().map_or(if line.tally {"tally".to_owned()} else {"none".to_owned()},|event|content.chronicle_kinds[world.chronicle[event.index()].kind.index()].name.clone()));
                    staked|=line.evidence.iter().any(|event|world.telling.stakes(world.chronicle[event.index()].kind)>0);
                },
                StoryItem::Outing(expedition)=>{
                    life.push(Sentence {text:ctx.outings.tell(expedition,Some(player.id)).map_or_else(String::new,|(_,told)|told.text),evidence:true});
                    chars+=life.last().map_or(0,|sentence|sentence.text.chars().count());sentences+=1;
                    told_of[player.id.index()].extend(world.chronicle.iter().filter(|event|event.expedition==Some(expedition.id)).map(|event|event.id));
                },
            }
        }
        // An outing a line tells and the page also tells as an item of its own is a doubled line.
        doubled+=items.iter().filter(|item|matches!(item,StoryItem::Outing(expedition) if covered.contains(&expedition.id))).count();
        for line in nerve {
            chars+=line.text.chars().count();sentences+=1;
            life.push(Sentence {text:line.text.clone(),evidence:line.tally||!line.evidence.is_empty()});
            told_of[player.id.index()].extend(line.evidence.iter().copied());
            staked|=line.evidence.iter().any(|event|world.telling.stakes(world.chronicle[event.index()].kind)>0);
        }
        // The close is a sentence of the story; a life with no stake in it is plainly told in two, its work and its close.
        if let Some(closing)=ctx.biographies.closing(player.id) {chars+=closing.text.chars().count();sentences+=1;}
        if !items.is_empty()||!nerve.is_empty() {lengths.push(chars);}
        lives_without_stake+=usize::from(!staked&&sentences>2);
        // How varied the kinds of event are that a life tells, as a share of its lines.
        if kinds_here.len()>=3 {variety.push(kinds_here.iter().collect::<BTreeSet<_>>().len()*100/kinds_here.len());}
        for shape in mine {*holders.entry(shape).or_default()+=1;}
    }
    let (commonest,commonest_shape)=holders.iter().max_by_key(|(shape,lives)|(**lives,std::cmp::Reverse(shape.to_owned()))).map_or((0,String::new()),|(shape,lives)|(*lives,shape.clone()));
    let lines_told=life.len();
    let quantifiers=life.iter().filter(|sentence|text::has_fog_word(&sentence.text)).count();
    let counting=life.iter().filter(|sentence|super::counted_life_line(&sentence.text)).count();
    let (mut rows,mut cut,mut triples)=(0usize,0usize,BTreeMap::<String,usize>::new());
    let (mut tie_specific,mut tie_told)=(0usize,0usize);
    let mut nonspecific_ties=BTreeMap::<String,(usize,String)>::new();
    for player in &world.players {
        let found=ctx.ties().of(world,player.id);
        for (tie,tale) in ctx.told_ties(player.id,&found) {
            rows+=1;
            told_of[player.id.index()].extend(tale.evidence.iter().copied());
            let words:Vec<&str>=tale.told.text.split_whitespace().collect();
            if words.windows(3).any(|run|run[0]=="and"&&run[1].chars().all(|letter|letter.is_ascii_digit())&&run[2].starts_with("more")) {cut+=1;}
            *triples.entry(tale.skeleton.clone()).or_default()+=1;
            tie_told+=1;
            let specific=names_beyond(&tale.told,&[player.id,tie.other]);
            tie_specific+=usize::from(specific);
            if !specific {let found=nonspecific_ties.entry(tale.skeleton.clone()).or_insert((0,tale.told.text.clone()));found.0+=1;}
            ties.push(Sentence {text:tale.told.text.clone(),evidence:true});
        }
    }
    if !nonspecific_ties.is_empty() {
        let mut examples:Vec<_>=nonspecific_ties.into_iter().collect();
        examples.sort_by_key(|(skeleton,(count,_))|(std::cmp::Reverse(*count),skeleton.clone()));
        report.notes.push(format!("tie sentences without a named detail by pattern: {}",examples.iter().take(12).map(|(skeleton,(count,text))|format!("{skeleton} ({count}): {text}")).collect::<Vec<_>>().join("; ")));
    }
    let modal=triples.values().copied().max().unwrap_or(0);
    // Fame is read on the people rather than on ties.
    let mut fame=BTreeMap::<String,usize>::new();
    for player in &world.players {if let Some(shown)=ctx.fame_figure(player.id) {*fame.entry(shown).or_default()+=1;}}
    let mut crowded=0usize;
    for crowding in a2_analysis::ties::descriptor_crowding(world,content) {
        // An over-full rung stays on the sheet; the gate is whether the page shows it as if it told ties apart.
        let held=share(crowding.held as usize,crowding.of as usize);
        report.rungs.push(format!("{}: '{}' reads {} of {} ties{}",crowding.scale,crowding.word,permille(held),crowding.of,if held>MAX_RUNG_SHARE {" — over the limit, so tie rows say it relative to this world"} else {""}));
    }
    if let Some((word,count))=fame.iter().max_by_key(|(word,count)|(**count,std::cmp::Reverse(word.as_str()))) {
        let held=share(*count,world.players.len());if held>MAX_RUNG_SHARE {crowded+=1;}
        report.rungs.push(format!("fame: '{word}' reads {} of {} people{}",permille(held),world.players.len(),if held>MAX_RUNG_SHARE {" — over the limit"} else {""}));
    }
    // The chapters, as a reader meets them.
    for chapter in chapters(&tab,&scores) {
        for paragraph in &chapter.paragraphs {
            let named=paragraph.text.split('\0').filter_map(|token| {
                let raw=token.strip_prefix('P').or_else(||token.strip_prefix('D'))?.split(':').next()?;
                raw.parse::<u32>().ok().map(PlayerId)
            });
            for who in named {
                for id in &paragraph.evidence {
                    if world.chronicle.get(id.index()).is_some_and(|event|event.id==*id&&event.actors.contains(&who)) {
                        told_of[who.index()].insert(*id);
                    }
                }
            }
            chaptered.push(Sentence {text:plain(&rich(&ctx,&paragraph.text)),evidence:paragraph.claimless||!paragraph.evidence.is_empty()});
        }
    }
    let mut found=BTreeMap::new();
    for sentence in life.iter().chain(&ties).chain(&chaptered) {super::sentence_defects(&sentence.text,&mut found);}
    for (name,(hits,example)) in &found {report.notes.push(format!("told-sentence defect, {name} ({hits}): {}",example.as_deref().unwrap_or_default()));}
    // Every event of the chronicle in its kind's words, which the page tells wherever it opens one.
    let chronicle_found=chronicle_defects(world);
    for (name,(hits,example)) in &chronicle_found {report.notes.push(format!("chronicle-sentence defect, {name} ({hits}): {}",example.as_deref().unwrap_or_default()));}
    let ungrounded:Vec<&str>=life.iter().chain(&ties).chain(&chaptered).filter(|sentence|!sentence.evidence).map(|sentence|sentence.text.as_str()).collect();
    let evidence_missing=ungrounded.len();
    if evidence_missing>0 {report.notes.push(format!("told sentences without evidence ({evidence_missing}): {}",ungrounded.iter().take(3).copied().collect::<Vec<_>>().join("; ")));}
    // Storylets: how many lives each touches, and how much of the chronicle they read.
    let program=&saved.story_program;
    // A storylet is noise by the lives its line is told in, not by the lives it recognises: a shape that is
    // true of many may still be told of few.
    let mut by_pattern=BTreeMap::<u16,BTreeSet<PlayerId>>::new();
    for StoryLine {player,pattern,told,evidence,..} in &saved.recognised.lines {
        // A storylet that tells a wedding or a death is as common as those are.
        if told_texts.contains(&(*player,told.text.clone()))&&!tells_stakes(evidence) {by_pattern.entry(*pattern).or_default().insert(*player);}
    }
    let noisy:Vec<String>=by_pattern.iter().filter(|(_,lives)|share(lives.len(),world.players.len())>MAX_STORYLET_LIVES).map(|(pattern,lives)|format!("{} ({} lives)",program.definition.patterns[usize::from(*pattern)].name,lives.len())).collect();
    let read:BTreeSet<&str>=program.definition.patterns.iter().flat_map(|pattern|pattern.stages.iter().chain(pattern.unless.iter().map(|negative|&negative.stage))).flat_map(|stage|stage.kinds.iter().map(String::as_str)).collect();
    let unjudged=world.expeditions.iter().filter(|outing|!outing.open()&&ctx.outings.tell(outing,None).is_none()).count();

    // The outings the page tells, by the verdict and the beat that made each what it was.
    let told_outings:Vec<&Expedition>=world.expeditions.iter().filter(|outing|(outing.detail.is_some()&&!outing.open())||outing.raid().is_some()).collect();
    let (mut verdicts,mut beats)=(BTreeMap::<&'static str,usize>::new(),BTreeMap::<String,usize>::new());
    let (mut outing_specific,mut outings_judged)=(0usize,0usize);
    let mut nonspecific_outings=Vec::new();
    for outing in &told_outings {
        let Some(judged)=ctx.outings.judged(outing) else {continue;};
        outings_judged+=1;
        *verdicts.entry(judged.verdict.name()).or_default()+=1;
        *beats.entry(beat_name(content,&judged.beat)).or_default()+=1;
        if let Some((_,told))=ctx.outings.tell(outing,Some(outing.leader)) {
            let specific=names_beyond(&told,&[outing.leader]);
            outing_specific+=usize::from(specific);
            if !specific&&nonspecific_outings.len()<3 {nonspecific_outings.push(told.text);}
        }
    }
    let largest=|counts:&BTreeMap<String,usize>|counts.iter().max_by_key(|(name,count)|(**count,std::cmp::Reverse((*name).clone()))).map(|(name,count)|(name.clone(),*count)).unwrap_or_default();
    let (verdict_name,verdict_count)=largest(&verdicts.iter().map(|(name,count)|((*name).to_owned(),*count)).collect());
    let (beat_name_,beat_count)=largest(&beats);
    if !nonspecific_outings.is_empty() {report.notes.push(format!("outing sentences without a named detail: {}",nonspecific_outings.join("; ")));}

    // Recall of the notable: of each person's own most notable events (the top few per cent of those that name
    // them) that put something at stake, how many their life, their ties or an outing they went on tell.
    let recall=notability::top_stakes_events_by_person(world,content,&scores);
    let (mut pairs,mut recalled)=(0usize,0usize);
    let mut lost_kinds=BTreeMap::<String,usize>::new();
    for (who,events) in recall.iter().enumerate() {
        for id in events {
            let event=world.chronicle.get(id.index()).filter(|event|event.id==*id).expect("chronicle event IDs index chronicle entries");
            pairs+=1;
            if told_of[who].contains(&event.id) {recalled+=1;} else {*lost_kinds.entry(content.chronicle_kinds[event.kind.index()].name.clone()).or_default()+=1;}
        }
    }
    let weddings:Vec<&a2_sim::state::ChronicleEvent>=world.chronicle.iter().filter(|event|content.chronicle_kinds[event.kind.index()].name=="wedding").collect();
    let weddings_told=weddings.iter().filter(|event|event.actors.iter().any(|actor|told_of[actor.index()].contains(&event.id))).count();
    let mut lost:Vec<(String,usize)>=lost_kinds.into_iter().collect();
    lost.sort_by_key(|(name,count)|(std::cmp::Reverse(*count),name.clone()));
    if !lost.is_empty() {report.notes.push(format!("notable events no life, tie or outing tells, by kind: {}",lost.iter().take(8).map(|(name,count)|format!("{name} {count}")).collect::<Vec<_>>().join(", ")));}

    // The shapes most lives share, which are the first to give more than one wording.
    let mut repeated:Vec<(&String,&usize)>=shape_counts.iter().filter(|(_,count)|**count>1).collect();
    repeated.sort_by_key(|(shape,count)|(std::cmp::Reverse(**count),shape.as_str()));
    if !repeated.is_empty() {report.notes.push(format!("life-line shapes told most, outside those that tell a stake: {}",repeated.iter().take(6).map(|(shape,count)|format!("{count}× {:?}",shape.chars().take(70).collect::<String>())).collect::<Vec<_>>().join("; ")));}

    let players=world.players.len();
    let all=|row:Row,cell:Cell|row.value("world",cell);
    let rows_out=[
        all(Row::new("lives-with-a-told-story","lives with a told story","all"),Cell::of(told_lives,players)).gate(told_lives==players,"P3"),
        all(Row::new("quantifier-lines-as-built","dated life lines that use a vague quantity word such as several, many or dozens","watch"),Cell::share(quantifiers,lines_told)).watch(),
        all(Row::new("counting-lines-as-built","dated life lines that carry any count, a figure or an exact number word such as three",format!("under {}",permille(super::MAX_COUNTED_LIFE_LINES))),Cell::share(counting,lines_told)).gate(super::counted_life_share_passes(counting,lines_told),"P3"),
        all(Row::new("lives-sharing-a-line","lives sharing their commonest line",format!("under {}",permille(MAX_COMMONEST_LINE))),Cell::text(format!("{} ({:?})",permille(share(commonest,told_lives)),commonest_shape.trim()),i64::from(share(commonest,told_lives)))).gate(share(commonest,told_lives)<MAX_COMMONEST_LINE,"P3"),
        all(Row::new("outings-without-verdict","ended outings told without a verdict","0"),Cell::count(unjudged)).gate(unjudged==0,"P0.5"),
        all(Row::new("outings-told-twice","outings told twice in one life","0"),Cell::count(doubled)).gate(doubled==0,"P0.5"),
        all(Row::new("tie-rows-cut","tie rows cut off with 'and N more'","0"),Cell::share(cut,rows)).gate(cut==0,"P0.6"),
        all(Row::new("tie-skeleton","modal tie sentence skeleton, share of told tie rows",format!("under {}",permille(MAX_MODAL_DESCRIPTORS))),Cell::share(modal,rows)).gate(share(modal,rows)<MAX_MODAL_DESCRIPTORS,"P3"),
        all(Row::new("crowded-words","crowded words shown as if they told people apart (fame)","0"),Cell::count(crowded)).gate(crowded==0,"P0.6"),
        all(Row::new("grammar-defects-told","known grammar defects in told sentences","0"),Cell::count(found.values().map(|(hits,_)|hits).sum())).gate(found.is_empty(),"P0.2"),
        all(Row::new("grammar-defects-chronicle","known grammar defects in chronicle sentences","0"),Cell::count(chronicle_found.values().map(|(hits,_)|hits).sum())).gate(chronicle_found.is_empty(),"P0.2"),
        all(Row::new("sentence-shapes","distinct sentence shapes per 100 life lines that tell no event with something at stake",format!("at least {MIN_SHAPES}")),Cell::count(shapes.len()*100/biography_lines.max(1))).gate(shapes.len()*100/biography_lines.max(1)>=MIN_SHAPES,"P3"),
        all(Row::new("told-without-evidence","told sentences with no evidence","0"),Cell::count(evidence_missing)).gate(evidence_missing==0,"P0.7"),
        all(Row::new("noisy-storylets","storylets matching in over a tenth of lives","0"),Cell::text(if noisy.is_empty() {"0".to_owned()} else {format!("{}: {}",noisy.len(),noisy.join(", "))},i64::try_from(noisy.len()).expect("a count fits"))).gate(noisy.is_empty(),"P0.12"),
        all(Row::new("kinds-a-storylet-reads","chronicle kinds a storylet reads",format!("at least {MIN_KINDS_READ}")),Cell::of(read.len(),content.chronicle_kinds.len())).gate(read.len()>=MIN_KINDS_READ,"P5"),
        all(Row::new("verdict-spread","largest share of told outings with one verdict","at most 60.0%"),Cell::text(format!("{} {verdict_name} ({verdict_count}/{outings_judged})",permille(u32::try_from(share(verdict_count,outings_judged)).expect("a share fits"))),i64::from(share(verdict_count,outings_judged)))).gate(share(verdict_count,outings_judged) as usize<=MAX_VERDICT_SHARE,"P0.5"),
        all(Row::new("beat-spread","largest share of told outings with one beat","at most 40.0%"),Cell::text(format!("{} {beat_name_} ({beat_count}/{outings_judged})",permille(share(beat_count,outings_judged))),i64::from(share(beat_count,outings_judged)))).gate(share(beat_count,outings_judged) as usize<=MAX_BEAT_SHARE,"P0.5"),
        all(Row::new("recall-of-the-notable","events in the top 3% by notability with stakes of 500 or more, told in a life, tie, outing or story chapter to each named actor","at least 95.0%"),Cell::share(recalled,pairs)).gate(share(recalled,pairs) as usize>=MIN_RECALL||pairs==0,"P0.6, P3"),
        all(Row::new("weddings-told","weddings told in the life or a tie of either spouse","all"),Cell::of(weddings_told,weddings.len())).gate(weddings_told==weddings.len(),"P0.6"),
        all(Row::new("lives-without-a-stake","told lives with no line resting on an event that put something at stake and more than two sentences (padded)","0 padded"),Cell::of(lives_without_stake,told_lives)).gate(lives_without_stake==0,"P3"),
        all(Row::new("life-story-length","mean characters of a life story: its lines, outings, nerve and close, without who they were on arrival",format!("at most {MAX_STORY_CHARS}")),Cell::text(format!("{} (of {} told lives)",lengths.iter().sum::<usize>().checked_div(lengths.len()).unwrap_or(0),lengths.len()),i64::try_from(lengths.iter().sum::<usize>().checked_div(lengths.len()).unwrap_or(0)).expect("a length fits"))).gate(lengths.iter().sum::<usize>().checked_div(lengths.len()).unwrap_or(0)<=MAX_STORY_CHARS,"P3"),
        all(Row::new("variety-by-kind","mean share of a life's lines (of lives with three or more) that rest on a kind of event no other line of that life rests on","watch"),Cell::text(format!("{}%",variety.iter().sum::<usize>().checked_div(variety.len()).unwrap_or(0)),i64::try_from(variety.iter().sum::<usize>().checked_div(variety.len()).unwrap_or(0)).expect("a share fits"))).watch(),
        all(Row::new("felt-clauses","felt clauses read from an event of their person's own that the line rests on","every one"),Cell::of(felt_grounded,felt_total)).gate(felt_grounded==felt_total,"P3"),
        all(Row::new("felt-share","highlights told with a felt clause","at least 40% (watch)"),Cell::share(felt_total,highlights)).watch(),
    ];
    report.rows.extend(rows_out);
    report.rows.push(Row::new("specificity","told outing, tie and company sentences that name a creature, item, boss or person beyond who and where","at least 80.0%")
        .value("outings",Cell::share(outing_specific,outings_judged)).value("ties",Cell::share(tie_specific,tie_told)).watch());
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{BossId,LocationId};

    fn told(text:&str,mentions:&[(&str,Entity)])->Told {
        Told {text:text.into(),mentions:mentions.iter().map(|(name,entity)|{let at=text.find(name).expect("a name in the text");Mentioned {range:at..at+name.len(),entity:*entity}}).collect()}
    }

    #[test]
    fn a_sentence_is_specific_when_it_names_a_creature_a_boss_or_a_stranger_and_not_a_place() {
        let (kibaou,dale)=(PlayerId(0),PlayerId(1));
        let with_place=told("Kibaou went out and got as far as Hornet Cave",&[("Kibaou",Entity::Player(kibaou)),("Hornet Cave",Entity::Location(LocationId(3)))]);
        assert!(!names_beyond(&with_place,&[kibaou]),"the subject and the place are not what makes a sentence specific");
        let with_boss=told("Kibaou brought down Illfang",&[("Kibaou",Entity::Player(kibaou)),("Illfang",Entity::Boss(BossId(0)))]);
        assert!(names_beyond(&with_boss,&[kibaou]));
        let with_friend=told("Kibaou went out with Dale's party of 3",&[("Kibaou",Entity::Player(kibaou)),("Dale",Entity::Player(dale))]);
        assert!(names_beyond(&with_friend,&[kibaou]));
        assert!(!names_beyond(&with_friend,&[kibaou,dale]),"the other person of a tie is its subject too");
    }

    #[test]
    fn a_beat_is_counted_by_its_kind_and_a_turning_back_by_its_reason() {
        let content=crate::test_support::content();
        assert_eq!(beat_name(content,&Beat::BossFell),"BossFell");
        assert_eq!(beat_name(content,&Beat::Cost {harm:12,hardest:None}),"Cost");
        assert_eq!(beat_name(content,&Beat::Found(a2_base::ids::EventId(7))),"Found");
        assert_eq!(beat_name(content,&Beat::Lost(PlayerId(2))),"Lost");
        assert_eq!(beat_name(content,&Beat::Turned(a2_sim::expedition::Why::Hurt)),"Turned-Hurt");
        let foe=content.monsters[0].name.clone();
        assert_eq!(beat_name(content,&Beat::Cost {harm:12,hardest:Some(a2_analysis::verdicts::Met {monster:a2_base::ids::MonsterId(0),count:2})}),format!("Cost against {foe}"));
    }

    #[test]
    fn two_lives_say_one_thing_when_only_the_people_and_figures_differ() {
        assert_eq!(shape("Won 5 fights with Kaito",&[Mentioned {range:15..20,entity:Entity::Player(PlayerId(1))}]),shape("Won 9 fights with Kaito",&[Mentioned {range:15..20,entity:Entity::Player(PlayerId(1))}]));
        assert_ne!(shape("Won 5 fights",&[]),shape("Lost 5 fights",&[]));
    }
}
