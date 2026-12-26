use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}{B}")),
    abilities: &[triggered(THIS_ENTERS, effects::each_opponent_discards_cards::<2>, "When this creature enters, if it was kicked, each opponent discards two cards.")
        .condition(kicker::was_kicked)],
    ..oracle::CALIGO_SKIN_WITCH
};
