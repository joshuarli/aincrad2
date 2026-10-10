//! The shape every sheet shares: a lede (one sentence that says what this is and the one fact
//! worth keeping), a row of highlights (a few figures or chips), then sections whose summary is a
//! sentence that makes a claim, each with the count of what it holds. The first section is open
//! and the rest are closed, so a sheet shows its point and lets the reader ask for the rest.
use std::fmt::Display;
use minijinja::{context,Value};
use super::assets::html;

/// The most figures a highlights row holds. More is a table, which the sections are for.
pub(super) const MAX_HIGHLIGHTS:usize=5;

/// A sheet being laid out. Every text is trusted markup, as a sentence with its links is: callers escape
/// what they interpolate.
pub(super) struct Skeleton {lede:String,highlights:Vec<Value>,sections:Vec<Value>}

impl Skeleton {
    pub(super) fn new(lede:impl Display)->Self {Self {lede:lede.to_string(),highlights:Vec::new(),sections:Vec::new()}}
    /// A figure under its label, in the row under the lede.
    pub(super) fn highlight(mut self,label:impl Display,value:impl Display)->Self {
        self.highlights.push(context! {label=>html(label.to_string()),value=>html(value.to_string())});self
    }
    /// A section: `key` names what it is for a script or a test to find it by, `lead` is its claim and `count` how many things it holds, where it holds a number of them. A section with
    /// nothing in it is left out, and the first one written is open.
    pub(super) fn section(mut self,key:&str,lead:impl Display,count:Option<usize>,body:impl Display)->Self {
        let body=body.to_string();
        if body.trim().is_empty() {return self;}
        let open=self.sections.is_empty();
        self.sections.push(context! {key,lead=>html(lead.to_string()),count,body=>html(body),open});self
    }
    pub(super) fn html(self,assets:&super::Assets)->String {
        assert!(self.highlights.len()<=MAX_HIGHLIGHTS,"a sheet's highlights are at most {MAX_HIGHLIGHTS} figures");
        assets.render("skeleton.html",context! {lede=>html(self.lede),highlights=>self.highlights,sections=>self.sections})
    }
}

/// The words of a markup heading at the head of `body`, and what follows it. A renderer that heads its own block says what the
/// block is in a label; the section's claim replaces it.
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
}
