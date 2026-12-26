//! `worldlab trust`: freezes a trust corpus before its first world, judges it, and says whether a question may go to a cheaper profile.
use super::*;
use a2_worldlab::research::{Measure,Worlds,Worse,trust::{self,Corpus,Identity,Question,Setting,Study}};
use a2_release::{Digest,EngineDescriptor};
use release_experiments::write_json;

const STUDY:&str="study.json";
const IDENTITY:&str="identity.json";
const CHANGES:&str="changes.tsv";
#[cfg(not(test))]
const PACK:&str="content";
#[cfg(test)]
const PACK:&str=concat!(env!("CARGO_MANIFEST_DIR"),"/../../content");

enum Action {
    Table {measures:Vec<Measure>,worlds:PathBuf},
    Begin {study:PathBuf,output:PathBuf},
    Judge {output:PathBuf},
    Audit {output:PathBuf,measure:String,share:u32},
    Ask {output:PathBuf,measure:String,candidate:String,class:String,worlds:Setting},
}

pub(super) fn cli(args:&[OsString])->ExitCode {
    match parse(args) {
        Err(error)=>{eprintln!("error: {error}\n{}",a2_help::hint("worldlab"));ExitCode::from(2)}
        Ok(action)=>match execute(action) {Ok(code)=>code,Err(error)=>{eprintln!("error: {error}");ExitCode::FAILURE}},
    }
}
fn parse(args:&[OsString])->ParseResult<Action> {
    let mut parser=lexopt::Parser::from_args(args.iter().skip(1));
    let mut values=Vec::new();let (mut candidate,mut class,mut share)=(None,None,None);let (mut players,mut floors,mut grown,mut days)=(None,None,None,None);
    while let Some(arg)=parser.next()? {
        let asks=values.first().is_some_and(|value|value=="ask");
        match arg {
            Value(value)=>values.push(value),
            Long("candidate") if asks=>candidate=Some(text(&mut parser)?),
            Long("class") if asks=>class=Some(text(&mut parser)?),
            Long("players") if asks=>players=Some(numeric(&mut parser,"--players")?),
            Long("floors") if asks=>floors=Some(numeric(&mut parser,"--floors")?),
            Long("grown") if asks=>grown=Some(numeric(&mut parser,"--grown")?),
            Long("days") if asks=>days=Some(numeric(&mut parser,"--days")?),
            Long("share") if values.first().is_some_and(|value|value=="audit")=>share=Some(numeric(&mut parser,"--share")?),
            arg=>return Err(arg.unexpected().into()),
        }
    }
    if values.is_empty() {return Err("missing argument <ACTION>: table, begin, judge, audit or ask".into());}
    let action=values.remove(0).string()?;
    Ok(match action.as_str() {
        "table"=>{let [measures,worlds]=positionals(values,["MEASURES","WORLDS.tsv"])?;Action::Table {measures:measures.split_whitespace().map(measure).collect::<ParseResult<_>>()?,worlds:worlds.into()}}
        "begin"=>{let [study,output]=positionals(values,["STUDY.json","OUT"])?;Action::Begin {study:study.into(),output:output.into()}}
        "judge"=>{let [output]=positionals(values,["OUT"])?;Action::Judge {output:output.into()}}
        "audit"=>{let [output,measure]=positionals(values,["OUT","MEASURE"])?;Action::Audit {output:output.into(),measure,share:share.unwrap_or(20)}}
        "ask"=>{let [output,measure]=positionals(values,["OUT","MEASURE"])?;Action::Ask {output:output.into(),measure,candidate:required(candidate,"--candidate")?,class:required(class,"--class")?,
            worlds:Setting {players:required(players,"--players")?,floors:required(floors,"--floors")?,grown_days:required(grown,"--grown")?,days:required(days,"--days")?}}}
        other=>return Err(format!("unknown trust action '{other}': table, begin, judge, audit or ask").into()),
    })
}
/// `NAME:fewer`, `NAME:more` or `NAME:neither`, by which way is worse.
fn measure(text:&str)->ParseResult<Measure> {
    let (name,worse)=text.split_once(':').ok_or_else(||format!("measure {text} needs :fewer, :more or :neither"))?;
    let worse=match worse {"fewer"=>Worse::Fewer,"more"=>Worse::More,"neither"=>Worse::Neither,_=>return Err(format!("measure {name} is worse fewer, more or neither, not {worse}").into())};
    Ok(Measure {name:name.into(),domain:name.into(),worse,withheld:None})
}
fn read<T:serde::de::DeserializeOwned>(path:&Path)->Result<T> {
    serde_json::from_slice(&fs::read(path).map_err(|error|format!("{}: {error}",path.display()))?).map_err(|error|format!("{}: {error}",path.display()).into())
}
fn profile_digest(name:&str)->Result<String> {
    let mut options=RunOptions {profile:Some(name.into()),..RunOptions::default()};
    exercise::apply_profile(&mut options,true)?;
    Ok(options.profile_digest.ok_or_else(||format!("profile {name} is the shipped pack and has no digest"))?.hex())
}
/// The engine and pack a world of this setting would have now.
fn present(worlds:Setting)->Result<(String,String)> {
    let options=RunOptions {content:PACK.into(),battle_content:PACK.into(),battle_text:PACK.into(),players:Some(u16::try_from(worlds.players)?),floors:Some(u8::try_from(worlds.floors)?),..RunOptions::default()};
    // Built as a release, since a study may have more floors than the tree builds unasked.
    Ok((EngineDescriptor::current().semantics_source_id.hex(),a2_sim::world::hex(&load_input(&options)?.packs().content().fingerprint())))
}
fn changes(text:&str)->Result<Vec<String>> {
    let names:Vec<String>=text.lines().filter(|line|!line.is_empty()&&!line.starts_with('#')).map(|line|line.split('\t').next().unwrap_or_default().to_owned()).collect();
    let distinct:BTreeSet<_>=names.iter().collect();
    if names.is_empty()||distinct.len()!=names.len()||distinct.contains(&"unchanged".to_owned()) {return Err("a file of changes names each change once, and never `unchanged`".into());}
    Ok(names)
}
fn corpus(output:&Path)->Result<Corpus> {
    let study:Study=read(&output.join(STUDY))?;let identity:Identity=read(&output.join(IDENTITY))?;
    let listed=fs::read_to_string(output.join(CHANGES))?;
    if Digest::of(listed.as_bytes()).hex()!=identity.changes {return Err(format!("{} is not the file the study began with",output.join(CHANGES).display()).into());}
    let table=output.join("worlds.tsv");
    let worlds=Worlds::parse(&fs::read_to_string(&table).map_err(|error|format!("{}: {error}",table.display()))?,study.measures.len())?;
    Ok(Corpus {changes:changes(&listed)?,study,identity,worlds})
}
fn execute(action:Action)->Result<ExitCode> {
    match action {
        Action::Table {measures,worlds}=>{print!("{}",trust::table(&Worlds::parse(&fs::read_to_string(worlds)?,measures.len())?,&measures));}
        Action::Begin {study,output}=>{
            let study:Study=read(&study)?;study.validate()?;
            let listed=fs::read_to_string(&study.changes)?;changes(&listed)?;
            let (engine,content)=present(study.worlds)?;
            let identity=Identity {engine,executable:storage::code_identity()?,content,reference:profile_digest(trust::REFERENCE)?,candidate:profile_digest(&study.candidate)?,changes:Digest::of(listed.as_bytes()).hex()};
            if output.join(IDENTITY).exists() {
                let (begun,made):(Study,Identity)=(read(&output.join(STUDY))?,read(&output.join(IDENTITY))?);
                if begun!=study||made!=identity {return Err(format!("{} began with another study, program, pack or profile; its worlds and new ones do not belong in one table",output.display()).into());}
                return Ok(ExitCode::SUCCESS);
            }
            if output.join("worlds.tsv").exists()||output.join(trust::REFERENCE).exists() {return Err(format!("{} already holds worlds that no study was frozen for",output.display()).into());}
            fs::create_dir_all(&output)?;fs::write(output.join(CHANGES),listed)?;write_json(&output.join(STUDY),&study)?;write_json(&output.join(IDENTITY),&identity)?;
        }
        Action::Judge {output}=>{
            let corpus=corpus(&output)?;
            let table=trust::table(&corpus.worlds,&corpus.study.measures);
            fs::write(output.join("verdict.tsv"),&table)?;print!("{table}");
            let (judged,_)=corpus.judge()?;let (missing,undeclared)=corpus.gaps();
            write_json(&output.join("judgment.json"),&serde_json::json!({"study":corpus.study.name,"version":corpus.study.version,"identity":corpus.identity,"missing":missing,"undeclared":undeclared,"measures":judged}))?;
            let experiments=output.join("experiments");fs::create_dir_all(&experiments)?;
            for profile in [trust::REFERENCE,trust::CANDIDATE] {for change in corpus.worlds.changes() {
                fs::write(experiments.join(format!("{profile}-{change}.json")),corpus.experiment(profile,change,std::env::consts::OS)?.full_json())?;
            }}
            println!();
            for found in &judged {println!("{}: {}",found.measure,found.certificate.as_ref().map_or_else(||format!("no certificate: {}",found.refused.join("; ")),|digest|format!("certificate {digest}")));}
        }
        Action::Audit {output,measure,share}=>{
            let audit=corpus(&output)?.audit(&measure,f64::from(share)/100.0)?;let list=|names:&[String]|if names.is_empty() {"none".to_owned()} else {names.join(" ")};
            println!("{measure}: {} promising: {}\n{} dropped, {} of them drawn: {}",audit.promising.len(),list(&audit.promising),audit.dropped,audit.drawn.len(),list(&audit.drawn));
            if !audit.outstanding.is_empty() {println!("run these under the reference: {}",list(&audit.outstanding));return Ok(ExitCode::from(3));}
            println!("dropped by mistake: {}",list(&audit.overturned));
            if let Some((share,low,high))=audit.wrong {println!("mistaken drops: {:.0} percent ({:.0} to {:.0})",share*100.0,low*100.0,high*100.0);}
            write_json(&output.join(format!("audit-{measure}.json")),&audit)?;
        }
        Action::Ask {output,measure,candidate,class,worlds}=>{
            let corpus=corpus(&output)?;let (engine,content)=present(worlds)?;
            let question=Question {engine,content,candidate_digest:profile_digest(&candidate)?,candidate,class,worlds,measure};
            match corpus.ask(&question)? {
                Ok(digest)=>println!("{} may answer: certificate {digest}",question.candidate),
                Err(reason)=>{println!("ask the reference: {reason}");return Ok(ExitCode::from(3));}
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parsed(args:&[&str])->ParseResult<Action> {parse(&std::iter::once("trust").chain(args.iter().copied()).map(OsString::from).collect::<Vec<_>>())}
    #[test]
    fn a_question_names_every_world_it_is_about() {
        let whole=["ask","out","deaths","--candidate","accelerated","--class","tuning","--players","500","--floors","20","--grown","20","--days","8"];
        assert!(matches!(parsed(&whole),Ok(Action::Ask {worlds:Setting {players:500,floors:20,grown_days:20,days:8},..})));
        for left_out in ["--candidate","--class","--players","--floors","--grown","--days"] {
            let at=whole.iter().position(|word|*word==left_out).unwrap();let mut short=whole.to_vec();short.drain(at..at+2);
            assert!(parsed(&short).is_err_and(|error|error.to_string().contains(left_out)),"{left_out}");
        }
        assert!(parsed(&["judge","out","--players","5"]).is_err());assert!(parsed(&["weigh"]).is_err());assert!(parsed(&["judge","out","--share","50"]).is_err());assert!(matches!(parsed(&["audit","out","deaths"]),Ok(Action::Audit {share:20,..})));assert!(parsed(&["table","deaths","w.tsv"]).is_err());
    }
    #[test]
    fn a_begun_corpus_takes_no_worlds_of_another_program_or_plan() {
        let root=std::env::temp_dir().join(format!("a2-trust-begin-{}",std::process::id()));let _=fs::remove_dir_all(&root);fs::create_dir(&root).unwrap();
        let listed=root.join("changes.tsv");fs::write(&listed,"# name\nbolder\tnone\tgate-fee 6\n").unwrap();
        let mut study:Study=serde_json::from_value(serde_json::json!({"format":1,"name":"begin","version":1,"candidate":"accelerated","class":"tuning",
            "worlds":{"players":100,"floors":1,"grown_days":0,"days":1},"seeds":{"development":[1],"confirmation":[2,3],"reserve":[4]},
            "changes":listed.to_str().unwrap(),"measures":[{"name":"deaths","domain":"mortality","worse":"more"}]})).unwrap();
        let plan=root.join("plan.json");let output=root.join("out");
        let begin=|study:&Study| {write_json(&plan,study).unwrap();execute(Action::Begin {study:plan.clone(),output:output.clone()})};
        // Profiles are read from the repository's root, as every command reads them.
        assert!(begin(&study).is_ok()&&begin(&study).is_ok());
        study.seeds.confirmation.push(5);assert!(begin(&study).is_err());study.seeds.confirmation.pop();
        let mut identity:Identity=read(&output.join(IDENTITY)).unwrap();identity.engine="0".repeat(64);write_json(&output.join(IDENTITY),&identity).unwrap();
        assert!(begin(&study).is_err());
        fs::remove_file(output.join(IDENTITY)).unwrap();fs::write(output.join("worlds.tsv"),"").unwrap();assert!(begin(&study).is_err());
        study.seeds.reserve=vec![2];assert!(begin(&study).unwrap_err().to_string().contains("seed value 2"));
        fs::remove_dir_all(root).unwrap();
    }
}
