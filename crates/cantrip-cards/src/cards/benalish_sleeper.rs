use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{B}")),
    abilities: &[triggered(THIS_ENTERS, effects::each_player_sacrifices_creatures::<1>, "When this creature enters, if it was kicked, each player sacrifices a creature of their choice.")
        .condition(kicker::was_kicked)],
    ..oracle::BENALISH_SLEEPER
};
