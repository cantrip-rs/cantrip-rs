use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::sacrifice_this_unless_pay_one_for_each_card_in_hand,
        "When this creature enters, sacrifice it unless you pay {1} for each card in your hand.",
    )],
    ..oracle::MEGATHERIUM
};
