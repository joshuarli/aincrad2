//! Native receipt contracts shared by pack validation and the simulation recorder.
//! Lifecycle groups retain distinct historical participants; the primary actor is
//! separate, leaving at most 65,534 others in the full unsigned 16-bit roster.

#[macro_export]
macro_rules! native_chronicles {
    ($callback:ident) => {
        $callback! {
            EncounterDisagreed("encounter-disagreed", true, None) {
                member: PlayerId => actor("member", Person, false, 0),
                leader: PlayerId => actor("leader", Person, false, 0),
                monster: MonsterId => value("monster", Monster, false, 0),
                declined: i32 => second("declined", Number, false, 0),
            }
            NamedFind("named-find", true, None) {
                finder: PlayerId => actor("finder", Person, false, 0),
                ingredient_kind: ItemKindId => value("ingredient_kind", ItemKind, false, 0),
            }
            LookAlikeTaken("look-alike-taken", true, None) {
                finder: PlayerId => actor("finder", Person, false, 0),
                ingredient_kind: ItemKindId => value("ingredient_kind", ItemKind, false, 0),
            }
            LookAlikeSpotted("look-alike-spotted", true, None) {
                finder: PlayerId => actor("finder", Person, false, 0),
                ingredient_kind: ItemKindId => value("ingredient_kind", ItemKind, false, 0),
            }
            TreatTaken("treat-taken", true, None) {
                giver: PlayerId => actor("giver", Person, false, 0),
                monster: MonsterId => second("monster", Monster, false, 0),
                ingredient_kind: ItemKindId => value("ingredient_kind", ItemKind, false, 0),
            }
            TreatWasted("treat-wasted", true, None) {
                giver: PlayerId => actor("giver", Person, false, 0),
                monster: MonsterId => second("monster", Monster, false, 0),
                ingredient_kind: ItemKindId => value("ingredient_kind", ItemKind, false, 0),
            }
            CreatureDrivenOff("creature-driven-off", true, None) {
                giver: PlayerId => actor("giver", Person, false, 0),
                monster: MonsterId => second("monster", Monster, false, 0),
                ingredient_kind: ItemKindId => value("ingredient_kind", ItemKind, false, 0),
            }
            CreatureEnraged("creature-enraged", true, None) {
                giver: PlayerId => actor("giver", Person, false, 0),
                monster: MonsterId => second("monster", Monster, false, 0),
                ingredient_kind: ItemKindId => value("ingredient_kind", ItemKind, false, 0),
            }
            Picnic("picnic", true, None) {
                host: PlayerId => actor("host", Person, false, 0),
                companion: PlayerId => actor("companion", Person, false, 0),
                moment: MomentId => value("moment", Moment, false, 0),
                food: ItemKindId => second("food", ItemKind, false, 0),
            }
            PicnicSpoiled("picnic-spoiled", true, None) {
                host: PlayerId => actor("host", Person, false, 0),
                companion: PlayerId => actor("companion", Person, false, 0),
                moment: MomentId => value("moment", Moment, false, 0),
                food: ItemKindId => second("food", ItemKind, false, 0),
            }
            GiftWelcomed("gift-welcomed", true, None) {
                giver: PlayerId => actor("giver", Person, false, 0),
                recipient: PlayerId => actor("recipient", Person, false, 0),
                gift: ItemKindId => value("gift", ItemKind, false, 0),
                keepsake: Option<ItemId> => item_optional("keepsake", Item, true, 0),
                grade: Option<i32> => second_optional("grade", Number, true, 0),
            }
            GiftSlighted("gift-slighted", true, None) {
                giver: PlayerId => actor("giver", Person, false, 0),
                recipient: PlayerId => actor("recipient", Person, false, 0),
                gift: ItemKindId => value("gift", ItemKind, false, 0),
                keepsake: Option<ItemId> => item_optional("keepsake", Item, true, 0),
                grade: Option<i32> => second_optional("grade", Number, true, 0),
            }
            MomentFound("moment-found", true, None) {
                finder: PlayerId => actor("finder", Person, false, 0),
                eased: i32 => second("eased", Number, false, 0),
                moment: MomentId => value("moment", Moment, false, 0),
                keepsake: Option<ItemId> => item_optional("keepsake", Item, true, 0),
            }
            MomentEcho("moment-echo", true, None) {
                finder: PlayerId => actor("finder", Person, false, 0),
                eased: i32 => second("eased", Number, false, 0),
                moment: MomentId => value("moment", Moment, false, 0),
            }
            MomentShared("moment-shared", true, None) {
                finder: PlayerId => actor("finder", Person, false, 0),
                companion: PlayerId => actor("companion", Person, false, 0),
                moment: MomentId => value("moment", Moment, false, 0),
            }
            MomentNamed("moment-named", true, None) {
                finder: PlayerId => actor("finder", Person, false, 0),
                moment: MomentId => value("moment", Moment, false, 0),
            }
            KeepsakeGiven("keepsake-given", true, None) {
                giver: PlayerId => actor("giver", Person, false, 0),
                recipient: PlayerId => actor("recipient", Person, false, 0),
                keepsake: ItemId => item("keepsake", Item, false, 0),
                moment: MomentId => value("moment", Moment, false, 0),
            }
            WayEarned("way-earned", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
                way: TraitId => value("way", Trait, false, 0),
                level: i32 => second("level", Number, false, 0),
            }
            WayLost("way-lost", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
                way: TraitId => value("way", Trait, false, 0),
                level: i32 => second("level", Number, false, 0),
            }
            GroupDissolved("group-dissolved", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                company: GroupId => value("company", Group, false, 0),
            }
            GroupLootChanged("group-loot-changed", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                company: GroupId => value("company", Group, false, 0),
                policy: i32 => second("policy", Number, false, 0),
            }
            GroupLootCarried("group-loot-carried", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                piece: ItemId => item("piece", Item, false, 0),
                company: GroupId => value("company", Group, false, 0),
            }
            GuildConstitutionChanged("guild-constitution-changed", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildGrievance("guild-grievance", true, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildBountyPosted("guild-bounty-posted", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildRegistered("guild-registered", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildLevelRaised("guild-level-raised", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildLevelLost("guild-level-lost", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildAppointed("guild-appointed", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildPolicySet("guild-policy-set", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildHallLeased("guild-hall-leased", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildFactPooled("guild-fact-pooled", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildPoolConsulted("guild-pool-consulted", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildPoolFactRemoved("guild-pool-fact-removed", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                contributor: Option<PlayerId> => actor_optional("contributor", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                what: FactKey => fact("what", Fact, false, 0),
                claim: i32 => second("claim", Number, false, 0),
            }
            GuildSuccessorNamed("guild-successor-named", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildSucceeded("guild-succeeded", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildWorkBuilt("guild-work-built", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildWorkDark("guild-work-dark", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildWorkLit("guild-work-lit", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildStandardChosen("guild-standard-chosen", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildSquadFormed("guild-squad-formed", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildAimSet("guild-aim-set", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildOrderGiven("guild-order-given", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildStandardUsed("guild-standard-used", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildStandingReviewed("guild-standing-reviewed", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildMeetingCalled("guild-meeting-called", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildVoteCast("guild-vote-cast", true, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildLeaderDeposed("guild-leader-deposed", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildSchismFounded("guild-schism-founded", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildPlotBacked("guild-plot-backed", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildPactMade("guild-pact-made", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildFeudDeclared("guild-feud-declared", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildStanceEnded("guild-stance-ended", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildMerger("guild-merger", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildMemberCastOut("guild-member-cast-out", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildSheltered("guild-sheltered", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildRed("guild-red", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildBetrayed("guild-betrayed", true, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            GuildPlotSounded("guild-plot-sounded", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                other: Option<PlayerId> => actor_optional("other", Person, true, 0),
                company: GroupId => value("company", Group, false, 0),
                detail: i32 => second("detail", Number, false, 0),
            }
            BandFounded("band-founded", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                promise: Option<CommitmentId> => commitment_optional("promise", Commitment, true, 0),
                company: GroupId => value("company", Group, false, 0),
            }
            GroupJoined("group-joined", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                promise: Option<CommitmentId> => commitment_optional("promise", Commitment, true, 0),
                company: GroupId => value("company", Group, false, 0),
            }
            GroupLeft("group-left", true, None) {
                member: PlayerId => actor("member", Person, false, 0),
                promise: Option<CommitmentId> => commitment_optional("promise", Commitment, true, 0),
                company: GroupId => value("company", Group, false, 0),
                reason: i32 => second("reason", Number, false, 0),
            }
            GroupDues("group-dues", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                promise: Option<CommitmentId> => commitment_optional("promise", Commitment, true, 0),
                company: GroupId => value("company", Group, false, 0),
                amount: i32 => second("amount", Number, false, 0),
            }
            GroupDuesBroken("group-dues-broken", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                promise: Option<CommitmentId> => commitment_optional("promise", Commitment, true, 0),
                company: GroupId => value("company", Group, false, 0),
                amount: i32 => second("amount", Number, false, 0),
            }
            GroupPolicyChanged("group-policy-changed", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                promise: Option<CommitmentId> => commitment_optional("promise", Commitment, true, 0),
                company: GroupId => value("company", Group, false, 0),
                amount: i32 => second("amount", Number, false, 0),
            }
            PurseGiven("purse-given", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                promise: Option<CommitmentId> => commitment_optional("promise", Commitment, true, 0),
                company: GroupId => value("company", Group, false, 0),
                amount: i32 => second("amount", Number, false, 0),
            }
            PursePaid("purse-paid", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                recipient: PlayerId => actor("recipient", Person, false, 0),
                promise: Option<CommitmentId> => commitment_optional("promise", Commitment, true, 0),
                company: GroupId => value("company", Group, false, 0),
                amount: i32 => second("amount", Number, false, 0),
            }
            GroupStored("group-stored", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                promise: Option<CommitmentId> => commitment_optional("promise", Commitment, true, 0),
                company: GroupId => value("company", Group, false, 0),
            }
            GroupTaken("group-taken", false, None) {
                member: PlayerId => actor("member", Person, false, 0),
                promise: Option<CommitmentId> => commitment_optional("promise", Commitment, true, 0),
                company: GroupId => value("company", Group, false, 0),
            }
            FightFought("fight-fought", true, None) {
                members: FixedVec<PlayerId,48> => actors("members", Person, false, 48),
            }
            FightComeback("fight-comeback", true, None) {
                who: FixedVec<PlayerId,48> => actors("who", Person, false, 48),
            }
            FightCollapse("fight-collapse", true, None) {
                leader: PlayerId => actor("leader", Person, false, 0),
                companions: FixedVec<PlayerId,48> => actors("companions", Person, false, 48),
            }
            FightRout("fight-rout", true, None) {
                who: FixedVec<PlayerId,48> => actors("who", Person, false, 48),
            }
            SlippedPast("slipped-past", false, None) {
                who: FixedVec<PlayerId,48> => actors("who", Person, false, 48),
                monster: MonsterId => value("monster", Monster, false, 0),
            }
            TurnedFight("turned-fight", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
            }
            Heartened("heartened", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
                companion: PlayerId => actor("companion", Person, false, 0),
            }
            LostHeartFirst("lost-heart-first", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
            }
            TurnBackAsked("turn-back-asked", false, None) {
                who: PlayerId => actor("who", Person, false, 0),
                leader: PlayerId => actor("leader", Person, false, 0),
                level: i32 => value("level", Number, false, 0),
            }
            LevelReached("level-reached", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
                value: i32 => value("value", Number, false, 0),
            }
            NerveRecovered("nerve-recovered", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
                entry: NerveEntryId => value("entry", NerveEntry, false, 0),
            }
            Broke("broke", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
                entry: NerveEntryId => value("entry", NerveEntry, false, 0),
                strain: StressCauseId => second("strain", StressCause, false, 0),
            }
            Held("held", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
                entry: NerveEntryId => value("entry", NerveEntry, false, 0),
                strain: StressCauseId => second("strain", StressCause, false, 0),
            }
            Confided("confided", false, None) {
                who: PlayerId => actor("who", Person, false, 0),
                other: PlayerId => actor("other", Person, false, 0),
                value: i32 => value("value", Number, false, 0),
            }
            TurnedBack("turned-back", false, None) {
                who: PlayerId => actor("who", Person, false, 0),
                other: PlayerId => actor("other", Person, false, 0),
                value: i32 => value("value", Number, false, 0),
            }
            PushedOn("pushed-on", false, None) {
                who: PlayerId => actor("who", Person, false, 0),
                other: PlayerId => actor("other", Person, false, 0),
                value: i32 => value("value", Number, false, 0),
            }
            WakeKept("wake-kept", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
                other: PlayerId => actor("other", Person, false, 0),
                value: i32 => value("value", Number, false, 0),
            }
            NerveEased("nerve-eased", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
                value: i32 => value("value", Number, false, 0),
                source: Option<StressCauseId> => second_optional("source", StressCause, true, 0),
            }
            NerveStrained("nerve-strained", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
                value: i32 => value("value", Number, false, 0),
                source: StressCauseId => second("source", StressCause, false, 0),
            }
            FloorReached("floor-reached", false, None) {
                pioneer: PlayerId => actor("pioneer", Person, false, 0),
                companions: FixedVec<PlayerId,47> => actors("companions", Person, false, 47),
                floor: i32 => value("floor", Number, false, 0),
            }
            ExpeditionEnded("expedition-ended", false, None) {
                leader: PlayerId => actor("leader", Person, false, 0),
                members: FixedVec<PlayerId,63> => actors("members", Person, false, 63),
                expedition: ExpeditionId => value("expedition", Expedition, false, 0),
            }
            TrapSpotted("trap-spotted", false, None) {
                spotters: FixedVec<PlayerId,64> => actors("spotters", Person, false, 64),
                trap: TrapId => value("trap", Trap, false, 0),
            }
            TrapDisarmed("trap-disarmed", false, None) {
                disarmer: PlayerId => actor("disarmer", Person, false, 0),
                trap: TrapId => value("trap", Trap, false, 0),
            }
            TrapSprung("trap-sprung", false, None) {
                victim: PlayerId => actor("victim", Person, false, 0),
                trap: TrapId => value("trap", Trap, false, 0),
            }
            RoomFound("room-found", false, None) {
                discoverers: FixedVec<PlayerId,64> => actors("discoverers", Person, false, 64),
                room: RoomId => value("room", HiddenRoom, false, 0),
            }
            RoomRested("room-rested", false, None) {
                resters: FixedVec<PlayerId,64> => actors("resters", Person, false, 64),
                room: RoomId => value("room", HiddenRoom, false, 0),
            }
            ChanceStranger("chance-stranger", false, None) {
                travelers: FixedVec<PlayerId,64> => actors("travelers", Person, false, 64),
                reward: i32 => value("reward", Number, false, 0),
            }
            ChanceCollapse("chance-collapse", false, None) {
                diggers: FixedVec<PlayerId,64> => actors("diggers", Person, false, 64),
                fatigue: i32 => value("fatigue", Number, false, 0),
            }
            ChanceSpring("chance-spring", false, None) {
                drinkers: FixedVec<PlayerId,64> => actors("drinkers", Person, false, 64),
                healing: i32 => value("healing", Number, false, 0),
            }
            ChanceCache("chance-cache", false, None) {
                finders: FixedVec<PlayerId,64> => actors("finders", Person, false, 64),
                col: i32 => value("col", Number, false, 0),
            }
            ChanceMeeting("chance-meeting", false, None) {
                traveler: PlayerId => actor("traveler", Person, false, 0),
                stranger: PlayerId => actor("stranger", Person, false, 0),
                facts_told: i32 => value("facts-told", Number, false, 0),
            }
            MedicSaved("medic-saved", false, None) {
                medic: PlayerId => actor("medic", Person, false, 0),
                patient: PlayerId => actor("patient", Person, false, 0),
            }
            BledOut("bled-out", false, None) {
                deceased: PlayerId => actor("deceased", Person, false, 0),
                heirs_present: i32 => value("heirs-present", Number, false, 0),
            }
            BleedingStopped("bleeding-stopped", true, None) {
                patient: PlayerId => actor("patient", Person, false, 0),
                quality: i32 => value("quality", Number, false, 0),
            }
            BleedingStoppedBy("bleeding-stopped-by", true, None) {
                healer: PlayerId => actor("healer", Person, false, 0),
                patient: PlayerId => actor("patient", Person, false, 0),
                quality: i32 => value("quality", Number, false, 0),
            }
            HealerVisited("healer-visited", false, None) {
                patient: PlayerId => actor("patient", Person, false, 0),
                fee: i32 => value("fee", Number, false, 0),
            }
            DiedOfInfection("died-of-infection", false, None) {
                deceased: PlayerId => actor("deceased", Person, false, 0),
                heirs_present: i32 => value("heirs-present", Number, false, 0),
            }
            Forage("forage", false, None) {
                foragers: FixedVec<PlayerId,64> => actors("foragers", Person, false, 64),
                gathered: i32 => value("gathered", Number, false, 0),
            }
            ForageFound("forage-found", false, None) {
                finder: PlayerId => actor("finder", Person, false, 0),
                origin: LocationId => value("origin", Location, false, 0),
            }
            Stalk("stalk", false, None) {
                stalkers: FixedVec<PlayerId,64> => actors("stalkers", Person, false, 64),
                taken: i32 => value("taken", Number, false, 0),
            }
            InfectionCured("infection-cured", false, None) {
                patient: PlayerId => actor("patient", Person, false, 0),
                stage: i32 => value("stage", Number, false, 0),
            }
            InfectionCuredBy("infection-cured-by", false, None) {
                healer: PlayerId => actor("healer", Person, false, 0),
                patient: PlayerId => actor("patient", Person, false, 0),
                stage: i32 => value("stage", Number, false, 0),
            }
            InfectionWorsened("infection-worsened", false, None) {
                patient: PlayerId => actor("patient", Person, false, 0),
                stage: i32 => value("stage", Number, false, 0),
            }
            LimbLostToRot("limb-lost-to-rot", false, None) {
                patient: PlayerId => actor("patient", Person, false, 0),
                injury_encoding: i32 => value("injury-encoding", Number, false, 0),
            }
            LimbTaken("limb-taken", false, None) {
                patient: PlayerId => actor("patient", Person, false, 0),
                injury_encoding: i32 => value("injury-encoding", Number, false, 0),
            }
            LimbTakenBy("limb-taken-by", false, None) {
                healer: PlayerId => actor("healer", Person, false, 0),
                patient: PlayerId => actor("patient", Person, false, 0),
                injury_encoding: i32 => value("injury-encoding", Number, false, 0),
            }
            PracticeClosed("practice-closed", false, None) {
                healer: PlayerId => actor("healer", Person, false, 0),
            }
            PracticeOpened("practice-opened", false, None) {
                healer: PlayerId => actor("healer", Person, false, 0),
                aid_level: i32 => value("aid-level", Number, false, 0),
            }
            PatientSeen("patient-seen", false, None) {
                healer: PlayerId => actor("healer", Person, false, 0),
                patient: PlayerId => actor("patient", Person, false, 0),
                fee: i32 => value("fee", Number, false, 0),
            }
            TendedSelf("tended-self", false, None) {
                patient: PlayerId => actor("patient", Person, false, 0),
                wounds_treated: i32 => value("wounds-treated", Number, false, 0),
            }
            WoundInfected("wound-infected", false, None) {
                patient: PlayerId => actor("patient", Person, false, 0),
                injury_encoding: i32 => value("injury-encoding", Number, false, 0),
            }
            RemedySaved("remedy-saved", false, None) {
                user: PlayerId => actor("user", Person, false, 0),
                remedy_kind: ItemKindId => value("remedy-kind", ItemKind, false, 0),
            }
            RemedyRanOut("remedy-ran-out", false, None) {
                user: PlayerId => actor("user", Person, false, 0),
                remedy_kind: ItemKindId => value("remedy-kind", ItemKind, false, 0),
            }
            ToolTurnedFight("tool-turned-fight", false, None) {
                user: PlayerId => actor("user", Person, false, 0),
                tool_kind: ItemKindId => value("tool-kind", ItemKind, false, 0),
            }
            LeftBehind("left-behind", false, None) {
                finder: PlayerId => actor("finder", Person, false, 0),
                left_kind: ItemKindId => value("left-kind", ItemKind, false, 0),
            }
            PackFull("pack-full", false, None) {
                carrier: PlayerId => actor("carrier", Person, false, 0),
            }
            Abandoned("abandoned", true, None) {
                abandoned: PlayerId => actor("abandoned", Person, false, 0),
                deserter: PlayerId => actor("deserter", Person, false, 0),
                opponent: Combatant => value("opponent", Combatant, false, 0),
            }
            BookBought("book-bought", false, None) {
                buyer: PlayerId => actor("buyer", Person, false, 0),
                book: ItemId => item("book", Item, false, 0),
            }
            BookCopied("book-copied", false, None) {
                copyist: PlayerId => actor("copyist", Person, false, 0),
                copy: ItemId => item("copy", Item, false, 0),
            }
            BookFound("book-found", false, None) {
                finder: PlayerId => actor("finder", Person, false, 0),
                book: ItemId => item("book", Item, false, 0),
                recovered: i32 => value("recovered", Number, false, 0),
            }
            BookLent("book-lent", true, None) {
                lender: PlayerId => actor("lender", Person, false, 0),
                borrower: PlayerId => actor("borrower", Person, false, 0),
                book: ItemId => item("book", Item, false, 0),
                loan: CommitmentId => commitment("loan", Commitment, false, 0),
            }
            BookLost("book-lost", false, None) {
                owner: PlayerId => actor("owner", Person, false, 0),
                book: ItemId => item("book", Item, false, 0),
            }
            BookRead("book-read", false, None) {
                reader: PlayerId => actor("reader", Person, false, 0),
                book: ItemId => item("book", Item, false, 0),
                lessons_learned: i32 => value("lessons-learned", Number, false, 0),
            }
            BookReturned("book-returned", true, None) {
                borrower: PlayerId => actor("borrower", Person, false, 0),
                lender: PlayerId => actor("lender", Person, false, 0),
                book: ItemId => item("book", Item, false, 0),
                loan: CommitmentId => commitment("loan", Commitment, false, 0),
            }
            BookSold("book-sold", true, None) {
                seller: PlayerId => actor("seller", Person, false, 0),
                buyer: PlayerId => actor("buyer", Person, false, 0),
                book: ItemId => item("book", Item, false, 0),
                sale: CommitmentId => commitment("sale", Commitment, false, 0),
                price: i32 => value("price", Number, false, 0),
            }
            BossAttempt("boss-attempt", true, Some("raiders")) {
                raiders: FixedVec<PlayerId,48> => actors("raiders", Person, false, 48),
                boss: BossId => value("boss", Boss, false, 0),
            }
            BossCleared("boss-cleared", true, Some("leader")) {
                leader: PlayerId => actor("leader", Person, false, 0),
                raiders: FixedVec<PlayerId,47> => actors("raiders", Person, true, 47),
                boss: BossId => value("boss", Boss, false, 0),
            }
            BossRetreat("boss-retreat", true, Some("raiders")) {
                raiders: FixedVec<PlayerId,48> => actors("raiders", Person, false, 48),
                boss: BossId => value("boss", Boss, false, 0),
            }
            BossSurprise("boss-surprise", true, None) {
                raiders: FixedVec<PlayerId,48> => actors("raiders", Person, false, 48),
                phase: i32 => value("phase", Number, false, 0),
                plan: Option<FactKey> => fact_optional("plan", Fact, true, 0),
                confidence: Option<i32> => second_optional("confidence", Number, true, 0),
            }
            Buy("buy", true, Some("buyer")) {
                buyer: PlayerId => actor("buyer", Person, false, 0),
                purchase: Option<ItemId> => item_optional("purchase", Item, true, 0),
                price: i32 => value("price", Number, false, 0),
            }
            CareerChange("career-change", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
                career: CareerId => value("career", Career, false, 0),
            }
            ChestEmpty("chest-empty", false, None) {
                finder: PlayerId => actor("finder", Person, false, 0),
                chest: ChestId => value("chest", Chest, false, 0),
            }
            ChestOpened("chest-opened", false, None) {
                opener: PlayerId => actor("opener", Person, false, 0),
                find: Option<ItemId> => item_optional("find", Item, true, 0),
                chest: ChestId => value("chest", Chest, false, 0),
            }
            ClearMissed("clear-missed", false, None) {
                absentee: PlayerId => actor("absentee", Person, false, 0),
                boss: BossId => value("boss", Boss, false, 0),
            }
            CommitmentBroken("commitment-broken", true, None) {
                breaker: PlayerId => actor("breaker", Person, false, 0),
                wronged: Vec<PlayerId> => actors("wronged", Person, false, 65534),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
            }
            CommitmentKept("commitment-kept", true, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
                beneficiaries: Vec<PlayerId> => actors("beneficiaries", Person, false, 65534),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
            }
            CommitmentProposed("commitment-proposed", true, Some("proposer")) {
                proposer: PlayerId => actor("proposer", Person, false, 0),
                recipient: PlayerId => actor("recipient", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
                expected_answer: Option<i32> => second_optional("expected-answer", Number, true, 0),
            }
            CommitmentRefused("commitment-refused", true, Some("refuser")) {
                refuser: PlayerId => actor("refuser", Person, false, 0),
                proposer: PlayerId => actor("proposer", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
                ground: Option<LocationId> => second_optional("refused-ground", Location, true, 0),
            }
            CommitmentVoid("commitment-void", true, None) {
                promiser: PlayerId => actor("promiser", Person, false, 0),
                participants: Vec<PlayerId> => actors("participants", Person, false, 65534),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
            }
            CommitmentWithdrawn("commitment-withdrawn", true, None) {
                withdrawer: PlayerId => actor("withdrawer", Person, false, 0),
                participants: Vec<PlayerId> => actors("participants", Person, false, 65534),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
            }
            Convalesced("convalesced", false, None) {
                patient: PlayerId => actor("patient", Person, false, 0),
                stress_eased: i32 => value("stress-eased", Number, false, 0),
            }
            Conversation("conversation", true, None) {
                speaker: PlayerId => actor("speaker", Person, false, 0),
                partner: PlayerId => actor("partner", Person, false, 0),
            }
            Death("death", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
                cause: DeathCause => value("cause", DeathCause, false, 0),
                danger: Option<FactKey> => fact_optional("danger", Fact, true, 0),
                believed_danger: Option<i32> => second_optional("believed-danger", Number, true, 0),
            }
            Fortune("fortune", false, None) {
                who: PlayerId => actor("who", Person, false, 0),
                turn: FortuneKindId => value("turn", Fortune, false, 0),
                lean: i32 => second("lean", Number, false, 0),
            }
            Discovery("discovery", true, Some("explorer")) {
                explorer: PlayerId => actor("explorer", Person, false, 0),
            }
            Explore("explore", true, Some("explorers")) {
                explorers: FixedVec<PlayerId,48> => actors("explorers", Person, false, 48),
            }
            FactLearned("fact-learned", true, None) {
                learner: PlayerId => actor("learner", Person, false, 0),
                what: FactKey => fact("what", Fact, false, 0),
                value: i32 => value("value", Number, false, 0),
                hops: i32 => second("hops", Number, false, 0),
            }
            FactSold("fact-sold", true, None) {
                seller: PlayerId => actor("seller", Person, false, 0),
                buyer: PlayerId => actor("buyer", Person, false, 0),
                sale: CommitmentId => commitment("sale", Commitment, false, 0),
                what: FactKey => fact("what", Fact, false, 0),
                price: i32 => value("price", Number, false, 0),
            }
            FairTrade("fair-trade", true, None) {
                proposer: PlayerId => actor("proposer", Person, false, 0),
                recipient: PlayerId => actor("recipient", Person, false, 0),
                trade: CommitmentId => commitment("trade", Commitment, false, 0),
                payment: i32 => value("payment", Number, false, 0),
            }
            Flight("flight", true, Some("fugitive")) {
                fugitive: PlayerId => actor("fugitive", Person, false, 0),
                opponent: Combatant => value("opponent", Combatant, false, 0),
            }
            FriendAdded("friend-added", false, None) {
                befriender: PlayerId => actor("befriender", Person, false, 0),
                friend: PlayerId => actor("friend", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
            }
            FriendlyFire("friendly-fire", true, None) {
                victim: PlayerId => actor("victim", Person, false, 0),
                striker: PlayerId => actor("striker", Person, false, 0),
            }
            GoalAbandoned("goal-abandoned", true, None) {
                seeker: PlayerId => actor("seeker", Person, false, 0),
                goal: GoalKindId => value("goal", Goal, false, 0),
            }
            GoalAchieved("goal-achieved", true, None) {
                seeker: PlayerId => actor("seeker", Person, false, 0),
                goal: GoalKindId => value("goal", Goal, false, 0),
            }
            GoalAdopted("goal-adopted", true, None) {
                seeker: PlayerId => actor("seeker", Person, false, 0),
                goal: GoalKindId => value("goal", Goal, false, 0),
            }
            GuideCopied("guide-copied", true, Some("copyist")) {
                copyist: PlayerId => actor("copyist", Person, false, 0),
                copy: ItemId => item("copy", Item, false, 0),
            }
            GuideRead("guide-read", true, Some("reader")) {
                reader: PlayerId => actor("reader", Person, false, 0),
                guide: ItemId => item("guide", Item, false, 0),
            }
            GuideSold("guide-sold", true, None) {
                seller: PlayerId => actor("seller", Person, false, 0),
                buyer: PlayerId => actor("buyer", Person, false, 0),
                guide: ItemId => item("guide", Item, false, 0),
                sale: CommitmentId => commitment("sale", Commitment, false, 0),
                price: i32 => value("price", Number, false, 0),
            }
            GuideWritten("guide-written", true, Some("author")) {
                author: PlayerId => actor("author", Person, false, 0),
                guide: ItemId => item("guide", Item, false, 0),
            }
            HiddenWaterFound("hidden-water-found", false, None) {
                finder: PlayerId => actor("finder", Person, false, 0),
                water: WaterId => value("water", Water, false, 0),
            }
            HarvestSpoiled("harvest-spoiled", false, None) {
                harvester: PlayerId => actor("harvester", Person, false, 0),
                material_kind: ItemKindId => value("material-kind", ItemKind, false, 0),
            }
            Hunt("hunt", true, None) {
                hunters: FixedVec<PlayerId,48> => actors("hunters", Person, false, 48),
                opponent: Combatant => value("opponent", Combatant, false, 0),
            }
            HuntEpisode("hunt-episode", true, Some("hunters")) {
                hunters: FixedVec<PlayerId,48> => actors("hunters", Person, false, 48),
                wins: i32 => value("wins", Number, false, 0),
            }
            IntentionChange("intention-change", true, None) {
                planner: PlayerId => actor("planner", Person, false, 0),
                active: i32 => value("active", Number, false, 0),
                method: Option<MethodId> => second_optional("method", Method, true, 0),
            }
            ItemTransferred("item-transferred", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
                previous_owner: Option<PlayerId> => actor_optional("previous-owner", Person, true, 0),
                piece: ItemId => item("piece", Item, false, 0),
                destination: i32 => value("destination", Number, false, 0),
                company: Option<GroupId> => second_optional("company", Group, true, 0),
            }
            KeyTaken("key-taken", false, None) {
                finder: PlayerId => actor("finder", Person, false, 0),
                order: Option<CommitmentId> => commitment_optional("order", Commitment, true, 0),
                key_kind: ItemKindId => value("key-kind", ItemKind, false, 0),
            }
            LastAttack("last-attack", false, None) {
                winner: PlayerId => actor("winner", Person, false, 0),
                reward: ItemId => item("reward", Item, false, 0),
                boss: BossId => value("boss", Boss, false, 0),
            }
            LastReaderDied("last-reader-died", false, None) {
                reader: PlayerId => actor("reader", Person, false, 0),
                book_kind: ItemKindId => value("book-kind", ItemKind, false, 0),
            }
            LastingInjury("lasting-injury", true, None) {
                injured: PlayerId => actor("injured", Person, false, 0),
                injury: i32 => value("injury", Number, false, 0),
            }
            LessonGiven("lesson-given", false, None) {
                teacher: PlayerId => actor("teacher", Person, false, 0),
                pupil: PlayerId => actor("pupil", Person, false, 0),
                lesson: CommitmentId => commitment("lesson", Commitment, false, 0),
                recipe: RecipeId => value("recipe", Recipe, false, 0),
            }
            Lie("lie", true, Some("liar")) {
                liar: PlayerId => actor("liar", Person, false, 0),
                listener: PlayerId => actor("listener", Person, false, 0),
            }
            LootAfterDeath("loot-after-death", true, None) {
                heir: PlayerId => actor("heir", Person, false, 0),
                deceased: PlayerId => actor("deceased", Person, false, 0),
                piece: ItemId => item("piece", Item, false, 0),
            }
            LootClaim("loot-claim", false, None) {
                claimant: PlayerId => actor("claimant", Person, false, 0),
                recipient: PlayerId => actor("recipient", Person, false, 0),
                piece: ItemId => item("piece", Item, false, 0),
            }
            Mercy("mercy", true, None) {
                spared: PlayerId => actor("spared", Person, false, 0),
                merciful: PlayerId => actor("merciful", Person, false, 0),
            }
            MisinformationAttributionUnknown("misinformation-attribution-unknown", false, None) {
                victim: PlayerId => actor("victim", Person, false, 0),
                damage: i32 => value("damage", Number, false, 0),
            }
            MisinformationHarm("misinformation-harm", true, None) {
                victim: PlayerId => actor("victim", Person, false, 0),
                damage: i32 => value("damage", Number, false, 0),
            }
            Misinformed("misinformed", false, None) {
                learner: PlayerId => actor("learner", Person, false, 0),
                teller: PlayerId => actor("teller", Person, false, 0),
                what: FactKey => fact("what", Fact, false, 0),
                confidence: i32 => value("confidence", Number, false, 0),
                actual: i32 => second("actual", Number, false, 0),
            }
            NamedFishLanded("named-fish-landed", false, None) {
                angler: PlayerId => actor("angler", Person, false, 0),
                fish: ItemKindId => value("fish", ItemKind, false, 0),
            }
            NamedFishLost("named-fish-lost", false, None) {
                angler: PlayerId => actor("angler", Person, false, 0),
                fish: ItemKindId => value("fish", ItemKind, false, 0),
            }
            NearDeath("near-death", true, None) {
                survivor: PlayerId => actor("survivor", Person, false, 0),
                hp_share: i32 => value("hp-share", Number, false, 0),
            }
            NpcUpgrade("npc-upgrade", true, Some("customer")) {
                customer: PlayerId => actor("customer", Person, false, 0),
                piece: ItemId => item("piece", Item, false, 0),
                plus: i32 => value("plus", Number, false, 0),
            }
            OvercomeByFear("overcome-by-fear", false, None) {
                fighter: PlayerId => actor("fighter", Person, false, 0),
                fear: TraitId => value("fear", Trait, false, 0),
            }
            PartyFormed("party-formed", true, Some("members")) {
                members: FixedVec<PlayerId,6> => actors("members", Person, false, 6),
            }
            PartyHunt("party-hunt", true, Some("members")) {
                members: FixedVec<PlayerId,6> => actors("members", Person, false, 6),
                wins: i32 => value("wins", Number, false, 0),
            }
            PartyLeft("party-left", true, Some("leaver")) {
                leaver: PlayerId => actor("leaver", Person, false, 0),
                hunts: i32 => value("hunts", Number, false, 0),
                came_apart: i32 => second("came-apart", Number, false, 0),
            }
            ProstheticLost("prosthetic-lost", false, None) {
                wearer: PlayerId => actor("wearer", Person, false, 0),
                prosthetic: ItemId => item("prosthetic", Item, false, 0),
                part: i32 => value("part", Number, false, 0),
            }
            ProstheticMade("prosthetic-made", true, Some("maker")) {
                maker: PlayerId => actor("maker", Person, false, 0),
                patient: Option<PlayerId> => actor_optional("patient", Person, true, 0),
                prosthetic: ItemId => item("prosthetic", Item, false, 0),
                part: i32 => value("part", Number, false, 0),
            }
            QuestCompleted("quest-completed", true, Some("quester")) {
                quester: PlayerId => actor("quester", Person, false, 0),
                reward: Option<ItemId> => item_optional("reward", Item, true, 0),
                quest: QuestId => value("quest", Quest, false, 0),
            }
            QuestTaken("quest-taken", true, Some("quester")) {
                quester: PlayerId => actor("quester", Person, false, 0),
                quest: QuestId => value("quest", Quest, false, 0),
            }
            RaidAnnounced("raid-announced", true, Some("organizer")) {
                organizer: PlayerId => actor("organizer", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
            }
            RaidFormed("raid-formed", true, None) {
                raiders: FixedVec<PlayerId,48> => actors("raiders", Person, false, 48),
                signup: CommitmentId => commitment("signup", Commitment, false, 0),
                size: i32 => value("size", Number, false, 0),
            }
            RaidLeft("raid-left", true, None) {
                leaver: PlayerId => actor("leaver", Person, false, 0),
            }
            RareCatch("rare-catch", false, None) {
                angler: PlayerId => actor("angler", Person, false, 0),
                fish: ItemKindId => value("fish", ItemKind, false, 0),
            }
            Repair("repair", true, Some("owner")) {
                owner: PlayerId => actor("owner", Person, false, 0),
                piece: ItemId => item("piece", Item, false, 0),
                service: i32 => value("service", Number, false, 0),
            }
            Rest("rest", true, Some("resters")) {
                resters: FixedVec<PlayerId,48> => actors("resters", Person, false, 48),
                minutes: i32 => value("minutes", Number, false, 0),
            }
            Retreated("retreated", true, None) {
                retreaters: FixedVec<PlayerId,48> => actors("retreaters", Person, false, 48),
                monster: MonsterId => value("monster", Monster, false, 0),
            }
            RunEnded("run-ended", false, None) {
                outcome: i32 => value("outcome", Number, false, 0),
            }
            Saved("saved", true, None) {
                saved: PlayerId => actor("saved", Person, false, 0),
                rescuer: PlayerId => actor("rescuer", Person, false, 0),
                weapon: Option<ItemId> => item_optional("weapon", Item, true, 0),
                opponent: Combatant => value("opponent", Combatant, false, 0),
            }
            Sell("sell", true, Some("seller")) {
                seller: PlayerId => actor("seller", Person, false, 0),
                sale: Option<ItemId> => item_optional("sale", Item, true, 0),
                price: i32 => value("price", Number, false, 0),
            }
            StoryletOffer("storylet-offer", true, Some("offerer")) {
                offerer: PlayerId => actor("offerer", Person, false, 0),
                cast: FixedVec<PlayerId,3> => actors("cast", Person, false, 3),
                storylet: StoryletId => value("storylet", Storylet, false, 0),
            }
            Surrender("surrender", true, Some("surrenderer")) {
                surrenderer: PlayerId => actor("surrenderer", Person, false, 0),
                opponent: Combatant => value("opponent", Combatant, false, 0),
            }
            TraitDrift("trait-drift", true, None) {
                who: PlayerId => actor("who", Person, false, 0),
                change: i32 => value("change", Number, false, 0),
                r#trait: TraitId => second("trait", Trait, false, 0),
            }
            Travel("travel", true, Some("travelers")) {
                travelers: FixedVec<PlayerId,48> => actors("travelers", Person, false, 48),
                minutes: i32 => value("minutes", Number, false, 0),
            }
            TravelArrived("travel-arrived", true, Some("travelers")) {
                travelers: FixedVec<PlayerId,48> => actors("travelers", Person, false, 48),
                minutes: i32 => value("minutes", Number, false, 0),
            }
            Treated("treated", true, Some("medic")) {
                medic: PlayerId => actor("medic", Person, false, 0),
                patient: Option<PlayerId> => actor_optional("patient", Person, true, 0),
                wounds_treated: i32 => value("wounds-treated", Number, false, 0),
            }
            TrophyCatch("trophy-catch", false, None) {
                angler: PlayerId => actor("angler", Person, false, 0),
                fish: ItemKindId => value("fish", ItemKind, false, 0),
            }
            Upgrade("upgrade", true, Some("smith")) {
                smith: PlayerId => actor("smith", Person, false, 0),
                customer: Option<PlayerId> => actor_optional("customer", Person, true, 0),
                piece: ItemId => item("piece", Item, false, 0),
                commission: Option<CommitmentId> => commitment_optional("commission", Commitment, true, 0),
                plus: i32 => value("plus", Number, false, 0),
            }
            WaterSecretSold("water-secret-sold", false, None) {
                seller: PlayerId => actor("seller", Person, false, 0),
                buyer: PlayerId => actor("buyer", Person, false, 0),
                sale: CommitmentId => commitment("sale", Commitment, false, 0),
                what: FactKey => fact("what", Fact, false, 0),
                price: i32 => value("price", Number, false, 0),
            }
            WealthLoss("wealth-loss", false, None) {
                who: PlayerId => actor("who", Person, false, 0),
                loss: i32 => value("loss", Number, false, 0),
            }
            WrongBeliefUse("wrong-belief-use", true, None) {
                user: PlayerId => actor("user", Person, false, 0),
                what: FactKey => fact("what", Fact, false, 0),
                actual: i32 => value("actual", Number, false, 0),
                believed: i32 => second("believed", Number, false, 0),
            }
            BecameDependent("became-dependent", false, None) {
                user: PlayerId => actor("user", Person, false, 0),
                habit: HabitId => value("habit", Habit, false, 0),
            }
            DrunkPromise("drunk-promise", false, None) {
                promiser: PlayerId => actor("promiser", Person, false, 0),
                recipient: PlayerId => actor("recipient", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
            }
            FineMeal("fine-meal", false, None) {
                diner: PlayerId => actor("diner", Person, false, 0),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
            }
            HostedMeal("hosted-meal", false, None) {
                host: PlayerId => actor("host", Person, false, 0),
                guest: PlayerId => actor("guest", Person, false, 0),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
            }
            FirstDrunk("first-drunk", false, None) {
                drinker: PlayerId => actor("drinker", Person, false, 0),
            }
            GotOut("got-out", false, None) {
                user: PlayerId => actor("user", Person, false, 0),
                habit: HabitId => value("habit", Habit, false, 0),
            }
            SecretSlipped("secret-slipped", false, None) {
                speaker: PlayerId => actor("speaker", Person, false, 0),
                listeners: FixedVec<PlayerId,4> => actors("listeners", Person, false, 4),
                secret_kind: FactKindId => value("secret-kind", Fact, false, 0),
            }
            TasteOfHome("taste-of-home", false, None) {
                diner: PlayerId => actor("diner", Person, false, 0),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
            }
            CounterOpened("counter-opened", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
                counter: i32 => value("counter", Number, false, 0),
            }
            CounterClosed("counter-closed", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
                reason: i32 => value("reason", Number, false, 0),
            }
            CounterShift("counter-shift", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
                served: i32 => value("served", Number, false, 0),
            }
            CounterMeal("counter-meal", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
                diner: PlayerId => actor("diner", Person, false, 0),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
            }
            TavernKept("tavern-kept", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
            }
            TavernGivenUp("tavern-given-up", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
            }
            TavernLost("tavern-lost", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
            }
            TavernGivenToGuild("tavern-given-to-guild", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
                guild: GroupId => value("guild", Group, false, 0),
            }
            TavernMadeNeutral("tavern-made-neutral", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
            }
            MetOnNeutralGround("met-on-neutral-ground", false, None) {
                first: PlayerId => actor("first", Person, false, 0),
                second: PlayerId => actor("second", Person, false, 0),
            }
            HouseEventHeld("house-event-held", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
                pastime: PastimeId => value("pastime", Pastime, false, 0),
                patrons: FixedVec<PlayerId,16> => actors("patrons", Person, false, 16),
            }
            TabRunUp("tab-run-up", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
                patron: PlayerId => actor("patron", Person, false, 0),
                tab: CommitmentId => commitment("tab", Commitment, false, 0),
                amount: i32 => value("amount", Number, false, 0),
            }
            Soothed("soothed", true, None) {
                diner: PlayerId => actor("diner", Person, false, 0),
                entry: NerveEntryId => value("entry", NerveEntry, false, 0),
                dish_kind: ItemKindId => second("dish-kind", ItemKind, false, 0),
            }
            MealShared("meal-shared", false, None) {
                cook: PlayerId => actor("cook", Person, false, 0),
                loved: PlayerId => actor("loved", Person, false, 0),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
            }
            VictoryMeal("victory-meal", false, None) {
                cook: PlayerId => actor("cook", Person, false, 0),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
                boss: BossId => second("boss", Boss, false, 0),
            }
            RecipeHandedDown("recipe-handed-down", true, None) {
                teacher: PlayerId => actor("teacher", Person, false, 0),
                pupil: PlayerId => actor("pupil", Person, false, 0),
                recipe: RecipeId => value("recipe", Recipe, false, 0),
                hands: i32 => second("hands", Number, false, 0),
            }
            CookOffWon("cook-off-won", false, None) {
                winner: PlayerId => actor("winner", Person, false, 0),
                rivals: FixedVec<PlayerId,4> => actors("rivals", Person, false, 4),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
                entrants: i32 => second("entrants", Number, false, 0),
            }
            FeastShared("feast-shared", false, None) {
                cook: PlayerId => actor("cook", Person, false, 0),
                cooks: FixedVec<PlayerId,7> => actors("cooks", Person, false, 7),
                feast: FeastDayId => value("feast", Feast, false, 0),
                servings: i32 => second("servings", Number, false, 0),
            }
            MealRecalled("meal-recalled", true, None) {
                eater: PlayerId => actor("eater", Person, false, 0),
                loved: Option<PlayerId> => actor_optional("loved", Person, true, 0),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
            }
            HomeTaken("home-taken", false, None) {
                tenant: PlayerId => actor("tenant", Person, false, 0),
                dwelling: DwellingId => value("dwelling", Dwelling, false, 0),
            }
            HouseholdFormed("household-formed", false, None) {
                joiner: PlayerId => actor("joiner", Person, false, 0),
                housemates: FixedVec<PlayerId,63> => actors("housemates", Person, false, 63),
                dwelling: DwellingId => value("dwelling", Dwelling, false, 0),
            }
            HouseholdSplit("household-split", false, None) {
                leaver: PlayerId => actor("leaver", Person, false, 0),
                housemates: FixedVec<PlayerId,63> => actors("housemates", Person, false, 63),
                dwelling: DwellingId => value("dwelling", Dwelling, false, 0),
            }
            RentMissed("rent-missed", false, None) {
                tenant: PlayerId => actor("tenant", Person, false, 0),
                housemates: FixedVec<PlayerId,63> => actors("housemates", Person, false, 63),
                dwelling: DwellingId => value("dwelling", Dwelling, false, 0),
            }
            Evicted("evicted", false, None) {
                tenant: PlayerId => actor("tenant", Person, false, 0),
                housemates: FixedVec<PlayerId,63> => actors("housemates", Person, false, 63),
                dwelling: DwellingId => value("dwelling", Dwelling, false, 0),
            }
            HomeFurnished("home-furnished", false, None) {
                furnisher: PlayerId => actor("furnisher", Person, false, 0),
                housemates: FixedVec<PlayerId,63> => actors("housemates", Person, false, 63),
                furnishing: ItemId => item("furnishing", Item, false, 0),
                dwelling: DwellingId => value("dwelling", Dwelling, false, 0),
            }
            HeirNamed("heir-named", true, Some("owner")) {
                owner: PlayerId => actor("owner", Person, false, 0),
                heir: PlayerId => actor("heir", Person, false, 0),
                home: Option<DwellingId> => second_optional("home", Dwelling, true, 0),
            }
            HomeInherited("home-inherited", true, None) {
                heir: PlayerId => actor("heir", Person, false, 0),
                deceased: PlayerId => actor("deceased", Person, false, 0),
                dwelling: DwellingId => value("dwelling", Dwelling, false, 0),
            }
            EstateSale("estate-sale", false, None) {
                deceased: PlayerId => actor("deceased", Person, false, 0),
                dwelling: DwellingId => value("dwelling", Dwelling, false, 0),
            }
            EstateBought("estate-bought", false, None) {
                buyer: PlayerId => actor("buyer", Person, false, 0),
                deceased: PlayerId => actor("deceased", Person, false, 0),
                purchase: Option<ItemId> => item_optional("purchase", Item, true, 0),
                price: i32 => value("price", Number, false, 0),
            }
            StoreEmptied("store-emptied", false, None) {
                taker: PlayerId => actor("taker", Person, false, 0),
                owners: FixedVec<PlayerId,63> => actors("owners", Person, false, 63),
                dwelling: DwellingId => value("dwelling", Dwelling, false, 0),
            }
            BatchLaid("batch-laid", false, None) {
                maker: PlayerId => actor("maker", Person, false, 0),
                recipe: RecipeId => value("recipe", Recipe, false, 0),
            }
            BatchOpened("batch-opened", false, None) {
                maker: PlayerId => actor("maker", Person, false, 0),
                grade: i32 => value("grade", Number, false, 0),
            }
            BreweryOpened("brewery-opened", false, None) {
                brewer: PlayerId => actor("brewer", Person, false, 0),
                recipe: RecipeId => value("recipe", Recipe, false, 0),
            }
            VintageLaid("vintage-laid", false, None) {
                maker: PlayerId => actor("maker", Person, false, 0),
                recipe: RecipeId => value("recipe", Recipe, false, 0),
                weather: i32 => second("weather", Number, false, 0),
            }
            BatchSpoiled("batch-spoiled", false, None) {
                maker: PlayerId => actor("maker", Person, false, 0),
                recipe: RecipeId => value("recipe", Recipe, false, 0),
                fault: i32 => second("fault", Number, false, 0),
            }
            BatchInherited("batch-inherited", false, None) {
                heir: PlayerId => actor("heir", Person, false, 0),
                deceased: PlayerId => actor("deceased", Person, false, 0),
                recipe: RecipeId => value("recipe", Recipe, false, 0),
            }
            MadeRare("made-rare", false, None) {
                maker: PlayerId => actor("maker", Person, false, 0),
                customer: Option<PlayerId> => actor_optional("customer", Person, true, 0),
                piece: ItemId => item("piece", Item, false, 0),
                order: Option<CommitmentId> => commitment_optional("order", Commitment, true, 0),
                grade: i32 => value("grade", Number, false, 0),
            }
            MadeToOrder("made-to-order", false, None) {
                maker: PlayerId => actor("maker", Person, false, 0),
                customer: Option<PlayerId> => actor_optional("customer", Person, true, 0),
                piece: Option<ItemId> => item_optional("piece", Item, true, 0),
                order: CommitmentId => commitment("order", Commitment, false, 0),
                recipe: RecipeId => value("recipe", Recipe, false, 0),
            }
            Masterwork("masterwork", false, None) {
                maker: PlayerId => actor("maker", Person, false, 0),
                piece: ItemId => item("piece", Item, false, 0),
                recipe: RecipeId => value("recipe", Recipe, false, 0),
            }
            RecipeFirst("recipe-first", false, None) {
                maker: PlayerId => actor("maker", Person, false, 0),
                piece: Option<ItemId> => item_optional("piece", Item, true, 0),
                recipe: RecipeId => value("recipe", Recipe, false, 0),
            }
            RecipeWorkedOut("recipe-worked-out", false, None) {
                maker: PlayerId => actor("maker", Person, false, 0),
                recipe: RecipeId => value("recipe", Recipe, false, 0),
            }
            TakenApart("taken-apart", false, None) {
                maker: PlayerId => actor("maker", Person, false, 0),
                piece: ItemId => item("piece", Item, false, 0),
                learned: i32 => value("learned", Number, false, 0),
            }
            FeastAlone("feast-alone", false, None) {
                celebrant: PlayerId => actor("celebrant", Person, false, 0),
                feast: FeastDayId => value("feast", Feast, false, 0),
            }
            FeastKept("feast-kept", false, None) {
                celebrant: PlayerId => actor("celebrant", Person, false, 0),
                companion: PlayerId => actor("companion", Person, false, 0),
                feast: FeastDayId => value("feast", Feast, false, 0),
            }
            Grief("grief", true, None) {
                mourner: PlayerId => actor("mourner", Person, false, 0),
                deceased: PlayerId => actor("deceased", Person, false, 0),
                stress: i32 => value("stress", Number, false, 0),
            }
            LifestyleEarned("lifestyle-earned", false, None) {
                holder: PlayerId => actor("holder", Person, false, 0),
                lifestyle: TraitId => value("lifestyle", Trait, false, 0),
            }
            LifestyleLost("lifestyle-lost", false, None) {
                holder: PlayerId => actor("holder", Person, false, 0),
                lifestyle: TraitId => value("lifestyle", Trait, false, 0),
            }
            NerveBroken("nerve-broken", false, None) {
                sufferer: PlayerId => actor("sufferer", Person, false, 0),
                stress: i32 => value("stress", Number, false, 0),
            }
            NerveMended("nerve-mended", false, None) {
                sufferer: PlayerId => actor("sufferer", Person, false, 0),
                stress: i32 => value("stress", Number, false, 0),
            }
            OutingBroken("outing-broken", true, Some("absentee")) {
                absentee: PlayerId => actor("absentee", Person, false, 0),
                waiter: Option<PlayerId> => actor_optional("waiter", Person, true, 0),
                outing: CommitmentId => commitment("outing", Commitment, false, 0),
                pastime: PastimeId => value("pastime", Pastime, false, 0),
            }
            OutingKept("outing-kept", false, None) {
                organizer: PlayerId => actor("organizer", Person, false, 0),
                guest: PlayerId => actor("guest", Person, false, 0),
                outing: CommitmentId => commitment("outing", Commitment, false, 0),
                pastime: PastimeId => value("pastime", Pastime, false, 0),
            }
            Spar("spar", false, None) {
                fighter: PlayerId => actor("fighter", Person, false, 0),
                opponent: PlayerId => actor("opponent", Person, false, 0),
                bout: CommitmentId => commitment("bout", Commitment, false, 0),
                decisive: i32 => value("decisive", Number, false, 0),
            }
            VistaFound("vista-found", false, None) {
                finder: PlayerId => actor("finder", Person, false, 0),
            }
            FinestYet("finest-yet", false, None) {
                maker: PlayerId => actor("maker", Person, false, 0),
                recipe_and_grade: i32 => value("recipe-and-grade", Number, false, 0),
            }
            Made("made", false, None) {
                maker: PlayerId => actor("maker", Person, false, 0),
                customer: Option<PlayerId> => actor_optional("customer", Person, true, 0),
                piece: Option<ItemId> => item_optional("piece", Item, true, 0),
                order: Option<CommitmentId> => commitment_optional("order", Commitment, true, 0),
                recipe_reach_and_ingredient_grade: i32 => value("recipe-reach-and-ingredient-grade", Number, false, 0),
            }
            LotPassed("lot-passed", false, None) {
                giver: PlayerId => actor("giver", Person, false, 0),
                recipient: PlayerId => actor("recipient", Person, false, 0),
                transfer: Option<CommitmentId> => commitment_optional("transfer", Commitment, true, 0),
                lot_and_quantity: i32 => value("lot-and-quantity", Number, false, 0),
            }
            LotUsed("lot-used", false, None) {
                user: PlayerId => actor("user", Person, false, 0),
                lot_and_quantity: i32 => value("lot-and-quantity", Number, false, 0),
            }
            LotSold("lot-sold", false, None) {
                seller: PlayerId => actor("seller", Person, false, 0),
                lot_and_quantity: i32 => value("lot-and-quantity", Number, false, 0),
            }
            DateKept("date-kept", false, None) {
                suitor: PlayerId => actor("suitor", Person, false, 0),
                companion: PlayerId => actor("companion", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
            }
            Wedding("wedding", false, None) {
                first_spouse: PlayerId => actor("first_spouse", Person, false, 0),
                second_spouse: PlayerId => actor("second_spouse", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
                bond: MarriageId => value("bond", Marriage, false, 0),
            }
            IntimacyShared("intimacy-shared", false, None) {
                lover: PlayerId => actor("lover", Person, false, 0),
                partner: PlayerId => actor("partner", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
            }
            FidelityBreached("fidelity-breached", true, None) {
                unfaithful: PlayerId => actor("unfaithful", Person, false, 0),
                lover: PlayerId => actor("lover", Person, false, 0),
                bond: MarriageId => value("bond", Marriage, false, 0),
            }
            AffairDiscovered("affair-discovered", true, None) {
                learner: PlayerId => actor("learner", Person, false, 0),
                accused: PlayerId => actor("accused", Person, false, 0),
                lover: PlayerId => actor("lover", Person, false, 0),
                evidence: i32 => value("evidence", Number, false, 0),
            }
            AffairAccused("affair-accused", false, None) {
                accuser: PlayerId => actor("accuser", Person, false, 0),
                accused: PlayerId => actor("accused", Person, false, 0),
                lover: PlayerId => actor("lover", Person, false, 0),
                claim: i32 => value("claim", Number, false, 0),
            }
            AffairDenied("affair-denied", false, None) {
                denier: PlayerId => actor("denier", Person, false, 0),
                listener: PlayerId => actor("listener", Person, false, 0),
                lover: PlayerId => actor("lover", Person, false, 0),
            }
            AffairConfessed("affair-confessed", false, None) {
                confessor: PlayerId => actor("confessor", Person, false, 0),
                listener: PlayerId => actor("listener", Person, false, 0),
                lover: PlayerId => actor("lover", Person, false, 0),
            }
            FabricationAdmitted("fabrication-admitted", false, None) {
                speaker: PlayerId => actor("speaker", Person, false, 0),
                listener: PlayerId => actor("listener", Person, false, 0),
                what: FactKey => fact("what", Fact, false, 0),
            }
            SupportAvailabilityChanged("support-availability-changed", false, None) {
                who: PlayerId => actor("who", Person, false, 0),
                available: i32 => value("available", Number, false, 0),
            }
            RomanticPreferenceChanged("romantic-preference-changed", false, None) {
                who: PlayerId => actor("who", Person, false, 0),
                preference: i32 => value("preference", Number, false, 0),
            }
            ForgaveIncident("forgave-incident", true, None) {
                forgiver: PlayerId => actor("forgiver", Person, false, 0),
                accused: PlayerId => actor("accused", Person, false, 0),
            }
            Reconciled("reconciled", false, None) {
                forgiver: PlayerId => actor("forgiver", Person, false, 0),
                spouse: PlayerId => actor("spouse", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
            }
            SpouseCared("spouse-cared", false, None) {
                carer: PlayerId => actor("carer", Person, false, 0),
                spouse: PlayerId => actor("spouse", Person, false, 0),
                bond: MarriageId => value("bond", Marriage, false, 0),
            }
            Separated("separated", false, None) {
                leaver: PlayerId => actor("leaver", Person, false, 0),
                spouse: PlayerId => actor("spouse", Person, false, 0),
                bond: MarriageId => value("bond", Marriage, false, 0),
            }
            Widowed("widowed", false, None) {
                survivor: PlayerId => actor("survivor", Person, false, 0),
                deceased: PlayerId => actor("deceased", Person, false, 0),
                bond: MarriageId => value("bond", Marriage, false, 0),
            }
            RelationshipInterrupted("relationship-interrupted", false, None) {
                withdrawer: PlayerId => actor("withdrawer", Person, false, 0),
                companion: PlayerId => actor("companion", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
            }
            FalseWitness("false-witness", true, None) {
                liar:PlayerId => actor("liar",Person,false,0),
                briber:PlayerId => actor("briber",Person,false,0),
                promise:CommitmentId => commitment("promise",Commitment,false,0),
                what:FactKey => fact("what",Fact,false,0),
            }
            Stole("stole", true, None) {
                thief: PlayerId => actor("thief", Person, false, 0),
                victim: Option<PlayerId> => actor_optional("victim", Person, true, 0),
                thing: Option<ItemId> => item_optional("thing", Item, true, 0),
                amount: i32 => value("amount", Number, false, 0),
                grounds: Option<i32> => second_optional("grounds", Number, true, 0),
            }
            Robbed("robbed", true, None) {
                thief: PlayerId => actor("thief", Person, false, 0),
                victim: PlayerId => actor("victim", Person, false, 0),
                thing: Option<ItemId> => item_optional("thing", Item, true, 0),
                amount: i32 => value("amount", Number, false, 0),
            }
            CaughtStealing("caught-stealing", true, None) {
                thief: PlayerId => actor("thief", Person, false, 0),
                witness: PlayerId => actor("witness", Person, false, 0),
                thing: Option<ItemId> => item_optional("thing", Item, true, 0),
            }
            BribeOffered("bribe-offered", true, None) {
                briber: PlayerId => actor("briber", Person, false, 0),
                witness: PlayerId => actor("witness", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
                amount: i32 => value("amount", Number, false, 0),
            }
            BribeTaken("bribe-taken", true, None) {
                briber: PlayerId => actor("briber", Person, false, 0),
                witness: PlayerId => actor("witness", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
                amount: i32 => value("amount", Number, false, 0),
            }
            BribeRefused("bribe-refused", true, None) {
                briber: PlayerId => actor("briber", Person, false, 0),
                witness: PlayerId => actor("witness", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
                amount: i32 => value("amount", Number, false, 0),
            }
            SilenceBroken("silence-broken", true, None) {
                witness: PlayerId => actor("witness", Person, false, 0),
                briber: PlayerId => actor("briber", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
                what: FactKey => fact("what", Fact, false, 0),
            }
            Accused("accused", true, None) {
                accuser: PlayerId => actor("accuser", Person, false, 0),
                accused: PlayerId => actor("accused", Person, false, 0),
                what: FactKey => fact("what", Fact, false, 0),
                weight: i32 => value("weight", Number, false, 0),
            }
            Posted("posted", true, None) {
                accused: PlayerId => actor("accused", Person, false, 0),
                weight: i32 => value("weight", Number, false, 0),
            }
            PostingFell("posting-fell", true, None) {
                accused: PlayerId => actor("accused", Person, false, 0),
                answerer: PlayerId => actor("answerer", Person, false, 0),
                accusers: Vec<PlayerId> => actors("accusers", Person, false, 65534),
            }
            Marked("marked", true, None) {
                person: PlayerId => actor("person", Person, false, 0),
                mark: i32 => value("mark", Number, false, 0),
            }
            PenanceDone("penance-done", true, None) {
                person: PlayerId => actor("person", Person, false, 0),
            }
            BountyPosted("bounty-posted", true, None) {
                payer: PlayerId => actor("payer", Person, false, 0),
                wanted: PlayerId => actor("wanted", Person, false, 0),
                amount: i32 => value("amount", Number, false, 0),
            }
            BountyPaid("bounty-paid", true, None) {
                hunter: PlayerId => actor("hunter", Person, false, 0),
                wanted: PlayerId => actor("wanted", Person, false, 0),
                amount: i32 => value("amount", Number, false, 0),
            }
            Duel("duel", true, None) {
                challenger: PlayerId => actor("challenger", Person, false, 0),
                opponent: PlayerId => actor("opponent", Person, false, 0),
                winner: Option<PlayerId> => actor_optional("winner", Person, true, 0),
                terms: i32 => value("terms", Number, false, 0),
                public: i32 => second("public", Number, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
            }
            DuelRefused("duel-refused", true, None) {
                refuser: PlayerId => actor("refuser", Person, false, 0),
                challenger: PlayerId => actor("challenger", Person, false, 0),
                terms: i32 => value("terms", Number, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
            }
            DuelLost("duel-lost", true, None) {
                challenger: PlayerId => actor("challenger", Person, false, 0),
                opponent: PlayerId => actor("opponent", Person, false, 0),
                promise: CommitmentId => commitment("promise", Commitment, false, 0),
            }
            AttackedPlayer("attacked-player", true, Some("attacker")) {
                attacker: PlayerId => actor("attacker", Person, false, 0),
                victim: PlayerId => actor("victim", Person, false, 0),
                situation: i32 => value("situation", Number, false, 0),
            }
            KilledPlayer("killed-player", true, None) {
                killer: PlayerId => actor("killer", Person, false, 0),
                victim: PlayerId => actor("victim", Person, false, 0),
                situation: i32 => value("situation", Number, false, 0),
            }
            CropHarvested("crop-harvested", false, None) {
                gardener: PlayerId => actor("gardener", Person, false, 0),
                produce: ItemKindId => value("produce", ItemKind, false, 0),
                count: i32 => second("count", Number, false, 0),
            }
            CropLost("crop-lost", false, None) {
                gardener: PlayerId => actor("gardener", Person, false, 0),
                produce: ItemKindId => value("produce", ItemKind, false, 0),
                cause: i32 => second("cause", Number, false, 0),
            }
            Apprenticed("apprenticed", false, None) {
                master: PlayerId => actor("master", Person, false, 0),
                apprentice: PlayerId => actor("apprentice", Person, false, 0),
                term: CommitmentId => commitment("term", Commitment, false, 0),
                skill: SkillId => value("skill", Skill, false, 0),
            }
            ApprenticeGraduated("apprentice-graduated", false, None) {
                master: PlayerId => actor("master", Person, false, 0),
                apprentice: PlayerId => actor("apprentice", Person, false, 0),
                term: CommitmentId => commitment("term", Commitment, false, 0),
                skill: SkillId => value("skill", Skill, false, 0),
                lessons: i32 => second("lessons", Number, false, 0),
            }
            ApprenticeLeft("apprentice-left", false, None) {
                master: PlayerId => actor("master", Person, false, 0),
                apprentice: PlayerId => actor("apprentice", Person, false, 0),
                term: CommitmentId => commitment("term", Commitment, false, 0),
                skill: SkillId => value("skill", Skill, false, 0),
                lessons: i32 => second("lessons", Number, false, 0),
            }
            ApprenticeReleased("apprentice-released", false, None) {
                master: PlayerId => actor("master", Person, false, 0),
                apprentice: PlayerId => actor("apprentice", Person, false, 0),
                term: CommitmentId => commitment("term", Commitment, false, 0),
                skill: SkillId => value("skill", Skill, false, 0),
                lessons: i32 => second("lessons", Number, false, 0),
            }
            MasterOfPupils("master-of-pupils", false, None) {
                master: PlayerId => actor("master", Person, false, 0),
                skill: SkillId => value("skill", Skill, false, 0),
                pupils: i32 => second("pupils", Number, false, 0),
            }
            RumourSold("rumour-sold", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
                buyer: PlayerId => actor("buyer", Person, false, 0),
                what: FactKey => fact("what", Fact, false, 0),
                price: i32 => value("price", Number, false, 0),
            }
            SongMade("song-made", false, None) {
                maker: PlayerId => actor("maker", Person, false, 0),
                subject: PlayerId => actor("subject", Person, false, 0),
                deed: DeedKindId => value("deed", Deed, false, 0),
            }
            SongSung("song-sung", false, None) {
                maker: PlayerId => actor("maker", Person, false, 0),
                subject: PlayerId => actor("subject", Person, false, 0),
                deed: DeedKindId => value("deed", Deed, false, 0),
                heard_first: i32 => second("heard-first", Number, false, 0),
            }
            HeardAtTheBar("heard-at-the-bar", false, None) {
                patron: PlayerId => actor("patron", Person, false, 0),
                keeper: PlayerId => actor("keeper", Person, false, 0),
                what: FactKey => fact("what", Fact, false, 0),
            }
            SignatureDish("signature-dish", false, None) {
                cook: PlayerId => actor("cook", Person, false, 0),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
            }
            SignatureMeal("signature-meal", false, None) {
                cook: PlayerId => actor("cook", Person, false, 0),
                diner: PlayerId => actor("diner", Person, false, 0),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
            }
            BecameRegular("became-regular", false, None) {
                diner: PlayerId => actor("diner", Person, false, 0),
                keeper: PlayerId => actor("keeper", Person, false, 0),
            }
            UsualServed("usual-served", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
                diner: PlayerId => actor("diner", Person, false, 0),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
            }
            MealReturned("meal-returned", false, None) {
                host: PlayerId => actor("host", Person, false, 0),
                guest: PlayerId => actor("guest", Person, false, 0),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
            }
            BadMeal("bad-meal", false, None) {
                server: PlayerId => actor("server", Person, false, 0),
                diner: PlayerId => actor("diner", Person, false, 0),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
            }
            IngredientBrought("ingredient-brought", false, None) {
                gatherer: PlayerId => actor("gatherer", Person, false, 0),
                orderer: PlayerId => actor("orderer", Person, false, 0),
                ingredient_kind: ItemKindId => value("ingredient-kind", ItemKind, false, 0),
                price: i32 => second("price", Number, false, 0),
            }
            MealGiven("meal-given", false, None) {
                giver: PlayerId => actor("giver", Person, false, 0),
                diner: PlayerId => actor("diner", Person, false, 0),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
                kitchen: i32 => second("kitchen", Number, false, 0),
            }
            MenuPosted("menu-posted", false, None) {
                keeper: PlayerId => actor("keeper", Person, false, 0),
                dish_kind: ItemKindId => value("dish-kind", ItemKind, false, 0),
                price: i32 => second("price", Number, false, 0),
            }
            CounterReviewed("counter-reviewed", false, None) {
                critic: PlayerId => actor("critic", Person, false, 0),
                keeper: PlayerId => actor("keeper", Person, false, 0),
                stars: i32 => value("stars", Number, false, 0),
            }
            IncidentLearned("incident-learned", true, None) {
                holder: PlayerId => actor("holder", Person, false, 0),
                teller: PlayerId => actor("teller", Person, false, 0),
                doer: PlayerId => actor("doer", Person, false, 0),
                target: Option<PlayerId> => actor_optional("target", Person, true, 0),
                incident: IncidentKindId => value("incident", Incident, false, 0),
                hops: i32 => second("hops", Number, false, 0),
            }
        }
    };
}

macro_rules! native_type {
    (Number) => {crate::ChronicleValueType::Number};
    (FactKey) => {crate::ChronicleValueType::Fact};
    ($domain:ident) => {crate::ChronicleValueType::Id(crate::ChronicleDomain::$domain)};
}
macro_rules! native_slot {
    ($roles:ident,$fields:ident,actor,$name:literal,$domain:ident,$optional:literal,$max:literal) => {
        $roles.push(crate::ChronicleRoleDef {name:$name.into(),value_type:native_type!($domain),optional:$optional});
    };
    ($roles:ident,$fields:ident,actor_optional,$name:literal,$domain:ident,$optional:literal,$max:literal) => {native_slot!($roles,$fields,actor,$name,$domain,$optional,$max)};
    ($roles:ident,$fields:ident,actors,$name:literal,$domain:ident,$optional:literal,$max:literal) => {
        $roles.push(crate::ChronicleRoleDef {name:$name.into(),value_type:crate::ChronicleValueType::Group {max:$max},optional:$optional});
    };
    ($roles:ident,$fields:ident,item,$name:literal,$domain:ident,$optional:literal,$max:literal) => {
        $fields.push(crate::ChronicleFieldDef {name:$name.into(),value_type:native_type!(Item),optional:$optional,slot:crate::ChronicleFieldSlot::Item});
        $fields.push(crate::ChronicleFieldDef {name:concat!($name,"-kind").into(),value_type:native_type!(ItemKind),optional:$optional,slot:crate::ChronicleFieldSlot::ItemKind});
    };
    ($roles:ident,$fields:ident,item_optional,$name:literal,$domain:ident,$optional:literal,$max:literal) => {native_slot!($roles,$fields,item,$name,$domain,$optional,$max)};
    ($roles:ident,$fields:ident,commitment,$name:literal,$domain:ident,$optional:literal,$max:literal) => {
        $fields.push(crate::ChronicleFieldDef {name:$name.into(),value_type:native_type!($domain),optional:$optional,slot:crate::ChronicleFieldSlot::Commitment});
    };
    ($roles:ident,$fields:ident,commitment_optional,$name:literal,$domain:ident,$optional:literal,$max:literal) => {native_slot!($roles,$fields,commitment,$name,$domain,$optional,$max)};
    ($roles:ident,$fields:ident,fact,$name:literal,$domain:ident,$optional:literal,$max:literal) => {
        $fields.push(crate::ChronicleFieldDef {name:$name.into(),value_type:native_type!(FactKey),optional:$optional,slot:crate::ChronicleFieldSlot::Fact});
    };
    ($roles:ident,$fields:ident,fact_optional,$name:literal,$domain:ident,$optional:literal,$max:literal) => {native_slot!($roles,$fields,fact,$name,$domain,$optional,$max)};
    ($roles:ident,$fields:ident,value,$name:literal,$domain:ident,$optional:literal,$max:literal) => {
        $fields.push(crate::ChronicleFieldDef {name:$name.into(),value_type:native_type!($domain),optional:$optional,slot:crate::ChronicleFieldSlot::Value});
    };
    ($roles:ident,$fields:ident,second,$name:literal,$domain:ident,$optional:literal,$max:literal) => {
        $fields.push(crate::ChronicleFieldDef {name:$name.into(),value_type:native_type!($domain),optional:$optional,slot:crate::ChronicleFieldSlot::Second});
    };
    ($roles:ident,$fields:ident,second_optional,$name:literal,$domain:ident,$optional:literal,$max:literal) => {native_slot!($roles,$fields,second,$name,$domain,$optional,$max)};
}
macro_rules! define_native_schemas {
    ($($variant:ident($name:literal,$caused:literal,$decision:expr) {$($field:ident:$ty:ty => $slot:ident($label:literal,$domain:ident,$optional:literal,$max:literal),)*})*) => {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
        pub enum ChronicleName {$($variant),*}
        impl core::fmt::Display for ChronicleName {
            fn fmt(&self,f:&mut core::fmt::Formatter<'_>)->core::fmt::Result {f.write_str(self.name())}
        }
        impl ChronicleName {
            pub const ALL:&'static [Self]=&[$(Self::$variant),*];
            pub const NAMES:&'static [&'static str]=&[$($name),*];
            pub const fn name(self)->&'static str {match self {$(Self::$variant=>$name),*}}
            pub fn parse(name:&str)->Option<Self> {match name {$($name=>Some(Self::$variant)),*,_=>None}}

            pub fn native_schema(self)->crate::ChronicleSchemaDef {
                match self {$(
                    Self::$variant=>{
                        #[allow(unused_mut)]
                        let mut roles=Vec::new();
                        #[allow(unused_mut)]
                        let mut fields=Vec::new();
                        $(native_slot!(roles,fields,$slot,$label,$domain,$optional,$max);)*
                        crate::ChronicleSchemaDef {roles,fields,caused:$caused,decided_by:$decision.map(str::to_owned)}
                    }
                ),*}
            }
        }
    };
}
native_chronicles!(define_native_schemas);
