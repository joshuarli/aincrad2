//! Measure a saved history without advancing its simulation.
use a2_worldlab::{report,storage};

#[global_allocator]
static ALLOCATOR:mimalloc::MiMalloc=mimalloc::MiMalloc;

fn main()->a2_worldlab::Result<()> {
    let mut arguments=std::env::args_os().skip(1);
    let run=arguments.next().ok_or("usage: report-timings RUN [OUTPUT]")?;
    let output=arguments.next();
    if arguments.next().is_some() {return Err("usage: report-timings RUN [OUTPUT]".into());}
    let saved=storage::load(std::path::Path::new(&run))?;
    let (html,timings)=report::render_with_timings(&saved,report::Assets::built_in());
    let micros=|duration:std::time::Duration|u64::try_from(duration.as_micros()).expect("render duration fits");
    let measurements=serde_json::json!({
        "unit":"microseconds","html_bytes":html.len(),
        "total":micros(timings.total),"tabs":micros(timings.tabs),
        "progression":micros(timings.progression),"chapters":micros(timings.chapters),
        "pages":micros(timings.pages),"daily_snapshots":micros(timings.daily_snapshots),
        "templates":micros(timings.templates),"fight_telling":micros(timings.fight_telling),
        "library":micros(timings.library),"document":micros(timings.document),
        "fragments":micros(timings.fragments),"packing":micros(timings.packing),
        "nested_phases":["daily_snapshots","templates","fight_telling"],
        "excludes":"saved-run loading and output-file writing"
    });
    if let Some(output)=output {std::fs::write(output,html)?;}
    println!("{}",serde_json::to_string_pretty(&measurements)?);
    Ok(())
}
