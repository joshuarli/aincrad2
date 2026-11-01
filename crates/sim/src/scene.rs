//! Canonical scene presence: walking is ordered, paced and owned here, not by a client.

use a2_base::ids::*;
use a2_base::{Facing, SceneMotion, SimInstant, Station, TilePoint};
use a2_content::{AnchorKind, AnchorTarget, PastimeNeed, SceneDef, Tile};
use a2_protocol::{Action, Act, Assertion, Failure, SceneActor, SceneAppearance, SceneSocial, SceneStatus, SocialKind, SCENE_REACH};

use crate::state::{Controller, ScenePresence};
use crate::World;

/// How long one tile takes at the server's pace.
pub const SCENE_STEP_MILLIS: u16 = 250;

/// How many of the tiles nearest a spawn the first appearance of an actor searches before
/// it follows the ring order past them. It is the window a resident's id can start in, so
/// a town of a few dozen keeps every first appearance near the gate.
const SPAWN_WINDOW: usize = 64;

/// A world activity a walking actor may keep while they walk. Everything else is work
/// that owns the body, and movement is refused while it runs.
pub fn movement_allowed(action: Option<&Action>) -> bool {
    action.is_none_or(|action| matches!(action, Action::Wait { .. } | Action::Rest { .. } | Action::RestToHeal { .. } | Action::Relax { .. } | Action::HangOut { .. }))
}

impl ScenePresence {
    /// The direction a boundary tile faces into its scene. The scene compiler proves an
    /// exit stands on the boundary.
    fn inward(scene: &SceneDef, at: TilePoint) -> Facing {
        if at.x == 0 {
            Facing::East
        } else if at.y == 0 {
            Facing::South
        } else if at.x + 1 >= scene.width {
            Facing::West
        } else {
            Facing::North
        }
    }

    pub(crate) fn entry(scene: &SceneDef, from: Option<LocationId>) -> Self {
        let exit = from.and_then(|from| scene.exits.iter().find(|exit| exit.to == from));
        let (at, facing) = exit.map_or_else(|| (scene.spawns[0].at, scene.spawns[0].facing), |exit| (exit.at, Self::inward(scene, exit.at)));
        Self { scene: scene.id, at, facing, motion: None, motion_gen: 0, walk_of: None }
    }

    /// The tile an actor takes on first appearance: the nearest free walkable tile to the
    /// spawn, with the search starting at a place their id names so two arrivals do not
    /// both crowd the gate. The choice depends only on the scene, the actor id and who
    /// already stands there, and is stored on the presence from then on.
    pub(crate) fn arrival(scene: &SceneDef, id: PlayerId, occupied: impl Fn(TilePoint) -> bool) -> Self {
        let spawn = &scene.spawns[0];
        let at = Self::spawn_tile(scene, id, &occupied).unwrap_or(spawn.at);
        Self { scene: scene.id, at, facing: spawn.facing, motion: None, motion_gen: 0, walk_of: None }
    }

    fn spawn_tile(scene: &SceneDef, id: PlayerId, occupied: &impl Fn(TilePoint) -> bool) -> Option<TilePoint> {
        let spawn = scene.spawns[0].at;
        let mut candidates = Vec::new();
        for y in 0..scene.height {
            for x in 0..scene.width {
                let point = TilePoint::new(x, y);
                if scene.walkable(point) { candidates.push(point); }
            }
        }
        candidates.sort_by_key(|point| (spawn.x.abs_diff(point.x).max(spawn.y.abs_diff(point.y)), point.y, point.x));
        if candidates.is_empty() { return None; }
        let window = candidates.len().min(SPAWN_WINDOW);
        let start = usize::try_from(id.0).expect("actor id fits in usize") % window;
        candidates[start..].iter().chain(&candidates[..start]).copied().find(|point| !occupied(*point))
    }

    fn validate(&self, scene: &SceneDef) -> Result<(), String> {
        if self.scene != scene.id {
            return Err("scene presence names another scene".into());
        }
        if !scene.walkable(self.at) {
            return Err("scene presence stands outside the scene or on a blocked tile".into());
        }
        if self.walk_of.is_some() && self.motion.is_none() {
            return Err("scene presence names an activity walk it does not have".into());
        }
        let Some(motion) = &self.motion else { return Ok(()); };
        if motion.generation != self.motion_gen {
            return Err("scene motion generation differs from its presence".into());
        }
        if motion.path.is_empty() || motion.path[0] != self.at {
            return Err("scene motion must begin where the actor stands".into());
        }
        if motion.path.len() == 1 || motion.arrival <= motion.started {
            return Err("scene motion must span at least one tile and some time".into());
        }
        if motion.path.iter().any(|point| !scene.walkable(*point)) {
            return Err("scene motion crosses a blocked tile".into());
        }
        if motion.path.windows(2).any(|pair| Facing::between(pair[0], pair[1]).is_none()) {
            return Err("scene motion takes a step that is not a single grid move".into());
        }
        Ok(())
    }
}

impl World {
    /// Put a player into the scene of their location. Called when they are born and when
    /// world travel lands them somewhere; `from` is where they came from, so re-entry uses
    /// the gate they arrived by.
    pub(crate) fn enter_scene(&mut self, id: PlayerId, from: Option<LocationId>) {
        let location = self.players[id.index()].body.location;
        self.players[id.index()].scene = self.scene_entry(id, location, from);
    }

    pub(crate) fn scene_entry(&self, id: PlayerId, location: LocationId, from: Option<LocationId>) -> Option<ScenePresence> {
        if !self.content.interactive_scene {
            return None;
        }
        let scene = self.content.scene_at(location)?;
        Some(match from {
            Some(from) => ScenePresence::entry(scene, Some(from)),
            None => ScenePresence::arrival(scene, id, |point| self.players.iter().any(|player| player.id != id && player.is_alive() && player.scene.as_ref().is_some_and(|presence| presence.scene == scene.id && presence.at == point))),
        })
    }

    /// The scene and everyone the observer can plainly see in it, or none when the observer
    /// is dead, on the road, or standing somewhere with no compiled scene. `actors` is the
    /// complete visible set at `cursor`, never a delta.
    pub fn scene_status(&self, id: PlayerId, at: SimInstant) -> Option<SceneStatus> {
        if !self.content.interactive_scene {
            return None;
        }
        let player = self.players.get(id.index())?;
        if !player.is_alive() {
            return None;
        }
        if player.activity.as_ref().is_some_and(|activity| matches!(activity.action, Action::Travel { .. })) {
            return None;
        }
        let scene = self.content.scene_at(player.body.location)?;
        let presence = player.scene.as_ref().filter(|presence| presence.scene == scene.id)?;
        let mut actors: Vec<SceneActor> = self.attended_players(player).into_iter().filter_map(|other| {
            let other = &self.players[other.index()];
            if !other.is_alive() || other.body.location != player.body.location {
                return None;
            }
            if other.activity.as_ref().is_some_and(|activity| matches!(activity.action, Action::Travel { .. })) {
                return None;
            }
            let other_presence = other.scene.as_ref().filter(|presence| presence.scene == scene.id)?;
            Some(self.scene_actor(id, other.id, other_presence, at))
        }).collect();
        actors.sort_by_key(|actor| actor.actor);
        Some(SceneStatus {
            scene: scene.id,
            location: scene.location,
            revision: scene.revision,
            map_digest: scene.map_hex(),
            cursor: at,
            reach: SCENE_REACH,
            self_actor: self.scene_actor(id, id, presence, at),
            actors,
        })
    }

    fn scene_actor(&self, observer: PlayerId, id: PlayerId, presence: &ScenePresence, at: SimInstant) -> SceneActor {
        SceneActor {
            actor: id,
            name: self.player_name(id).to_owned(),
            position: presence.position_at(at),
            facing: presence.facing_at(at),
            motion: presence.motion_at(at).cloned(),
            appearance: self.scene_appearance(id),
            social: if observer == id { Vec::new() } else { self.scene_social(observer, id) },
        }
    }

    fn scene_social(&self, observer: PlayerId, other: PlayerId) -> Vec<SceneSocial> {
        let unreachable = self.scene_reach_between(observer, other).err();
        let talk = match &unreachable {
            Some(failure) => Err(failure.clone()),
            None if self.social_can_talk(observer, other) => Ok(()),
            None => Err(Failure::TargetUnavailable),
        };
        let tell = talk.as_ref().ok().and_then(|_| self.held_assertion(observer));
        let tell_refusal = talk.err();
        let social_tell = SceneSocial { kind: SocialKind::Tell, available: tell.is_some(), refusal: tell_refusal, tell };
        let confide = match &unreachable {
            Some(failure) => Err(failure.clone()),
            None => self.can_confide(observer, other),
        };
        vec![social_tell, SceneSocial { kind: SocialKind::Confide, available: confide.is_ok(), refusal: confide.err(), tell: None }]
    }

    fn held_assertion(&self, id: PlayerId) -> Option<Assertion> {
        self.players[id.index()].beliefs.iter().find_map(|belief| {
            let kind = self.content.facts.get(belief.key.kind.index())?;
            if self.content.is_retired(belief.key.kind) || !self.valid_world_fact(&belief.key.into()) || !self.valid_assertion_value(kind.value, belief.value) {
                return None;
            }
            Some(Assertion { cite_source: true, fact: belief.key.into(), value: None })
        })
    }

    pub(crate) fn scene_point(&self, id: PlayerId) -> Option<(SceneId, TilePoint)> {
        let player = self.players.get(id.index())?;
        let scene = self.content.scene_at(player.body.location)?;
        let presence = player.scene.as_ref().filter(|presence| presence.scene == scene.id)?;
        Some((scene.id, presence.position_at(SimInstant::from(self.time))))
    }

    /// Two actors in one scene must be within reach of each other. A person in a place
    /// without a compiled scene, or in another place, is left to the world's own legality.
    pub(crate) fn scene_reach_between(&self, from: PlayerId, to: PlayerId) -> Result<(), Failure> {
        let (Some((from_scene, from_point)), Some((to_scene, to_point))) = (self.scene_point(from), self.scene_point(to)) else { return Ok(()); };
        if from_scene != to_scene { return Ok(()); }
        if from_point.x.abs_diff(to_point.x) > SCENE_REACH || from_point.y.abs_diff(to_point.y) > SCENE_REACH {
            return Err(Failure::TooFar);
        }
        Ok(())
    }

    /// The scenes gate what an external controller may do by where their actor stands,
    /// on top of the world's own location and trust checks.
    pub(crate) fn gate_scene_act(&self, id: PlayerId, act: &Act) -> Result<(), Failure> {
        if !self.content.interactive_scene { return Ok(()); }
        match act {
            Act::Buy { vendor, .. } | Act::Sell { vendor, .. } | Act::BuyStock { vendor, .. } | Act::SellStock { vendor, .. } | Act::NpcService { vendor, .. } => self.vendor_reach(id, *vendor),
            Act::Tell { to, .. } | Act::Propose { to, .. } | Act::GiveGift { to, .. } | Act::GiveKeepsake { to, .. } | Act::PayFromPurse { to, .. } => self.scene_reach_between(id, *to),
            Act::Order { keeper, .. } | Act::BuyRumour { keeper, .. } | Act::Review { keeper } => self.scene_reach_between(id, *keeper),
            Act::Rent { dwelling } => self.dwelling_reach(id, *dwelling),
            Act::KeepTavern | Act::LeaveTavern | Act::RunTab { .. } | Act::PostMenu { .. } | Act::TavernCredit { .. } | Act::TavernGuild { .. } | Act::PostRumours { .. } => self.tavern_reach(id),
            Act::TakeQuest { quest } | Act::TurnIn { quest } => self.quest_reach(id, *quest),
            _ => Ok(()),
        }
    }

    fn anchor_reach(&self, id: PlayerId, anchor: Option<TilePoint>) -> Result<(), Failure> {
        let (Some((_, point)), Some(anchor)) = (self.scene_point(id), anchor) else { return Ok(()); };
        if point.x.abs_diff(anchor.x) > SCENE_REACH || point.y.abs_diff(anchor.y) > SCENE_REACH {
            return Err(Failure::TooFar);
        }
        Ok(())
    }

    fn dwelling_reach(&self, id: PlayerId, dwelling: DwellingId) -> Result<(), Failure> {
        let Some((scene_id, _)) = self.scene_point(id) else { return Ok(()); };
        let scene = self.content.scenes.get(scene_id.index()).ok_or(Failure::NotAllowedHere)?;
        self.anchor_reach(id, Self::dwelling_anchor(scene, dwelling))
    }

    fn tavern_reach(&self, id: PlayerId) -> Result<(), Failure> {
        let Some((scene_id, _)) = self.scene_point(id) else { return Ok(()); };
        let scene = self.content.scenes.get(scene_id.index()).ok_or(Failure::NotAllowedHere)?;
        self.anchor_reach(id, Self::town_anchor(scene, scene.location, AnchorKind::Tavern))
    }

    fn quest_reach(&self, id: PlayerId, quest: QuestId) -> Result<(), Failure> {
        let Some((scene_id, _)) = self.scene_point(id) else { return Ok(()); };
        let scene = self.content.scenes.get(scene_id.index()).ok_or(Failure::NotAllowedHere)?;
        let anchor = scene.anchors.iter().find(|anchor| matches!(anchor.target, AnchorTarget::Quest(id) if id == quest)).map(|anchor| anchor.at);
        self.anchor_reach(id, anchor)
    }

    /// The stall an external actor names must be within reach of the tile they stand on.
    pub(crate) fn vendor_reach(&self, id: PlayerId, vendor: VendorId) -> Result<(), Failure> {
        let Some((scene_id, point)) = self.scene_point(id) else { return Ok(()); };
        let scene = self.content.scenes.get(scene_id.index()).ok_or(Failure::NotAllowedHere)?;
        let Some(anchor) = Self::vendor_anchor(scene, vendor) else { return Ok(()); };
        if point.x.abs_diff(anchor.x) > SCENE_REACH || point.y.abs_diff(anchor.y) > SCENE_REACH {
            return Err(Failure::TooFar);
        }
        Ok(())
    }

    /// A look built only from what the observer may plainly see: who they are, their gender,
    /// their age band and the weapon on their belt. No trait, belief or intention reaches it.
    fn scene_appearance(&self, id: PlayerId) -> SceneAppearance {
        let player = &self.players[id.index()];
        let gender = match player.gender {
            a2_base::Gender::Man => 0,
            a2_base::Gender::Woman => 3,
        };
        let age_band = usize::from(player.sheet.age / 24);
        let variant = u8::try_from((usize::try_from(id.0).expect("actor id fits in usize") * 5 + gender + age_band) % 6).expect("variant fits in u8");
        let weapon = player.weapon
            .and_then(|item| self.items.get(item.index()))
            .and_then(|item| self.content.items.get(item.kind.index()))
            .and_then(|kind| kind.weapon_type)
            .map(|kind| u8::try_from(kind.index() % 4).expect("weapon silhouette fits in u8"));
        SceneAppearance { variant, weapon }
    }

    /// Complete any walk that has arrived by `at`. Movement that is still under way keeps
    /// its whole segment, so the client can interpolate it and a checkpoint resumes it.
    pub fn settle_scene(&mut self, at: SimInstant) {
        if !self.content.interactive_scene || self.content.scenes.is_empty() { return; }
        for player in &mut self.players {
            let Some(presence) = player.scene.as_mut() else { continue; };
            let Some(motion) = &presence.motion else { continue; };
            if at >= motion.arrival {
                presence.at = *motion.path.last().expect("a validated motion has a path");
                presence.facing = Facing::between(motion.path[motion.path.len() - 2], motion.path[motion.path.len() - 1]).unwrap_or(presence.facing);
                presence.motion = None;
                presence.walk_of = None;
            }
        }
    }

    /// Stop a walk at the tile reached at `at`, for death, a world activity that owns the
    /// body, or leaving the scene. The destination stops being authoritative.
    pub fn stop_scene_motion(&mut self, id: PlayerId, at: SimInstant) {
        let Some(presence) = self.players[id.index()].scene.as_mut() else { return; };
        presence.walk_of = None;
        let Some(motion) = &presence.motion else { return; };
        presence.facing = motion.facing_at(at).unwrap_or(presence.facing);
        presence.at = motion.position_at(at);
        presence.motion = None;
    }

    fn begin_scene_walk(&mut self, id: PlayerId, scene_id: SceneId, to: TilePoint, at: SimInstant, walk_of: Option<EpisodeId>) -> Result<(), String> {
        let player = self.players.get(id.index()).ok_or("unknown actor")?;
        if !player.is_alive() {
            return Err("actor is dead".into());
        }
        if self.ended.is_some() {
            return Err("the realm has ended".into());
        }
        let scene = self.content.scene_at(player.body.location).ok_or("the location has no compiled scene")?;
        if scene.id != scene_id {
            return Err("actor is not in that scene".into());
        }
        if !scene.walkable(to) {
            return Err("the destination is outside the scene or on a blocked tile".into());
        }
        let presence = player.scene.as_ref().filter(|presence| presence.scene == scene.id).ok_or("actor has no presence in this scene")?;
        let from = presence.position_at(at);
        let path = scene.path(from, to).ok_or("no walkable path reaches the destination")?;
        let generation = presence.motion_gen.checked_add(1).ok_or("movement generation exhausted")?;
        let presence = self.players[id.index()].scene.as_mut().expect("presence was just read");
        presence.motion_gen = generation;
        presence.walk_of = None;
        if path.len() == 1 {
            presence.at = to;
            presence.motion = None;
            return Ok(());
        }
        let steps = u32::try_from(path.len() - 1).map_err(|_| "path exceeds the scene bound")?;
        let millis = steps.checked_mul(u32::from(SCENE_STEP_MILLIS)).ok_or("walk exceeds the clock")?;
        let arrival = at.checked_add_millis(millis)?;
        let facing = Facing::between(path[0], path[1]).expect("a validated path steps to an adjacent tile");
        presence.at = path[0];
        presence.facing = facing;
        presence.motion = Some(SceneMotion { path, started: at, arrival, generation });
        presence.walk_of = walk_of;
        Ok(())
    }

    /// Walk to a tile of the scene the actor is in. A newer valid walk supersedes the old
    /// one; nothing about the destination changes `LocationId`.
    pub fn move_to(&mut self, id: PlayerId, scene_id: SceneId, to: TilePoint, at: SimInstant) -> Result<(), String> {
        let player = self.players.get(id.index()).ok_or("unknown actor")?;
        if !movement_allowed(player.activity.as_ref().map(|activity| &activity.action)) {
            return Err("not-allowed-here: the current activity owns the body".into());
        }
        self.begin_scene_walk(id, scene_id, to, at, None)
    }

    /// Put an autonomous actor where their new activity happens. A real transition first
    /// ends whatever walk the last activity owned, then walks to the venue the action names.
    /// An action with no venue leaves them standing where they are.
    pub(crate) fn realise_scene_activity(&mut self, id: PlayerId) {
        if !matches!(self.players[id.index()].controller, Controller::Heuristic) {
            return;
        }
        let Some(activity) = self.players[id.index()].activity.clone() else { return; };
        let at = SimInstant::from(self.time);
        let target = self.scene_target_for(id, &activity.action);
        // A passive action with no venue does not erase a walk an instant act in the same
        // turn began; it only has to clear a walk its own activity owned.
        if target.is_none() && movement_allowed(Some(&activity.action)) {
            return;
        }
        self.stop_scene_motion(id, at);
        let Some((scene, target)) = target else { return; };
        if let Err(error) = self.begin_scene_walk(id, scene, target, at, Some(activity.id)) {
            debug_assert!(false, "an authored activity target must be walkable: {error}");
        }
    }

    /// The spatial side of a successful instant act. A trade, counter order or tenancy names
    /// a venue; the actor walks there under the same segment rules as any other walk.
    pub(crate) fn realise_scene_target(&mut self, id: PlayerId, target: Option<(SceneId, TilePoint)>) {
        if !self.content.interactive_scene || !matches!(self.players[id.index()].controller, Controller::Heuristic) {
            return;
        }
        let Some((scene, target)) = target else { return; };
        let at = SimInstant::from(self.time);
        let walk_of = self.players[id.index()].activity.as_ref().map(|activity| activity.id);
        self.stop_scene_motion(id, at);
        if let Err(error) = self.begin_scene_walk(id, scene, target, at, walk_of) {
            debug_assert!(false, "an authored act target must be walkable: {error}");
        }
    }

    fn scene_target_for(&self, id: PlayerId, action: &Action) -> Option<(SceneId, TilePoint)> {
        if !self.content.interactive_scene {
            return None;
        }
        let player = &self.players[id.index()];
        let scene = self.content.scene_at(player.body.location)?;
        let location = scene.location;
        let target = match action {
            Action::HangOut { .. } => Self::town_anchor(&scene, location, AnchorKind::Tavern),
            Action::RestToHeal { .. } => Self::town_anchor(&scene, location, AnchorKind::Inn),
            Action::Repair { .. } => Self::kind_anchor(&scene, AnchorKind::Smith),
            Action::Make { recipe, .. } => match self.content.recipes.get(recipe.index())?.station {
                Station::Forge => Self::kind_anchor(&scene, AnchorKind::Smith),
                Station::Kitchen | Station::Still => Self::town_anchor(&scene, location, AnchorKind::Tavern),
                _ => None,
            },
            Action::Relax { pastime, .. } => match self.content.pastimes.get(pastime.index())?.needs {
                Some(PastimeNeed::Tavern | PastimeNeed::HouseEvent) => Self::town_anchor(&scene, location, AnchorKind::Tavern),
                Some(PastimeNeed::Water) => Self::water_shore(&scene, player.scene.as_ref()?.position_at(SimInstant::from(self.time))),
                _ => None,
            },
            Action::KeepCounter { .. } => player.counter.as_ref()
                .filter(|counter| counter.kind == a2_protocol::CounterKind::Bar)
                .and_then(|_| Self::town_anchor(&scene, location, AnchorKind::Tavern)),
            _ => None,
        }?;
        Some((scene.id, target))
    }

    pub(crate) fn scene_target_for_act(&self, id: PlayerId, act: &Act) -> Option<(SceneId, TilePoint)> {
        if !self.content.interactive_scene {
            return None;
        }
        let scene = self.content.scene_at(self.players[id.index()].body.location)?;
        let location = scene.location;
        let target = match act {
            Act::Buy { vendor, .. } | Act::Sell { vendor, .. } | Act::BuyStock { vendor, .. } | Act::SellStock { vendor, .. } | Act::NpcService { vendor, .. } => Self::vendor_anchor(&scene, *vendor)?,
            Act::KeepTavern | Act::Order { .. } | Act::RunTab { .. } | Act::BuyRumour { .. } | Act::PostMenu { .. } | Act::TavernCredit { .. } | Act::TavernGuild { .. } => Self::town_anchor(&scene, location, AnchorKind::Tavern)?,
            Act::Rent { dwelling } => Self::dwelling_anchor(&scene, *dwelling)?,
            _ => return None,
        };
        Some((scene.id, target))
    }

    fn town_anchor(scene: &SceneDef, location: LocationId, kind: AnchorKind) -> Option<TilePoint> {
        scene.anchors.iter()
            .find(|anchor| anchor.kind == kind && matches!(anchor.target, AnchorTarget::Location(id) if id == location))
            .map(|anchor| anchor.at)
    }

    fn kind_anchor(scene: &SceneDef, kind: AnchorKind) -> Option<TilePoint> {
        scene.anchors.iter().find(|anchor| anchor.kind == kind).map(|anchor| anchor.at)
    }

    fn vendor_anchor(scene: &SceneDef, vendor: VendorId) -> Option<TilePoint> {
        scene.anchors.iter()
            .find(|anchor| matches!(anchor.target, AnchorTarget::Vendor(id) if id == vendor))
            .map(|anchor| anchor.at)
    }

    fn dwelling_anchor(scene: &SceneDef, dwelling: DwellingId) -> Option<TilePoint> {
        scene.anchors.iter()
            .find(|anchor| matches!(anchor.target, AnchorTarget::Dwelling(id) if id == dwelling))
            .map(|anchor| anchor.at)
    }

    /// The walkable bank nearest the actor beside a compiled water tile, for a pastime whose
    /// own need is water. Ties fall by row then column, so the same scene and actor choose
    /// the same bank every time.
    fn water_shore(scene: &SceneDef, from: TilePoint) -> Option<TilePoint> {
        let mut banks: Vec<TilePoint> = Vec::new();
        for y in 0..scene.height {
            for x in 0..scene.width {
                if scene.tile(TilePoint::new(x, y)) != Some(Tile::Water) {
                    continue;
                }
                if y > 0 { banks.push(TilePoint::new(x, y - 1)); }
                if x > 0 { banks.push(TilePoint::new(x - 1, y)); }
                if x + 1 < scene.width { banks.push(TilePoint::new(x + 1, y)); }
                if y + 1 < scene.height { banks.push(TilePoint::new(x, y + 1)); }
            }
        }
        banks.into_iter()
            .filter(|point| scene.walkable(*point))
            .min_by_key(|point| (point.y.abs_diff(from.y) + point.x.abs_diff(from.x), point.y, point.x))
    }

    pub(crate) fn validate_scene_presence(&self) -> Result<(), String> {
        for player in &self.players {
            let Some(presence) = &player.scene else { continue; };
            let scene = self.content.scenes.get(presence.scene.index()).ok_or("scene presence names a missing scene")?;
            if self.content.scene_at(player.body.location).map(|at| at.id) != Some(presence.scene) {
                return Err("scene presence belongs to another location".into());
            }
            if !player.is_alive() && presence.motion.is_some() {
                return Err("a dead actor cannot be walking".into());
            }
            presence.validate(scene)?;
        }
        Ok(())
    }
}
