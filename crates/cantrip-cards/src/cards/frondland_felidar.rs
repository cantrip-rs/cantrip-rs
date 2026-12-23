use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, your_creatures};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Creatures you control with vigilance" (CR 613.1f, layer 6): `your_creatures` that have vigilance as the earlier layers
/// made them, so a creature that gains vigilance in layer 6 is given the ability and one that loses it is not.
fn your_vigilant_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far) && so_far.keywords.has(Keyword::Vigilance)
}

/// "Vigilance" (CR 702.20) and "Creatures you control with vigilance have "{1}, {T}: Tap target creature."" (CR 613.1f,
/// layer 6). The granted ability is each creature's own, so its {T} waits out summoning sickness (CR 302.6).
pub static CARD: CardDef = CardDef {
    // "{1}, {T}: Tap target creature." as the creature has it (CR 113.7).
    delayed: &[ability(cost("{1}").and(TAP), effects::tap_targets, "{1}, {T}: Tap target creature.").targets(&[targets::CREATURE])],
    statics: &[static_ability(
        Layer::Ability,
        your_vigilant_creatures,
        grant_delayed_ability,
        "Creatures you control with vigilance have \"{1}, {T}: Tap target creature.\"",
    )],
    ..oracle::FRONDLAND_FELIDAR
};
