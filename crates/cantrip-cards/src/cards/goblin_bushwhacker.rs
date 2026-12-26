use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{R}")),
    abilities: &[triggered(THIS_ENTERS, effects::creatures_you_control_get_and_gain::<1, 0, { Keywords::of(&[Keyword::Haste]).0 }>, "When this creature enters, if it was kicked, creatures you control get +1/+0 and gain haste until end of turn.")
        .condition(kicker::was_kicked)],
    ..oracle::GOBLIN_BUSHWHACKER
};
