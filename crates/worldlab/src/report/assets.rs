//! What a page is made of besides the history it tells: its stylesheet, its scripts, and its
//! markup as templates. The set a build ships is compiled in; a directory with the same files
//! gives another, so a change of design is a re-render and not a rebuild.
use std::path::Path;
use std::collections::BTreeMap;
mod scalar;
use scalar::ScalarTemplate;
use std::sync::OnceLock;
use minijinja::{Environment,Value};
pub(super) use a2_battle_text::sheet::escape_into;

/// The files of a set, by the names they have in a directory.
const SCRIPTS:[&str;4]=["minisearch.js","search.js","deferred-ref.js","app.js"];
/// Where a set keeps the partials of its stylesheet, each `<name>.css`.
const STYLE:&str="style";
/// Where a set keeps its templates, each a file a renderer or another template names.
const TEMPLATES:&str="templates";

/// The partials of the page's one stylesheet, in cascade order. Tokens and base come first and
/// components after them; the surface families follow, so a rule written for a surface wins over
/// a component's of the same weight; what applies to media (reduced motion, print) comes last so
/// it overrides every family. This list is the only place the order is written.
macro_rules! style_partials {($($name:literal),* $(,)?)=>{[$(($name,include_str!(concat!("style/",$name,".css")))),*]};}
const STYLE_PARTS:&[(&str,&str)]=&style_partials!["tokens","base","components","tabs","person","battle","expedition-places","world-sheets","read","records","preferences"];

/// The templates compiled in, by name. A file added to the directory is added here.
macro_rules! built_in_templates {($($name:literal),* $(,)?)=>{[$(($name,include_str!(concat!("templates/",$name)))),*]};}
const BUILT_IN:&[(&str,&str)]=&built_in_templates![
    "asof.html","bestiary.html","folded.html","knowledge-kind.html","band-sheet.html","bands-sheet.html","bands.html","blocks.html","company-sheet.html","craft-sheet.html","death-sheet.html","death-strip.html","decision.html","document.html","economy.html","effects.html","expedition-sheet.html","fact-sheet.html","facts.html","fight-roster.html","fight-summary.html","floor-guide.html","floor-map.html","groups.html","household-sheet.html","karma-bar.html","kit.html","knowledge.html","life-story.html","lifeline.html","moments.html","monument.html","place-routes.html","place-sheet.html","places.html","raid-sheet.html","reading-bar.html","reasons.html","records.html","renown.html","sidebar.html","skeleton.html","story.html","ties-of.html","timeline.html","travel-tree.html","ui.html","why-sheet.html","wonder-sheet.html","work-parts.html",
    "fight-log-lead.html","fight-overview.html","boss-marches.html","gear.html","glossary-overview.html","glossary-list.html","directory-all.html","places-matrix.html","timeline-sheet.html",
    "item-story.html","inline-meta.html","inline-fights.html","inline-bold.html","inline-outcome.html","inline-aside.html","line-break.html","mention.html","term-mention.html","library-entry.html","library-stub.html","inline-why.html","spark-line.html","fragment-bank.html","fragment.html","fragment-marker.html","work-bouts.html","crime-ledger.html","data-attribute.html","entry-head.html",
];

pub struct Assets {
    pub(super) style:String,
    /// The page's scripts in the order they run, as one module.
    pub(super) script:String,
    templates:Environment<'static>,
    scalars:BTreeMap<String,ScalarTemplate>,
}

/// Markup a renderer has already made, which a template writes as it is. Anything else a
/// template is given is text, and is escaped where it is written.
pub(super) fn html(markup:impl Into<String>)->Value {Value::from_safe_string(markup.into())}

impl Assets {
    /// The set this build was compiled with.
    pub fn built_in()->&'static Self {
        static SET:OnceLock<Assets>=OnceLock::new();
        SET.get_or_init(||Self::new(&STYLE_PARTS.iter().map(|(_,css)|*css).collect::<String>(),&[include_str!("minisearch.js"),include_str!("search.js"),include_str!("deferred-ref.js"),include_str!("app.js")],BUILT_IN.iter().chain(a2_battle_text::sheet::BUILT_IN_TEMPLATES).map(|(name,source)|((*name).to_owned(),(*source).to_owned())).collect()).expect("the compiled-in templates parse"))
    }
    /// The set a directory holds. Every file of a set must be there: one that is missing is
    /// not made up from the built-in set, so a page is never a mix of two designs.
    pub fn from_dir(dir:&Path)->std::io::Result<Self> {
        let read=|path:&Path|std::fs::read_to_string(path).map_err(|error|std::io::Error::new(error.kind(),format!("{}: {error}",path.display())));
        let style=STYLE_PARTS.iter().map(|(name,_)|read(&dir.join(STYLE).join(format!("{name}.css")))).collect::<Result<String,_>>()?;
        let scripts=SCRIPTS.iter().map(|name|read(&dir.join(name))).collect::<Result<Vec<_>,_>>()?;
        let folder=dir.join(TEMPLATES);
        let mut templates=Vec::new();
        read_templates(&folder,&folder,&mut templates)?;
        Self::new(&style,&scripts.iter().map(String::as_str).collect::<Vec<_>>(),templates).map_err(|error|std::io::Error::new(std::io::ErrorKind::InvalidData,format!("{error:#}")))
    }
    fn new(style:&str,scripts:&[&str],templates:Vec<(String,String)>)->Result<Self,minijinja::Error> {
        let mut environment=a2_battle_text::sheet::html_environment("the page could not be written");
        let mut scalars=BTreeMap::new();
        for (name,source) in templates {
            let source=joined(&source);
            if scalar::NAMES.contains(&name.as_str()) {scalars.insert(name.clone(),ScalarTemplate::compile(&source).map_err(|error|minijinja::Error::new(minijinja::ErrorKind::SyntaxError,format!("template {name}: {error}")))?);}
            environment.add_template_owned(name,source)?;
        }
        Ok(Self {style:style.to_owned(),script:scripts.concat(),templates:environment,scalars})
    }
    /// Small, frequently repeated tags use scalar templates compiled with the assets.
    /// Their values are text unless the authored slot explicitly accepts markup.
    pub(super) fn render_inline(&self,name:&str,values:&[(&str,&str)])->String {
        super::timed_template(||self.scalars.get(name).unwrap_or_else(||panic!("scalar template {name} is missing")).render(values))
    }
    /// The template called `name`, written for `values`. A template that is missing, or that
    /// fails on what it was given, stops the render and says where.
    pub(super) fn render(&self,name:&str,values:Value)->String {
        super::timed_template(||self.templates.get_template(name).and_then(|template|template.render(values)).unwrap_or_else(|error|panic!("template {name}: {error:#}")))
    }
}


impl a2_battle_text::sheet::Templates for Assets {
    fn render(&self,name:&str,values:Value)->String {Assets::render(self,name,values)}
}

/// Nested template directories preserve template names used by includes and callers.
fn read_templates(root:&Path,folder:&Path,templates:&mut Vec<(String,String)>)->std::io::Result<()> {
    let mut entries=std::fs::read_dir(folder).map_err(|error|std::io::Error::new(error.kind(),format!("{}: {error}",folder.display())))?.map(|entry|entry.map(|entry|entry.path())).collect::<Result<Vec<_>,_>>()?;
    entries.sort();
    for path in entries {
        if path.is_dir() {read_templates(root,&path,templates)?;}
        else if path.extension().is_some_and(|extension|extension=="html") {
            let name=path.strip_prefix(root).expect("template lies inside its root").to_string_lossy().replace('\\',"/");
            templates.push((name,std::fs::read_to_string(&path).map_err(|error|std::io::Error::new(error.kind(),format!("{}: {error}",path.display())))?));
        }
    }
    Ok(())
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
    fn html_policy_preserves_safe_markup_boolean_spelling_and_non_string_values() {
        let assets=set(&[("row.html","{{ text }}|{{ markup }}|{{ yes }}|{{ no }}|{{ number }}|{{ sequence }}")]);
        let sequence=Value::from(minijinja::value::Serde(&["雪<&'\"", "next"]));
        let said=assets.render("row.html",context! {text=>"雪<&'\"",markup=>html("<b>狼</b>"),yes=>true,no=>false,number=>-17,sequence=>sequence.clone()});
        assert_eq!(said,format!("雪&lt;&amp;&#39;&quot;|<b>狼</b>|true|false|-17|{}",a2_battle_text::sheet::escape(&sequence.to_string())));
    }

    #[test]
    fn non_string_bytes_escape_all_five_characters_and_preserve_unicode() {
        let assets=set(&[("row.html","{{ value }}")]);
        let value=Value::from_bytes("雪<&>\"'".as_bytes().to_vec());
        assert_eq!(assets.render("row.html",context! {value=>value}),"雪&lt;&amp;&gt;&quot;&#39;");
    }

    #[test]
    fn full_unsigned_display_values_preserve_decimal_digits() {
        let assets=set(&[("row.html","{{ number }}|{{ text }}|{{ markup }}")]);
        for (number,digits) in [(i64::MAX as u64+1,"9223372036854775808"),(u64::MAX,"18446744073709551615")] {
            assert_eq!(assets.render("row.html",context! {number,text=>number.to_string(),markup=>html(number.to_string())}),format!("{digits}|{digits}|{digits}"));
        }
    }

    #[test]
    fn document_seeds_and_sheet_figures_preserve_full_unsigned_values() {
        let assets=Assets::built_in();
        for (seed,digits,grouped_digits) in [(i64::MAX as u64+1,"9223372036854775808","9,223,372,036,854,775,808"),(u64::MAX,"18446744073709551615","18,446,744,073,709,551,615")] {
            let document=assets.render("document.html",context! {seed,style=>html(""),bar=>Vec::<Value>::new(),pages=>Vec::<Value>::new(),icons=>html(""),library=>html(""),anchor_kinds=>"",script=>html("")});
            assert!(document.contains(&format!("<title>A world history · seed {digits}</title>")));
            let sheet=super::super::sheets::Facts::default().add("Total XP",super::super::grouped(seed)).html(assets,"");
            assert!(sheet.contains(grouped_digits),"{sheet}");
        }
    }

    #[test]
    fn caller_owned_and_standalone_battle_templates_write_identical_bytes() {
        let assets=Assets::built_in();
        let standalone=a2_battle_text::sheet::built_in();
        let values=context! {key=>"雪\"<&'",label=>"狼\"<&'",amount=>4,counted=>true,emphasis=>"usual"};
        for name in ["battle/deferred.html","battle/damage.html","battle/healing.html"] {
            assert_eq!(assets.render(name,values.clone()),standalone.render(name,values.clone()),"{name}");
        }
    }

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
    fn scalar_tags_match_the_full_template_engine() {
        let assets=Assets::built_in();
        let values=&[("class","ref"),("key","p1"),("kind","player"),("attrs"," data-extra=\"yes\""),
            ("label","雪 <name> & 'friend'"),("prefix","<a>who</a>"),("said","<small>why</small>"),
            ("title","a \"aside\""),("head","data-sheet=\"p1\""),("floors"," data-floors=\"f1\""),
            ("body","<p>body</p>"),("width","12"),("height","24"),("points","0,0 1,2"),("x","1"),("y","2"),
            ("fragments","<template>piece</template>"),("id","17"),("space"," "),
            ("name","title"),("result","won"),("value","<&'\""),("eyebrow","Person"),("tip","a tip")];
        let context=Value::from_pairs(values.iter().map(|(name,value)|((*name).to_owned(),Value::from(*value))));
        for &name in scalar::NAMES {assert_eq!(assets.render_inline(name,values),assets.render(name,context.clone()),"{name}");}
    }

    #[test]
    fn the_built_in_set_and_its_directory_are_the_same_files() {
        let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("src/report");
        let (built,read)=(Assets::built_in(),Assets::from_dir(&dir).unwrap());
        assert!(built.style==read.style&&built.script==read.script);
        let names=|assets:&Assets|{let mut names:Vec<String>=assets.templates.templates().map(|(name,_)|name.to_owned()).collect();names.sort();names};
        assert_eq!(names(built),names(&read),"every template in the directory is compiled in, and no other");
        for (name,template) in read.templates.templates() {assert_eq!(built.templates.get_template(name).unwrap().source(),template.source(),"{name}");}
        assert!(Assets::from_dir(&dir.join("vendor")).err().expect("the directory holds no set").to_string().contains("style/tokens.css"),"a directory without the files says which is missing");
    }
}
