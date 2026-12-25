//! Redirection effects a resolving spell or ability makes (CR 614.9, 611.2): "[damage that would be dealt to one object or
//! player this turn] is dealt to [another] instead". A card lists the definition of its effect in its `granted_replacements`,
//! built by the constructor of the form its text has, and makes the effect with the function for whose damage it replaces:
//!
//! - [`all_damage`]: "all damage that would be dealt this turn to ..." (Kor Chant): every damage event until the turn ends.
//! - [`next_damage`]: "the next N damage that would be dealt to ... this turn" (Nomads en-Kor): N damage, over as many events
//!   as it takes, the rest of a larger one dealt as it would have been (CR 615.7 says the same of a prevention shield). Each
//!   activation makes its own effect.
//! - [`next_time`]: "the next time ... would deal damage to ... this turn" (Nova Pentacle): the whole of one damage event,
//!   once (CR 609.7).
//!
//! The effect names whose damage it replaces (`to`; `Target::None` leaves that to the definition's `applies`) and who is dealt
//! it instead (`into`, `Query::redirected_to`). It is the same source's damage still, combat damage if it was, so lifelink,
//! deathtouch, protection and the like are judged against the new recipient (CR 614.6, 616.1f). Where that is no longer a
//! creature, planeswalker or battle on the battlefield, or a player in the game, the core leaves the damage where it was and the
//! effect unused (CR 614.9).

use cantrip_api::*;
use crate::prevention::{by_chosen_source, choose_source, SOURCE};
use crate::replacements::dealt_to_the_named_creature_instead;
use crate::targets;

const fn redirected(applies: GrantedApplies, text: &'static str) -> GrantedReplacementDef {
    granted_replacement(ReplacementKind::Damage, applies, dealt_to_the_named_creature_instead, "the damage is dealt to the other recipient instead").text(text)
}

/// "All damage that would be dealt this turn ... is dealt to [whom the effect names] instead" (CR 614.9). Kor Chant, Gideon's
/// Sacrifice and Turn the Tables (combat damage) print it.
pub const fn all_damage(applies: GrantedApplies, text: &'static str) -> GrantedReplacementDef {
    redirected(applies, text)
}

/// "The next N damage that would be dealt to ... this turn is dealt to [whom the effect names] instead" (CR 614.9), N being the
/// effect's own number (`next_damage_this_turn`). Nomads en-Kor, Carom and Harm's Way print it.
pub const fn next_damage(applies: GrantedApplies, text: &'static str) -> GrantedReplacementDef {
    redirected(applies, text).counted()
}

/// "The next time ... would deal damage to ... this turn, that damage is dealt to [whom the effect names] instead" (CR 609.7,
/// 614.9): one damage event, and the effect is used up. Nova Pentacle, Beacon of Destiny and Glarecaster print it.
pub const fn next_time(applies: GrantedApplies, text: &'static str) -> GrantedReplacementDef {
    redirected(applies, text).once()
}

/// Any damage to whom the effect names (its `to`, which the core has already compared): Nomads en-Kor's "that would be dealt to
/// this creature", Carom's "to target creature".
pub fn to_whom_it_names(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(_))
}

/// Combat damage the creature the effect is about would deal (CR 120.2a) to whom the effect names (its `to`, which the core has
/// already compared). Mirror Strike and Shield Dancer print it.
pub fn combat_damage_by_the_creature(_: &dyn Query, _: &Asker, creature: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.combat && d.source == creature)
}

/// Whether damage would be dealt to the asker's controller or a permanent they control (CR 109.5, 120.3): "to you and/or
/// permanents you control". Who controls the permanent is read as the damage would be dealt, so one that came later counts.
pub fn to_you_or_a_permanent_you_control(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    match d.target {
        Target::Player(p) => p == asker.controller,
        Target::Object(id) => q.is_on_battlefield(id) && q.controller(id) == asker.controller,
        Target::None | Target::Ability(_) => false,
    }
}

/// "Damage that would be dealt this turn to you and permanents you control ... is dealt to [the chosen permanent] instead": damage
/// to that permanent itself stays where it is, so the effect has nothing to do with it. Gideon's Sacrifice and Saving Grace
/// print it.
pub fn to_you_or_your_other_permanents(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.target != q.redirected_to() && to_you_or_a_permanent_you_control(q, asker, d))
}

/// "The next N damage that a source of your choice would deal to you and/or permanents you control" (CR 609.7a): damage from the
/// source the effect is about. Harm's Way and Shining Shoal print it.
pub fn from_chosen_source_to_you_or_your_permanents(q: &dyn Query, asker: &Asker, chosen: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if by_chosen_source(q, chosen, d) && to_you_or_a_permanent_you_control(q, asker, d))
}

/// Makes the redirection the resolving spell or ability's card lists `index`th in its `granted_replacements`, until end of turn:
/// about `about` (the source chosen, or what is protected), of damage to `to`, dealt to `into` instead. For a definition of
/// `all_damage` or `next_time`; `next_damage_this_turn` makes one of `next_damage`.
pub fn this_turn(g: &mut dyn Game, item: &StackItem, index: u8, about: ObjectId, to: Target, into: Target) {
    make(g, item, index, about, (to, into), 0);
}

/// `this_turn` for a definition of `next_damage`: the next `n` damage. With `n` 0 there is no such damage and no effect is made
/// (CR 107.1b, an X of 0).
pub fn next_damage_this_turn(g: &mut dyn Game, item: &StackItem, index: u8, about: ObjectId, to: Target, into: Target, n: u32) {
    if n > 0 {
        make(g, item, index, about, (to, into), n);
    }
}

fn make(g: &mut dyn Game, item: &StackItem, index: u8, about: ObjectId, (to, into): (Target, Target), value: u32) {
    // The definition is the card's whose spell or ability this is: the face that is up, if it is a permanent's.
    let kind = EffectKind::Replacement { card: item.ability.card, index, to, into, value };
    g.add_effect(item.object, about, kind, Duration::EndOfTurn);
}

/// "... a source of your choice would deal [damage] to [`to`] this turn ... is dealt to [`into`] instead" (CR 609.7a): the source is
/// chosen as the spell or ability resolves and is no target; with none to choose there is no effect. The card lists a definition
/// whose `applies` is `replacements::damage_from_chosen_source`, of `next_time` (Nova Pentacle, Beacon of Destiny) or `all_damage`
/// (Kor Chant, Oracle's Attendants).
pub fn chosen_source_this_turn(g: &mut dyn Game, item: &StackItem, index: u8, to: Target, into: Target) -> Result<(), Suspend> {
    if let Some(source) = choose_source(g, item, SOURCE)? {
        this_turn(g, item, index, source, to, into);
    }
    Ok(())
}

/// "All damage that would be dealt this turn to target creature you control by a source of your choice is dealt to another target
/// creature instead" as a spell's whole effect: nothing unless both targets are still legal (CR 608.2b, 614.9). Kor Chant and Kor
/// Dirge print it.
pub fn chosen_sources_damage_to_first_target_is_dealt_to_second(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(first), Some(second)) = (targets::object(g, item, 0), targets::object(g, item, 1)) else { return Ok(()) };
    chosen_source_this_turn(g, item, 0, Target::Object(first), Target::Object(second))
}

/// "... a source of your choice would deal damage to you this turn, that damage is dealt to target creature ... instead" as an
/// ability's whole effect, the definition the card's first: "you" is the player who activated it (CR 109.5), and nothing happens
/// if the target is no longer legal (CR 608.2b). General's Regalia and Nova Pentacle print it.
pub fn chosen_sources_damage_to_you_is_dealt_to_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    chosen_source_this_turn(g, item, 0, Target::Player(item.controller), Target::Object(creature))
}

/// "... damage that would be dealt to target creature this turn by a source of your choice is dealt to this creature instead" as an
/// ability's whole effect, the definition the card's `INDEX`th: nothing if the target is no longer legal (CR 608.2b). Oracle's
/// Attendants and Shaman en-Kor print it.
pub fn chosen_sources_damage_to_first_target_is_dealt_to_this<const INDEX: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    chosen_source_this_turn(g, item, INDEX, Target::Object(creature), Target::Object(item.object))
}

/// "The next N damage that would be dealt to [this permanent] this turn is dealt to [the first target] instead" (CR 614.9): nothing
/// if the target is no longer legal (CR 608.2b). The card lists the `next_damage` definition first in its `granted_replacements`.
/// The en-Kor creatures (`EN_KOR`), Zealous Inquisitor and Zhalfirin Crusader print it.
pub fn next_damage_to_this_is_dealt_to_first_target<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(into) = legal_target(g, item, 0) {
        next_damage_this_turn(g, item, 0, item.object, Target::Object(item.object), into, N);
    }
    Ok(())
}

/// "The next `n` damage that would be dealt to [the first target] this turn is dealt to this creature instead" (CR 614.9), the
/// definition the card's first. Hazduhr the Abbot prints it.
pub fn next_damage_to_first_target_is_dealt_to_this(g: &mut dyn Game, item: &StackItem, n: u32) {
    next_damage_to_first_target(g, item, Target::Object(item.object), n);
}

/// `next_damage_to_first_target_is_dealt_to_this` with "the next 1 damage", as an ability's whole effect. Daughter of Autumn and
/// Martyrdom print it.
pub fn next_one_damage_to_first_target_is_dealt_to_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    next_damage_to_first_target_is_dealt_to_this(g, item, 1);
    Ok(())
}

/// "The next `n` damage that would be dealt to [the first target] this turn is dealt to [another target] instead" (CR 614.9), the
/// definition the card's first: nothing unless both are still legal (CR 608.2b). Carom, Captain's Maneuver and Razia, Boros
/// Archangel print it.
pub fn next_damage_to_first_target_is_dealt_to_second(g: &mut dyn Game, item: &StackItem, n: u32) {
    if let Some(into) = legal_target(g, item, 1) {
        next_damage_to_first_target(g, item, into, n);
    }
}

/// "The next `n` damage that would be dealt to [the first target] this turn is dealt to [`into`] instead" (CR 614.9), the definition the
/// card's first; nothing if the target is no longer legal (CR 608.2b). Vassal's Duty ("to you") prints it.
pub fn next_damage_to_first_target(g: &mut dyn Game, item: &StackItem, into: Target, n: u32) {
    if let Some(to) = legal_target(g, item, 0) {
        next_damage_this_turn(g, item, 0, to.object().unwrap_or(item.object), to, into, n);
    }
}

/// The target in `slot`, object or player, if it was chosen and is still legal (CR 608.2b).
pub fn legal_target(g: &dyn Game, item: &StackItem, slot: usize) -> Option<Target> {
    (slot < item.target_count as usize && g.target_legal(item, slot)).then(|| g.state().target(item, slot))
}

/// The ability the en-Kor creatures print: Nomads, Warrior, Spirit, Lancers, Outrider and Shaman en-Kor. The card lists
/// `EN_KOR_REDIRECTION` first in its `granted_replacements`.
pub const EN_KOR: AbilityDef = ability(
    Cost::mana(ManaCost::ZERO),
    next_damage_to_this_is_dealt_to_first_target::<1>,
    "{0}: The next 1 damage that would be dealt to this creature this turn is dealt to target creature you control instead.",
)
.targets(&[targets::CREATURE_YOU_CONTROL]);

/// What `EN_KOR` makes.
pub const EN_KOR_REDIRECTION: GrantedReplacementDef =
    next_damage(to_whom_it_names, "The next 1 damage that would be dealt to this creature this turn is dealt to target creature you control instead.");
