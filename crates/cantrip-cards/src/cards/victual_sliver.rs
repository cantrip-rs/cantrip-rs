use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    delayed: &[ability(cost("{2}").and(SACRIFICE_THIS), effects::gain_life_amount::<4>, "{2}, Sacrifice this permanent: You gain 4 life.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"{2}, Sacrifice this permanent: You gain 4 life.\"",
    )],
    ..oracle::VICTUAL_SLIVER
};
