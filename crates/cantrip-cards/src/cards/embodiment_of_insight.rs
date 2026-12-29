use cantrip_api::*;
use cantrip_mechanics::{lands, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_land_creatures,
        statics::have_vigilance,
        "Land creatures you control have vigilance.",
    )],
    abilities: &[triggered(
        triggers::LANDFALL,
        lands::may_animate_target_land_as_3_3_elemental_with_haste,
        "Landfall \u{2014} Whenever a land you control enters, you may have target land you control become a 3/3 Elemental creature with haste until end of turn. It's still a land.",
    )
    .targets(&[targets::LAND_YOU_CONTROL])],
    ..oracle::EMBODIMENT_OF_INSIGHT
};
