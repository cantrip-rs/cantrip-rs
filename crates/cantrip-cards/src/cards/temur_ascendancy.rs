use cantrip_api::*;
use cantrip_mechanics::effects::may_draw_a_card;
use cantrip_mechanics::statics::{have_haste, your_creatures};
use cantrip_mechanics::triggers::CREATURE_WITH_POWER_FOUR_OR_MORE_YOU_CONTROL_ENTERS;
use cantrip_oracle as oracle;

/// "Creatures you control have haste." (CR 702.10, 613.1f) reaches only its controller's creatures. "Whenever a creature you
/// control with power 4 or greater enters, you may draw a card." (CR 603.2, 603.6a) reads the power as the creature enters,
/// static abilities included; with no intervening "if" (CR 603.4), lowering the creature's power once the ability has
/// triggered doesn't stop the draw (the 2021-03-19 rulings).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_creatures, have_haste, "Creatures you control have haste.")],
    abilities: &[triggered(
        CREATURE_WITH_POWER_FOUR_OR_MORE_YOU_CONTROL_ENTERS,
        may_draw_a_card,
        "Whenever a creature you control with power 4 or greater enters, you may draw a card.",
    )],
    ..oracle::TEMUR_ASCENDANCY
};
