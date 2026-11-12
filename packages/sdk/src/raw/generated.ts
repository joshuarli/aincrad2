import { normalizeWireForRust, rejectUnserializedWireFields, validateWire, type WireSchema } from "./decoder-runtime";

declare const wireBrand: unique symbol;

export type Act = { readonly "set-support-availability": { readonly "available": boolean } } | { readonly "set-romantic-preference": { readonly "preference": RomanticPreference } } | { readonly "lift": { readonly "from": PlayerId; readonly "goods": Bundle } } | { readonly "steal": { readonly "target": StoreTarget; readonly "goods": Bundle } } | { readonly "rob": { readonly "from": PlayerId; readonly "goods": Bundle } } | { readonly "accuse": { readonly "person": PlayerId; readonly "fact": FactRef } } | { readonly "answer-posting": { readonly "posting": PostingId; readonly "facts": ReadonlyArray<FactRef> } } | { readonly "attack-player": { readonly "target": PlayerId; readonly "situation": AttackSituation } } | { readonly "post-bounty": { readonly "target": PlayerId; readonly "amount": number } } | { readonly "name-moment": { readonly "moment": MomentId; readonly "name": string } } | { readonly "give-keepsake": { readonly "item": ItemId; readonly "to": PlayerId } } | { readonly "give-gift": { readonly "gift": Gift; readonly "to": PlayerId } } | { readonly "throw-treat": { readonly "monster": MonsterId; readonly "kind": ItemKindId; readonly "grade": number } } | { readonly "enter-cook-off": { readonly "kind": ItemKindId; readonly "grade": number } } | { readonly "buy": { readonly "vendor": VendorId; readonly "item": ItemKindId; readonly "qty": number } } | { readonly "sell": { readonly "vendor": VendorId; readonly "item": ItemKindId; readonly "qty": number } } | { readonly "take-quest": { readonly "quest": QuestId } } | { readonly "turn-in": { readonly "quest": QuestId } } | { readonly "equip": { readonly "item": ItemId } } | { readonly "light": { readonly "kind": ItemKindId } } | { readonly "use": { readonly "kind": ItemKindId; readonly "grade": number; readonly "on"?: PlayerId | null } } | { readonly "read": { readonly "item": ItemId } } | { readonly "set-skill-slot": { readonly "slot": number; readonly "skill": SkillId } } | { readonly "set-policy": { readonly "policy": Policy } } | { readonly "tell": { readonly "to": PlayerId; readonly "facts": ReadonlyArray<Assertion>; readonly "incidents": ReadonlyArray<IncidentAssertion>; readonly "via"?: StoryletId | null } } | { readonly "propose": { readonly "to": PlayerId; readonly "proposal": Proposal; readonly "via"?: StoryletId | null } } | { readonly "reply": { readonly "message": MessageId; readonly "accept": boolean } } | { readonly "withdraw": { readonly "commitment": CommitmentId } } | "leave-party" | "ask-turn-back" | { readonly "announce-raid": { readonly "boss": BossId; readonly "at": LocationId; readonly "window": Window } } | { readonly "npc-service": { readonly "vendor": VendorId; readonly "service": NpcService; readonly "item": ItemId } } | { readonly "consume": { readonly "kind": ItemKindId; readonly "grade": number } } | { readonly "rent": { readonly "dwelling": DwellingId } } | "move-out" | { readonly "furnish": { readonly "item": ItemId } } | { readonly "stow": { readonly "goods": Bundle } } | { readonly "take": { readonly "goods": Bundle } } | { readonly "name-heir": { readonly "heir"?: PlayerId | null } } | { readonly "collect": { readonly "batch": number } } | { readonly "buy-stock": { readonly "vendor": VendorId; readonly "stock": Stock; readonly "amount": number } } | { readonly "sell-stock": { readonly "vendor": VendorId; readonly "stock": Stock; readonly "amount": number } } | { readonly "belt": { readonly "places": ReadonlyArray<BeltPlace> } } | { readonly "practise": { readonly "open": boolean } } | { readonly "end-apprenticeship": { readonly "with": PlayerId } } | { readonly "guild-constitution": { readonly "rule": GuildRule } } | { readonly "guild-attack-order": { readonly "to": PlayerId; readonly "target": PlayerId } } | { readonly "set-guild-combat-order": { readonly "order": GuildCombatOrder } } | { readonly "guild-bounty": { readonly "target": PlayerId; readonly "amount": number } } | { readonly "register-guild": { readonly "rule": GuildRule } } | "raise-guild-level" | { readonly "let-go": { readonly "member": PlayerId } } | { readonly "appoint": { readonly "member": PlayerId; readonly "power": GuildPower } } | { readonly "guild-policy": { readonly "probation_days": number; readonly "open_admission": boolean; readonly "shelter": boolean } } | { readonly "name-guild-heir": { readonly "heir": PlayerId } } | { readonly "lease-hall": { readonly "dwelling": DwellingId } } | { readonly "pool": { readonly "facts": ReadonlyArray<FactRef> } } | "consult-pool" | { readonly "build-work": { readonly "work": GuildWork; readonly "hall": DwellingId } } | { readonly "choose-standard": { readonly "standard": GuildStandard; readonly "replace"?: GuildStandard | null } } | { readonly "form-squad": { readonly "captain": PlayerId; readonly "members": ReadonlyArray<PlayerId> } } | { readonly "set-aim": { readonly "aim"?: GuildAim | null } } | { readonly "guild-order": { readonly "to": PlayerId; readonly "at": LocationId; readonly "window": Window } } | { readonly "call-meeting": { readonly "challenger": PlayerId } } | { readonly "guild-vote": { readonly "support": boolean } } | { readonly "guild-schism": { readonly "members": ReadonlyArray<PlayerId> } } | { readonly "set-stance": { readonly "group": GroupId; readonly "stance": GuildStance; readonly "until": SimTime } } | { readonly "cast-out": { readonly "member": PlayerId } } | { readonly "found-band": { readonly "to": PlayerId } } | { readonly "leave-group": { readonly "reason": GroupLeaveReason } } | { readonly "group-policy": { readonly "dues": number; readonly "loot": GroupLoot } } | { readonly "give-purse": { readonly "amount": number } } | { readonly "pay-from-purse": { readonly "to": PlayerId; readonly "amount": number } } | { readonly "group-stow": { readonly "goods": Bundle } } | { readonly "group-take": { readonly "goods": Bundle } } | "separate" | { readonly "tell-affair": { readonly "to": PlayerId; readonly "accused": PlayerId; readonly "lover": PlayerId; readonly "claim": boolean } } | { readonly "accuse-affair": { readonly "accused": PlayerId; readonly "lover": PlayerId } } | { readonly "answer-accusation": { readonly "to": PlayerId; readonly "lover": PlayerId; readonly "confess": boolean } } | { readonly "forgive-incident": { readonly "incident": EventId } } | { readonly "admit-fabrication": { readonly "to": PlayerId; readonly "fact": FactRef } } | { readonly "open-counter": { readonly "kind": CounterKind; readonly "menu": ReadonlyArray<MenuLine> } } | { readonly "post-menu": { readonly "menu": ReadonlyArray<MenuLine> } } | "close-counter" | { readonly "order": { readonly "keeper": PlayerId; readonly "kind": ItemKindId; readonly "grade": number } } | "keep-tavern" | "leave-tavern" | { readonly "tavern-credit": { readonly "patrons": ReadonlyArray<PlayerId> } } | { readonly "run-tab": { readonly "amount": number } } | { readonly "tavern-guild": { readonly "guild": boolean } } | { readonly "post-rumours": { readonly "rumours": ReadonlyArray<RumourLine> } } | { readonly "buy-rumour": { readonly "keeper": PlayerId; readonly "fact": FactRef } } | { readonly "make-song": { readonly "subject": PlayerId; readonly "deed": DeedKindId } } | { readonly "review": { readonly "keeper": PlayerId } };

export type Action = { readonly "travel": { readonly "to": LocationId } } | { readonly "rest": { readonly "hours": number } } | { readonly "hunt": { readonly "hours": number } } | "explore" | { readonly "hang-out": { readonly "slot": number } } | { readonly "repair": { readonly "item": ItemId } } | { readonly "write-guide": { readonly "facts": ReadonlyArray<FactRef> } } | { readonly "copy-guide": { readonly "item": ItemId } } | "fight-boss" | { readonly "wait": { readonly "minutes": number } } | { readonly "treat": { readonly "patient": PlayerId; readonly "care"?: Care } } | { readonly "forage": { readonly "hours": number } } | { readonly "rest-to-heal": { readonly "hours": number } } | { readonly "battle-move": { readonly "option": number; readonly "instance": number; readonly "target"?: number | null; readonly "aim"?: string | null } } | { readonly "make": { readonly "recipe": RecipeId; readonly "item"?: ItemId | null; readonly "patient"?: PlayerId | null; readonly "commission"?: CommitmentId | null } } | { readonly "fish": { readonly "water": WaterId; readonly "hours": number } } | { readonly "relax": { readonly "pastime": PastimeId; readonly "hours": number } } | { readonly "picnic": { readonly "moment": MomentId; readonly "food": ItemKindId; readonly "grade": number; readonly "with": PlayerId } } | { readonly "confide": { readonly "to": PlayerId } } | { readonly "keep-wake": { readonly "dead": PlayerId } } | { readonly "relationship": { readonly "commitment": CommitmentId } } | "care-for-spouse" | { readonly "stalk": { readonly "hours": number } } | { readonly "garden": { readonly "plot": PlotId; readonly "work": GardenWork } } | { readonly "keep-counter": { readonly "hours": number } };

export interface ActionOutcome {
  readonly "action": Action;
  readonly "minutes": number;
  readonly "encounters_won": number;
  readonly "damage_taken": number;
  readonly "remedies_used": number;
  readonly "col": number;
  readonly "xp": number;
  readonly "loot": ReadonlyArray<InventoryEntry>;
  readonly "learned": ReadonlyArray<BeliefStatus>;
  readonly "events": ReadonlyArray<string>;
}

export type ActivityCategory = "rest" | "travel" | "combat" | "work" | "social";

export interface AdvanceResult {
  readonly "now": SimInstant;
  readonly "work": number;
  readonly "more_due": boolean;
  readonly "outcomes": ReadonlyArray<InputOutcome>;
  readonly "lifecycle_events": ReadonlyArray<LifecycleEvent>;
  readonly "decisions": ReadonlyArray<DecisionOutcome>;
}

export interface AffairBelief {
  readonly "incident"?: EventId | null;
  readonly "accused": PlayerId;
  readonly "lover": PlayerId;
  readonly "claim": boolean;
  readonly "confidence": Permille;
  readonly "source": AffairSource;
  readonly "learned": SimTime;
  readonly "confronted": boolean;
  readonly "answered": boolean;
  readonly "forgiven": boolean;
  readonly "disclosed": boolean;
}

export type AffairSource = "participant" | { readonly "observation": { readonly "event": EventId } } | { readonly "disclosure": { readonly "speaker": PlayerId; readonly "event": EventId } } | { readonly "rumor": { readonly "speaker": PlayerId; readonly "event": EventId } };

export interface AnswerCount {
  readonly "accepted": number;
  readonly "refused": number;
  readonly "unanswered": number;
}

export interface Answers {
  readonly "commercial": AnswerCount;
  readonly "practical": AnswerCount;
  readonly "social": AnswerCount;
  readonly "information": AnswerCount;
  readonly "command": AnswerCount;
}

export interface ApprenticeshipStatus {
  readonly "term": CommitmentId;
  readonly "master": PlayerId;
  readonly "apprentice": PlayerId;
  readonly "skill": SkillId;
  readonly "fee": number;
  readonly "began": SimTime;
  readonly "ends": SimTime;
  readonly "lessons": number;
  readonly "last_lesson_day"?: number | null;
}

export interface ArmorStatus {
  readonly "head"?: EquipmentStatus | null;
  readonly "torso"?: EquipmentStatus | null;
  readonly "arms"?: EquipmentStatus | null;
  readonly "legs"?: EquipmentStatus | null;
  readonly "shield"?: EquipmentStatus | null;
}

export interface Assertion {
  readonly "cite_source"?: boolean;
  readonly "fact": FactRef;
  readonly "value"?: number | null;
}

export interface AssumptionStatus {
  readonly "fact": FactRef;
  readonly "value": number;
  readonly "confidence_min": Permille;
}

export interface AtLeisure {
  readonly "player": PlayerId;
  readonly "pastime": PastimeId;
}

export type AttackSituation = "defense" | "vengeance" | "witness" | "desperation" | "order" | "break" | "bounty" | "evil";

export type AuthorityGeneration = number & { readonly [wireBrand]: "AuthorityGeneration" };

export type BackgroundId = number & { readonly [wireBrand]: "BackgroundId" };

export interface BarredRoute {
  readonly "to": LocationId;
  readonly "by"?: BossId | null;
}

export interface BatchStatus {
  readonly "batch": number;
  readonly "recipe": RecipeId;
  readonly "at": LocationId;
  readonly "grade": number;
  readonly "ready": SimTime;
}

export interface BattleAbilitySource {
  readonly "instance": number;
  readonly "generation": number;
  readonly "clock": number;
  readonly "part"?: number | null;
  readonly "part_name"?: string | null;
  readonly "hands": number;
}

export type BattleCondition = "wounded" | "crippled" | "gone";

export interface BattleGauge {
  readonly "name": string;
  readonly "current": number;
  readonly "maximum": number;
}

export interface BattleIntent {
  readonly "detail"?: BattleObservedActionSource | null;
  readonly "clock"?: number | null;
  readonly "source": number;
  readonly "cue": string;
  readonly "specificity": number;
  readonly "ability"?: string | null;
  readonly "lands_in"?: number | null;
  readonly "at_me": boolean;
}

export interface BattleObservedActionSource {
  readonly "clock": number;
  readonly "part"?: number | null;
  readonly "hands": number;
}

export interface BattleOption {
  readonly "sources": ReadonlyArray<BattleAbilitySource>;
  readonly "ability": string;
  readonly "target_group": number;
}

export interface BattleOptionTarget {
  readonly "actor"?: number | null;
  readonly "parts": ReadonlyArray<BattleTargetPart>;
  readonly "aims": ReadonlyArray<string>;
}

export interface BattleOrder {
  readonly "by"?: number | null;
  readonly "kind": BattleOrderKind;
  readonly "authority": number;
}

export type BattleOrderKind = { readonly "focus-target": number } | { readonly "focus-part": string } | { readonly "retreat-at": number } | "hold-rear";

export type BattleOrderScope = "side" | "recipients";

export interface BattleOther {
  readonly "visible": boolean;
  readonly "postures": ReadonlyArray<BattleSourcePosture>;
  readonly "actor": number;
  readonly "name": string;
  readonly "kind": string;
  readonly "health": number;
  readonly "health_bands": number;
  readonly "out": boolean;
  readonly "distance": number;
  readonly "engaged_with_me": boolean;
  readonly "guarding": boolean;
  readonly "open": boolean;
  readonly "hurt_parts": ReadonlyArray<BattlePart>;
}

export interface BattlePart {
  readonly "name": string;
  readonly "condition": BattleCondition;
}

export interface BattlePartStatus {
  readonly "name": string;
  readonly "part": number;
  readonly "part_name": string;
  readonly "stacks": number;
  readonly "ends_in"?: number | null;
}

export interface BattleRequest {
  readonly "encounter": number;
  readonly "actor": number;
  readonly "tick": number;
  readonly "self": BattleSelf;
  readonly "allies": ReadonlyArray<BattleOther>;
  readonly "enemies": ReadonlyArray<BattleOther>;
  readonly "intents": ReadonlyArray<BattleIntent>;
  readonly "target_groups": ReadonlyArray<ReadonlyArray<BattleOptionTarget>>;
  readonly "options": ReadonlyArray<BattleOption>;
}

export interface BattleSelf {
  readonly "clock": number;
  readonly "order_scope": BattleOrderScope;
  readonly "orders": ReadonlyArray<BattleOrder>;
  readonly "incoming_switch"?: number | null;
  readonly "switch_enemy"?: number | null;
  readonly "gauges": ReadonlyArray<BattleGauge>;
  readonly "statuses": ReadonlyArray<string>;
  readonly "part_statuses": ReadonlyArray<BattlePartStatus>;
  readonly "hurt_parts": ReadonlyArray<BattlePart>;
  readonly "morale": string;
  readonly "band": number;
}

export interface BattleSourcePosture {
  readonly "clock": number;
  readonly "part"?: number | null;
  readonly "phase": string;
}

export interface BattleTargetPart {
  readonly "id": number;
  readonly "name": string;
}

export interface BedQuote {
  readonly "bed": Lodging;
  readonly "fee": number;
  readonly "comfort": number;
}

export type BeliefSource = "observed" | { readonly "registry": { readonly "location": LocationId } } | { readonly "told": { readonly "source": PlayerId } } | { readonly "guide": { readonly "author": PlayerId; readonly "item": ItemId } };

export interface BeliefStatus {
  readonly "retained_confidence": Permille;
  readonly "evidence": EvidenceStatus;
  readonly "fact": FactRef;
  readonly "value": number;
  readonly "confidence": Permille;
  readonly "source": BeliefSource;
  readonly "learned": SimTime;
  readonly "last_confirmed": SimTime;
  readonly "hops": number;
}

export interface BeltPlace {
  readonly "kind": ItemKindId;
  readonly "grade": number;
}

export type BossId = number & { readonly [wireBrand]: "BossId" };

export type BoundStep = { readonly "action": Action } | { readonly "repeat": { readonly "action": Action; readonly "until": Condition; readonly "goal": GoalKindId; readonly "target": number } } | { readonly "act": Act } | { readonly "attend": { readonly "commitment": CommitmentId } } | { readonly "pending": { readonly "method": MethodId; readonly "step": number; readonly "goal": GoalKindId; readonly "target": number } };

export type BribePurpose = { readonly "silence": { readonly "fact": FactRef } } | { readonly "false-witness": { readonly "fact": FactRef; readonly "value": number } } | { readonly "vote": { readonly "group": GroupId; readonly "candidate": PlayerId } } | { readonly "blind-eye": { readonly "group": GroupId } };

export interface BridgeError {
  readonly "category": BridgeErrorCategory;
  readonly "retryable": boolean;
  readonly "message": string;
}

export type BridgeErrorCategory = "invalid-input" | "missing-profile" | "stale-control" | "conflict" | "expired-opportunity" | "incompatible-version" | "busy" | "unavailable-writer" | "missing-resource" | "internal";

export interface BridgeIdentity {
  readonly "release": Digest;
  readonly "actor": PlayerId;
  readonly "generation": AuthorityGeneration;
  readonly "position": string;
}

export type BridgeOperation = { readonly "profile": { readonly "profile": string } } | { readonly "observe": { readonly "profile": string } } | { readonly "opportunities": { readonly "profile": string } } | { readonly "submit-turn": { readonly "profile": string; readonly "request_id": string; readonly "command": Command } } | { readonly "set-standing-plan": { readonly "profile": string; readonly "request_id": string; readonly "command": Command } } | { readonly "get-receipt": { readonly "profile": string; readonly "request_id": string } } | { readonly "events": { readonly "profile": string; readonly "cursor"?: EventCursor | null; readonly "limit": number } } | { readonly "join": { readonly "profile": string; readonly "request_id": string } };

export type BridgePayload = { readonly "profile": { readonly "identity": BridgeIdentity; readonly "active": boolean } } | { readonly "observation": { readonly "identity": BridgeIdentity; readonly "now": SimInstant; readonly "observation": Observation; readonly "opportunities": ReadonlyArray<SessionOpportunity> } } | { readonly "opportunities": { readonly "identity": BridgeIdentity; readonly "opportunities": ReadonlyArray<SessionOpportunity> } } | { readonly "receipt": { readonly "identity": BridgeIdentity; readonly "receipt": Receipt } } | { readonly "events": { readonly "identity": BridgeIdentity; readonly "events": ReadonlyArray<Event>; readonly "cursor"?: EventCursor | null } } | { readonly "join": { readonly "receipt": JoinReceipt } };

export interface BridgeRequest {
  readonly "protocol": number;
  readonly "realm": string;
  readonly "operation": BridgeOperation;
}

export interface BridgeResponse {
  readonly "protocol": number;
  readonly "realm": string;
  readonly "result": { readonly Ok: BridgePayload } | { readonly Err: BridgeError };
}

export interface Bundle {
  readonly "goods": ReadonlyArray<Good>;
}

export interface BuybackQuote {
  readonly "kind": ItemKindId;
  readonly "unit_price": number;
}

export type Care = "own" | { readonly "medic": { readonly "medic": PlayerId } } | "town";

export interface CareQuote {
  readonly "visit": number;
  readonly "staunch": number;
  readonly "cures": ReadonlyArray<number>;
  readonly "quality": number;
}

export type CareerId = number & { readonly [wireBrand]: "CareerId" };

export interface Clock {
  readonly "day": number;
  readonly "minute_of_day": number;
}

export type ComfortFoodId = number & { readonly [wireBrand]: "ComfortFoodId" };

export interface Command {
  readonly "actor": PlayerId;
  readonly "generation": AuthorityGeneration;
  readonly "not_before": SimInstant;
  readonly "expires"?: SimInstant | null;
  readonly "intent": Intent;
}

export type CommitmentId = number & { readonly [wireBrand]: "CommitmentId" };

export type CommitmentState = "proposed" | "accepted" | "active" | "kept" | "broken" | "withdrawn" | "refused" | "expired";

export interface CommitmentStatus {
  readonly "id": CommitmentId;
  readonly "proposer": PlayerId;
  readonly "recipient": PlayerId;
  readonly "proposal": Proposal;
  readonly "state": CommitmentState;
  readonly "obligations": ReadonlyArray<ObligationStatus>;
  readonly "offered_items": ReadonlyArray<OfferedItem>;
  readonly "window"?: Window | null;
  readonly "location"?: LocationId | null;
}

export type Condition = "boss-defeated" | "craft-unslotted" | "creel-full" | "fatigue-high" | "friend-unavailable" | "knowledge-sales-at-least" | "known-locations-at-least" | "level-at-least" | "location-known" | "no-profitable-trade" | "no-safe-hunting-zone" | "no-upgrade-path" | "nothing-sellable" | "ongoing" | "owns-target-item" | "proficiency-at-least" | "quest-items-owned" | "raid-level-ready" | "source-exhausted" | "upgrade-materials-owned" | "wallet-at-least" | "weapon-plus-at-least" | "game-bag-full";

export type ConditionId = number & { readonly [wireBrand]: "ConditionId" };

export interface ConditionStatus {
  readonly "kind": ConditionId;
  readonly "grade": number;
  readonly "until": SimTime;
}

export type ConsiderationId = number & { readonly [wireBrand]: "ConsiderationId" };

export interface CookOffStatus {
  readonly "judged_at": SimTime;
  readonly "entrants": number;
  readonly "entered": boolean;
}

export type CounterKind = "house" | "stall" | "bar";

export interface CounterQuote {
  readonly "keeper": PlayerId;
  readonly "kind": CounterKind;
  readonly "servings": ReadonlyArray<CounterServing>;
  readonly "places": number;
  readonly "rumours"?: ReadonlyArray<RumourLine>;
}

export interface CounterServing {
  readonly "kind": ItemKindId;
  readonly "grade": number;
  readonly "qty": number;
  readonly "price": number;
  readonly "mixed"?: boolean;
}

export interface CounterStatus {
  readonly "at": LocationId;
  readonly "kind": CounterKind;
  readonly "menu": ReadonlyArray<MenuLine>;
  readonly "shift": number;
  readonly "served": number;
  readonly "takings": number;
  readonly "rumours"?: ReadonlyArray<RumourLine>;
}

export interface CounterVisit {
  readonly "keeper": PlayerId;
  readonly "kind": ItemKindId;
  readonly "grade": number;
  readonly "day": number;
}

export interface CourtshipStatus {
  readonly "partner": PlayerId;
  readonly "dates": number;
  readonly "last_date": SimTime;
  readonly "last_intimacy"?: SimTime | null;
}

export interface CrimeBoard {
  readonly "accused": ReadonlyArray<FactRef>;
  readonly "attempted_today": boolean;
  readonly "postings": ReadonlyArray<CrimePosting>;
  readonly "wanted": ReadonlyArray<ReadonlyArray<WantedEntry>>;
  readonly "thefts": ReadonlyArray<TheftChoice>;
}

export interface CrimePosting {
  readonly "id": PostingId;
  readonly "person": PlayerId;
  readonly "location": LocationId;
  readonly "accusers": ReadonlyArray<PlayerId>;
  readonly "weight": number;
}

export type CropId = number & { readonly [wireBrand]: "CropId" };

export interface CropStatus {
  readonly "crop": CropId;
  readonly "owner": PlayerId;
  readonly "sown": SimTime;
  readonly "ready": SimTime;
  readonly "tended": SimTime;
  readonly "care": Permille;
}

export interface DecisionOutcome {
  readonly "at": SimInstant;
  readonly "actor": PlayerId;
  readonly "opportunity"?: number | null;
  readonly "standing": boolean;
  readonly "result": { readonly Ok: TurnReport } | { readonly Err: string };
}

export type DeedKindId = number & { readonly [wireBrand]: "DeedKindId" };

export type Digest = string & { readonly [wireBrand]: "Digest" };

export type DuelTerms = "first-blood" | "half" | "death";

export type DwellingId = number & { readonly [wireBrand]: "DwellingId" };

export interface DwellingQuote {
  readonly "dwelling": DwellingId;
  readonly "tenants": ReadonlyArray<PlayerId>;
  readonly "vacant": number;
  readonly "open": boolean;
  readonly "due": number;
  readonly "weekly": number;
  readonly "left": ReadonlyArray<Good>;
}

export interface EncounterContext {
  readonly "episode": EpisodeId;
  readonly "index": number;
  readonly "generation": number;
  readonly "clock": number;
  readonly "clock_generation": number;
  readonly "ready_tick": number;
}

export type EncounterPolicy = "avoid-stronger" | "take-weaker" | "always-fight";

export type EpisodeId = number & { readonly [wireBrand]: "EpisodeId" };

export interface EquipmentStatus {
  readonly "item": ItemId;
  readonly "kind": ItemKindId;
  readonly "plus": number;
  readonly "durability": number;
  readonly "grade": number;
}

export interface EstateQuote {
  readonly "vendor": VendorId;
  readonly "kind": ItemKindId;
  readonly "item"?: ItemId | null;
  readonly "qty": number;
  readonly "price": number;
}

export interface Event {
  readonly "id": string;
  readonly "payload": PublicationPayload;
}

export type EventCursor = string;

export type EventId = number & { readonly [wireBrand]: "EventId" };

export interface EvidenceId {
  readonly "actor": PlayerId;
  readonly "at": SimTime;
}

export interface EvidenceStatus {
  readonly "known_origin"?: EvidenceId | null;
  readonly "observed_at"?: SimTime | null;
  readonly "received"?: EvidenceId | null;
  readonly "prior_receipts": readonly [EvidenceId | null, EvidenceId | null, EvidenceId | null, EvidenceId | null];
  readonly "support": readonly [EvidenceId | null, EvidenceId | null, EvidenceId | null, EvidenceId | null];
  readonly "repetitions": number;
  readonly "observed_remainder": number;
}

export type Facing = "north" | "east" | "south" | "west";

export type FactKindId = number & { readonly [wireBrand]: "FactKindId" };

export interface FactRef {
  readonly "kind": FactKindId;
  readonly "a": number;
  readonly "b": number;
}

export type Failure = "target-unavailable" | "not-at-location" | "not-allowed-here" | "unknown-route" | "insufficient-col" | "missing-items" | "missing-skill" | "weapon-broken" | "party-full" | "boss-engaged" | "lie-not-allowed" | "invalid-params" | "no-room" | "boss-fallen" | "route-barred" | "harmful-food" | "too-far";

export type FameRung = "unknown" | "heard-of-here" | "known-on-floor" | "known-everywhere";

export type FeastDayId = number & { readonly [wireBrand]: "FeastDayId" };

export type FightMode = "habit" | "by-hand";

export interface FirstStatus {
  readonly "subject": JournalSubject;
  readonly "day": number;
}

export interface GameHere {
  readonly "game": GameId;
  readonly "head": number;
}

export type GameId = number & { readonly [wireBrand]: "GameId" };

export type GardenWork = { readonly "sow": { readonly "seed": ItemKindId } } | "tend" | "harvest";

export interface GatewayCommand {
  readonly "protocol": number;
  readonly "command": Command;
}

export interface GatewayEnvelope {
  readonly "protocol": number;
  readonly "realm"?: string | null;
  readonly "result": GatewayResult;
}

export interface GatewayFailure {
  readonly "category": BridgeErrorCategory;
  readonly "message": string;
}

export type GatewayResult = { readonly "ok": BridgePayload } | { readonly "err": GatewayFailure };

export type Gender = "man" | "woman";

export type Gift = { readonly "food": { readonly "kind": ItemKindId; readonly "grade": number } } | { readonly "keepsake": { readonly "item": ItemId } };

export interface GoalAbandonStatus {
  readonly "condition": number;
  readonly "since": SimTime;
}

export type GoalKindId = number & { readonly [wireBrand]: "GoalKindId" };

export type GoalOrigin = { readonly "career": CareerId } | { readonly "event": EventId } | { readonly "commitment": CommitmentId } | { readonly "relationship": PlayerId };

export interface GoalStatus {
  readonly "kind": GoalKindId;
  readonly "origin": GoalOrigin;
  readonly "target": number;
  readonly "priority": number;
  readonly "progress": Permille;
  readonly "failures": number;
  readonly "abandonment": ReadonlyArray<GoalAbandonStatus>;
  readonly "created": SimTime;
}

export type Good = { readonly "col": { readonly "amount": number } } | { readonly "items": { readonly "kind": ItemKindId; readonly "qty": number } } | { readonly "item": { readonly "item": ItemId } } | { readonly "fact": { readonly "fact": FactRef } } | { readonly "stock": { readonly "stock": Stock; readonly "amount": number } } | { readonly "graded": { readonly "kind": ItemKindId; readonly "grade": number; readonly "qty": number } } | { readonly "parts": { readonly "part": Part; readonly "qty": number } };

export interface Graded {
  readonly "kind": ItemKindId;
  readonly "grade": number;
  readonly "qty": number;
}

export type GroupId = number & { readonly [wireBrand]: "GroupId" };

export type GroupLeaveReason = "cost" | "leader" | "company" | "fear" | "death" | "dismissed" | "dissolved";

export type GroupLoot = "by-turn" | "by-claim" | "to-the-store";

export interface GroupStatus {
  readonly "group": GroupId;
  readonly "name": string;
  readonly "leader"?: PlayerId | null;
  readonly "members": ReadonlyArray<PlayerId>;
  readonly "purse": number;
  readonly "dues": number;
  readonly "owed": number;
  readonly "loot": GroupLoot;
  readonly "address": LocationId;
  readonly "loot_due": ReadonlyArray<ItemId>;
  readonly "store": ReadonlyArray<Lot>;
  readonly "guild": GuildStatus;
}

export type GuildAim = { readonly "boss": BossId } | { readonly "chart": LocationId } | { readonly "purse": number } | { readonly "recruits": number };

export interface GuildBuiltWork {
  readonly "kind": GuildWork;
  readonly "hall": DwellingId;
  readonly "built": SimTime;
  readonly "lit": boolean;
}

export interface GuildCombatCommand {
  readonly "issuer": PlayerId;
  readonly "order": GuildCombatOrder;
  readonly "expires": SimTime;
  readonly "squad"?: PlayerId | null;
}

export type GuildCombatOrder = "focus-target" | "hold-rear" | { readonly "retreat-at": Permille };

export interface GuildMeeting {
  readonly "proposed_rule"?: GuildRule | null;
  readonly "challenger": PlayerId;
  readonly "opened": SimTime;
  readonly "until": SimTime;
  readonly "votes": ReadonlyArray<readonly [PlayerId, boolean]>;
}

export interface GuildOfficer {
  readonly "person": PlayerId;
  readonly "power": GuildPower;
}

export type GuildPower = "treasurer" | "quartermaster" | "recruiter" | "marshal" | "loremaster" | "steward";

export type GuildRank = "leader" | "officer" | "captain" | "member" | "recruit";

export interface GuildRegistryEntry {
  readonly "leader"?: PlayerId | null;
  readonly "group": GroupId;
  readonly "name": string;
  readonly "level": number;
  readonly "prestige": number;
  readonly "red": boolean;
}

export interface GuildRelation {
  readonly "group": GroupId;
  readonly "stance": GuildStance;
  readonly "until": SimTime;
  readonly "promise"?: CommitmentId | null;
}

export type GuildRule = "founder" | "council" | "assembly" | "blade";

export interface GuildSquad {
  readonly "captain": PlayerId;
  readonly "members": ReadonlyArray<PlayerId>;
}

export type GuildStance = "neutral" | "pact" | "feud" | "merger";

export type GuildStandard = "shield-wall" | "switch-drill" | "no-one-left-behind" | "scouts-eyes" | "one-voice" | "quartermaster" | "iron-discipline" | "fellowship" | "hunters" | "long-road" | "open-hand" | "blood-oath";

export interface GuildStanding {
  readonly "legitimacy": number;
  readonly "dependency": number;
  readonly "coercion": number;
  readonly "outside_option"?: LocationId | null;
  readonly "total": number;
  readonly "benefits": number;
  readonly "costs": number;
  readonly "leader": number;
  readonly "grievances": number;
  readonly "name": number;
}

export interface GuildStatus {
  readonly "level": number;
  readonly "capacity": number;
  readonly "prestige": number;
  readonly "registration_shortfall": number;
  readonly "registration_members": number;
  readonly "registration_fee": number;
  readonly "rule": GuildRule;
  readonly "officers": ReadonlyArray<GuildOfficer>;
  readonly "halls": ReadonlyArray<DwellingId>;
  readonly "works": ReadonlyArray<GuildBuiltWork>;
  readonly "combat_commands": ReadonlyArray<GuildCombatCommand>;
  readonly "standards": ReadonlyArray<GuildStandard>;
  readonly "standards_changed"?: SimTime | null;
  readonly "squads": ReadonlyArray<GuildSquad>;
  readonly "aim"?: GuildAim | null;
  readonly "probation_days": number;
  readonly "open_admission": boolean;
  readonly "shelter": boolean;
  readonly "red": boolean;
  readonly "rank": GuildRank;
  readonly "attack_order"?: readonly [PlayerId, PlayerId] | null;
  readonly "knowledge_day": number;
  readonly "standing": GuildStanding;
  readonly "backing"?: PlayerId | null;
  readonly "grievances": ReadonlyArray<readonly [SimTime, number]>;
  readonly "meeting"?: GuildMeeting | null;
  readonly "stances": ReadonlyArray<GuildRelation>;
  readonly "pool_count": number;
  readonly "missed_fees": number;
  readonly "next_level_fee"?: number | null;
  readonly "next_level_mark"?: number | null;
}

export type GuildWork = "mess" | "dormitory" | "bathhouse" | "infirmary" | "forge" | "workshop" | "kitchen" | "still-room" | "library" | "yard" | "vault" | "war-room" | "memorial" | "trophy-hall" | "cellar" | "soup-kitchen";

export type HabitId = number & { readonly [wireBrand]: "HabitId" };

export interface HabitStatus {
  readonly "kind": HabitId;
  readonly "level": number;
}

export interface HandedDown {
  readonly "recipe": RecipeId;
  readonly "from": PlayerId;
  readonly "event": EventId;
  readonly "hands": number;
  readonly "cooked": boolean;
}

export interface HomeStatus {
  readonly "dwelling": DwellingId;
  readonly "housemates": ReadonlyArray<PlayerId>;
  readonly "paid_through_day": number;
  readonly "share": number;
  readonly "missed": number;
  readonly "owed": number;
  readonly "nights_away": number;
  readonly "comfort": number;
  readonly "furnishings": ReadonlyArray<ItemId>;
  readonly "store": ReadonlyArray<Lot>;
  readonly "places": number;
  readonly "places_used": number;
}

export interface HouseEventHere {
  readonly "slot": number;
  readonly "pastime": PastimeId;
}

export interface HouseVisits {
  readonly "keeper": PlayerId;
  readonly "visits": number;
  readonly "last_day": number;
  readonly "left": boolean;
}

export interface Hurt {
  readonly "bleeding": boolean;
  readonly "open": number;
  readonly "dressing": number;
  readonly "unset": boolean;
  readonly "infection": number;
}

export interface Impression {
  readonly "impression": ImpressionId;
  readonly "about": PlayerId;
  readonly "support": readonly [IncidentRef | null, IncidentRef | null, IncidentRef | null, IncidentRef | null];
}

export type ImpressionId = number & { readonly [wireBrand]: "ImpressionId" };

export interface InboxMessage {
  readonly "id": MessageId;
  readonly "from": PlayerId;
  readonly "time": SimTime;
  readonly "content": MessageContent;
  readonly "via"?: StoryletId | null;
  readonly "appeal": number;
}

export interface Incident {
  readonly "kind": IncidentKindId;
  readonly "doer": PlayerId;
  readonly "target"?: PlayerId | null;
  readonly "day": number;
  readonly "place"?: LocationId | null;
  readonly "source": IncidentSource;
  readonly "evidence": EvidenceStatus;
  readonly "confidence": Permille;
  readonly "hops": number;
  readonly "learned": SimTime;
  readonly "status": IncidentStatus;
}

export interface IncidentAssertion {
  readonly "incident": IncidentRef;
  readonly "doer"?: PlayerId | null;
}

export type IncidentKindId = number & { readonly [wireBrand]: "IncidentKindId" };

export interface IncidentRef {
  readonly "kind": IncidentKindId;
  readonly "doer": PlayerId;
  readonly "target"?: PlayerId | null;
  readonly "day": number;
}

export type IncidentSource = "took-part" | "saw" | { readonly "told": { readonly "by": PlayerId } } | { readonly "read": { readonly "item": ItemId } } | { readonly "board": { readonly "location": LocationId } };

export type IncidentStatus = "held" | "contested" | "withdrawn";

export interface InjuryStatus {
  readonly "part": number;
  readonly "part_name": string;
  readonly "wound"?: string | null;
  readonly "severity": number;
  readonly "permanent": boolean;
  readonly "needs_treatment": boolean;
  readonly "treated": boolean;
  readonly "support_until"?: SimTime | null;
  readonly "open": boolean;
  readonly "dressing": number;
  readonly "infected": boolean;
  readonly "severable": boolean;
  readonly "prosthetic"?: ItemId | null;
  readonly "limb"?: ItemKindId | null;
  readonly "mends"?: SimTime | null;
}

export interface InnQuote {
  readonly "fee": number;
  readonly "minutes": number;
}

export interface InputOutcome {
  readonly "order": number;
  readonly "at": SimInstant;
  readonly "stage": InputStage;
  readonly "result": { readonly ok: TurnReport | null } | { readonly err: string };
}

export type InputStage = "scheduled" | "applied" | "rejected" | "superseded";

export type Intent = { readonly "act": { readonly "opportunity": number; readonly "turn": Turn } } | { readonly "set-plan": { readonly "plan": StandingPlan } } | { readonly "move": { readonly "scene": SceneId; readonly "to": TilePoint } };

export interface IntentionStatus {
  readonly "goal": number;
  readonly "method": MethodId;
  readonly "step": number;
  readonly "steps": ReadonlyArray<BoundStep>;
  readonly "last_step_at": SimTime;
  readonly "assumptions": ReadonlyArray<AssumptionStatus>;
  readonly "utility": number;
  readonly "started": SimTime;
  readonly "protected_until": SimTime;
  readonly "failures": number;
  readonly "reasons": ReadonlyArray<Reason>;
}

export interface InventoryEntry {
  readonly "item"?: ItemId | null;
  readonly "kind": ItemKindId;
  readonly "qty": number;
  readonly "plus": number;
  readonly "durability": number;
  readonly "grade": number;
}

export type ItemId = number & { readonly [wireBrand]: "ItemId" };

export type ItemKindId = number & { readonly [wireBrand]: "ItemKindId" };

export interface ItemRequirement {
  readonly "kind": ItemKindId;
  readonly "qty": number;
}

export type JoinReceipt = { readonly "admitted": { readonly "request_id": string; readonly "identity": BridgeIdentity } } | { readonly "refused": { readonly "request_id": string; readonly "reason": JoinRefusal } };

export type JoinRefusal = "profile-used" | "capacity" | "no-name" | "realm-ended";

export type JournalSubject = { readonly "moment": MomentId } | { readonly "dish": ItemKindId } | { readonly "fish": ItemKindId } | { readonly "plant": ItemKindId } | { readonly "place": LocationId } | { readonly "song": MomentId } | { readonly "keepsake": MomentId };

export interface KeepsakeStatus {
  readonly "item": ItemId;
  readonly "moment": MomentId;
  readonly "title": string;
  readonly "given": boolean;
}

export interface KeptTavern {
  readonly "town": LocationId;
  readonly "since": SimTime;
  readonly "rent": number;
  readonly "paid_through_day": number;
  readonly "takings": readonly [number, number];
  readonly "short_weeks": number;
  readonly "credit": ReadonlyArray<PlayerId>;
  readonly "guild"?: GroupId | null;
  readonly "regulars": ReadonlyArray<RegularStatus>;
}

export interface KnownMoment {
  readonly "moment": MomentId;
  readonly "title": string;
  readonly "describe": string;
  readonly "first_finder"?: PlayerId | null;
  readonly "name"?: string | null;
  readonly "can_name": boolean;
}

export interface LarderStatus {
  readonly "pantry": ReadonlyArray<Graded>;
  readonly "last_meals": ReadonlyArray<ItemKindId>;
  readonly "drunk_today": number;
  readonly "remembered"?: ReadonlyArray<RememberedMeal>;
  readonly "signature"?: ItemKindId | null;
  readonly "houses"?: ReadonlyArray<HouseVisits>;
  readonly "last_counter"?: CounterVisit | null;
}

export interface LeisureStatus {
  readonly "lifestyle": ReadonlyArray<SheetTrait>;
  readonly "recent": ReadonlyArray<PastimeDone>;
  readonly "minutes_today": number;
  readonly "withdrawn_until"?: number | null;
  readonly "mourning_until"?: number | null;
  readonly "outing"?: OutingStatus | null;
  readonly "asked_day"?: number | null;
}

export interface LifecycleEvent {
  readonly "sequence": number;
  readonly "normalized_order": number;
  readonly "actor": PlayerId;
  readonly "generation": AuthorityGeneration;
  readonly "opportunity": number;
  readonly "at": SimInstant;
  readonly "outcome": LifecycleOutcome;
}

export type LifecycleInterruption = "activity-interrupted" | "death";

export type LifecycleOutcome = { readonly "started": { readonly "episode": EpisodeId; readonly "participants": ReadonlyArray<PlayerId>; readonly "report": TurnReport } } | { readonly "completed": { readonly "episode": EpisodeId; readonly "participants": ReadonlyArray<PlayerId>; readonly "report": TurnReport; readonly "evidence": ActionOutcome } } | { readonly "interrupted": { readonly "episode": EpisodeId; readonly "participants": ReadonlyArray<PlayerId>; readonly "report": TurnReport; readonly "reason": LifecycleInterruption } } | { readonly "immediate": { readonly "episode"?: EpisodeId | null; readonly "report": TurnReport } } | { readonly "refused": { readonly "reason": LifecycleRefusal } };

export interface LifecyclePage {
  readonly "events": ReadonlyArray<LifecycleEvent>;
  readonly "oldest_sequence": number;
  readonly "next_sequence": number;
}

export type LifecycleRefusal = { readonly "input": { readonly "reason": string } } | { readonly "turn": { readonly "report": TurnReport } } | "superseded" | { readonly "combat-fallback": { readonly "reason": string } };

export interface LocalCare {
  readonly "healer"?: CareQuote | null;
  readonly "practices": ReadonlyArray<PracticeQuote>;
}

export interface LocalHousing {
  readonly "beds": ReadonlyArray<BedQuote>;
  readonly "dwellings": ReadonlyArray<DwellingQuote>;
  readonly "estate": ReadonlyArray<EstateQuote>;
}

export interface LocalLeisure {
  readonly "market_day": boolean;
  readonly "feast"?: FeastDayId | null;
  readonly "pastimes": ReadonlyArray<PastimeOffer>;
  readonly "at_leisure": ReadonlyArray<AtLeisure>;
  readonly "withdrawn": ReadonlyArray<PlayerId>;
  readonly "cook_off"?: CookOffStatus | null;
}

export interface LocalLife {
  readonly "weather": Weather;
  readonly "waters": ReadonlyArray<WaterHere>;
  readonly "market"?: StockQuotes | null;
  readonly "housing": LocalHousing;
  readonly "stations": ReadonlyArray<StationQuote>;
  readonly "leisure": LocalLeisure;
  readonly "care"?: LocalCare;
  readonly "game"?: ReadonlyArray<GameHere>;
  readonly "counters"?: ReadonlyArray<CounterQuote>;
  readonly "tavern"?: TavernHere | null;
  readonly "songs"?: ReadonlyArray<SongHere>;
  readonly "soup_kitchens"?: ReadonlyArray<GroupId>;
}

export interface LocalPerception {
  readonly "crime": CrimeBoard;
  readonly "location": LocationId;
  readonly "inn"?: InnQuote | null;
  readonly "players": ReadonlyArray<PerceivedPlayer>;
  readonly "vendors": ReadonlyArray<VendorStatus>;
  readonly "quest_givers": ReadonlyArray<QuestStatus>;
  readonly "landmarks": ReadonlyArray<string>;
  readonly "routes": ReadonlyArray<RouteStatus>;
  readonly "barred": ReadonlyArray<BarredRoute>;
  readonly "life": LocalLife;
}

export type LocationId = number & { readonly [wireBrand]: "LocationId" };

export type Lodging = "rough" | "bunk" | "room";

export interface LossStatus {
  readonly "deceased": PlayerId;
  readonly "learned": SimTime;
  readonly "event": EventId;
  readonly "bond": number;
  readonly "acute_until": number;
  readonly "supported"?: EventId | null;
}

export interface Lot {
  readonly "by": PlayerId;
  readonly "good": Good;
}

export interface MakingStatus {
  readonly "stocks": readonly [number, number, number, number, number];
  readonly "parts": readonly [number, number, number, number, number];
  readonly "recipes": ReadonlyArray<RecipeId>;
  readonly "batches": ReadonlyArray<BatchStatus>;
  readonly "plots": ReadonlyArray<PlotStatus>;
  readonly "apprenticeships": ReadonlyArray<ApprenticeshipStatus>;
  readonly "handed_down": ReadonlyArray<HandedDown>;
}

export interface MapStatus {
  readonly "places": ReadonlyArray<LocationId>;
  readonly "ways": ReadonlyArray<MapWay>;
}

export interface MapWay {
  readonly "from": LocationId;
  readonly "to": LocationId;
  readonly "minutes": number;
  readonly "open": boolean;
}

export type Mark = "clear" | "orange" | "red";

export type MarriageEnd = "separation" | "death";

export type MarriageId = number & { readonly [wireBrand]: "MarriageId" };

export interface MarriageStatus {
  readonly "exclusive": boolean;
  readonly "id": MarriageId;
  readonly "first_spouse": PlayerId;
  readonly "second_spouse": PlayerId;
  readonly "began": SimTime;
  readonly "ended"?: readonly [SimTime, MarriageEnd] | null;
}

export type MealMemory = { readonly "with-loved": { readonly "loved": PlayerId } } | { readonly "after-boss": { readonly "boss": BossId } } | { readonly "cook-off-won": { readonly "feast": FeastDayId } };

export interface MedicineStatus {
  readonly "kit"?: Graded | null;
  readonly "practice"?: LocationId | null;
  readonly "hand": number;
}

export interface MemoryStatus {
  readonly "kind": string;
  readonly "event": EventId;
  readonly "time": SimTime;
  readonly "weight": number;
  readonly "text": string;
}

export interface MenuLine {
  readonly "kind": ItemKindId;
  readonly "price": number;
}

export type MessageContent = { readonly "proposal": Proposal } | { readonly "information": ReadonlyArray<BeliefStatus> } | { readonly "reply": { readonly "message": MessageId; readonly "accept": boolean } };

export type MessageId = number & { readonly [wireBrand]: "MessageId" };

export type MethodId = number & { readonly [wireBrand]: "MethodId" };

export interface MindStatus {
  readonly "traits": ReadonlyArray<TraitStatus>;
  readonly "career"?: CareerId | null;
  readonly "career_since": SimTime;
  readonly "candidate_career"?: CareerId | null;
  readonly "candidate_reviews": number;
  readonly "last_review_day"?: number | null;
  readonly "recent_shock"?: ShockStatus | null;
  readonly "unproductive_training": ReadonlyArray<UnproductiveTrainingStatus>;
  readonly "goals": ReadonlyArray<GoalStatus>;
  readonly "intention"?: IntentionStatus | null;
}

export type MomentId = number & { readonly [wireBrand]: "MomentId" };

export type MonsterId = number & { readonly [wireBrand]: "MonsterId" };

export type NameId = number & { readonly [wireBrand]: "NameId" };

export interface NerveStatus {
  readonly "support_available": boolean;
  readonly "losses": ReadonlyArray<LossStatus>;
  readonly "background_loss_until": number;
  readonly "poor_sleep_until"?: number | null;
  readonly "no_rest_until"?: SimTime | null;
  readonly "unfed_until"?: number | null;
  readonly "asked_turnback": boolean;
  readonly "level": number;
  readonly "highest": number;
  readonly "armed": number;
  readonly "breaks": readonly [number, number, number, number, number];
  readonly "holds": readonly [number, number, number, number, number];
  readonly "marks": ReadonlyArray<SheetTrait>;
  readonly "light_until"?: SimTime | null;
  readonly "confided_day"?: number | null;
  readonly "collapse_until"?: number | null;
  readonly "wandering_until"?: number | null;
}

export interface NormalizedInput {
  readonly "at": SimInstant;
  readonly "order": number;
  readonly "after": number;
  readonly "input": SessionInput;
}

export type NpcService = { readonly "upgrade": { readonly "plus": number } } | "repair";

export type NpcServiceQuote = { readonly "repair": { readonly "item": ItemId; readonly "fee": number } } | { readonly "upgrade": { readonly "item": ItemId; readonly "plus": number; readonly "fee": number; readonly "recipe": RecipeId; readonly "success": Permille } };

export type ObligationDuty = { readonly "guild-backing": { readonly "group": GroupId; readonly "challenger": PlayerId } } | { readonly "guild-pact": { readonly "group": GroupId } } | { readonly "membership": { readonly "group": GroupId } } | { readonly "dues": { readonly "group": GroupId; readonly "amount": number } } | "attend" | { readonly "give": { readonly "goods": Bundle } } | { readonly "make": { readonly "recipe": RecipeId; readonly "item"?: ItemId | null } } | "deliver" | { readonly "return": { readonly "item": ItemId } } | { readonly "escort": { readonly "to": LocationId } } | "raid-signup";

export type ObligationState = "pending" | "kept" | "broken" | "withdrawn" | "cancelled";

export interface ObligationStatus {
  readonly "player": PlayerId;
  readonly "duty": ObligationDuty;
  readonly "state": ObligationState;
}

export interface Observation {
  readonly "protocol": number;
  readonly "run_end"?: RunEnd | null;
  readonly "time": Clock;
  readonly "self": SelfStatus;
  readonly "mind": MindStatus;
  readonly "here": LocalPerception;
  readonly "last_outcome"?: ActionOutcome | null;
  readonly "map": MapStatus;
  readonly "beliefs": ReadonlyArray<BeliefStatus>;
  readonly "relationships": ReadonlyArray<RelationshipStatus>;
  readonly "inbox": ReadonlyArray<InboxMessage>;
  readonly "commitments": ReadonlyArray<CommitmentStatus>;
  readonly "opportunities": ReadonlyArray<Opportunity>;
  readonly "failures": ReadonlyArray<Failure>;
  readonly "battle"?: BattleRequest | null;
  readonly "scene"?: SceneStatus | null;
}

export interface OfferedItem {
  readonly "item": ItemId;
  readonly "kind": ItemKindId;
  readonly "plus": number;
  readonly "durability": number;
  readonly "facts": ReadonlyArray<FactRef>;
  readonly "author"?: PlayerId | null;
}

export interface Opportunity {
  readonly "storylet": StoryletId;
  readonly "description": string;
  readonly "cast": ReadonlyArray<PlayerId>;
  readonly "act": Act;
}

export interface OutingStatus {
  readonly "pastime": PastimeId;
  readonly "with": PlayerId;
  readonly "until": SimTime;
}

export interface PackStatus {
  readonly "places": number;
  readonly "used": number;
  readonly "belt_places": number;
  readonly "belt": ReadonlyArray<Graded>;
  readonly "packed": boolean;
  readonly "style"?: number | null;
}

export type Part = "haft" | "grip" | "fittings" | "cask" | "pot";

export type PartyId = number & { readonly [wireBrand]: "PartyId" };

export interface PartyStatus {
  readonly "id": PartyId;
  readonly "suspended": boolean;
  readonly "leader": PlayerId;
  readonly "members": ReadonlyArray<PlayerId>;
  readonly "next_action"?: Action | null;
}

export interface PastimeDone {
  readonly "pastime": PastimeId;
  readonly "day": number;
}

export type PastimeId = number & { readonly [wireBrand]: "PastimeId" };

export interface PastimeOffer {
  readonly "pastime": PastimeId;
  readonly "fee": number;
  readonly "comfort": number;
}

export interface PerceivedPlayer {
  readonly "spouse"?: PlayerId | null;
  readonly "mark": Mark;
  readonly "group"?: GroupId | null;
  readonly "rank"?: GuildRank | null;
  readonly "nerve_band"?: number;
  readonly "asked_turnback"?: boolean;
  readonly "player": PlayerId;
  readonly "gender": Gender;
  readonly "age": number;
  readonly "level": number;
  readonly "weapon"?: EquipmentStatus | null;
  readonly "missing_parts": ReadonlyArray<ItemKindId>;
  readonly "party"?: PartyId | null;
  readonly "joining_party"?: PartyId | null;
  readonly "raid"?: RaidId | null;
  readonly "hurt": Hurt;
}

export type Permille = number & { readonly [wireBrand]: "Permille" };

export type PlanMode = "live-intervention" | "authorized-autonomy" | "seek-safety";

export type PlayerId = number & { readonly [wireBrand]: "PlayerId" };

export type PlotId = number & { readonly [wireBrand]: "PlotId" };

export interface PlotStatus {
  readonly "plot": PlotId;
  readonly "at": LocationId;
  readonly "area": number;
  readonly "soil": SoilId;
  readonly "rent": number;
  readonly "crop"?: CropStatus | null;
}

export interface Policy {
  readonly "potion_below": Permille;
  readonly "retreat_below": Permille;
  readonly "tavern_talk": number;
  readonly "share": ShareMode;
  readonly "fights": FightMode;
  readonly "encounters": EncounterPolicy;
  readonly "lodging": Lodging;
}

export type PostingId = number & { readonly [wireBrand]: "PostingId" };

export interface PracticeQuote {
  readonly "medic": PlayerId;
  readonly "quote": CareQuote;
  readonly "supports_closed_wound": boolean;
}

export interface Presumed {
  readonly "what": PresumedWhat;
  readonly "when": SimTime;
}

export type PresumedWhat = { readonly "fact": { readonly "fact": FactRef; readonly "value": number } } | { readonly "incident": { readonly "incident": IncidentRef } };

export type Proposal = { readonly "duel": { readonly "terms": DuelTerms; readonly "public": boolean; readonly "at": LocationId; readonly "window": Window } } | { readonly "bribe": { readonly "amount": number; readonly "purpose": BribePurpose; readonly "at": LocationId; readonly "window": Window } } | { readonly "exchange": { readonly "give": Bundle; readonly "want": Bundle; readonly "at": LocationId; readonly "window": Window } } | { readonly "commission": { readonly "recipe": RecipeId; readonly "item"?: ItemId | null; readonly "materials": Bundle; readonly "payment": Bundle; readonly "at": LocationId; readonly "window": Window } } | { readonly "pay": { readonly "amount": number; readonly "at": LocationId; readonly "window": Window } } | { readonly "meet": { readonly "at": LocationId; readonly "window": Window } } | { readonly "escort": { readonly "to": LocationId; readonly "payment": Bundle; readonly "window": Window } } | { readonly "guild-attack-order": { readonly "target": PlayerId } } | { readonly "guild-backing": { readonly "challenger": PlayerId; readonly "bribe": number } } | { readonly "guild-pact": { readonly "group": GroupId; readonly "until": SimTime } } | { readonly "guild-merger": { readonly "group": GroupId } } | { readonly "guild-order": { readonly "at": LocationId; readonly "window": Window } } | "membership" | "party-invite" | "friend" | { readonly "raid-signup": { readonly "boss": BossId } } | { readonly "lesson": { readonly "recipe": RecipeId; readonly "fee": number; readonly "at": LocationId; readonly "window": Window } } | { readonly "apprenticeship": { readonly "skill": SkillId; readonly "fee": number; readonly "days": number; readonly "at": LocationId; readonly "window": Window } } | { readonly "outing": { readonly "pastime": PastimeId; readonly "at": LocationId; readonly "window": Window } } | { readonly "spar": { readonly "at": LocationId; readonly "window": Window } } | { readonly "tenancy": { readonly "dwelling": DwellingId } } | { readonly "loan": { readonly "item": ItemId; readonly "at": LocationId; readonly "window": Window } } | { readonly "date": { readonly "at": LocationId; readonly "window": Window } } | { readonly "marriage": { readonly "exclusive": boolean; readonly "at": LocationId; readonly "window": Window } } | { readonly "intimacy": { readonly "at": LocationId; readonly "window": Window } } | { readonly "reconcile": { readonly "incident": EventId; readonly "at": LocationId; readonly "window": Window } } | { readonly "meal": { readonly "dish": ItemKindId; readonly "at": LocationId; readonly "window": Window } };

export type ProposalClass = "commercial" | "practical" | "social" | "information" | "command";

export type PublicationPayload = { readonly "receipt": Receipt } | { readonly "join": JoinReceipt } | { readonly "projection-ref": { readonly "actor": PlayerId; readonly "generation": AuthorityGeneration; readonly "position": string; readonly "release": Digest } } | { readonly "lifecycle": LifecycleEvent };

export type QuestId = number & { readonly [wireBrand]: "QuestId" };

export interface QuestStatus {
  readonly "quest": QuestId;
  readonly "description": string;
  readonly "location": LocationId;
  readonly "needs": ItemRequirement;
  readonly "reward": ItemKindId;
  readonly "accepted": boolean;
  readonly "completed": boolean;
}

export type RaidId = number & { readonly [wireBrand]: "RaidId" };

export interface RaidStatus {
  readonly "id": RaidId;
  readonly "boss": BossId;
  readonly "leader": PlayerId;
  readonly "members": ReadonlyArray<PlayerId>;
  readonly "next_action"?: Action | null;
}

export interface Reason {
  readonly "ref": ReasonRef;
  readonly "weight": number;
}

export type ReasonRef = { readonly "consideration": { readonly "id": ConsiderationId; readonly "name": string } } | { readonly "belief": FactRef } | { readonly "memory": { readonly "about": PlayerId; readonly "slot": number } } | { readonly "commitment": CommitmentId } | { readonly "event": EventId } | { readonly "trait": TraitId } | { readonly "appeal": PlayerId } | { readonly "condition": ConditionId } | { readonly "impression": { readonly "impression": ImpressionId; readonly "about": PlayerId } } | { readonly "expected-answer": { readonly "of": PlayerId; readonly "class": ProposalClass } };

export interface Receipt {
  readonly "request_id": string;
  readonly "state": ReceiptState;
  readonly "normalized_order"?: number | null;
  readonly "position"?: string | null;
  readonly "reason"?: string | null;
  readonly "result"?: TurnReport | null;
}

export type ReceiptState = "received" | "accepted" | "applied" | "rejected" | "superseded" | "expired";

export type RecipeId = number & { readonly [wireBrand]: "RecipeId" };

export interface RegistryEntry {
  readonly "person": PlayerId;
  readonly "deed": DeedKindId;
  readonly "count": number;
}

export interface RegistryStatus {
  readonly "day": number;
  readonly "names": ReadonlyArray<RegistryEntry>;
  readonly "guilds": ReadonlyArray<GuildRegistryEntry>;
  readonly "reviews"?: ReadonlyArray<ReviewPosting>;
}

export interface RegularStatus {
  readonly "patron": PlayerId;
  readonly "evenings": number;
}

export interface RelationshipStatus {
  readonly "reliability": readonly [number, number, number, number];
  readonly "routine_kept": number;
  readonly "routine_broken": number;
  readonly "fights": number;
  readonly "player": PlayerId;
  readonly "affinity": number;
  readonly "trust": number;
  readonly "respect": number;
  readonly "familiarity": Permille;
  readonly "friend": boolean;
  readonly "memories": ReadonlyArray<MemoryStatus>;
  readonly "presumed": ReadonlyArray<Presumed>;
  readonly "answers": Answers;
  readonly "seen"?: Sighting | null;
  readonly "dead": boolean;
  readonly "occupation"?: CareerId | null;
}

export interface RememberedMeal {
  readonly "dish": ItemKindId;
  readonly "memory": MealMemory;
  readonly "event": EventId;
  readonly "recalled": boolean;
}

export interface ResourceCeiling {
  readonly "kind": ItemKindId;
  readonly "units": number;
}

export interface ReviewPosting {
  readonly "keeper": PlayerId;
  readonly "critic": PlayerId;
  readonly "stars": number;
  readonly "day": number;
}

export interface RomanceStatus {
  readonly "preference": RomanticPreference;
  readonly "marriage"?: MarriageStatus | null;
  readonly "previous": ReadonlyArray<MarriageStatus>;
  readonly "courtships": ReadonlyArray<CourtshipStatus>;
  readonly "evidence": ReadonlyArray<AffairBelief>;
  readonly "episode"?: CommitmentId | null;
  readonly "asked_day"?: number | null;
  readonly "last_care"?: SimTime | null;
}

export type RomanticPreference = "any" | "men" | "women" | "none";

export interface RouteStatus {
  readonly "to": LocationId;
  readonly "minutes": number;
  readonly "fee": number;
}

export interface RumourLine {
  readonly "fact": FactRef;
  readonly "price": number;
}

export type RunEnd = "floor-cleared" | "all-dead" | "stalled";

export interface SceneActor {
  readonly "actor": PlayerId;
  readonly "name": string;
  readonly "position": TilePoint;
  readonly "facing": Facing;
  readonly "motion"?: SceneMotion | null;
  readonly "appearance": SceneAppearance;
  readonly "social": ReadonlyArray<SceneSocial>;
}

export interface SceneAppearance {
  readonly "variant": number;
  readonly "weapon"?: number | null;
}

export type SceneId = number & { readonly [wireBrand]: "SceneId" };

export interface SceneMotion {
  readonly "path": ReadonlyArray<TilePoint>;
  readonly "started": SimInstant;
  readonly "arrival": SimInstant;
  readonly "generation": number;
}

export interface SceneSocial {
  readonly "kind": SocialKind;
  readonly "available": boolean;
  readonly "refusal"?: Failure | null;
  readonly "tell"?: Assertion | null;
}

export interface SceneStatus {
  readonly "scene": SceneId;
  readonly "location": LocationId;
  readonly "revision": number;
  readonly "map_digest": string;
  readonly "cursor": SimInstant;
  readonly "reach": number;
  readonly "self": SceneActor;
  readonly "actors": ReadonlyArray<SceneActor>;
}

export interface SelfStatus {
  readonly "romance": RomanceStatus;
  readonly "incidents": ReadonlyArray<Incident>;
  readonly "impressions": ReadonlyArray<Impression>;
  readonly "mark": Mark;
  readonly "fame_rung": FameRung;
  readonly "registry"?: RegistryStatus | null;
  readonly "group"?: GroupStatus | null;
  readonly "nerve"?: NerveStatus;
  readonly "id": PlayerId;
  readonly "gender": Gender;
  readonly "name": string;
  readonly "alive": boolean;
  readonly "level": number;
  readonly "xp": number;
  readonly "xp_next": number;
  readonly "hp": number;
  readonly "hp_max": number;
  readonly "fatigue": number;
  readonly "col": number;
  readonly "knowledge_sales_this_week": number;
  readonly "location": LocationId;
  readonly "explored_locations": ReadonlyArray<LocationId>;
  readonly "weapon"?: EquipmentStatus | null;
  readonly "armor": ArmorStatus;
  readonly "injuries": ReadonlyArray<InjuryStatus>;
  readonly "stress": number;
  readonly "stress_shaken": number;
  readonly "conditions": ReadonlyArray<ConditionStatus>;
  readonly "habits": ReadonlyArray<HabitStatus>;
  readonly "sheet": SheetStatus;
  readonly "skills": ReadonlyArray<SkillStatus>;
  readonly "inventory": ReadonlyArray<InventoryEntry>;
  readonly "quests": ReadonlyArray<QuestStatus>;
  readonly "party"?: PartyStatus | null;
  readonly "raid"?: RaidStatus | null;
  readonly "policy": Policy;
  readonly "making": MakingStatus;
  readonly "larder": LarderStatus;
  readonly "pack": PackStatus;
  readonly "home"?: HomeStatus | null;
  readonly "heir"?: PlayerId | null;
  readonly "leisure": LeisureStatus;
  readonly "medicine": MedicineStatus;
  readonly "whimsy": WhimsyStatus;
  readonly "counter"?: CounterStatus | null;
  readonly "keeps"?: KeptTavern | null;
}

export type SessionInput = { readonly "admit": { readonly "actor": PlayerId; readonly "name": NameId; readonly "population_limit": number } } | { readonly "take-control": { readonly "actor": PlayerId; readonly "generation": AuthorityGeneration } } | { readonly "revoke-control": { readonly "actor": PlayerId; readonly "generation": AuthorityGeneration } } | { readonly "set-plan": { readonly "actor": PlayerId; readonly "generation": AuthorityGeneration; readonly "plan": StandingPlan } } | { readonly "move-to": { readonly "actor": PlayerId; readonly "generation": AuthorityGeneration; readonly "scene": SceneId; readonly "to": TilePoint } } | { readonly "act": { readonly "actor": PlayerId; readonly "generation": AuthorityGeneration; readonly "opportunity": number; readonly "turn": Turn } } | { readonly "pause": { readonly "paused": boolean } };

export interface SessionOpportunity {
  readonly "id": number;
  readonly "actor": PlayerId;
  readonly "generation": AuthorityGeneration;
  readonly "opened": SimInstant;
  readonly "cutoff": SimInstant;
  readonly "revision": number;
  readonly "category"?: ActivityCategory | null;
  readonly "encounter"?: EncounterContext | null;
}

export type ShareMode = "open" | "guarded" | "secretive";

export interface SheetStatus {
  readonly "background": BackgroundId;
  readonly "age": number;
  readonly "comfort_food": ComfortFoodId;
  readonly "budget": number;
  readonly "traits": ReadonlyArray<SheetTrait>;
}

export interface SheetTrait {
  readonly "kind": TraitId;
  readonly "level": number;
}

export interface ShockStatus {
  readonly "event": EventId;
  readonly "time": SimTime;
}

export interface Sighting {
  readonly "at": LocationId;
  readonly "time": SimTime;
}

export type Signed = number & { readonly [wireBrand]: "Signed" };

export interface SimInstant {
  readonly "minute": SimTime;
  readonly "subminute_millis": number;
}

export type SimTime = number & { readonly [wireBrand]: "SimTime" };

export type SkillId = number & { readonly [wireBrand]: "SkillId" };

export interface SkillStatus {
  readonly "slot": number;
  readonly "skill": SkillId;
  readonly "proficiency": Permille;
}

export type SocialKind = "tell" | "confide";

export type SoilId = number & { readonly [wireBrand]: "SoilId" };

export interface SongHere {
  readonly "subject": PlayerId;
  readonly "deed": DeedKindId;
  readonly "maker": PlayerId;
  readonly "made": number;
}

export interface StandingPlan {
  readonly "mode": PlanMode;
  readonly "allowed_activities": ReadonlyArray<ActivityCategory>;
  readonly "destinations": ReadonlyArray<LocationId>;
  readonly "allowed_acts": ReadonlyArray<Act>;
  readonly "spending_limit": number;
  readonly "resources": ReadonlyArray<ResourceCeiling>;
  readonly "expires": SimInstant;
  readonly "commitments": ReadonlyArray<CommitmentId>;
  readonly "combat": Policy;
  readonly "fallback": Action;
}

export type Station = "forge" | "bench" | "loom" | "curing-rack" | "kitchen" | "campfire" | "still" | "cellar";

export interface StationQuote {
  readonly "station": Station;
  readonly "fee": number;
  readonly "shift": number;
}

export type Stock = "hide" | "metal" | "wood" | "fibre" | "bone";

export interface StockQuotes {
  readonly "buy": readonly [number, number, number, number, number];
  readonly "sell": readonly [number, number, number, number, number];
}

export type StoreTarget = { readonly "home": DwellingId } | { readonly "group": GroupId };

export type StoryletId = number & { readonly [wireBrand]: "StoryletId" };

export interface TavernHere {
  readonly "keeper"?: PlayerId | null;
  readonly "guild"?: GroupId | null;
  readonly "rent": number;
  readonly "standing": number;
  readonly "rooms": number;
  readonly "rooms_free": number;
  readonly "events": ReadonlyArray<HouseEventHere>;
  readonly "credit": number;
  readonly "barred": boolean;
}

export interface TheftChoice {
  readonly "target": TheftTarget;
  readonly "good": Good;
}

export type TheftTarget = { readonly "person": PlayerId } | { readonly "home": DwellingId } | { readonly "group": GroupId };

export interface TilePoint {
  readonly "x": number;
  readonly "y": number;
}

export type TraitId = number & { readonly [wireBrand]: "TraitId" };

export interface TraitStatus {
  readonly "kind": TraitId;
  readonly "value": Permille;
}

export interface Turn {
  readonly "acts": ReadonlyArray<Act>;
  readonly "action": Action;
}

export interface TurnReport {
  readonly "act_failures": ReadonlyArray<readonly [number, Failure]>;
  readonly "action_failure"?: Failure | null;
}

export interface UnproductiveTrainingStatus {
  readonly "location": LocationId;
  readonly "day": number;
}

export type VendorId = number & { readonly [wireBrand]: "VendorId" };

export interface VendorStatus {
  readonly "vendor": VendorId;
  readonly "stock": ReadonlyArray<VendorStock>;
  readonly "buyback": ReadonlyArray<BuybackQuote>;
  readonly "services": ReadonlyArray<NpcServiceQuote>;
}

export interface VendorStock {
  readonly "kind": ItemKindId;
  readonly "buy_price": number;
  readonly "sell_price": number;
}

export interface WantedEntry {
  readonly "person": PlayerId;
  readonly "mark": Mark;
  readonly "bounty": number;
}

export interface WaterHere {
  readonly "water": WaterId;
  readonly "stock": number;
}

export type WaterId = number & { readonly [wireBrand]: "WaterId" };

export type Weather = "clear" | "overcast" | "rain" | "fog" | "snow" | "wind" | "heat";

export interface WhimsyStatus {
  readonly "journal": ReadonlyArray<FirstStatus>;
  readonly "ways": ReadonlyArray<SheetTrait>;
  readonly "moments": ReadonlyArray<KnownMoment>;
  readonly "keepsakes": ReadonlyArray<KeepsakeStatus>;
}

export interface Window {
  readonly "start": SimTime;
  readonly "end": SimTime;
}

export const wireLimits = {
  PROTOCOL_VERSION: 50,
  MAX_ACTS_PER_TURN: 32,
  MAX_COMMAND_BYTES: 65536,
  MAX_PENDING: 1024,
  MAX_BATCH: 64,
  MAX_EVENT_PAGE: 64,
  MAX_OUTBOX_PENDING: 4096,
  MAX_WORK: 4096,
  MAX_DATABASE_WAIT_MILLIS: 5000,
  MAX_DATABASE_SILENCE_MILLIS: 15000,
  MAX_BRIDGE_FRAME_BYTES: 8388608,
  MAX_BRIDGE_REQUESTS: 64,
  BRIDGE_DEADLINE_MILLIS: 5000,
} as const;

export const wireSchemas = {
  Act: { kind: "enum", variants: [{ name: "set-support-availability", shape: { kind: "object", fields: [{ name: "available", required: true, schema: { kind: "boolean" } }], denyUnknownFields: true } }, { name: "set-romantic-preference", shape: { kind: "object", fields: [{ name: "preference", required: true, schema: { kind: "reference", name: "RomanticPreference" } }], denyUnknownFields: true } }, { name: "lift", shape: { kind: "object", fields: [{ name: "from", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "goods", required: true, schema: { kind: "reference", name: "Bundle" } }], denyUnknownFields: true } }, { name: "steal", shape: { kind: "object", fields: [{ name: "target", required: true, schema: { kind: "reference", name: "StoreTarget" } }, { name: "goods", required: true, schema: { kind: "reference", name: "Bundle" } }], denyUnknownFields: true } }, { name: "rob", shape: { kind: "object", fields: [{ name: "from", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "goods", required: true, schema: { kind: "reference", name: "Bundle" } }], denyUnknownFields: true } }, { name: "accuse", shape: { kind: "object", fields: [{ name: "person", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "fact", required: true, schema: { kind: "reference", name: "FactRef" } }], denyUnknownFields: true } }, { name: "answer-posting", shape: { kind: "object", fields: [{ name: "posting", required: true, schema: { kind: "reference", name: "PostingId" } }, { name: "facts", required: true, schema: { kind: "array", items: { kind: "reference", name: "FactRef" } } }], denyUnknownFields: true } }, { name: "attack-player", shape: { kind: "object", fields: [{ name: "target", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "situation", required: true, schema: { kind: "reference", name: "AttackSituation" } }], denyUnknownFields: true } }, { name: "post-bounty", shape: { kind: "object", fields: [{ name: "target", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "amount", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true } }, { name: "name-moment", shape: { kind: "object", fields: [{ name: "moment", required: true, schema: { kind: "reference", name: "MomentId" } }, { name: "name", required: true, schema: { kind: "string" } }], denyUnknownFields: true } }, { name: "give-keepsake", shape: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }, { name: "to", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "give-gift", shape: { kind: "object", fields: [{ name: "gift", required: true, schema: { kind: "reference", name: "Gift" } }, { name: "to", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "throw-treat", shape: { kind: "object", fields: [{ name: "monster", required: true, schema: { kind: "reference", name: "MonsterId" } }, { name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }, { name: "enter-cook-off", shape: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }, { name: "buy", shape: { kind: "object", fields: [{ name: "vendor", required: true, schema: { kind: "reference", name: "VendorId" } }, { name: "item", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "qty", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: true } }, { name: "sell", shape: { kind: "object", fields: [{ name: "vendor", required: true, schema: { kind: "reference", name: "VendorId" } }, { name: "item", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "qty", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: true } }, { name: "take-quest", shape: { kind: "object", fields: [{ name: "quest", required: true, schema: { kind: "reference", name: "QuestId" } }], denyUnknownFields: true } }, { name: "turn-in", shape: { kind: "object", fields: [{ name: "quest", required: true, schema: { kind: "reference", name: "QuestId" } }], denyUnknownFields: true } }, { name: "equip", shape: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }], denyUnknownFields: true } }, { name: "light", shape: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }], denyUnknownFields: true } }, { name: "use", shape: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "on", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }], denyUnknownFields: true } }, { name: "read", shape: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }], denyUnknownFields: true } }, { name: "set-skill-slot", shape: { kind: "object", fields: [{ name: "slot", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "skill", required: true, schema: { kind: "reference", name: "SkillId" } }], denyUnknownFields: true } }, { name: "set-policy", shape: { kind: "object", fields: [{ name: "policy", required: true, schema: { kind: "reference", name: "Policy" } }], denyUnknownFields: true } }, { name: "tell", shape: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "facts", required: true, schema: { kind: "array", items: { kind: "reference", name: "Assertion" } } }, { name: "incidents", required: true, schema: { kind: "array", items: { kind: "reference", name: "IncidentAssertion" } } }, { name: "via", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "reference", name: "StoryletId" } } }], denyUnknownFields: true } }, { name: "propose", shape: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "proposal", required: true, schema: { kind: "reference", name: "Proposal" } }, { name: "via", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "reference", name: "StoryletId" } } }], denyUnknownFields: true } }, { name: "reply", shape: { kind: "object", fields: [{ name: "message", required: true, schema: { kind: "reference", name: "MessageId" } }, { name: "accept", required: true, schema: { kind: "boolean" } }], denyUnknownFields: true } }, { name: "withdraw", shape: { kind: "object", fields: [{ name: "commitment", required: true, schema: { kind: "reference", name: "CommitmentId" } }], denyUnknownFields: true } }, { name: "leave-party", shape: { kind: "unit" } }, { name: "ask-turn-back", shape: { kind: "unit" } }, { name: "announce-raid", shape: { kind: "object", fields: [{ name: "boss", required: true, schema: { kind: "reference", name: "BossId" } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "npc-service", shape: { kind: "object", fields: [{ name: "vendor", required: true, schema: { kind: "reference", name: "VendorId" } }, { name: "service", required: true, schema: { kind: "reference", name: "NpcService" } }, { name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }], denyUnknownFields: true } }, { name: "consume", shape: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }, { name: "rent", shape: { kind: "object", fields: [{ name: "dwelling", required: true, schema: { kind: "reference", name: "DwellingId" } }], denyUnknownFields: true } }, { name: "move-out", shape: { kind: "unit" } }, { name: "furnish", shape: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }], denyUnknownFields: true } }, { name: "stow", shape: { kind: "object", fields: [{ name: "goods", required: true, schema: { kind: "reference", name: "Bundle" } }], denyUnknownFields: true } }, { name: "take", shape: { kind: "object", fields: [{ name: "goods", required: true, schema: { kind: "reference", name: "Bundle" } }], denyUnknownFields: true } }, { name: "name-heir", shape: { kind: "object", fields: [{ name: "heir", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }], denyUnknownFields: true } }, { name: "collect", shape: { kind: "object", fields: [{ name: "batch", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true } }, { name: "buy-stock", shape: { kind: "object", fields: [{ name: "vendor", required: true, schema: { kind: "reference", name: "VendorId" } }, { name: "stock", required: true, schema: { kind: "reference", name: "Stock" } }, { name: "amount", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: true } }, { name: "sell-stock", shape: { kind: "object", fields: [{ name: "vendor", required: true, schema: { kind: "reference", name: "VendorId" } }, { name: "stock", required: true, schema: { kind: "reference", name: "Stock" } }, { name: "amount", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: true } }, { name: "belt", shape: { kind: "object", fields: [{ name: "places", required: true, schema: { kind: "array", items: { kind: "reference", name: "BeltPlace" } } }], denyUnknownFields: true } }, { name: "practise", shape: { kind: "object", fields: [{ name: "open", required: true, schema: { kind: "boolean" } }], denyUnknownFields: true } }, { name: "end-apprenticeship", shape: { kind: "object", fields: [{ name: "with", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "guild-constitution", shape: { kind: "object", fields: [{ name: "rule", required: true, schema: { kind: "reference", name: "GuildRule" } }], denyUnknownFields: true } }, { name: "guild-attack-order", shape: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "target", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "set-guild-combat-order", shape: { kind: "object", fields: [{ name: "order", required: true, schema: { kind: "reference", name: "GuildCombatOrder" } }], denyUnknownFields: true } }, { name: "guild-bounty", shape: { kind: "object", fields: [{ name: "target", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "amount", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true } }, { name: "register-guild", shape: { kind: "object", fields: [{ name: "rule", required: true, schema: { kind: "reference", name: "GuildRule" } }], denyUnknownFields: true } }, { name: "raise-guild-level", shape: { kind: "unit" } }, { name: "let-go", shape: { kind: "object", fields: [{ name: "member", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "appoint", shape: { kind: "object", fields: [{ name: "member", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "power", required: true, schema: { kind: "reference", name: "GuildPower" } }], denyUnknownFields: true } }, { name: "guild-policy", shape: { kind: "object", fields: [{ name: "probation_days", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "open_admission", required: true, schema: { kind: "boolean" } }, { name: "shelter", required: true, schema: { kind: "boolean" } }], denyUnknownFields: true } }, { name: "name-guild-heir", shape: { kind: "object", fields: [{ name: "heir", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "lease-hall", shape: { kind: "object", fields: [{ name: "dwelling", required: true, schema: { kind: "reference", name: "DwellingId" } }], denyUnknownFields: true } }, { name: "pool", shape: { kind: "object", fields: [{ name: "facts", required: true, schema: { kind: "array", items: { kind: "reference", name: "FactRef" } } }], denyUnknownFields: true } }, { name: "consult-pool", shape: { kind: "unit" } }, { name: "build-work", shape: { kind: "object", fields: [{ name: "work", required: true, schema: { kind: "reference", name: "GuildWork" } }, { name: "hall", required: true, schema: { kind: "reference", name: "DwellingId" } }], denyUnknownFields: true } }, { name: "choose-standard", shape: { kind: "object", fields: [{ name: "standard", required: true, schema: { kind: "reference", name: "GuildStandard" } }, { name: "replace", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "reference", name: "GuildStandard" } } }], denyUnknownFields: true } }, { name: "form-squad", shape: { kind: "object", fields: [{ name: "captain", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "members", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }], denyUnknownFields: true } }, { name: "set-aim", shape: { kind: "object", fields: [{ name: "aim", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "reference", name: "GuildAim" } } }], denyUnknownFields: true } }, { name: "guild-order", shape: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "call-meeting", shape: { kind: "object", fields: [{ name: "challenger", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "guild-vote", shape: { kind: "object", fields: [{ name: "support", required: true, schema: { kind: "boolean" } }], denyUnknownFields: true } }, { name: "guild-schism", shape: { kind: "object", fields: [{ name: "members", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }], denyUnknownFields: true } }, { name: "set-stance", shape: { kind: "object", fields: [{ name: "group", required: true, schema: { kind: "reference", name: "GroupId" } }, { name: "stance", required: true, schema: { kind: "reference", name: "GuildStance" } }, { name: "until", required: true, schema: { kind: "reference", name: "SimTime" } }], denyUnknownFields: true } }, { name: "cast-out", shape: { kind: "object", fields: [{ name: "member", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "found-band", shape: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "leave-group", shape: { kind: "object", fields: [{ name: "reason", required: true, schema: { kind: "reference", name: "GroupLeaveReason" } }], denyUnknownFields: true } }, { name: "group-policy", shape: { kind: "object", fields: [{ name: "dues", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "loot", required: true, schema: { kind: "reference", name: "GroupLoot" } }], denyUnknownFields: true } }, { name: "give-purse", shape: { kind: "object", fields: [{ name: "amount", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true } }, { name: "pay-from-purse", shape: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "amount", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true } }, { name: "group-stow", shape: { kind: "object", fields: [{ name: "goods", required: true, schema: { kind: "reference", name: "Bundle" } }], denyUnknownFields: true } }, { name: "group-take", shape: { kind: "object", fields: [{ name: "goods", required: true, schema: { kind: "reference", name: "Bundle" } }], denyUnknownFields: true } }, { name: "separate", shape: { kind: "unit" } }, { name: "tell-affair", shape: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "accused", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "lover", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "claim", required: true, schema: { kind: "boolean" } }], denyUnknownFields: true } }, { name: "accuse-affair", shape: { kind: "object", fields: [{ name: "accused", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "lover", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "answer-accusation", shape: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "lover", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "confess", required: true, schema: { kind: "boolean" } }], denyUnknownFields: true } }, { name: "forgive-incident", shape: { kind: "object", fields: [{ name: "incident", required: true, schema: { kind: "reference", name: "EventId" } }], denyUnknownFields: true } }, { name: "admit-fabrication", shape: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "fact", required: true, schema: { kind: "reference", name: "FactRef" } }], denyUnknownFields: true } }, { name: "open-counter", shape: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "CounterKind" } }, { name: "menu", required: true, schema: { kind: "array", items: { kind: "reference", name: "MenuLine" } } }], denyUnknownFields: true } }, { name: "post-menu", shape: { kind: "object", fields: [{ name: "menu", required: true, schema: { kind: "array", items: { kind: "reference", name: "MenuLine" } } }], denyUnknownFields: true } }, { name: "close-counter", shape: { kind: "unit" } }, { name: "order", shape: { kind: "object", fields: [{ name: "keeper", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }, { name: "keep-tavern", shape: { kind: "unit" } }, { name: "leave-tavern", shape: { kind: "unit" } }, { name: "tavern-credit", shape: { kind: "object", fields: [{ name: "patrons", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }], denyUnknownFields: true } }, { name: "run-tab", shape: { kind: "object", fields: [{ name: "amount", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true } }, { name: "tavern-guild", shape: { kind: "object", fields: [{ name: "guild", required: true, schema: { kind: "boolean" } }], denyUnknownFields: true } }, { name: "post-rumours", shape: { kind: "object", fields: [{ name: "rumours", required: true, schema: { kind: "array", items: { kind: "reference", name: "RumourLine" } } }], denyUnknownFields: true } }, { name: "buy-rumour", shape: { kind: "object", fields: [{ name: "keeper", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "fact", required: true, schema: { kind: "reference", name: "FactRef" } }], denyUnknownFields: true } }, { name: "make-song", shape: { kind: "object", fields: [{ name: "subject", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "deed", required: true, schema: { kind: "reference", name: "DeedKindId" } }], denyUnknownFields: true } }, { name: "review", shape: { kind: "object", fields: [{ name: "keeper", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }], denyUnknownFields: true },
  Action: { kind: "enum", variants: [{ name: "travel", shape: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "LocationId" } }], denyUnknownFields: true } }, { name: "rest", shape: { kind: "object", fields: [{ name: "hours", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }, { name: "hunt", shape: { kind: "object", fields: [{ name: "hours", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }, { name: "explore", shape: { kind: "unit" } }, { name: "hang-out", shape: { kind: "object", fields: [{ name: "slot", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }, { name: "repair", shape: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }], denyUnknownFields: true } }, { name: "write-guide", shape: { kind: "object", fields: [{ name: "facts", required: true, schema: { kind: "array", items: { kind: "reference", name: "FactRef" } } }], denyUnknownFields: true } }, { name: "copy-guide", shape: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }], denyUnknownFields: true } }, { name: "fight-boss", shape: { kind: "unit" } }, { name: "wait", shape: { kind: "object", fields: [{ name: "minutes", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: true } }, { name: "treat", shape: { kind: "object", fields: [{ name: "patient", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "care", required: false, missingValue: "own", schema: { kind: "reference", name: "Care" } }], denyUnknownFields: true } }, { name: "forage", shape: { kind: "object", fields: [{ name: "hours", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }, { name: "rest-to-heal", shape: { kind: "object", fields: [{ name: "hours", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }, { name: "battle-move", shape: { kind: "object", fields: [{ name: "option", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "instance", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "target", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 65535 } } }, { name: "aim", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "string" } } }], denyUnknownFields: true } }, { name: "make", shape: { kind: "object", fields: [{ name: "recipe", required: true, schema: { kind: "reference", name: "RecipeId" } }, { name: "item", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "reference", name: "ItemId" } } }, { name: "patient", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }, { name: "commission", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "reference", name: "CommitmentId" } } }], denyUnknownFields: true } }, { name: "fish", shape: { kind: "object", fields: [{ name: "water", required: true, schema: { kind: "reference", name: "WaterId" } }, { name: "hours", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }, { name: "relax", shape: { kind: "object", fields: [{ name: "pastime", required: true, schema: { kind: "reference", name: "PastimeId" } }, { name: "hours", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }, { name: "picnic", shape: { kind: "object", fields: [{ name: "moment", required: true, schema: { kind: "reference", name: "MomentId" } }, { name: "food", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "with", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "confide", shape: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "keep-wake", shape: { kind: "object", fields: [{ name: "dead", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "relationship", shape: { kind: "object", fields: [{ name: "commitment", required: true, schema: { kind: "reference", name: "CommitmentId" } }], denyUnknownFields: true } }, { name: "care-for-spouse", shape: { kind: "unit" } }, { name: "stalk", shape: { kind: "object", fields: [{ name: "hours", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }, { name: "garden", shape: { kind: "object", fields: [{ name: "plot", required: true, schema: { kind: "reference", name: "PlotId" } }, { name: "work", required: true, schema: { kind: "reference", name: "GardenWork" } }], denyUnknownFields: true } }, { name: "keep-counter", shape: { kind: "object", fields: [{ name: "hours", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }], denyUnknownFields: true },
  ActionOutcome: { kind: "object", fields: [{ name: "action", required: true, schema: { kind: "reference", name: "Action" } }, { name: "minutes", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "encounters_won", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "damage_taken", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "remedies_used", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "col", required: true, schema: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } }, { name: "xp", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "loot", required: true, schema: { kind: "array", items: { kind: "reference", name: "InventoryEntry" } } }, { name: "learned", required: true, schema: { kind: "array", items: { kind: "reference", name: "BeliefStatus" } } }, { name: "events", required: true, schema: { kind: "array", items: { kind: "string" } } }], denyUnknownFields: false },
  ActivityCategory: { kind: "enum", variants: [{ name: "rest", shape: { kind: "unit" } }, { name: "travel", shape: { kind: "unit" } }, { name: "combat", shape: { kind: "unit" } }, { name: "work", shape: { kind: "unit" } }, { name: "social", shape: { kind: "unit" } }], denyUnknownFields: false },
  AdvanceResult: { kind: "object", fields: [{ name: "now", required: true, schema: { kind: "reference", name: "SimInstant" } }, { name: "work", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "more_due", required: true, schema: { kind: "boolean" } }, { name: "outcomes", required: true, schema: { kind: "array", items: { kind: "reference", name: "InputOutcome" } } }, { name: "lifecycle_events", required: true, schema: { kind: "array", items: { kind: "reference", name: "LifecycleEvent" } } }, { name: "decisions", required: true, schema: { kind: "array", items: { kind: "reference", name: "DecisionOutcome" } } }], denyUnknownFields: false },
  AffairBelief: { kind: "object", fields: [{ name: "incident", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EventId" } } }, { name: "accused", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "lover", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "claim", required: true, schema: { kind: "boolean" } }, { name: "confidence", required: true, schema: { kind: "reference", name: "Permille" } }, { name: "source", required: true, schema: { kind: "reference", name: "AffairSource" } }, { name: "learned", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "confronted", required: true, schema: { kind: "boolean" } }, { name: "answered", required: true, schema: { kind: "boolean" } }, { name: "forgiven", required: true, schema: { kind: "boolean" } }, { name: "disclosed", required: true, schema: { kind: "boolean" } }], denyUnknownFields: true },
  AffairSource: { kind: "enum", variants: [{ name: "participant", shape: { kind: "unit" } }, { name: "observation", shape: { kind: "object", fields: [{ name: "event", required: true, schema: { kind: "reference", name: "EventId" } }], denyUnknownFields: false } }, { name: "disclosure", shape: { kind: "object", fields: [{ name: "speaker", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "event", required: true, schema: { kind: "reference", name: "EventId" } }], denyUnknownFields: false } }, { name: "rumor", shape: { kind: "object", fields: [{ name: "speaker", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "event", required: true, schema: { kind: "reference", name: "EventId" } }], denyUnknownFields: false } }], denyUnknownFields: false },
  AnswerCount: { kind: "object", fields: [{ name: "accepted", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "refused", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "unanswered", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: true },
  Answers: { kind: "object", fields: [{ name: "commercial", required: true, schema: { kind: "reference", name: "AnswerCount" } }, { name: "practical", required: true, schema: { kind: "reference", name: "AnswerCount" } }, { name: "social", required: true, schema: { kind: "reference", name: "AnswerCount" } }, { name: "information", required: true, schema: { kind: "reference", name: "AnswerCount" } }, { name: "command", required: true, schema: { kind: "reference", name: "AnswerCount" } }], denyUnknownFields: true },
  ApprenticeshipStatus: { kind: "object", fields: [{ name: "term", required: true, schema: { kind: "reference", name: "CommitmentId" } }, { name: "master", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "apprentice", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "skill", required: true, schema: { kind: "reference", name: "SkillId" } }, { name: "fee", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "began", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "ends", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "lessons", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "last_lesson_day", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }], denyUnknownFields: false },
  ArmorStatus: { kind: "object", fields: [{ name: "head", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EquipmentStatus" } } }, { name: "torso", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EquipmentStatus" } } }, { name: "arms", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EquipmentStatus" } } }, { name: "legs", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EquipmentStatus" } } }, { name: "shield", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EquipmentStatus" } } }], denyUnknownFields: true },
  Assertion: { kind: "object", fields: [{ name: "cite_source", required: false, missingValue: true, schema: { kind: "boolean" } }, { name: "fact", required: true, schema: { kind: "reference", name: "FactRef" } }, { name: "value", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } } }], denyUnknownFields: true },
  AssumptionStatus: { kind: "object", fields: [{ name: "fact", required: true, schema: { kind: "reference", name: "FactRef" } }, { name: "value", required: true, schema: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } }, { name: "confidence_min", required: true, schema: { kind: "reference", name: "Permille" } }], denyUnknownFields: false },
  AtLeisure: { kind: "object", fields: [{ name: "player", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "pastime", required: true, schema: { kind: "reference", name: "PastimeId" } }], denyUnknownFields: false },
  AttackSituation: { kind: "enum", variants: [{ name: "defense", shape: { kind: "unit" } }, { name: "vengeance", shape: { kind: "unit" } }, { name: "witness", shape: { kind: "unit" } }, { name: "desperation", shape: { kind: "unit" } }, { name: "order", shape: { kind: "unit" } }, { name: "break", shape: { kind: "unit" } }, { name: "bounty", shape: { kind: "unit" } }, { name: "evil", shape: { kind: "unit" } }], denyUnknownFields: false },
  AuthorityGeneration: { kind: "integer", minimum: 0, maximum: 4294967295 },
  BackgroundId: { kind: "integer", minimum: 0, maximum: 65535 },
  BarredRoute: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "by", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "BossId" } } }], denyUnknownFields: false },
  BatchStatus: { kind: "object", fields: [{ name: "batch", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "recipe", required: true, schema: { kind: "reference", name: "RecipeId" } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "ready", required: true, schema: { kind: "reference", name: "SimTime" } }], denyUnknownFields: false },
  BattleAbilitySource: { kind: "object", fields: [{ name: "instance", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "generation", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "clock", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "part", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 255 } } }, { name: "part_name", required: false, schema: { kind: "nullable", value: { kind: "string" } } }, { name: "hands", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: false },
  BattleCondition: { kind: "enum", variants: [{ name: "wounded", shape: { kind: "unit" } }, { name: "crippled", shape: { kind: "unit" } }, { name: "gone", shape: { kind: "unit" } }], denyUnknownFields: false },
  BattleGauge: { kind: "object", fields: [{ name: "name", required: true, schema: { kind: "string" } }, { name: "current", required: true, schema: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } }, { name: "maximum", required: true, schema: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } }], denyUnknownFields: false },
  BattleIntent: { kind: "object", fields: [{ name: "detail", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "BattleObservedActionSource" } } }, { name: "clock", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 255 } } }, { name: "source", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "cue", required: true, schema: { kind: "string" } }, { name: "specificity", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "ability", required: false, schema: { kind: "nullable", value: { kind: "string" } } }, { name: "lands_in", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }, { name: "at_me", required: true, schema: { kind: "boolean" } }], denyUnknownFields: false },
  BattleObservedActionSource: { kind: "object", fields: [{ name: "clock", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "part", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 255 } } }, { name: "hands", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: false },
  BattleOption: { kind: "object", fields: [{ name: "sources", required: true, schema: { kind: "array", items: { kind: "reference", name: "BattleAbilitySource" } } }, { name: "ability", required: true, schema: { kind: "string" } }, { name: "target_group", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  BattleOptionTarget: { kind: "object", fields: [{ name: "actor", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 65535 } } }, { name: "parts", required: true, schema: { kind: "array", items: { kind: "reference", name: "BattleTargetPart" } } }, { name: "aims", required: true, schema: { kind: "array", items: { kind: "string" } } }], denyUnknownFields: false },
  BattleOrder: { kind: "object", fields: [{ name: "by", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 65535 } } }, { name: "kind", required: true, schema: { kind: "reference", name: "BattleOrderKind" } }, { name: "authority", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: false },
  BattleOrderKind: { kind: "enum", variants: [{ name: "focus-target", shape: { kind: "newtype", value: { kind: "integer", minimum: 0, maximum: 65535 } } }, { name: "focus-part", shape: { kind: "newtype", value: { kind: "string" } } }, { name: "retreat-at", shape: { kind: "newtype", value: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } } }, { name: "hold-rear", shape: { kind: "unit" } }], denyUnknownFields: false },
  BattleOrderScope: { kind: "enum", variants: [{ name: "side", shape: { kind: "unit" } }, { name: "recipients", shape: { kind: "unit" } }], denyUnknownFields: false },
  BattleOther: { kind: "object", fields: [{ name: "visible", required: true, schema: { kind: "boolean" } }, { name: "postures", required: true, schema: { kind: "array", items: { kind: "reference", name: "BattleSourcePosture" } } }, { name: "actor", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "name", required: true, schema: { kind: "string" } }, { name: "kind", required: true, schema: { kind: "string" } }, { name: "health", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "health_bands", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "out", required: true, schema: { kind: "boolean" } }, { name: "distance", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "engaged_with_me", required: true, schema: { kind: "boolean" } }, { name: "guarding", required: true, schema: { kind: "boolean" } }, { name: "open", required: true, schema: { kind: "boolean" } }, { name: "hurt_parts", required: true, schema: { kind: "array", items: { kind: "reference", name: "BattlePart" } } }], denyUnknownFields: false },
  BattlePart: { kind: "object", fields: [{ name: "name", required: true, schema: { kind: "string" } }, { name: "condition", required: true, schema: { kind: "reference", name: "BattleCondition" } }], denyUnknownFields: false },
  BattlePartStatus: { kind: "object", fields: [{ name: "name", required: true, schema: { kind: "string" } }, { name: "part", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "part_name", required: true, schema: { kind: "string" } }, { name: "stacks", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "ends_in", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }], denyUnknownFields: false },
  BattleRequest: { kind: "object", fields: [{ name: "encounter", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "actor", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "tick", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "self", required: true, schema: { kind: "reference", name: "BattleSelf" } }, { name: "allies", required: true, schema: { kind: "array", items: { kind: "reference", name: "BattleOther" } } }, { name: "enemies", required: true, schema: { kind: "array", items: { kind: "reference", name: "BattleOther" } } }, { name: "intents", required: true, schema: { kind: "array", items: { kind: "reference", name: "BattleIntent" } } }, { name: "target_groups", required: true, schema: { kind: "array", items: { kind: "array", items: { kind: "reference", name: "BattleOptionTarget" } } } }, { name: "options", required: true, schema: { kind: "array", items: { kind: "reference", name: "BattleOption" } } }], denyUnknownFields: false },
  BattleSelf: { kind: "object", fields: [{ name: "clock", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "order_scope", required: true, schema: { kind: "reference", name: "BattleOrderScope" } }, { name: "orders", required: true, schema: { kind: "array", items: { kind: "reference", name: "BattleOrder" } } }, { name: "incoming_switch", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 65535 } } }, { name: "switch_enemy", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 65535 } } }, { name: "gauges", required: true, schema: { kind: "array", items: { kind: "reference", name: "BattleGauge" } } }, { name: "statuses", required: true, schema: { kind: "array", items: { kind: "string" } } }, { name: "part_statuses", required: true, schema: { kind: "array", items: { kind: "reference", name: "BattlePartStatus" } } }, { name: "hurt_parts", required: true, schema: { kind: "array", items: { kind: "reference", name: "BattlePart" } } }, { name: "morale", required: true, schema: { kind: "string" } }, { name: "band", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: false },
  BattleSourcePosture: { kind: "object", fields: [{ name: "clock", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "part", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 255 } } }, { name: "phase", required: true, schema: { kind: "string" } }], denyUnknownFields: false },
  BattleTargetPart: { kind: "object", fields: [{ name: "id", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "name", required: true, schema: { kind: "string" } }], denyUnknownFields: false },
  BedQuote: { kind: "object", fields: [{ name: "bed", required: true, schema: { kind: "reference", name: "Lodging" } }, { name: "fee", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "comfort", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: false },
  BeliefSource: { kind: "enum", variants: [{ name: "observed", shape: { kind: "unit" } }, { name: "registry", shape: { kind: "object", fields: [{ name: "location", required: true, schema: { kind: "reference", name: "LocationId" } }], denyUnknownFields: false } }, { name: "told", shape: { kind: "object", fields: [{ name: "source", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: false } }, { name: "guide", shape: { kind: "object", fields: [{ name: "author", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }], denyUnknownFields: false } }], denyUnknownFields: false },
  BeliefStatus: { kind: "object", fields: [{ name: "retained_confidence", required: true, schema: { kind: "reference", name: "Permille" } }, { name: "evidence", required: true, schema: { kind: "reference", name: "EvidenceStatus" } }, { name: "fact", required: true, schema: { kind: "reference", name: "FactRef" } }, { name: "value", required: true, schema: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } }, { name: "confidence", required: true, schema: { kind: "reference", name: "Permille" } }, { name: "source", required: true, schema: { kind: "reference", name: "BeliefSource" } }, { name: "learned", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "last_confirmed", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "hops", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: false },
  BeltPlace: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true },
  BossId: { kind: "integer", minimum: 0, maximum: 65535 },
  BoundStep: { kind: "enum", variants: [{ name: "action", shape: { kind: "newtype", value: { kind: "reference", name: "Action" } } }, { name: "repeat", shape: { kind: "object", fields: [{ name: "action", required: true, schema: { kind: "reference", name: "Action" } }, { name: "until", required: true, schema: { kind: "reference", name: "Condition" } }, { name: "goal", required: true, schema: { kind: "reference", name: "GoalKindId" } }, { name: "target", required: true, schema: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } }], denyUnknownFields: false } }, { name: "act", shape: { kind: "newtype", value: { kind: "reference", name: "Act" } } }, { name: "attend", shape: { kind: "object", fields: [{ name: "commitment", required: true, schema: { kind: "reference", name: "CommitmentId" } }], denyUnknownFields: false } }, { name: "pending", shape: { kind: "object", fields: [{ name: "method", required: true, schema: { kind: "reference", name: "MethodId" } }, { name: "step", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "goal", required: true, schema: { kind: "reference", name: "GoalKindId" } }, { name: "target", required: true, schema: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } }], denyUnknownFields: false } }], denyUnknownFields: false },
  BribePurpose: { kind: "enum", variants: [{ name: "silence", shape: { kind: "object", fields: [{ name: "fact", required: true, schema: { kind: "reference", name: "FactRef" } }], denyUnknownFields: true } }, { name: "false-witness", shape: { kind: "object", fields: [{ name: "fact", required: true, schema: { kind: "reference", name: "FactRef" } }, { name: "value", required: true, schema: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } }], denyUnknownFields: true } }, { name: "vote", shape: { kind: "object", fields: [{ name: "group", required: true, schema: { kind: "reference", name: "GroupId" } }, { name: "candidate", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "blind-eye", shape: { kind: "object", fields: [{ name: "group", required: true, schema: { kind: "reference", name: "GroupId" } }], denyUnknownFields: true } }], denyUnknownFields: true },
  BridgeError: { kind: "object", fields: [{ name: "category", required: true, schema: { kind: "reference", name: "BridgeErrorCategory" } }, { name: "retryable", required: true, schema: { kind: "boolean" } }, { name: "message", required: true, schema: { kind: "string" } }], denyUnknownFields: true },
  BridgeErrorCategory: { kind: "enum", variants: [{ name: "invalid-input", shape: { kind: "unit" } }, { name: "missing-profile", shape: { kind: "unit" } }, { name: "stale-control", shape: { kind: "unit" } }, { name: "conflict", shape: { kind: "unit" } }, { name: "expired-opportunity", shape: { kind: "unit" } }, { name: "incompatible-version", shape: { kind: "unit" } }, { name: "busy", shape: { kind: "unit" } }, { name: "unavailable-writer", shape: { kind: "unit" } }, { name: "missing-resource", shape: { kind: "unit" } }, { name: "internal", shape: { kind: "unit" } }], denyUnknownFields: false },
  BridgeIdentity: { kind: "object", fields: [{ name: "release", required: true, schema: { kind: "reference", name: "Digest" } }, { name: "actor", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "generation", required: true, schema: { kind: "reference", name: "AuthorityGeneration" } }, { name: "position", required: true, schema: { kind: "string" } }], denyUnknownFields: true },
  BridgeOperation: { kind: "enum", variants: [{ name: "profile", shape: { kind: "object", fields: [{ name: "profile", required: true, schema: { kind: "string" } }], denyUnknownFields: true } }, { name: "observe", shape: { kind: "object", fields: [{ name: "profile", required: true, schema: { kind: "string" } }], denyUnknownFields: true } }, { name: "opportunities", shape: { kind: "object", fields: [{ name: "profile", required: true, schema: { kind: "string" } }], denyUnknownFields: true } }, { name: "submit-turn", shape: { kind: "object", fields: [{ name: "profile", required: true, schema: { kind: "string" } }, { name: "request_id", required: true, schema: { kind: "string" } }, { name: "command", required: true, schema: { kind: "reference", name: "Command" } }], denyUnknownFields: true } }, { name: "set-standing-plan", shape: { kind: "object", fields: [{ name: "profile", required: true, schema: { kind: "string" } }, { name: "request_id", required: true, schema: { kind: "string" } }, { name: "command", required: true, schema: { kind: "reference", name: "Command" } }], denyUnknownFields: true } }, { name: "get-receipt", shape: { kind: "object", fields: [{ name: "profile", required: true, schema: { kind: "string" } }, { name: "request_id", required: true, schema: { kind: "string" } }], denyUnknownFields: true } }, { name: "events", shape: { kind: "object", fields: [{ name: "profile", required: true, schema: { kind: "string" } }, { name: "cursor", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EventCursor" } } }, { name: "limit", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true } }, { name: "join", shape: { kind: "object", fields: [{ name: "profile", required: true, schema: { kind: "string" } }, { name: "request_id", required: true, schema: { kind: "string" } }], denyUnknownFields: true } }], denyUnknownFields: true },
  BridgePayload: { kind: "enum", variants: [{ name: "profile", shape: { kind: "object", fields: [{ name: "identity", required: true, schema: { kind: "reference", name: "BridgeIdentity" } }, { name: "active", required: true, schema: { kind: "boolean" } }], denyUnknownFields: false } }, { name: "observation", shape: { kind: "object", fields: [{ name: "identity", required: true, schema: { kind: "reference", name: "BridgeIdentity" } }, { name: "now", required: true, schema: { kind: "reference", name: "SimInstant" } }, { name: "observation", required: true, schema: { kind: "reference", name: "Observation" } }, { name: "opportunities", required: true, schema: { kind: "array", items: { kind: "reference", name: "SessionOpportunity" } } }], denyUnknownFields: false } }, { name: "opportunities", shape: { kind: "object", fields: [{ name: "identity", required: true, schema: { kind: "reference", name: "BridgeIdentity" } }, { name: "opportunities", required: true, schema: { kind: "array", items: { kind: "reference", name: "SessionOpportunity" } } }], denyUnknownFields: false } }, { name: "receipt", shape: { kind: "object", fields: [{ name: "identity", required: true, schema: { kind: "reference", name: "BridgeIdentity" } }, { name: "receipt", required: true, schema: { kind: "reference", name: "Receipt" } }], denyUnknownFields: false } }, { name: "events", shape: { kind: "object", fields: [{ name: "identity", required: true, schema: { kind: "reference", name: "BridgeIdentity" } }, { name: "events", required: true, schema: { kind: "array", items: { kind: "reference", name: "Event" } } }, { name: "cursor", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EventCursor" } } }], denyUnknownFields: false } }, { name: "join", shape: { kind: "object", fields: [{ name: "receipt", required: true, schema: { kind: "reference", name: "JoinReceipt" } }], denyUnknownFields: false } }], denyUnknownFields: false },
  BridgeRequest: { kind: "object", fields: [{ name: "protocol", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "realm", required: true, schema: { kind: "string" } }, { name: "operation", required: true, schema: { kind: "reference", name: "BridgeOperation" } }], denyUnknownFields: true },
  BridgeResponse: { kind: "object", fields: [{ name: "protocol", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "realm", required: true, schema: { kind: "string" } }, { name: "result", required: true, schema: { kind: "enum", variants: [{ name: "Ok", shape: { kind: "newtype", value: { kind: "reference", name: "BridgePayload" } } }, { name: "Err", shape: { kind: "newtype", value: { kind: "reference", name: "BridgeError" } } }], denyUnknownFields: true } }], denyUnknownFields: true },
  Bundle: { kind: "object", fields: [{ name: "goods", required: true, schema: { kind: "array", items: { kind: "reference", name: "Good" } } }], denyUnknownFields: true },
  BuybackQuote: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "unit_price", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  Care: { kind: "enum", variants: [{ name: "own", shape: { kind: "unit" } }, { name: "medic", shape: { kind: "object", fields: [{ name: "medic", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "town", shape: { kind: "unit" } }], denyUnknownFields: true },
  CareQuote: { kind: "object", fields: [{ name: "visit", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "staunch", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "cures", required: true, schema: { kind: "array", items: { kind: "integer", minimum: 0, maximum: 4294967295 } } }, { name: "quality", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: false },
  CareerId: { kind: "integer", minimum: 0, maximum: 65535 },
  Clock: { kind: "object", fields: [{ name: "day", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "minute_of_day", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  ComfortFoodId: { kind: "integer", minimum: 0, maximum: 65535 },
  Command: { kind: "object", fields: [{ name: "actor", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "generation", required: true, schema: { kind: "reference", name: "AuthorityGeneration" } }, { name: "not_before", required: true, schema: { kind: "reference", name: "SimInstant" } }, { name: "expires", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "reference", name: "SimInstant" } } }, { name: "intent", required: true, schema: { kind: "reference", name: "Intent" } }], denyUnknownFields: true },
  CommitmentId: { kind: "integer", minimum: 0, maximum: 4294967295 },
  CommitmentState: { kind: "enum", variants: [{ name: "proposed", shape: { kind: "unit" } }, { name: "accepted", shape: { kind: "unit" } }, { name: "active", shape: { kind: "unit" } }, { name: "kept", shape: { kind: "unit" } }, { name: "broken", shape: { kind: "unit" } }, { name: "withdrawn", shape: { kind: "unit" } }, { name: "refused", shape: { kind: "unit" } }, { name: "expired", shape: { kind: "unit" } }], denyUnknownFields: false },
  CommitmentStatus: { kind: "object", fields: [{ name: "id", required: true, schema: { kind: "reference", name: "CommitmentId" } }, { name: "proposer", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "recipient", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "proposal", required: true, schema: { kind: "reference", name: "Proposal" } }, { name: "state", required: true, schema: { kind: "reference", name: "CommitmentState" } }, { name: "obligations", required: true, schema: { kind: "array", items: { kind: "reference", name: "ObligationStatus" } } }, { name: "offered_items", required: true, schema: { kind: "array", items: { kind: "reference", name: "OfferedItem" } } }, { name: "window", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "Window" } } }, { name: "location", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "LocationId" } } }], denyUnknownFields: false },
  Condition: { kind: "enum", variants: [{ name: "boss-defeated", shape: { kind: "unit" } }, { name: "craft-unslotted", shape: { kind: "unit" } }, { name: "creel-full", shape: { kind: "unit" } }, { name: "fatigue-high", shape: { kind: "unit" } }, { name: "friend-unavailable", shape: { kind: "unit" } }, { name: "knowledge-sales-at-least", shape: { kind: "unit" } }, { name: "known-locations-at-least", shape: { kind: "unit" } }, { name: "level-at-least", shape: { kind: "unit" } }, { name: "location-known", shape: { kind: "unit" } }, { name: "no-profitable-trade", shape: { kind: "unit" } }, { name: "no-safe-hunting-zone", shape: { kind: "unit" } }, { name: "no-upgrade-path", shape: { kind: "unit" } }, { name: "nothing-sellable", shape: { kind: "unit" } }, { name: "ongoing", shape: { kind: "unit" } }, { name: "owns-target-item", shape: { kind: "unit" } }, { name: "proficiency-at-least", shape: { kind: "unit" } }, { name: "quest-items-owned", shape: { kind: "unit" } }, { name: "raid-level-ready", shape: { kind: "unit" } }, { name: "source-exhausted", shape: { kind: "unit" } }, { name: "upgrade-materials-owned", shape: { kind: "unit" } }, { name: "wallet-at-least", shape: { kind: "unit" } }, { name: "weapon-plus-at-least", shape: { kind: "unit" } }, { name: "game-bag-full", shape: { kind: "unit" } }], denyUnknownFields: false },
  ConditionId: { kind: "integer", minimum: 0, maximum: 65535 },
  ConditionStatus: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ConditionId" } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "until", required: true, schema: { kind: "reference", name: "SimTime" } }], denyUnknownFields: false },
  ConsiderationId: { kind: "integer", minimum: 0, maximum: 65535 },
  CookOffStatus: { kind: "object", fields: [{ name: "judged_at", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "entrants", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "entered", required: true, schema: { kind: "boolean" } }], denyUnknownFields: false },
  CounterKind: { kind: "enum", variants: [{ name: "house", shape: { kind: "unit" } }, { name: "stall", shape: { kind: "unit" } }, { name: "bar", shape: { kind: "unit" } }], denyUnknownFields: true },
  CounterQuote: { kind: "object", fields: [{ name: "keeper", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "kind", required: true, schema: { kind: "reference", name: "CounterKind" } }, { name: "servings", required: true, schema: { kind: "array", items: { kind: "reference", name: "CounterServing" } } }, { name: "places", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "rumours", required: false, schema: { kind: "array", items: { kind: "reference", name: "RumourLine" } } }], denyUnknownFields: true },
  CounterServing: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "qty", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "price", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "mixed", required: false, schema: { kind: "boolean" } }], denyUnknownFields: true },
  CounterStatus: { kind: "object", fields: [{ name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "kind", required: true, schema: { kind: "reference", name: "CounterKind" } }, { name: "menu", required: true, schema: { kind: "array", items: { kind: "reference", name: "MenuLine" } } }, { name: "shift", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "served", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "takings", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "rumours", required: false, schema: { kind: "array", items: { kind: "reference", name: "RumourLine" } } }], denyUnknownFields: true },
  CounterVisit: { kind: "object", fields: [{ name: "keeper", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "day", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  CourtshipStatus: { kind: "object", fields: [{ name: "partner", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "dates", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "last_date", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "last_intimacy", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "SimTime" } } }], denyUnknownFields: true },
  CrimeBoard: { kind: "object", fields: [{ name: "accused", required: true, schema: { kind: "array", items: { kind: "reference", name: "FactRef" } } }, { name: "attempted_today", required: true, schema: { kind: "boolean" } }, { name: "postings", required: true, schema: { kind: "array", items: { kind: "reference", name: "CrimePosting" } } }, { name: "wanted", required: true, schema: { kind: "array", items: { kind: "array", items: { kind: "reference", name: "WantedEntry" } } } }, { name: "thefts", required: true, schema: { kind: "array", items: { kind: "reference", name: "TheftChoice" } } }], denyUnknownFields: true },
  CrimePosting: { kind: "object", fields: [{ name: "id", required: true, schema: { kind: "reference", name: "PostingId" } }, { name: "person", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "location", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "accusers", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }, { name: "weight", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true },
  CropId: { kind: "integer", minimum: 0, maximum: 65535 },
  CropStatus: { kind: "object", fields: [{ name: "crop", required: true, schema: { kind: "reference", name: "CropId" } }, { name: "owner", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "sown", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "ready", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "tended", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "care", required: true, schema: { kind: "reference", name: "Permille" } }], denyUnknownFields: false },
  DecisionOutcome: { kind: "object", fields: [{ name: "at", required: true, schema: { kind: "reference", name: "SimInstant" } }, { name: "actor", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "opportunity", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }, { name: "standing", required: true, schema: { kind: "boolean" } }, { name: "result", required: true, schema: { kind: "enum", variants: [{ name: "Ok", shape: { kind: "newtype", value: { kind: "reference", name: "TurnReport" } } }, { name: "Err", shape: { kind: "newtype", value: { kind: "string" } } }], denyUnknownFields: true } }], denyUnknownFields: false },
  DeedKindId: { kind: "integer", minimum: 0, maximum: 65535 },
  Digest: { kind: "digest" },
  DuelTerms: { kind: "enum", variants: [{ name: "first-blood", shape: { kind: "unit" } }, { name: "half", shape: { kind: "unit" } }, { name: "death", shape: { kind: "unit" } }], denyUnknownFields: false },
  DwellingId: { kind: "integer", minimum: 0, maximum: 65535 },
  DwellingQuote: { kind: "object", fields: [{ name: "dwelling", required: true, schema: { kind: "reference", name: "DwellingId" } }, { name: "tenants", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }, { name: "vacant", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "open", required: true, schema: { kind: "boolean" } }, { name: "due", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "weekly", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "left", required: true, schema: { kind: "array", items: { kind: "reference", name: "Good" } } }], denyUnknownFields: false },
  EncounterContext: { kind: "object", fields: [{ name: "episode", required: true, schema: { kind: "reference", name: "EpisodeId" } }, { name: "index", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "generation", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "clock", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "clock_generation", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "ready_tick", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  EncounterPolicy: { kind: "enum", variants: [{ name: "avoid-stronger", shape: { kind: "unit" } }, { name: "take-weaker", shape: { kind: "unit" } }, { name: "always-fight", shape: { kind: "unit" } }], denyUnknownFields: true },
  EpisodeId: { kind: "integer", minimum: 0, maximum: 4294967295 },
  EquipmentStatus: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }, { name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "plus", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "durability", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: false },
  EstateQuote: { kind: "object", fields: [{ name: "vendor", required: true, schema: { kind: "reference", name: "VendorId" } }, { name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "item", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "ItemId" } } }, { name: "qty", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "price", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  Event: { kind: "object", fields: [{ name: "id", required: true, schema: { kind: "string" } }, { name: "payload", required: true, schema: { kind: "reference", name: "PublicationPayload" } }], denyUnknownFields: false },
  EventCursor: { kind: "string" },
  EventId: { kind: "integer", minimum: 0, maximum: 4294967295 },
  EvidenceId: { kind: "object", fields: [{ name: "actor", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "at", required: true, schema: { kind: "reference", name: "SimTime" } }], denyUnknownFields: false },
  EvidenceStatus: { kind: "object", fields: [{ name: "known_origin", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EvidenceId" } } }, { name: "observed_at", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "SimTime" } } }, { name: "received", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EvidenceId" } } }, { name: "prior_receipts", required: true, schema: { kind: "array", items: { kind: "nullable", value: { kind: "reference", name: "EvidenceId" } }, maximumItems: 4, exactItems: 4 } }, { name: "support", required: true, schema: { kind: "array", items: { kind: "nullable", value: { kind: "reference", name: "EvidenceId" } }, maximumItems: 4, exactItems: 4 } }, { name: "repetitions", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "observed_remainder", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  Facing: { kind: "enum", variants: [{ name: "north", shape: { kind: "unit" } }, { name: "east", shape: { kind: "unit" } }, { name: "south", shape: { kind: "unit" } }, { name: "west", shape: { kind: "unit" } }], denyUnknownFields: false },
  FactKindId: { kind: "integer", minimum: 0, maximum: 65535 },
  FactRef: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "FactKindId" } }, { name: "a", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "b", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true },
  Failure: { kind: "enum", variants: [{ name: "target-unavailable", shape: { kind: "unit" } }, { name: "not-at-location", shape: { kind: "unit" } }, { name: "not-allowed-here", shape: { kind: "unit" } }, { name: "unknown-route", shape: { kind: "unit" } }, { name: "insufficient-col", shape: { kind: "unit" } }, { name: "missing-items", shape: { kind: "unit" } }, { name: "missing-skill", shape: { kind: "unit" } }, { name: "weapon-broken", shape: { kind: "unit" } }, { name: "party-full", shape: { kind: "unit" } }, { name: "boss-engaged", shape: { kind: "unit" } }, { name: "lie-not-allowed", shape: { kind: "unit" } }, { name: "invalid-params", shape: { kind: "unit" } }, { name: "no-room", shape: { kind: "unit" } }, { name: "boss-fallen", shape: { kind: "unit" } }, { name: "route-barred", shape: { kind: "unit" } }, { name: "harmful-food", shape: { kind: "unit" } }, { name: "too-far", shape: { kind: "unit" } }], denyUnknownFields: true },
  FameRung: { kind: "enum", variants: [{ name: "unknown", shape: { kind: "unit" } }, { name: "heard-of-here", shape: { kind: "unit" } }, { name: "known-on-floor", shape: { kind: "unit" } }, { name: "known-everywhere", shape: { kind: "unit" } }], denyUnknownFields: false },
  FeastDayId: { kind: "integer", minimum: 0, maximum: 65535 },
  FightMode: { kind: "enum", variants: [{ name: "habit", shape: { kind: "unit" } }, { name: "by-hand", shape: { kind: "unit" } }], denyUnknownFields: true },
  FirstStatus: { kind: "object", fields: [{ name: "subject", required: true, schema: { kind: "reference", name: "JournalSubject" } }, { name: "day", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  GameHere: { kind: "object", fields: [{ name: "game", required: true, schema: { kind: "reference", name: "GameId" } }, { name: "head", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: false },
  GameId: { kind: "integer", minimum: 0, maximum: 65535 },
  GardenWork: { kind: "enum", variants: [{ name: "sow", shape: { kind: "object", fields: [{ name: "seed", required: true, schema: { kind: "reference", name: "ItemKindId" } }], denyUnknownFields: true } }, { name: "tend", shape: { kind: "unit" } }, { name: "harvest", shape: { kind: "unit" } }], denyUnknownFields: true },
  GatewayCommand: { kind: "object", fields: [{ name: "protocol", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "command", required: true, schema: { kind: "reference", name: "Command" } }], denyUnknownFields: true },
  GatewayEnvelope: { kind: "object", fields: [{ name: "protocol", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "realm", required: false, schema: { kind: "nullable", value: { kind: "string" } } }, { name: "result", required: true, schema: { kind: "reference", name: "GatewayResult" } }], denyUnknownFields: false },
  GatewayFailure: { kind: "object", fields: [{ name: "category", required: true, schema: { kind: "reference", name: "BridgeErrorCategory" } }, { name: "message", required: true, schema: { kind: "string" } }], denyUnknownFields: false },
  GatewayResult: { kind: "enum", variants: [{ name: "ok", shape: { kind: "newtype", value: { kind: "reference", name: "BridgePayload" } } }, { name: "err", shape: { kind: "newtype", value: { kind: "reference", name: "GatewayFailure" } } }], denyUnknownFields: false },
  Gender: { kind: "enum", variants: [{ name: "man", shape: { kind: "unit" } }, { name: "woman", shape: { kind: "unit" } }], denyUnknownFields: false },
  Gift: { kind: "enum", variants: [{ name: "food", shape: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }, { name: "keepsake", shape: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }], denyUnknownFields: true } }], denyUnknownFields: true },
  GoalAbandonStatus: { kind: "object", fields: [{ name: "condition", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "since", required: true, schema: { kind: "reference", name: "SimTime" } }], denyUnknownFields: false },
  GoalKindId: { kind: "integer", minimum: 0, maximum: 65535 },
  GoalOrigin: { kind: "enum", variants: [{ name: "career", shape: { kind: "newtype", value: { kind: "reference", name: "CareerId" } } }, { name: "event", shape: { kind: "newtype", value: { kind: "reference", name: "EventId" } } }, { name: "commitment", shape: { kind: "newtype", value: { kind: "reference", name: "CommitmentId" } } }, { name: "relationship", shape: { kind: "newtype", value: { kind: "reference", name: "PlayerId" } } }], denyUnknownFields: false },
  GoalStatus: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "GoalKindId" } }, { name: "origin", required: true, schema: { kind: "reference", name: "GoalOrigin" } }, { name: "target", required: true, schema: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } }, { name: "priority", required: true, schema: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } }, { name: "progress", required: true, schema: { kind: "reference", name: "Permille" } }, { name: "failures", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "abandonment", required: true, schema: { kind: "array", items: { kind: "reference", name: "GoalAbandonStatus" } } }, { name: "created", required: true, schema: { kind: "reference", name: "SimTime" } }], denyUnknownFields: false },
  Good: { kind: "enum", variants: [{ name: "col", shape: { kind: "object", fields: [{ name: "amount", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true } }, { name: "items", shape: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "qty", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: true } }, { name: "item", shape: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }], denyUnknownFields: true } }, { name: "fact", shape: { kind: "object", fields: [{ name: "fact", required: true, schema: { kind: "reference", name: "FactRef" } }], denyUnknownFields: true } }, { name: "stock", shape: { kind: "object", fields: [{ name: "stock", required: true, schema: { kind: "reference", name: "Stock" } }, { name: "amount", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: true } }, { name: "graded", shape: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "qty", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: true } }, { name: "parts", shape: { kind: "object", fields: [{ name: "part", required: true, schema: { kind: "reference", name: "Part" } }, { name: "qty", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }], denyUnknownFields: true },
  Graded: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "qty", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: false },
  GroupId: { kind: "integer", minimum: 0, maximum: 4294967295 },
  GroupLeaveReason: { kind: "enum", variants: [{ name: "cost", shape: { kind: "unit" } }, { name: "leader", shape: { kind: "unit" } }, { name: "company", shape: { kind: "unit" } }, { name: "fear", shape: { kind: "unit" } }, { name: "death", shape: { kind: "unit" } }, { name: "dismissed", shape: { kind: "unit" } }, { name: "dissolved", shape: { kind: "unit" } }], denyUnknownFields: true },
  GroupLoot: { kind: "enum", variants: [{ name: "by-turn", shape: { kind: "unit" } }, { name: "by-claim", shape: { kind: "unit" } }, { name: "to-the-store", shape: { kind: "unit" } }], denyUnknownFields: false },
  GroupStatus: { kind: "object", fields: [{ name: "group", required: true, schema: { kind: "reference", name: "GroupId" } }, { name: "name", required: true, schema: { kind: "string" } }, { name: "leader", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }, { name: "members", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }, { name: "purse", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "dues", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "owed", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "loot", required: true, schema: { kind: "reference", name: "GroupLoot" } }, { name: "address", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "loot_due", required: true, schema: { kind: "array", items: { kind: "reference", name: "ItemId" } } }, { name: "store", required: true, schema: { kind: "array", items: { kind: "reference", name: "Lot" } } }, { name: "guild", required: true, schema: { kind: "reference", name: "GuildStatus" } }], denyUnknownFields: true },
  GuildAim: { kind: "enum", variants: [{ name: "boss", shape: { kind: "newtype", value: { kind: "reference", name: "BossId" } } }, { name: "chart", shape: { kind: "newtype", value: { kind: "reference", name: "LocationId" } } }, { name: "purse", shape: { kind: "newtype", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }, { name: "recruits", shape: { kind: "newtype", value: { kind: "integer", minimum: 0, maximum: 255 } } }], denyUnknownFields: true },
  GuildBuiltWork: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "GuildWork" } }, { name: "hall", required: true, schema: { kind: "reference", name: "DwellingId" } }, { name: "built", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "lit", required: true, schema: { kind: "boolean" } }], denyUnknownFields: true },
  GuildCombatCommand: { kind: "object", fields: [{ name: "issuer", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "order", required: true, schema: { kind: "reference", name: "GuildCombatOrder" } }, { name: "expires", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "squad", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }], denyUnknownFields: true },
  GuildCombatOrder: { kind: "enum", variants: [{ name: "focus-target", shape: { kind: "unit" } }, { name: "hold-rear", shape: { kind: "unit" } }, { name: "retreat-at", shape: { kind: "newtype", value: { kind: "reference", name: "Permille" } } }], denyUnknownFields: false },
  GuildMeeting: { kind: "object", fields: [{ name: "proposed_rule", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "GuildRule" } } }, { name: "challenger", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "opened", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "until", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "votes", required: true, schema: { kind: "array", items: { kind: "tuple", items: [{ kind: "reference", name: "PlayerId" }, { kind: "boolean" }] } } }], denyUnknownFields: true },
  GuildOfficer: { kind: "object", fields: [{ name: "person", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "power", required: true, schema: { kind: "reference", name: "GuildPower" } }], denyUnknownFields: true },
  GuildPower: { kind: "enum", variants: [{ name: "treasurer", shape: { kind: "unit" } }, { name: "quartermaster", shape: { kind: "unit" } }, { name: "recruiter", shape: { kind: "unit" } }, { name: "marshal", shape: { kind: "unit" } }, { name: "loremaster", shape: { kind: "unit" } }, { name: "steward", shape: { kind: "unit" } }], denyUnknownFields: false },
  GuildRank: { kind: "enum", variants: [{ name: "leader", shape: { kind: "unit" } }, { name: "officer", shape: { kind: "unit" } }, { name: "captain", shape: { kind: "unit" } }, { name: "member", shape: { kind: "unit" } }, { name: "recruit", shape: { kind: "unit" } }], denyUnknownFields: false },
  GuildRegistryEntry: { kind: "object", fields: [{ name: "leader", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }, { name: "group", required: true, schema: { kind: "reference", name: "GroupId" } }, { name: "name", required: true, schema: { kind: "string" } }, { name: "level", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "prestige", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "red", required: true, schema: { kind: "boolean" } }], denyUnknownFields: true },
  GuildRelation: { kind: "object", fields: [{ name: "group", required: true, schema: { kind: "reference", name: "GroupId" } }, { name: "stance", required: true, schema: { kind: "reference", name: "GuildStance" } }, { name: "until", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "promise", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "CommitmentId" } } }], denyUnknownFields: true },
  GuildRule: { kind: "enum", variants: [{ name: "founder", shape: { kind: "unit" } }, { name: "council", shape: { kind: "unit" } }, { name: "assembly", shape: { kind: "unit" } }, { name: "blade", shape: { kind: "unit" } }], denyUnknownFields: false },
  GuildSquad: { kind: "object", fields: [{ name: "captain", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "members", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }], denyUnknownFields: true },
  GuildStance: { kind: "enum", variants: [{ name: "neutral", shape: { kind: "unit" } }, { name: "pact", shape: { kind: "unit" } }, { name: "feud", shape: { kind: "unit" } }, { name: "merger", shape: { kind: "unit" } }], denyUnknownFields: false },
  GuildStandard: { kind: "enum", variants: [{ name: "shield-wall", shape: { kind: "unit" } }, { name: "switch-drill", shape: { kind: "unit" } }, { name: "no-one-left-behind", shape: { kind: "unit" } }, { name: "scouts-eyes", shape: { kind: "unit" } }, { name: "one-voice", shape: { kind: "unit" } }, { name: "quartermaster", shape: { kind: "unit" } }, { name: "iron-discipline", shape: { kind: "unit" } }, { name: "fellowship", shape: { kind: "unit" } }, { name: "hunters", shape: { kind: "unit" } }, { name: "long-road", shape: { kind: "unit" } }, { name: "open-hand", shape: { kind: "unit" } }, { name: "blood-oath", shape: { kind: "unit" } }], denyUnknownFields: false },
  GuildStanding: { kind: "object", fields: [{ name: "legitimacy", required: true, schema: { kind: "integer", minimum: -32768, maximum: 32767 } }, { name: "dependency", required: true, schema: { kind: "integer", minimum: -32768, maximum: 32767 } }, { name: "coercion", required: true, schema: { kind: "integer", minimum: -32768, maximum: 32767 } }, { name: "outside_option", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "LocationId" } } }, { name: "total", required: true, schema: { kind: "integer", minimum: -32768, maximum: 32767 } }, { name: "benefits", required: true, schema: { kind: "integer", minimum: -32768, maximum: 32767 } }, { name: "costs", required: true, schema: { kind: "integer", minimum: -32768, maximum: 32767 } }, { name: "leader", required: true, schema: { kind: "integer", minimum: -32768, maximum: 32767 } }, { name: "grievances", required: true, schema: { kind: "integer", minimum: -32768, maximum: 32767 } }, { name: "name", required: true, schema: { kind: "integer", minimum: -32768, maximum: 32767 } }], denyUnknownFields: true },
  GuildStatus: { kind: "object", fields: [{ name: "level", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "capacity", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "prestige", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "registration_shortfall", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "registration_members", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "registration_fee", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "rule", required: true, schema: { kind: "reference", name: "GuildRule" } }, { name: "officers", required: true, schema: { kind: "array", items: { kind: "reference", name: "GuildOfficer" } } }, { name: "halls", required: true, schema: { kind: "array", items: { kind: "reference", name: "DwellingId" } } }, { name: "works", required: true, schema: { kind: "array", items: { kind: "reference", name: "GuildBuiltWork" } } }, { name: "combat_commands", required: true, schema: { kind: "array", items: { kind: "reference", name: "GuildCombatCommand" } } }, { name: "standards", required: true, schema: { kind: "array", items: { kind: "reference", name: "GuildStandard" } } }, { name: "standards_changed", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "SimTime" } } }, { name: "squads", required: true, schema: { kind: "array", items: { kind: "reference", name: "GuildSquad" } } }, { name: "aim", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "GuildAim" } } }, { name: "probation_days", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "open_admission", required: true, schema: { kind: "boolean" } }, { name: "shelter", required: true, schema: { kind: "boolean" } }, { name: "red", required: true, schema: { kind: "boolean" } }, { name: "rank", required: true, schema: { kind: "reference", name: "GuildRank" } }, { name: "attack_order", required: false, schema: { kind: "nullable", value: { kind: "tuple", items: [{ kind: "reference", name: "PlayerId" }, { kind: "reference", name: "PlayerId" }] } } }, { name: "knowledge_day", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "standing", required: true, schema: { kind: "reference", name: "GuildStanding" } }, { name: "backing", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }, { name: "grievances", required: true, schema: { kind: "array", items: { kind: "tuple", items: [{ kind: "reference", name: "SimTime" }, { kind: "integer", minimum: 0, maximum: 255 }] } } }, { name: "meeting", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "GuildMeeting" } } }, { name: "stances", required: true, schema: { kind: "array", items: { kind: "reference", name: "GuildRelation" } } }, { name: "pool_count", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "missed_fees", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "next_level_fee", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }, { name: "next_level_mark", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }], denyUnknownFields: true },
  GuildWork: { kind: "enum", variants: [{ name: "mess", shape: { kind: "unit" } }, { name: "dormitory", shape: { kind: "unit" } }, { name: "bathhouse", shape: { kind: "unit" } }, { name: "infirmary", shape: { kind: "unit" } }, { name: "forge", shape: { kind: "unit" } }, { name: "workshop", shape: { kind: "unit" } }, { name: "kitchen", shape: { kind: "unit" } }, { name: "still-room", shape: { kind: "unit" } }, { name: "library", shape: { kind: "unit" } }, { name: "yard", shape: { kind: "unit" } }, { name: "vault", shape: { kind: "unit" } }, { name: "war-room", shape: { kind: "unit" } }, { name: "memorial", shape: { kind: "unit" } }, { name: "trophy-hall", shape: { kind: "unit" } }, { name: "cellar", shape: { kind: "unit" } }, { name: "soup-kitchen", shape: { kind: "unit" } }], denyUnknownFields: false },
  HabitId: { kind: "integer", minimum: 0, maximum: 65535 },
  HabitStatus: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "HabitId" } }, { name: "level", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: false },
  HandedDown: { kind: "object", fields: [{ name: "recipe", required: true, schema: { kind: "reference", name: "RecipeId" } }, { name: "from", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "event", required: true, schema: { kind: "reference", name: "EventId" } }, { name: "hands", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "cooked", required: true, schema: { kind: "boolean" } }], denyUnknownFields: false },
  HomeStatus: { kind: "object", fields: [{ name: "dwelling", required: true, schema: { kind: "reference", name: "DwellingId" } }, { name: "housemates", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }, { name: "paid_through_day", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "share", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "missed", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "owed", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "nights_away", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "comfort", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "furnishings", required: true, schema: { kind: "array", items: { kind: "reference", name: "ItemId" } } }, { name: "store", required: true, schema: { kind: "array", items: { kind: "reference", name: "Lot" } } }, { name: "places", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "places_used", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: false },
  HouseEventHere: { kind: "object", fields: [{ name: "slot", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "pastime", required: true, schema: { kind: "reference", name: "PastimeId" } }], denyUnknownFields: false },
  HouseVisits: { kind: "object", fields: [{ name: "keeper", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "visits", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "last_day", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "left", required: true, schema: { kind: "boolean" } }], denyUnknownFields: true },
  Hurt: { kind: "object", fields: [{ name: "bleeding", required: true, schema: { kind: "boolean" } }, { name: "open", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "dressing", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "unset", required: true, schema: { kind: "boolean" } }, { name: "infection", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: false },
  Impression: { kind: "object", fields: [{ name: "impression", required: true, schema: { kind: "reference", name: "ImpressionId" } }, { name: "about", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "support", required: true, schema: { kind: "array", items: { kind: "nullable", value: { kind: "reference", name: "IncidentRef" } }, maximumItems: 4, exactItems: 4 } }], denyUnknownFields: true },
  ImpressionId: { kind: "integer", minimum: 0, maximum: 65535 },
  InboxMessage: { kind: "object", fields: [{ name: "id", required: true, schema: { kind: "reference", name: "MessageId" } }, { name: "from", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "time", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "content", required: true, schema: { kind: "reference", name: "MessageContent" } }, { name: "via", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "StoryletId" } } }, { name: "appeal", required: true, schema: { kind: "integer", minimum: -128, maximum: 127 } }], denyUnknownFields: false },
  Incident: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "IncidentKindId" } }, { name: "doer", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "target", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }, { name: "day", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "place", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "LocationId" } } }, { name: "source", required: true, schema: { kind: "reference", name: "IncidentSource" } }, { name: "evidence", required: true, schema: { kind: "reference", name: "EvidenceStatus" } }, { name: "confidence", required: true, schema: { kind: "reference", name: "Permille" } }, { name: "hops", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "learned", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "status", required: true, schema: { kind: "reference", name: "IncidentStatus" } }], denyUnknownFields: true },
  IncidentAssertion: { kind: "object", fields: [{ name: "incident", required: true, schema: { kind: "reference", name: "IncidentRef" } }, { name: "doer", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }], denyUnknownFields: true },
  IncidentKindId: { kind: "integer", minimum: 0, maximum: 65535 },
  IncidentRef: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "IncidentKindId" } }, { name: "doer", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "target", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }, { name: "day", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true },
  IncidentSource: { kind: "enum", variants: [{ name: "took-part", shape: { kind: "unit" } }, { name: "saw", shape: { kind: "unit" } }, { name: "told", shape: { kind: "object", fields: [{ name: "by", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "read", shape: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }], denyUnknownFields: true } }, { name: "board", shape: { kind: "object", fields: [{ name: "location", required: true, schema: { kind: "reference", name: "LocationId" } }], denyUnknownFields: true } }], denyUnknownFields: true },
  IncidentStatus: { kind: "enum", variants: [{ name: "held", shape: { kind: "unit" } }, { name: "contested", shape: { kind: "unit" } }, { name: "withdrawn", shape: { kind: "unit" } }], denyUnknownFields: true },
  InjuryStatus: { kind: "object", fields: [{ name: "part", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "part_name", required: true, schema: { kind: "string" } }, { name: "wound", required: false, schema: { kind: "nullable", value: { kind: "string" } } }, { name: "severity", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "permanent", required: true, schema: { kind: "boolean" } }, { name: "needs_treatment", required: true, schema: { kind: "boolean" } }, { name: "treated", required: true, schema: { kind: "boolean" } }, { name: "support_until", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "SimTime" } } }, { name: "open", required: true, schema: { kind: "boolean" } }, { name: "dressing", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "infected", required: true, schema: { kind: "boolean" } }, { name: "severable", required: true, schema: { kind: "boolean" } }, { name: "prosthetic", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "ItemId" } } }, { name: "limb", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "ItemKindId" } } }, { name: "mends", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "SimTime" } } }], denyUnknownFields: false },
  InnQuote: { kind: "object", fields: [{ name: "fee", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "minutes", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: false },
  InputOutcome: { kind: "object", fields: [{ name: "order", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "at", required: true, schema: { kind: "reference", name: "SimInstant" } }, { name: "stage", required: true, schema: { kind: "reference", name: "InputStage" } }, { name: "result", required: true, schema: { kind: "enum", variants: [{ name: "ok", shape: { kind: "newtype", value: { kind: "nullable", value: { kind: "reference", name: "TurnReport" } } } }, { name: "err", shape: { kind: "newtype", value: { kind: "string" } } }], denyUnknownFields: true } }], denyUnknownFields: false },
  InputStage: { kind: "enum", variants: [{ name: "scheduled", shape: { kind: "unit" } }, { name: "applied", shape: { kind: "unit" } }, { name: "rejected", shape: { kind: "unit" } }, { name: "superseded", shape: { kind: "unit" } }], denyUnknownFields: false },
  Intent: { kind: "enum", variants: [{ name: "act", shape: { kind: "object", fields: [{ name: "opportunity", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "turn", required: true, schema: { kind: "reference", name: "Turn" } }], denyUnknownFields: true } }, { name: "set-plan", shape: { kind: "object", fields: [{ name: "plan", required: true, schema: { kind: "reference", name: "StandingPlan" } }], denyUnknownFields: true } }, { name: "move", shape: { kind: "object", fields: [{ name: "scene", required: true, schema: { kind: "reference", name: "SceneId" } }, { name: "to", required: true, schema: { kind: "reference", name: "TilePoint" } }], denyUnknownFields: true } }], denyUnknownFields: true },
  IntentionStatus: { kind: "object", fields: [{ name: "goal", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "method", required: true, schema: { kind: "reference", name: "MethodId" } }, { name: "step", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "steps", required: true, schema: { kind: "array", items: { kind: "reference", name: "BoundStep" }, maximumItems: 8 } }, { name: "last_step_at", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "assumptions", required: true, schema: { kind: "array", items: { kind: "reference", name: "AssumptionStatus" }, maximumItems: 4 } }, { name: "utility", required: true, schema: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } }, { name: "started", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "protected_until", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "failures", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "reasons", required: true, schema: { kind: "array", items: { kind: "reference", name: "Reason" }, maximumItems: 3 } }], denyUnknownFields: false },
  InventoryEntry: { kind: "object", fields: [{ name: "item", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "ItemId" } } }, { name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "qty", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "plus", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "durability", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "grade", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: false },
  ItemId: { kind: "integer", minimum: 0, maximum: 4294967295 },
  ItemKindId: { kind: "integer", minimum: 0, maximum: 65535 },
  ItemRequirement: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "qty", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: false },
  JoinReceipt: { kind: "enum", variants: [{ name: "admitted", shape: { kind: "object", fields: [{ name: "request_id", required: true, schema: { kind: "string" } }, { name: "identity", required: true, schema: { kind: "reference", name: "BridgeIdentity" } }], denyUnknownFields: false } }, { name: "refused", shape: { kind: "object", fields: [{ name: "request_id", required: true, schema: { kind: "string" } }, { name: "reason", required: true, schema: { kind: "reference", name: "JoinRefusal" } }], denyUnknownFields: false } }], denyUnknownFields: false },
  JoinRefusal: { kind: "enum", variants: [{ name: "profile-used", shape: { kind: "unit" } }, { name: "capacity", shape: { kind: "unit" } }, { name: "no-name", shape: { kind: "unit" } }, { name: "realm-ended", shape: { kind: "unit" } }], denyUnknownFields: false },
  JournalSubject: { kind: "enum", variants: [{ name: "moment", shape: { kind: "newtype", value: { kind: "reference", name: "MomentId" } } }, { name: "dish", shape: { kind: "newtype", value: { kind: "reference", name: "ItemKindId" } } }, { name: "fish", shape: { kind: "newtype", value: { kind: "reference", name: "ItemKindId" } } }, { name: "plant", shape: { kind: "newtype", value: { kind: "reference", name: "ItemKindId" } } }, { name: "place", shape: { kind: "newtype", value: { kind: "reference", name: "LocationId" } } }, { name: "song", shape: { kind: "newtype", value: { kind: "reference", name: "MomentId" } } }, { name: "keepsake", shape: { kind: "newtype", value: { kind: "reference", name: "MomentId" } } }], denyUnknownFields: false },
  KeepsakeStatus: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }, { name: "moment", required: true, schema: { kind: "reference", name: "MomentId" } }, { name: "title", required: true, schema: { kind: "string" } }, { name: "given", required: true, schema: { kind: "boolean" } }], denyUnknownFields: false },
  KeptTavern: { kind: "object", fields: [{ name: "town", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "since", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "rent", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "paid_through_day", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "takings", required: true, schema: { kind: "array", items: { kind: "integer", minimum: 0, maximum: 4294967295 }, maximumItems: 2, exactItems: 2 } }, { name: "short_weeks", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "credit", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }, { name: "guild", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "GroupId" } } }, { name: "regulars", required: true, schema: { kind: "array", items: { kind: "reference", name: "RegularStatus" } } }], denyUnknownFields: false },
  KnownMoment: { kind: "object", fields: [{ name: "moment", required: true, schema: { kind: "reference", name: "MomentId" } }, { name: "title", required: true, schema: { kind: "string" } }, { name: "describe", required: true, schema: { kind: "string" } }, { name: "first_finder", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }, { name: "name", required: false, schema: { kind: "nullable", value: { kind: "string" } } }, { name: "can_name", required: true, schema: { kind: "boolean" } }], denyUnknownFields: false },
  LarderStatus: { kind: "object", fields: [{ name: "pantry", required: true, schema: { kind: "array", items: { kind: "reference", name: "Graded" } } }, { name: "last_meals", required: true, schema: { kind: "array", items: { kind: "reference", name: "ItemKindId" } } }, { name: "drunk_today", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "remembered", required: false, schema: { kind: "array", items: { kind: "reference", name: "RememberedMeal" } } }, { name: "signature", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "ItemKindId" } } }, { name: "houses", required: false, schema: { kind: "array", items: { kind: "reference", name: "HouseVisits" } } }, { name: "last_counter", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "CounterVisit" } } }], denyUnknownFields: false },
  LeisureStatus: { kind: "object", fields: [{ name: "lifestyle", required: true, schema: { kind: "array", items: { kind: "reference", name: "SheetTrait" } } }, { name: "recent", required: true, schema: { kind: "array", items: { kind: "reference", name: "PastimeDone" } } }, { name: "minutes_today", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "withdrawn_until", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }, { name: "mourning_until", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }, { name: "outing", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "OutingStatus" } } }, { name: "asked_day", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }], denyUnknownFields: false },
  LifecycleEvent: { kind: "object", fields: [{ name: "sequence", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "normalized_order", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "actor", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "generation", required: true, schema: { kind: "reference", name: "AuthorityGeneration" } }, { name: "opportunity", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "at", required: true, schema: { kind: "reference", name: "SimInstant" } }, { name: "outcome", required: true, schema: { kind: "reference", name: "LifecycleOutcome" } }], denyUnknownFields: true },
  LifecycleInterruption: { kind: "enum", variants: [{ name: "activity-interrupted", shape: { kind: "unit" } }, { name: "death", shape: { kind: "unit" } }], denyUnknownFields: false },
  LifecycleOutcome: { kind: "enum", variants: [{ name: "started", shape: { kind: "object", fields: [{ name: "episode", required: true, schema: { kind: "reference", name: "EpisodeId" } }, { name: "participants", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }, { name: "report", required: true, schema: { kind: "reference", name: "TurnReport" } }], denyUnknownFields: false } }, { name: "completed", shape: { kind: "object", fields: [{ name: "episode", required: true, schema: { kind: "reference", name: "EpisodeId" } }, { name: "participants", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }, { name: "report", required: true, schema: { kind: "reference", name: "TurnReport" } }, { name: "evidence", required: true, schema: { kind: "reference", name: "ActionOutcome" } }], denyUnknownFields: false } }, { name: "interrupted", shape: { kind: "object", fields: [{ name: "episode", required: true, schema: { kind: "reference", name: "EpisodeId" } }, { name: "participants", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }, { name: "report", required: true, schema: { kind: "reference", name: "TurnReport" } }, { name: "reason", required: true, schema: { kind: "reference", name: "LifecycleInterruption" } }], denyUnknownFields: false } }, { name: "immediate", shape: { kind: "object", fields: [{ name: "episode", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EpisodeId" } } }, { name: "report", required: true, schema: { kind: "reference", name: "TurnReport" } }], denyUnknownFields: false } }, { name: "refused", shape: { kind: "object", fields: [{ name: "reason", required: true, schema: { kind: "reference", name: "LifecycleRefusal" } }], denyUnknownFields: false } }], denyUnknownFields: false },
  LifecyclePage: { kind: "object", fields: [{ name: "events", required: true, schema: { kind: "array", items: { kind: "reference", name: "LifecycleEvent" } } }, { name: "oldest_sequence", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "next_sequence", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true },
  LifecycleRefusal: { kind: "enum", variants: [{ name: "input", shape: { kind: "object", fields: [{ name: "reason", required: true, schema: { kind: "string" } }], denyUnknownFields: false } }, { name: "turn", shape: { kind: "object", fields: [{ name: "report", required: true, schema: { kind: "reference", name: "TurnReport" } }], denyUnknownFields: false } }, { name: "superseded", shape: { kind: "unit" } }, { name: "combat-fallback", shape: { kind: "object", fields: [{ name: "reason", required: true, schema: { kind: "string" } }], denyUnknownFields: false } }], denyUnknownFields: false },
  LocalCare: { kind: "object", fields: [{ name: "healer", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "CareQuote" } } }, { name: "practices", required: true, schema: { kind: "array", items: { kind: "reference", name: "PracticeQuote" } } }], denyUnknownFields: false },
  LocalHousing: { kind: "object", fields: [{ name: "beds", required: true, schema: { kind: "array", items: { kind: "reference", name: "BedQuote" } } }, { name: "dwellings", required: true, schema: { kind: "array", items: { kind: "reference", name: "DwellingQuote" } } }, { name: "estate", required: true, schema: { kind: "array", items: { kind: "reference", name: "EstateQuote" } } }], denyUnknownFields: false },
  LocalLeisure: { kind: "object", fields: [{ name: "market_day", required: true, schema: { kind: "boolean" } }, { name: "feast", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "FeastDayId" } } }, { name: "pastimes", required: true, schema: { kind: "array", items: { kind: "reference", name: "PastimeOffer" } } }, { name: "at_leisure", required: true, schema: { kind: "array", items: { kind: "reference", name: "AtLeisure" } } }, { name: "withdrawn", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }, { name: "cook_off", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "CookOffStatus" } } }], denyUnknownFields: false },
  LocalLife: { kind: "object", fields: [{ name: "weather", required: true, schema: { kind: "reference", name: "Weather" } }, { name: "waters", required: true, schema: { kind: "array", items: { kind: "reference", name: "WaterHere" } } }, { name: "market", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "StockQuotes" } } }, { name: "housing", required: true, schema: { kind: "reference", name: "LocalHousing" } }, { name: "stations", required: true, schema: { kind: "array", items: { kind: "reference", name: "StationQuote" } } }, { name: "leisure", required: true, schema: { kind: "reference", name: "LocalLeisure" } }, { name: "care", required: false, schema: { kind: "reference", name: "LocalCare" } }, { name: "game", required: false, schema: { kind: "array", items: { kind: "reference", name: "GameHere" } } }, { name: "counters", required: false, schema: { kind: "array", items: { kind: "reference", name: "CounterQuote" } } }, { name: "tavern", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "TavernHere" } } }, { name: "songs", required: false, schema: { kind: "array", items: { kind: "reference", name: "SongHere" } } }, { name: "soup_kitchens", required: false, schema: { kind: "array", items: { kind: "reference", name: "GroupId" } } }], denyUnknownFields: false },
  LocalPerception: { kind: "object", fields: [{ name: "crime", required: true, schema: { kind: "reference", name: "CrimeBoard" } }, { name: "location", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "inn", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "InnQuote" } } }, { name: "players", required: true, schema: { kind: "array", items: { kind: "reference", name: "PerceivedPlayer" } } }, { name: "vendors", required: true, schema: { kind: "array", items: { kind: "reference", name: "VendorStatus" } } }, { name: "quest_givers", required: true, schema: { kind: "array", items: { kind: "reference", name: "QuestStatus" } } }, { name: "landmarks", required: true, schema: { kind: "array", items: { kind: "string" } } }, { name: "routes", required: true, schema: { kind: "array", items: { kind: "reference", name: "RouteStatus" } } }, { name: "barred", required: true, schema: { kind: "array", items: { kind: "reference", name: "BarredRoute" } } }, { name: "life", required: true, schema: { kind: "reference", name: "LocalLife" } }], denyUnknownFields: false },
  LocationId: { kind: "integer", minimum: 0, maximum: 65535 },
  Lodging: { kind: "enum", variants: [{ name: "rough", shape: { kind: "unit" } }, { name: "bunk", shape: { kind: "unit" } }, { name: "room", shape: { kind: "unit" } }], denyUnknownFields: false },
  LossStatus: { kind: "object", fields: [{ name: "deceased", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "learned", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "event", required: true, schema: { kind: "reference", name: "EventId" } }, { name: "bond", required: true, schema: { kind: "integer", minimum: -32768, maximum: 32767 } }, { name: "acute_until", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "supported", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EventId" } } }], denyUnknownFields: false },
  Lot: { kind: "object", fields: [{ name: "by", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "good", required: true, schema: { kind: "reference", name: "Good" } }], denyUnknownFields: false },
  MakingStatus: { kind: "object", fields: [{ name: "stocks", required: true, schema: { kind: "array", items: { kind: "integer", minimum: 0, maximum: 65535 }, maximumItems: 5, exactItems: 5 } }, { name: "parts", required: true, schema: { kind: "array", items: { kind: "integer", minimum: 0, maximum: 255 }, maximumItems: 5, exactItems: 5 } }, { name: "recipes", required: true, schema: { kind: "array", items: { kind: "reference", name: "RecipeId" } } }, { name: "batches", required: true, schema: { kind: "array", items: { kind: "reference", name: "BatchStatus" } } }, { name: "plots", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlotStatus" } } }, { name: "apprenticeships", required: true, schema: { kind: "array", items: { kind: "reference", name: "ApprenticeshipStatus" } } }, { name: "handed_down", required: true, schema: { kind: "array", items: { kind: "reference", name: "HandedDown" } } }], denyUnknownFields: false },
  MapStatus: { kind: "object", fields: [{ name: "places", required: true, schema: { kind: "array", items: { kind: "reference", name: "LocationId" } } }, { name: "ways", required: true, schema: { kind: "array", items: { kind: "reference", name: "MapWay" } } }], denyUnknownFields: false },
  MapWay: { kind: "object", fields: [{ name: "from", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "to", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "minutes", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "open", required: true, schema: { kind: "boolean" } }], denyUnknownFields: false },
  Mark: { kind: "enum", variants: [{ name: "clear", shape: { kind: "unit" } }, { name: "orange", shape: { kind: "unit" } }, { name: "red", shape: { kind: "unit" } }], denyUnknownFields: true },
  MarriageEnd: { kind: "enum", variants: [{ name: "separation", shape: { kind: "unit" } }, { name: "death", shape: { kind: "unit" } }], denyUnknownFields: false },
  MarriageId: { kind: "integer", minimum: 0, maximum: 4294967295 },
  MarriageStatus: { kind: "object", fields: [{ name: "exclusive", required: true, schema: { kind: "boolean" } }, { name: "id", required: true, schema: { kind: "reference", name: "MarriageId" } }, { name: "first_spouse", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "second_spouse", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "began", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "ended", required: false, schema: { kind: "nullable", value: { kind: "tuple", items: [{ kind: "reference", name: "SimTime" }, { kind: "reference", name: "MarriageEnd" }] } } }], denyUnknownFields: true },
  MealMemory: { kind: "enum", variants: [{ name: "with-loved", shape: { kind: "object", fields: [{ name: "loved", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: false } }, { name: "after-boss", shape: { kind: "object", fields: [{ name: "boss", required: true, schema: { kind: "reference", name: "BossId" } }], denyUnknownFields: false } }, { name: "cook-off-won", shape: { kind: "object", fields: [{ name: "feast", required: true, schema: { kind: "reference", name: "FeastDayId" } }], denyUnknownFields: false } }], denyUnknownFields: false },
  MedicineStatus: { kind: "object", fields: [{ name: "kit", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "Graded" } } }, { name: "practice", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "LocationId" } } }, { name: "hand", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: false },
  MemoryStatus: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "string" } }, { name: "event", required: true, schema: { kind: "reference", name: "EventId" } }, { name: "time", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "weight", required: true, schema: { kind: "integer", minimum: -32768, maximum: 32767 } }, { name: "text", required: true, schema: { kind: "string" } }], denyUnknownFields: false },
  MenuLine: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "price", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true },
  MessageContent: { kind: "enum", variants: [{ name: "proposal", shape: { kind: "newtype", value: { kind: "reference", name: "Proposal" } } }, { name: "information", shape: { kind: "newtype", value: { kind: "array", items: { kind: "reference", name: "BeliefStatus" } } } }, { name: "reply", shape: { kind: "object", fields: [{ name: "message", required: true, schema: { kind: "reference", name: "MessageId" } }, { name: "accept", required: true, schema: { kind: "boolean" } }], denyUnknownFields: false } }], denyUnknownFields: false },
  MessageId: { kind: "integer", minimum: 0, maximum: 4294967295 },
  MethodId: { kind: "integer", minimum: 0, maximum: 65535 },
  MindStatus: { kind: "object", fields: [{ name: "traits", required: true, schema: { kind: "array", items: { kind: "reference", name: "TraitStatus" } } }, { name: "career", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "CareerId" } } }, { name: "career_since", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "candidate_career", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "CareerId" } } }, { name: "candidate_reviews", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "last_review_day", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }, { name: "recent_shock", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "ShockStatus" } } }, { name: "unproductive_training", required: true, schema: { kind: "array", items: { kind: "reference", name: "UnproductiveTrainingStatus" } } }, { name: "goals", required: true, schema: { kind: "array", items: { kind: "reference", name: "GoalStatus" }, maximumItems: 3 } }, { name: "intention", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "IntentionStatus" } } }], denyUnknownFields: false },
  MomentId: { kind: "integer", minimum: 0, maximum: 65535 },
  MonsterId: { kind: "integer", minimum: 0, maximum: 65535 },
  NameId: { kind: "integer", minimum: 0, maximum: 65535 },
  NerveStatus: { kind: "object", fields: [{ name: "support_available", required: true, schema: { kind: "boolean" } }, { name: "losses", required: true, schema: { kind: "array", items: { kind: "reference", name: "LossStatus" } } }, { name: "background_loss_until", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "poor_sleep_until", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }, { name: "no_rest_until", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "SimTime" } } }, { name: "unfed_until", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }, { name: "asked_turnback", required: true, schema: { kind: "boolean" } }, { name: "level", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "highest", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "armed", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "breaks", required: true, schema: { kind: "array", items: { kind: "integer", minimum: 0, maximum: 65535 }, maximumItems: 5, exactItems: 5 } }, { name: "holds", required: true, schema: { kind: "array", items: { kind: "integer", minimum: 0, maximum: 65535 }, maximumItems: 5, exactItems: 5 } }, { name: "marks", required: true, schema: { kind: "array", items: { kind: "reference", name: "SheetTrait" } } }, { name: "light_until", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "SimTime" } } }, { name: "confided_day", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }, { name: "collapse_until", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }, { name: "wandering_until", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }], denyUnknownFields: false },
  NormalizedInput: { kind: "object", fields: [{ name: "at", required: true, schema: { kind: "reference", name: "SimInstant" } }, { name: "order", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "after", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "input", required: true, schema: { kind: "reference", name: "SessionInput" } }], denyUnknownFields: false },
  NpcService: { kind: "enum", variants: [{ name: "upgrade", shape: { kind: "object", fields: [{ name: "plus", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: true } }, { name: "repair", shape: { kind: "unit" } }], denyUnknownFields: true },
  NpcServiceQuote: { kind: "enum", variants: [{ name: "repair", shape: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }, { name: "fee", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false } }, { name: "upgrade", shape: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }, { name: "plus", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "fee", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "recipe", required: true, schema: { kind: "reference", name: "RecipeId" } }, { name: "success", required: true, schema: { kind: "reference", name: "Permille" } }], denyUnknownFields: false } }], denyUnknownFields: false },
  ObligationDuty: { kind: "enum", variants: [{ name: "guild-backing", shape: { kind: "object", fields: [{ name: "group", required: true, schema: { kind: "reference", name: "GroupId" } }, { name: "challenger", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: false } }, { name: "guild-pact", shape: { kind: "object", fields: [{ name: "group", required: true, schema: { kind: "reference", name: "GroupId" } }], denyUnknownFields: false } }, { name: "membership", shape: { kind: "object", fields: [{ name: "group", required: true, schema: { kind: "reference", name: "GroupId" } }], denyUnknownFields: false } }, { name: "dues", shape: { kind: "object", fields: [{ name: "group", required: true, schema: { kind: "reference", name: "GroupId" } }, { name: "amount", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false } }, { name: "attend", shape: { kind: "unit" } }, { name: "give", shape: { kind: "object", fields: [{ name: "goods", required: true, schema: { kind: "reference", name: "Bundle" } }], denyUnknownFields: false } }, { name: "make", shape: { kind: "object", fields: [{ name: "recipe", required: true, schema: { kind: "reference", name: "RecipeId" } }, { name: "item", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "ItemId" } } }], denyUnknownFields: false } }, { name: "deliver", shape: { kind: "unit" } }, { name: "return", shape: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }], denyUnknownFields: false } }, { name: "escort", shape: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "LocationId" } }], denyUnknownFields: false } }, { name: "raid-signup", shape: { kind: "unit" } }], denyUnknownFields: false },
  ObligationState: { kind: "enum", variants: [{ name: "pending", shape: { kind: "unit" } }, { name: "kept", shape: { kind: "unit" } }, { name: "broken", shape: { kind: "unit" } }, { name: "withdrawn", shape: { kind: "unit" } }, { name: "cancelled", shape: { kind: "unit" } }], denyUnknownFields: false },
  ObligationStatus: { kind: "object", fields: [{ name: "player", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "duty", required: true, schema: { kind: "reference", name: "ObligationDuty" } }, { name: "state", required: true, schema: { kind: "reference", name: "ObligationState" } }], denyUnknownFields: false },
  Observation: { kind: "object", fields: [{ name: "protocol", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "run_end", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "RunEnd" } } }, { name: "time", required: true, schema: { kind: "reference", name: "Clock" } }, { name: "self", required: true, schema: { kind: "reference", name: "SelfStatus" } }, { name: "mind", required: true, schema: { kind: "reference", name: "MindStatus" } }, { name: "here", required: true, schema: { kind: "reference", name: "LocalPerception" } }, { name: "last_outcome", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "ActionOutcome" } } }, { name: "map", required: true, schema: { kind: "reference", name: "MapStatus" } }, { name: "beliefs", required: true, schema: { kind: "array", items: { kind: "reference", name: "BeliefStatus" } } }, { name: "relationships", required: true, schema: { kind: "array", items: { kind: "reference", name: "RelationshipStatus" } } }, { name: "inbox", required: true, schema: { kind: "array", items: { kind: "reference", name: "InboxMessage" } } }, { name: "commitments", required: true, schema: { kind: "array", items: { kind: "reference", name: "CommitmentStatus" } } }, { name: "opportunities", required: true, schema: { kind: "array", items: { kind: "reference", name: "Opportunity" } } }, { name: "failures", required: true, schema: { kind: "array", items: { kind: "reference", name: "Failure" } } }, { name: "battle", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "BattleRequest" } } }, { name: "scene", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "SceneStatus" } } }], denyUnknownFields: false },
  OfferedItem: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }, { name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "plus", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "durability", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "facts", required: true, schema: { kind: "array", items: { kind: "reference", name: "FactRef" } } }, { name: "author", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }], denyUnknownFields: false },
  Opportunity: { kind: "object", fields: [{ name: "storylet", required: true, schema: { kind: "reference", name: "StoryletId" } }, { name: "description", required: true, schema: { kind: "string" } }, { name: "cast", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }, { name: "act", required: true, schema: { kind: "reference", name: "Act" } }], denyUnknownFields: false },
  OutingStatus: { kind: "object", fields: [{ name: "pastime", required: true, schema: { kind: "reference", name: "PastimeId" } }, { name: "with", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "until", required: true, schema: { kind: "reference", name: "SimTime" } }], denyUnknownFields: false },
  PackStatus: { kind: "object", fields: [{ name: "places", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "used", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "belt_places", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "belt", required: true, schema: { kind: "array", items: { kind: "reference", name: "Graded" } } }, { name: "packed", required: true, schema: { kind: "boolean" } }, { name: "style", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 65535 } } }], denyUnknownFields: false },
  Part: { kind: "enum", variants: [{ name: "haft", shape: { kind: "unit" } }, { name: "grip", shape: { kind: "unit" } }, { name: "fittings", shape: { kind: "unit" } }, { name: "cask", shape: { kind: "unit" } }, { name: "pot", shape: { kind: "unit" } }], denyUnknownFields: false },
  PartyId: { kind: "integer", minimum: 0, maximum: 4294967295 },
  PartyStatus: { kind: "object", fields: [{ name: "id", required: true, schema: { kind: "reference", name: "PartyId" } }, { name: "suspended", required: true, schema: { kind: "boolean" } }, { name: "leader", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "members", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }, { name: "next_action", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "Action" } } }], denyUnknownFields: false },
  PastimeDone: { kind: "object", fields: [{ name: "pastime", required: true, schema: { kind: "reference", name: "PastimeId" } }, { name: "day", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  PastimeId: { kind: "integer", minimum: 0, maximum: 65535 },
  PastimeOffer: { kind: "object", fields: [{ name: "pastime", required: true, schema: { kind: "reference", name: "PastimeId" } }, { name: "fee", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "comfort", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: false },
  PerceivedPlayer: { kind: "object", fields: [{ name: "spouse", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }, { name: "mark", required: true, schema: { kind: "reference", name: "Mark" } }, { name: "group", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "GroupId" } } }, { name: "rank", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "GuildRank" } } }, { name: "nerve_band", required: false, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "asked_turnback", required: false, schema: { kind: "boolean" } }, { name: "player", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "gender", required: true, schema: { kind: "reference", name: "Gender" } }, { name: "age", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "level", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "weapon", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EquipmentStatus" } } }, { name: "missing_parts", required: true, schema: { kind: "array", items: { kind: "reference", name: "ItemKindId" } } }, { name: "party", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "PartyId" } } }, { name: "joining_party", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "PartyId" } } }, { name: "raid", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "RaidId" } } }, { name: "hurt", required: true, schema: { kind: "reference", name: "Hurt" } }], denyUnknownFields: false },
  Permille: { kind: "integer", minimum: 0, maximum: 1000 },
  PlanMode: { kind: "enum", variants: [{ name: "live-intervention", shape: { kind: "unit" } }, { name: "authorized-autonomy", shape: { kind: "unit" } }, { name: "seek-safety", shape: { kind: "unit" } }], denyUnknownFields: false },
  PlayerId: { kind: "integer", minimum: 0, maximum: 4294967295 },
  PlotId: { kind: "integer", minimum: 0, maximum: 65535 },
  PlotStatus: { kind: "object", fields: [{ name: "plot", required: true, schema: { kind: "reference", name: "PlotId" } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "area", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "soil", required: true, schema: { kind: "reference", name: "SoilId" } }, { name: "rent", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "crop", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "CropStatus" } } }], denyUnknownFields: false },
  Policy: { kind: "object", fields: [{ name: "potion_below", required: true, schema: { kind: "reference", name: "Permille" } }, { name: "retreat_below", required: true, schema: { kind: "reference", name: "Permille" } }, { name: "tavern_talk", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "share", required: true, schema: { kind: "reference", name: "ShareMode" } }, { name: "fights", required: true, schema: { kind: "reference", name: "FightMode" } }, { name: "encounters", required: true, schema: { kind: "reference", name: "EncounterPolicy" } }, { name: "lodging", required: true, schema: { kind: "reference", name: "Lodging" } }], denyUnknownFields: true },
  PostingId: { kind: "integer", minimum: 0, maximum: 4294967295 },
  PracticeQuote: { kind: "object", fields: [{ name: "medic", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "quote", required: true, schema: { kind: "reference", name: "CareQuote" } }, { name: "supports_closed_wound", required: true, schema: { kind: "boolean" } }], denyUnknownFields: false },
  Presumed: { kind: "object", fields: [{ name: "what", required: true, schema: { kind: "reference", name: "PresumedWhat" } }, { name: "when", required: true, schema: { kind: "reference", name: "SimTime" } }], denyUnknownFields: true },
  PresumedWhat: { kind: "enum", variants: [{ name: "fact", shape: { kind: "object", fields: [{ name: "fact", required: true, schema: { kind: "reference", name: "FactRef" } }, { name: "value", required: true, schema: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } }], denyUnknownFields: true } }, { name: "incident", shape: { kind: "object", fields: [{ name: "incident", required: true, schema: { kind: "reference", name: "IncidentRef" } }], denyUnknownFields: true } }], denyUnknownFields: true },
  Proposal: { kind: "enum", variants: [{ name: "duel", shape: { kind: "object", fields: [{ name: "terms", required: true, schema: { kind: "reference", name: "DuelTerms" } }, { name: "public", required: true, schema: { kind: "boolean" } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "bribe", shape: { kind: "object", fields: [{ name: "amount", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "purpose", required: true, schema: { kind: "reference", name: "BribePurpose" } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "exchange", shape: { kind: "object", fields: [{ name: "give", required: true, schema: { kind: "reference", name: "Bundle" } }, { name: "want", required: true, schema: { kind: "reference", name: "Bundle" } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "commission", shape: { kind: "object", fields: [{ name: "recipe", required: true, schema: { kind: "reference", name: "RecipeId" } }, { name: "item", required: false, missingValue: null, schema: { kind: "nullable", value: { kind: "reference", name: "ItemId" } } }, { name: "materials", required: true, schema: { kind: "reference", name: "Bundle" } }, { name: "payment", required: true, schema: { kind: "reference", name: "Bundle" } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "pay", shape: { kind: "object", fields: [{ name: "amount", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "meet", shape: { kind: "object", fields: [{ name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "escort", shape: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "payment", required: true, schema: { kind: "reference", name: "Bundle" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "guild-attack-order", shape: { kind: "object", fields: [{ name: "target", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: true } }, { name: "guild-backing", shape: { kind: "object", fields: [{ name: "challenger", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "bribe", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true } }, { name: "guild-pact", shape: { kind: "object", fields: [{ name: "group", required: true, schema: { kind: "reference", name: "GroupId" } }, { name: "until", required: true, schema: { kind: "reference", name: "SimTime" } }], denyUnknownFields: true } }, { name: "guild-merger", shape: { kind: "object", fields: [{ name: "group", required: true, schema: { kind: "reference", name: "GroupId" } }], denyUnknownFields: true } }, { name: "guild-order", shape: { kind: "object", fields: [{ name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "membership", shape: { kind: "unit" } }, { name: "party-invite", shape: { kind: "unit" } }, { name: "friend", shape: { kind: "unit" } }, { name: "raid-signup", shape: { kind: "object", fields: [{ name: "boss", required: true, schema: { kind: "reference", name: "BossId" } }], denyUnknownFields: true } }, { name: "lesson", shape: { kind: "object", fields: [{ name: "recipe", required: true, schema: { kind: "reference", name: "RecipeId" } }, { name: "fee", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "apprenticeship", shape: { kind: "object", fields: [{ name: "skill", required: true, schema: { kind: "reference", name: "SkillId" } }, { name: "fee", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "days", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "outing", shape: { kind: "object", fields: [{ name: "pastime", required: true, schema: { kind: "reference", name: "PastimeId" } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "spar", shape: { kind: "object", fields: [{ name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "tenancy", shape: { kind: "object", fields: [{ name: "dwelling", required: true, schema: { kind: "reference", name: "DwellingId" } }], denyUnknownFields: true } }, { name: "loan", shape: { kind: "object", fields: [{ name: "item", required: true, schema: { kind: "reference", name: "ItemId" } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "date", shape: { kind: "object", fields: [{ name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "marriage", shape: { kind: "object", fields: [{ name: "exclusive", required: true, schema: { kind: "boolean" } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "intimacy", shape: { kind: "object", fields: [{ name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "reconcile", shape: { kind: "object", fields: [{ name: "incident", required: true, schema: { kind: "reference", name: "EventId" } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }, { name: "meal", shape: { kind: "object", fields: [{ name: "dish", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "window", required: true, schema: { kind: "reference", name: "Window" } }], denyUnknownFields: true } }], denyUnknownFields: true },
  ProposalClass: { kind: "enum", variants: [{ name: "commercial", shape: { kind: "unit" } }, { name: "practical", shape: { kind: "unit" } }, { name: "social", shape: { kind: "unit" } }, { name: "information", shape: { kind: "unit" } }, { name: "command", shape: { kind: "unit" } }], denyUnknownFields: false },
  PublicationPayload: { kind: "enum", variants: [{ name: "receipt", shape: { kind: "newtype", value: { kind: "reference", name: "Receipt" } } }, { name: "join", shape: { kind: "newtype", value: { kind: "reference", name: "JoinReceipt" } } }, { name: "projection-ref", shape: { kind: "object", fields: [{ name: "actor", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "generation", required: true, schema: { kind: "reference", name: "AuthorityGeneration" } }, { name: "position", required: true, schema: { kind: "string" } }, { name: "release", required: true, schema: { kind: "reference", name: "Digest" } }], denyUnknownFields: false } }, { name: "lifecycle", shape: { kind: "newtype", value: { kind: "reference", name: "LifecycleEvent" } } }], denyUnknownFields: false },
  QuestId: { kind: "integer", minimum: 0, maximum: 65535 },
  QuestStatus: { kind: "object", fields: [{ name: "quest", required: true, schema: { kind: "reference", name: "QuestId" } }, { name: "description", required: true, schema: { kind: "string" } }, { name: "location", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "needs", required: true, schema: { kind: "reference", name: "ItemRequirement" } }, { name: "reward", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "accepted", required: true, schema: { kind: "boolean" } }, { name: "completed", required: true, schema: { kind: "boolean" } }], denyUnknownFields: false },
  RaidId: { kind: "integer", minimum: 0, maximum: 4294967295 },
  RaidStatus: { kind: "object", fields: [{ name: "id", required: true, schema: { kind: "reference", name: "RaidId" } }, { name: "boss", required: true, schema: { kind: "reference", name: "BossId" } }, { name: "leader", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "members", required: true, schema: { kind: "array", items: { kind: "reference", name: "PlayerId" } } }, { name: "next_action", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "Action" } } }], denyUnknownFields: false },
  Reason: { kind: "object", fields: [{ name: "ref", required: true, schema: { kind: "reference", name: "ReasonRef" } }, { name: "weight", required: true, schema: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } }], denyUnknownFields: false },
  ReasonRef: { kind: "enum", variants: [{ name: "consideration", shape: { kind: "object", fields: [{ name: "id", required: true, schema: { kind: "reference", name: "ConsiderationId" } }, { name: "name", required: true, schema: { kind: "string" } }], denyUnknownFields: false } }, { name: "belief", shape: { kind: "newtype", value: { kind: "reference", name: "FactRef" } } }, { name: "memory", shape: { kind: "object", fields: [{ name: "about", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "slot", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: false } }, { name: "commitment", shape: { kind: "newtype", value: { kind: "reference", name: "CommitmentId" } } }, { name: "event", shape: { kind: "newtype", value: { kind: "reference", name: "EventId" } } }, { name: "trait", shape: { kind: "newtype", value: { kind: "reference", name: "TraitId" } } }, { name: "appeal", shape: { kind: "newtype", value: { kind: "reference", name: "PlayerId" } } }, { name: "condition", shape: { kind: "newtype", value: { kind: "reference", name: "ConditionId" } } }, { name: "impression", shape: { kind: "object", fields: [{ name: "impression", required: true, schema: { kind: "reference", name: "ImpressionId" } }, { name: "about", required: true, schema: { kind: "reference", name: "PlayerId" } }], denyUnknownFields: false } }, { name: "expected-answer", shape: { kind: "object", fields: [{ name: "of", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "class", required: true, schema: { kind: "reference", name: "ProposalClass" } }], denyUnknownFields: false } }], denyUnknownFields: false },
  Receipt: { kind: "object", fields: [{ name: "request_id", required: true, schema: { kind: "string" } }, { name: "state", required: true, schema: { kind: "reference", name: "ReceiptState" } }, { name: "normalized_order", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }, { name: "position", required: false, schema: { kind: "nullable", value: { kind: "string" } } }, { name: "reason", required: false, schema: { kind: "nullable", value: { kind: "string" } } }, { name: "result", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "TurnReport" } } }], denyUnknownFields: false },
  ReceiptState: { kind: "enum", variants: [{ name: "received", shape: { kind: "unit" } }, { name: "accepted", shape: { kind: "unit" } }, { name: "applied", shape: { kind: "unit" } }, { name: "rejected", shape: { kind: "unit" } }, { name: "superseded", shape: { kind: "unit" } }, { name: "expired", shape: { kind: "unit" } }], denyUnknownFields: false },
  RecipeId: { kind: "integer", minimum: 0, maximum: 65535 },
  RegistryEntry: { kind: "object", fields: [{ name: "person", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "deed", required: true, schema: { kind: "reference", name: "DeedKindId" } }, { name: "count", required: true, schema: { kind: "integer", minimum: -2147483648, maximum: 2147483647 } }], denyUnknownFields: false },
  RegistryStatus: { kind: "object", fields: [{ name: "day", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "names", required: true, schema: { kind: "array", items: { kind: "reference", name: "RegistryEntry" } } }, { name: "guilds", required: true, schema: { kind: "array", items: { kind: "reference", name: "GuildRegistryEntry" } } }, { name: "reviews", required: false, schema: { kind: "array", items: { kind: "reference", name: "ReviewPosting" } } }], denyUnknownFields: false },
  RegularStatus: { kind: "object", fields: [{ name: "patron", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "evenings", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: false },
  RelationshipStatus: { kind: "object", fields: [{ name: "reliability", required: true, schema: { kind: "array", items: { kind: "integer", minimum: -32768, maximum: 32767 }, maximumItems: 4, exactItems: 4 } }, { name: "routine_kept", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "routine_broken", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "fights", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "player", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "affinity", required: true, schema: { kind: "integer", minimum: -32768, maximum: 32767 } }, { name: "trust", required: true, schema: { kind: "integer", minimum: -32768, maximum: 32767 } }, { name: "respect", required: true, schema: { kind: "integer", minimum: -32768, maximum: 32767 } }, { name: "familiarity", required: true, schema: { kind: "reference", name: "Permille" } }, { name: "friend", required: true, schema: { kind: "boolean" } }, { name: "memories", required: true, schema: { kind: "array", items: { kind: "reference", name: "MemoryStatus" } } }, { name: "presumed", required: true, schema: { kind: "array", items: { kind: "reference", name: "Presumed" } } }, { name: "answers", required: true, schema: { kind: "reference", name: "Answers" } }, { name: "seen", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "Sighting" } } }, { name: "dead", required: true, schema: { kind: "boolean" } }, { name: "occupation", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "CareerId" } } }], denyUnknownFields: false },
  RememberedMeal: { kind: "object", fields: [{ name: "dish", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "memory", required: true, schema: { kind: "reference", name: "MealMemory" } }, { name: "event", required: true, schema: { kind: "reference", name: "EventId" } }, { name: "recalled", required: true, schema: { kind: "boolean" } }], denyUnknownFields: false },
  ResourceCeiling: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "units", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  ReviewPosting: { kind: "object", fields: [{ name: "keeper", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "critic", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "stars", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "day", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  RomanceStatus: { kind: "object", fields: [{ name: "preference", required: true, schema: { kind: "reference", name: "RomanticPreference" } }, { name: "marriage", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "MarriageStatus" } } }, { name: "previous", required: true, schema: { kind: "array", items: { kind: "reference", name: "MarriageStatus" } } }, { name: "courtships", required: true, schema: { kind: "array", items: { kind: "reference", name: "CourtshipStatus" } } }, { name: "evidence", required: true, schema: { kind: "array", items: { kind: "reference", name: "AffairBelief" } } }, { name: "episode", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "CommitmentId" } } }, { name: "asked_day", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 4294967295 } } }, { name: "last_care", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "SimTime" } } }], denyUnknownFields: true },
  RomanticPreference: { kind: "enum", variants: [{ name: "any", shape: { kind: "unit" } }, { name: "men", shape: { kind: "unit" } }, { name: "women", shape: { kind: "unit" } }, { name: "none", shape: { kind: "unit" } }], denyUnknownFields: false },
  RouteStatus: { kind: "object", fields: [{ name: "to", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "minutes", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "fee", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  RumourLine: { kind: "object", fields: [{ name: "fact", required: true, schema: { kind: "reference", name: "FactRef" } }, { name: "price", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true },
  RunEnd: { kind: "enum", variants: [{ name: "floor-cleared", shape: { kind: "unit" } }, { name: "all-dead", shape: { kind: "unit" } }, { name: "stalled", shape: { kind: "unit" } }], denyUnknownFields: false },
  SceneActor: { kind: "object", fields: [{ name: "actor", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "name", required: true, schema: { kind: "string" } }, { name: "position", required: true, schema: { kind: "reference", name: "TilePoint" } }, { name: "facing", required: true, schema: { kind: "reference", name: "Facing" } }, { name: "motion", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "SceneMotion" } } }, { name: "appearance", required: true, schema: { kind: "reference", name: "SceneAppearance" } }, { name: "social", required: true, schema: { kind: "array", items: { kind: "reference", name: "SceneSocial" } } }], denyUnknownFields: false },
  SceneAppearance: { kind: "object", fields: [{ name: "variant", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "weapon", required: false, schema: { kind: "nullable", value: { kind: "integer", minimum: 0, maximum: 255 } } }], denyUnknownFields: false },
  SceneId: { kind: "integer", minimum: 0, maximum: 65535 },
  SceneMotion: { kind: "object", fields: [{ name: "path", required: true, schema: { kind: "array", items: { kind: "reference", name: "TilePoint" } } }, { name: "started", required: true, schema: { kind: "reference", name: "SimInstant" } }, { name: "arrival", required: true, schema: { kind: "reference", name: "SimInstant" } }, { name: "generation", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  SceneSocial: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "SocialKind" } }, { name: "available", required: true, schema: { kind: "boolean" } }, { name: "refusal", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "Failure" } } }, { name: "tell", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "Assertion" } } }], denyUnknownFields: false },
  SceneStatus: { kind: "object", fields: [{ name: "scene", required: true, schema: { kind: "reference", name: "SceneId" } }, { name: "location", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "revision", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "map_digest", required: true, schema: { kind: "string" } }, { name: "cursor", required: true, schema: { kind: "reference", name: "SimInstant" } }, { name: "reach", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "self", required: true, schema: { kind: "reference", name: "SceneActor" } }, { name: "actors", required: true, schema: { kind: "array", items: { kind: "reference", name: "SceneActor" } } }], denyUnknownFields: false },
  SelfStatus: { kind: "object", fields: [{ name: "romance", required: true, schema: { kind: "reference", name: "RomanceStatus" } }, { name: "incidents", required: true, schema: { kind: "array", items: { kind: "reference", name: "Incident" } } }, { name: "impressions", required: true, schema: { kind: "array", items: { kind: "reference", name: "Impression" } } }, { name: "mark", required: true, schema: { kind: "reference", name: "Mark" } }, { name: "fame_rung", required: true, schema: { kind: "reference", name: "FameRung" } }, { name: "registry", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "RegistryStatus" } } }, { name: "group", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "GroupStatus" } } }, { name: "nerve", required: false, schema: { kind: "reference", name: "NerveStatus" } }, { name: "id", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "gender", required: true, schema: { kind: "reference", name: "Gender" } }, { name: "name", required: true, schema: { kind: "string" } }, { name: "alive", required: true, schema: { kind: "boolean" } }, { name: "level", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "xp", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "xp_next", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "hp", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "hp_max", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "fatigue", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "col", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "knowledge_sales_this_week", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "location", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "explored_locations", required: true, schema: { kind: "array", items: { kind: "reference", name: "LocationId" } } }, { name: "weapon", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EquipmentStatus" } } }, { name: "armor", required: true, schema: { kind: "reference", name: "ArmorStatus" } }, { name: "injuries", required: true, schema: { kind: "array", items: { kind: "reference", name: "InjuryStatus" } } }, { name: "stress", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "stress_shaken", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "conditions", required: true, schema: { kind: "array", items: { kind: "reference", name: "ConditionStatus" } } }, { name: "habits", required: true, schema: { kind: "array", items: { kind: "reference", name: "HabitStatus" } } }, { name: "sheet", required: true, schema: { kind: "reference", name: "SheetStatus" } }, { name: "skills", required: true, schema: { kind: "array", items: { kind: "reference", name: "SkillStatus" } } }, { name: "inventory", required: true, schema: { kind: "array", items: { kind: "reference", name: "InventoryEntry" } } }, { name: "quests", required: true, schema: { kind: "array", items: { kind: "reference", name: "QuestStatus" } } }, { name: "party", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "PartyStatus" } } }, { name: "raid", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "RaidStatus" } } }, { name: "policy", required: true, schema: { kind: "reference", name: "Policy" } }, { name: "making", required: true, schema: { kind: "reference", name: "MakingStatus" } }, { name: "larder", required: true, schema: { kind: "reference", name: "LarderStatus" } }, { name: "pack", required: true, schema: { kind: "reference", name: "PackStatus" } }, { name: "home", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "HomeStatus" } } }, { name: "heir", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }, { name: "leisure", required: true, schema: { kind: "reference", name: "LeisureStatus" } }, { name: "medicine", required: true, schema: { kind: "reference", name: "MedicineStatus" } }, { name: "whimsy", required: true, schema: { kind: "reference", name: "WhimsyStatus" } }, { name: "counter", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "CounterStatus" } } }, { name: "keeps", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "KeptTavern" } } }], denyUnknownFields: false },
  SessionInput: { kind: "enum", variants: [{ name: "admit", shape: { kind: "object", fields: [{ name: "actor", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "name", required: true, schema: { kind: "reference", name: "NameId" } }, { name: "population_limit", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: false } }, { name: "take-control", shape: { kind: "object", fields: [{ name: "actor", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "generation", required: true, schema: { kind: "reference", name: "AuthorityGeneration" } }], denyUnknownFields: false } }, { name: "revoke-control", shape: { kind: "object", fields: [{ name: "actor", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "generation", required: true, schema: { kind: "reference", name: "AuthorityGeneration" } }], denyUnknownFields: false } }, { name: "set-plan", shape: { kind: "object", fields: [{ name: "actor", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "generation", required: true, schema: { kind: "reference", name: "AuthorityGeneration" } }, { name: "plan", required: true, schema: { kind: "reference", name: "StandingPlan" } }], denyUnknownFields: false } }, { name: "move-to", shape: { kind: "object", fields: [{ name: "actor", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "generation", required: true, schema: { kind: "reference", name: "AuthorityGeneration" } }, { name: "scene", required: true, schema: { kind: "reference", name: "SceneId" } }, { name: "to", required: true, schema: { kind: "reference", name: "TilePoint" } }], denyUnknownFields: false } }, { name: "act", shape: { kind: "object", fields: [{ name: "actor", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "generation", required: true, schema: { kind: "reference", name: "AuthorityGeneration" } }, { name: "opportunity", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "turn", required: true, schema: { kind: "reference", name: "Turn" } }], denyUnknownFields: false } }, { name: "pause", shape: { kind: "object", fields: [{ name: "paused", required: true, schema: { kind: "boolean" } }], denyUnknownFields: false } }], denyUnknownFields: false },
  SessionOpportunity: { kind: "object", fields: [{ name: "id", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "actor", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "generation", required: true, schema: { kind: "reference", name: "AuthorityGeneration" } }, { name: "opened", required: true, schema: { kind: "reference", name: "SimInstant" } }, { name: "cutoff", required: true, schema: { kind: "reference", name: "SimInstant" } }, { name: "revision", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "category", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "ActivityCategory" } } }, { name: "encounter", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "EncounterContext" } } }], denyUnknownFields: false },
  ShareMode: { kind: "enum", variants: [{ name: "open", shape: { kind: "unit" } }, { name: "guarded", shape: { kind: "unit" } }, { name: "secretive", shape: { kind: "unit" } }], denyUnknownFields: true },
  SheetStatus: { kind: "object", fields: [{ name: "background", required: true, schema: { kind: "reference", name: "BackgroundId" } }, { name: "age", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "comfort_food", required: true, schema: { kind: "reference", name: "ComfortFoodId" } }, { name: "budget", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "traits", required: true, schema: { kind: "array", items: { kind: "reference", name: "SheetTrait" } } }], denyUnknownFields: false },
  SheetTrait: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "TraitId" } }, { name: "level", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }], denyUnknownFields: false },
  ShockStatus: { kind: "object", fields: [{ name: "event", required: true, schema: { kind: "reference", name: "EventId" } }, { name: "time", required: true, schema: { kind: "reference", name: "SimTime" } }], denyUnknownFields: false },
  Sighting: { kind: "object", fields: [{ name: "at", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "time", required: true, schema: { kind: "reference", name: "SimTime" } }], denyUnknownFields: false },
  Signed: { kind: "integer", minimum: -1000, maximum: 1000 },
  SimInstant: { kind: "simInstant", fields: [{ name: "minute", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "subminute_millis", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }] },
  SimTime: { kind: "integer", minimum: 0, maximum: 4294967295 },
  SkillId: { kind: "integer", minimum: 0, maximum: 65535 },
  SkillStatus: { kind: "object", fields: [{ name: "slot", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "skill", required: true, schema: { kind: "reference", name: "SkillId" } }, { name: "proficiency", required: true, schema: { kind: "reference", name: "Permille" } }], denyUnknownFields: false },
  SocialKind: { kind: "enum", variants: [{ name: "tell", shape: { kind: "unit" } }, { name: "confide", shape: { kind: "unit" } }], denyUnknownFields: false },
  SoilId: { kind: "integer", minimum: 0, maximum: 65535 },
  SongHere: { kind: "object", fields: [{ name: "subject", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "deed", required: true, schema: { kind: "reference", name: "DeedKindId" } }, { name: "maker", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "made", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true },
  StandingPlan: { kind: "object", fields: [{ name: "mode", required: true, schema: { kind: "reference", name: "PlanMode" } }, { name: "allowed_activities", required: true, schema: { kind: "array", items: { kind: "reference", name: "ActivityCategory" } } }, { name: "destinations", required: true, schema: { kind: "array", items: { kind: "reference", name: "LocationId" } } }, { name: "allowed_acts", required: true, schema: { kind: "array", items: { kind: "reference", name: "Act" } } }, { name: "spending_limit", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "resources", required: true, schema: { kind: "array", items: { kind: "reference", name: "ResourceCeiling" } } }, { name: "expires", required: true, schema: { kind: "reference", name: "SimInstant" } }, { name: "commitments", required: true, schema: { kind: "array", items: { kind: "reference", name: "CommitmentId" } } }, { name: "combat", required: true, schema: { kind: "reference", name: "Policy" } }, { name: "fallback", required: true, schema: { kind: "reference", name: "Action" } }], denyUnknownFields: false },
  Station: { kind: "enum", variants: [{ name: "forge", shape: { kind: "unit" } }, { name: "bench", shape: { kind: "unit" } }, { name: "loom", shape: { kind: "unit" } }, { name: "curing-rack", shape: { kind: "unit" } }, { name: "kitchen", shape: { kind: "unit" } }, { name: "campfire", shape: { kind: "unit" } }, { name: "still", shape: { kind: "unit" } }, { name: "cellar", shape: { kind: "unit" } }], denyUnknownFields: false },
  StationQuote: { kind: "object", fields: [{ name: "station", required: true, schema: { kind: "reference", name: "Station" } }, { name: "fee", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "shift", required: true, schema: { kind: "integer", minimum: -128, maximum: 127 } }], denyUnknownFields: false },
  Stock: { kind: "enum", variants: [{ name: "hide", shape: { kind: "unit" } }, { name: "metal", shape: { kind: "unit" } }, { name: "wood", shape: { kind: "unit" } }, { name: "fibre", shape: { kind: "unit" } }, { name: "bone", shape: { kind: "unit" } }], denyUnknownFields: false },
  StockQuotes: { kind: "object", fields: [{ name: "buy", required: true, schema: { kind: "array", items: { kind: "integer", minimum: 0, maximum: 4294967295 }, maximumItems: 5, exactItems: 5 } }, { name: "sell", required: true, schema: { kind: "array", items: { kind: "integer", minimum: 0, maximum: 4294967295 }, maximumItems: 5, exactItems: 5 } }], denyUnknownFields: false },
  StoreTarget: { kind: "enum", variants: [{ name: "home", shape: { kind: "newtype", value: { kind: "reference", name: "DwellingId" } } }, { name: "group", shape: { kind: "newtype", value: { kind: "reference", name: "GroupId" } } }], denyUnknownFields: true },
  StoryletId: { kind: "integer", minimum: 0, maximum: 65535 },
  TavernHere: { kind: "object", fields: [{ name: "keeper", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "PlayerId" } } }, { name: "guild", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "GroupId" } } }, { name: "rent", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "standing", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "rooms", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "rooms_free", required: true, schema: { kind: "integer", minimum: 0, maximum: 255 } }, { name: "events", required: true, schema: { kind: "array", items: { kind: "reference", name: "HouseEventHere" } } }, { name: "credit", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "barred", required: true, schema: { kind: "boolean" } }], denyUnknownFields: false },
  TheftChoice: { kind: "object", fields: [{ name: "target", required: true, schema: { kind: "reference", name: "TheftTarget" } }, { name: "good", required: true, schema: { kind: "reference", name: "Good" } }], denyUnknownFields: true },
  TheftTarget: { kind: "enum", variants: [{ name: "person", shape: { kind: "newtype", value: { kind: "reference", name: "PlayerId" } } }, { name: "home", shape: { kind: "newtype", value: { kind: "reference", name: "DwellingId" } } }, { name: "group", shape: { kind: "newtype", value: { kind: "reference", name: "GroupId" } } }], denyUnknownFields: true },
  TilePoint: { kind: "object", fields: [{ name: "x", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }, { name: "y", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: false },
  TraitId: { kind: "integer", minimum: 0, maximum: 65535 },
  TraitStatus: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "TraitId" } }, { name: "value", required: true, schema: { kind: "reference", name: "Permille" } }], denyUnknownFields: false },
  Turn: { kind: "object", fields: [{ name: "acts", required: true, schema: { kind: "array", items: { kind: "reference", name: "Act" } } }, { name: "action", required: true, schema: { kind: "reference", name: "Action" } }], denyUnknownFields: true },
  TurnReport: { kind: "object", fields: [{ name: "act_failures", required: true, schema: { kind: "array", items: { kind: "tuple", items: [{ kind: "integer", minimum: 0, maximum: 255 }, { kind: "reference", name: "Failure" }] } } }, { name: "action_failure", required: false, schema: { kind: "nullable", value: { kind: "reference", name: "Failure" } } }], denyUnknownFields: true },
  UnproductiveTrainingStatus: { kind: "object", fields: [{ name: "location", required: true, schema: { kind: "reference", name: "LocationId" } }, { name: "day", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  VendorId: { kind: "integer", minimum: 0, maximum: 65535 },
  VendorStatus: { kind: "object", fields: [{ name: "vendor", required: true, schema: { kind: "reference", name: "VendorId" } }, { name: "stock", required: true, schema: { kind: "array", items: { kind: "reference", name: "VendorStock" } } }, { name: "buyback", required: true, schema: { kind: "array", items: { kind: "reference", name: "BuybackQuote" } } }, { name: "services", required: true, schema: { kind: "array", items: { kind: "reference", name: "NpcServiceQuote" } } }], denyUnknownFields: false },
  VendorStock: { kind: "object", fields: [{ name: "kind", required: true, schema: { kind: "reference", name: "ItemKindId" } }, { name: "buy_price", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }, { name: "sell_price", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: false },
  WantedEntry: { kind: "object", fields: [{ name: "person", required: true, schema: { kind: "reference", name: "PlayerId" } }, { name: "mark", required: true, schema: { kind: "reference", name: "Mark" } }, { name: "bounty", required: true, schema: { kind: "integer", minimum: 0, maximum: 4294967295 } }], denyUnknownFields: true },
  WaterHere: { kind: "object", fields: [{ name: "water", required: true, schema: { kind: "reference", name: "WaterId" } }, { name: "stock", required: true, schema: { kind: "integer", minimum: 0, maximum: 65535 } }], denyUnknownFields: false },
  WaterId: { kind: "integer", minimum: 0, maximum: 65535 },
  Weather: { kind: "enum", variants: [{ name: "clear", shape: { kind: "unit" } }, { name: "overcast", shape: { kind: "unit" } }, { name: "rain", shape: { kind: "unit" } }, { name: "fog", shape: { kind: "unit" } }, { name: "snow", shape: { kind: "unit" } }, { name: "wind", shape: { kind: "unit" } }, { name: "heat", shape: { kind: "unit" } }], denyUnknownFields: false },
  WhimsyStatus: { kind: "object", fields: [{ name: "journal", required: true, schema: { kind: "array", items: { kind: "reference", name: "FirstStatus" } } }, { name: "ways", required: true, schema: { kind: "array", items: { kind: "reference", name: "SheetTrait" } } }, { name: "moments", required: true, schema: { kind: "array", items: { kind: "reference", name: "KnownMoment" } } }, { name: "keepsakes", required: true, schema: { kind: "array", items: { kind: "reference", name: "KeepsakeStatus" } } }], denyUnknownFields: false },
  Window: { kind: "object", fields: [{ name: "start", required: true, schema: { kind: "reference", name: "SimTime" } }, { name: "end", required: true, schema: { kind: "reference", name: "SimTime" } }], denyUnknownFields: true },
} satisfies Readonly<Record<string, WireSchema>>;

export function validateActWire(value: unknown): Act {
  return validateWire(wireSchemas, wireSchemas.Act, value, "Act") as Act;
}

export function validateActionWire(value: unknown): Action {
  return validateWire(wireSchemas, wireSchemas.Action, value, "Action") as Action;
}

export function validateActionOutcomeWire(value: unknown): ActionOutcome {
  return validateWire(wireSchemas, wireSchemas.ActionOutcome, value, "ActionOutcome") as ActionOutcome;
}

export function validateActivityCategoryWire(value: unknown): ActivityCategory {
  return validateWire(wireSchemas, wireSchemas.ActivityCategory, value, "ActivityCategory") as ActivityCategory;
}

export function validateAdvanceResultWire(value: unknown): AdvanceResult {
  return validateWire(wireSchemas, wireSchemas.AdvanceResult, value, "AdvanceResult") as AdvanceResult;
}

export function validateAffairBeliefWire(value: unknown): AffairBelief {
  return validateWire(wireSchemas, wireSchemas.AffairBelief, value, "AffairBelief") as AffairBelief;
}

export function validateAffairSourceWire(value: unknown): AffairSource {
  return validateWire(wireSchemas, wireSchemas.AffairSource, value, "AffairSource") as AffairSource;
}

export function validateAnswerCountWire(value: unknown): AnswerCount {
  return validateWire(wireSchemas, wireSchemas.AnswerCount, value, "AnswerCount") as AnswerCount;
}

export function validateAnswersWire(value: unknown): Answers {
  return validateWire(wireSchemas, wireSchemas.Answers, value, "Answers") as Answers;
}

export function validateApprenticeshipStatusWire(value: unknown): ApprenticeshipStatus {
  return validateWire(wireSchemas, wireSchemas.ApprenticeshipStatus, value, "ApprenticeshipStatus") as ApprenticeshipStatus;
}

export function validateArmorStatusWire(value: unknown): ArmorStatus {
  return validateWire(wireSchemas, wireSchemas.ArmorStatus, value, "ArmorStatus") as ArmorStatus;
}

export function validateAssertionWire(value: unknown): Assertion {
  return validateWire(wireSchemas, wireSchemas.Assertion, value, "Assertion") as Assertion;
}

export function validateAssumptionStatusWire(value: unknown): AssumptionStatus {
  return validateWire(wireSchemas, wireSchemas.AssumptionStatus, value, "AssumptionStatus") as AssumptionStatus;
}

export function validateAtLeisureWire(value: unknown): AtLeisure {
  return validateWire(wireSchemas, wireSchemas.AtLeisure, value, "AtLeisure") as AtLeisure;
}

export function validateAttackSituationWire(value: unknown): AttackSituation {
  return validateWire(wireSchemas, wireSchemas.AttackSituation, value, "AttackSituation") as AttackSituation;
}

export function validateAuthorityGenerationWire(value: unknown): AuthorityGeneration {
  return validateWire(wireSchemas, wireSchemas.AuthorityGeneration, value, "AuthorityGeneration") as AuthorityGeneration;
}

export function validateBackgroundIdWire(value: unknown): BackgroundId {
  return validateWire(wireSchemas, wireSchemas.BackgroundId, value, "BackgroundId") as BackgroundId;
}

export function validateBarredRouteWire(value: unknown): BarredRoute {
  return validateWire(wireSchemas, wireSchemas.BarredRoute, value, "BarredRoute") as BarredRoute;
}

export function validateBatchStatusWire(value: unknown): BatchStatus {
  return validateWire(wireSchemas, wireSchemas.BatchStatus, value, "BatchStatus") as BatchStatus;
}

export function validateBattleAbilitySourceWire(value: unknown): BattleAbilitySource {
  return validateWire(wireSchemas, wireSchemas.BattleAbilitySource, value, "BattleAbilitySource") as BattleAbilitySource;
}

export function validateBattleConditionWire(value: unknown): BattleCondition {
  return validateWire(wireSchemas, wireSchemas.BattleCondition, value, "BattleCondition") as BattleCondition;
}

export function validateBattleGaugeWire(value: unknown): BattleGauge {
  return validateWire(wireSchemas, wireSchemas.BattleGauge, value, "BattleGauge") as BattleGauge;
}

export function validateBattleIntentWire(value: unknown): BattleIntent {
  return validateWire(wireSchemas, wireSchemas.BattleIntent, value, "BattleIntent") as BattleIntent;
}

export function validateBattleObservedActionSourceWire(value: unknown): BattleObservedActionSource {
  return validateWire(wireSchemas, wireSchemas.BattleObservedActionSource, value, "BattleObservedActionSource") as BattleObservedActionSource;
}

export function validateBattleOptionWire(value: unknown): BattleOption {
  return validateWire(wireSchemas, wireSchemas.BattleOption, value, "BattleOption") as BattleOption;
}

export function validateBattleOptionTargetWire(value: unknown): BattleOptionTarget {
  return validateWire(wireSchemas, wireSchemas.BattleOptionTarget, value, "BattleOptionTarget") as BattleOptionTarget;
}

export function validateBattleOrderWire(value: unknown): BattleOrder {
  return validateWire(wireSchemas, wireSchemas.BattleOrder, value, "BattleOrder") as BattleOrder;
}

export function validateBattleOrderKindWire(value: unknown): BattleOrderKind {
  return validateWire(wireSchemas, wireSchemas.BattleOrderKind, value, "BattleOrderKind") as BattleOrderKind;
}

export function validateBattleOrderScopeWire(value: unknown): BattleOrderScope {
  return validateWire(wireSchemas, wireSchemas.BattleOrderScope, value, "BattleOrderScope") as BattleOrderScope;
}

export function validateBattleOtherWire(value: unknown): BattleOther {
  return validateWire(wireSchemas, wireSchemas.BattleOther, value, "BattleOther") as BattleOther;
}

export function validateBattlePartWire(value: unknown): BattlePart {
  return validateWire(wireSchemas, wireSchemas.BattlePart, value, "BattlePart") as BattlePart;
}

export function validateBattlePartStatusWire(value: unknown): BattlePartStatus {
  return validateWire(wireSchemas, wireSchemas.BattlePartStatus, value, "BattlePartStatus") as BattlePartStatus;
}

export function validateBattleRequestWire(value: unknown): BattleRequest {
  return validateWire(wireSchemas, wireSchemas.BattleRequest, value, "BattleRequest") as BattleRequest;
}

export function validateBattleSelfWire(value: unknown): BattleSelf {
  return validateWire(wireSchemas, wireSchemas.BattleSelf, value, "BattleSelf") as BattleSelf;
}

export function validateBattleSourcePostureWire(value: unknown): BattleSourcePosture {
  return validateWire(wireSchemas, wireSchemas.BattleSourcePosture, value, "BattleSourcePosture") as BattleSourcePosture;
}

export function validateBattleTargetPartWire(value: unknown): BattleTargetPart {
  return validateWire(wireSchemas, wireSchemas.BattleTargetPart, value, "BattleTargetPart") as BattleTargetPart;
}

export function validateBedQuoteWire(value: unknown): BedQuote {
  return validateWire(wireSchemas, wireSchemas.BedQuote, value, "BedQuote") as BedQuote;
}

export function validateBeliefSourceWire(value: unknown): BeliefSource {
  return validateWire(wireSchemas, wireSchemas.BeliefSource, value, "BeliefSource") as BeliefSource;
}

export function validateBeliefStatusWire(value: unknown): BeliefStatus {
  return validateWire(wireSchemas, wireSchemas.BeliefStatus, value, "BeliefStatus") as BeliefStatus;
}

export function validateBeltPlaceWire(value: unknown): BeltPlace {
  return validateWire(wireSchemas, wireSchemas.BeltPlace, value, "BeltPlace") as BeltPlace;
}

export function validateBossIdWire(value: unknown): BossId {
  return validateWire(wireSchemas, wireSchemas.BossId, value, "BossId") as BossId;
}

export function validateBoundStepWire(value: unknown): BoundStep {
  return validateWire(wireSchemas, wireSchemas.BoundStep, value, "BoundStep") as BoundStep;
}

export function validateBribePurposeWire(value: unknown): BribePurpose {
  return validateWire(wireSchemas, wireSchemas.BribePurpose, value, "BribePurpose") as BribePurpose;
}

export function validateBridgeErrorWire(value: unknown): BridgeError {
  return validateWire(wireSchemas, wireSchemas.BridgeError, value, "BridgeError") as BridgeError;
}

export function validateBridgeErrorCategoryWire(value: unknown): BridgeErrorCategory {
  return validateWire(wireSchemas, wireSchemas.BridgeErrorCategory, value, "BridgeErrorCategory") as BridgeErrorCategory;
}

export function validateBridgeIdentityWire(value: unknown): BridgeIdentity {
  return validateWire(wireSchemas, wireSchemas.BridgeIdentity, value, "BridgeIdentity") as BridgeIdentity;
}

export function validateBridgeOperationWire(value: unknown): BridgeOperation {
  return validateWire(wireSchemas, wireSchemas.BridgeOperation, value, "BridgeOperation") as BridgeOperation;
}

export function validateBridgePayloadWire(value: unknown): BridgePayload {
  return validateWire(wireSchemas, wireSchemas.BridgePayload, value, "BridgePayload") as BridgePayload;
}

export function validateBridgeRequestWire(value: unknown): BridgeRequest {
  return validateWire(wireSchemas, wireSchemas.BridgeRequest, value, "BridgeRequest") as BridgeRequest;
}

export function validateBridgeResponseWire(value: unknown): BridgeResponse {
  return validateWire(wireSchemas, wireSchemas.BridgeResponse, value, "BridgeResponse") as BridgeResponse;
}

export function validateBundleWire(value: unknown): Bundle {
  return validateWire(wireSchemas, wireSchemas.Bundle, value, "Bundle") as Bundle;
}

export function validateBuybackQuoteWire(value: unknown): BuybackQuote {
  return validateWire(wireSchemas, wireSchemas.BuybackQuote, value, "BuybackQuote") as BuybackQuote;
}

export function validateCareWire(value: unknown): Care {
  return validateWire(wireSchemas, wireSchemas.Care, value, "Care") as Care;
}

export function validateCareQuoteWire(value: unknown): CareQuote {
  return validateWire(wireSchemas, wireSchemas.CareQuote, value, "CareQuote") as CareQuote;
}

export function validateCareerIdWire(value: unknown): CareerId {
  return validateWire(wireSchemas, wireSchemas.CareerId, value, "CareerId") as CareerId;
}

export function validateClockWire(value: unknown): Clock {
  return validateWire(wireSchemas, wireSchemas.Clock, value, "Clock") as Clock;
}

export function validateComfortFoodIdWire(value: unknown): ComfortFoodId {
  return validateWire(wireSchemas, wireSchemas.ComfortFoodId, value, "ComfortFoodId") as ComfortFoodId;
}

export function validateCommandWire(value: unknown): Command {
  const validated = validateWire(wireSchemas, wireSchemas.Command, value, "Command");
  const serialized = normalizeWireForRust(wireSchemas, wireSchemas.Command, validated);
  rejectUnserializedWireFields(validated, serialized, "Command");
  return validated as Command;
}

export function normalizeCommandForRust(value: unknown): Command {
  const validated = validateCommandWire(value);
  return normalizeWireForRust(wireSchemas, wireSchemas.Command, validated) as Command;
}

export function validateCommitmentIdWire(value: unknown): CommitmentId {
  return validateWire(wireSchemas, wireSchemas.CommitmentId, value, "CommitmentId") as CommitmentId;
}

export function validateCommitmentStateWire(value: unknown): CommitmentState {
  return validateWire(wireSchemas, wireSchemas.CommitmentState, value, "CommitmentState") as CommitmentState;
}

export function validateCommitmentStatusWire(value: unknown): CommitmentStatus {
  return validateWire(wireSchemas, wireSchemas.CommitmentStatus, value, "CommitmentStatus") as CommitmentStatus;
}

export function validateConditionWire(value: unknown): Condition {
  return validateWire(wireSchemas, wireSchemas.Condition, value, "Condition") as Condition;
}

export function validateConditionIdWire(value: unknown): ConditionId {
  return validateWire(wireSchemas, wireSchemas.ConditionId, value, "ConditionId") as ConditionId;
}

export function validateConditionStatusWire(value: unknown): ConditionStatus {
  return validateWire(wireSchemas, wireSchemas.ConditionStatus, value, "ConditionStatus") as ConditionStatus;
}

export function validateConsiderationIdWire(value: unknown): ConsiderationId {
  return validateWire(wireSchemas, wireSchemas.ConsiderationId, value, "ConsiderationId") as ConsiderationId;
}

export function validateCookOffStatusWire(value: unknown): CookOffStatus {
  return validateWire(wireSchemas, wireSchemas.CookOffStatus, value, "CookOffStatus") as CookOffStatus;
}

export function validateCounterKindWire(value: unknown): CounterKind {
  return validateWire(wireSchemas, wireSchemas.CounterKind, value, "CounterKind") as CounterKind;
}

export function validateCounterQuoteWire(value: unknown): CounterQuote {
  return validateWire(wireSchemas, wireSchemas.CounterQuote, value, "CounterQuote") as CounterQuote;
}

export function validateCounterServingWire(value: unknown): CounterServing {
  return validateWire(wireSchemas, wireSchemas.CounterServing, value, "CounterServing") as CounterServing;
}

export function validateCounterStatusWire(value: unknown): CounterStatus {
  return validateWire(wireSchemas, wireSchemas.CounterStatus, value, "CounterStatus") as CounterStatus;
}

export function validateCounterVisitWire(value: unknown): CounterVisit {
  return validateWire(wireSchemas, wireSchemas.CounterVisit, value, "CounterVisit") as CounterVisit;
}

export function validateCourtshipStatusWire(value: unknown): CourtshipStatus {
  return validateWire(wireSchemas, wireSchemas.CourtshipStatus, value, "CourtshipStatus") as CourtshipStatus;
}

export function validateCrimeBoardWire(value: unknown): CrimeBoard {
  return validateWire(wireSchemas, wireSchemas.CrimeBoard, value, "CrimeBoard") as CrimeBoard;
}

export function validateCrimePostingWire(value: unknown): CrimePosting {
  return validateWire(wireSchemas, wireSchemas.CrimePosting, value, "CrimePosting") as CrimePosting;
}

export function validateCropIdWire(value: unknown): CropId {
  return validateWire(wireSchemas, wireSchemas.CropId, value, "CropId") as CropId;
}

export function validateCropStatusWire(value: unknown): CropStatus {
  return validateWire(wireSchemas, wireSchemas.CropStatus, value, "CropStatus") as CropStatus;
}

export function validateDecisionOutcomeWire(value: unknown): DecisionOutcome {
  return validateWire(wireSchemas, wireSchemas.DecisionOutcome, value, "DecisionOutcome") as DecisionOutcome;
}

export function validateDeedKindIdWire(value: unknown): DeedKindId {
  return validateWire(wireSchemas, wireSchemas.DeedKindId, value, "DeedKindId") as DeedKindId;
}

export function validateDigestWire(value: unknown): Digest {
  return validateWire(wireSchemas, wireSchemas.Digest, value, "Digest") as Digest;
}

export function validateDuelTermsWire(value: unknown): DuelTerms {
  return validateWire(wireSchemas, wireSchemas.DuelTerms, value, "DuelTerms") as DuelTerms;
}

export function validateDwellingIdWire(value: unknown): DwellingId {
  return validateWire(wireSchemas, wireSchemas.DwellingId, value, "DwellingId") as DwellingId;
}

export function validateDwellingQuoteWire(value: unknown): DwellingQuote {
  return validateWire(wireSchemas, wireSchemas.DwellingQuote, value, "DwellingQuote") as DwellingQuote;
}

export function validateEncounterContextWire(value: unknown): EncounterContext {
  return validateWire(wireSchemas, wireSchemas.EncounterContext, value, "EncounterContext") as EncounterContext;
}

export function validateEncounterPolicyWire(value: unknown): EncounterPolicy {
  return validateWire(wireSchemas, wireSchemas.EncounterPolicy, value, "EncounterPolicy") as EncounterPolicy;
}

export function validateEpisodeIdWire(value: unknown): EpisodeId {
  return validateWire(wireSchemas, wireSchemas.EpisodeId, value, "EpisodeId") as EpisodeId;
}

export function validateEquipmentStatusWire(value: unknown): EquipmentStatus {
  return validateWire(wireSchemas, wireSchemas.EquipmentStatus, value, "EquipmentStatus") as EquipmentStatus;
}

export function validateEstateQuoteWire(value: unknown): EstateQuote {
  return validateWire(wireSchemas, wireSchemas.EstateQuote, value, "EstateQuote") as EstateQuote;
}

export function validateEventWire(value: unknown): Event {
  return validateWire(wireSchemas, wireSchemas.Event, value, "Event") as Event;
}

export function validateEventCursorWire(value: unknown): EventCursor {
  return validateWire(wireSchemas, wireSchemas.EventCursor, value, "EventCursor") as EventCursor;
}

export function validateEventIdWire(value: unknown): EventId {
  return validateWire(wireSchemas, wireSchemas.EventId, value, "EventId") as EventId;
}

export function validateEvidenceIdWire(value: unknown): EvidenceId {
  return validateWire(wireSchemas, wireSchemas.EvidenceId, value, "EvidenceId") as EvidenceId;
}

export function validateEvidenceStatusWire(value: unknown): EvidenceStatus {
  return validateWire(wireSchemas, wireSchemas.EvidenceStatus, value, "EvidenceStatus") as EvidenceStatus;
}

export function validateFacingWire(value: unknown): Facing {
  return validateWire(wireSchemas, wireSchemas.Facing, value, "Facing") as Facing;
}

export function validateFactKindIdWire(value: unknown): FactKindId {
  return validateWire(wireSchemas, wireSchemas.FactKindId, value, "FactKindId") as FactKindId;
}

export function validateFactRefWire(value: unknown): FactRef {
  return validateWire(wireSchemas, wireSchemas.FactRef, value, "FactRef") as FactRef;
}

export function validateFailureWire(value: unknown): Failure {
  return validateWire(wireSchemas, wireSchemas.Failure, value, "Failure") as Failure;
}

export function validateFameRungWire(value: unknown): FameRung {
  return validateWire(wireSchemas, wireSchemas.FameRung, value, "FameRung") as FameRung;
}

export function validateFeastDayIdWire(value: unknown): FeastDayId {
  return validateWire(wireSchemas, wireSchemas.FeastDayId, value, "FeastDayId") as FeastDayId;
}

export function validateFightModeWire(value: unknown): FightMode {
  return validateWire(wireSchemas, wireSchemas.FightMode, value, "FightMode") as FightMode;
}

export function validateFirstStatusWire(value: unknown): FirstStatus {
  return validateWire(wireSchemas, wireSchemas.FirstStatus, value, "FirstStatus") as FirstStatus;
}

export function validateGameHereWire(value: unknown): GameHere {
  return validateWire(wireSchemas, wireSchemas.GameHere, value, "GameHere") as GameHere;
}

export function validateGameIdWire(value: unknown): GameId {
  return validateWire(wireSchemas, wireSchemas.GameId, value, "GameId") as GameId;
}

export function validateGardenWorkWire(value: unknown): GardenWork {
  return validateWire(wireSchemas, wireSchemas.GardenWork, value, "GardenWork") as GardenWork;
}

export function validateGatewayCommandWire(value: unknown): GatewayCommand {
  return validateWire(wireSchemas, wireSchemas.GatewayCommand, value, "GatewayCommand") as GatewayCommand;
}

export function validateGatewayEnvelopeWire(value: unknown): GatewayEnvelope {
  return validateWire(wireSchemas, wireSchemas.GatewayEnvelope, value, "GatewayEnvelope") as GatewayEnvelope;
}

export function validateGatewayFailureWire(value: unknown): GatewayFailure {
  return validateWire(wireSchemas, wireSchemas.GatewayFailure, value, "GatewayFailure") as GatewayFailure;
}

export function validateGatewayResultWire(value: unknown): GatewayResult {
  return validateWire(wireSchemas, wireSchemas.GatewayResult, value, "GatewayResult") as GatewayResult;
}

export function validateGenderWire(value: unknown): Gender {
  return validateWire(wireSchemas, wireSchemas.Gender, value, "Gender") as Gender;
}

export function validateGiftWire(value: unknown): Gift {
  return validateWire(wireSchemas, wireSchemas.Gift, value, "Gift") as Gift;
}

export function validateGoalAbandonStatusWire(value: unknown): GoalAbandonStatus {
  return validateWire(wireSchemas, wireSchemas.GoalAbandonStatus, value, "GoalAbandonStatus") as GoalAbandonStatus;
}

export function validateGoalKindIdWire(value: unknown): GoalKindId {
  return validateWire(wireSchemas, wireSchemas.GoalKindId, value, "GoalKindId") as GoalKindId;
}

export function validateGoalOriginWire(value: unknown): GoalOrigin {
  return validateWire(wireSchemas, wireSchemas.GoalOrigin, value, "GoalOrigin") as GoalOrigin;
}

export function validateGoalStatusWire(value: unknown): GoalStatus {
  return validateWire(wireSchemas, wireSchemas.GoalStatus, value, "GoalStatus") as GoalStatus;
}

export function validateGoodWire(value: unknown): Good {
  return validateWire(wireSchemas, wireSchemas.Good, value, "Good") as Good;
}

export function validateGradedWire(value: unknown): Graded {
  return validateWire(wireSchemas, wireSchemas.Graded, value, "Graded") as Graded;
}

export function validateGroupIdWire(value: unknown): GroupId {
  return validateWire(wireSchemas, wireSchemas.GroupId, value, "GroupId") as GroupId;
}

export function validateGroupLeaveReasonWire(value: unknown): GroupLeaveReason {
  return validateWire(wireSchemas, wireSchemas.GroupLeaveReason, value, "GroupLeaveReason") as GroupLeaveReason;
}

export function validateGroupLootWire(value: unknown): GroupLoot {
  return validateWire(wireSchemas, wireSchemas.GroupLoot, value, "GroupLoot") as GroupLoot;
}

export function validateGroupStatusWire(value: unknown): GroupStatus {
  return validateWire(wireSchemas, wireSchemas.GroupStatus, value, "GroupStatus") as GroupStatus;
}

export function validateGuildAimWire(value: unknown): GuildAim {
  return validateWire(wireSchemas, wireSchemas.GuildAim, value, "GuildAim") as GuildAim;
}

export function validateGuildBuiltWorkWire(value: unknown): GuildBuiltWork {
  return validateWire(wireSchemas, wireSchemas.GuildBuiltWork, value, "GuildBuiltWork") as GuildBuiltWork;
}

export function validateGuildCombatCommandWire(value: unknown): GuildCombatCommand {
  return validateWire(wireSchemas, wireSchemas.GuildCombatCommand, value, "GuildCombatCommand") as GuildCombatCommand;
}

export function validateGuildCombatOrderWire(value: unknown): GuildCombatOrder {
  return validateWire(wireSchemas, wireSchemas.GuildCombatOrder, value, "GuildCombatOrder") as GuildCombatOrder;
}

export function validateGuildMeetingWire(value: unknown): GuildMeeting {
  return validateWire(wireSchemas, wireSchemas.GuildMeeting, value, "GuildMeeting") as GuildMeeting;
}

export function validateGuildOfficerWire(value: unknown): GuildOfficer {
  return validateWire(wireSchemas, wireSchemas.GuildOfficer, value, "GuildOfficer") as GuildOfficer;
}

export function validateGuildPowerWire(value: unknown): GuildPower {
  return validateWire(wireSchemas, wireSchemas.GuildPower, value, "GuildPower") as GuildPower;
}

export function validateGuildRankWire(value: unknown): GuildRank {
  return validateWire(wireSchemas, wireSchemas.GuildRank, value, "GuildRank") as GuildRank;
}

export function validateGuildRegistryEntryWire(value: unknown): GuildRegistryEntry {
  return validateWire(wireSchemas, wireSchemas.GuildRegistryEntry, value, "GuildRegistryEntry") as GuildRegistryEntry;
}

export function validateGuildRelationWire(value: unknown): GuildRelation {
  return validateWire(wireSchemas, wireSchemas.GuildRelation, value, "GuildRelation") as GuildRelation;
}

export function validateGuildRuleWire(value: unknown): GuildRule {
  return validateWire(wireSchemas, wireSchemas.GuildRule, value, "GuildRule") as GuildRule;
}

export function validateGuildSquadWire(value: unknown): GuildSquad {
  return validateWire(wireSchemas, wireSchemas.GuildSquad, value, "GuildSquad") as GuildSquad;
}

export function validateGuildStanceWire(value: unknown): GuildStance {
  return validateWire(wireSchemas, wireSchemas.GuildStance, value, "GuildStance") as GuildStance;
}

export function validateGuildStandardWire(value: unknown): GuildStandard {
  return validateWire(wireSchemas, wireSchemas.GuildStandard, value, "GuildStandard") as GuildStandard;
}

export function validateGuildStandingWire(value: unknown): GuildStanding {
  return validateWire(wireSchemas, wireSchemas.GuildStanding, value, "GuildStanding") as GuildStanding;
}

export function validateGuildStatusWire(value: unknown): GuildStatus {
  return validateWire(wireSchemas, wireSchemas.GuildStatus, value, "GuildStatus") as GuildStatus;
}

export function validateGuildWorkWire(value: unknown): GuildWork {
  return validateWire(wireSchemas, wireSchemas.GuildWork, value, "GuildWork") as GuildWork;
}

export function validateHabitIdWire(value: unknown): HabitId {
  return validateWire(wireSchemas, wireSchemas.HabitId, value, "HabitId") as HabitId;
}

export function validateHabitStatusWire(value: unknown): HabitStatus {
  return validateWire(wireSchemas, wireSchemas.HabitStatus, value, "HabitStatus") as HabitStatus;
}

export function validateHandedDownWire(value: unknown): HandedDown {
  return validateWire(wireSchemas, wireSchemas.HandedDown, value, "HandedDown") as HandedDown;
}

export function validateHomeStatusWire(value: unknown): HomeStatus {
  return validateWire(wireSchemas, wireSchemas.HomeStatus, value, "HomeStatus") as HomeStatus;
}

export function validateHouseEventHereWire(value: unknown): HouseEventHere {
  return validateWire(wireSchemas, wireSchemas.HouseEventHere, value, "HouseEventHere") as HouseEventHere;
}

export function validateHouseVisitsWire(value: unknown): HouseVisits {
  return validateWire(wireSchemas, wireSchemas.HouseVisits, value, "HouseVisits") as HouseVisits;
}

export function validateHurtWire(value: unknown): Hurt {
  return validateWire(wireSchemas, wireSchemas.Hurt, value, "Hurt") as Hurt;
}

export function validateImpressionWire(value: unknown): Impression {
  return validateWire(wireSchemas, wireSchemas.Impression, value, "Impression") as Impression;
}

export function validateImpressionIdWire(value: unknown): ImpressionId {
  return validateWire(wireSchemas, wireSchemas.ImpressionId, value, "ImpressionId") as ImpressionId;
}

export function validateInboxMessageWire(value: unknown): InboxMessage {
  return validateWire(wireSchemas, wireSchemas.InboxMessage, value, "InboxMessage") as InboxMessage;
}

export function validateIncidentWire(value: unknown): Incident {
  return validateWire(wireSchemas, wireSchemas.Incident, value, "Incident") as Incident;
}

export function validateIncidentAssertionWire(value: unknown): IncidentAssertion {
  return validateWire(wireSchemas, wireSchemas.IncidentAssertion, value, "IncidentAssertion") as IncidentAssertion;
}

export function validateIncidentKindIdWire(value: unknown): IncidentKindId {
  return validateWire(wireSchemas, wireSchemas.IncidentKindId, value, "IncidentKindId") as IncidentKindId;
}

export function validateIncidentRefWire(value: unknown): IncidentRef {
  return validateWire(wireSchemas, wireSchemas.IncidentRef, value, "IncidentRef") as IncidentRef;
}

export function validateIncidentSourceWire(value: unknown): IncidentSource {
  return validateWire(wireSchemas, wireSchemas.IncidentSource, value, "IncidentSource") as IncidentSource;
}

export function validateIncidentStatusWire(value: unknown): IncidentStatus {
  return validateWire(wireSchemas, wireSchemas.IncidentStatus, value, "IncidentStatus") as IncidentStatus;
}

export function validateInjuryStatusWire(value: unknown): InjuryStatus {
  return validateWire(wireSchemas, wireSchemas.InjuryStatus, value, "InjuryStatus") as InjuryStatus;
}

export function validateInnQuoteWire(value: unknown): InnQuote {
  return validateWire(wireSchemas, wireSchemas.InnQuote, value, "InnQuote") as InnQuote;
}

export function validateInputOutcomeWire(value: unknown): InputOutcome {
  return validateWire(wireSchemas, wireSchemas.InputOutcome, value, "InputOutcome") as InputOutcome;
}

export function validateInputStageWire(value: unknown): InputStage {
  return validateWire(wireSchemas, wireSchemas.InputStage, value, "InputStage") as InputStage;
}

export function validateIntentWire(value: unknown): Intent {
  return validateWire(wireSchemas, wireSchemas.Intent, value, "Intent") as Intent;
}

export function validateIntentionStatusWire(value: unknown): IntentionStatus {
  return validateWire(wireSchemas, wireSchemas.IntentionStatus, value, "IntentionStatus") as IntentionStatus;
}

export function validateInventoryEntryWire(value: unknown): InventoryEntry {
  return validateWire(wireSchemas, wireSchemas.InventoryEntry, value, "InventoryEntry") as InventoryEntry;
}

export function validateItemIdWire(value: unknown): ItemId {
  return validateWire(wireSchemas, wireSchemas.ItemId, value, "ItemId") as ItemId;
}

export function validateItemKindIdWire(value: unknown): ItemKindId {
  return validateWire(wireSchemas, wireSchemas.ItemKindId, value, "ItemKindId") as ItemKindId;
}

export function validateItemRequirementWire(value: unknown): ItemRequirement {
  return validateWire(wireSchemas, wireSchemas.ItemRequirement, value, "ItemRequirement") as ItemRequirement;
}

export function validateJoinReceiptWire(value: unknown): JoinReceipt {
  return validateWire(wireSchemas, wireSchemas.JoinReceipt, value, "JoinReceipt") as JoinReceipt;
}

export function validateJoinRefusalWire(value: unknown): JoinRefusal {
  return validateWire(wireSchemas, wireSchemas.JoinRefusal, value, "JoinRefusal") as JoinRefusal;
}

export function validateJournalSubjectWire(value: unknown): JournalSubject {
  return validateWire(wireSchemas, wireSchemas.JournalSubject, value, "JournalSubject") as JournalSubject;
}

export function validateKeepsakeStatusWire(value: unknown): KeepsakeStatus {
  return validateWire(wireSchemas, wireSchemas.KeepsakeStatus, value, "KeepsakeStatus") as KeepsakeStatus;
}

export function validateKeptTavernWire(value: unknown): KeptTavern {
  return validateWire(wireSchemas, wireSchemas.KeptTavern, value, "KeptTavern") as KeptTavern;
}

export function validateKnownMomentWire(value: unknown): KnownMoment {
  return validateWire(wireSchemas, wireSchemas.KnownMoment, value, "KnownMoment") as KnownMoment;
}

export function validateLarderStatusWire(value: unknown): LarderStatus {
  return validateWire(wireSchemas, wireSchemas.LarderStatus, value, "LarderStatus") as LarderStatus;
}

export function validateLeisureStatusWire(value: unknown): LeisureStatus {
  return validateWire(wireSchemas, wireSchemas.LeisureStatus, value, "LeisureStatus") as LeisureStatus;
}

export function validateLifecycleEventWire(value: unknown): LifecycleEvent {
  return validateWire(wireSchemas, wireSchemas.LifecycleEvent, value, "LifecycleEvent") as LifecycleEvent;
}

export function validateLifecycleInterruptionWire(value: unknown): LifecycleInterruption {
  return validateWire(wireSchemas, wireSchemas.LifecycleInterruption, value, "LifecycleInterruption") as LifecycleInterruption;
}

export function validateLifecycleOutcomeWire(value: unknown): LifecycleOutcome {
  return validateWire(wireSchemas, wireSchemas.LifecycleOutcome, value, "LifecycleOutcome") as LifecycleOutcome;
}

export function validateLifecyclePageWire(value: unknown): LifecyclePage {
  return validateWire(wireSchemas, wireSchemas.LifecyclePage, value, "LifecyclePage") as LifecyclePage;
}

export function validateLifecycleRefusalWire(value: unknown): LifecycleRefusal {
  return validateWire(wireSchemas, wireSchemas.LifecycleRefusal, value, "LifecycleRefusal") as LifecycleRefusal;
}

export function validateLocalCareWire(value: unknown): LocalCare {
  return validateWire(wireSchemas, wireSchemas.LocalCare, value, "LocalCare") as LocalCare;
}

export function validateLocalHousingWire(value: unknown): LocalHousing {
  return validateWire(wireSchemas, wireSchemas.LocalHousing, value, "LocalHousing") as LocalHousing;
}

export function validateLocalLeisureWire(value: unknown): LocalLeisure {
  return validateWire(wireSchemas, wireSchemas.LocalLeisure, value, "LocalLeisure") as LocalLeisure;
}

export function validateLocalLifeWire(value: unknown): LocalLife {
  return validateWire(wireSchemas, wireSchemas.LocalLife, value, "LocalLife") as LocalLife;
}

export function validateLocalPerceptionWire(value: unknown): LocalPerception {
  return validateWire(wireSchemas, wireSchemas.LocalPerception, value, "LocalPerception") as LocalPerception;
}

export function validateLocationIdWire(value: unknown): LocationId {
  return validateWire(wireSchemas, wireSchemas.LocationId, value, "LocationId") as LocationId;
}

export function validateLodgingWire(value: unknown): Lodging {
  return validateWire(wireSchemas, wireSchemas.Lodging, value, "Lodging") as Lodging;
}

export function validateLossStatusWire(value: unknown): LossStatus {
  return validateWire(wireSchemas, wireSchemas.LossStatus, value, "LossStatus") as LossStatus;
}

export function validateLotWire(value: unknown): Lot {
  return validateWire(wireSchemas, wireSchemas.Lot, value, "Lot") as Lot;
}

export function validateMakingStatusWire(value: unknown): MakingStatus {
  return validateWire(wireSchemas, wireSchemas.MakingStatus, value, "MakingStatus") as MakingStatus;
}

export function validateMapStatusWire(value: unknown): MapStatus {
  return validateWire(wireSchemas, wireSchemas.MapStatus, value, "MapStatus") as MapStatus;
}

export function validateMapWayWire(value: unknown): MapWay {
  return validateWire(wireSchemas, wireSchemas.MapWay, value, "MapWay") as MapWay;
}

export function validateMarkWire(value: unknown): Mark {
  return validateWire(wireSchemas, wireSchemas.Mark, value, "Mark") as Mark;
}

export function validateMarriageEndWire(value: unknown): MarriageEnd {
  return validateWire(wireSchemas, wireSchemas.MarriageEnd, value, "MarriageEnd") as MarriageEnd;
}

export function validateMarriageIdWire(value: unknown): MarriageId {
  return validateWire(wireSchemas, wireSchemas.MarriageId, value, "MarriageId") as MarriageId;
}

export function validateMarriageStatusWire(value: unknown): MarriageStatus {
  return validateWire(wireSchemas, wireSchemas.MarriageStatus, value, "MarriageStatus") as MarriageStatus;
}

export function validateMealMemoryWire(value: unknown): MealMemory {
  return validateWire(wireSchemas, wireSchemas.MealMemory, value, "MealMemory") as MealMemory;
}

export function validateMedicineStatusWire(value: unknown): MedicineStatus {
  return validateWire(wireSchemas, wireSchemas.MedicineStatus, value, "MedicineStatus") as MedicineStatus;
}

export function validateMemoryStatusWire(value: unknown): MemoryStatus {
  return validateWire(wireSchemas, wireSchemas.MemoryStatus, value, "MemoryStatus") as MemoryStatus;
}

export function validateMenuLineWire(value: unknown): MenuLine {
  return validateWire(wireSchemas, wireSchemas.MenuLine, value, "MenuLine") as MenuLine;
}

export function validateMessageContentWire(value: unknown): MessageContent {
  return validateWire(wireSchemas, wireSchemas.MessageContent, value, "MessageContent") as MessageContent;
}

export function validateMessageIdWire(value: unknown): MessageId {
  return validateWire(wireSchemas, wireSchemas.MessageId, value, "MessageId") as MessageId;
}

export function validateMethodIdWire(value: unknown): MethodId {
  return validateWire(wireSchemas, wireSchemas.MethodId, value, "MethodId") as MethodId;
}

export function validateMindStatusWire(value: unknown): MindStatus {
  return validateWire(wireSchemas, wireSchemas.MindStatus, value, "MindStatus") as MindStatus;
}

export function validateMomentIdWire(value: unknown): MomentId {
  return validateWire(wireSchemas, wireSchemas.MomentId, value, "MomentId") as MomentId;
}

export function validateMonsterIdWire(value: unknown): MonsterId {
  return validateWire(wireSchemas, wireSchemas.MonsterId, value, "MonsterId") as MonsterId;
}

export function validateNameIdWire(value: unknown): NameId {
  return validateWire(wireSchemas, wireSchemas.NameId, value, "NameId") as NameId;
}

export function validateNerveStatusWire(value: unknown): NerveStatus {
  return validateWire(wireSchemas, wireSchemas.NerveStatus, value, "NerveStatus") as NerveStatus;
}

export function validateNormalizedInputWire(value: unknown): NormalizedInput {
  return validateWire(wireSchemas, wireSchemas.NormalizedInput, value, "NormalizedInput") as NormalizedInput;
}

export function validateNpcServiceWire(value: unknown): NpcService {
  return validateWire(wireSchemas, wireSchemas.NpcService, value, "NpcService") as NpcService;
}

export function validateNpcServiceQuoteWire(value: unknown): NpcServiceQuote {
  return validateWire(wireSchemas, wireSchemas.NpcServiceQuote, value, "NpcServiceQuote") as NpcServiceQuote;
}

export function validateObligationDutyWire(value: unknown): ObligationDuty {
  return validateWire(wireSchemas, wireSchemas.ObligationDuty, value, "ObligationDuty") as ObligationDuty;
}

export function validateObligationStateWire(value: unknown): ObligationState {
  return validateWire(wireSchemas, wireSchemas.ObligationState, value, "ObligationState") as ObligationState;
}

export function validateObligationStatusWire(value: unknown): ObligationStatus {
  return validateWire(wireSchemas, wireSchemas.ObligationStatus, value, "ObligationStatus") as ObligationStatus;
}

export function validateObservationWire(value: unknown): Observation {
  return validateWire(wireSchemas, wireSchemas.Observation, value, "Observation") as Observation;
}

export function validateOfferedItemWire(value: unknown): OfferedItem {
  return validateWire(wireSchemas, wireSchemas.OfferedItem, value, "OfferedItem") as OfferedItem;
}

export function validateOpportunityWire(value: unknown): Opportunity {
  return validateWire(wireSchemas, wireSchemas.Opportunity, value, "Opportunity") as Opportunity;
}

export function validateOutingStatusWire(value: unknown): OutingStatus {
  return validateWire(wireSchemas, wireSchemas.OutingStatus, value, "OutingStatus") as OutingStatus;
}

export function validatePackStatusWire(value: unknown): PackStatus {
  return validateWire(wireSchemas, wireSchemas.PackStatus, value, "PackStatus") as PackStatus;
}

export function validatePartWire(value: unknown): Part {
  return validateWire(wireSchemas, wireSchemas.Part, value, "Part") as Part;
}

export function validatePartyIdWire(value: unknown): PartyId {
  return validateWire(wireSchemas, wireSchemas.PartyId, value, "PartyId") as PartyId;
}

export function validatePartyStatusWire(value: unknown): PartyStatus {
  return validateWire(wireSchemas, wireSchemas.PartyStatus, value, "PartyStatus") as PartyStatus;
}

export function validatePastimeDoneWire(value: unknown): PastimeDone {
  return validateWire(wireSchemas, wireSchemas.PastimeDone, value, "PastimeDone") as PastimeDone;
}

export function validatePastimeIdWire(value: unknown): PastimeId {
  return validateWire(wireSchemas, wireSchemas.PastimeId, value, "PastimeId") as PastimeId;
}

export function validatePastimeOfferWire(value: unknown): PastimeOffer {
  return validateWire(wireSchemas, wireSchemas.PastimeOffer, value, "PastimeOffer") as PastimeOffer;
}

export function validatePerceivedPlayerWire(value: unknown): PerceivedPlayer {
  return validateWire(wireSchemas, wireSchemas.PerceivedPlayer, value, "PerceivedPlayer") as PerceivedPlayer;
}

export function validatePermilleWire(value: unknown): Permille {
  return validateWire(wireSchemas, wireSchemas.Permille, value, "Permille") as Permille;
}

export function validatePlanModeWire(value: unknown): PlanMode {
  return validateWire(wireSchemas, wireSchemas.PlanMode, value, "PlanMode") as PlanMode;
}

export function validatePlayerIdWire(value: unknown): PlayerId {
  return validateWire(wireSchemas, wireSchemas.PlayerId, value, "PlayerId") as PlayerId;
}

export function validatePlotIdWire(value: unknown): PlotId {
  return validateWire(wireSchemas, wireSchemas.PlotId, value, "PlotId") as PlotId;
}

export function validatePlotStatusWire(value: unknown): PlotStatus {
  return validateWire(wireSchemas, wireSchemas.PlotStatus, value, "PlotStatus") as PlotStatus;
}

export function validatePolicyWire(value: unknown): Policy {
  return validateWire(wireSchemas, wireSchemas.Policy, value, "Policy") as Policy;
}

export function validatePostingIdWire(value: unknown): PostingId {
  return validateWire(wireSchemas, wireSchemas.PostingId, value, "PostingId") as PostingId;
}

export function validatePracticeQuoteWire(value: unknown): PracticeQuote {
  return validateWire(wireSchemas, wireSchemas.PracticeQuote, value, "PracticeQuote") as PracticeQuote;
}

export function validatePresumedWire(value: unknown): Presumed {
  return validateWire(wireSchemas, wireSchemas.Presumed, value, "Presumed") as Presumed;
}

export function validatePresumedWhatWire(value: unknown): PresumedWhat {
  return validateWire(wireSchemas, wireSchemas.PresumedWhat, value, "PresumedWhat") as PresumedWhat;
}

export function validateProposalWire(value: unknown): Proposal {
  return validateWire(wireSchemas, wireSchemas.Proposal, value, "Proposal") as Proposal;
}

export function validateProposalClassWire(value: unknown): ProposalClass {
  return validateWire(wireSchemas, wireSchemas.ProposalClass, value, "ProposalClass") as ProposalClass;
}

export function validatePublicationPayloadWire(value: unknown): PublicationPayload {
  return validateWire(wireSchemas, wireSchemas.PublicationPayload, value, "PublicationPayload") as PublicationPayload;
}

export function validateQuestIdWire(value: unknown): QuestId {
  return validateWire(wireSchemas, wireSchemas.QuestId, value, "QuestId") as QuestId;
}

export function validateQuestStatusWire(value: unknown): QuestStatus {
  return validateWire(wireSchemas, wireSchemas.QuestStatus, value, "QuestStatus") as QuestStatus;
}

export function validateRaidIdWire(value: unknown): RaidId {
  return validateWire(wireSchemas, wireSchemas.RaidId, value, "RaidId") as RaidId;
}

export function validateRaidStatusWire(value: unknown): RaidStatus {
  return validateWire(wireSchemas, wireSchemas.RaidStatus, value, "RaidStatus") as RaidStatus;
}

export function validateReasonWire(value: unknown): Reason {
  return validateWire(wireSchemas, wireSchemas.Reason, value, "Reason") as Reason;
}

export function validateReasonRefWire(value: unknown): ReasonRef {
  return validateWire(wireSchemas, wireSchemas.ReasonRef, value, "ReasonRef") as ReasonRef;
}

export function validateReceiptWire(value: unknown): Receipt {
  return validateWire(wireSchemas, wireSchemas.Receipt, value, "Receipt") as Receipt;
}

export function validateReceiptStateWire(value: unknown): ReceiptState {
  return validateWire(wireSchemas, wireSchemas.ReceiptState, value, "ReceiptState") as ReceiptState;
}

export function validateRecipeIdWire(value: unknown): RecipeId {
  return validateWire(wireSchemas, wireSchemas.RecipeId, value, "RecipeId") as RecipeId;
}

export function validateRegistryEntryWire(value: unknown): RegistryEntry {
  return validateWire(wireSchemas, wireSchemas.RegistryEntry, value, "RegistryEntry") as RegistryEntry;
}

export function validateRegistryStatusWire(value: unknown): RegistryStatus {
  return validateWire(wireSchemas, wireSchemas.RegistryStatus, value, "RegistryStatus") as RegistryStatus;
}

export function validateRegularStatusWire(value: unknown): RegularStatus {
  return validateWire(wireSchemas, wireSchemas.RegularStatus, value, "RegularStatus") as RegularStatus;
}

export function validateRelationshipStatusWire(value: unknown): RelationshipStatus {
  return validateWire(wireSchemas, wireSchemas.RelationshipStatus, value, "RelationshipStatus") as RelationshipStatus;
}

export function validateRememberedMealWire(value: unknown): RememberedMeal {
  return validateWire(wireSchemas, wireSchemas.RememberedMeal, value, "RememberedMeal") as RememberedMeal;
}

export function validateResourceCeilingWire(value: unknown): ResourceCeiling {
  return validateWire(wireSchemas, wireSchemas.ResourceCeiling, value, "ResourceCeiling") as ResourceCeiling;
}

export function validateReviewPostingWire(value: unknown): ReviewPosting {
  return validateWire(wireSchemas, wireSchemas.ReviewPosting, value, "ReviewPosting") as ReviewPosting;
}

export function validateRomanceStatusWire(value: unknown): RomanceStatus {
  return validateWire(wireSchemas, wireSchemas.RomanceStatus, value, "RomanceStatus") as RomanceStatus;
}

export function validateRomanticPreferenceWire(value: unknown): RomanticPreference {
  return validateWire(wireSchemas, wireSchemas.RomanticPreference, value, "RomanticPreference") as RomanticPreference;
}

export function validateRouteStatusWire(value: unknown): RouteStatus {
  return validateWire(wireSchemas, wireSchemas.RouteStatus, value, "RouteStatus") as RouteStatus;
}

export function validateRumourLineWire(value: unknown): RumourLine {
  return validateWire(wireSchemas, wireSchemas.RumourLine, value, "RumourLine") as RumourLine;
}

export function validateRunEndWire(value: unknown): RunEnd {
  return validateWire(wireSchemas, wireSchemas.RunEnd, value, "RunEnd") as RunEnd;
}

export function validateSceneActorWire(value: unknown): SceneActor {
  return validateWire(wireSchemas, wireSchemas.SceneActor, value, "SceneActor") as SceneActor;
}

export function validateSceneAppearanceWire(value: unknown): SceneAppearance {
  return validateWire(wireSchemas, wireSchemas.SceneAppearance, value, "SceneAppearance") as SceneAppearance;
}

export function validateSceneIdWire(value: unknown): SceneId {
  return validateWire(wireSchemas, wireSchemas.SceneId, value, "SceneId") as SceneId;
}

export function validateSceneMotionWire(value: unknown): SceneMotion {
  return validateWire(wireSchemas, wireSchemas.SceneMotion, value, "SceneMotion") as SceneMotion;
}

export function validateSceneSocialWire(value: unknown): SceneSocial {
  return validateWire(wireSchemas, wireSchemas.SceneSocial, value, "SceneSocial") as SceneSocial;
}

export function validateSceneStatusWire(value: unknown): SceneStatus {
  return validateWire(wireSchemas, wireSchemas.SceneStatus, value, "SceneStatus") as SceneStatus;
}

export function validateSelfStatusWire(value: unknown): SelfStatus {
  return validateWire(wireSchemas, wireSchemas.SelfStatus, value, "SelfStatus") as SelfStatus;
}

export function validateSessionInputWire(value: unknown): SessionInput {
  return validateWire(wireSchemas, wireSchemas.SessionInput, value, "SessionInput") as SessionInput;
}

export function validateSessionOpportunityWire(value: unknown): SessionOpportunity {
  return validateWire(wireSchemas, wireSchemas.SessionOpportunity, value, "SessionOpportunity") as SessionOpportunity;
}

export function validateShareModeWire(value: unknown): ShareMode {
  return validateWire(wireSchemas, wireSchemas.ShareMode, value, "ShareMode") as ShareMode;
}

export function validateSheetStatusWire(value: unknown): SheetStatus {
  return validateWire(wireSchemas, wireSchemas.SheetStatus, value, "SheetStatus") as SheetStatus;
}

export function validateSheetTraitWire(value: unknown): SheetTrait {
  return validateWire(wireSchemas, wireSchemas.SheetTrait, value, "SheetTrait") as SheetTrait;
}

export function validateShockStatusWire(value: unknown): ShockStatus {
  return validateWire(wireSchemas, wireSchemas.ShockStatus, value, "ShockStatus") as ShockStatus;
}

export function validateSightingWire(value: unknown): Sighting {
  return validateWire(wireSchemas, wireSchemas.Sighting, value, "Sighting") as Sighting;
}

export function validateSignedWire(value: unknown): Signed {
  return validateWire(wireSchemas, wireSchemas.Signed, value, "Signed") as Signed;
}

export function validateSimInstantWire(value: unknown): SimInstant {
  return validateWire(wireSchemas, wireSchemas.SimInstant, value, "SimInstant") as SimInstant;
}

export function validateSimTimeWire(value: unknown): SimTime {
  return validateWire(wireSchemas, wireSchemas.SimTime, value, "SimTime") as SimTime;
}

export function validateSkillIdWire(value: unknown): SkillId {
  return validateWire(wireSchemas, wireSchemas.SkillId, value, "SkillId") as SkillId;
}

export function validateSkillStatusWire(value: unknown): SkillStatus {
  return validateWire(wireSchemas, wireSchemas.SkillStatus, value, "SkillStatus") as SkillStatus;
}

export function validateSocialKindWire(value: unknown): SocialKind {
  return validateWire(wireSchemas, wireSchemas.SocialKind, value, "SocialKind") as SocialKind;
}

export function validateSoilIdWire(value: unknown): SoilId {
  return validateWire(wireSchemas, wireSchemas.SoilId, value, "SoilId") as SoilId;
}

export function validateSongHereWire(value: unknown): SongHere {
  return validateWire(wireSchemas, wireSchemas.SongHere, value, "SongHere") as SongHere;
}

export function validateStandingPlanWire(value: unknown): StandingPlan {
  return validateWire(wireSchemas, wireSchemas.StandingPlan, value, "StandingPlan") as StandingPlan;
}

export function validateStationWire(value: unknown): Station {
  return validateWire(wireSchemas, wireSchemas.Station, value, "Station") as Station;
}

export function validateStationQuoteWire(value: unknown): StationQuote {
  return validateWire(wireSchemas, wireSchemas.StationQuote, value, "StationQuote") as StationQuote;
}

export function validateStockWire(value: unknown): Stock {
  return validateWire(wireSchemas, wireSchemas.Stock, value, "Stock") as Stock;
}

export function validateStockQuotesWire(value: unknown): StockQuotes {
  return validateWire(wireSchemas, wireSchemas.StockQuotes, value, "StockQuotes") as StockQuotes;
}

export function validateStoreTargetWire(value: unknown): StoreTarget {
  return validateWire(wireSchemas, wireSchemas.StoreTarget, value, "StoreTarget") as StoreTarget;
}

export function validateStoryletIdWire(value: unknown): StoryletId {
  return validateWire(wireSchemas, wireSchemas.StoryletId, value, "StoryletId") as StoryletId;
}

export function validateTavernHereWire(value: unknown): TavernHere {
  return validateWire(wireSchemas, wireSchemas.TavernHere, value, "TavernHere") as TavernHere;
}

export function validateTheftChoiceWire(value: unknown): TheftChoice {
  return validateWire(wireSchemas, wireSchemas.TheftChoice, value, "TheftChoice") as TheftChoice;
}

export function validateTheftTargetWire(value: unknown): TheftTarget {
  return validateWire(wireSchemas, wireSchemas.TheftTarget, value, "TheftTarget") as TheftTarget;
}

export function validateTilePointWire(value: unknown): TilePoint {
  return validateWire(wireSchemas, wireSchemas.TilePoint, value, "TilePoint") as TilePoint;
}

export function validateTraitIdWire(value: unknown): TraitId {
  return validateWire(wireSchemas, wireSchemas.TraitId, value, "TraitId") as TraitId;
}

export function validateTraitStatusWire(value: unknown): TraitStatus {
  return validateWire(wireSchemas, wireSchemas.TraitStatus, value, "TraitStatus") as TraitStatus;
}

export function validateTurnWire(value: unknown): Turn {
  return validateWire(wireSchemas, wireSchemas.Turn, value, "Turn") as Turn;
}

export function validateTurnReportWire(value: unknown): TurnReport {
  return validateWire(wireSchemas, wireSchemas.TurnReport, value, "TurnReport") as TurnReport;
}

export function validateUnproductiveTrainingStatusWire(value: unknown): UnproductiveTrainingStatus {
  return validateWire(wireSchemas, wireSchemas.UnproductiveTrainingStatus, value, "UnproductiveTrainingStatus") as UnproductiveTrainingStatus;
}

export function validateVendorIdWire(value: unknown): VendorId {
  return validateWire(wireSchemas, wireSchemas.VendorId, value, "VendorId") as VendorId;
}

export function validateVendorStatusWire(value: unknown): VendorStatus {
  return validateWire(wireSchemas, wireSchemas.VendorStatus, value, "VendorStatus") as VendorStatus;
}

export function validateVendorStockWire(value: unknown): VendorStock {
  return validateWire(wireSchemas, wireSchemas.VendorStock, value, "VendorStock") as VendorStock;
}

export function validateWantedEntryWire(value: unknown): WantedEntry {
  return validateWire(wireSchemas, wireSchemas.WantedEntry, value, "WantedEntry") as WantedEntry;
}

export function validateWaterHereWire(value: unknown): WaterHere {
  return validateWire(wireSchemas, wireSchemas.WaterHere, value, "WaterHere") as WaterHere;
}

export function validateWaterIdWire(value: unknown): WaterId {
  return validateWire(wireSchemas, wireSchemas.WaterId, value, "WaterId") as WaterId;
}

export function validateWeatherWire(value: unknown): Weather {
  return validateWire(wireSchemas, wireSchemas.Weather, value, "Weather") as Weather;
}

export function validateWhimsyStatusWire(value: unknown): WhimsyStatus {
  return validateWire(wireSchemas, wireSchemas.WhimsyStatus, value, "WhimsyStatus") as WhimsyStatus;
}

export function validateWindowWire(value: unknown): Window {
  return validateWire(wireSchemas, wireSchemas.Window, value, "Window") as Window;
}

