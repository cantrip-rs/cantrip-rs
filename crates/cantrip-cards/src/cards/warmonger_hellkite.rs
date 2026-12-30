use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "All creatures attack each combat if able." (CR 508.1d, 613.1f): every creature, whoever controls it, as a layer 6 static ability.
/// "{1}{R}: Attacking creatures get +1/+0 until end of turn." (CR 611.2c): the creatures attacking as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}"),
        effects::attacking_creatures_get_until_end_of_turn::<1, 0>,
        "{1}{R}: Attacking creatures get +1/+0 until end of turn.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures,
        statics::attacks_each_combat_if_able,
        "All creatures attack each combat if able.",
    )],
    ..oracle::WARMONGER_HELLKITE
};
