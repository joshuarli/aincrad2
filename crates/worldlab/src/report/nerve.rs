//! The same greyscale nerve track on every page that shows a person's state, and the changes
//! of stress a lifeline draws its course from.
use super::sheets::Ctx;
#[derive(Default)]
/// `events[i]` is the chronicle event that told `changes[i]`.
pub(super) struct History {pub changes:Vec<a2_sim::life::nerve::LedgerLine>,pub events:Vec<a2_base::ids::EventId>}
impl Ctx<'_> {
    /// Someone's stress as the greyscale track every page shows it on, with its figure.
    pub(super) fn nerve_bar(&self,stress:u16,said:&str)->String {self.assets.render("nerve-bar.html",minijinja::context! {stress=>stress.min(100),said})}
    /// Every change of everyone's stress, in order, with what caused it and where it left them.
    pub(super) fn nerve_histories(&self)->&Vec<History> {
        self.nerve.get_or_init(||{let content=&self.saved.content;let mut histories:Vec<_>=(0..self.saved.world.players.len()).map(|_|History::default()).collect();let mut previous=vec![0u16;histories.len()];
            for event in &self.saved.world.chronicle {let Some(&id)=event.actors.first() else {continue;};
                if let Some(a2_content::runtime::ChronicleName::NerveStrained|a2_content::runtime::ChronicleName::NerveEased)=content.runtime.chronicle_name(event.kind) {
                    let after=u16::try_from(event.value).expect("stress fits");let change=i16::try_from(i32::from(after)-i32::from(previous[id.index()])).expect("change fits");previous[id.index()]=after;
                    histories[id.index()].changes.push(a2_sim::life::nerve::LedgerLine {minute:event.time.0,cause:event.second.map(|source|a2_base::ids::StressCauseId(u16::try_from(source).expect("source fits"))),change,after});histories[id.index()].events.push(event.id);
                }
            }histories})
    }
}
