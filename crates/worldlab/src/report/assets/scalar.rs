//! Tiny repeated tags have only named text or markup slots. Compile their literal
//! pieces once so each mention writes directly into its final string.
use super::escape_into;

pub(super) const NAMES:&[&str]=&[
    "inline-meta.html","inline-meta-only.html","inline-fights.html","inline-bold.html","inline-outcome.html","inline-aside.html","line-break.html",
    "mention.html","term-mention.html","library-entry.html","library-stub.html","inline-why.html","spark-line.html",
    "fragment-bank.html","fragment.html","fragment-marker.html","data-attribute.html","entry-head.html",
];

enum Piece {Literal(String),Slot {name:String,markup:bool}}
pub(super) struct ScalarTemplate {pieces:Vec<Piece>,literal_size:usize}
impl ScalarTemplate {
    pub(super) fn compile(source:&str)->Result<Self,String> {
        let mut pieces=Vec::new();let mut rest=source;let mut literal_size=0;
        while let Some(at)=rest.find('{') {
            if rest[at..].starts_with("{%")||rest[at..].starts_with("{#") {return Err("scalar tags accept only named slots".into());}
            if !rest[at..].starts_with("{{") {
                let end=at+1;pieces.push(Piece::Literal(rest[..end].into()));literal_size+=end;rest=&rest[end..];continue;
            }
            if at>0 {pieces.push(Piece::Literal(rest[..at].into()));literal_size+=at;}
            let tail=&rest[at+2..];let end=tail.find("}}").ok_or("unclosed scalar slot")?;
            let expression=tail[..end].trim();
            let (name,markup)=match expression.split_once('|') {Some((name,filter)) if filter.trim()=="safe"=>(name.trim(),true),Some(_)=>return Err("scalar slots accept only the safe filter".into()),None=>(expression,false)};
            if name.is_empty()||!name.bytes().enumerate().all(|(index,byte)|byte.is_ascii_alphabetic()||byte==b'_'||(index>0&&byte.is_ascii_digit())) {return Err(format!("invalid scalar slot {name:?}"));}
            pieces.push(Piece::Slot {name:name.into(),markup});rest=&tail[end+2..];
        }
        if !rest.is_empty() {pieces.push(Piece::Literal(rest.into()));literal_size+=rest.len();}
        Ok(Self {pieces,literal_size})
    }
    pub(super) fn render(&self,values:&[(&str,&str)])->String {
        let mut out=String::with_capacity(self.literal_size+values.iter().map(|(_,value)|value.len()).sum::<usize>());
        for piece in &self.pieces {match piece {
            Piece::Literal(text)=>out.push_str(text),
            Piece::Slot {name,markup}=>{
                let value=values.iter().find(|(key,_)|*key==name).unwrap_or_else(||panic!("scalar template slot {name} was not supplied")).1;
                if *markup {out.push_str(value);} else {escape_into(&mut out,value).expect("string write");}
            }
        }}
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authored_tags_escape_text_and_preserve_explicit_markup() {
        let template=ScalarTemplate::compile("<a title=\"{{ tip }}\">{{ label }}{{ aside|safe }}</a>").unwrap();
        assert_eq!(template.render(&[("tip","a\"<&'"),("label","雪 & <"),("aside","<small>why</small>")]),"<a title=\"a&quot;&lt;&amp;&#39;\">雪 &amp; &lt;<small>why</small></a>");
    }
    #[test]
    fn unsupported_expressions_fail_before_rendering() {
        for source in ["{% if yes %}x{% endif %}","{{ label|escape }}","{{ item.name }}","{{ name", "{# comment #}"] {assert!(ScalarTemplate::compile(source).is_err(),"{source}");}
    }
    #[test]
    #[should_panic(expected="slot absent was not supplied")]
    fn missing_values_fail_loudly() {ScalarTemplate::compile("{{ absent }}").unwrap().render(&[]);}
}
