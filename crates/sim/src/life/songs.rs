//! Songs: a deed made a song of a town's tavern. The tavern sings its songs at every session,
//! and everyone at it but a song's subject hears its deed as its maker held it. So a deed in a
//! song reaches the whole room at once, where the talk of a session passes a few facts a pair,
//! and every new holder adds to its subject's name: the Fame figure and the Registry board read
//! the names people hold. Hearing a song again is a repetition of one account and adds nothing.

use a2_base::ids::{DeedKindId, LocationId, PlayerId};
use a2_base::{Permille, SimTime};
use a2_content::runtime::FactName;
use a2_protocol::{EvidenceId, EvidenceStatus, Failure, SongHere};
use serde::{Deserialize, Serialize};
use crate::receipt::Receipt;
use crate::state::{Belief, FactKey, Player, Source};
use crate::World;

/// A song of a town's tavern: the deed of `subject` it sings, as `maker` held it when they made
/// it (`value` times, `hops` from whoever saw it done), when it was made, and how many first
/// heard of the deed from it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Song { pub town: LocationId, pub subject: PlayerId, pub deed: DeedKindId, pub value: i32, pub maker: PlayerId, pub made: SimTime, pub hops: u8, pub taught: u16 }
impl Song {
    /// The one account every singing of the song repeats: its maker's, as of its making.
    fn account(&self) -> EvidenceId { EvidenceId { actor: self.maker, at: self.made } }
}

impl World {
    /// Whether a place is a town whose tavern holds sessions, where songs are sung.
    fn sings_songs(&self, at: LocationId) -> bool {
        let place = &self.content.locations[at.index()];
        self.content.bar.songs_per_town > 0 && place.safe && !place.tavern_sessions.is_empty() && self.content.town(at).is_some()
    }
    /// The key of the deed a song sings.
    fn song_key(&self, subject: PlayerId, deed: DeedKindId) -> Option<FactKey> {
        self.content.runtime.fact(FactName::Deed).map(|kind| FactKey { kind, a: subject.0, b: u32::from(deed.0) })
    }

    /// `maker` makes a song, in the town where they stand, of a deed of `subject`'s they hold:
    /// at the confidence a plan would rest on, and done at least once. The deed weighs at least
    /// the pack's `song-weight`; nobody sings their own; a town sings a deed of one person once;
    /// and nobody makes a second song within the pack's `song-days` of their last. A town that
    /// sings as many songs as it can lets its oldest go for the new one.
    pub(crate) fn make_song(&mut self, maker: PlayerId, subject: PlayerId, deed: DeedKindId) -> Result<(), Failure> {
        let at = self.players[maker.index()].body.location;
        if !self.sings_songs(at) { return Err(Failure::NotAllowedHere); }
        if subject == maker || subject.index() >= self.players.len() || deed.index() >= self.content.deeds.len() { return Err(Failure::InvalidParams); }
        let rules = self.content.bar.clone();
        if self.content.deeds[deed.index()].weight < rules.song_weight { return Err(Failure::InvalidParams); }
        let key = self.song_key(subject, deed).ok_or(Failure::InvalidParams)?;
        let held = self.knowledge_of(maker, &key).filter(|held| held.value > 0 && held.confidence.get() >= self.content.tuning.assumption_confidence).ok_or(Failure::InvalidParams)?;
        if self.songs.iter().any(|song| song.town == at && song.subject == subject && song.deed == deed) { return Err(Failure::InvalidParams); }
        // Measured as time elapsed since each song, so a song made in the run's first minute
        // still counts against its maker.
        let window = a2_base::time::MINUTES_PER_DAY * u32::from(rules.song_days);
        if self.songs.iter().any(|song| song.maker == maker && self.time.0 - song.made.0 < window) { return Err(Failure::InvalidParams); }
        if self.songs.iter().filter(|song| song.town == at).count() >= usize::from(rules.songs_per_town) {
            let oldest = self.songs.iter().position(|song| song.town == at).expect("a town that sings has songs");
            self.songs.remove(oldest);
        }
        let song = Song { town: at, subject, deed, value: held.value, maker, made: self.time, hops: held.hops, taught: 0 };
        let place = self.songs.partition_point(|sung| (sung.town, sung.made) <= (song.town, song.made));
        crate::world::room_for_one(&mut self.songs);
        self.songs.insert(place, song);
        self.record(Receipt::SongMade { maker, subject, deed }, at);
        Ok(())
    }

    /// A session of the tavern at `location` is ending with `attendees` at it: before anyone
    /// talks, every song of the town is sung, and everyone at it but the song's subject hears
    /// its deed at the pack's `song-confidence`, told by the song's maker and one hop further
    /// from the deed than they were. A room of one sings nothing. A song that was news to
    /// someone there is told, with how many.
    pub(crate) fn sing(&mut self, location: LocationId, attendees: &[PlayerId]) {
        if attendees.len() < 2 { return; }
        let confidence = Permille::new(i32::from(self.content.bar.song_confidence));
        for index in (0..self.songs.len()).filter(|at| self.songs[*at].town == location).collect::<Vec<_>>() {
            let song = self.songs[index];
            let Some(key) = self.song_key(song.subject, song.deed) else { return; };
            let listeners: Vec<(PlayerId, bool)> = attendees.iter().copied().filter(|listener| *listener != song.subject && self.players[listener.index()].is_alive())
                .map(|listener| (listener, self.knowledge_of(listener, &key).is_some_and(|held| held.value > 0))).collect();
            let first = u16::try_from(listeners.iter().filter(|(_, knew)| !knew).count()).unwrap_or(u16::MAX);
            let event = (first > 0).then(|| self.record(Receipt::SongSung { maker: song.maker, subject: song.subject, deed: song.deed, heard_first: i32::from(first) }, location));
            for (listener, _) in listeners {
                let account = song.account();
                let evidence = EvidenceStatus { known_origin: Some(account), received: Some(account), ..EvidenceStatus::default() }.into();
                let heard = Belief { learned_event: None, origin: Some(account), evidence, key, value: song.value, confidence, source: Source::Told(song.maker), hops: song.hops.saturating_add(1), learned: self.time, contested: false };
                self.learn_with_causes(listener, heard, event.as_slice());
            }
            self.songs[index].taught = song.taught.saturating_add(first);
        }
    }

    /// The songs of the tavern of the town where a person stands, oldest first.
    pub(crate) fn observe_songs_here(&self, player: &Player) -> Vec<SongHere> {
        let at = player.body.location;
        self.songs.iter().filter(|song| song.town == at).map(|song| SongHere { subject: song.subject, deed: song.deed, maker: song.maker, made: song.made.day() }).collect()
    }
    /// Every song stands in a town that sings, of a deed of someone other than its maker, at
    /// most the pack's songs to a town, one to a deed of one person there, ascending by town
    /// and then by when it was made.
    pub(crate) fn validate_songs(&self) -> Result<(), String> {
        let rules = &self.content.bar;
        if self.songs.windows(2).any(|pair| (pair[0].town, pair[0].made) > (pair[1].town, pair[1].made)) { return Err("songs out of order".into()); }
        for (index, song) in self.songs.iter().enumerate() {
            if song.town.index() >= self.content.locations.len() || !self.sings_songs(song.town) { return Err(format!("a song stands where no tavern sings: {song:?}")); }
            if song.subject == song.maker || song.subject.index() >= self.players.len() || song.maker.index() >= self.players.len() || song.deed.index() >= self.content.deeds.len() { return Err(format!("a song of nobody's deed: {song:?}")); }
            if self.songs[..index].iter().any(|other| other.town == song.town && other.subject == song.subject && other.deed == song.deed) { return Err(format!("a deed sung twice in one town: {song:?}")); }
        }
        if self.songs.chunk_by(|a, b| a.town == b.town).any(|town| town.len() > usize::from(rules.songs_per_town)) { return Err("a town sings more songs than it can".into()); }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
