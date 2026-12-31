use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "If you control a Plains" (CR 118.9): a permanent with the Plains land type, the word read through the spell's own words
/// (CR 612.1).
fn control_a_plains(q: &dyn Query, asker: &Asker) -> bool {
    let plains = q.words(asker.source).subtype(Subtype::Plains);
    cantrip_mechanics::permanents_with_subtype_you_control(q, asker.controller, plains) > 0
}

/// "... you may tap an untapped creature you control rather than pay this spell's mana cost." (CR 118.9) "Creatures you
/// control get +1/+1 until end of turn." (CR 611.2c).
pub static CARD: CardDef = CardDef {
    ways: &[way(cantrip_mechanics::TAP_AN_UNTAPPED_CREATURE, ZoneKind::Hand, "Tap an untapped creature you control").condition(control_a_plains)],
    spell: spell(&[], effects::creatures_you_control_get::<1, 1>),
    ..oracle::RAMOSIAN_RALLY
};
