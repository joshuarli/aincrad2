//! Validation of decoded rule tables before any runtime or cross-pack indexing.

use crate::expr::{Predicate, Quantity, Selector};
use crate::ids::*;
use crate::pack::*;

fn require(valid: bool, message: impl Into<String>) -> Result<(), String> {
    if valid { Ok(()) } else { Err(message.into()) }
}

fn reference(index: usize, length: usize, table: &str) -> Result<(), String> {
    require(index < length, format!("invalid {table} reference {index}; table has {length} entries"))
}

fn unique<T: Ord>(values: impl IntoIterator<Item = T>) -> bool {
    let mut seen = std::collections::BTreeSet::new();
    values.into_iter().all(|value| seen.insert(value))
}

fn names<'a>(table: &str, values: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
    require(unique(values), format!("duplicate {table} name"))
}

impl BattlePack {
    /// Checks the decoded pack's local references and runtime preconditions. World
    /// names in mirrors, recipes and boss drops are checked by the world bridge.
    /// This does not prove that every authored technique is reachable or useful.
    /// State-dependent arithmetic remains checked at use; a stat's clamp endpoints
    /// do not establish that either endpoint is reachable by a combatant.
    pub fn validate_runtime(&self) -> Result<(), String> {
        self.validate_table_domains()?;
        self.validate_core()?;
        self.validate_rules()?;
        self.validate_stats()?;
        self.validate_bodies()?;
        self.validate_definitions()?;
        self.validate_species()?;
        self.validate_work_and_bridge()?;
        self.validate_effect_contexts()
    }

    fn validate_table_domains(&self) -> Result<(), String> {
        // A table may contain max-ID + 1 entries; the last index still fits its ID.
        for (table, length) in [
            ("attributes", self.attributes.len()), ("capacities", self.capacities.len()),
            ("stats", self.stats.len()), ("channels", self.channels.len()),
            ("gauges", self.gauges.len()), ("wounds", self.wounds.len()),
            ("prosthetics", self.prosthetics.len()), ("slots", self.slots.len()),
            ("families", self.families.len()), ("stances", self.stances.len()),
            ("zone states", self.zone_tags.len()),
        ] { require(length <= usize::from(u8::MAX) + 1, format!("{table} table exceeds its u8 ID domain"))?; }
        for (table, length) in [
            ("work", self.work.len()), ("tags", self.tags.len()), ("bodies", self.bodies.len()),
            ("equipment", self.equipment.len()), ("items", self.items.len()),
            ("abilities", self.abilities.len()), ("statuses", self.statuses.len()),
            ("cues", self.cues.len()), ("facts", self.facts.len()),
            ("doctrines", self.doctrines.len()), ("species", self.species.len()),
            ("spec nodes", self.spec_nodes.len()),
        ] { require(length <= usize::from(u16::MAX) + 1, format!("{table} table exceeds its u16 ID domain"))?; }
        for (table, values) in [("tag", &self.tags), ("attribute", &self.attributes), ("capacity", &self.capacities), ("slot", &self.slots)] {
            names(table, values.iter().map(String::as_str))?;
        }
        macro_rules! named { ($($table:ident),* $(,)?) => { $(names(stringify!($table), self.$table.iter().map(|row| row.name.as_str()))?;)* }; }
        named!(work, stats, channels, gauges, bodies, wounds, prosthetics, families, equipment, items, abilities, statuses, stances, cues, facts, doctrines, species, spec_nodes, zone_tags);
        Ok(())
    }

    fn validate_core(&self) -> Result<(), String> {
        let core = &self.core;
        self.gauge(core.vitality)?;
        self.stat(core.rate)?;
        self.ability(core.wait)?;
        for id in [core.blood, core.stamina, core.shock, core.poise, core.morale, core.momentum, core.barrier, core.control, core.rage, core.stress].into_iter().flatten() { self.gauge(id)?; }
        for id in [core.accuracy, core.evasion, core.guard, core.power, core.perception, core.resolve, core.leadership, core.fleet, core.frame].into_iter().flatten() { self.stat(id)?; }
        for id in [core.inspired_resolve, core.surprised, core.heartened, core.exultant, core.cornered, core.staggered, core.downed, core.shaken, core.broken, core.disarmed, core.stabilized].into_iter().flatten() { self.status(id)?; }
        for id in core.guild_standards.into_iter().chain([core.dreadful, core.tag_vital, core.tag_limb, core.tag_head, core.tag_bleeding]).flatten() { self.tag_reference(id)?; }
        for id in [core.resists, core.signature, core.defeat].into_iter().flatten() { self.fact(id)?; }
        for id in [core.grip, core.mobility].into_iter().flatten() { self.capacity(id)?; }
        for id in [core.flee, core.surrender].into_iter().flatten() { self.ability(id)?; }
        if let Some(id) = core.experience { self.attribute(id)?; }
        for id in core.ground.into_iter().flatten() { self.zone_state(id)?; }
        let wait = &self.abilities[core.wait.index()];
        require(wait.target == TargetKind::Own && wait.costs.is_empty() && wait.requires == Predicate::True,
            "core wait must be free, unconditional and self-targeted")?;
        if let Some(id) = core.stabilized {
            require(self.statuses[id.index()].duration > 0, "core stabilized status needs a positive safety duration")?;
        }
        Ok(())
    }

    fn validate_rules(&self) -> Result<(), String> {
        let r = &self.rules;
        require(r.upkeep_ticks > 0 && r.recovery_floor > 0 && r.health_bands > 0,
            "upkeep, recovery floor and health bands must be positive")?;
        require(r.rate_min > 0 && r.rate_min <= r.rate_max, "rate band needs 0 < min <= max")?;
        require(r.tempo_switch_history_cap.checked_mul(r.tempo_switch_history_ticks).is_some(), "switch history timing exceeds ticks")?;
        require(r.tempo_switch_history_cap <= u32::from(u16::MAX), "switch history count exceeds its identity domain")?;
        for value in [r.tempo_bond_share, r.nerve_win_ease_share, r.nerve_comeback_ease_share, r.tempo_company_deed_share, r.tempo_company_deed_cap] {
            require((0..=1000).contains(&value), "bond, winning ease and company shares must be within 0..=1000")?;
        }
        require(i64::from(r.nerve_win_ease_share) + i64::from(r.nerve_comeback_ease_share) <= 1000, "winning ease shares exceed one whole")?;
        for value in [r.nerve_deed_ease, r.nerve_held_ease, r.nerve_pressed_strain, r.nerve_routed_strain, r.nerve_terrible_strain, r.nerve_dreadful_strain, r.nerve_dreadful_unknown_share, r.guild_scouts_watch, r.guild_abandon_strain] {
            require(value >= 0, "nerve strain, ease and guild watch must be nonnegative")?;
        }
        require(r.guild_cover_share >= 1000 && r.guild_discipline_strain_share >= 1000, "guild relief and discipline shares must be at least 1000")?;
        require((0..=r.momentum_gain).contains(&r.tempo_company_momentum), "company momentum exceeds momentum gain")?;
        require(r.tempo_tide_bound >= 0, "tide bound must be nonnegative")?;
        if r.tempo_tide_bound > 0 {
            require(0 < r.tempo_notice_drop && r.tempo_notice_drop < r.tempo_notice_ambush && r.tempo_notice_spread >= 0,
                "notice thresholds must be positive and ordered, with nonnegative spread")?;
            require(0 < r.tempo_tide_pressing && r.tempo_tide_pressing < r.tempo_tide_surging && r.tempo_tide_surging <= r.tempo_tide_bound && r.tempo_tide_settle >= 0,
                "tide bands must be ordered within their bound")?;
            require(0 < r.tempo_heartened_share && r.tempo_heartened_share < r.tempo_exultant_share && r.tempo_exultant_share <= 1000,
                "heartened and exultant shares must be ordered within 1..=1000")?;
            for value in [r.tempo_cornered_share, r.tempo_second_wind_share, r.tempo_heartened_retreat_share, r.tempo_heartened_stress, r.tempo_winded_share] {
                require((0..=1000).contains(&value), "nerve, recovery and retreat shares must be within 0..=1000")?;
            }
            require(i64::from(r.tempo_cornered_share) + i64::from(r.threshold_slack) <= 1000, "cornered share leaves no room for threshold hysteresis")?;
            for distance in [r.tempo_open_distance, r.tempo_wooded_distance, r.tempo_close_distance] {
                require((0..=253).contains(&distance), "world distance must leave room for one chosen band")?;
            }
        }
        Ok(())
    }

    fn validate_stats(&self) -> Result<(), String> {
        require(self.stat_order.len() == self.stats.len(), "stat order must contain every stat once")?;
        let mut seen = vec![false; self.stats.len()];
        for &id in &self.stat_order {
            self.stat(id)?;
            require(!seen[id.index()], "duplicate stat in dependency order")?;
            let stat = &self.stats[id.index()];
            require(stat.min <= stat.max && stat.stage_cap >= 0, "invalid stat clamp or stage cap")?;
            require(i64::from(stat.stage_step).abs() * i64::from(stat.stage_cap) + 1000 <= i64::from(i32::MAX), "stat stage multiplier exceeds i32")?;
            for term in &stat.terms {
                match term.source {
                    StatSource::Attribute(attribute) => self.attribute(attribute)?,
                    StatSource::Stat(other) => {
                        self.stat(other)?;
                        require(seen[other.index()], "stat order precedes a dependency or contains a cycle")?;
                    }
                }
            }
            for &capacity in &stat.scale_by { self.capacity(capacity)?; }
            seen[id.index()] = true;
        }
        for gauge in &self.gauges {
            for stat in [gauge.max_stat, gauge.regen_stat].into_iter().flatten() { self.stat(stat)?; }
            for threshold in &gauge.thresholds { self.status(threshold.status)?; }
        }
        Ok(())
    }

    fn validate_bodies(&self) -> Result<(), String> {
        for body in &self.bodies {
            require((1..=64).contains(&body.parts.len()), "body part count exceeds its u64 anatomy mask domain")?;
            require(body.capacity_full.len() == self.capacities.len(), "body capacity totals have the wrong width")?;
            names("anatomical instance", body.parts.iter().map(|part| part.name.as_str()))?;
            require(unique(body.parts.iter().map(|part| part.name_tag)), "duplicate anatomical instance name tag")?;
            require(body.stump_bleed >= 0 && (body.stump_bleed > 0) == body.stump_treat.is_some(), "stump bleeding and treatment must be authored together")?;
            if let Some(tag) = body.stump_treat { self.tag_reference(tag)?; }
            let mut total = vec![0i32; self.capacities.len()];
            let mut contact_weight = 0u32;
            for part in &body.parts {
                self.tag_reference(part.name_tag)?;
                require(part.tags.contains(&part.name_tag), "part must carry its own name tag")?;
                self.tags_reference(&part.tags)?;
                self.tags_reference(&part.tissues)?;
                if let Some(tag) = part.survival { self.tag_reference(tag)?; }
                if let Some(parent) = part.parent { reference(parent.index(), body.parts.len(), "parent part")?; }
                require(part.integrity > 0, "part integrity must be positive")?;
                let focused = u32::from(part.weight).checked_mul(self.rules.aim_focus.max(1000) as u32).ok_or("focused anatomical weight exceeds u32")? / 1000;
                contact_weight = contact_weight.checked_add(focused).ok_or("anatomical contact weights exceed u32")?;
                for &(capacity, amount) in &part.capacities {
                    self.capacity(capacity)?;
                    require(amount >= 0, "part capacity contribution must be nonnegative")?;
                    total[capacity.index()] = total[capacity.index()].checked_add(amount).ok_or("body capacity contributions exceed i32")?;
                }
                for &slot in &part.slots { self.slot(slot)?; }
            }
            require(total == body.capacity_full, "body capacity totals disagree with its parts")?;
            for start in 0..body.parts.len() {
                let mut seen = vec![false; body.parts.len()];
                let mut next = Some(start);
                while let Some(index) = next {
                    require(!seen[index], "cyclic anatomy attachment")?;
                    seen[index] = true;
                    next = body.parts[index].parent.map(PartId::index);
                }
            }
        }
        Ok(())
    }

    fn validate_definitions(&self) -> Result<(), String> {
        for wound in &self.wounds {
            self.tags_reference(&wound.tissues)?;
            self.tags_reference(&wound.part_tags)?;
            self.tags_reference(&wound.treat_tags)?;
            require(wound.treat_tags.len() <= 64 && unique(wound.treat_tags.iter()), "wound treatment dimensions must be unique and fit their u64 mask")?;
            for &capacity in &wound.impairs { self.capacity(capacity)?; }
            for &channel in &wound.channels { self.channel(channel)?; }
        }
        for prosthetic in &self.prosthetics {
            self.tags_reference(&prosthetic.part_tags)?;
            require(prosthetic.integrity > 0, "prosthetic integrity must be positive")?;
            for &(capacity, share) in &prosthetic.capacities {
                self.capacity(capacity)?;
                require((0..=1000).contains(&share), "prosthetic capacity share must be within 0..=1000")?;
            }
            require(self.bodies.iter().any(|body| body.parts.iter().any(|part| prosthetic.part_tags.iter().all(|tag| part.tags.contains(tag)))), "prosthetic fits no anatomical part")?;
        }
        for family in &self.families { for &id in &family.abilities { self.ability(id)?; } }
        for equipment in &self.equipment {
            self.slot(equipment.slot)?;
            self.tags_reference(&equipment.tags)?;
            self.modifiers(&equipment.modifiers)?;
            for &id in &equipment.abilities { self.ability(id)?; }
            match &equipment.kind {
                EquipKind::Weapon(weapon) => { self.family(weapon.family)?; self.channel(weapon.channel)?; }
                EquipKind::Armor(armor) => {
                    self.tags_reference(&armor.occludes)?;
                    for &(tag, share) in &armor.covers {
                        self.tag_reference(tag)?;
                        require((0..=1000).contains(&share), "armor coverage must be within 0..=1000")?;
                    }
                    for &(channel, _) in &armor.protection { self.channel(channel)?; }
                }
            }
        }
        for item in &self.items { if let Some(ability) = item.ability { self.ability(ability)?; } }
        for ability in &self.abilities {
            self.tags_reference(&ability.tags)?;
            if let Some(tag) = ability.restricted { self.tag_reference(tag)?; }
            if let Some(stance) = ability.stance { reference(stance.index(), self.stances.len(), "stance")?; }
            require(ability.height.is_none_or(|height| height <= 2), "attack height must be within 0..=2")?;
            require(!ability.intents.is_empty(), "ability must declare an intent")?;
            require(ability.target != TargetKind::Zone, "zone-target actions are unsupported")?;
            require(ability.costs.len() <= crate::state::MAX_COSTS, "ability costs exceed the runtime cost array")?;
            for &(gauge, amount) in &ability.costs { self.gauge(gauge)?; require(amount >= 0, "ability cost must be nonnegative")?; }
            for &(item, amount) in &ability.ammo { reference(item.index(), self.items.len(), "ammo item")?; require(amount >= 0, "ammo count must be nonnegative")?; }
            require(ability.startup.checked_add(ability.active).and_then(|ticks| ticks.checked_add(ability.recovery)).is_some(), "action phases exceed ticks")?;
            match ability.delivery {
                Delivery::Contact => {},
                Delivery::Projectile { travel_ticks } => {
                    require(travel_ticks > 0 && ability.startup.checked_add(travel_ticks).is_some(), "projectile travel must be positive and fit ticks")?;
                    require(ability.reaction.is_none(), "projectile reactions are unsupported")?;
                }
                Delivery::Sustained { interval_ticks } => {
                    require(interval_ticks > 0 && ability.active > 0, "sustained delivery requires positive interval and active duration")?;
                    require(ability.reaction.is_none(), "sustained reactions are unsupported")?;
                }
            }
            self.predicate(&ability.requires)?;
            self.predicate(&ability.target_requires)?;
            self.selector(&ability.shape)?;
            self.effects(&ability.effects)?;
            self.nominal_damage(&ability.effects)?;
            require(ability.hands == 0 || self.core.grip.is_some(), "ability hands requirement needs a core grip capacity")?;
            require(ability.telegraph.len() <= 8, "telegraphs exceed the runtime cue array")?;
            for sign in &ability.telegraph {
                reference(sign.cue.index(), self.cues.len(), "cue")?;
                require(sign.specificity > 0 && usize::from(sign.specificity) <= self.rules.read_thresholds.len() && sign.at < ability.startup, "telegraph specificity or timing cannot be read")?;
            }
            if let Some(reaction) = ability.reaction { if let Some(tag) = reaction.tag { self.tag_reference(tag)?; } }
        }
        for status in &self.statuses {
            self.tags_reference(&status.tags)?;
            self.tags_reference(&status.seals)?;
            self.tags_reference(&status.treat_tags)?;
            self.modifiers(&status.modifiers)?;
            require(status.periodic.is_empty() || status.interval > 0, "periodic status interval must be positive")?;
            require(!status.control || status.immunity > 0, "control status needs an immunity window")?;
            require(unique(status.impairs.iter().map(|(capacity, _)| capacity)), "duplicate status capacity impairment")?;
            for &(capacity, share) in &status.impairs {
                self.capacity(capacity)?;
                require((1..=1000).contains(&share), "status impairment must be within 1..=1000")?;
            }
            self.effects(&status.periodic)?;
            for (_, effects) in &status.triggers { self.effects(effects)?; }
        }
        for stance in &self.stances { self.modifiers(&stance.modifiers)?; }
        for (index, fact) in self.facts.iter().enumerate() {
            if let Some(other) = fact.contradicts { self.fact(other)?; require(other.index() != index, "fact cannot contradict itself")?; }
        }
        for doctrine in &self.doctrines {
            for rule in &doctrine.rules {
                self.predicate(&rule.when)?;
                self.selector(&rule.target)?;
                match rule.ability { AbilityRef::Id(id) => self.ability(id)?, AbilityRef::Tag(tag) => self.tag_reference(tag)? }
                if let Some(tag) = rule.aim { self.tag_reference(tag)?; }
            }
        }
        for node in &self.spec_nodes {
            require(node.levels > 0, "spec node needs at least one level")?;
            for &ability in &node.abilities { self.ability(ability)?; }
            self.modifiers(&node.modifiers)?;
            if let Some(family) = node.requires_family { self.family(family)?; }
            for tune in &node.tunes { self.tag_reference(tune.tag)?; self.predicate(&tune.when)?; }
        }
        for zone in &self.zone_tags { if let Some(status) = zone.status { self.status(status)?; } }
        for reaction in &self.reactions {
            self.zone_state(reaction.state)?;
            self.channel(reaction.channel)?;
            if let Some(state) = reaction.becomes { self.zone_state(state)?; }
            self.effects(&reaction.effects)?;
        }
        Ok(())
    }

    fn validate_species(&self) -> Result<(), String> {
        for species in &self.species {
            reference(species.body.index(), self.bodies.len(), "body plan")?;
            reference(species.doctrine.index(), self.doctrines.len(), "doctrine")?;
            if let Some(secondary) = species.secondary_doctrine { reference(secondary.index(), self.doctrines.len(), "secondary doctrine")?; }
            require(species.attributes.len() == self.attributes.len(), "species attributes have the wrong width")?;
            require(species.damage_scale >= 0, "species damage scale must be nonnegative")?;
            self.tags_reference(&species.tags)?;
            self.modifiers(&species.modifiers)?;
            for &gauge in &species.gauges { self.gauge(gauge)?; }
            for &ability in &species.abilities { self.ability(ability)?; }
            for &(gauge, scale) in &species.scales {
                self.gauge(gauge)?;
                require(scale > 0, "species gauge scale must be positive")?;
                let gauge = &self.gauges[gauge.index()];
                if gauge.max_stat.is_none() {
                    require(permille_fits(gauge.max_base, scale), "species fixed gauge maximum exceeds i32")?;
                }
            }
            require(species.sources.len() <= usize::from(u8::MAX) + 1 && unique(species.sources.iter()), "species source names must be unique and fit the clock ID domain")?;
            let body = &self.bodies[species.body.index()];
            require(unique(body.parts.iter().filter_map(|part| part.source)), "duplicate body source mount")?;
            for clock in body.parts.iter().filter_map(|part| part.source) {
                require(usize::from(clock) < species.sources.len().max(1), "body source mount is absent in species")?;
            }
            require(unique(species.equipment.iter()), "duplicate natural equipment grant")?;
            for (&id, natural) in species.equipment.iter().map(|id| (id, true)).chain(species.loadout.iter().map(|id| (id, false))) {
                reference(id.index(), self.equipment.len(), "equipment")?;
                let equipment = &self.equipment[id.index()];
                require(equipment.natural == natural, "equipment natural/carried grant disagrees with its definition")?;
                require(body.parts.iter().any(|part| part.slots.contains(&equipment.slot)), "species equipment has no authored body mount")?;
            }
            let mounts: usize = species.equipment.iter().map(|id| {
                let equipment = &self.equipment[id.index()];
                if matches!(equipment.kind, EquipKind::Weapon(_)) { body.parts.iter().filter(|part| part.slots.contains(&equipment.slot)).count() } else { 1 }
            }).sum();
            require(mounts + species.loadout.len() <= usize::from(u8::MAX) + 1, "species gear instances exceed the equipment handle domain")?;
            if self.core.frame.is_none() {
                let bulk = species.bulk.max(1);
                for part in &body.parts {
                    require(permille_fits(part.integrity, bulk), "species part integrity exceeds i32")?;
                }
            }
        }
        for variant in &self.variants {
            require((0..=1000).contains(&variant.chance), "variant chance is a permille")?;
            for &(attr, scale) in &variant.attribute_scales { reference(usize::from(attr.0), self.attributes.len(), "variant attribute")?; require(scale > 0, "variant attribute scale must be positive")?; }
            for &(gauge, scale) in &variant.gauge_scales { self.gauge(gauge)?; require(scale > 0, "variant gauge scale must be positive")?; }
            if let Some((status, _)) = variant.status { reference(status.index(), self.statuses.len(), "variant status")?; }
            if let Some(ability) = variant.ability { self.ability(ability)?; }
        }
        Ok(())
    }

    fn validate_work_and_bridge(&self) -> Result<(), String> {
        for work in &self.work {
            reference(work.worker.index(), self.species.len(), "work worker species")?;
            reference(work.challenge.index(), self.species.len(), "work challenge species")?;
            self.gauge(work.quality)?;
            self.attribute(work.read_attribute)?;
            require(work.phases.len() == 3 && work.grades.len() == 4 && work.grades.first().is_some_and(|grade| *grade >= 0) && work.grades.windows(2).all(|pair| pair[0] < pair[1]), "work requires three phases and four ascending nonnegative grades")?;
            require(work.finish_ticks > 0 && work.finish_ticks.checked_add(100).is_some() && work.trained_at <= 1000, "work timing or training threshold exceeds its range")?;
            let read = i64::from(work.read_base) + a2_base::fixed::mul_div(i64::from(u16::MAX), i64::from(work.read_skill), 1000);
            require(i32::try_from(a2_base::fixed::mul_div(i64::from(u16::MAX), i64::from(work.read_skill), 1000)).is_ok(), "work skill contribution exceeds i32")?;
            require(i32::try_from(read).is_ok(), "work read attribute exceeds i32 at the supported skill bound")?;
            for phase in &work.phases { self.ability(phase.ability)?; self.ability(phase.response)?; reference(phase.cue.index(), self.cues.len(), "work cue")?; self.status(phase.mishap)?; }
        }
        if let Some(bridge) = &self.bridge {
            reference(bridge.player_species.index(), self.species.len(), "bridge player species")?;
            reference(bridge.player_doctrine.index(), self.doctrines.len(), "bridge player doctrine")?;
            for &(attribute, base, per_level) in &bridge.attributes {
                self.attribute(attribute)?;
                let highest = i64::from(base) + a2_base::fixed::mul_div(254, i64::from(per_level), 1000);
                require(i32::try_from(highest).is_ok(), "bridge attribute exceeds i32 at the supported level bound")?;
            }
            if let Some((attribute, _)) = bridge.searching { self.attribute(attribute)?; }
            if let Some(untried) = bridge.untried { self.attribute(untried.attribute)?; }
            for share in [bridge.repair_base, bridge.repair_skill, bridge.repair_npc] { require((0..=1000).contains(&share), "bridge repair share must be within 0..=1000")?; }
            for boss in &bridge.bosses {
                reference(boss.species.index(), self.species.len(), "boss species")?;
                if let Some(species) = boss.sentinel { reference(species.index(), self.species.len(), "boss sentinel")?; }
                require(boss.phases.first().is_some_and(|phase| phase.below == 1000) && boss.phases.windows(2).all(|pair| pair[0].below > pair[1].below), "boss phases must start at 1000 and descend")?;
                for phase in &boss.phases {
                    reference(phase.doctrine.index(), self.doctrines.len(), "boss doctrine")?;
                    if let Some(status) = phase.status { self.status(status)?; }
                    if let Some(ground) = phase.ground { require(self.core.ground[ground.index()].is_some(), "boss phase ground needs a core binding")?; }
                    require((1..=1000).contains(&phase.below), "invalid boss phase threshold")?;
                    let mut reinforcements = std::collections::BTreeSet::new();
                    for reinforcement in &phase.reinforcements {
                        reference(reinforcement.species.index(), self.species.len(), "boss reinforcement species")?;
                        require(reinforcements.insert(reinforcement.species), "boss phase repeats a reinforcement species")?;
                        require(reinforcement.count > 0, "boss phase reinforcement count must be positive")?;
                    }
                    if let Some(id) = phase.draw {
                        reference(id.index(), self.equipment.len(), "boss drawn equipment")?;
                        require(self.species[boss.species.index()].loadout.contains(&id) && matches!(self.equipment[id.index()].kind, EquipKind::Weapon(_)), "boss phase must draw a carried weapon")?;
                    }
                }
                for (_, tag) in &boss.patterns { self.tag_reference(*tag)?; }
                for (tag, _) in &boss.drops { self.tag_reference(*tag)?; }
            }
        }
        Ok(())
    }

    fn modifiers(&self, modifiers: &[Modifier]) -> Result<(), String> {
        for modifier in modifiers {
            self.stat(modifier.stat)?;
            require(modifier.amount != i32::MIN, "modifier magnitude cannot be represented as i32")?;
        }
        Ok(())
    }

    fn nominal_damage(&self, effects: &[Effect]) -> Result<(), String> {
        for effect in effects {
            match effect {
                Effect::Damage(spec) => {
                    let base = match spec.power {
                        Power::Fixed(power) => i64::from(power),
                        Power::Weapon => self.equipment.iter().filter_map(|equipment| match &equipment.kind { EquipKind::Weapon(weapon) => Some(i64::from(weapon.power)), EquipKind::Armor(_) => None }).max().unwrap_or(0),
                    };
                    let power = self.core.power.map_or(1000, |stat| i64::from(self.stats[stat.index()].max.min(1_000_000)));
                    // Nominal damage keeps the same headroom enforced by the compiler;
                    // dynamic tuning and accumulated fight counters still check at use.
                    let worst = base.abs().checked_mul(i64::from(spec.scale).abs()).map(|force| force / 1000)
                        .and_then(|force| force.checked_mul(power)).map(|force| force / 1000)
                        .ok_or("nominal damage exceeds its integer product domain")?;
                    require(worst <= i64::from(i32::MAX / 16), "nominal damage leaves no headroom before i32 overflow")?;
                    self.nominal_damage(&spec.on_hit)?;
                    self.nominal_damage(&spec.on_contact)?;
                    self.nominal_damage(&spec.on_guard)?;
                }
                Effect::If { then, otherwise, .. } => { self.nominal_damage(then)?; self.nominal_damage(otherwise)?; }
                Effect::Repeat { effects, .. } => self.nominal_damage(effects)?,
                _ => {},
            }
        }
        Ok(())
    }

    // Local IDs have all been checked before these checks follow their references.
    fn validate_effect_contexts(&self) -> Result<(), String> {
        for ability in &self.abilities {
            self.contact_effects(&ability.effects, &ability.restricted.into_iter().collect::<Vec<_>>(), &[], false)?;
            self.delivery_effects(&ability.effects, ability.delivery)?;
        }
        for status in &self.statuses {
            for effects in std::iter::once(&status.periodic).chain(status.triggers.iter().map(|(_, effects)| effects)) {
                require(!self.needs_weapon(effects, 1), "status callback uses weapon power without a physical source")?;
                self.contact_effects(effects, &[], &[], false)?;
            }
        }
        for reaction in &self.reactions { self.contact_effects(&reaction.effects, &[], &[], false)?; }
        for species in &self.species {
            let body = &self.bodies[species.body.index()];
            let gripping = |part: &PartDef| self.core.grip.is_some_and(|grip| part.capacities.iter().any(|&(capacity, amount)| capacity == grip && amount > 0));
            let hands = body.parts.iter().filter(|part| gripping(part)).count();
            let holding_mount = |slot: Option<EquipSlot>| body.parts.iter().any(|part| gripping(part) && part.slots.iter().any(|mount| slot.map_or_else(|| matches!(self.slots[mount.index()].as_str(), "main-hand" | "off-hand"), |slot| *mount == slot)));
            for &id in &species.abilities {
                let ability = &self.abilities[id.index()];
                require(!self.needs_weapon(&ability.effects, 0), "species ability uses weapon power without a physical source")?;
                require(ability.hands == 0 || hands >= usize::from(ability.hands) && holding_mount(None), "species ability lacks functional grips and a holding mount")?;
            }
            for &id in &species.loadout {
                let equipment = &self.equipment[id.index()];
                if let EquipKind::Weapon(weapon) = &equipment.kind {
                    let stowed = self.slots[equipment.slot.index()] == "belt";
                    require(holding_mount(if stowed { None } else { Some(equipment.slot) }) && hands >= usize::from(weapon.hands.max(1)), "carried weapon lacks functional grips and a holding mount")?;
                }
            }
            for &id in &species.equipment {
                let equipment = &self.equipment[id.index()];
                let (weapon_hands, family) = match &equipment.kind {
                    EquipKind::Weapon(weapon) => (weapon.hands, Some(&self.families[weapon.family.index()])),
                    EquipKind::Armor(_) => (0, None),
                };
                for mount in body.parts.iter().filter(|part| part.slots.contains(&equipment.slot)) {
                    require(weapon_hands == 0 || gripping(mount) && hands >= usize::from(weapon_hands), "natural weapon lacks functional grips at its source mount")?;
                    for &id in equipment.abilities.iter().chain(family.into_iter().flat_map(|family| &family.abilities)) {
                        let demand = self.abilities[id.index()].hands;
                        require(demand == 0 || gripping(mount) && hands >= usize::from(demand), "natural ability lacks functional grips at its source mount")?;
                    }
                }
            }
        }
        Ok(())
    }

    fn needs_weapon(&self, effects: &[Effect], depth: u8) -> bool {
        effects.iter().any(|effect| match effect {
            Effect::Damage(spec) => matches!(spec.power, Power::Weapon) || self.needs_weapon(&spec.on_hit, depth) || self.needs_weapon(&spec.on_contact, depth) || self.needs_weapon(&spec.on_guard, depth) || self.needs_weapon(&spec.on_miss, depth),
            Effect::If { then, otherwise, .. } => self.needs_weapon(then, depth) || self.needs_weapon(otherwise, depth),
            Effect::Repeat { effects, .. } => self.needs_weapon(effects, depth),
            Effect::Trigger { ability } if depth < crate::engine::TRIGGER_DEPTH => self.needs_weapon(&self.abilities[ability.index()].effects, depth + 1),
            _ => false,
        })
    }

    fn contact_effects(&self, effects: &[Effect], tags: &[TagId], tissues: &[TagId], contact: bool) -> Result<(), String> {
        let matches = |part: &PartDef, tags: &[TagId], tissues: &[TagId]| tags.iter().all(|tag| part.tags.contains(tag)) && tissues.iter().all(|tag| part.tissues.contains(tag));
        for effect in effects {
            match effect {
                Effect::Damage(spec) => {
                    let mut local_tags = tags.to_vec(); local_tags.extend(&spec.local_tags);
                    let mut local_tissues = tissues.to_vec(); local_tissues.extend(&spec.local_tissues);
                    if !spec.local_tags.is_empty() || !spec.local_tissues.is_empty() {
                        require(self.bodies.iter().any(|body| body.parts.iter().any(|part| matches(part, &local_tags, &local_tissues))), "damage contact constraints admit no anatomical part")?;
                    }
                    self.contact_effects(&spec.on_hit, &local_tags, &local_tissues, true)?;
                    self.contact_effects(&spec.on_contact, &local_tags, &local_tissues, true)?;
                    self.contact_effects(&spec.on_guard, tags, tissues, false)?;
                    self.contact_effects(&spec.on_miss, &local_tags, &local_tissues, false)?;
                }
                Effect::Wound { wound, part } => {
                    let wound = &self.wounds[wound.index()];
                    require(self.bodies.iter().any(|body| body.parts.iter().any(|candidate| candidate.tags.contains(part) && matches(candidate, tags, tissues) && matches(candidate, &wound.part_tags, &wound.tissues))), "wound has no part admitted by its contact constraints")?;
                }
                Effect::ApplyStatus { scope: StatusScope::Contact, who, .. } => require(contact && *who == Who::Target, "contact status requires a target body-contact follow-up")?,
                Effect::If { then, otherwise, .. } => { self.contact_effects(then, tags, tissues, contact)?; self.contact_effects(otherwise, tags, tissues, contact)?; }
                Effect::Repeat { effects, .. } => self.contact_effects(effects, tags, tissues, contact)?,
                _ => {},
            }
        }
        Ok(())
    }

    fn delivery_effects(&self, effects: &[Effect], delivery: Delivery) -> Result<(), String> {
        for effect in effects {
            let supported = match delivery {
                Delivery::Contact => true,
                Delivery::Projectile { .. } => match effect {
                    Effect::Damage(_) | Effect::ApplyStatus { who: Who::Target, .. } | Effect::Wound { .. } | Effect::Sever { .. } | Effect::Repeat { .. } => true,
                    Effect::Gauge { amount: Quantity::Const(_), who: Who::Target, .. } => true,
                    Effect::If { when, .. } => target_predicate(when),
                    _ => false,
                },
                Delivery::Sustained { .. } => match effect {
                    Effect::Damage(_) | Effect::Gauge { .. } | Effect::If { .. } | Effect::Repeat { .. } => true,
                    Effect::ApplyStatus { status, .. } => {
                        let status = &self.statuses[status.index()];
                        status.periodic.is_empty() && status.triggers.iter().all(|(_, effects)| effects.is_empty())
                    }
                    _ => false,
                },
            };
            require(supported, "delivery contains an unsupported persistent or source-mutating effect")?;
            match effect {
                Effect::Damage(spec) => { self.delivery_effects(&spec.on_hit, delivery)?; self.delivery_effects(&spec.on_contact, delivery)?; self.delivery_effects(&spec.on_guard, delivery)?; self.delivery_effects(&spec.on_miss, delivery)?; }
                Effect::If { then, otherwise, .. } => { self.delivery_effects(then, delivery)?; self.delivery_effects(otherwise, delivery)?; }
                Effect::Repeat { effects, .. } => self.delivery_effects(effects, delivery)?,
                _ => {},
            }
        }
        Ok(())
    }

    fn quantity(&self, quantity: &Quantity) -> Result<(), String> {
        match quantity {
            Quantity::Stat(id) => self.stat(*id),
            Quantity::Gauge(id) | Quantity::GaugeShare(id) => self.gauge(*id),
            Quantity::StatusStacks(id) => self.status(*id),
            Quantity::PartCondition(id) | Quantity::PartIntegrityShare(id) => self.tag_reference(*id),
            Quantity::Capacity(id) => self.capacity(*id),
            Quantity::KnownConfidence(id) => self.fact(*id),
            Quantity::OfActor(inner) => self.quantity(inner),
            Quantity::Count(selector) => self.selector(selector),
            Quantity::Const(_) | Quantity::TicksSince(_) | Quantity::ThreatEta | Quantity::Proficiency
                | Quantity::RetreatThreshold | Quantity::PotionThreshold | Quantity::Threat
                | Quantity::Distance | Quantity::ThreatRead | Quantity::WatchedRead | Quantity::Tide => Ok(()),
        }
    }

    fn predicate(&self, predicate: &Predicate) -> Result<(), String> {
        match predicate {
            Predicate::Cmp(left, _, right) => { self.quantity(left)?; self.quantity(right) }
            Predicate::HasTag(id) | Predicate::Expects(id) => self.tag_reference(*id),
            Predicate::Known(id) | Predicate::Believes(id, _) => self.fact(*id),
            Predicate::Exposed(tag) => { if let Some(tag) = tag { self.tag_reference(*tag)?; } Ok(()) }
            Predicate::AbilityReady(id) => self.ability(*id),
            Predicate::Not(inner) => self.predicate(inner),
            Predicate::And(parts) | Predicate::Or(parts) => { for predicate in parts { self.predicate(predicate)?; } Ok(()) }
            Predicate::True | Predicate::InRange(_) | Predicate::Opening(_) | Predicate::Leads
                | Predicate::AllyShaken | Predicate::AwaitingSwitch | Predicate::SwitchOpening => Ok(()),
        }
    }

    fn selector(&self, selector: &Selector) -> Result<(), String> {
        match selector {
            Selector::Lowest(quantity) | Selector::Highest(quantity) => self.quantity(quantity),
            Selector::Part(tag) => { if let Some(tag) = tag { self.tag_reference(*tag)?; } Ok(()) }
            // Zones belong to a fight setup, rather than to this rule pack.
            Selector::Own | Selector::Ally | Selector::Enemy | Selector::Allies | Selector::Enemies
                | Selector::Nearest | Selector::Row(_) | Selector::Lane(_) | Selector::Cone(_)
                | Selector::Line | Selector::Chain(_) | Selector::Zone(_) => Ok(()),
        }
    }

    fn effects(&self, effects: &[Effect]) -> Result<(), String> {
        for effect in effects {
            match effect {
                Effect::Strain { amount, .. } | Effect::Ease { amount, .. } => require(*amount >= 0 && self.core.stress.is_some(), "strain and ease require nonnegative amounts and a core stress gauge")?,
                Effect::Cover { ticks } => require(*ticks > 0, "cover duration must be positive")?,
                Effect::Damage(spec) => {
                    if let Some(channel) = spec.channel { self.channel(channel)?; }
                    self.tags_reference(&spec.local_tags)?;
                    self.tags_reference(&spec.local_tissues)?;
                    self.effects(&spec.on_hit)?;
                    self.effects(&spec.on_contact)?;
                    self.effects(&spec.on_guard)?;
                }
                Effect::Gauge { gauge, amount, .. } => { self.gauge(*gauge)?; self.quantity(amount)?; }
                Effect::Treat { class, .. } => self.tag_reference(*class)?,
                Effect::ApplyStatus { status, .. } => self.status(*status)?,
                Effect::Protect { status, .. } => self.status(*status)?,
                Effect::RemoveStatus { tag, .. } => self.tag_reference(*tag)?,
                Effect::Wound { wound, part } => { reference(wound.index(), self.wounds.len(), "wound")?; self.tag_reference(*part)?; }
                Effect::Sever { part } => self.tag_reference(*part)?,
                Effect::Summon { species, .. } => reference(species.index(), self.species.len(), "summoned species")?,
                Effect::Reveal { fact, .. } => self.fact(*fact)?,
                Effect::Trigger { ability } => self.ability(*ability)?,
                Effect::If { when, then, otherwise } => { self.predicate(when)?; self.effects(then)?; self.effects(otherwise)?; }
                Effect::Repeat { effects, .. } => self.effects(effects)?,
                Effect::Zone { state, .. } => self.zone_state(*state)?,
                Effect::Draw { equipment } => reference(equipment.index(), self.equipment.len(), "drawn equipment")?,
                Effect::Tell { share } => require((1..=1000).contains(share), "tell confidence share must be within 1..=1000")?,
                Effect::ReportDefeat { share } => require((0..=1000).contains(share) && self.core.defeat.is_some(), "defeat report requires a confidence share within 0..=1000 and a core defeat fact")?,
                Effect::Order { part } => { if let Some(tag) = part { self.tag_reference(*tag)?; } }
                Effect::Stabilize => require(self.core.stabilized.is_some(), "stabilization requires a core stabilized status")?,
                Effect::Switch | Effect::ShiftTime { .. } | Effect::Move { .. } | Effect::Push { .. }
                    | Effect::Pull { .. } | Effect::Leave(_) | Effect::Tempo | Effect::Rearm
                    | Effect::Rouse { .. } | Effect::Swap | Effect::Visor { .. } | Effect::Warn => {},
            }
        }
        Ok(())
    }

    fn tags_reference(&self, tags: &[TagId]) -> Result<(), String> { for &tag in tags { self.tag_reference(tag)?; } Ok(()) }
    fn tag_reference(&self, id: TagId) -> Result<(), String> { reference(id.index(), self.tags.len(), "tag") }
    fn stat(&self, id: StatId) -> Result<(), String> { reference(id.index(), self.stats.len(), "stat") }
    fn attribute(&self, id: AttributeId) -> Result<(), String> { reference(id.index(), self.attributes.len(), "attribute") }
    fn capacity(&self, id: CapacityId) -> Result<(), String> { reference(id.index(), self.capacities.len(), "capacity") }
    fn gauge(&self, id: GaugeId) -> Result<(), String> { reference(id.index(), self.gauges.len(), "gauge") }
    fn channel(&self, id: ChannelId) -> Result<(), String> { reference(id.index(), self.channels.len(), "channel") }
    fn ability(&self, id: AbilityId) -> Result<(), String> { reference(id.index(), self.abilities.len(), "ability") }
    fn status(&self, id: StatusId) -> Result<(), String> { reference(id.index(), self.statuses.len(), "status") }
    fn fact(&self, id: FactKey) -> Result<(), String> { reference(id.index(), self.facts.len(), "fact") }
    fn slot(&self, id: EquipSlot) -> Result<(), String> { reference(id.index(), self.slots.len(), "equipment slot") }
    fn family(&self, id: FamilyId) -> Result<(), String> { reference(id.index(), self.families.len(), "weapon family") }
    fn zone_state(&self, id: u8) -> Result<(), String> { reference(usize::from(id), self.zone_tags.len(), "zone state") }
}

fn target_predicate(predicate: &Predicate) -> bool {
    let quantity = |quantity: &Quantity| matches!(quantity, Quantity::Const(_) | Quantity::Stat(_) | Quantity::Gauge(_) | Quantity::GaugeShare(_) | Quantity::StatusStacks(_) | Quantity::PartCondition(_) | Quantity::PartIntegrityShare(_) | Quantity::Capacity(_));
    match predicate {
        Predicate::True | Predicate::HasTag(_) | Predicate::Exposed(_) => true,
        Predicate::Cmp(left, _, right) => quantity(left) && quantity(right),
        Predicate::Not(inner) => target_predicate(inner),
        Predicate::And(parts) | Predicate::Or(parts) => parts.iter().all(target_predicate),
        _ => false,
    }
}

fn permille_fits(value: i32, share: i32) -> bool {
    // Two signed i32 inputs have a product within the signed i64 domain.
    i32::try_from(a2_base::fixed::mul_div(i64::from(value), i64::from(share), 1000)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> BattlePack {
        BattlePack {
            rules: Rules { upkeep_ticks: 10, recovery_floor: 1, health_bands: 4, rate_min: 1, rate_max: 2000, guild_cover_share: 1000, guild_discipline_strain_share: 1000, ..Default::default() },
            tags: vec!["body".into()],
            stats: vec![StatDef { name: "rate".into(), min: 1, max: 2000, ..Default::default() }],
            stat_order: vec![StatId(0)],
            gauges: vec![GaugeDef { name: "vitality".into(), max_base: 1000, ..Default::default() }],
            abilities: vec![AbilityDef { name: "wait".into(), target: TargetKind::Own, intents: vec![IntentKind::Idle], ..Default::default() }],
            bodies: vec![BodyPlanDef { name: "body".into(), parts: vec![PartDef { name: "body".into(), name_tag: TagId(0), tags: vec![TagId(0)], integrity: 1000, weight: 1, ..Default::default() }], ..Default::default() }],
            doctrines: vec![DoctrineDef { name: "ordinary".into(), ..Default::default() }],
            species: vec![SpeciesDef { name: "person".into(), bulk: 1000, ..Default::default() }],
            ..Default::default()
        }
    }

    #[test]
    fn minimal_runtime_pack_is_valid() { assert_eq!(fixture().validate_runtime(), Ok(())); }

    #[test]
    fn decoded_default_is_not_an_execution_ready_pack() {
        let decoded = BattlePack::from_bytes(&BattlePack::default().to_bytes()).unwrap();
        assert!(decoded.validate_runtime().is_err());
    }

    #[test]
    fn authored_tall_anatomy_and_existing_zero_values_remain_supported() {
        let mut pack = linked_fixture();
        pack.bodies[0].parts[0].height = 3;
        assert_eq!(pack.validate_runtime(), Ok(()), "giant anatomy stands above ordinary attack heights");
        pack.bodies[0].parts[0].height = u8::MAX;
        pack.bodies[0].parts[0].weight = 0;
        pack.statuses[0].max_stacks = 0;
        pack.abilities[0].effects.push(Effect::ApplyStatus { status: StatusId(0), ticks: 0, stacks: 0, who: Who::Target, scope: StatusScope::Body });
        assert_eq!(pack.validate_runtime(), Ok(()), "runtime contact and status rules already define these zero values");
    }

    #[test]
    fn scaled_derived_gauge_does_not_treat_clamp_endpoints_as_attainable_stats() {
        let mut pack = fixture();
        pack.stats.push(StatDef { name: "toughness".into(), base: 100, min: i32::MIN / 4, max: i32::MAX / 4, ..Default::default() });
        pack.stat_order.push(StatId(1));
        pack.gauges[0].max_base = 0;
        pack.gauges[0].max_stat = Some(StatId(1));
        pack.species[0].scales.push((GaugeId(0), 4374));
        assert_eq!(crate::num::pm(100, 4374), 437);
        assert!(!permille_fits(pack.stats[1].max, 4374), "the generic clamp endpoint exceeds this scale's domain");
        assert_eq!(pack.validate_runtime(), Ok(()), "the endpoint is not the stat's authored value");
    }

    #[test]
    fn malformed_references_return_errors_before_indexing() {
        let edits: &[fn(&mut BattlePack)] = &[
            |pack| pack.core.vitality = GaugeId(255),
            |pack| pack.core.rate = StatId(255),
            |pack| pack.core.wait = AbilityId(u16::MAX),
            |pack| pack.core.stabilized = Some(StatusId(u16::MAX)),
            |pack| pack.stat_order[0] = StatId(255),
            |pack| pack.stats[0].terms.push(StatTerm { source: StatSource::Stat(StatId(255)), permille: 1000 }),
            |pack| pack.bodies[0].parts[0].parent = Some(PartId(255)),
            |pack| pack.bodies[0].parts[0].capacities.push((CapacityId(255), 1)),
            |pack| pack.species[0].body = BodyPlanId(u16::MAX),
            |pack| pack.species[0].equipment.push(EquipmentId(u16::MAX)),
            |pack| pack.abilities[0].shape = Selector::Lowest(Quantity::OfActor(Box::new(Quantity::Gauge(GaugeId(255))))),
            |pack| pack.abilities[0].target_requires = Predicate::Not(Box::new(Predicate::AbilityReady(AbilityId(u16::MAX)))),
            |pack| pack.abilities[0].effects.push(Effect::Repeat { times: 1, effects: vec![Effect::If { when: Predicate::True, then: Vec::new(), otherwise: vec![Effect::Trigger { ability: AbilityId(u16::MAX) }] }] }),
            |pack| pack.doctrines[0].rules.push(Rule { when: Predicate::True, ability: AbilityRef::Id(AbilityId(u16::MAX)), target: Selector::Own, aim: None }),
            |pack| pack.spec_nodes.push(SpecNodeDef { name: "bad".into(), levels: 1, tunes: vec![Tune { tag: TagId(u16::MAX), when: Predicate::True, what: Tuned::Power, amount: 1, per_level: false }], ..Default::default() }),
        ];
        for edit in edits {
            let mut pack = fixture();
            edit(&mut pack);
            assert!(pack.validate_runtime().is_err(), "malformed pack must be an error rather than a panic");
        }
    }

    #[test]
    fn dependency_and_anatomy_invariants_are_checked() {
        let mut pack = fixture();
        pack.stats[0].terms.push(StatTerm { source: StatSource::Stat(StatId(0)), permille: 1000 });
        assert!(pack.validate_runtime().unwrap_err().contains("dependency"));
        let mut pack = fixture();
        pack.bodies[0].parts[0].parent = Some(PartId(0));
        assert!(pack.validate_runtime().unwrap_err().contains("cyclic"));
        let mut pack = fixture();
        pack.capacities.push("grip".into());
        pack.bodies[0].capacity_full.push(10);
        assert!(pack.validate_runtime().unwrap_err().contains("totals"));
    }

    #[test]
    fn id_width_and_numeric_preconditions_are_checked() {
        let mut pack = fixture();
        pack.attributes = (0..257).map(|index| index.to_string()).collect();
        assert!(pack.validate_runtime().unwrap_err().contains("ID domain"));
        let mut pack = fixture();
        pack.stats[0].stage_cap = -1;
        assert!(pack.validate_runtime().unwrap_err().contains("stage cap"));
        let mut pack = fixture();
        pack.abilities[0].delivery = Delivery::Sustained { interval_ticks: 0 };
        assert!(pack.validate_runtime().unwrap_err().contains("sustained"));
        let mut pack = fixture();
        pack.abilities[0].effects.push(Effect::Damage(DamageSpec { guard_damage: 0, local_tags: Vec::new(), local_tissues: Vec::new(), on_contact: Vec::new(), on_guard: Vec::new(), on_miss: Vec::new(), power: Power::Fixed(i32::MAX), scale: 1000, channel: None, accuracy: 0, penetration: 0, unavoidable: true, on_hit: Vec::new() }));
        assert!(pack.validate_runtime().unwrap_err().contains("headroom"));
    }

    fn linked_fixture() -> BattlePack {
        let mut pack = fixture();
        pack.attributes.push("strength".into());
        pack.capacities.push("grip".into());
        pack.slots.push("body".into());
        pack.channels.push(ChannelDef { name: "blunt".into(), ..Default::default() });
        pack.facts.push(FactDef { name: "seen".into(), ..Default::default() });
        pack.statuses.push(StatusDef { name: "lasting".into(), max_stacks: 1, ..Default::default() });
        pack.cues.push(CueDef { name: "warning".into() });
        pack.stances.push(StanceDef { name: "plain".into(), ..Default::default() });
        pack.families.push(FamilyDef { name: "unarmed".into(), abilities: vec![AbilityId(0)] });
        pack.zone_tags.push(ZoneTagDef { name: "wet".into(), status: Some(StatusId(0)) });
        pack.bodies[0].capacity_full.push(1);
        pack.bodies[0].parts[0].capacities.push((CapacityId(0), 1));
        pack.bodies[0].parts[0].slots.push(EquipSlot(0));
        pack.species[0].attributes.push(1);
        pack.equipment.push(EquipmentDef { name: "armor".into(), slot: EquipSlot(0), kind: EquipKind::Armor(ArmorDef::default()), integrity: 100, encumbrance: 0, abilities: Vec::new(), modifiers: Vec::new(), tags: Vec::new(), natural: false, mirrors: None });
        pack.species[0].loadout.push(EquipmentId(0));
        pack.work.push(crate::work::Profile {
            name: "work".into(), kind: crate::work::Kind::Cooking, title: "work".into(), worker: SpeciesId(0), challenge: SpeciesId(0),
            phases: (0..3).map(|index| crate::work::Phase { name: index.to_string(), ability: AbilityId(0), response: AbilityId(0), cue: CueId(0), mishap: StatusId(0) }).collect(),
            quality: GaugeId(0), grades: vec![0, 1, 2, 3], finish_ticks: 1, read_attribute: AttributeId(0), read_base: 0, read_skill: 0, trained_at: 0, recipes: Vec::new(), fish: None, default: false, game: Vec::new(),
        });
        pack.bridge = Some(BridgeDef {
            player_species: SpeciesId(0), player_doctrine: DoctrineId(0), attributes: vec![(AttributeId(0), 1, 0)], proficiency: 0, searching: None, untried: None,
            use_gain: 0, flee_share: 0, fatigue_stamina: 0, wear: 0, stress_fade: 0, untreated_heal: 0, convalesce: 0, convalesce_stress: 0,
            stress_shaken: 0, shaken_retreat: 0, repair_base: 0, repair_skill: 0, repair_npc: 0, loot_claim: 0, retained_fights: 0, retain: RetainWeights::default(),
            bosses: vec![BossBridge { mirrors: "boss".into(), species: SpeciesId(0), sentinel: Some(SpeciesId(0)), phases: vec![BossPhase { below: 1000, doctrine: DoctrineId(0), ..Default::default() }], patterns: vec![("pattern".into(), TagId(0))], drops: vec![(TagId(0), "item".into())] }],
        });
        pack
    }

    #[test]
    fn work_bridge_and_cross_table_ids_are_checked_before_access() {
        assert_eq!(linked_fixture().validate_runtime(), Ok(()));
        let edits: &[fn(&mut BattlePack)] = &[
            |pack| pack.gauges[0].max_stat = Some(StatId(255)),
            |pack| pack.statuses[0].impairs.push((CapacityId(255), 1000)),
            |pack| pack.facts[0].contradicts = Some(FactKey(u16::MAX)),
            |pack| pack.equipment[0].slot = EquipSlot(255),
            |pack| pack.equipment[0].kind = EquipKind::Weapon(WeaponDef { family: FamilyId(255), ..Default::default() }),
            |pack| pack.equipment[0].kind = EquipKind::Armor(ArmorDef { protection: vec![(ChannelId(255), 1)], ..Default::default() }),
            |pack| pack.zone_tags[0].status = Some(StatusId(u16::MAX)),
            |pack| pack.reactions.push(EnvReactionDef { state: 255, channel: ChannelId(0), becomes: None, effects: Vec::new() }),
            |pack| pack.abilities[0].effects.push(Effect::Gauge { gauge: GaugeId(0), amount: Quantity::Count(Box::new(Selector::Highest(Quantity::KnownConfidence(FactKey(u16::MAX))))), share: false, who: Who::Target }),
            |pack| pack.work[0].worker = SpeciesId(u16::MAX),
            |pack| pack.work[0].phases[0].mishap = StatusId(u16::MAX),
            |pack| pack.work[0].phases[0].cue = CueId(u16::MAX),
            |pack| pack.work[0].read_attribute = AttributeId(255),
            |pack| pack.bridge.as_mut().unwrap().player_species = SpeciesId(u16::MAX),
            |pack| pack.bridge.as_mut().unwrap().bosses[0].species = SpeciesId(u16::MAX),
            |pack| pack.bridge.as_mut().unwrap().bosses[0].sentinel = Some(SpeciesId(u16::MAX)),
            |pack| pack.bridge.as_mut().unwrap().bosses[0].phases[0].draw = Some(EquipmentId(u16::MAX)),
            |pack| pack.bridge.as_mut().unwrap().bosses[0].phases[0].status = Some(StatusId(u16::MAX)),
            |pack| pack.bridge.as_mut().unwrap().bosses[0].patterns[0].1 = TagId(u16::MAX),
            |pack| pack.bridge.as_mut().unwrap().bosses[0].drops[0].0 = TagId(u16::MAX),
        ];
        for edit in edits {
            let mut pack = linked_fixture();
            edit(&mut pack);
            assert!(pack.validate_runtime().is_err(), "malformed linked pack must return an error rather than panic");
        }
    }

    #[test]
    fn boss_phase_ground_requires_a_core_binding() {
        let mut pack=linked_fixture();
        pack.bridge.as_mut().unwrap().bosses[0].phases[0].ground=Some(crate::tempo::Ground::Soft);
        assert!(pack.validate_runtime().unwrap_err().contains("boss phase ground needs a core binding"));
    }

    #[test]
    fn source_lifecycle_and_delivery_constraints_are_checked() {
        let mut pack = linked_fixture();
        pack.bodies[0].parts[0].source = Some(1);
        assert!(pack.validate_runtime().unwrap_err().contains("source mount"));
        let mut pack = linked_fixture();
        pack.abilities[0].delivery = Delivery::Projectile { travel_ticks: 1 };
        pack.abilities[0].effects.push(Effect::Draw { equipment: EquipmentId(0) });
        assert!(pack.validate_runtime().unwrap_err().contains("unsupported"));
        let mut pack = linked_fixture();
        pack.abilities[0].effects.push(Effect::ApplyStatus { status: StatusId(0), ticks: 1, stacks: 1, who: Who::Target, scope: StatusScope::Contact });
        assert!(pack.validate_runtime().unwrap_err().contains("body-contact"));
        let mut pack = linked_fixture();
        pack.abilities[0].effects.push(Effect::Repeat { times: 1, effects: vec![Effect::Strain { amount: 1, who: Who::Target }] });
        assert!(pack.validate_runtime().unwrap_err().contains("core stress"));
    }
}
