use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Knight) }>,
        statics::have_double_strike,
        "Knight creatures you control have double strike.",
    )],
    ..oracle::KINSBAILE_CAVALIER
};
