//! Small pieces of presentation shared by prose renderers. Callers supply already escaped
//! prose, including mentions; the templates own its surrounding markup.
use std::fmt::Display;
use minijinja::context;
use super::{escape,Assets,sheets::Ctx};

/// A list longer than this shows only its first `MORE_SHOWN` rows and folds the rest away.
const MORE_AFTER:usize=6;
const MORE_SHOWN:usize=4;
/// The most rows of one list a sheet writes; a list past it says how many it left out.
pub(super) const MORE_ROWS:usize=24;

impl Ctx<'_> {
    pub(super) fn data(&self,name:&str,value:impl Display)->String {data(self.assets,name,value)}
    pub(super) fn meta(&self,prefix:impl AsRef<str>,said:impl AsRef<str>)->String {
        self.assets.render_inline("inline-meta.html",&[("prefix",prefix.as_ref()),("said",said.as_ref())])
    }
    pub(super) fn fight_chips(&self,said:impl AsRef<str>)->String {
        self.assets.render_inline("inline-fights.html",&[("said",said.as_ref())])
    }
    /// A word for how something came out, coloured by the outcome vocabulary (`won`,
    /// `defeated`, `retreated`; anything else stays neutral).
    pub(super) fn outcome(&self,said:impl AsRef<str>,result:&str)->String {
        self.assets.render_inline("inline-outcome.html",&[("said",said.as_ref()),("result",result)])
    }
    pub(super) fn bold(&self,said:impl AsRef<str>)->String {
        self.assets.render_inline("inline-bold.html",&[("said",said.as_ref())])
    }
    pub(super) fn aside(&self,title:impl AsRef<str>,said:impl AsRef<str>)->String {
        self.assets.render_inline("inline-aside.html",&[("title",title.as_ref()),("said",said.as_ref())])
    }
    pub(super) fn lines(&self,lines:impl IntoIterator<Item=String>)->String {lines.into_iter().collect::<Vec<_>>().join(&line_break(self.assets))}
    /// A list of rows, one to a line. A long one shows its first few rows and keeps the rest behind a
    /// disclosure that says how many: `rows` are the rows the caller wrote (at most `MORE_ROWS`) and
    /// `total` how many the list has.
    pub(super) fn more(&self,rows:Vec<String>,total:usize)->String {
        let line=line_break(self.assets);
        if total<=MORE_AFTER {return rows.join(&line);}
        // Each row of a long list is a line of its own, which the page's policy treats as a card.
        let lines=|rows:&[String]|rows.iter().map(|row|format!("<div class=\"row\">{row}</div>")).collect::<String>();
        let (head,rest)=rows.split_at(MORE_SHOWN.min(rows.len()));
        let mut folded=lines(rest);
        if total>rows.len() {folded.push_str(&format!("<div class=\"row\">{}</div>",escape(&self.say_counted("sheet-more-unlisted",total-rows.len(),&[]))));}
        format!("{}{}",lines(head),self.assets.render("inline-more.html",context! {summary=>self.say_counted("sheet-more",total-head.len(),&[]),said=>super::assets::html(folded)}))
    }
}

pub(super) fn line_break(assets:&Assets)->String {assets.render_inline("line-break.html",&[])}

/// Attribute names are presentation hooks chosen by the caller; values remain escaped text.
pub(super) fn data(assets:&Assets,name:&str,value:impl Display)->String {
    assets.render_inline("data-attribute.html",&[("space"," "),("name",name),("value",&value.to_string())])
}
