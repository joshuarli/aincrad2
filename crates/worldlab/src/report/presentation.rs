//! Small pieces of presentation shared by prose renderers. Callers supply already escaped
//! prose, including mentions; the templates own its surrounding markup.
use std::fmt::Display;
use super::{escape,Assets,sheets::Ctx};

/// The most rows of one list a sheet writes; a list past it says in one sentence how many it left out.
pub(super) const LIST_ROWS:usize=6;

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
    /// A list of rows, one to a line: the first `LIST_ROWS` of them, then one sentence that says how many the list has
    /// beyond those. `rows` are the rows the caller wrote (at most `LIST_ROWS`) and `total` how many the list has.
    pub(super) fn capped(&self,rows:Vec<String>,total:usize)->String {
        if total<=LIST_ROWS {return rows.join(&line_break(self.assets));}
        // Each row of a long list is a line of its own, which the page's policy treats as a card.
        let shown=rows.len().min(LIST_ROWS);
        let mut lines:String=rows[..shown].iter().map(|row|format!("<div class=\"row\">{row}</div>")).collect();
        lines.push_str(&format!("<div class=\"row\">{}</div>",escape(&self.say_counted("sheet-more-unlisted",total-shown,&[]))));
        lines
    }
}

pub(super) fn line_break(assets:&Assets)->String {assets.render_inline("line-break.html",&[])}

/// Attribute names are presentation hooks chosen by the caller; values remain escaped text.
pub(super) fn data(assets:&Assets,name:&str,value:impl Display)->String {
    assets.render_inline("data-attribute.html",&[("space"," "),("name",name),("value",&value.to_string())])
}
