//! Canonical scene presence: walking is ordered, paced and owned here, not by a client.

use a2_base::ids::*;
use a2_base::{Facing, SceneMotion, SimInstant, TilePoint};
use a2_content::SceneDef;
use a2_protocol::{Action, SceneActor, SceneStatus};

use crate::state::ScenePresence;
use crate::World;

/// How long one tile takes at the server's pace.
pub const SCENE_STEP_MILLIS: u16 = 250;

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
        Self { scene: scene.id, at, facing, motion: None, motion_gen: 0 }
    }

    fn validate(&self, scene: &SceneDef) -> Result<(), String> {
        if self.scene != scene.id {
            return Err("scene presence names another scene".into());
        }
        if !scene.walkable(self.at) {
            return Err("scene presence stands outside the scene or on a blocked tile".into());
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
        self.players[id.index()].scene = self.content.scene_at(location).map(|scene| ScenePresence::entry(scene, from));
    }

    /// The scene and the observer's place in it, or none when the observer is dead, on the
    /// road, or standing somewhere with no compiled scene.
    pub fn scene_status(&self, id: PlayerId, at: SimInstant) -> Option<SceneStatus> {
        let player = self.players.get(id.index())?;
        if !player.is_alive() {
            return None;
        }
        if player.activity.as_ref().is_some_and(|activity| matches!(activity.action, Action::Travel { .. })) {
            return None;
        }
        let scene = self.content.scene_at(player.body.location)?;
        let presence = player.scene.as_ref().filter(|presence| presence.scene == scene.id)?;
        Some(SceneStatus {
            scene: scene.id,
            location: scene.location,
            revision: scene.revision,
            map_digest: scene.map_hex(),
            self_actor: SceneActor {
                actor: id,
                position: presence.position_at(at),
                facing: presence.facing_at(at),
                motion: presence.motion_at(at).cloned(),
            },
        })
    }

    /// Complete any walk that has arrived by `at`. Movement that is still under way keeps
    /// its whole segment, so the client can interpolate it and a checkpoint resumes it.
    pub fn settle_scene(&mut self, at: SimInstant) {
        if self.content.scenes.is_empty() { return; }
        for player in &mut self.players {
            let Some(presence) = player.scene.as_mut() else { continue; };
            let Some(motion) = &presence.motion else { continue; };
            if at >= motion.arrival {
                presence.at = *motion.path.last().expect("a validated motion has a path");
                presence.facing = Facing::between(motion.path[motion.path.len() - 2], motion.path[motion.path.len() - 1]).unwrap_or(presence.facing);
                presence.motion = None;
            }
        }
    }

    /// Stop a walk at the tile reached at `at`, for death, a world activity that owns the
    /// body, or leaving the scene. The destination stops being authoritative.
    pub fn stop_scene_motion(&mut self, id: PlayerId, at: SimInstant) {
        let Some(presence) = self.players[id.index()].scene.as_mut() else { return; };
        let Some(motion) = &presence.motion else { return; };
        presence.facing = motion.facing_at(at).unwrap_or(presence.facing);
        presence.at = motion.position_at(at);
        presence.motion = None;
    }

    /// Walk to a tile of the scene the actor is in. A newer valid walk supersedes the old
    /// one; nothing about the destination changes `LocationId`.
    pub fn move_to(&mut self, id: PlayerId, scene_id: SceneId, to: TilePoint, at: SimInstant) -> Result<(), String> {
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
        if !movement_allowed(player.activity.as_ref().map(|activity| &activity.action)) {
            return Err("not-allowed-here: the current activity owns the body".into());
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
        Ok(())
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
