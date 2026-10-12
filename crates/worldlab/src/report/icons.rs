//! The small pictures beside names. A mention carries no picture: the entry it opens says
//! `data-icon` with the index of an image, and the page's script puts that image before the
//! name. Each image the page uses is written once, in a table of data URIs the script reads.
//!
//! Most pictures are cut to what they draw. A few hundred are 512 px squares with the thing
//! small in the middle, which beside the rest reads two or three times smaller. They are not
//! re-encoded (the page has no encoder, and the files are not changed): the table says, for
//! such a picture, the part of it that is drawn, and the script shows only that part.
use std::collections::BTreeSet;
use a2_content::codex::Icons;

mod alpha;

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

/// A picture's side beyond which it is taken to have a margin worth cutting: the squares the codex keeps at full size.
const FULL_SIDE:u32=512;

/// `inset(top right bottom left)` of what a picture draws, as a share of its sides, where it is a full-size square
/// whose drawing leaves a margin; `None` for every other picture, which is shown whole.
fn drawn_part(webp:&[u8])->Option<String> {
    let (width,height,drawn)=alpha::extent(webp)?;
    if width!=FULL_SIDE||height!=FULL_SIDE {return None;}
    // Tenths of a percent, so that no figure is a fraction of a pixel's worth off.
    let share=|pixels:u32,side:u32|{let tenths=u64::from(pixels)*1000/u64::from(side);format!("{}.{}%",tenths/10,tenths%10)};
    let (top,right,bottom,left)=(drawn.top,width-1-drawn.right,height-1-drawn.bottom,drawn.left);
    if top==0&&right==0&&bottom==0&&left==0 {return None;}
    Some(format!("inset({} {} {} {})",share(top,height),share(right,width),share(bottom,height),share(left,width)))
}

/// The table of the images the page uses, as JSON from an image's index to its data URI, in a
/// script element the page reads. A picture with a margin to cut is a pair of its data URI and
/// the CSS `object-view-box` that shows the part it draws. Empty when nothing is used.
pub(super) fn table(icons:&Icons,used:&BTreeSet<u16>)->String {
    if used.is_empty() {return String::new();}
    let table:std::collections::BTreeMap<String,serde_json::Value>=used.iter().map(|&image|{
        let webp=&icons.images[usize::from(image)].webp;
        let uri=format!("data:image/webp;base64,{}",base64(webp));
        let held=match drawn_part(webp) {Some(view)=>serde_json::json!([uri,view]),None=>serde_json::Value::String(uri)};
        (image.to_string(),held)
    }).collect();
    format!("<script type=\"application/json\" id=\"icon-table\">{}</script>",serde_json::to_string(&table).expect("a table of strings serializes"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_full_size_picture_is_shown_by_the_part_it_draws_and_the_rest_whole() {
        let shipped=|name:&str|std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/icons").join(name)).expect("a shipped icon");
        // Columns 129 to 382 and rows 82 to 381 of 512: 129 left, 129 right, 82 above, 130 below.
        assert_eq!(super::drawn_part(&shipped("castle-hound.webp")).as_deref(),Some("inset(16.0% 25.1% 25.3% 25.1%)"));
        assert_eq!(super::drawn_part(&shipped("pond-carp.webp")),None,"a picture already cut to its drawing is shown whole");
        assert_eq!(super::drawn_part(b"RIFF\0\0\0\0WEBPVP8X"),None);
    }

    #[test]
    fn the_table_gives_a_cut_picture_as_its_address_and_its_part_and_the_rest_as_the_address() {
        use a2_content::codex::{IconImage,Icons};
        let dir=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/icons");
        let image=|name:&str|IconImage {webp:std::fs::read(dir.join(name)).expect("a shipped icon")};
        let icons=Icons {images:vec![image("castle-hound.webp"),image("pond-carp.webp")],..Default::default()};
        let table:serde_json::Value=serde_json::from_str(super::table(&icons,&[0,1].into()).split('>').nth(1).unwrap().trim_end_matches("</script")).unwrap();
        assert_eq!(table["0"][1],"inset(16.0% 25.1% 25.3% 25.1%)");
        assert!(table["0"][0].as_str().unwrap().starts_with("data:image/webp;base64,"));
        assert!(table["1"].as_str().unwrap().starts_with("data:image/webp;base64,"),"a picture shown whole is its address alone");
    }

    #[test]
    fn every_full_size_picture_the_codex_keeps_can_be_cut() {
        let dir=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/icons");
        let mut full=0;
        for entry in std::fs::read_dir(dir).expect("the icons") {
            let path=entry.expect("an icon").path();
            let webp=std::fs::read(&path).expect("an icon file");
            if webp.get(24..30).is_some_and(|size|size==[0xff,0x01,0x00,0xff,0x01,0x00]) {
                full+=1;
                assert!(super::drawn_part(&webp).is_some(),"{} is a full-size square this does not read",path.display());
            }
        }
        assert!(full>0,"the codex has full-size pictures");
    }

    #[test]
    fn base64_pads_to_whole_groups() {
        assert_eq!(super::base64(b""),"");
        assert_eq!(super::base64(b"f"),"Zg==");
        assert_eq!(super::base64(b"fo"),"Zm8=");
        assert_eq!(super::base64(b"foo"),"Zm9v");
        assert_eq!(super::base64(b"foob"),"Zm9vYg==");
    }
}
