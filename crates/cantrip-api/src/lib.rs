//! The public surface card code is written against (docs/engine-design.md, "Layers: core, shared mechanics,
//! cards"). Card crates and `cantrip-mechanics` depend on this crate alone, so the compiler keeps them out of the
//! rules' internals: they read the state, and change it only through [`Game`].

pub use cantrip_state::{
    AbilityAcquisition, AbilityInstance, AbilityRef, Action, CostPaymentChoice, CostPaymentKind, AssistStep, ActionKind, ActionOption, Answer, Attacker, Block, CardId, CardType, Color, ColorCounts, ColorSet, Copiable, HexproofFrom, ManaValueSet, RareKey, RareProtections, SparedProtection, Spares,
    CounterKind, DayNight, ControlWindow, SkippedPart, Duration, EffectKind, Gift, GameState, Keyword, Keywords, Label, Mana, ManaCost, AnyMana, XMana, ManaFrom, ManaLasts, ManaPool, ManaTally, SourceKind, SourceKinds, Marks, MiracleOf, NameKind, Obj, ObjectId,
    ColorUse, WordUse, Outcome, PlayerId, Purpose, Question, Request, RequestKind, ReplacementOccurrence, Retargeting, StackItem, StackKind, TargetCheck, Step, Phase, PhaseSpec, PhaseAnchor, Subtype, SubtypeSet, Supertypes, NameAndCost,
    Target, TypeSet, Word, WordSet, Words, WordsKey, Zone, ZoneKind, ZoneKinds, CastZones, ZoneReason, DelayedWhen, ChosenOption, PlayersOptions, Chosen, ChosenValue, ExileLink, FaceDownAs, Linked, Acquired, AcquiredBy, Expiry, ExileInstead, ExileInsteads, Foretell, SpellsAllowed, PlayCondition, Among, PlayGrant, PlayPermission, Playable, LastKnown, CostSymbols, ManaPayment, ManaRestriction, AbilitiesOf, Besides, ManaValueSpells, SpellKinds, SubtypeSpells, MANA_GIVES_HASTE, MANA_GIVES_LASTING_HASTE, MANA_GIVES_RIOT, MANA_MAKES_UNCOUNTERABLE, mana_effects_with, Destination, DestinationKind, Count, Selection, Part, Parts, DamageDivision, DamageAbout, CombatGroup, AttackAim, AttackCost, AttackMana, AttackIssue, AttackOption, AttackRules, AttackSacrifice, AttackVerdict, RequiredAttack, BlockCapacity, BlockIssue, BlockRequirements, BlockVerdict, RequiredBlock, CounterPool, SearchDestination, WAY_ADVENTURE, WAY_BACK_FACE, WAY_OMEN, Grant, WAY_BESTOW, WAY_OVERLOAD, WAY_SPLIT_LEFT, WAY_SPLIT_RIGHT, WAY_FUSED, WAY_TRANSFORMED, WAY_PROTOTYPE, WAY_FACE_DOWN, WAY_SPLICED,
};

pub use cantrip_state::{AsGeneric, EnteringCause, TriggerCause, count_u32, hybrid_index, hybrid_phyrexian_index, ContinuousEffect, Hybrids, Shield, SpecialActionTiming, SpellsNamed, HYBRID, HYBRID_PHYREXIAN, DOOR_LEFT, DOOR_RIGHT, PAY_CONVOKE, PAY_DELVE, PAY_IMPROVISE, PAY_WATERBEND, ANY_NUMBER_OF_TIMES, PLAYER_SPECIAL_ACTION, PLAYER_SPECIAL_ACTION_END, MAX_ABILITIES, MAX_SEATS};

mod ability;
mod card;
mod chars;
mod event;
pub mod footprint;
mod game;
pub mod history;
pub mod intrinsic;
pub mod pay;
pub mod select;
mod replace;
pub mod rules_text;

pub use ability::*;
pub use card::*;
pub use chars::*;
pub use event::*;
pub use game::*;
pub use history::*;
pub use replace::*;
pub use select::{Bits, Choice, SelectFn, Verdict};
