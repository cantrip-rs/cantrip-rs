//! Umbra armor (CR 702.89a), a static ability of some Auras: "If enchanted permanent would be destroyed, instead remove all
//! damage marked on it and destroy this Aura." Cards printed with "totem armor" have it (CR 702.89b). Bear Umbra, Hyena Umbra
//! and the other Umbras print it.
//!
//! A card prints it as `replacements: &[umbra_armor::UMBRA_ARMOR]`. It is a replacement effect of the Aura's on the
//! destruction of what it enchants (CR 614.1a), ordered with the others that would replace that destruction - a second umbra, a
//! shield counter, a regeneration shield - by the enchanted permanent's controller (CR 616.1), and once one has replaced it
//! there is no destruction left for the next (CR 616.1f). It is mandatory. It replaces a destruction by an effect and one by
//! lethal damage or deathtouch (CR 704.5g-h), and one that can't be regenerated, as it is no regeneration (the rulings):
//! the permanent isn't tapped or removed from combat. A sacrifice, the "legend rule" and toughness 0 (CR 704.5f) destroy
//! nothing, and an indestructible permanent is not destroyed at all (CR 702.12b), so there it does nothing.
//!
//! The Aura is then destroyed (`Together::Destroy`) as any permanent is: an indestructible one stays, and the enchanted
//! permanent was saved all the same (CR 614.6). Where the same event destroys the Aura itself too, it is destroyed "in two
//! different ways at the same time, but the result is the same as destroying it once" (the ruling): what replaces its
//! destruction there - its own shield counter, a regeneration shield - saves it from both.
//!
//! What would have destroyed the permanent is what destroys the Aura (the ruling): an effect that says "destroy", or, for lethal
//! damage, the game's rules. A shield counter on the Aura replaces only the first (CR 122.1c).

use cantrip_api::*;

/// "If enchanted permanent would be destroyed": its destruction, still a move to its owner's graveyard.
fn applies(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.destruction()
        && z.from.is(ZoneKind::Battlefield)
        && z.to == Zone::graveyard(q.obj(z.object).owner)
        && q.attached_to(asker.source) == Some(z.object))
}

/// "Instead": it is not destroyed.
fn not_destroyed(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.replaced = true;
    }
}

/// "Remove all damage marked on it and destroy this Aura."
fn heal_it_and_destroy_this(g: &mut dyn Game, asker: &Asker, parts: &[Replaced]) -> Vec<Together> {
    let mut by_rules = false;
    for part in parts {
        if let Proposal::ZoneChange(z) = part.before {
            g.heal(z.object);
            by_rules |= z.reason == ZoneReason::StateBased;
        }
    }
    vec![Together::Destroy { permanent: asker.source, by_rules }]
}

/// "Umbra armor" (CR 702.89a).
pub const UMBRA_ARMOR: ReplacementDef = replacement(
    ReplacementKind::ZoneChange,
    applies,
    not_destroyed,
    "umbra armor: all damage is removed from the enchanted permanent and this Aura is destroyed instead",
)
.then(heal_it_and_destroy_this)
.by_rule();

fn applies_while_you_control_it(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    applies(q, asker, proposal) && matches!(proposal, Proposal::ZoneChange(z) if q.controller(z.object) == asker.controller)
}

/// "As long as another player controls enchanted creature, ... Otherwise, this Aura has umbra armor": `UMBRA_ARMOR`, which the Aura
/// has only while its own controller controls what it enchants. Dog Umbra prints it.
pub const UMBRA_ARMOR_ON_YOUR_CREATURE: ReplacementDef = ReplacementDef { applies: applies_while_you_control_it, ..UMBRA_ARMOR };

/// "Sacrifice this Aura and that land gains indestructible until end of turn": the Aura's controller sacrifices it, even one that is
/// indestructible, where umbra armor has it destroyed; the damage marked on the land stays.
fn sacrifice_this_and_it_gains_indestructible(g: &mut dyn Game, asker: &Asker, parts: &[Replaced]) -> Vec<Together> {
    instruction(g, |g| {
        for part in parts {
            if let Proposal::ZoneChange(z) = part.before {
                crate::effects::gain_indestructible_until_end_of_turn(g, asker.source, z.object);
            }
        }
    });
    vec![Together::Sacrifice { player: asker.controller, permanent: asker.source }]
}

/// "If enchanted land would be destroyed, instead sacrifice this Aura and that land gains indestructible until end of turn" (CR
/// 614.1a): as umbra armor, it replaces a destruction, by an effect or by lethal damage (CR 704.5g-h), and no sacrifice (the
/// rulings). Crackling Emergence and Harmonious Emergence print it.
pub const SACRIFICED_FOR_INDESTRUCTIBLE: ReplacementDef = replacement(
    ReplacementKind::ZoneChange,
    applies,
    not_destroyed,
    "this Aura is sacrificed instead and the enchanted land gains indestructible until end of turn",
)
.then(sacrifice_this_and_it_gains_indestructible);
