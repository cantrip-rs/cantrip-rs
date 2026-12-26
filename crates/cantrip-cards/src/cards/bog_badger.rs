use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{B}")),
    abilities: &[triggered(THIS_ENTERS, effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Menace]).0 }>, "When this creature enters, if it was kicked, creatures you control gain menace until end of turn.")
        .condition(kicker::was_kicked)],
    ..oracle::BOG_BADGER
};
