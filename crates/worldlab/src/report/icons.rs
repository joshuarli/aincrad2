//! The small pictures beside names. A mention carries no picture: the entry it opens says
//! `data-icon` with the index of an image, and the page's script puts that image before the
//! name. Each image the page uses is written once, in a table of data URIs the script reads.
use std::collections::BTreeSet;
use a2_content::codex::Icons;

const BASE64:&[u8;64]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(bytes:&[u8])->String {
    let mut out=String::with_capacity(bytes.len().div_ceil(3)*4);
    for chunk in bytes.chunks(3) {
        let word=chunk.iter().enumerate().fold(0u32,|word,(at,byte)|word|u32::from(*byte)<<(16-8*at));
        for at in 0..4 {
            if at<=chunk.len() {out.push(char::from(BASE64[(word>>(18-6*at)&63) as usize]));} else {out.push('=');}
        }
    }
    out
}

/// The table of the images the page uses, as JSON from an image's index to its data URI, in a
/// script element the page reads. Empty when nothing is used.
pub(super) fn table(icons:&Icons,used:&BTreeSet<u16>)->String {
    if used.is_empty() {return String::new();}
    let table:std::collections::BTreeMap<String,String>=used.iter().map(|&image|(image.to_string(),format!("data:image/webp;base64,{}",base64(&icons.images[usize::from(image)].webp)))).collect();
    format!("<script type=\"application/json\" id=\"icon-table\">{}</script>",serde_json::to_string(&table).expect("a table of strings serializes"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_pads_to_whole_groups() {
        assert_eq!(super::base64(b""),"");
        assert_eq!(super::base64(b"f"),"Zg==");
        assert_eq!(super::base64(b"fo"),"Zm8=");
        assert_eq!(super::base64(b"foo"),"Zm9v");
        assert_eq!(super::base64(b"foob"),"Zm9vYg==");
    }
}
