//! The shape every sheet shares under the head its dialog draws: a lede (one sentence that
//! says what this is and the one fact worth keeping), a strip of facts, then sections headed
//! by what they hold, each of a few rows and the one link to the rest. Every section is
//! shown: a sheet that runs long is summarised, never folded away.
use std::fmt::Display;
use minijinja::{context,Value};
use super::assets::html;

/// The most figures a strip of facts holds. More is a list, which the sections are for.
/// Five while the person sheet still lists its purse in the strip; four once it does not.
pub(super) const MAX_HIGHLIGHTS:usize=5;
/// The most rows a section shows before the one link that opens the rest.
pub(super) const MAX_ROWS:usize=5;

/// Which of a sheet's two columns a section is set in.
#[derive(Clone,Copy,PartialEq,Eq)]
pub(super) enum Column {Left,Right}

/// One row of a section's list. Every text is trusted markup: callers escape what they interpolate.
pub(super) enum Row {
    /// A name with its muted detail at the left and a figure at the right.
    Plain {name:String,detail:String,value:String},
    /// A day or span of days and what was told of it; `accent` marks the one moment the sheet turns on.
    Dated {when:String,told:String,accent:bool},
}

/// The link that opens what a list leaves out: `said` is its words ("and 37 more"), `key` the entry it opens
/// and `kind` that entry's kind.
pub(super) struct More {pub(super) said:String,pub(super) key:String,pub(super) kind:&'static str}

/// The rows of a section: the first [`MAX_ROWS`] of `rows`, and, where there are more, the link `more` makes
/// from how many were left out.
pub(super) fn rows(assets:&super::Assets,mut rows:Vec<Row>,more:impl FnOnce(usize)->More)->String {
    let rest=(rows.len()>MAX_ROWS).then(||more(rows.len()-MAX_ROWS));
    rows.truncate(MAX_ROWS);
    let lines:Vec<Value>=rows.into_iter().map(|row|match row {
        Row::Plain {name,detail,value}=>context! {dated=>false,name=>html(name),detail=>html(detail),value=>html(value)},
        Row::Dated {when,told,accent}=>context! {dated=>true,when=>html(when),told=>html(told),accent},
    }).collect();
    let rest=rest.map(|More {said,key,kind}|context! {said=>html(said),key,kind});
    assets.render("skeleton.html",context! {view=>"rows",lines,rest})
}

/// A sheet being laid out. Every text is trusted markup, as a sentence with its links is: callers escape
/// what they interpolate.
pub(super) struct Skeleton {lede:String,highlights:Vec<Value>,sections:Vec<(Option<Column>,Value)>}

impl Skeleton {
    pub(super) fn new(lede:impl Display)->Self {Self {lede:lede.to_string(),highlights:Vec::new(),sections:Vec::new()}}
    /// A figure under its label, in the strip under the lede.
    pub(super) fn highlight(mut self,label:impl Display,value:impl Display)->Self {
        self.highlights.push(context! {label=>html(label.to_string()),value=>html(value.to_string()),described=>false});self
    }
    /// A section, the width of the sheet: `key` names what it is for a script or a test to find it by, `lead` is
    /// what it is headed by (a section with no lead is a group with no heading) and `count` how many things it holds,
    /// where it holds a number of them (the lead says it in words; the count is for whoever reads the markup). A section with nothing in it is left out.
    pub(super) fn section(self,key:&str,lead:impl Display,count:Option<usize>,body:impl Display)->Self {self.placed(None,key,lead,count,body)}
    /// The same, set in one of the sheet's two columns. The columns stand where the first section given to one is.
    pub(super) fn section_in(self,column:Column,key:&str,lead:impl Display,count:Option<usize>,body:impl Display)->Self {self.placed(Some(column),key,lead,count,body)}
    fn placed(mut self,column:Option<Column>,key:&str,lead:impl Display,count:Option<usize>,body:impl Display)->Self {
        let body=body.to_string();
        if body.trim().is_empty() {return self;}
        self.sections.push((column,context! {key,lead=>html(lead.to_string()),count,body=>html(body)}));self
    }
    pub(super) fn html(self,assets:&super::Assets)->String {
        assert!(self.highlights.len()<=MAX_HIGHLIGHTS,"a sheet's facts are at most {MAX_HIGHLIGHTS} figures");
        let mut blocks=Vec::new();
        let mut columns_at=None;
        let (mut left,mut right)=(Vec::new(),Vec::new());
        for (column,section) in self.sections {
            match column {
                None=>blocks.push(section),
                Some(side)=>{
                    columns_at.get_or_insert(blocks.len());
                    if side==Column::Left {left.push(section);} else {right.push(section);}
                },
            }
        }
        if let Some(at)=columns_at {blocks.insert(at,context! {left,right});}
        assets.render("skeleton.html",context! {view=>"sheet",lede=>html(self.lede),highlights=>self.highlights,blocks})
    }
}

/// The words of a markup heading at the head of `body`, and what follows it. A renderer that heads its own block says what the
/// block is in a label; the section's claim replaces it.
#[cfg(test)]
pub(super) fn without_heading(body:&str)->&str {
    let rest=body.trim_start();
    for tag in ["h3","h4"] {
        if let Some(inner)=rest.strip_prefix(&format!("<{tag}>")).and_then(|after|after.split_once(&format!("</{tag}>"))) {return inner.1;}
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_at_the_head_of_a_block_is_taken_off_it() {
        assert_eq!(without_heading("<h3>Work</h3><dl></dl>"),"<dl></dl>");
        assert_eq!(without_heading("<p>no heading</p>"),"<p>no heading</p>");
        assert_eq!(without_heading("<p>x</p><h3>Later</h3>"),"<p>x</p><h3>Later</h3>");
    }

    fn assets()->&'static super::super::Assets {super::super::Assets::built_in()}

    #[test]
    fn a_sheet_is_a_lede_a_strip_of_facts_and_sections_in_the_shells_vocabulary() {
        let html=Skeleton::new("One claim.").highlight("Level","5").section("story","Life",Some(2),"<p>x</p>").section("empty","Nothing",None,"  ").html(assets());
        assert_eq!(html,"<p class=\"lede\">One claim.</p><dl class=\"facts\"><div><dt>Level</dt><dd>5</dd></div></dl><section class=\"section\" data-section=\"story\" data-count=\"2\"><h2>Life</h2><p>x</p></section>");
    }

    #[test]
    fn columns_stand_where_the_first_section_given_to_one_is() {
        let html=Skeleton::new("L.").section("first","One",None,"a").section_in(Column::Left,"left","Two",None,"b").section("whole","Three",None,"c").section_in(Column::Right,"right","Four",None,"d").html(assets());
        let sections:Vec<&str>=html.split("data-section=\"").skip(1).map(|rest|rest.split('"').next().unwrap()).collect();
        assert_eq!(sections,["first","left","right","whole"]);
        assert!(html.contains("<div class=\"cols\"><div class=\"col\"><section class=\"section\" data-section=\"left\">")&&html.contains("</section></div><div class=\"col\"><section class=\"section\" data-section=\"right\">"),"{html}");
    }

    #[test]
    fn a_list_shows_five_rows_and_one_link_to_the_rest() {
        let many=|count:usize|(0..count).map(|index|Row::Dated {when:format!("Day {index}"),told:"x".into(),accent:index==0}).collect::<Vec<_>>();
        let more=|left:usize|More {said:format!("and {left} more"),key:"directory-floor".into(),kind:"directory"};
        let six=rows(assets(),many(8),more);
        assert_eq!(six.matches("class=\"row dated\"").count(),MAX_ROWS);
        assert!(six.ends_with("<a class=\"more\" data-ref=\"directory-floor\" data-kind=\"directory\">and 3 more</a>")&&six.contains("<span class=\"when accent\">Day 0</span>"),"{six}");
        let few=rows(assets(),many(MAX_ROWS),|_|panic!("a list that fits has nothing to link"));
        assert_eq!(few.matches("class=\"row dated\"").count(),MAX_ROWS);
        assert!(!few.contains("class=\"more\""));
        let plain=rows(assets(),vec![Row::Plain {name:"Kibaou".into(),detail:"scout".into(),value:"12 col".into()}],more);
        assert_eq!(plain,"<div class=\"row\"><span>Kibaou<span class=\"detail\">scout</span></span><span class=\"value\">12 col</span></div>");
    }
}
