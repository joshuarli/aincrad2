//! Where closed stretches of a world's history are kept: in memory, or wherever its host puts them.
//!
//! What a world has closed (sealed events, who learned what) grows with the length of its run and is read again only to save,
//! hash or report it. A host with somewhere to put it hands the world a [`PageStore`], and then only where each stretch lies
//! stays in memory. What a page holds, and so every hash, is the same either way.
use serde::{de::DeserializeOwned, ser::SerializeSeq, Deserialize, Deserializer, Serialize, Serializer};
use std::borrow::Cow;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, OnceLock};

/// Keeps pages for as long as any world, or copy of one, still names them. Pages are written once and never change.
pub trait PageStore: Send + Sync + std::panic::UnwindSafe + std::panic::RefUnwindSafe {
    /// Puts a page away and says where, or nothing when it cannot: the page then stays in memory.
    fn put(&self, page: &[u8]) -> Option<u64>;
    /// Reads back the `len` bytes put at `at`.
    ///
    /// # Panics
    /// When they cannot be read. A world without its history cannot go on truthfully.
    fn get(&self, at: u64, len: usize) -> Vec<u8>;
}

/// A world's page store, if its host gave it one. It says nothing about what the world holds, so any two are equal.
#[derive(Clone, Default)]
pub struct Pages(Option<Arc<dyn PageStore>>);
impl Pages {
    pub fn new(store: impl PageStore + 'static) -> Self { Self(Some(Arc::new(store))) }
}
impl PartialEq for Pages { fn eq(&self, _: &Self) -> bool { true } }
impl Eq for Pages {}
impl std::fmt::Debug for Pages {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.write_str(if self.0.is_some() { "Pages(store)" } else { "Pages(memory)" }) }
}

/// The bytes of one closed stretch.
#[derive(Clone)]
pub struct Page(Kept);
#[derive(Clone)]
enum Kept { Here(Arc<[u8]>), Away { store: Arc<dyn PageStore>, at: u64, len: usize } }
impl Page {
    pub fn new(bytes: Vec<u8>, pages: &Pages) -> Self {
        let mut page = Self(Kept::Here(Arc::from(bytes)));
        page.put_away(pages);
        page
    }
    /// Moves a page still in memory to `pages`, if there is a store and it takes it.
    pub fn put_away(&mut self, pages: &Pages) {
        let (Kept::Here(bytes), Some(store)) = (&self.0, &pages.0) else { return; };
        if let Some(at) = store.put(bytes) { self.0 = Kept::Away { store: Arc::clone(store), at, len: bytes.len() }; }
    }
    pub fn bytes(&self) -> Cow<'_, [u8]> {
        match &self.0 { Kept::Here(bytes) => Cow::Borrowed(bytes), Kept::Away { store, at, len } => Cow::Owned(store.get(*at, *len)) }
    }
    /// How many of its bytes are in memory.
    pub fn resident(&self) -> usize { match &self.0 { Kept::Here(bytes) => bytes.len(), Kept::Away { .. } => 0 } }
}
impl PartialEq for Page { fn eq(&self, other: &Self) -> bool { self.bytes() == other.bytes() } }
impl Eq for Page {}
impl std::fmt::Debug for Page {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 { Kept::Here(bytes) => write!(formatter, "Page({} bytes)", bytes.len()), Kept::Away { at, len, .. } => write!(formatter, "Page({len} bytes at {at})") }
    }
}

/// Part of someone's state that can be put to sleep while nobody asks for it: packed small, or away in a page store, and opened
/// again by whoever reads it. It reads, compares and is saved as the `T` it is, so it changes nothing but where that lies.
#[derive(Clone)]
pub struct Dormant<T> {
    /// Empty only while it sleeps.
    open: OnceLock<T>,
    /// What it was put to sleep as, for as long as nobody has changed it since.
    asleep: Option<Box<Asleep>>,
}
#[derive(Clone)]
struct Asleep { packed: Page, unpacked: usize, items: usize }

const DORMANT_COMPRESSION_LEVEL: i32 = 3;
/// Shorter than this, packing costs about what it saves.
const WORTH_PACKING: usize = 256;

impl<T: Serialize + DeserializeOwned> Dormant<T> {
    /// Puts it to sleep, in `pages` if there is a store. One that was only read since it last slept just closes again.
    pub fn sleep(&mut self, pages: &Pages) {
        if self.asleep.is_none() && let Some(open) = self.open.get() {
            let raw = postcard::to_allocvec(open).expect("state serializes");
            if raw.len() < WORTH_PACKING { return; }
            let packed = zip(&raw, DORMANT_COMPRESSION_LEVEL);
            self.asleep = Some(Box::new(Asleep { packed: Page::new(packed, pages), unpacked: raw.len(), items: leading_varint(&raw) }));
        }
        self.open.take();
    }
    pub fn is_asleep(&self) -> bool { self.open.get().is_none() }
    /// The bytes in memory it is packed in.
    pub fn packed_bytes(&self) -> usize { self.asleep.as_ref().map_or(0, |asleep| size_of::<Asleep>() + asleep.packed.resident()) }
    /// It, if it is awake.
    pub fn awake(&self) -> Option<&T> { self.open.get() }
    /// It, unpacked for this reader alone if it sleeps.
    pub fn peek(&self) -> Read<'_, T> { self.open.get().map_or_else(|| Read::Unpacked(self.unpack()), Read::Open) }
    fn unpack(&self) -> T {
        let asleep = self.asleep.as_ref().expect("what is not open is packed");
        let raw = unzip(&asleep.packed.bytes(), asleep.unpacked);
        postcard::from_bytes(&raw).expect("packed state decodes")
    }
    pub fn into_inner(mut self) -> T { self.open.take().unwrap_or_else(|| self.unpack()) }
}
/// What a [`Dormant`] holds, as one reader has it.
pub enum Read<'a, T> { Open(&'a T), Unpacked(T) }
impl<T> Deref for Read<'_, T> {
    type Target = T;
    fn deref(&self) -> &T { match self { Read::Open(open) => open, Read::Unpacked(open) => open } }
}
impl<X: Serialize + DeserializeOwned> Dormant<Vec<X>> {
    /// How many it holds, without waking it.
    pub fn count(&self) -> usize { self.open.get().map_or_else(|| self.asleep.as_ref().expect("what is not open is packed").items, Vec::len) }
}
/// The number a postcard encoding opens with, which for a list is how many it holds.
fn leading_varint(raw: &[u8]) -> usize {
    raw.iter().take(10).scan(false, |ended, byte| (!std::mem::replace(ended, byte & 0x80 == 0)).then_some(usize::from(byte & 0x7f)))
        .enumerate().fold(0, |sum, (at, bits)| sum | bits.checked_shl(7 * u32::try_from(at).expect("ten bytes")).unwrap_or(0))
}
/// Compresses `raw` with one compressor kept for the thread: making one costs more than packing a small page. The bytes are those a
/// new one would give.
///
/// # Panics
/// When zstd knows no such `level`.
pub fn zip(raw: &[u8], level: i32) -> Vec<u8> {
    thread_local! { static ZIP: std::cell::RefCell<zstd::bulk::Compressor<'static>> = std::cell::RefCell::new(zstd::bulk::Compressor::default()); }
    ZIP.with_borrow_mut(|zip| { zip.set_compression_level(level)?; zip.compress(raw) }).expect("a page packs")
}
/// Unpacks what was compressed from `size` bytes, with one decompressor kept for the thread: making one costs about as much as a small page.
///
/// # Panics
/// When the bytes are not a whole compressed page of at most that size.
pub fn unzip(bytes: &[u8], size: usize) -> Vec<u8> {
    thread_local! { static UNZIP: std::cell::RefCell<zstd::bulk::Decompressor<'static>> = std::cell::RefCell::new(zstd::bulk::Decompressor::new().expect("a decompressor is made")); }
    UNZIP.with_borrow_mut(|unzip| unzip.decompress(bytes, size)).expect("a packed page unpacks")
}
impl<T> From<T> for Dormant<T> { fn from(value: T) -> Self { Self { open: OnceLock::from(value), asleep: None } } }
impl<T: Default> Default for Dormant<T> { fn default() -> Self { T::default().into() } }
impl<T: Serialize + DeserializeOwned> Deref for Dormant<T> {
    type Target = T;
    fn deref(&self) -> &T { self.open.get_or_init(|| self.unpack()) }
}
impl<T: Serialize + DeserializeOwned> DerefMut for Dormant<T> {
    fn deref_mut(&mut self) -> &mut T {
        if self.open.get().is_none() { self.open = self.unpack().into(); }
        self.asleep = None;
        self.open.get_mut().expect("just opened")
    }
}
impl<X> FromIterator<X> for Dormant<Vec<X>> { fn from_iter<I: IntoIterator<Item = X>>(items: I) -> Self { Vec::from_iter(items).into() } }
impl<'a, X: Serialize + DeserializeOwned> IntoIterator for &'a Dormant<Vec<X>> {
    type Item = &'a X;
    type IntoIter = std::slice::Iter<'a, X>;
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}
impl<'a, X: Serialize + DeserializeOwned> IntoIterator for &'a mut Dormant<Vec<X>> {
    type Item = &'a mut X;
    type IntoIter = std::slice::IterMut<'a, X>;
    fn into_iter(self) -> Self::IntoIter { self.iter_mut() }
}
impl<T: Serialize + DeserializeOwned + PartialEq> PartialEq for Dormant<T> { fn eq(&self, other: &Self) -> bool { **self == **other } }
impl<T: Serialize + DeserializeOwned + Eq> Eq for Dormant<T> {}
impl<T: Serialize + DeserializeOwned + PartialEq> PartialEq<T> for Dormant<T> { fn eq(&self, other: &T) -> bool { **self == *other } }
impl<T: Serialize + DeserializeOwned + std::fmt::Debug> std::fmt::Debug for Dormant<T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { (**self).fmt(formatter) }
}
impl<T: Serialize + DeserializeOwned> Serialize for Dormant<T> {
    /// One asleep stays asleep: a world is saved and hashed without waking anybody.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.peek().serialize(serializer)
    }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Dormant<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { T::deserialize(deserializer).map(Self::from) }
}

/// How many records a page of a [`Ledger`] holds.
const LEDGER_PAGE: usize = 1024;
/// How many of its last pages stay awake: what was added lately is what is asked for.
const LEDGER_AWAKE: usize = 2;

/// Records that are added at the end and never removed, and that few ask for once they are old: old pages sleep, and wake for
/// whoever asks. It reads, compares and is saved as the plain list it is.
#[derive(Clone)]
pub struct Ledger<T> { pages: Vec<Dormant<Vec<T>>>, len: usize }
impl<T> Default for Ledger<T> { fn default() -> Self { Self { pages: Vec::new(), len: 0 } } }
impl<T: Serialize + DeserializeOwned> Ledger<T> {
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    pub fn push(&mut self, record: T) {
        if self.len.is_multiple_of(LEDGER_PAGE) { self.pages.push(Vec::with_capacity(LEDGER_PAGE).into()); }
        self.pages.last_mut().expect("a page was just made").push(record);
        self.len += 1;
    }
    pub fn get(&self, index: usize) -> Option<&T> { self.pages.get(index / LEDGER_PAGE)?.get(index % LEDGER_PAGE) }
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> { self.pages.get_mut(index / LEDGER_PAGE)?.get_mut(index % LEDGER_PAGE) }
    pub fn last(&self) -> Option<&T> { self.pages.last()?.last() }
    pub fn iter(&self) -> std::iter::Flatten<std::slice::Iter<'_, Dormant<Vec<T>>>> { self.into_iter() }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> { self.pages.iter_mut().flatten() }
    /// The records from the first that is not `before` on, in a ledger where those that are `before` all come first. It looks from
    /// the end, so what is older than that stays asleep.
    pub fn since(&self, before: impl Fn(&T) -> bool) -> impl Iterator<Item = &T> {
        let page = self.pages.iter().rposition(|page| before(&page[0])).unwrap_or(0);
        let at = self.pages.get(page).map_or(0, |page| page.partition_point(before));
        self.pages[page.min(self.pages.len())..].iter().flat_map(|page| page.iter()).skip(at)
    }
    /// The records of the pages that are awake, each with its place.
    pub fn awake(&self) -> impl Iterator<Item = (usize, &T)> {
        self.pages.iter().enumerate().flat_map(|(page, held)| held.awake().into_iter().flatten().enumerate().map(move |(at, record)| (page * LEDGER_PAGE + at, record)))
    }
    /// Puts all but the last pages to sleep.
    pub fn rest(&mut self, pages: &Pages) {
        let old = self.pages.len().saturating_sub(LEDGER_AWAKE);
        for page in &mut self.pages[..old] { page.sleep(pages); }
    }
    /// The bytes it has in memory, `backing` being what a record holds beyond itself.
    pub fn backing(&self, backing: impl Fn(&T) -> u64) -> u64 {
        crate::vec_backing(&self.pages) + self.pages.iter().map(|page| page.packed_bytes() as u64
            + page.awake().map_or(0, |held| crate::vec_backing(held) + held.iter().map(&backing).sum::<u64>())).sum::<u64>()
    }
}
impl<'a, T: Serialize + DeserializeOwned> IntoIterator for &'a Ledger<T> {
    type Item = &'a T;
    type IntoIter = std::iter::Flatten<std::slice::Iter<'a, Dormant<Vec<T>>>>;
    fn into_iter(self) -> Self::IntoIter { self.pages.iter().flatten() }
}
impl<T: Serialize + DeserializeOwned> std::ops::Index<usize> for Ledger<T> {
    type Output = T;
    fn index(&self, index: usize) -> &T { &self.pages[index / LEDGER_PAGE][index % LEDGER_PAGE] }
}
impl<T: Serialize + DeserializeOwned> std::ops::IndexMut<usize> for Ledger<T> {
    fn index_mut(&mut self, index: usize) -> &mut T { &mut self.pages[index / LEDGER_PAGE][index % LEDGER_PAGE] }
}
impl<T: Serialize + DeserializeOwned> FromIterator<T> for Ledger<T> {
    fn from_iter<I: IntoIterator<Item = T>>(records: I) -> Self { let mut ledger = Self::default(); for record in records { ledger.push(record); } ledger }
}
impl<T: Serialize + DeserializeOwned> From<Vec<T>> for Ledger<T> { fn from(records: Vec<T>) -> Self { records.into_iter().collect() } }
impl<T: Serialize + DeserializeOwned + PartialEq> PartialEq for Ledger<T> { fn eq(&self, other: &Self) -> bool { self.len == other.len && self.iter().eq(other.iter()) } }
impl<T: Serialize + DeserializeOwned + Eq> Eq for Ledger<T> {}
impl<T: Serialize + DeserializeOwned + std::fmt::Debug> std::fmt::Debug for Ledger<T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.debug_list().entries(self.iter()).finish() }
}
impl<T: Serialize + DeserializeOwned> Serialize for Ledger<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut list = serializer.serialize_seq(Some(self.len))?;
        for page in &self.pages {
            for record in page.peek().iter() { list.serialize_element(record)?; }
        }
        list.end()
    }
}
impl<'de, T: Serialize + DeserializeOwned> Deserialize<'de> for Ledger<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Records<T>(std::marker::PhantomData<T>);
        impl<'de, T: Serialize + DeserializeOwned> serde::de::Visitor<'de> for Records<T> {
            type Value = Ledger<T>;
            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.write_str("a list of records") }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut list: A) -> Result<Self::Value, A::Error> {
                let mut ledger = Ledger::default();
                while let Some(record) = list.next_element()? { ledger.push(record); }
                Ok(ledger)
            }
        }
        deserializer.deserialize_seq(Records(std::marker::PhantomData))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn one_compressor_kept_gives_the_bytes_a_new_one_would_whatever_it_packed_before() {
        // Sizes on both sides of what fits one table, in an order that leaves each one the longer or shorter trace of another.
        let pages: Vec<Vec<u8>> = [40_000_u32, 0, 300, 700_000, 17, 5_000, 90_000, 300].iter().enumerate()
            .map(|(seed, &size)| (0..size).map(|at| (at.wrapping_mul(2_654_435_761).rotate_left(9) >> (24 + seed % 5)) as u8).collect()).collect();
        for _ in 0..3 { for level in [1, 3] { for raw in &pages {
            let packed = zip(raw, level);
            assert_eq!(packed, zstd::bulk::compress(raw, level).unwrap(), "{} bytes at level {level}", raw.len());
            assert_eq!(&unzip(&packed, raw.len()), raw);
        } } }
    }

    /// A store that takes `room` bytes and no more.
    pub(crate) struct Shelf { room: usize, held: std::sync::Mutex<Vec<u8>> }
    impl Shelf {
        pub(crate) fn with_room(room: usize) -> Self { Self { room, held: std::sync::Mutex::default() } }
    }
    impl PageStore for Shelf {
        fn put(&self, page: &[u8]) -> Option<u64> {
            let mut held = self.held.lock().expect("a shelf is never poisoned");
            if held.len() + page.len() > self.room { return None; }
            let at = held.len();
            held.extend_from_slice(page);
            u64::try_from(at).ok()
        }
        fn get(&self, at: u64, len: usize) -> Vec<u8> {
            let at = usize::try_from(at).expect("a shelf's place fits");
            self.held.lock().expect("a shelf is never poisoned")[at..at + len].to_vec()
        }
    }

    #[test]
    fn a_page_reads_the_same_wherever_it_is_kept() {
        let here = Page::new(vec![1, 2, 3], &Pages::default());
        let store = Pages::new(Shelf::with_room(5));
        let away = Page::new(vec![1, 2, 3], &store);
        assert_eq!((here.resident(), away.resident()), (3, 0));
        assert_eq!(here, away);
        assert_eq!(away.bytes(), here.bytes());
        // The store is full: the next stays here, and is tried again when asked.
        let mut kept = Page::new(vec![4, 5, 6], &store);
        assert_eq!((kept.resident(), &*kept.bytes()), (3, &[4, 5, 6][..]));
        kept.put_away(&Pages::new(Shelf::with_room(3)));
        assert_eq!((kept.resident(), &*kept.bytes()), (0, &[4, 5, 6][..]));
    }

    #[test]
    fn what_sleeps_reads_compares_and_saves_as_what_it_is() {
        let held: Vec<u32> = (0..400).collect();
        for store in [Pages::default(), Pages::new(Shelf::with_room(usize::MAX))] {
            let mut kept = Dormant::from(held.clone());
            kept.sleep(&store);
            assert!(kept.is_asleep());
            assert_eq!(postcard::to_allocvec(&kept).unwrap(), postcard::to_allocvec(&held).unwrap());
            assert!(kept.is_asleep(), "saving wakes nobody");
            let copy = kept.clone();
            assert_eq!(kept, held);
            assert!(!kept.is_asleep() && copy.is_asleep());
            // Only read, it closes on what it was packed as; changed, it is packed anew.
            let packed = kept.packed_bytes();
            kept.sleep(&store);
            assert_eq!((kept.is_asleep(), kept.packed_bytes()), (true, packed));
            kept.push(7);
            assert_eq!((kept.len(), kept.packed_bytes(), copy.len()), (401, 0, 400));
            kept.sleep(&store);
            assert_eq!(kept.into_inner().last(), Some(&7));
        }
        let mut short = Dormant::from(vec![1u32, 2]);
        short.sleep(&Pages::default());
        assert!(!short.is_asleep(), "too little to be worth it");
    }

    #[test]
    fn a_ledger_is_the_plain_list_of_its_records_while_its_old_pages_sleep() {
        for count in [0, 1, LEDGER_PAGE, 5 * LEDGER_PAGE + 3] {
            let plain: Vec<(u32, bool)> = (0..count).map(|at| (u32::try_from(at / 7).unwrap(), false)).collect();
            let mut ledger: Ledger<(u32, bool)> = plain.iter().copied().collect();
            ledger.rest(&Pages::default());
            let asleep = |ledger: &Ledger<_>| ledger.pages.iter().filter(|page| page.is_asleep()).count();
            assert_eq!(asleep(&ledger), ledger.pages.len().saturating_sub(LEDGER_AWAKE));
            let bytes = postcard::to_allocvec(&ledger).unwrap();
            assert_eq!(bytes, postcard::to_allocvec(&plain).unwrap());
            assert_eq!(asleep(&ledger), ledger.pages.len().saturating_sub(LEDGER_AWAKE), "saving wakes no page");
            for from in [0, 1, 150, 650, 731, 9999] {
                let resting = ledger.clone();
                let expected: Vec<_> = plain.iter().filter(|record| record.0 >= from).collect();
                assert_eq!(resting.since(|record| record.0 < from).collect::<Vec<_>>(), expected, "{count} from {from}");
                if from > 700 { assert_eq!(asleep(&resting), asleep(&ledger), "what is older stays asleep"); }
            }
            assert_eq!(postcard::from_bytes::<Ledger<(u32, bool)>>(&bytes).unwrap(), ledger);
            assert!(ledger.iter().eq(&plain));
            assert_eq!((ledger.len(), ledger.last(), ledger.get(count)), (count, plain.last(), None));
            if count > LEDGER_PAGE {
                ledger.rest(&Pages::default());
                ledger[3].1 = true;
                ledger.rest(&Pages::default());
                assert_eq!((ledger[3], ledger[2]), ((0, true), (0, false)));
            }
        }
    }
}
