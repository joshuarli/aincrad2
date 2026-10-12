//! The extent of what a WebP picture draws, read from its alpha plane.
//!
//! The pictures of the codex are extended WebP files whose alpha is coded as a lossless
//! (VP8L) stream. Only the alpha plane is read, and only far enough to know where it is not
//! empty: the colour is never decoded. The decoder is the lossless format's own (prefix
//! codes, backward references, a colour cache and the four inverse transforms), restricted to
//! what an alpha stream is: an image stream without its header whose green channel is the
//! alpha.
//!
//! Why hand-rolled: the page is built without an image library (no new dependency to vet, and none in the tree reads
//! WebP), and reading the alpha extent of an icon takes about 2 ms and adds 2.7 KB to a 12 MB page. Anything this
//! does not read with confidence (a malformed stream, an over-subscribed or incomplete prefix code, a canvas larger
//! than the codex's full-size square) gives `None`, and the icon is shown whole, as it was before trimming.

/// The box a picture draws in, in pixels of the picture, both ends inclusive.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub(super) struct Extent {pub(super) left:u32,pub(super) top:u32,pub(super) right:u32,pub(super) bottom:u32}

/// The largest canvas read: the codex's full-size square. It bounds everything sized from a header.
const LARGEST_SIDE:u32=512;

/// An alpha value at or under this is the edge of a soft shape and not part of the picture.
const FAINT:u8=8;

/// The canvas of an extended WebP file and where the extent of its alpha lies. `None` for anything that is not an
/// extended WebP with an alpha plane this reads (a picture that has no margin to take off, or that it cannot read).
pub(super) fn extent(webp:&[u8])->Option<(u32,u32,Extent)> {
    if webp.get(..4)? != b"RIFF" || webp.get(8..12)? != b"WEBP" {return None;}
    let mut at=12;
    let (mut canvas,mut alpha)=(None,None);
    while at+8<=webp.len() {
        let size=usize::try_from(u32::from_le_bytes(webp[at+4..at+8].try_into().ok()?)).ok()?;
        let body=webp.get(at+8..at+8+size)?;
        match &webp[at..at+4] {
            b"VP8X" if body.len()>=10 => {
                let width=1+u32::from_le_bytes([body[4],body[5],body[6],0]);
                let height=1+u32::from_le_bytes([body[7],body[8],body[9],0]);
                canvas=Some((width,height));
            },
            b"ALPH" => alpha=Some(body),
            _ => {},
        }
        at+=8+size+(size&1);
    }
    let ((width,height),body)=(canvas?,alpha?);
    if width>LARGEST_SIDE||height>LARGEST_SIDE {return None;}
    let plane=plane(body,width,height)?;
    let (mut left,mut top,mut right,mut bottom)=(u32::MAX,u32::MAX,0,0);
    for (index,value) in plane.iter().enumerate() {
        if *value<=FAINT {continue;}
        let (x,y)=(u32::try_from(index).ok()? % width,u32::try_from(index).ok()? / width);
        left=left.min(x);right=right.max(x);top=top.min(y);bottom=bottom.max(y);
    }
    if left==u32::MAX {return None;}
    Some((width,height,Extent {left,top,right,bottom}))
}

/// The alpha plane of an `ALPH` chunk, one byte a pixel.
fn plane(chunk:&[u8],width:u32,height:u32)->Option<Vec<u8>> {
    let (header,data)=chunk.split_first()?;
    // Bits 0-1 are the compression and bits 2-3 the filtering; the pre-processing bits only say how the values were
    // quantised.
    let (compression,filtering)=(header&3,(header>>2)&3);
    let pixels=usize::try_from(width).ok()?.checked_mul(usize::try_from(height).ok()?)?;
    let mut plane:Vec<u8>=match compression {
        0 => (data.len()>=pixels).then(||data[..pixels].to_vec())?,
        1 => Lossless::new(data).image(width,height)?.into_iter().map(|pixel|((pixel>>8)&0xff) as u8).collect(),
        _ => return None,
    };
    unfilter(&mut plane,usize::try_from(width).ok()?,filtering);
    Some(plane)
}

/// Undo the spatial prediction an alpha plane may be stored with: 1 predicts from the pixel to the left, 2 from the one
/// above and 3 from the gradient of the three before. The first row is predicted from the left and the first column
/// from above whatever the method, and the first pixel from nothing.
fn unfilter(plane:&mut [u8],width:usize,filtering:u8) {
    if filtering==0||width==0 {return;}
    for at in 0..plane.len() {
        let (x,y)=(at%width,at/width);
        let predicted=match (x,y) {
            (0,0) => 0,
            (_,0) => plane[at-1],
            (0,_) => plane[at-width],
            _ => {
                let (left,above,corner)=(plane[at-1],plane[at-width],plane[at-width-1]);
                match filtering {
                    1 => left,
                    2 => above,
                    _ => (i32::from(left)+i32::from(above)-i32::from(corner)).clamp(0,255) as u8,
                }
            },
        };
        plane[at]=plane[at].wrapping_add(predicted);
    }
}

/// Least significant bit first, as the format reads.
struct Bits<'a> {data:&'a [u8],at:usize,held:u64,count:u32}
impl<'a> Bits<'a> {
    fn read(&mut self,wanted:u32)->Option<u32> {
        debug_assert!(wanted<=32);
        while self.count<wanted {
            let byte=*self.data.get(self.at)?;
            self.at+=1;
            self.held|=u64::from(byte)<<self.count;
            self.count+=8;
        }
        let value=(self.held&((1u64<<wanted)-1)) as u32;
        self.held>>=wanted;
        self.count-=wanted;
        Some(value)
    }
    fn bit(&mut self)->Option<bool> {Some(self.read(1)?==1)}
}

/// A canonical prefix code, decoded a bit at a time: how many symbols have each length, and the symbols in order of
/// length and then of value.
struct Code {counts:[u16;16],symbols:Vec<u16>,only:Option<u16>}
impl Code {
    fn from_lengths(lengths:&[u8])->Option<Self> {
        let mut counts=[0u16;16];
        for &length in lengths {counts[usize::from(length)]+=1;}
        let used:Vec<usize>=lengths.iter().enumerate().filter(|(_,length)|**length!=0).map(|(symbol,_)|symbol).collect();
        // A code of one symbol takes no bits.
        if let [only]=used[..] {return Some(Self {counts,symbols:Vec::new(),only:Some(u16::try_from(only).ok()?)});}
        if used.is_empty() {return None;}
        // Any other code must be complete: its lengths fill the code space exactly, neither over nor under.
        let filled:u32=lengths.iter().filter(|length|**length!=0).map(|length|1u32<<(15-u32::from(*length))).sum();
        if filled!=1<<15 {return None;}
        counts[0]=0;
        let mut symbols=Vec::with_capacity(used.len());
        for length in 1..16u8 {
            for &symbol in &used {if lengths[symbol]==length {symbols.push(u16::try_from(symbol).ok()?);}}
        }
        Some(Self {counts,symbols,only:None})
    }
    fn decode(&self,bits:&mut Bits)->Option<u16> {
        if let Some(only)=self.only {return Some(only);}
        let (mut code,mut first,mut index)=(0i32,0i32,0usize);
        for length in 1..16 {
            code|=i32::from(bits.bit()?);
            let count=i32::from(self.counts[length]);
            if code-count<first {return self.symbols.get(index+usize::try_from(code-first).ok()?).copied();}
            index+=usize::from(self.counts[length]);
            first=(first+count)<<1;
            code<<=1;
        }
        None
    }
}

/// Where in the pixel stream a backward reference of a short code reaches: columns to the left and rows up.
const DISTANCE_MAP:[(i8,i8);120]=[
    (0,1),(1,0),(1,1),(-1,1),(0,2),(2,0),(1,2),(-1,2),(2,1),(-2,1),(2,2),(-2,2),(0,3),(3,0),(1,3),(-1,3),(3,1),(-3,1),(2,3),(-2,3),(3,2),(-3,2),
    (0,4),(4,0),(1,4),(-1,4),(4,1),(-4,1),(3,3),(-3,3),(2,4),(-2,4),(4,2),(-4,2),(0,5),(3,4),(-3,4),(4,3),(-4,3),(5,0),(1,5),(-1,5),(5,1),(-5,1),
    (2,5),(-2,5),(5,2),(-5,2),(4,4),(-4,4),(3,5),(-3,5),(5,3),(-5,3),(0,6),(6,0),(1,6),(-1,6),(6,1),(-6,1),(2,6),(-2,6),(6,2),(-6,2),(4,5),(-4,5),
    (5,4),(-5,4),(3,6),(-3,6),(6,3),(-6,3),(0,7),(7,0),(1,7),(-1,7),(5,5),(-5,5),(7,1),(-7,1),(4,6),(-4,6),(6,4),(-6,4),(2,7),(-2,7),(7,2),(-7,2),
    (3,7),(-3,7),(7,3),(-7,3),(5,6),(-5,6),(6,5),(-6,5),(8,0),(4,7),(-4,7),(7,4),(-7,4),(8,1),(8,2),(6,6),(-6,6),(8,3),(5,7),(-5,7),(7,5),(-7,5),
    (8,4),(6,7),(-6,7),(7,6),(-7,6),(8,5),(7,7),(-7,7),(8,6),(8,7),
];
/// The order the lengths of the code-length code are given in.
const LENGTH_CODE_ORDER:[usize;19]=[17,18,0,1,2,3,4,5,16,6,7,8,9,10,11,12,13,14,15];
/// Colour cache slots are chosen by this multiplier.
const CACHE_HASH:u32=0x1e35_a7bd;

/// The five codes one region of the image is coded with: green with the backward-reference lengths and cache
/// indexes, red, blue, alpha and distance.
struct Group {codes:[Code;5]}

enum Transform {
    Predictor {bits:u32,modes:Vec<u32>},
    CrossColor {bits:u32,elements:Vec<u32>},
    SubtractGreen,
    /// `full` is the width the image had before the transform packed it.
    ColorIndexing {bits:u32,table:Vec<u32>,full:u32},
}

struct Lossless<'a> {bits:Bits<'a>}
impl<'a> Lossless<'a> {
    fn new(data:&'a [u8])->Self {Self {bits:Bits {data,at:0,held:0,count:0}}}

    /// The pixels of a whole image (as `0xAARRGGBB`), with every inverse transform applied.
    fn image(mut self,width:u32,height:u32)->Option<Vec<u32>> {
        let mut transforms=Vec::new();
        let mut coded_width=width;
        while self.bits.bit()? {
            let transform=match self.bits.read(2)? {
                0 => {
                    let bits=self.bits.read(3)?+2;
                    Transform::Predictor {bits,modes:self.sub_image(div_up(coded_width,1<<bits),div_up(height,1<<bits))?}
                },
                1 => {
                    let bits=self.bits.read(3)?+2;
                    Transform::CrossColor {bits,elements:self.sub_image(div_up(coded_width,1<<bits),div_up(height,1<<bits))?}
                },
                2 => Transform::SubtractGreen,
                _ => {
                    let size=self.bits.read(8)?+1;
                    let mut table=self.sub_image(size,1)?;
                    // The table is coded as each entry's difference from the one before.
                    for at in 1..table.len() {table[at]=add_pixels(table[at],table[at-1]);}
                    let bits=match size {0..=2 => 3,3..=4 => 2,5..=16 => 1,_ => 0};
                    let full=coded_width;
                    coded_width=div_up(coded_width,1<<bits);
                    Transform::ColorIndexing {bits,table,full}
                },
            };
            transforms.push(transform);
            if transforms.len()>4 {return None;}
        }
        let mut pixels=self.entropy_coded(coded_width,height,true)?;
        // The stream ends where the pixels do: bytes left over are a stream this did not read as it was written.
        if self.bits.at!=self.bits.data.len() {return None;}
        let mut width_now=coded_width;
        for transform in transforms.iter().rev() {
            match transform {
                Transform::SubtractGreen => for pixel in &mut pixels {
                    let green=(*pixel>>8)&0xff;
                    let red=(((*pixel>>16)&0xff)+green)&0xff;
                    let blue=((*pixel&0xff)+green)&0xff;
                    *pixel=(*pixel&0xff00_ff00)|(red<<16)|blue;
                },
                Transform::ColorIndexing {bits,table,full} => {
                    pixels=unbundle(&pixels,width_now,*full,height,*bits,table);
                    width_now=*full;
                },
                Transform::CrossColor {bits,elements} => cross_color(&mut pixels,width_now,*bits,elements),
                Transform::Predictor {bits,modes} => predict(&mut pixels,width_now,height,*bits,modes),
            }
        }
        (pixels.len()==usize::try_from(width).ok()?.checked_mul(usize::try_from(height).ok()?)?).then_some(pixels)
    }

    /// A sub-image (transform data), which has a colour cache of its own and no transforms or regions.
    fn sub_image(&mut self,width:u32,height:u32)->Option<Vec<u32>> {self.entropy_coded(width,height,false)}

    /// The pixels as coded, before any inverse transform. `main` images can be split into regions each coded with a
    /// group of its own.
    fn entropy_coded(&mut self,width:u32,height:u32,main:bool)->Option<Vec<u32>> {
        let cache_bits=if self.bits.bit()? {
            let bits=self.bits.read(4)?;
            if !(1..=11).contains(&bits) {return None;}
            bits
        } else {0};
        let (mut region_bits,mut region_width,mut regions)=(0,0,Vec::new());
        let mut group_count=1usize;
        if main&&self.bits.bit()? {
            region_bits=self.bits.read(3)?+2;
            region_width=div_up(width,1<<region_bits);
            let image=self.sub_image(region_width,div_up(height,1<<region_bits))?;
            regions=image.iter().map(|pixel|(pixel>>8)&0xffff).collect::<Vec<_>>();
            group_count=usize::try_from(regions.iter().copied().max()?).ok()?+1;
        }
        let cache_size=if cache_bits>0 {1usize<<cache_bits} else {0};
        let mut groups=Vec::with_capacity(group_count);
        for _ in 0..group_count {
            groups.push(Group {codes:[
                self.code(256+24+cache_size)?,self.code(256)?,self.code(256)?,self.code(256)?,self.code(40)?,
            ]});
        }
        let total=usize::try_from(width).ok()?.checked_mul(usize::try_from(height).ok()?)?;
        let width_pixels=usize::try_from(width).ok()?;
        let mut pixels:Vec<u32>=Vec::with_capacity(total);
        let mut cache=vec![0u32;cache_size];
        while pixels.len()<total {
            let at=pixels.len();
            let group=if regions.is_empty() {&groups[0]} else {
                let (x,y)=(u32::try_from(at%width_pixels).ok()?,u32::try_from(at/width_pixels).ok()?);
                &groups[usize::try_from(regions[usize::try_from((y>>region_bits)*region_width+(x>>region_bits)).ok()?]).ok()?]
            };
            let symbol=usize::from(group.codes[0].decode(&mut self.bits)?);
            if symbol<256 {
                let red=u32::from(group.codes[1].decode(&mut self.bits)?);
                let blue=u32::from(group.codes[2].decode(&mut self.bits)?);
                let alpha=u32::from(group.codes[3].decode(&mut self.bits)?);
                let pixel=(alpha<<24)|(red<<16)|((symbol as u32)<<8)|blue;
                pixels.push(pixel);
                if cache_bits>0 {cache[(pixel.wrapping_mul(CACHE_HASH)>>(32-cache_bits)) as usize]=pixel;}
            } else if symbol<256+24 {
                let length=usize::try_from(self.prefixed(symbol-256)?).ok()?;
                let symbol=usize::from(group.codes[4].decode(&mut self.bits)?);
                let code=self.prefixed(symbol)?;
                let distance=if code>120 {usize::try_from(code-120).ok()?} else {
                    let (dx,dy)=DISTANCE_MAP[usize::try_from(code-1).ok()?];
                    // A reach that falls behind the start is the pixel before.
                    usize::try_from((i64::from(dx)+i64::from(dy)*i64::from(width)).max(1)).ok()?
                };
                if distance>at||at+length>total {return None;}
                for step in 0..length {
                    let pixel=pixels[at+step-distance];
                    pixels.push(pixel);
                    if cache_bits>0 {cache[(pixel.wrapping_mul(CACHE_HASH)>>(32-cache_bits)) as usize]=pixel;}
                }
            } else {
                let pixel=*cache.get(symbol-256-24)?;
                pixels.push(pixel);
                if cache_bits>0 {cache[(pixel.wrapping_mul(CACHE_HASH)>>(32-cache_bits)) as usize]=pixel;}
            }
        }
        Some(pixels)
    }

    /// A length or distance given as a prefix symbol and the extra bits that follow it.
    fn prefixed(&mut self,symbol:usize)->Option<u32> {
        if symbol<4 {return Some(symbol as u32+1);}
        let extra=u32::try_from((symbol-2)>>1).ok()?;
        let offset=(2+(symbol as u32&1))<<extra;
        Some(offset+self.bits.read(extra)?+1)
    }

    /// One prefix code over an alphabet of `size` symbols.
    fn code(&mut self,size:usize)->Option<Code> {
        let mut lengths=vec![0u8;size];
        if self.bits.bit()? {
            let count=self.bits.read(1)?+1;
            let wide=self.bits.bit()?;
            let first=usize::try_from(self.bits.read(if wide {8} else {1})?).ok()?;
            *lengths.get_mut(first)?=1;
            if count==2 {*lengths.get_mut(usize::try_from(self.bits.read(8)?).ok()?)?=1;}
            return Code::from_lengths(&lengths);
        }
        let mut meta=[0u8;19];
        let used=4+usize::try_from(self.bits.read(4)?).ok()?;
        if used>19 {return None;}
        for &slot in &LENGTH_CODE_ORDER[..used] {meta[slot]=u8::try_from(self.bits.read(3)?).ok()?;}
        let meta=Code::from_lengths(&meta)?;
        let mut limit=if self.bits.bit()? {
            let width=2+2*self.bits.read(3)?;
            usize::try_from(2+self.bits.read(width)?).ok()?
        } else {size};
        let (mut previous,mut symbol)=(8u8,0usize);
        while symbol<size {
            if limit==0 {break;}
            limit-=1;
            let length=meta.decode(&mut self.bits)?;
            if length<16 {
                lengths[symbol]=length as u8;
                symbol+=1;
                if length!=0 {previous=length as u8;}
            } else {
                let (extra,base)=match length {16 => (2,3),17 => (3,3),_ => (7,11)};
                let repeat=usize::try_from(self.bits.read(extra)?).ok()?+base;
                if symbol+repeat>size {return None;}
                let value=if length==16 {previous} else {0};
                for slot in &mut lengths[symbol..symbol+repeat] {*slot=value;}
                symbol+=repeat;
            }
        }
        Code::from_lengths(&lengths)
    }
}

fn div_up(value:u32,by:u32)->u32 {(value+by-1)/by}

/// Per-channel sum of two pixels.
fn add_pixels(a:u32,b:u32)->u32 {
    ((a&0xff00_ff00).wrapping_add(b&0xff00_ff00)&0xff00_ff00)|((a&0x00ff_00ff).wrapping_add(b&0x00ff_00ff)&0x00ff_00ff)
}

/// Pixels packed several to one are unpacked to one each, through the colour table.
fn unbundle(packed:&[u32],packed_width:u32,width:u32,height:u32,bits:u32,table:&[u32])->Vec<u32> {
    let mut out=Vec::with_capacity(width as usize*height as usize);
    let per_pixel=8>>bits;
    let mask=(1u32<<per_pixel)-1;
    for y in 0..height {
        for x in 0..width {
            let source=packed[(y*packed_width+(x>>bits)) as usize];
            let index=((source>>8)&0xff)>>(per_pixel*(x&((1<<bits)-1)))&mask;
            out.push(table.get(index as usize).copied().unwrap_or(0));
        }
    }
    out
}

fn cross_color(pixels:&mut [u32],width:u32,bits:u32,elements:&[u32]) {
    let blocks=div_up(width,1<<bits);
    let delta=|transform:u32,color:u32|->u32 {((i32::from(transform as u8 as i8)*i32::from(color as u8 as i8))>>5) as u32};
    for (index,pixel) in pixels.iter_mut().enumerate() {
        let (x,y)=(index as u32%width,index as u32/width);
        let element=elements[((y>>bits)*blocks+(x>>bits)) as usize];
        let (green_to_red,green_to_blue,red_to_blue)=(element&0xff,(element>>8)&0xff,(element>>16)&0xff);
        let green=(*pixel>>8)&0xff;
        let mut red=(*pixel>>16)&0xff;
        let mut blue=*pixel&0xff;
        red=red.wrapping_add(delta(green_to_red,green))&0xff;
        blue=blue.wrapping_add(delta(green_to_blue,green))&0xff;
        blue=blue.wrapping_add(delta(red_to_blue,red))&0xff;
        *pixel=(*pixel&0xff00_ff00)|(red<<16)|blue;
    }
}

fn predict(pixels:&mut [u32],width:u32,height:u32,bits:u32,modes:&[u32]) {
    let blocks=div_up(width,1<<bits);
    let width=width as usize;
    for y in 0..height as usize {
        for x in 0..width {
            let at=y*width+x;
            let predicted=if y==0 {if x==0 {0xff00_0000} else {pixels[at-1]}} else if x==0 {pixels[at-width]} else {
                let mode=(modes[(y as u32>>bits)as usize*blocks as usize+(x as u32>>bits)as usize]>>8)&0xf;
                let (left,top,top_left)=(pixels[at-1],pixels[at-width],pixels[at-width-1]);
                // The rightmost pixel's top-right is, by where it falls in the stream, the first of its own row.
                let top_right=pixels[at-width+1];
                match mode {
                    1 => left,2 => top,3 => top_right,4 => top_left,
                    5 => average(average(left,top_right),top),
                    6 => average(left,top_left),
                    7 => average(left,top),
                    8 => average(top_left,top),
                    9 => average(top,top_right),
                    10 => average(average(left,top_left),average(top,top_right)),
                    11 => select(left,top,top_left),
                    12 => clamp_full(left,top,top_left),
                    13 => clamp_half(average(left,top),top_left),
                    _ => 0xff00_0000,
                }
            };
            pixels[at]=add_pixels(pixels[at],predicted);
        }
    }
}

fn channels(pixel:u32)->[i32;4] {[(pixel>>24) as i32&0xff,(pixel>>16) as i32&0xff,(pixel>>8) as i32&0xff,pixel as i32&0xff]}
fn from_channels(channels:[i32;4])->u32 {channels.iter().fold(0u32,|word,channel|(word<<8)|(*channel as u32&0xff))}
fn average(a:u32,b:u32)->u32 {
    let (a,b)=(channels(a),channels(b));
    from_channels([(a[0]+b[0])/2,(a[1]+b[1])/2,(a[2]+b[2])/2,(a[3]+b[3])/2])
}
fn select(left:u32,top:u32,top_left:u32)->u32 {
    let (l,t,tl)=(channels(left),channels(top),channels(top_left));
    let from_left:i32=(0..4).map(|c|(t[c]-tl[c]).abs()).sum();
    let from_top:i32=(0..4).map(|c|(l[c]-tl[c]).abs()).sum();
    if from_left<from_top {left} else {top}
}
fn clamp_full(a:u32,b:u32,c:u32)->u32 {
    let (a,b,c)=(channels(a),channels(b),channels(c));
    from_channels(std::array::from_fn(|n|(a[n]+b[n]-c[n]).clamp(0,255)))
}
fn clamp_half(a:u32,b:u32)->u32 {
    let (a,b)=(channels(a),channels(b));
    from_channels(std::array::from_fn(|n|(a[n]+(a[n]-b[n])/2).clamp(0,255)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped(name:&str)->Vec<u8> {
        std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/icons").join(name)).expect("a shipped icon")
    }

    #[test]
    fn the_extent_of_a_wide_margined_icon_is_where_its_alpha_is() {
        // Read from the same files with `dwebp -pam`: the first and last rows and columns with alpha above 8.
        let (width,height,drawn)=extent(&shipped("castle-hound.webp")).expect("a readable icon");
        assert_eq!((width,height),(512,512));
        assert_eq!(drawn,Extent {left:129,top:82,right:382,bottom:381});
        let (_,_,drawn)=extent(&shipped("castle-rivet.webp")).expect("a readable icon");
        assert_eq!(drawn,Extent {left:142,top:83,right:369,bottom:378});
    }

    /// Every full-size icon of the codex against the extents `dwebp -pam` gave for it (alpha above 8, both ends
    /// inclusive), written once into `extents.txt` because the decoder is held to a reference that CI may not have.
    #[test]
    fn every_full_size_icon_has_the_extent_a_reference_decoder_gave_it() {
        let dir=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/icons");
        let mut checked=0;
        for line in include_str!("extents.txt").lines() {
            let mut fields=line.split(' ');
            let name=fields.next().unwrap();
            let wanted:Vec<u32>=fields.map(|field|field.parse().unwrap()).collect();
            let (width,height,drawn)=extent(&std::fs::read(dir.join(name)).expect("a listed icon")).unwrap_or_else(||panic!("{name} is read"));
            assert_eq!((width,height,[drawn.left,drawn.top,drawn.right,drawn.bottom].to_vec()),(512,512,wanted),"{name}");
            checked+=1;
        }
        let full=std::fs::read_dir(&dir).unwrap().filter(|entry|{
            let webp=std::fs::read(entry.as_ref().unwrap().path()).unwrap();
            webp.get(24..30)==Some(&[0xff,0x01,0x00,0xff,0x01,0x00][..])
        }).count();
        assert_eq!(checked,full,"the table lists every full-size icon the codex keeps");
    }

    /// Damaged streams are refused or read within their canvas, and never panic.
    #[test]
    fn a_damaged_icon_is_refused_or_read_inside_its_canvas_and_never_panics() {
        let dir=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/icons");
        let mut state:u64=0x9e37_79b9_7f4a_7c15;
        let mut next=move||{state^=state<<13;state^=state>>7;state^=state<<17;state};
        let (mut refused,mut read)=(0,0);
        // `elf-tempered-rivet` is the one icon whose alpha plane is also spatially filtered; `castle-hound` is not.
        for name in ["castle-hound.webp","elf-tempered-rivet.webp"] {
            let original=std::fs::read(dir.join(name)).unwrap();
            for round in 0..100 {
                let mut damaged=original.clone();
                if round%4==0 {
                    damaged.truncate((next()%original.len() as u64) as usize);
                } else {
                    // Flip bits inside the alpha chunk, which begins after the 30-byte header and its chunk head.
                    for _ in 0..1+next()%3 {
                        let at=30+(next()%(original.len() as u64-30)) as usize;
                        damaged[at]^=1<<(next()%8);
                    }
                }
                match extent(&damaged) {
                    None=>refused+=1,
                    Some((width,height,drawn))=>{
                        read+=1;
                        assert!(width<=512&&height<=512&&drawn.left<=drawn.right&&drawn.top<=drawn.bottom&&drawn.right<width&&drawn.bottom<height,"{drawn:?}");
                    },
                }
            }
        }
        assert!(refused>0,"some damage is refused ({read} read)");
    }

    #[test]
    fn what_is_not_an_extended_picture_with_alpha_has_no_extent() {
        assert_eq!(extent(b"RIFF\0\0\0\0WEBPVP8X"),None);
        assert_eq!(extent(b""),None);
    }
}
