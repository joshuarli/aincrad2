//! What a page is made of besides the history it tells: its stylesheet, its scripts, and its
//! markup as templates. The set a build ships is compiled in; a directory with the same files
//! gives another, so a change of design is a re-render and not a rebuild.
use std::path::Path;
use std::sync::OnceLock;
use minijinja::{AutoEscape,Environment,UndefinedBehavior,Value};

/// The files of a set, by the names they have in a directory.
const STYLE:&str="style.css";
const SCRIPTS:[&str;4]=["minisearch.js","search.js","deferred-ref.js","app.js"];
/// Where a set keeps its templates, each a file a renderer or another template names.
const TEMPLATES:&str="templates";

/// The templates compiled in, by name. A file added to the directory is added here.
macro_rules! built_in_templates {($($name:literal),* $(,)?)=>{[$(($name,include_str!(concat!("templates/",$name)))),*]};}
const BUILT_IN:&[(&str,&str)]=&built_in_templates![
    "band-sheet.html","bands-sheet.html","bands.html","blocks.html","company-sheet.html","craft-sheet.html","danger.html","death-sheet.html","death-strip.html","decision.html","document.html","economy.html","expedition-sheet.html","fact-sheet.html","facts.html","fight-rewards.html","fight-roster.html","fight-summary.html","fight-tempo.html","figures.html","floor-guide.html","floor-map.html","groups.html","household-sheet.html","karma-bar.html","kit.html","knowledge.html","life-story.html","lifeline.html","moments.html","nerve-bar.html","nerve.html","person-sheet.html","place-sheet.html","places.html","raid-sheet.html","reading-bar.html","reasons.html","records.html","renown-of.html","renown.html","route.html","sidebar.html","sparks.html","story.html","ties-of.html","timeline.html","travel-tree.html","ui.html","way-sheet.html","why-sheet.html",
];

pub struct Assets {
    pub(super) style:String,
    /// The page's scripts in the order they run, as one module.
    pub(super) script:String,
    templates:Environment<'static>,
}

/// Markup a renderer has already made, which a template writes as it is. Anything else a
/// template is given is text, and is escaped where it is written.
pub(super) fn html(markup:impl Into<String>)->Value {Value::from_safe_string(markup.into())}

impl Assets {
    /// The set this build was compiled with.
    pub fn built_in()->&'static Self {
        static SET:OnceLock<Assets>=OnceLock::new();
        SET.get_or_init(||Self::new(include_str!("style.css"),&[include_str!("minisearch.js"),include_str!("search.js"),include_str!("deferred-ref.js"),include_str!("app.js")],BUILT_IN.iter().map(|(name,source)|((*name).to_owned(),(*source).to_owned())).collect()).expect("the compiled-in templates parse"))
    }
    /// The set a directory holds. Every file of a set must be there: one that is missing is
    /// not made up from the built-in set, so a page is never a mix of two designs.
    pub fn from_dir(dir:&Path)->std::io::Result<Self> {
        let read=|path:&Path|std::fs::read_to_string(path).map_err(|error|std::io::Error::new(error.kind(),format!("{}: {error}",path.display())));
        let style=read(&dir.join(STYLE))?;
        let scripts=SCRIPTS.iter().map(|name|read(&dir.join(name))).collect::<Result<Vec<_>,_>>()?;
        let folder=dir.join(TEMPLATES);
        let mut names:Vec<String>=std::fs::read_dir(&folder).map_err(|error|std::io::Error::new(error.kind(),format!("{}: {error}",folder.display())))?
            .map(|entry|entry.map(|entry|entry.file_name().to_string_lossy().into_owned())).collect::<Result<_,_>>()?;
        names.retain(|name|name.ends_with(".html"));names.sort();
        let templates=names.into_iter().map(|name|read(&folder.join(&name)).map(|source|(name,source))).collect::<Result<Vec<_>,_>>()?;
        Self::new(&style,&scripts.iter().map(String::as_str).collect::<Vec<_>>(),templates).map_err(|error|std::io::Error::new(std::io::ErrorKind::InvalidData,format!("{error:#}")))
    }
    fn new(style:&str,scripts:&[&str],templates:Vec<(String,String)>)->Result<Self,minijinja::Error> {
        let mut environment=Environment::new();
        // A name a template uses and was not given is a mistake in it or its caller, and stops the render.
        environment.set_undefined_behavior(UndefinedBehavior::Strict);
        environment.set_auto_escape_callback(|_|AutoEscape::Html);
        // Text is escaped as the rest of the report escapes it, so a name reads the same
        // whether a template or a renderer wrote it.
        environment.set_formatter(|out,state,value| {
            // A yes or no is written as an attribute or the page's script reads it: `true` and `false`.
            if let Some(flag)=bool::try_from(value.clone()).ok().filter(|_|value.kind()==minijinja::value::ValueKind::Bool) {out.write_str(if flag {"true"} else {"false"})}
            else if value.is_safe()||!matches!(state.auto_escape(),AutoEscape::Html) {write!(out,"{value}")} else {out.write_str(&super::escape(&value.to_string()))}
                .map_err(|_|minijinja::Error::new(minijinja::ErrorKind::WriteFailure,"the page could not be written"))
        });
        for (name,source) in templates {environment.add_template_owned(name,joined(&source))?;}
        Ok(Self {style:style.to_owned(),script:scripts.concat(),templates:environment})
    }
    /// The template called `name`, written for `values`. A template that is missing, or that
    /// fails on what it was given, stops the render and says where.
    pub(super) fn render(&self,name:&str,values:Value)->String {
        self.templates.get_template(name).and_then(|template|template.render(values)).unwrap_or_else(|error|panic!("template {name}: {error:#}"))
    }
}

/// A template as it is parsed: its lines trimmed and joined with nothing between them. Markup
/// can then be indented as reads well and the page stays without stray space; words that need
/// a space between them are kept on one line.
fn joined(source:&str)->String {source.lines().map(str::trim).collect()}

#[cfg(test)]
mod tests {
    use super::*;
    use minijinja::context;

    fn set(templates:&[(&str,&str)])->Assets {Assets::new("",&[],templates.iter().map(|(name,source)|((*name).to_owned(),(*source).to_owned())).collect()).unwrap()}

    #[test]
    fn a_template_is_joined_from_its_lines_and_escapes_text_but_not_markup() {
        let assets=set(&[("row.html","<li class=\"{{ kind }}\">\n    {% for name in names %}\n        {{ name }} <small>{{ kind }}</small>\n    {% endfor %}\n</li>")]);
        let said=assets.render("row.html",context! {kind=>"a \"boss\"",names=>vec![html("<a>Illfang</a>"),Value::from("Tom & Jerry's")]});
        assert_eq!(said,"<li class=\"a &quot;boss&quot;\"><a>Illfang</a> <small>a &quot;boss&quot;</small>Tom &amp; Jerry&#39;s <small>a &quot;boss&quot;</small></li>");
    }

    #[test]
    #[should_panic(expected="template row.html")]
    fn a_name_given_no_value_stops_the_render() {set(&[("row.html","{{ name }}")]).render("row.html",context! {});}

    #[test]
    #[should_panic(expected="template missing.html")]
    fn an_unknown_template_stops_the_render() {set(&[]).render("missing.html",context! {});}

    #[test]
    fn the_built_in_set_and_its_directory_are_the_same_files() {
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("src/report");
        let (built,read)=(Assets::built_in(),Assets::from_dir(&dir).unwrap());
        assert!(built.style==read.style&&built.script==read.script);
        let names=|assets:&Assets|{let mut names:Vec<String>=assets.templates.templates().map(|(name,_)|name.to_owned()).collect();names.sort();names};
        assert_eq!(names(built),names(&read),"every template in the directory is compiled in, and no other");
        for (name,template) in read.templates.templates() {assert_eq!(built.templates.get_template(name).unwrap().source(),template.source(),"{name}");}
        assert!(Assets::from_dir(&dir.join("vendor")).err().expect("the directory holds no set").to_string().contains("style.css"),"a directory without the files says which is missing");
    }
}
