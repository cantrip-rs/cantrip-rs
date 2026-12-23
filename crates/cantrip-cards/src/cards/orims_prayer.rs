use cantrip_api::*;
use cantrip_mechanics::{effects::gain_life_for_each_attacking_creature, triggers::CREATURE_ATTACKS_YOU};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_ATTACKS_YOU,
        gain_life_for_each_attacking_creature,
        "Whenever one or more creatures attack you, you gain 1 life for each attacking creature.",
    )
    .once_per_batch()],
    ..oracle::ORIMS_PRAYER
};
