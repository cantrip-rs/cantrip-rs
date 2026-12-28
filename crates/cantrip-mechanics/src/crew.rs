//! Crew (CR 702.122), the Vehicles' keyword ability.

use cantrip_api::*;

/// "This Vehicle becomes an artifact creature until end of turn" (CR 301.7b): crew's effect, and Bladewheel Chariot's other
/// ability's, which taps two artifacts instead.
pub fn becomes_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact, CardType::Creature])), Duration::EndOfTurn);
    Ok(())
}

/// "Vehicles you control become artifact creatures until end of turn" (CR 205.1b, 301.7b, 611.2c): the Vehicles the
/// ability's controller has as it resolves, "Vehicle" read through the words of its source (CR 612.2), each keeping its other
/// types; one instruction, so one later effect waits for all. A Vehicle that comes under their control later is none of them.
/// Push the Limit and The Thanos-Copter print it.
pub fn vehicles_you_control_become_artifact_creatures(g: &mut dyn Game, item: &StackItem) {
    let vehicle = g.words(item.object).subtype(Subtype::Vehicle);
    let vehicles: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(vehicle)).collect();
    instruction(g, |g| {
        for id in vehicles {
            g.add_effect(item.object, id, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact, CardType::Creature])), Duration::EndOfTurn);
        }
    });
}

/// Crew's effect (CR 702.122a): the Vehicle becomes an artifact creature, and has become crewed (CR 702.122e).
fn crewed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    becomes_a_creature(g, item)?;
    g.become_crewed(item.object);
    Ok(())
}

/// Crew N (CR 702.122a): "Tap any number of other untapped creatures you control with total power N or more: This
/// Vehicle becomes an artifact creature until end of turn." The cost is `tap_for_power::CREW`, which counts
/// a creature that crews as though its power were greater for more (CR 702.122b). Shorikai, Genesis Engine and Esika's
/// Chariot print it; `text` is the ability's full text, which a scenario's `Ability:` matches.
pub const fn crew(power: u8, text: &'static str) -> AbilityDef {
    ability(part(&crate::tap_for_power::CREW, power as u32), crewed, text)
}
