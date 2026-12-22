//! Where closed stretches of a world's history are kept: in memory, or wherever its host puts them.
//!
//! What a world has closed (sealed events, who learned what) grows with the length of its run and is read again only to save,
//! hash or report it. A host with somewhere to put it hands the world a [`PageStore`], and then only where each stretch lies
//! stays in memory. What a page holds, and so every hash, is the same either way.
use std::borrow::Cow;
use std::sync::Arc;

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
}
