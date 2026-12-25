use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, spent};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::gain_life_amount::<4>, "When this creature enters, you gain 4 life."),
        triggered(
            THIS_ENTERS,
            spent::sacrifice_this_unless_spent::<{ Mana::U as u8 }>,
            "When this creature enters, sacrifice it unless {U} was spent to cast it.",
        ),
    ],
    ..oracle::AZORIUS_HERALD
};
