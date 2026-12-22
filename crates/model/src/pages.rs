//! Where closed stretches of a world's history are kept: in memory, or wherever its host puts them.
//!
//! What a world has closed (sealed events, who learned what) grows with the length of its run and is read again only to save,
//! hash or report it. A host with somewhere to put it hands the world a [`PageStore`], and then only where each stretch lies
//! stays in memory. What a page holds, and so every hash, is the same either way.
use serde::{de::DeserializeOwned, Deserialize, Deserializer, Serialize, Serializer};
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
struct Asleep { packed: Page, unpacked: usize }

const DORMANT_COMPRESSION_LEVEL: i32 = 3;
/// Shorter than this, packing costs about what it saves.
const WORTH_PACKING: usize = 256;

impl<T: Serialize + DeserializeOwned> Dormant<T> {
    /// Puts it to sleep, in `pages` if there is a store. One that was only read since it last slept just closes again.
    pub fn sleep(&mut self, pages: &Pages) {
        if self.asleep.is_none() && let Some(open) = self.open.get() {
            let raw = postcard::to_allocvec(open).expect("state serializes");
            if raw.len() < WORTH_PACKING { return; }
            let packed = zstd::bulk::compress(&raw, DORMANT_COMPRESSION_LEVEL).expect("state compresses");
            self.asleep = Some(Box::new(Asleep { packed: Page::new(packed, pages), unpacked: raw.len() }));
        }
        self.open.take();
    }
    pub fn is_asleep(&self) -> bool { self.open.get().is_none() }
    /// The bytes in memory it is packed in.
    pub fn packed_bytes(&self) -> usize { self.asleep.as_ref().map_or(0, |asleep| size_of::<Asleep>() + asleep.packed.resident()) }
    /// It, if it is awake.
    pub fn awake(&self) -> Option<&T> { self.open.get() }
    fn unpack(&self) -> T {
        let asleep = self.asleep.as_ref().expect("what is not open is packed");
        let raw = zstd::bulk::decompress(&asleep.packed.bytes(), asleep.unpacked).expect("packed state unpacks");
        postcard::from_bytes(&raw).expect("packed state decodes")
    }
    pub fn into_inner(mut self) -> T { self.open.take().unwrap_or_else(|| self.unpack()) }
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
        match self.open.get() { Some(open) => open.serialize(serializer), None => self.unpack().serialize(serializer) }
    }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Dormant<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { T::deserialize(deserializer).map(Self::from) }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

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
}
