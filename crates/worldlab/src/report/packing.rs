//! Inert template runs travel as gzip data. The browser restores each run in place
//! before expanding shared fragments or reading entries; the story stays ordinary markup.
use std::io::Write;
use std::ops::Range;
use flate2::{Compression,GzBuilder};
use serde::{Deserialize,Serialize};
use minijinja::context;
use super::{Assets,assets::html};

const BASE64:&[u8;64]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const VERSION:u8=1;

#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct PackedReport {version:u8,chunks:Vec<String>}

/// The complete JSON and template envelopes must be smaller than the inert source
/// they replace. Small reports retain their ordinary template elements.
pub(super) fn pack(assets:&Assets,source:&str)->String {
    let regions=inert_regions(source);
    if regions.is_empty() {return source.to_owned();}
    let chunks=regions.iter().map(|region|encode_base64(&compress(source[region.clone()].as_bytes()))).collect();
    let mut payload=serde_json::to_string(&PackedReport {version:VERSION,chunks}).expect("packed report is JSON text").replace('<',"\\u003c");
    let replacements=regions.iter().enumerate().map(|(index,_)|assets.render("packed-region.html",context! {index,payload=>html(if index==0 {std::mem::take(&mut payload)} else {String::new()})})).collect::<Vec<_>>();
    let original:usize=regions.iter().map(|range|range.len()).sum();
    let packed:usize=replacements.iter().map(String::len).sum();
    if packed>=original {return source.to_owned();}
    let mut output=String::with_capacity(source.len()-original+packed);let mut from=0;
    for (region,replacement) in regions.into_iter().zip(replacements) {
        output.push_str(&source[from..region.start]);output.push_str(&replacement);from=region.end;
    }
    output.push_str(&source[from..]);output
}

/// The stream carries no clock, filename, or host platform metadata.
fn compress(source:&[u8])->Vec<u8> {
    let mut gzip=GzBuilder::new().mtime(0).operating_system(255).write(Vec::new(),Compression::default());
    gzip.write_all(source).expect("report gzip accepts its source");
    gzip.finish().expect("report gzip finishes")
}

fn encode_base64(source:&[u8])->String {
    let mut encoded=String::with_capacity(source.len().div_ceil(3)*4);
    for chunk in source.chunks(3) {
        let a=chunk[0];let b=chunk.get(1).copied().unwrap_or(0);let c=chunk.get(2).copied().unwrap_or(0);
        encoded.push(char::from(BASE64[usize::from(a>>2)]));
        encoded.push(char::from(BASE64[usize::from((a&3)<<4|b>>4)]));
        encoded.push(if chunk.len()>1 {char::from(BASE64[usize::from((b&15)<<2|c>>6)])} else {'='});
        encoded.push(if chunk.len()>2 {char::from(BASE64[usize::from(c&63)])} else {'='});
    }
    encoded
}

fn name_byte(byte:u8)->bool {byte.is_ascii_alphanumeric()||matches!(byte,b'-'|b':'|b'_')}
fn tag_end(bytes:&[u8],start:usize)->usize {
    let mut quote=None;
    for (offset,byte) in bytes[start+1..].iter().copied().enumerate() {
        if quote==Some(byte) {quote=None;}
        else if quote.is_none() {match byte {b'\''|b'"'=>quote=Some(byte),b'>'=>return start+1+offset,_=>{}}}
    }
    panic!("a report tag closes")
}
fn raw_end(source:&str,name:&str,from:usize)->usize {
    let mut cursor=from;
    while let Some(offset)=source[cursor..].find('<') {
        cursor+=offset;
        let start=cursor+2;let end=start+name.len();
        if source.as_bytes().get(cursor+1)==Some(&b'/')&&source.get(start..end).is_some_and(|text|text.eq_ignore_ascii_case(name))&&source.as_bytes().get(end).is_some_and(|byte|byte.is_ascii_whitespace()||*byte==b'>') {return tag_end(source.as_bytes(),cursor)+1;}
        cursor+=1;
    }
    panic!("a report raw-text element closes")
}
fn raw_text(name:&str)->bool {["script","style","title","textarea","noscript"].iter().any(|known|name.eq_ignore_ascii_case(known))}
fn void(name:&str)->bool {["area","base","br","col","embed","hr","img","input","link","meta","param","source","track","wbr"].iter().any(|known|name.eq_ignore_ascii_case(known))}

/// Only body-level templates are moved. Templates in SVG, tables, or custom wrappers
/// retain their parsing context and stay ordinary markup.
fn inert_regions(source:&str)->Vec<Range<usize>> {
    let bytes=source.as_bytes();let mut stack:Vec<&str>=Vec::new();let mut active=None;let mut regions:Vec<Range<usize>>=Vec::new();let mut cursor=0;
    while let Some(offset)=source[cursor..].find('<') {
        let start=cursor+offset;
        if source[start..].starts_with("<!--") {cursor=source[start+4..].find("-->").map(|end|start+4+end+3).expect("a report comment closes");continue;}
        let end=tag_end(bytes,start);let closing=bytes.get(start+1)==Some(&b'/');let name_start=start+1+usize::from(closing);let mut name_end=name_start;
        while name_end<end&&name_byte(bytes[name_end]) {name_end+=1;}
        let name=&source[name_start..name_end];cursor=end+1;
        if name.is_empty() {continue;}
        if closing {
            let at=stack.iter().rposition(|opened|opened.eq_ignore_ascii_case(name)).expect("a report closing tag has an opening");
            if let Some((first,depth))=active&&depth==at&&name.eq_ignore_ascii_case("template") {
                if let Some(previous)=regions.last_mut().filter(|previous|previous.end==first) {previous.end=cursor;} else {regions.push(first..cursor);}
                active=None;
            }
            stack.truncate(at);
        } else if raw_text(name) {cursor=raw_end(source,name,cursor);}
        else if !void(name)&&bytes.get(end.wrapping_sub(1))!=Some(&b'/') {
            if name.eq_ignore_ascii_case("template")&&stack.last().is_some_and(|parent|parent.eq_ignore_ascii_case("body")) {active=Some((start,stack.len()));}
            stack.push(name);
        }
    }
    assert!(active.is_none(),"a report template closes");regions
}

#[cfg(test)]
fn decode_base64(source:&str)->Vec<u8> {
    let bytes=source.as_bytes();assert_eq!(bytes.len()%4,0,"base64 has complete quartets");
    let digit=|byte:u8|BASE64.iter().position(|known|*known==byte).map(|index|u8::try_from(index).expect("base64 digits fit")).expect("base64 has a known digit");
    let mut decoded=Vec::with_capacity(bytes.len()/4*3);
    for (index,chunk) in bytes.chunks(4).enumerate() {
        let a=digit(chunk[0]);let b=digit(chunk[1]);decoded.push(a<<2|b>>4);
        if chunk[2]==b'=' {assert!(index+1==bytes.len()/4&&chunk[3]==b'='&&b&15==0,"base64 padding is canonical");continue;}
        let c=digit(chunk[2]);decoded.push(b<<4|c>>2);
        if chunk[3]==b'=' {assert!(index+1==bytes.len()/4&&c&3==0,"base64 padding is canonical");continue;}
        decoded.push(c<<6|digit(chunk[3]));
    }
    decoded
}

#[cfg(test)]
fn inflate(source:&str)->String {
    use std::io::Read;
    let bytes=decode_base64(source);let mut gzip=flate2::bufread::GzDecoder::new(bytes.as_slice());let mut decoded=Vec::new();
    gzip.read_to_end(&mut decoded).expect("packed report gzip validates and finishes");
    assert!(gzip.into_inner().is_empty(),"packed report gzip has no trailing data");
    String::from_utf8(decoded).expect("packed report is valid UTF-8")
}

/// Test assertions see the original template source, before either browser expansion.
#[cfg(test)]
pub(super) fn expand_for_test(source:&str)->String {
    const START:&str="<script type=\"application/json\" data-report-packed=\"";
    let mut regions=Vec::new();let mut cursor=0;
    while let Some(at)=source[cursor..].find(START) {
        let start=cursor+at;let number_start=start+START.len();let number_end=source[number_start..].find('"').map(|end|number_start+end).expect("a packed location closes");
        let index:usize=source[number_start..number_end].parse().expect("a packed location is numeric");
        assert_eq!(index,regions.len(),"packed locations are ordered");
        let body=tag_end(source.as_bytes(),start)+1;let end=source[body..].find("</script>").map(|end|body+end).expect("a packed payload closes");
        regions.push((start..end+9,body..end));cursor=end+9;
    }
    if regions.is_empty() {return source.to_owned();}
    let payload:PackedReport=serde_json::from_str(&source[regions[0].1.clone()]).expect("a packed payload is valid JSON");
    assert_eq!(payload.version,VERSION,"a packed payload uses its decoder's version");
    assert_eq!(payload.chunks.len(),regions.len(),"each packed location has a chunk");
    let restored=payload.chunks.iter().map(|chunk|inflate(chunk)).collect::<Vec<_>>();
    let mut output=String::new();let mut from=0;
    for ((range,body),chunk) in regions.into_iter().zip(restored) {
        assert!(body.is_empty()||from==0,"only the first packed location carries data");
        output.push_str(&source[from..range.start]);output.push_str(&chunk);from=range.end;
    }
    output.push_str(&source[from..]);output
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inert_runs_round_trip_exactly_without_moving_visible_markup() {
        let row="<template data-sheet=\"p0\"><p class=\"note\">Ren &amp; 雪 💥 é says '~0~~' and &lt;/script&gt;.</p><template><b>Nested</b></template></template>";
        let source=format!("<!doctype html><html><body><p>Visible ~0</p>{}<div>Between</div><script>const s = '<template>not an element</template>';</script><template id=\"report-fragments\">{}</template></body></html>",row.repeat(100),row.repeat(100));
        let packed=pack(Assets::built_in(),&source);
        assert!(packed.len()<source.len());assert!(packed.contains("<p>Visible ~0</p>"));assert!(packed.contains("<div>Between</div>"));
        assert_eq!(expand_for_test(&packed),source);
        let start=packed.find("data-report-packed=\"0\">").unwrap()+"data-report-packed=\"0\">".len();
        let payload=packed[start..].split("</script>").next().unwrap();assert!(!payload.contains('<'),"packed JSON cannot close or start an HTML element");
    }
    #[test]
    fn template_contexts_and_small_reports_stay_ordinary_markup() {
        let source="<html><body><svg><template><text>Still SVG</text></template></svg><table><tr><td><template><p>In a cell</p></template></td></tr></table><div><template><p>Wrapped</p></template></div><textarea><template>Literal</template></textarea><template><p>Tiny</p></template></body></html>";
        assert_eq!(inert_regions(source).len(),1);assert_eq!(pack(Assets::built_in(),source),source);
    }
    #[test]
    fn gzip_header_and_bytes_have_no_clock_or_host_input() {
        let source="<template><p>雪 💥 é and '</script>'</p></template>".repeat(100);let first=compress(source.as_bytes());
        assert_eq!(&first[..10],&[31,139,8,0,0,0,0,0,0,255]);
        for _ in 0..3 {assert_eq!(compress(source.as_bytes()),first);}
        assert_eq!(inflate(&encode_base64(&first)),source);
    }
    #[test]
    fn base64_quartets_and_padding_preserve_all_bytes() {
        for (source,encoded) in [("",""),("f","Zg=="),("fo","Zm8="),("foo","Zm9v"),("foob","Zm9vYg=="),("fooba","Zm9vYmE="),("foobar","Zm9vYmFy")] {
            assert_eq!(encode_base64(source.as_bytes()),encoded);assert_eq!(decode_base64(encoded),source.as_bytes());
        }
        let bytes=(0..=255).collect::<Vec<u8>>();assert_eq!(decode_base64(&encode_base64(&bytes)),bytes);
        for invalid in ["A","AAA","A===","Zg=Z","Zh==","Zm9=","Zg==AAAA","Zg==\n","Zm 9v","💥"] {assert!(std::panic::catch_unwind(||decode_base64(invalid)).is_err(),"{invalid}");}
    }
    #[test]
    fn corrupt_and_truncated_streams_are_rejected() {
        let gzip=compress(b"<template>Kept source</template>");let mut corrupt=gzip.clone();let at=corrupt.len()-8;corrupt[at]^=1;
        assert!(std::panic::catch_unwind(||inflate(&encode_base64(&corrupt))).is_err());
        for length in [0,1,9,gzip.len()-1] {assert!(std::panic::catch_unwind(||inflate(&encode_base64(&gzip[..length]))).is_err(),"truncation at {length}");}
    }
    #[test]
    fn trailing_bytes_and_multiple_members_are_rejected() {
        let gzip=compress(b"Kept source");
        for tail in [vec![1],compress(b"Another member")] {
            let mut joined=gzip.clone();joined.extend(tail);
            assert!(std::panic::catch_unwind(||inflate(&encode_base64(&joined))).is_err());
        }
        assert_eq!(inflate(&encode_base64(&compress(b""))),"");
    }
    #[test]
    #[should_panic(expected="valid UTF-8")]
    fn invalid_utf8_is_rejected_after_gzip_validation() {inflate(&encode_base64(&compress(&[255,254])));}
}
